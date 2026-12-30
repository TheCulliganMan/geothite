const PLAYER_KEY = 'crystal.multiplayer.player_id';
const TOKEN_KEY = 'crystal.multiplayer.token';
const CREDENTIAL_KEY = 'crystal.multiplayer.credentials';
const ATTEMPT_KEY = 'crystal.multiplayer.exchange';
const codePattern = /^[A-Za-z0-9_-]{43}$/;

function hostedSocket(url) {
  const origin = new URL(url);
  return (origin.protocol === 'https:' ? 'wss://' : 'ws://') + origin.host + '/v1/ws';
}

function validPlayerId(value) {
  return typeof value === 'string' && /^[1-9][0-9]{0,19}$/.test(value)
    && BigInt(value) <= 18446744073709551615n;
}

// Standalone development tools still use signed fixtures and custom transports.
// The public player always takes the cookie path below, before reading them.
export function prepareSession({ url, localStorage, sessionStorage, crypto, now = () => Date.now() / 1000 }) {
  url = new URL(url);
  if (url.searchParams.get('multiplayer') === 'meshtastic') {
    return { playerId: 'meshtastic', url };
  }
  if (url.searchParams.get('multiplayer') === 'off') {
    return { playerId: 'local', url };
  }
  const server = new URL(url.searchParams.get('multiplayer_server')
    ?? `${url.protocol === 'https:' ? 'wss:' : 'ws:'}//${url.host}/v1/ws`);
  if (!['ws:', 'wss:'].includes(server.protocol) || server.username || server.password || server.hash) {
    throw new Error('The multiplayer server must be a WebSocket URL without embedded credentials or a fragment.');
  }
  let saved = null;
  // A damaged tab cache must not hide a valid persistent credential or prevent
  // online startup. Explicit invites still go through full validation below.
  for (const storage of [sessionStorage, localStorage]) {
    try {
      const candidate = JSON.parse(storage.getItem(CREDENTIAL_KEY) ?? 'null');
      if (candidate?.server === server.href && typeof candidate.token === 'string' && candidate.token) {
        saved = candidate;
        break;
      }
    } catch { /* Try the next credential store. */ }
  }
  const token = url.searchParams.get('token')
    ?? (saved?.server === server.href ? saved.token : null);
  const explicitId = url.searchParams.get('player_id');
  let playerId = explicitId;
  if (token) {
    // This only selects the local save slot. The server verifies the signature
    // and binds the WebSocket hello to this identity before accepting a player.
    let claims;
    try {
      const parts = token.split('.');
      if (parts.length !== 2) throw new Error();
      claims = JSON.parse(atob(parts[0].replace(/-/g, '+').replace(/_/g, '/')));
    } catch {
      throw new Error('This multiplayer invite is invalid. Open a new signed invite.');
    }
    if (!Number.isFinite(claims.expires_at) || claims.expires_at <= now()) {
      throw new Error('This multiplayer invite has expired. Open a new invite.');
    }
    if (typeof claims.user_id !== 'string' || !claims.user_id.startsWith('player-') || !validPlayerId(claims.user_id.slice(7))) {
      throw new Error('Browser invites must identify a player with a nonzero numeric ID.');
    }
    playerId = claims.user_id.slice(7);
    if (explicitId && explicitId !== playerId) {
      throw new Error('This invite belongs to a different player than the player_id in the URL.');
    }
  }
  if (explicitId && !validPlayerId(explicitId)) throw new Error('The player ID is invalid.');
  playerId ??= sessionStorage.getItem(PLAYER_KEY) ?? localStorage.getItem(PLAYER_KEY);
  if (!validPlayerId(playerId)) {
    const bytes = crypto.getRandomValues(new Uint32Array(2));
    playerId = ((BigInt(bytes[0]) << 32n) | BigInt(bytes[1]) | 1n).toString();
  }
  // Commit server and token together only after all invite validation succeeds.
  if (token) {
    sessionStorage.setItem(CREDENTIAL_KEY, JSON.stringify({ server: server.href, token }));
    localStorage.setItem(CREDENTIAL_KEY, JSON.stringify({ server: server.href, token }));
    sessionStorage.setItem(TOKEN_KEY, token);
  } else {
    sessionStorage.removeItem(CREDENTIAL_KEY);
    sessionStorage.removeItem(TOKEN_KEY);
  }
  sessionStorage.setItem(PLAYER_KEY, playerId);
  localStorage.setItem(PLAYER_KEY, playerId);
  url.searchParams.delete('token');
  return { playerId, url, hasToken: Boolean(token) };
}

export async function startOnlineSession(context) {
  // Invoke fetch without the session object as its Web IDL receiver.
  const { fetch } = context;
  const url = new URL(context.url);
  const mode = url.searchParams.get('multiplayer');
  const hosted = () => {
    const online = mode === 'on';
    const view = !context.pixelsOnly && url.searchParams.get('view') === '3d' ? '3d' : '2d';
    const webgl = view === '3d' && url.searchParams.get('renderer') === 'webgl';
    url.search = '?multiplayer=' + (online ? 'on' : 'off') + '&view=' + view;
    if (webgl) url.searchParams.set('renderer', 'webgl');
    url.hash = '';
    if (!online) return { playerId: 'local', url };
    return openHostedSession(context, url);
  };
  if (context.publicPlayer || context.pixelsOnly) return hosted();
  if (mode === 'off' || mode === 'meshtastic' || url.searchParams.has('multiplayer_server')) {
    return prepareSession(context);
  }
  const response = await fetch('/v1/status', { cache: 'no-store', signal: AbortSignal.timeout(15_000) });
  if (!response.ok) throw new Error('The multiplayer server is unavailable. Please reload shortly.');
  const status = await response.json();
  if (status.sessionMode === 'cookie') return hosted();
  let session = prepareSession(context);
  if (status.authRequired && !session.hasToken) {
    const registration = await fetch('/v1/session', {
      method: 'POST', cache: 'no-store', signal: AbortSignal.timeout(15_000),
    });
    if (!registration.ok) throw new Error('Unable to start your online session. Please reload shortly.');
    const { token } = await registration.json();
    if (typeof token !== 'string' || !token) throw new Error('The server returned an invalid player session.');
    const url = new URL(session.url);
    url.searchParams.delete('player_id');
    url.searchParams.set('token', token);
    session = prepareSession({ ...context, url });
  }
  return session;
}

async function openHostedSession(context, url) {
  const { openSessionControls } = await import('./session-controls.js?v=20261216-session');
  const session = await openSessionControls(context);
  return { ...session, url, hosted: true };
}

export async function postSession({ fetch }, body) {
  const response = await fetch('/v1/session', {
    method: 'POST', cache: 'no-store', credentials: 'same-origin', mode: 'same-origin', redirect: 'error',
    headers: { 'Content-Type': 'application/json', 'X-Geothite-Session': '1' },
    body: JSON.stringify(body), signal: AbortSignal.timeout(15_000),
  });
  if (response.status === 401 && body.action === 'resume') return null;
  if (!response.ok) {
    const message = {
      401: 'That session or recovery code is no longer valid. Try recovery with the latest code.',
      409: 'Another player is signed in. Return to that browser session before switching players.',
      410: 'The transfer period has ended. Use a recovery code to restore your player.',
      429: 'Too many requests. Please wait a few minutes before trying again.',
      503: 'Multiplayer is under maintenance. Your saves are still on this device.',
    }[response.status];
    throw new SessionError(message ?? 'Unable to start multiplayer. Try again or play locally.');
  }
  if (body.action === 'logout') {
    if (response.status !== 204) throw new SessionError('Could not confirm sign-out. Try again.');
    return;
  }
  const { playerId, expiresAt, migrationDeadline, recoveryCode } = await response.json();
  if (!validPlayerId(playerId) || !Number.isSafeInteger(expiresAt) ||
      (body.playerId && body.playerId !== playerId)) {
    throw new SessionError('Could not confirm the player ID. Your saves are unchanged.');
  }
  if (['recover', 'recoveryCode'].includes(body.action) && !codePattern.test(recoveryCode)) {
    throw new SessionError('No recovery code received. Generate a new code before signing out.');
  }
  return { playerId, expiresAt, migrationDeadline, recoveryCode };
}

export class SessionError extends Error {}

// Read only the credential pair bound to this server. A bare token lacks a
// server binding. An ID by itself is a hint for recovery, never authorization.
export function rememberedPlayer({ url, localStorage, sessionStorage }) {
  const server = hostedSocket(url);
  const ids = new Set();
  const credentials = new Set();
  let returning = false;
  for (const storage of [sessionStorage, localStorage]) {
    const id = storage.getItem(PLAYER_KEY);
    const stored = storage.getItem(CREDENTIAL_KEY);
    if (id || stored || storage.getItem(TOKEN_KEY)) returning = true;
    if (validPlayerId(id)) ids.add(id);
    if (!stored) continue;
    let pair;
    try { pair = JSON.parse(stored); } catch { continue; }
    if (pair?.server === server && typeof pair.token === 'string' && pair.token.length > 0 && pair.token.length <= 4096) {
      credentials.add(pair.token);
    }
  }
  if (ids.size > 1 || credentials.size > 1) {
    throw new SessionError('This tab and browser remember different players. Retry in a new tab or use recovery.');
  }
  const [playerId] = ids;
  const [token] = credentials;
  return { returning, playerId, canMigrate: Boolean(playerId && token), token };
}

// Save only the retry nonce. Never copy a recovery code or a bearer secret
// into another storage location, a link, a diagnostic or a Web Lock name.
function exchangeAttempt({ localStorage, crypto }, action, playerId) {
  const now = Date.now();
  let previous;
  try { previous = JSON.parse(localStorage.getItem(ATTEMPT_KEY)); } catch { /* Damaged nonce. */ }
  if (previous?.action === action && previous.playerId === playerId &&
      /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/.test(previous.attempt)
      && now >= previous.started && now - previous.started < 600_000) return previous.attempt;
  const attempt = crypto.randomUUID();
  localStorage.setItem(ATTEMPT_KEY, JSON.stringify({ action, playerId, attempt, started: now }));
  return attempt;
}

export async function confirmSession(context, action, recovery = {}) {
  let body = { action };
  const remembered = action === 'recover' ? null : rememberedPlayer(context);
  if (action === 'migrate') {
    if (!remembered.canMigrate) throw new SessionError('No matching credential found. Use a recovery code.');
    body = { action, playerId: remembered.playerId, token: remembered.token };
  } else if (action === 'recover') {
    if (!validPlayerId(recovery.playerId) || !codePattern.test(recovery.recoveryCode)) {
      throw new SessionError('Enter your numeric player ID and the full 43-character recovery code.');
    }
    body = { action, playerId: recovery.playerId, recoveryCode: recovery.recoveryCode };
  } else if (action === 'create' && remembered.returning) {
    throw new SessionError('This browser remembers an online player. Use recovery to keep your identity.');
  }
  if (body.playerId) body.attempt = exchangeAttempt(context, action, body.playerId);
  const session = await postSession(context, body);
  if (!session) return null;
  if (action === 'resume' && remembered.playerId && session.playerId !== remembered.playerId) {
    throw new SessionError('The signed-in player differs from the saved player. Your saves are unchanged.');
  }
  if (action !== 'resume') {
    const confirmed = await postSession(context, { action: 'resume' });
    if (confirmed?.playerId !== session.playerId) {
      throw new SessionError('Could not confirm your session. Allow first-party cookies and try again.');
    }
  }
  const stores = [context.localStorage, context.sessionStorage];
  const server = hostedSocket(context.url);
  for (const storage of stores) storage.setItem(PLAYER_KEY, session.playerId);
  for (const storage of stores) {
    let existing;
    try { existing = JSON.parse(storage.getItem(CREDENTIAL_KEY)); } catch { /* Obsolete damaged cache. */ }
    if (existing?.server && existing.server !== server) continue;
    storage.removeItem(CREDENTIAL_KEY);
    storage.removeItem(TOKEN_KEY);
  }
  context.localStorage.removeItem(ATTEMPT_KEY);
  return session;
}

export async function runWithPlayerLock(locks, playerId, start) {
  if (!locks) throw new Error('Open the game over HTTPS in a browser that supports Web Locks.');
  await locks.request(`crystal.game.player-${playerId}`, { ifAvailable: true }, async lock => {
    if (!lock) throw new Error('This player is already open in another tab. Close that tab, then reload here.');
    await start();
    // Keep ownership for the lifetime of the page, including while WASM's
    // event loop runs after initialization returns. Closing the tab releases it.
    await new Promise(() => {});
  });
}
