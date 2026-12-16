import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { openPlayerSafety } from './player-safety.js';

const html = readFileSync(new URL('./index.html', import.meta.url), 'utf8');

test('safety settings submit an explicit target and only offer reports when enabled', async t => {
  const { window } = new JSDOM(html, { url: 'https://game.test/player.html' });
  t.after(() => window.close());
  const { document } = window;
  const dialog = document.querySelector('#safety-dialog');
  const field = name => dialog.querySelector('[data-' + name + ']');
  dialog.showModal = () => { dialog.open = true; };
  const requests = [];
  const state = { reports: false, blocked: [], muted: [], hidden: false };
  await openPlayerSafety({ document, playerId: '77', fetch: async (url, options) => {
    assert.equal(url, '/v1/safety');
    assert.equal(options.method, 'POST');
    assert.equal(options.credentials, 'same-origin');
    assert.equal(options.mode, 'same-origin');
    assert.equal(options.redirect, 'error');
    assert.equal(options.headers['X-Geothite-Session'], '1');
    assert.equal(options.headers['Content-Type'], 'application/json');
    const body = JSON.parse(options.body);
    requests.push(body);
    if (body.action === 'block') state.blocked = body.enabled ? [body.target] : [];
    return { ok: true, json: async () => ({ ...state }) };
  } });
  assert.deepEqual(requests, [{ action: 'read' }]);
  assert.ok(field('report').hidden);
  for (const id of ['player-77', '0', '18446744073709551616', '1.2', '42']) {
    field('target').value = id;
    field('target').dispatchEvent(new window.Event('input'));
    assert.equal(field('block').disabled, id !== '42');
  }
  state.reports = true;
  field('block').click();
  await new Promise(setImmediate);
  assert.deepEqual(requests[1], { action: 'block', enabled: true, target: 'player-42' });
  assert.equal(field('block').textContent, 'Unblock');
  assert.equal(field('report').hidden, false);
  field('reason').value = 'harassment';
  field('submit').click();
  await new Promise(setImmediate);
  assert.deepEqual(requests[2], { action: 'report', target: 'player-42', reason: 'harassment' });
});
