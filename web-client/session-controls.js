import { confirmSession, postSession, rememberedPlayer, SessionError } from './browser-session.js?v=20261216-session';

function message(error) {
  if (error instanceof SessionError) return error.message;
  if (error?.name === 'SecurityError' || error?.name === 'QuotaExceededError') {
    return 'Allow browser storage and make space for saves, then try again.';
  }
  return 'Could not reach multiplayer. Retry with this browser or play locally.';
}

// Emergency export is read-only and requires an explicit click. It also
// works when the server is offline or the player cannot recover an identity.
function offerBackups({ window, document, localStorage }, files) {
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (!key?.startsWith('crystal.save.v1.saves/')) continue;
    const match = /-(local|player-[1-9][0-9]{0,19})\.crystalsave(\.bak)?$/.exec(key);
    if (!match) continue;
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = 'Download ' + match[1] + (match[2] ? ' recovery copy' : ' save') + ' · ' + (files.childElementCount + 1);
    button.onclick = () => {
      try {
        const encoded = localStorage.getItem(key);
        if (!encoded || encoded.length > 5592408) throw new Error();
        const binary = atob(encoded);
        if (!binary.length || binary.length > 4 * 1024 * 1024) throw new Error();
        const bytes = Uint8Array.from(binary, char => char.charCodeAt(0));
        const anchor = document.createElement('a');
        anchor.download = 'northstar-' + match[1] + (match[2] ? '-recovery' : '') + '.crystalsave';
        anchor.href = URL.createObjectURL(new Blob([bytes], { type: 'application/octet-stream' }));
        document.body.append(anchor);
        anchor.click();
        anchor.remove();
        window.setTimeout(() => URL.revokeObjectURL(anchor.href), 30000);
      } catch {
        button.textContent = 'Could not read this backup. Try another copy.';
      }
    };
    files.append(button);
  }
}

// Cookies are shared between tabs. Hold the browser identity lock through
// play, alongside the existing per-save lock, so a second tab cannot rotate
// an active cookie while this tab is choosing its save or reconnecting.
export function openSessionControls(context) {
  const { window, document, fetch } = context;
  const dialog = document.querySelector('#online-session');
  const field = name => dialog.querySelector('[data-' + name + ']');
  const status = dialog.querySelector('[role=status]');
  const settings = document.querySelector('#online-settings');
  const secret = field('secret').querySelector('input');
  let active;
  let started = false;
  let busy = false;

  function show() {
    document.querySelector('#player-options').open = false;
    if (!dialog.open) dialog.showModal();
  }
  function eraseCode() {
    secret.value = '';
    field('code').value = '';
    field('secret').hidden = true;
  }
  function showCode(code) {
    secret.value = code;
    field('secret').hidden = false;
    secret.focus();
    secret.select();
  }
  function account() {
    field('entry').hidden = true;
    field('account').hidden = false;
    field('player').textContent = 'Player ID ' + active.playerId;
    field('expiry').textContent = 'Session expires ' + new Date(active.expiresAt * 1000).toLocaleString()
      + ' unless extended by play. Sign in again after 30 inactive days or 180 days total.';
    field('close').hidden = !started;
    field('continue').hidden = started;
    field('exit').open = false;
    field('exit').hidden = !started;
    show();
  }
  async function run(operation) {
    if (busy) return;
    busy = true;
    status.textContent = 'Connecting…';
    for (const button of dialog.querySelectorAll('button')) button.disabled = true;
    try {
      await operation();
    } catch (error) {
      status.textContent = message(error);
      show();
    } finally {
      busy = false;
      for (const button of dialog.querySelectorAll('button')) button.disabled = false;
    }
  }
  async function transferNotice() {
    const response = await fetch('/v1/status', {
      cache: 'no-store', redirect: 'error', mode: 'same-origin', signal: AbortSignal.timeout(15000),
    });
    if (!response.ok) throw new SessionError('Could not check the transfer period. Try again.');
    const { migrationDeadline } = await response.json();
    if (!Number.isSafeInteger(migrationDeadline) || migrationDeadline * 1000 <= Date.now()) {
      status.textContent = 'Transfers are closed. Use recovery or download your progress.';
      return;
    }
    status.textContent = 'Transfer your existing ID before ' + new Date(migrationDeadline * 1000).toLocaleString() + '.';
    field('migrate').hidden = false;
  }

  dialog.addEventListener('cancel', event => { if (!started || busy) event.preventDefault(); });
  for (const type of ['keydown', 'keyup']) dialog.addEventListener(type, event => event.stopPropagation());
  dialog.addEventListener('close', eraseCode);
  window.addEventListener('pagehide', eraseCode);
  document.addEventListener('northstar-visibility', () => {
    if (window.frameElement?.hidden) eraseCode();
  });
  field('close').onclick = () => dialog.close();
  field('logout').onclick = () => run(async () => {
    await postSession(context, { action: 'logout' });
    eraseCode();
    window.top.location.replace('/?signed-out');
  });
  field('issue').onclick = () => run(async () => {
    eraseCode();
    const result = await postSession(context, { action: 'recoveryCode' });
    if (result.playerId !== active.playerId) throw new SessionError('Your session changed. Reload to sign in.');
    status.textContent = 'Keep this code private. Any previous code has expired.';
    showCode(result.recoveryCode);
  });
  settings.onclick = () => {
    status.textContent = '';
    account();
  };

  return new Promise((resolve, reject) => {
    const noticeKey = 'crystal.multiplayer.privacy.v1';
    function acceptNotice() {
      field('agree').hidden = true;
      field('options').hidden = false;
      return run(async () => {
        context.localStorage.setItem(noticeKey, 'accepted');
        await connect('resume');
      });
    }
    field('agree').onclick = acceptNotice;
    function enter() {
      if (started || !active) return;
      started = true;
      eraseCode();
      if (dialog.open) dialog.close();
      settings.hidden = false;
      // Wake the player before its current session deadline. Show a reminder
      // without navigating away, clearing saves or interrupting gameplay.
      const warn = () => {
        const left = active.expiresAt * 1000 - Date.now();
        if (left > 86400000) {
          window.setTimeout(warn, Math.min(86400000, left - 86400000));
          return;
        }
        settings.textContent = 'Online identity · Check expiry';
        document.querySelector('#personalization-notice').textContent =
          'Check your online recovery code before the session expires.';
      };
      warn();
      resolve({ playerId: active.playerId });
    }
    async function connect(action) {
      const recovery = { playerId: field('id').value.trim(), recoveryCode: field('code').value.trim() };
      eraseCode();
      const result = await confirmSession(context, action, recovery);
      status.textContent = '';
      if (result) {
        const { recoveryCode, ...identity } = result;
        active = identity;
        if (action === 'resume') return enter();
        account();
        if (recoveryCode) showCode(recoveryCode);
        return;
      }
      const { returning, playerId, canMigrate } = rememberedPlayer(context);
      field('id').value = playerId ?? '';
      field('create').hidden = returning;
      field('migrate').hidden = true;
      show();
      if (canMigrate) await transferNotice();
      else if (returning) status.textContent = 'Recover your existing identity to reopen your online save.';
    }
    field('continue').onclick = enter;
    for (const action of ['create', 'migrate', 'recover', 'retry']) {
      field(action).onclick = () => run(() => connect(action === 'retry' ? 'resume' : action));
    }
    const locks = window.navigator.locks;
    if (!locks) {
      reject(new SessionError('Use HTTPS and a browser that supports Web Locks.'));
      return;
    }
    locks.request('crystal.multiplayer.session', { ifAvailable: true }, async lock => {
      if (!lock) {
        field('agree').hidden = true;
        field('options').hidden = false;
        field('retry').onclick = () => window.location.reload();
        field('recovery').hidden = true;
        status.textContent = 'Online play is open in another tab. Close it and retry, or play locally.';
        show();
        return;
      }
      try {
        offerBackups(context, field('files'));
        field('backups').hidden = !field('files').childElementCount;
      } catch { /* The session check reports unavailable storage. */ }
      let accepted = false;
      try { accepted = context.localStorage.getItem(noticeKey) === 'accepted'; } catch { /* Show choices. */ }
      if (accepted) await acceptNotice();
      else show();
      await new Promise(() => {});
    }).catch(reject);
  });
}
