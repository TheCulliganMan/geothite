import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import {
  existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { cleanNorthstarWeb } from '../tools/clean-northstar-web.mjs';

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'northstar-stage-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const root = join(dir, 'site');
  function put(name, content = name) {
    const file = join(root, name);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
  }
  put('index.html', readFileSync(new URL('./northstar/index.html', import.meta.url)));
  put('player.html', readFileSync(new URL('./index.html', import.meta.url)));
  return { root, dir, put };
}

test('hosted staging removes obsolete apps and gzip copies, leaving player and data files', t => {
  const { root, put } = fixture(t);
  const hash = 'a'.repeat(64);
  const old = [
    'flygon.html', 'flygon.css', 'flygon.js', 'flygon-worker.js', 'flygon-input-context.js',
    'flygon-view-worker-' + hash + '.js', 'flygon-' + hash + '.js', 'flygon-dataset.json',
    'flygon-release.json', 'flygon-dev.json', 'flygon-conditioning-fast.json',
    'flygon/crystal_flygon.js', 'flygon/crystal_flygon_bg.wasm', 'flygon/crystal_flygon-' + hash + '.wasm',
    'FLYGON.md', 'FLYGON-ATTRIBUTION.md', 'northstar/guide.pdf', 'northstar/dex-sounds.js',
    'northstar/atlas/index.html', 'northstar/studio/index.html',
  ].flatMap(path => [path, path + '.gz']);
  old.push('flygon-config.json.gz');
  const keep = [
    'gamepad-controls.js', 'touch-controls.js.gz', 'game-gestures.js', 'crystal-bevy.js',
    'asset-progress.js', 'northstar/home.js', 'northstar/sounds/index.html', 'pokedex/app.js',
    'crystal-bevy-voxel-' + hash + '.wasm', 'open-people-' + hash + '.json.gz',
    'terrain-worker-' + hash + '.js', 'actor-worker-' + hash + '.js',
    'core-modular.browser.crystalpack', 'downloads/terminal/current.txt', 'saves/my.crystalsave',
    'flygon-data/graph.bin', 'flygon-notes.json', 'northstar/studio/custom.txt',
  ];
  for (const file of [...old, ...keep]) put(file);
  const cli = fileURLToPath(new URL('../tools/clean-northstar-web.mjs', import.meta.url));
  execFileSync(process.execPath, [cli, root]);
  for (const file of [...old, 'flygon', 'northstar/atlas']) {
    assert.equal(existsSync(join(root, file)), false, file);
  }
  cleanNorthstarWeb(root);
  for (const file of keep) assert.equal(readFileSync(join(root, file), 'utf8'), file);
});

test('cleanup rejects unverified output before touching a file', t => {
  const { root, put } = fixture(t);
  put('flygon.js');
  put('player.html', '<html></html>');
  assert.throws(() => cleanNorthstarWeb(root), /staged Northstar/);
  put('player.html', readFileSync(new URL('./index.html', import.meta.url)));
  put('index.html', '<html></html>');
  assert.throws(() => cleanNorthstarWeb(root), /staged Northstar/);
  assert.equal(readFileSync(join(root, 'flygon.js'), 'utf8'), 'flygon.js');
});

test('a staged player keeps its own versioned inputs', t => {
  const { root, put } = fixture(t);
  const input = 'flygon-input-context-' + 'c'.repeat(64) + '.js';
  put('player.html', '<script id="game-client" src="./' + input + '"></script>');
  put(input);
  put(input + '.gz');
  put('flygon.js');
  cleanNorthstarWeb(root);
  assert.ok(!existsSync(join(root, 'flygon.js')));
  for (const name of [input, input + '.gz']) assert.ok(existsSync(join(root, name)));
});

test('root, app, companion and individual file links never lead cleanup outside the output', t => {
  const { root, dir, put } = fixture(t);
  const linked = join(dir, 'external');
  mkdirSync(linked);
  for (const file of ['guide.pdf', 'index.html', 'crystal_flygon_bg.wasm']) {
    writeFileSync(join(linked, file), 'external');
  }
  const alias = join(dir, 'alias');
  symlinkSync(root, alias, 'junction');
  assert.throws(() => cleanNorthstarWeb(alias), /staged Northstar/);
  symlinkSync(linked, join(root, 'flygon'), 'junction');
  symlinkSync(linked, join(root, 'northstar'), 'junction');
  cleanNorthstarWeb(root);
  assert.equal(readFileSync(join(linked, 'guide.pdf'), 'utf8'), 'external');
  unlinkSync(join(root, 'northstar'));
  mkdirSync(join(root, 'northstar'));
  symlinkSync(linked, join(root, 'northstar/atlas'), 'junction');
  put('northstar/home.js');
  const file = join(root, 'flygon.js');
  if (process.platform !== 'win32') symlinkSync(join(linked, 'guide.pdf'), file);
  cleanNorthstarWeb(root);
  if (process.platform !== 'win32') assert.ok(lstatSync(file).isSymbolicLink());
  assert.ok(lstatSync(join(root, 'flygon')).isSymbolicLink());
  assert.ok(lstatSync(join(root, 'northstar/atlas')).isSymbolicLink());
  for (const name of ['guide.pdf', 'index.html', 'crystal_flygon_bg.wasm']) {
    assert.equal(readFileSync(join(linked, name), 'utf8'), 'external');
  }
});
