function targetId(text) {
  const match = /^(?:player-)?([1-9][0-9]{0,19})$/.exec(text.trim());
  if (!match || BigInt(match[1]) > 18446744073709551615n) return null;
  return 'player-' + match[1];
}

export function openPlayerSafety({ document, fetch, playerId }) {
  const dialog = document.querySelector('#safety-dialog');
  if (dialog.open) return;
  const lifetime = new document.defaultView.AbortController();
  const { signal } = lifetime;
  const field = key => dialog.querySelector('[data-' + key + ']');
  const status = dialog.querySelector('[role=status]');
  const target = field('target');
  const list = field('list');
  const self = 'player-' + playerId;
  let state;
  let busy = false;
  function updateTarget() {
    const id = targetId(target.value);
    list.value = id ?? '';
    const invalid = !id || id === self;
    for (const action of ['mute', 'block']) {
      const button = field(action);
      const enabled = state?.[action === 'mute' ? 'muted' : 'blocked'].includes(id) ?? false;
      button.disabled = busy || invalid;
      button.textContent = action === 'mute' ? (enabled ? 'Unmute' : 'Mute') : (enabled ? 'Unblock' : 'Block');
    }
    field('submit').disabled = busy || invalid;
  }
  function render() {
    field('hide').textContent = state.hidden ? 'Hidden · Show me in search' : 'Hide from search';
    field('hide').setAttribute('aria-pressed', String(state.hidden));
    field('report').hidden = !state.reports;
    const players = new Map();
    for (const row of document.querySelectorAll('#social-chat [data-user-id]')) {
      const id = targetId(row.dataset.userId);
      if (id && id !== self) players.set(id, row.querySelector('.player-name')?.textContent ?? '');
    }
    for (const id of [...state.blocked, ...state.muted]) {
      if (!players.has(id)) players.set(id, '');
    }
    list.replaceChildren();
    function add(id, name) {
      const option = document.createElement('option');
      option.value = id;
      option.textContent = name;
      list.append(option);
    }
    add('', 'Enter an ID below');
    for (const [id, name] of players) {
      const label = [name, id, state.blocked.includes(id) && 'Blocked', state.muted.includes(id) && 'Muted'];
      add(id, label.filter(Boolean).join(' · '));
    }
    field('picker').hidden = !players.size;
    field('controls').hidden = false;
  }
  async function request(body) {
    if (busy) return;
    busy = true;
    field('retry').hidden = true;
    status.textContent = body.action === 'read' ? 'Loading preferences…' : 'Sending…';
    const elements = dialog.querySelectorAll('section button, input, select');
    for (const element of elements) element.disabled = true;
    try {
      const requestLifetime = new AbortController();
      const abort = () => requestLifetime.abort();
      const timeout = setTimeout(abort, 15000);
      signal.addEventListener('abort', abort, { once: true });
      const response = await fetch('/v1/safety', {
        method: 'POST', cache: 'no-store', credentials: 'same-origin', mode: 'same-origin', redirect: 'error',
        headers: { 'Content-Type': 'application/json', 'X-Geothite-Session': '1' },
        body: JSON.stringify(body), signal: requestLifetime.signal,
      }).finally(() => {
        clearTimeout(timeout);
        signal.removeEventListener('abort', abort);
      });
      if (!response.ok) {
        if (response.status === 401) {
          status.textContent = 'Session expired. Save your progress and sign in again.';
          field('controls').hidden = true;
          return;
        }
        throw new Error();
      }
      const next = await response.json();
      if (signal.aborted) return;
      if (typeof next?.hidden !== 'boolean' || typeof next.reports !== 'boolean' ||
          !Array.isArray(next.blocked) || !Array.isArray(next.muted)) throw new Error();
      state = next;
      render();
      status.textContent = body.action === 'report' ? 'Report sent.' : body.action === 'read' ? '' : 'Preferences saved.';
      if (body.action === 'report') field('report').open = false;
    } catch {
      if (signal.aborted) return;
      field('controls').hidden = true;
      field('retry').hidden = false;
      status.textContent = 'Could not confirm the result. Retry to reload your preferences.';
    } finally {
      if (!signal.aborted) {
        busy = false;
        for (const element of elements) element.disabled = false;
        updateTarget();
      }
    }
  }
  target.value = '';
  field('controls').hidden = true;
  field('report').open = false;
  field('reason').selectedIndex = 0;
  target.oninput = updateTarget;
  list.onchange = () => { target.value = list.value; updateTarget(); };
  field('done').onclick = () => dialog.close();
  field('retry').onclick = () => request({ action: 'read' });
  field('hide').onclick = () => request({ action: 'visibility', hidden: !state.hidden });
  for (const action of ['mute', 'block']) {
    field(action).onclick = () => {
      const id = targetId(target.value);
      if (!id || id === self) return;
      const enabled = !state[action === 'mute' ? 'muted' : 'blocked'].includes(id);
      void request({ action, target: id, enabled });
    };
  }
  field('submit').onclick = () => {
    const id = targetId(target.value);
    if (state.reports && id && id !== self) void request({ action: 'report', target: id, reason: field('reason').value });
  };
  for (const type of ['keydown', 'keyup']) dialog.addEventListener(type, event => event.stopPropagation(), { signal });
  dialog.addEventListener('close', () => {
    lifetime.abort();
    list.replaceChildren();
    target.value = '';
  }, { once: true });
  dialog.showModal();
  return request({ action: 'read' });
}
