import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cp, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import { gunzipSync } from 'node:zlib';
import test from 'node:test';

const run = promisify(execFile);
const root = path.resolve(import.meta.dirname, '..');

for (const { workers, shell } of [
  { workers: false, shell: false },
  { workers: true, shell: false },
  { workers: true, shell: true },
]) {
  test(`versioned bundles preserve WebGPU and matching workers=${workers} shell=${shell}`, async t => {
    const directory = await mkdtemp(path.join(os.tmpdir(), 'geothite-bundle-'));
    t.after(() => rm(directory, { recursive: true, force: true }));
    for (const file of await readdir(path.join(root, 'web-client'))) {
      if (file.endsWith('.js') || file === 'view-navigation.css') {
        await cp(path.join(root, 'web-client', file), path.join(directory, file));
      }
    }
    const player = shell ? 'player.html' : 'index.html';
    await cp(path.join(root, 'web-client/index.html'), path.join(directory, player));
    const home = path.join(root, 'web-client/northstar/index.html');
    if (shell) await cp(home, path.join(directory, 'index.html'));
    const tui = path.join(directory, 'tui');
    await cp(path.join(root, 'web-client/tui'), tui, { recursive: true });
    await writeFile(path.join(tui, 'ascii-mount.js'), 'export function mount() {}');
    await writeFile(path.join(tui, 'geothite.js'), "const binary = 'geothite_bg.wasm';");
    await writeFile(path.join(tui, 'geothite_bg.wasm'), 'test bytes for geothite');
    await run('sh', [path.join(root, 'tools/version-tui-bundle.sh'), tui]);
    assert.match(await readFile(path.join(tui, 'index.html'), 'utf8'), /\/tui\/browser-[a-f0-9]{64}\.js/);
    const modules = ['crystal-bevy', 'crystal-bevy-webgpu', 'crystal-audio'];
    if (workers) modules.push('crystal-terrain-worker', 'crystal-actor-worker');
    if (shell) {
      modules.push('crystal-bevy-voxel');
      for (const kind of ['models', 'people']) await writeFile(path.join(directory, 'open-' + kind + '.json'), kind);
    }
    for (const module of modules) {
      await writeFile(path.join(directory, `${module}.js`), `const binary = '${module}_bg.wasm';\n`);
      await writeFile(path.join(directory, `${module}_bg.wasm`), `test bytes for ${module}`);
    }
    await run('sh', [path.join(root, 'tools/version-browser-bundle.sh'), directory]);
    const files = await readdir(directory);
    const page = await readFile(path.join(directory, player), 'utf8');
    assert.match(page, /\.\/renderer-bundle-[a-f0-9]{64}\.js/);
    assert.match(page, /\.\/audio-worker-[a-f0-9]{64}\.js/);
    assert.match(page, /\.\/view-navigation-[a-f0-9]{64}\.js/);
    assert.match(page, /\/view-navigation-[a-f0-9]{64}\.css/);
    assert.equal(gunzipSync(await readFile(path.join(directory, player + '.gz'))).toString(), page);
    if (shell) {
      const original = await readFile(home);
      assert.deepEqual(await readFile(path.join(directory, 'index.html')), original);
      assert.deepEqual(gunzipSync(await readFile(path.join(directory, 'index.html.gz'))), original);
    }
    const manifest = JSON.parse(await readFile(path.join(directory, 'renderer-bundles.json'), 'utf8'));
    assert.deepEqual(Object.keys(manifest), shell ? ['webgl', 'voxel', 'webgpu'] : ['webgl', 'webgpu']);
    const selector = await readFile(path.join(directory, page.match(/renderer-bundle-[a-f0-9]{64}\.js/)[0]), 'utf8');
    assert.ok(selector.includes('const releaseBundles = ' + JSON.stringify(manifest) + ';'));
    if (shell) {
      assert.equal(manifest.webgl.models, undefined);
      for (const kind of ['models', 'people']) {
        const hash = createHash('sha256').update(kind).digest('hex');
        const url = './open-' + kind + '-' + hash + '.json';
        assert.equal(manifest.voxel[kind], url);
        assert.equal(manifest.webgpu[kind], url);
        assert.equal(gunzipSync(await readFile(path.join(directory, url + '.gz'))).toString(), kind);
      }
    }
    assert.notEqual(manifest.webgl.binary, manifest.webgpu.binary);
    for (const renderer of Object.values(manifest)) {
      for (const file of [renderer.module, renderer.binary]) {
        assert.ok(files.includes(file.slice(2)), `missing renderer asset ${file}`);
      }
      const glue = await readFile(path.join(directory, renderer.module), 'utf8');
      assert.ok(glue.includes(renderer.binary.slice(2)), 'glue must use its matching binary');
      const bytes = await readFile(path.join(directory, renderer.binary));
      assert.equal(renderer.digest, createHash('sha256').update(bytes).digest('hex'));
    }
    if (!workers) return;
    for (const name of ['terrain-worker-client', 'terrain-worker-bridge', 'actor-worker-bridge', 'cpu-worker-policy', 'gpu-shaders']) {
      const file = files.find(file => new RegExp(`^${name}-[a-f0-9]{64}\\.js$`).test(file));
      assert.ok(file && page.includes(`./${file}`), `page must load the versioned ${name}`);
    }
    for (const file of files.filter(file => /(?:worker|bridge|client|pool|lifecycle)-[a-f0-9]{64}\.js$/.test(file))) {
      const content = await readFile(path.join(directory, file), 'utf8');
      for (const [, reference] of content.matchAll(/['"]\.\/([^'"]+\.(?:js|wasm))['"]/g)) {
        assert.ok(files.includes(reference), `${file} refers to missing ${reference}`);
      }
      if (/^(?:cpu-worker-|terrain-worker-(?:client|bridge)-|actor-worker-bridge-)/.test(file)) {
        const digest = createHash('sha256').update(content).digest('hex');
        assert.ok(file.endsWith(`-${digest}.js`), `changed dependencies invalidated ${file}`);
      }
    }
  });
}
