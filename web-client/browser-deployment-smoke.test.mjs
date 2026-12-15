import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { inspectPlayer, inspectShell, verifyBundle } from '../tools/browser-deployment-smoke.mjs';

const base = new URL('https://game.example/');
const player = '/player.html?multiplayer=off&view=2d';
const frame = '<iframe data-section="play" src="' + player + '"></iframe>';

function documentFor(t, html) {
  const { window } = new JSDOM(html, { url: base.href });
  t.after(() => window.close());
  return window.document;
}

test('deployment requires the shell and exactly one active play frame', t => {
  const doc = documentFor(t, '<html data-northstar data-pixels-only><body data-section="play">' + frame);
  assert.deepEqual(inspectShell(doc), { pixelsOnly: true, player: new URL(player, base).href });
  doc.querySelector('iframe').hidden = true;
  assert.throws(() => inspectShell(doc), /active North Star player frame/);
  doc.body.innerHTML = frame + frame;
  assert.throws(() => inspectShell(doc), /active North Star player frame/);
  doc.body.innerHTML = frame + '<a href="/#play/3d">3D</a>';
  assert.throws(() => inspectShell(doc), /renderer link/);
  doc.body.replaceChildren();
  assert.throws(() => inspectShell(doc), /active North Star player frame/);
  assert.throws(() => inspectShell(documentFor(t, '<canvas id="crystal-canvas"></canvas>')), /shell/);
});

test('deployment distinguishes a loading frame, a ready player and startup failures', t => {
  const doc = documentFor(t, '<html data-pixels-only><body data-view="2d"><div id="loading"></div>' +
    '<dialog id="startup-error">Bad pack</dialog><canvas id="crystal-canvas"></canvas>' +
    '<nav id="view-navigation" hidden></nav><script id="game-client"></script>');
  assert.equal(inspectPlayer(doc), null);
  doc.querySelector('#loading').hidden = true;
  assert.deepEqual(inspectPlayer(doc), { pixelsOnly: true, view: '2d' });
  doc.querySelector('nav').innerHTML = '<a data-view="tui">Terminal</a>';
  assert.throws(() => inspectPlayer(doc), /renderer controls/);
  doc.querySelector('dialog').open = true;
  assert.throws(() => inspectPlayer(doc), /Bad pack/);
  assert.throws(() => inspectPlayer(documentFor(t, '<h1>404</h1>')), /Incomplete/);
});

test('deployment requires the selected versioned pair and a successful hosted pack response', () => {
  const stem = './crystal-bevy-' + 'b'.repeat(64);
  const bundle = { module: stem + '.js', binary: stem + '.wasm' };
  const responses = new Set([bundle.module, bundle.binary, '/realtime-clock.browser.crystalpack']
    .map(path => new URL(path, base).href));
  verifyBundle(bundle, responses, base);
  assert.throws(() => verifyBundle({ ...bundle, module: './crystal-bevy.js' }, responses, base), /Unversioned/);
  assert.throws(() => verifyBundle({ ...bundle, binary: './other.wasm' }, responses, base), /Mismatched/);
  for (const url of responses) {
    const missing = new Set(responses);
    missing.delete(url);
    assert.throws(() => verifyBundle(bundle, missing, base), /Missing successful response/);
  }
});
