const MAX_SAVE = 4 * 1024 * 1024;
const MAX_LINK = 64000;
const PREFIX = '#geothite-save=1.';

async function transform(bytes, stream) {
  const reader = new Blob([bytes]).stream().pipeThrough(stream).getReader();
  const parts = []; let length = 0;
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      length += value.length;
      if (length > MAX_SAVE) throw new Error('Save exceeds the 4 MB limit.');
      parts.push(value);
    }
  } finally { await reader.cancel(); }
  const result = new Uint8Array(length); let offset = 0;
  for (const part of parts) { result.set(part, offset); offset += part.length; }
  return result;
}
export async function createSaveLink(bytes, href) {
  if (!bytes.length || bytes.length > MAX_SAVE) throw new Error('Invalid save size.');
  const compressed = await transform(bytes, new CompressionStream('gzip'));
  let binary = '';
  for (const byte of compressed) binary += String.fromCharCode(byte);
  const source = new URL(href);
  const url = new URL(source.pathname === '/player.html' ? '/' : source.pathname, source.origin);
  if (source.searchParams.get('multiplayer') === 'off') url.searchParams.set('multiplayer', 'off');
  url.hash = PREFIX + btoa(binary).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
  if (url.href.length > MAX_LINK) throw new Error('This save is too large for a bookmark. Download and share the save file instead.');
  return url.href;
}
export async function readSaveLink(hash) {
  if (!hash.startsWith(PREFIX) || hash.length > MAX_LINK) throw new Error('Invalid save link.');
  const encoded = hash.slice(PREFIX.length);
  if (!/^[A-Za-z0-9_-]+$/.test(encoded)) throw new Error('Invalid save link.');
  const bytes = Uint8Array.from(atob(encoded.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0));
  return transform(bytes, new DecompressionStream('gzip'));
}

export function mountSaveManagement(wasm, { document, window }) {
  const dialog = document.querySelector('#save-games-dialog');
  const status = dialog.querySelector('[role="status"]');
  const summary = dialog.querySelector('[data-summary]');
  const availability = dialog.querySelector('#save-availability');
  const save = dialog.querySelector('[data-action=save]');
  const backups = dialog.querySelector('.save-actions');
  const confirm = dialog.querySelector('[data-confirmation]');
  const proceed = confirm.querySelector('[data-confirm]');
  const cancel = confirm.querySelector('[data-cancel]');
  const linkBox = dialog.querySelector('[data-link-box]');
  const link = dialog.querySelector('[data-link]');
  const file = dialog.querySelector('input[type=file]');
  const buttons = [...dialog.querySelectorAll('button')];
  let busy = false, pending = null, previousFocus, current = {};
  const message = error => {
    const detail = String(error?.message ?? error);
    if (detail.startsWith('This save is damaged or belongs to a different game pack.')) {
      return 'This backup is damaged or uses different game content or settings. Use a backup from the matching game setup.';
    }
    return detail;
  };
  const render = () => {
    for (const button of buttons) button.disabled = busy;
    save.disabled = busy || !current.can_save;
    for (const action of ['download','share']) dialog.querySelector(`[data-action=${action}]`).disabled = busy || !current.save;
    dialog.querySelector('[data-action=delete]').disabled = busy || !current.can_replace;
    file.disabled = busy || !current.can_replace;
    proceed.disabled = file.disabled || !pending;
  };
  const clearConfirmation = () => {
    pending = null;
    confirm.hidden = true;
  };
  const clearSnapshot = () => {
    clearConfirmation();
    linkBox.hidden = true;
    linkBox.open = false;
    link.value = '';
    file.value = '';
  };
  const request = async (action, bytes = new Uint8Array()) => {
    wasm.crystal_save_manager_request(action, bytes);
    const deadline = Date.now() + 30000;
    for (;;) {
      const state = JSON.parse(wasm.crystal_save_manager_poll());
      if (state.result) {
        if (state.result.error) throw new Error(state.result.error);
        return state.result;
      }
      if (Date.now() > deadline) throw new Error('The game did not respond. Close and reopen Save games.');
      await new Promise(resolve => window.setTimeout(resolve, 50));
    }
  };
  const run = async (action, feedbackAfter = confirm) => {
    if (busy) return;
    // Keep feedback near the initiating control on short phone screens.
    feedbackAfter.after(status);
    const previousConfirmation = pending;
    busy = true; render(); status.textContent = 'Working…';
    try { await action(); } catch (error) {
      status.textContent = message(error);
      status.scrollIntoView?.({ block: 'nearest' });
    } finally {
      busy = false;
      render();
      if (pending && pending !== previousConfirmation) cancel.focus({ preventScroll: true });
    }
  };
  const refresh = async () => {
    current = await request('status');
    summary.textContent = current.save ? `${current.save.trainer} · Trainer ${current.save.trainer_id}` : 'No valid save found.';
    availability.textContent = current.can_save ? '' : current.can_replace
      ? 'Start or continue your adventure to save. You can restore a backup now.'
      : 'To save, restore or delete, finish any dialogue, battle or online interaction and return to the map.';
  };
  const open = () => {
    current = {};
    summary.textContent = availability.textContent = '';
    previousFocus = document.activeElement;
    document.querySelector('#player-options').open = false;
    wasm.crystal_save_manager_open(); dialog.showModal();
    dialog.scrollTop = 0;
    return run(async () => { await refresh(); status.textContent = ''; }, save);
  };
  const close = () => {
    if (busy) return;
    clearSnapshot();
    wasm.crystal_save_manager_close(); dialog.close();
    (previousFocus?.isConnected ? previousFocus : document.querySelector('canvas'))?.focus();
  };
  const inspect = async bytes => {
    if (!current.can_replace) throw new Error('Return to the title screen or map, then reopen the save link to restore it.');
    if (!bytes.length || bytes.length > MAX_SAVE) throw new Error('Choose a save file smaller than 4 MB.');
    const preview = await request('inspect', bytes);
    pending = { action: 'import', bytes };
    proceed.textContent = 'Restore & restart';
    confirm.querySelector('p').textContent = `Restore ${preview.save.trainer} (ID ${preview.save.trainer_id})? This replaces your current saved progress and restarts the game. Download a backup first if you want to keep it.`;
    confirm.hidden = false; confirm.scrollIntoView?.({ block: 'nearest' }); status.textContent = 'Ready to restore.';
  };
  document.querySelector('#save-games').disabled = false;
  document.querySelector('#save-games').addEventListener('click', open);
  dialog.querySelector('[data-close]').addEventListener('click', close);
  dialog.addEventListener('cancel', event => { event.preventDefault(); close(); });
  for (const type of ['keydown','keyup']) dialog.addEventListener(type, event => event.stopPropagation());
  save.addEventListener('click', () => run(async () => {
    await request('save');
    clearSnapshot();
    await refresh();
    status.textContent = 'Progress saved in this browser.';
    status.scrollIntoView?.({ block: 'nearest' });
  }, save));
  dialog.querySelector('[data-action=download]').addEventListener('click', () => run(async () => {
    await request('export');
    const url = window.URL.createObjectURL(new Blob([wasm.crystal_save_manager_take_bytes()], { type: 'application/octet-stream' }));
    const anchor = document.createElement('a'); anchor.href = url; anchor.download = 'geothite.crystalsave';
    document.body.append(anchor); anchor.click(); anchor.remove(); window.setTimeout(() => window.URL.revokeObjectURL(url), 30000);
    status.textContent = 'Backup downloaded. It contains your last saved progress.';
  }, backups));
  const copyLink = async () => {
    try { await window.navigator.clipboard.writeText(link.value); status.textContent = 'Link copied. Ready to share or bookmark.'; }
    catch { linkBox.open = true; link.focus(); link.select(); status.textContent = 'Copy the selected link to share it or save it as a bookmark.'; }
  };
  dialog.querySelector('[data-action=share]').addEventListener('click', () => run(async () => {
    await request('export'); link.value = await createSaveLink(wasm.crystal_save_manager_take_bytes(), window.location.href);
    linkBox.hidden = false; await copyLink();
  }, backups));
  dialog.querySelector('[data-copy]').addEventListener('click', () => run(copyLink, linkBox));
  file.addEventListener('change', () => run(async () => {
    // Disarm the old selection before any size check or file read can fail.
    clearConfirmation();
    const selected = file.files?.[0]; if (!selected) { status.textContent = ''; return; }
    file.value = '';
    if (selected.size > MAX_SAVE) throw new Error('Save files must be smaller than 4 MB.');
    await inspect(new Uint8Array(await selected.arrayBuffer()));
  }));
  dialog.querySelector('[data-action=delete]').addEventListener('click', () => {
    pending = { action: 'delete' }; confirm.hidden = false;
    render();
    proceed.textContent = 'Delete & restart';
    confirm.querySelector('p').textContent = 'Delete this player’s saved game and its recovery copy? The game will restart. Download a backup first if you want to keep your progress.';
    confirm.scrollIntoView?.({ block: 'nearest' }); status.textContent = '';
    cancel.focus({ preventScroll: true });
  });
  cancel.addEventListener('click', () => {
    const source = pending?.action === 'delete' ? dialog.querySelector('[data-action=delete]') : file;
    clearConfirmation();
    confirm.after(status);
    status.textContent = 'Cancelled. Your save is unchanged.';
    source.focus();
  });
  proceed.addEventListener('click', () => run(async () => {
    if (!pending) return;
    const result = await request(pending.action, pending.bytes);
    if (result.reload) { status.textContent = 'Restarting…'; window.location.reload(); }
  }));
  window.addEventListener('pagehide', () => { clearSnapshot(); wasm.crystal_save_manager_close(); if (dialog.open) dialog.close(); });
  const incoming = window.frameElement?.northstarSave ?? window.location.hash;
  if (window.frameElement) delete window.frameElement.northstarSave;
  if (incoming.startsWith('#geothite-save=')) {
    window.history.replaceState(null, '', window.location.pathname + window.location.search);
    open().then(() => run(async () => inspect(await readSaveLink(incoming))));
  }
  // Only the small browser build needs a handoff. Once the dual renderer is
  // running, all later toggles stay inside the current controller.
  async function switchTo3D(slot) {
    if (busy || document.querySelector('dialog[open]')) return;
    const prompt = document.querySelector('#load-3d');
    const note = prompt.querySelector('[role=status]');
    const stay = prompt.querySelector('[data-stay]');
    const proceed = prompt.querySelector('[data-switch]');
    const launch = resume => {
      const url = new URL(window.location.href);
      url.searchParams.set('view', '3d');
      if (resume && window.frameElement) window.frameElement.northstarResume = slot;
      window.location.replace(url);
    };
    const failed = error => {
      busy = false;
      stay.disabled = false;
      proceed.hidden = true;
      note.textContent = message(error);
      stay.focus();
    };
    busy = true;
    stay.disabled = true;
    proceed.hidden = true;
    note.textContent = 'Checking your game…';
    prompt.oncancel = event => { if (busy) event.preventDefault(); };
    stay.onclick = () => prompt.close();
    prompt.onclose = () => wasm.crystal_save_manager_close();
    prompt.showModal();
    wasm.crystal_save_manager_open();
    try {
      const { can_save, can_replace } = await request('status');
      if (!can_replace) {
        failed('Return to the map after you finish this interaction to load 3D.');
        return;
      }
      if (!can_save) return launch(false); // Intro or title, no live progress.
      note.textContent = 'Save your progress in this browser and resume here in 3D. Once 3D loads, you can switch views instantly for the rest of this session.';
      busy = false;
      stay.disabled = proceed.disabled = proceed.hidden = false;
      stay.focus();
      proceed.onclick = async () => {
        if (busy) return;
        busy = true;
        stay.disabled = proceed.disabled = true;
        note.textContent = 'Saving your game…';
        try {
          await request('save');
          note.textContent = 'Opening 3D…';
          launch(true);
        } catch (error) { failed(error); }
      };
    } catch (error) { failed(error); }
  }
  return { open, close, switchTo3D };
}
