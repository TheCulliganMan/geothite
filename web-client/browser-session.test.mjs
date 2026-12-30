import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { confirmSession, postSession, prepareSession, startOnlineSession, runWithPlayerLock } from './browser-session.js';

function storage(entries = {}) {
  const values = new Map(Object.entries(entries));
  return { getItem: key => values.get(key) ?? null, setItem: (key, value) => values.set(key, value), removeItem: key => values.delete(key) };
}
function context(url = 'https://game.test/') {
  return { url: new URL(url), localStorage: storage(), sessionStorage: storage(), crypto: globalThis.crypto, now: () => 1000 };
}
const signedToken = (id, expiry = 2000) => `${Buffer.from(JSON.stringify({ user_id: id, expires_at: expiry })).toString('base64url')}.signature`;

const verified = (playerId, extra = {}) => ({
  status: 200, ok: true,
  json: async () => ({ playerId, expiresAt: 1999999999, migrationDeadline: null, ...extra }),
});

test('public local startup ignores credentials and never reads storage or calls a session endpoint', async () => {
  for (const query of ['', '?multiplayer=off', '?multiplayer=meshtastic', '?token=secret&player_id=42&multiplayer_server=wss://other.test/']) {
    const session = await startOnlineSession({
      url: 'https://game.test/player.html' + query, pixelsOnly: true,
      get localStorage() { assert.fail('local play read multiplayer storage'); },
      fetch() { assert.fail('local play contacted multiplayer'); },
    });
    assert.equal(session.playerId, 'local');
    assert.equal(session.url.search, '?multiplayer=off&view=2d');
  }
});

test('a 3D request preserves the view and WebGL retry, but cannot choose another local identity', async () => {
  const session = await startOnlineSession({
    url: 'https://game.test/player.html?view=3d&renderer=webgl&player_id=42&token=bad&multiplayer_server=wss://other.test/#secret',
    publicPlayer: true,
    fetch() { assert.fail('contacted multiplayer'); },
  });
  assert.equal(session.url.href, 'https://game.test/player.html?multiplayer=off&view=3d&renderer=webgl');
  assert.equal(session.playerId, 'local');
});

test('public online entry requires notice and creation consent before selecting a first save slot', async t => {
  const { window } = new JSDOM(readFileSync(new URL('./index.html', import.meta.url), 'utf8'), {
    url: 'https://game.test/player.html?multiplayer=on&token=untrusted&player_id=1',
  });
  t.after(() => window.close());
  const { document } = window;
  const dialog = document.querySelector('#online-session');
  let shown;
  const visible = new Promise(resolve => { shown = resolve; });
  dialog.showModal = () => { dialog.open = true; shown(); };
  dialog.close = () => { dialog.open = false; };
  const calls = [];
  Object.defineProperty(window.navigator, 'locks', { value: {
    request: async (name, options, run) => {
      assert.equal(name, 'crystal.multiplayer.session');
      assert.equal(options.ifAvailable, true);
      return run({});
    },
  } });
  const started = startOnlineSession({
    ...context(window.location.href), window, document, pixelsOnly: true,
    fetch: async (url, options) => {
      const body = JSON.parse(options.body);
      calls.push(body);
      return calls.length === 1 ? { status: 401, ok: false } : verified('42');
    },
  });
  await Promise.race([visible, started]);
  assert.deepEqual(calls, []);
  dialog.querySelector('[data-agree]').click();
  await new Promise(setImmediate);
  assert.deepEqual(calls, [{ action: 'resume' }]);
  dialog.querySelector('[data-create]').click();
  await new Promise(setImmediate);
  assert.deepEqual(calls, [{ action: 'resume' }, { action: 'create' }, { action: 'resume' }]);
  dialog.querySelector('[data-continue]').click();
  const session = await started;
  assert.equal(session.playerId, '42');
  assert.equal(session.url.search, '?multiplayer=on&view=2d');
});

test('public migration retries the same browser attempt and clears only after cookie confirmation', async () => {
  const ctx = context();
  const id = '18446744073709551615';
  const pair = JSON.stringify({ server: 'wss://game.test/v1/ws', token: 'old-token' });
  for (const store of [ctx.localStorage, ctx.sessionStorage]) {
    store.setItem('crystal.multiplayer.player_id', id);
    store.setItem('crystal.multiplayer.credentials', pair);
    store.setItem('crystal.multiplayer.token', 'old-token');
    store.setItem('crystal.save.v1.saves/game-player-' + id + '.crystalsave', 'untouched');
  }
  const requests = [];
  ctx.fetch = async function (url, options) {
    assert.equal(this, undefined);
    assert.equal(url, '/v1/session');
    assert.equal(options.method, 'POST');
    assert.equal(options.redirect, 'error');
    assert.equal(options.credentials, 'same-origin');
    assert.equal(options.mode, 'same-origin');
    assert.equal(options.headers['Content-Type'], 'application/json');
    assert.equal(options.headers['X-Geothite-Session'], '1');
    const body = JSON.parse(options.body);
    requests.push(body);
    if (requests.length === 1) throw new Error('interrupted');
    if (body.action === 'resume' && requests.length === 3) return verified('1');
    return verified(id);
  };
  await assert.rejects(confirmSession(ctx, 'migrate'), /interrupted/);
  await assert.rejects(confirmSession(ctx, 'migrate'), /confirm/);
  assert.equal(ctx.localStorage.getItem('crystal.multiplayer.credentials'), pair);
  assert.equal((await confirmSession(ctx, 'migrate')).playerId, id);
  assert.deepEqual(requests.map(r => r.action), ['migrate', 'migrate', 'resume', 'migrate', 'resume']);
  assert.equal(requests[0].playerId, id);
  assert.equal(requests[0].token, 'old-token');
  assert.ok(requests[0].attempt);
  assert.equal(requests[0].attempt, requests[3].attempt);
  assert.deepEqual(requests[4], { action: 'resume' });
  for (const store of [ctx.localStorage, ctx.sessionStorage]) {
    assert.equal(store.getItem('crystal.multiplayer.player_id'), id);
    assert.equal(store.getItem('crystal.multiplayer.credentials'), null);
    assert.equal(store.getItem('crystal.multiplayer.token'), null);
    assert.equal(store.getItem('crystal.save.v1.saves/game-player-' + id + '.crystalsave'), 'untouched');
  }
});

test('foreign credentials, ambiguous IDs and precision loss never authorize a slot', async () => {
  const ctx = context();
  ctx.localStorage.setItem('crystal.multiplayer.credentials', JSON.stringify({ server: 'wss://other.test/v1/ws', token: 'other' }));
  ctx.localStorage.setItem('crystal.multiplayer.player_id', '42');
  ctx.fetch = () => assert.fail('unexpected session request');
  await assert.rejects(confirmSession(ctx, 'migrate'), /matching/);
  await assert.rejects(confirmSession(ctx, 'create'), /remembers/);
  ctx.sessionStorage.setItem('crystal.multiplayer.player_id', '22');
  await assert.rejects(confirmSession(ctx, 'resume'), /different players/);
  ctx.sessionStorage = storage();
  ctx.fetch = async () => verified('43');
  await assert.rejects(confirmSession(ctx, 'resume'), /differs/);
  for (const id of ['0', 42, '18446744073709551616']) {
    ctx.fetch = async () => verified(id);
    await assert.rejects(confirmSession(ctx, 'resume'), /player ID/);
  }
  assert.equal(ctx.localStorage.getItem('crystal.multiplayer.player_id'), '42');
});

test('cookie recovery confirms the player and does not persist recovery codes', async () => {
  const ctx = context();
  const recoveryCode = 'a'.repeat(43);
  const updated = 'b'.repeat(43);
  ctx.fetch = async (url, options) => {
    const request = JSON.parse(options.body);
    if (request.action === 'logout') return { ok: true, status: 204 };
    if (request.action === 'resume') return verified('42');
    assert.equal(request.action, 'recover');
    assert.equal(request.recoveryCode, recoveryCode);
    assert.ok(request.attempt);
    assert.ok(!ctx.localStorage.getItem('crystal.multiplayer.exchange').includes(recoveryCode));
    return verified('42', { recoveryCode: updated });
  };
  const recovered = await confirmSession(ctx, 'recover', { playerId: '42', recoveryCode });
  assert.equal(recovered.recoveryCode, updated);
  assert.equal(ctx.localStorage.getItem('crystal.multiplayer.exchange'), null);
  assert.equal(ctx.localStorage.getItem('crystal.multiplayer.player_id'), '42');
  await postSession(ctx, { action: 'logout' });
  assert.equal(ctx.localStorage.getItem('crystal.multiplayer.player_id'), '42');
});

test('signed invite selects its own save identity and removes token from URL', () => {
  const token = signedToken('player-42');
  const ctx = context(`https://game.test/?token=${token}`);
  ctx.localStorage.setItem('crystal.multiplayer.player_id', '99');
  const result = prepareSession(ctx);
  assert.equal(result.playerId, '42');
  assert.equal(ctx.sessionStorage.getItem('crystal.multiplayer.token'), token);
  assert.equal(ctx.sessionStorage.getItem('crystal.multiplayer.player_id'), '42');
  assert.equal(result.url.searchParams.has('token'), false);
});
test('reload retains token and player identity within the tab', () => {
  const ctx = context(`https://game.test/?token=${signedToken('player-42')}`);
  const first = prepareSession(ctx);
  ctx.url = first.url;
  assert.equal(prepareSession(ctx).playerId, '42');
});
test('rejects expired tokens and conflicting explicit identities', () => {
  assert.throws(() => prepareSession(context(`https://game.test/?token=${signedToken('player-42', 999)}`)), /expired/);
  assert.throws(() => prepareSession(context(`https://game.test/?token=${signedToken('player-42')}&player_id=99`)), /different player/);
});
test('new anonymous player is stable and uses a nonzero integer', () => {
  const ctx = context();
  const first = prepareSession(ctx);
  assert.ok(BigInt(first.playerId) > 0n);
  assert.equal(prepareSession(ctx).playerId, first.playerId);
});
test('duplicate tab never starts the game or changes its save identity', async () => {
  let started = false;
  const locks = { request: async (name, options, callback) => { assert.equal(name, 'crystal.game.player-42'); assert.equal(options.ifAvailable, true); return callback(null); } };
  await assert.rejects(runWithPlayerLock(locks, '42', () => { started = true; }), /already open/);
  assert.equal(started, false);
});
test('saved credentials are never forwarded to a different multiplayer server', () => {
  const ctx = context(`https://game.test/?token=${signedToken('player-42')}`);
  prepareSession(ctx);
  ctx.url = new URL('https://game.test/?multiplayer_server=wss://other.test/v1/ws');
  const result = prepareSession(ctx);
  assert.equal(result.hasToken, false);
  assert.equal(ctx.sessionStorage.getItem('crystal.multiplayer.token'), null);
});
test('a rejected invite cannot rebind a saved token to another server', () => {
  const ctx = context(`https://game.test/?token=${signedToken('player-42')}`);
  prepareSession(ctx);
  ctx.url = new URL('https://game.test/?multiplayer_server=wss://other.test/v1/ws&token=bad');
  assert.throws(() => prepareSession(ctx), /invalid/);
  ctx.url.searchParams.delete('token');
  assert.equal(prepareSession(ctx).hasToken, false);
});

test('online play obtains credentials without an invite and reuses them in a new tab', async () => {
  const ctx = context();
  let registrations = 0;
  ctx.fetch = async (url, options) => {
    if (url === '/v1/status') return { ok: true, json: async () => ({ authRequired: true }) };
    assert.equal(url, '/v1/session');
    assert.equal(options.method, 'POST');
    registrations++;
    return { ok: true, json: async () => ({ token: signedToken('player-42') }) };
  };
  assert.equal((await startOnlineSession(ctx)).playerId, '42');
  ctx.sessionStorage = storage();
  assert.equal((await startOnlineSession(ctx)).playerId, '42');
  assert.equal(registrations, 1);
});

test('online startup calls an unbound browser fetch without the session as its receiver', async () => {
  const ctx = context();
  const calls = [];
  ctx.fetch = async function (url) {
    // Window.fetch rejects a plain session object as its Web IDL receiver.
    assert.equal(this, undefined, "fetch must be called as a function, not context.fetch()");
    calls.push(url);
    return { ok: true, json: async () => url === '/v1/status'
      ? { authRequired: true } : { token: signedToken('player-42') } };
  };
  assert.equal((await startOnlineSession(ctx)).playerId, '42');
  assert.deepEqual(calls, ['/v1/status', '/v1/session']);
  assert.equal((await startOnlineSession(ctx)).playerId, '42');
  assert.equal(calls.length, 3);
});


test('damaged tab credentials recover from persistent storage without changing player identity', () => {
  const ctx = context(`https://game.test/?token=${signedToken('player-42')}`);
  prepareSession(ctx);
  ctx.url = new URL('https://game.test/');
  for (const damaged of ['{broken', '42', '{"server":"wss://game.test/v1/ws","token":42}']) {
    ctx.sessionStorage.setItem('crystal.multiplayer.credentials', damaged);
    const resumed = prepareSession(ctx);
    assert.equal(resumed.playerId, '42');
    assert.equal(resumed.hasToken, true);
  }
});

test('invalid credential caches and fragmented server URLs fail predictably', () => {
  const ctx = context();
  ctx.sessionStorage.setItem('crystal.multiplayer.credentials', '{broken');
  ctx.localStorage.setItem('crystal.multiplayer.credentials', '{broken');
  assert.equal(prepareSession(ctx).hasToken, false);
  ctx.url = new URL('https://game.test/?multiplayer_server=wss%3A%2F%2Fgame.test%2Fv1%2Fws%23fragment');
  assert.throws(() => prepareSession(ctx), /fragment/);
});
