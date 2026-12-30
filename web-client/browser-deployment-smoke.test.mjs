import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { inspectPlayer, inspectShell, verifyBundle } from '../tools/browser-deployment-smoke.mjs';

const base = new URL('https://game.example/');
const player = '/player.html?multiplayer=off&view=2d';
const frame = '<iframe data-section="play" src="' + player + '"></iframe>';
const docker = readFileSync(new URL('../Dockerfile', import.meta.url), 'utf8').replace(/\\\r?\n\s*/g, ' ');

function documentFor(t, html) {
  const { window } = new JSDOM(html, { url: base.href });
  t.after(() => window.close());
  return window.document;
}

test('deployment requires the shell and exactly one active play frame', t => {
  const doc = documentFor(t, '<html data-northstar data-pixels-only><body data-section="play">' + frame);
  assert.deepEqual(inspectShell(doc), { pixelsOnly: true, release: false, player: new URL(player, base).href });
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
  assert.deepEqual(inspectPlayer(doc), { pixelsOnly: true, release: false, view: '2d' });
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

test('production stages separate graphical clients, 3D workers, models and audio', () => {
  assert.match(docker, /docker-cargo web-renderer --profile web-release/);
  assert.match(docker, /docker-cargo web-audio --profile web-release/);
  assert.match(docker, /web-voxel --profile web-release; bind crystal-bevy-voxel crystal-bevy/);
  assert.match(docker, /web-voxel --features browser-webgpu --profile web-release; bind crystal-bevy-webgpu crystal-bevy/);
  for (const role of ['actor', 'terrain']) assert.ok(docker.includes('bind crystal-' + role + '-worker'));
  for (const asset of ['models', 'people']) assert.ok(docker.includes('/out/web/open-' + asset + '.json'));
  assert.doesNotMatch(docker, /crystal-flygon|CRYSTAL_NORTHSTAR_2D=1/);
  assert.match(docker, /CRYSTAL_NORTHSTAR_RELEASE=1/);
  assert.match(docker, /sh tools\/stage-northstar\.sh .*sh tools\/version-browser-bundle\.sh .*node tools\/northstar-release\.mjs check \/out\/web/s);
  assert.match(docker, /COPY --link --from=site .*\/out\/web \/srv\/crystal\/web/);
});

test('production requires external inputs and derives both packs from the same release', () => {
  const compose = readFileSync(new URL('../docker-compose.production.yml', import.meta.url), 'utf8');
  assert.match(compose, /game_content: \.\/content-packs/);
  assert.match(compose, /northstar_content: .*NORTHSTAR_CONTENT:\?/);
  assert.match(compose, /--northstar-healthcheck/);
  assert.doesNotMatch(compose, /flygon|:\/srv\/crystal\/web/i);
  assert.match(docker, /from=game_content,target=\/packs\b/);
  assert.match(docker, /from=northstar_content,target=\/content\b/);
  assert.match(docker, /northstar-release\.json"\)\.edition/);
  assert.match(docker, /cp "\/packs\/\$edition\.crystalpack" "\$CRYSTAL_SOURCE_PACK"/);
  assert.match(docker, /CRYSTAL_HOSTED_PACK="\/packs\/\$edition\.hosted\.crystalpack"/);
  assert.match(docker, /CRYSTAL_SOURCE_PACK=\/out\/input\/core-modular\.browser\.crystalpack/);
  assert.match(docker, /CRYSTAL_SOURCE_PACK=\/srv\/crystal\/input\/core-modular\.browser\.crystalpack/);
  assert.match(docker, /node tools\/northstar-policy\.mjs \/out\/web \/out\/input\/policy\.json/);
  assert.match(docker, /--record \/out\/input\/release\.json \/out\/input\/policy\.json \/out\/crystal-web-server/);
  assert.doesNotMatch(docker, /\/out\/web\/core-modular|web-client\/\*\.(js|css)/);
  assert.match(docker, /CRYSTAL_NORTHSTAR_UPDATES=\/content\/downloads\/updates/);
});
