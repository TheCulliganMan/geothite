export const DEFAULT_KEY_BINDINGS = Object.freeze({ chat: 'Space', start: 'Enter', select: 'Backspace' });
const KEY_BINDINGS_STORAGE = 'geothite.key-bindings.v1';
export const BINDABLE_KEYS = ['Enter', 'Space', 'Backspace', 'ShiftRight', ...'BCEFGHIJKLMNOPQRTUVY'.split('').map(key => `Key${key}`), ...'0123456789'.split('').map(key => `Digit${key}`)];
export const keyLabel = code => code === 'ShiftRight' ? 'Right Shift' : code === 'Space' ? 'Space' : code.replace(/^(Key|Digit)/, '');
export function validateKeyBindings(bindings) {
  if (!bindings || !['chat', 'start', 'select'].every(action => BINDABLE_KEYS.includes(bindings[action]))) return 'Choose a key for Chat, Start, and Select.';
  if (new Set([bindings.chat, bindings.start, bindings.select]).size !== 3) return 'Chat, Start, and Select must use different keys.';
  return null;
}
export function loadKeyBindings(window) {
  try {
    const saved = JSON.parse(window.localStorage.getItem(KEY_BINDINGS_STORAGE));
    if (saved && saved.select === undefined) {
      // Preserve existing two-action preferences when adding Select.
      saved.select = ['Backspace', 'ShiftRight', ...BINDABLE_KEYS].find(code => code !== saved.chat && code !== saved.start);
    }
    if (saved) for (const action of ['chat', 'start', 'select']) {
      if (['KeyW', 'KeyA', 'KeyS', 'KeyD'].includes(saved[action])) {
        saved[action] = [DEFAULT_KEY_BINDINGS[action], ...BINDABLE_KEYS].find(code =>
          !Object.entries(saved).some(([other, value]) => other !== action && value === code));
      }
    }
    if (!validateKeyBindings(saved)) return saved;
  } catch {}
  return { ...DEFAULT_KEY_BINDINGS };
}
export function saveKeyBindings(window, bindings) {
  const error = validateKeyBindings(bindings);
  if (error) throw new Error(error);
  window.localStorage.setItem(KEY_BINDINGS_STORAGE, JSON.stringify({ chat: bindings.chat, start: bindings.start, select: bindings.select }));
  window.dispatchEvent(new window.Event('geothite-key-bindings-changed'));
}

function bindingCode({ code, key }) {
  if (code) return code;
  if (key === ' ') return 'Space';
  if (/^[0-9]$/.test(key)) return `Digit${key}`;
  return key.length === 1 ? `Key${key.toUpperCase()}` : key;
}

// Apply the same keyboard preferences even on pages without the chat panel.
export function mountGameKeyBindings({ document, window, signal, onInput, chat }) {
  const canvas = document.querySelector('canvas');
  const swallowed = new Set();
  const captureKeys = event => {
    if (event.crystalGameControl) return;
    const key = event.code || event.key;
    if ((event.type === 'keydown' && event.repeat && swallowed.has(key)) ||
        (event.type === 'keyup' && swallowed.delete(key))) {
      event.preventDefault(); event.stopImmediatePropagation(); return;
    }
    if (chat?.panel.contains(document.activeElement)) {
      event.stopImmediatePropagation();
      if (event.type === 'keydown') {
        swallowed.add(key);
        chat.keyDown(event);
      }
      return;
    }
    if (event.type !== 'keydown' || event.ctrlKey || event.metaKey || event.altKey || event.repeat ||
        document.querySelector('dialog[open]') || document.activeElement?.isContentEditable ||
        /^(INPUT|TEXTAREA|SELECT|BUTTON|A|SUMMARY)$/.test(document.activeElement?.tagName)) return;
    const bindings = loadKeyBindings(window);
    const code = bindingCode(event);
    const openChat = chat && (code === bindings.chat || event.key === '/');
    const select = code === bindings.select;
    const start = code === bindings.start;
    // Block native Start and Select aliases when the player has rebound them.
    const nativeButton = event.key === 'Enter' || ['Enter', 'Backspace', 'ShiftRight'].includes(code);
    if (!openChat && !select && !start && !nativeButton) return;
    event.preventDefault(); event.stopImmediatePropagation(); swallowed.add(key);
    if (openChat) return chat.open(event);
    if (!start && !select) return;
    onInput?.(event);
    const dispatch = type => {
      const button = new window.KeyboardEvent(type, { key: select ? 'Shift' : 'Enter', code: select ? 'ShiftRight' : 'Enter', bubbles: true });
      Object.defineProperty(button, 'crystalGameControl', { value: true });
      canvas?.dispatchEvent(button);
    };
    dispatch('keydown');
    // Give the game a frame to observe the button before releasing it.
    window.setTimeout(() => dispatch('keyup'), 60);
  };
  const updateLabels = () => {
    const bindings = loadKeyBindings(window);
    if (chat) chat.toggle.title = `Chat (${keyLabel(bindings.chat)})`;
    for (const action of ['chat', 'start', 'select']) {
      for (const element of document.querySelectorAll(`[data-${action}-key]`)) element.textContent = keyLabel(bindings[action]);
    }
    const chatHint = chat ? ` ${keyLabel(bindings.chat)} opens chat.` : '';
    canvas?.setAttribute('aria-label', `Game screen. Arrow keys or WASD move. X confirms. Z goes back or runs. ${keyLabel(bindings.start)} opens the game menu. ${keyLabel(bindings.select)} is Select.${chatHint}`);
  };
  window.addEventListener('geothite-key-bindings-changed', updateLabels, { signal });
  window.addEventListener('storage', updateLabels, { signal });
  updateLabels();
  window.addEventListener('keydown', captureKeys, { capture: true, signal });
  window.addEventListener('keyup', captureKeys, { capture: true, signal });
  window.addEventListener('blur', () => swallowed.clear(), { signal });
}

export function validateProfile(profile) {
  if (!/^[A-Z0-9 .'-]{1,8}$/.test(profile.name) || profile.name.trim() !== profile.name)
    return 'Use 1–8 uppercase letters, numbers, spaces, periods, apostrophes or hyphens for your trainer name.';
  if (!/^[A-Za-z0-9_]{1,24}$/.test(profile.handle))
    return 'Use 1–24 letters, numbers or underscores for your handle.';
  if (![0, 1].includes(profile.sprite)) return 'Choose Chris or Kris.';
  return null;
}

export function mountPlayerCustomization(wasm, { document, window }) {
  const button = document.querySelector('#personalization');
  const dialog = document.querySelector('#personalization-dialog');
  const form = dialog.querySelector('form');
  const name = form.elements.namedItem('name');
  const handle = form.elements.namedItem('handle');
  const sprite = form.elements.namedItem('sprite');
  const preview = () => {
    dialog.querySelector('[data-trainer-name]').textContent = name.value.trim() || 'Trainer';
    dialog.querySelector('[data-trainer-handle]').textContent = handle.value ? '@' + handle.value : '';
  };
  const save = dialog.querySelector('[type="submit"]');
  const status = dialog.querySelector('[role="status"]');
  const chatKey = form.elements.namedItem('chat-key');
  const startKey = form.elements.namedItem('start-key');
  const selectKey = form.elements.namedItem('select-key');
  const bindingStatus = dialog.querySelector('#key-bindings-status');
  const keySelects = [chatKey, startKey, selectKey];
  const assignKey = (select, code) => {
    const other = keySelects.find(item => item !== select && item.value === code);
    if (other) other.value = select.dataset.previous;
    select.value = code;
    for (const item of keySelects) item.dataset.previous = item.value;
    bindingStatus.textContent = (other ? 'Keys swapped. ' : '') + 'Save key bindings to apply.';
  };
  for (const select of keySelects) {
    for (const code of BINDABLE_KEYS) {
      const option = document.createElement('option');
      option.value = code; option.textContent = keyLabel(code); select.append(option);
    }
    select.addEventListener('change', () => assignKey(select, select.value));
  }
  for (const record of dialog.querySelectorAll('[data-record]')) {
    const select = form.elements.namedItem(record.dataset.record);
    const listening = () => record.getAttribute('aria-pressed') === 'true';
    const stop = () => {
      if (!listening()) return;
      record.setAttribute('aria-pressed', 'false');
      record.textContent = 'Record';
      bindingStatus.textContent = '';
    };
    record.addEventListener('click', () => {
      if (listening()) return stop();
      record.focus({ preventScroll: true });
      record.setAttribute('aria-pressed', 'true');
      record.textContent = 'Press key';
      bindingStatus.textContent = 'Press a key or Escape to cancel.';
    });
    record.addEventListener('blur', stop);
    record.addEventListener('keydown', event => {
      if (!listening() || event.key === 'Tab') return;
      event.preventDefault();
      if (event.repeat || event.isComposing) return;
      if (event.key === 'Escape') return stop();
      if (!BINDABLE_KEYS.includes(event.code) || event.ctrlKey || event.metaKey || event.altKey) {
        bindingStatus.textContent = 'That key is unavailable. Try another key or press Escape.';
        return;
      }
      stop();
      assignKey(select, event.code);
      select.focus();
    });
  }
  const fillBindings = bindings => {
    chatKey.value = bindings.chat; startKey.value = bindings.start; selectKey.value = bindings.select;
    for (const select of keySelects) select.dataset.previous = select.value;
  };
  dialog.querySelector('[data-save-bindings]').addEventListener('click', () => {
    try {
      saveKeyBindings(window, { chat: chatKey.value, start: startKey.value, select: selectKey.value });
      bindingStatus.textContent = 'Key bindings saved on this browser.';
    } catch (error) { bindingStatus.textContent = error.message; }
  });
  dialog.querySelector('[data-reset-bindings]').addEventListener('click', () => {
    fillBindings(DEFAULT_KEY_BINDINGS);
    bindingStatus.textContent = 'Defaults selected. Save key bindings to apply.';
  });
  let waiting = false;
  let previousFocus;
  const close = () => { wasm.crystal_customization_close(); dialog.close(); };
  button.addEventListener('click', () => { wasm.crystal_customization_open(); poll(); });
  dialog.querySelector('[data-close]').addEventListener('click', close);
  dialog.addEventListener('cancel', event => { event.preventDefault(); close(); });
  dialog.addEventListener('close', () => {
    wasm.crystal_customization_close();
    waiting = false;
    (previousFocus?.isConnected ? previousFocus : document.querySelector('#crystal-canvas'))?.focus({ preventScroll: true });
  });
  // Keep text entry and Escape inside the modal, including game hotkeys.
  for (const type of ['keydown', 'keyup']) dialog.addEventListener(type, event => event.stopPropagation());
  name.addEventListener('input', () => { const pos = name.selectionStart; name.value = name.value.toUpperCase(); name.setSelectionRange(pos, pos); });
  form.addEventListener('input', preview);
  form.addEventListener('submit', event => {
    event.preventDefault();
    const profile = { name: name.value, handle: handle.value, sprite: Number(sprite.value) };
    const error = validateProfile(profile);
    if (error) { status.textContent = error; return; }
    try {
      wasm.crystal_customization_save(JSON.stringify(profile));
      waiting = true;
      save.disabled = true;
      status.textContent = 'Saving…';
    } catch (error) { status.textContent = String(error?.message ?? error); }
  });
  const poll = () => {
    const state = JSON.parse(wasm.crystal_customization_poll());
    button.hidden = !state.enabled;
    button.disabled = !state.enabled;
    button.title = state.can_edit ? 'Personalize your trainer' : 'Available after returning to the overworld';
    if (state.open && !dialog.open) {
      previousFocus = document.activeElement;
      dialog.querySelector('.keyboard-settings').open = Boolean(window.matchMedia?.('(min-width: 880px)').matches);
      fillBindings(loadKeyBindings(window));
      bindingStatus.textContent = '';
      name.value = state.profile.name;
      handle.value = state.profile.handle;
      sprite.value = String(state.profile.sprite);
      preview();
      status.textContent = '';
      save.disabled = false;
      document.querySelector('#player-options').open = false;
      dialog.showModal();
      dialog.scrollTop = 0;
      // Let touch users inspect their card without covering it with a keyboard.
      if (!document.documentElement.classList.contains('touch-device')) name.focus();
    }
    if (state.error) {
      if (dialog.open) status.textContent = state.error;
      else document.querySelector('#personalization-notice').textContent = state.error;
      waiting = false; save.disabled = false;
    } else if (waiting && state.saved) {
      status.textContent = 'Saved. Your trainer and online profile are up to date.';
      waiting = false; save.disabled = false;
    }
    if (state.open) document.querySelector('#personalization-notice').textContent = '';
  };
  let timer = window.setInterval(poll, 100);
  window.addEventListener('pagehide', () => {
    window.clearInterval(timer); timer = null;
    if (dialog.open) close();
  });
  window.addEventListener('pageshow', () => {
    if (timer === null) { timer = window.setInterval(poll, 100); poll(); }
  });
  poll();
  return { poll, close };
}
