// Check a disposable candidate's advertised pack and cookie-bound socket.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
const [base] = process.argv.slice(2);
assert.ok(base, 'usage: node tools/browser-online-smoke.mjs LOCAL_CANDIDATE_URL');
assert.ok(['localhost', '127.0.0.1', '[::1]'].includes(new URL(base).hostname), 'Use the isolated local candidate');
const browser = await chromium.launch({ headless: true });
try {
  const page = await browser.newPage();
  // The fresh profile stops at the online notice, before any WASM or game
  // data loads. Only the embedded player has permission to open a socket.
  await page.goto(new URL('/#play/multiplayer', base).href);
  const element = await page.waitForSelector('iframe[data-section="play"]');
  const player = await element.contentFrame();
  assert.ok(player, 'Missing player frame');
  await player.waitForSelector('#online-session[open] [data-agree]');
  const result = await player.evaluate(async () => {
    const status = await (await fetch('/v1/status')).json();
    const session = action => fetch('/v1/session', {
      method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Geothite-Session': '1' },
      credentials: 'same-origin', redirect: 'error', mode: 'same-origin', cache: 'no-store',
      body: JSON.stringify({ action }),
    });
    const created = await (await session('create')).json();
    const { playerId } = await (await session('resume')).json();
    if (typeof playerId !== 'string' || !/^[1-9][0-9]*$/.test(playerId) || playerId !== created.playerId || 'token' in created) {
      throw new Error('Browser session did not resume securely.');
    }
    const welcome = await new Promise((resolve, reject) => {
      const scheme = location.protocol === 'https:' ? 'wss:' : 'ws:';
      const socket = new WebSocket(`${scheme}//${location.host}/v1/ws`);
      const fail = message => { clearTimeout(timer); socket.close(); reject(new Error(message)); };
      const timer = setTimeout(() => fail('Online handshake timed out'), 15000);
      socket.onopen = () => socket.send(JSON.stringify({
        type: 'hello', protocol_version: status.protocolVersion,
        identity: { user_id: 'player-' + playerId, display_name: 'Browser Audit',
          world: { world_id: 'main', modpack: status.modpacks[0] } },
      }));
      socket.onmessage = event => {
        const message = JSON.parse(event.data);
        if (message.type === 'error') return fail('Online handshake rejected');
        clearTimeout(timer); socket.close();
        resolve({ type: message.type, modpack: status.modpacks[0].id });
      };
      socket.onerror = () => fail('Online socket failed');
    });
    if ((await session('logout')).status !== 204 || (await session('resume')).status !== 401) {
      throw new Error('Sign-out did not end the session.');
    }
    return welcome;
  });
  assert.equal(result.type, 'welcome');
  console.log(JSON.stringify(result));
} finally { await browser.close(); }
