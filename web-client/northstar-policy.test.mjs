import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { documentPolicy, writePolicy } from '../tools/northstar-policy.mjs';

test('3D worker and artwork routes stay public through their original paths only', async t => {
  const directory = await mkdtemp(join(tmpdir(), 'northstar-policy-'));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const root = join(directory, 'web');
  const policy = join(directory, 'policy.json');
  await mkdir(root);
  const hash = 'a'.repeat(64);
  const files = ['index.html', 'player.html', 'terrain-worker-' + hash + '.js',
    'actor-worker-' + hash + '.js', 'open-models-' + hash + '.json',
    'open-people-' + hash + '.json', 'crystal-bevy-voxel-' + hash + '.wasm'];
  for (const name of files) {
    await writeFile(join(root, name), 'asset');
    await writeFile(join(root, name + '.gz'), 'sidecar');
  }
  await writePolicy(root, policy);
  assert.deepEqual(JSON.parse(await readFile(policy)).files, files.map(name => '/' + name).sort());
});

test('the CSP pins final inline code without treating the recording catalog as script', () => {
  const policy = documentPolicy(
    '<script src="/northstar/home.js"></script><script type="application/json">[]</script>' +
    '<script type="module">start();\r\n</script><style>body{margin:0}</style>', '/player.html');
  const hash = text => createHash('sha256').update(text).digest('base64');
  assert.deepEqual(policy.scripts, [hash('start();\n')]);
  assert.deepEqual(policy.styles, [hash('body{margin:0}')]);
});

test('guide templates cannot bring scripts or executable links into the shell', () => {
  for (const html of ['<script>start()</script>', '<img onerror="run()">',
    '<a href="javascript:run()">Open</a>', '<iframe srcdoc="x"></iframe>']) {
    assert.throws(() => documentPolicy('<template>' + html + '</template>', '/pokedex/index.html'));
  }
  assert.doesNotThrow(() => documentPolicy(
    '<template><a href="/#play">Play</a><img src="/pokedex/card.png"></template>', '/pokedex/index.html'));
});

test('only explicitly configured shell pages request the analytics policy', () => {
  const tag = '<meta name="northstar-analytics" content="' + 'a'.repeat(32) + '">';
  assert.equal(documentPolicy(tag, '/index.html').analytics, true);
  assert.equal(documentPolicy(tag, '/player.html').analytics, undefined);
  assert.equal(documentPolicy('', '/index.html').analytics, undefined);
});
