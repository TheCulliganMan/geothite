// One approval for the campaign pair, the 2D web client and all three downloads.
// Work from a fresh private staging directory. Nothing here modifies a save.
import assert from 'node:assert/strict';
import { createHash, createPublicKey, verify } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { lstat, readFile, readdir } from 'node:fs/promises';
import { join, posix } from 'node:path';
import { createGunzip } from 'node:zlib';

export const release = JSON.parse(await readFile(new URL('./northstar-release.json', import.meta.url)));
export const installers = {
  linux: 'Northstar-Linux-x86_64.run',
  macos: 'Northstar-macOS.pkg',
  windows: 'Northstar-Windows.exe',
};
const publicKey = createPublicKey({
  format: 'der', type: 'spki',
  key: Buffer.from('302a300506032b6570032100930d10b22be07279833860323829f49ff79bd8100b18cc21f09197263a710ff7', 'hex'),
});
const digest = /^[a-f0-9]{64}$/;
const sha = data => createHash('sha256').update(data).digest('hex');

async function streamHash(source) {
  const hash = createHash('sha256');
  for await (const block of source) hash.update(block);
  return hash.digest('hex');
}

async function requireFile(path) {
  const info = await lstat(path);
  assert.ok(info.isFile() && info.size, 'Expected a nonempty file at ' + path);
}

export async function fileHash(path) {
  await requireFile(path);
  return streamHash(createReadStream(path));
}

export function validateRelease(plan) {
  assert.match(plan.edition, /^minnesota-[a-z0-9-]+$/);
  assert.match(plan.previousRelease, /^northstar-[a-z0-9-]+$/);
  for (const field of ['version', 'previousVersion']) {
    assert.ok(Number.isSafeInteger(plan[field]) && /^[1-9]\d{9}$/.test(String(plan[field])));
  }
  assert.ok(plan.version > plan.previousVersion, 'Release numbers must increase');
  for (const field of ['raw', 'hosted', 'content', 'previousPack', 'previousChecksums', 'previousWindowsClient']) {
    assert.match(plan[field], digest);
  }
  assert.notEqual(plan.raw, plan.hosted, 'Desktop and hosted archives must be distinct');
}

validateRelease(release);

export function readUpdate(bytes, platform) {
  const name = platform + '.signed';
  const body = bytes.subarray(64);
  if (bytes.length > 4096 || !verify(null, body, publicKey, bytes.subarray(0, 64))) {
    throw new Error('Invalid signature: ' + name);
  }
  const update = JSON.parse(body);
  assert.equal(update.platform, platform, name);
  assert.equal(update.version, release.version, 'Wrong desktop version in ' + name);
  assert.ok(Array.isArray(update.files) && update.files.length === (platform === 'macos' ? 5 : 2), name);
  for (const hash of update.files) assert.match(hash, digest);
  assert.equal(update.files[1], release.raw, 'Wrong game pack in ' + name);
  assert.match(update.installer, digest);
  return update;
}

export async function checkInstallers(directory, archived = false) {
  const bytes = await readFile(join(directory, 'SHA256SUMS.txt'));
  if (archived) assert.equal(sha(bytes), release.previousChecksums, 'Wrong previous installer archive');
  const sums = bytes.toString('utf8').trimEnd().split(/\r?\n/);
  assert.equal(sums.length, 3, 'Expected exactly three desktop checksums');
  const hashes = {};
  for (const [platform, name] of Object.entries(installers)) {
    hashes[platform] = await fileHash(join(directory, name));
    assert.ok(sums.includes(hashes[platform] + '  ' + name), 'Wrong checksum for ' + name);
  }
  return hashes;
}

async function checkDesktop(directory) {
  const updates = join(directory, 'updates');
  const hashes = await checkInstallers(directory);
  const blobs = new Set([release.previousPack]);
  for (const platform of Object.keys(installers)) {
    const item = readUpdate(await readFile(join(updates, platform + '.signed')), platform);
    assert.equal(hashes[platform], item.installer, 'Installer differs from signed update for ' + platform);
    for (const hash of item.files) blobs.add(hash);
  }
  for (const hash of blobs) assert.equal(await fileHash(join(updates, hash)), hash, 'Bad update blob ' + hash);
  await checkInstallers(join(directory, 'releases', release.previousRelease), true);
  return hashes;
}

// ServeDir can substitute precompressed files at any depth. Check the entire
// staged tree, rejecting links before reading their targets.
async function collectSidecars(root) {
  assert.ok((await lstat(root)).isDirectory(), 'Expected a local web directory');
  const sidecars = [];
  async function visit(directory) {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      if (entry.isDirectory()) await visit(path);
      else {
        assert.ok(entry.isFile(), 'Unexpected entry in web directory: ' + path);
        assert.ok(directory === root || !entry.name.endsWith('.wasm'), 'Unexpected nested WASM: ' + path);
        if (entry.name.endsWith('.gz')) sidecars.push(path);
      }
    }
  }
  await visit(root);
  return sidecars;
}

async function checkBrowserAssets(root, home, player) {
  // These modules and media load dynamically. Optional 3D and TUI imports
  // are deliberately absent from the production image.
  const assets = new Set([
    'server-clock.js', 'cpu-worker-policy.js', 'gpu-shaders.js',
    'northstar/minnesota.mp4', 'northstar/cry.js', 'northstar/sounds.js',
    'pokedex/style.css', 'pokedex/app.js', 'pokedex/moves.html',
    'pokedex/state-fair.html', 'pokedex/state-fair.js',
  ]);
  for (let i = 0; i < 4; i++) assets.add('northstar/' + i + '.webp');
  // Follow the local page links and static ES module imports, ignoring
  // cache-busting query strings. Only accept names inside the staged site.
  function collect(text, directory) {
    const links = /\b(?:from\s+|src=|href=)["'](\.?\/(?:[\w-]+\/)*[\w.-]+\.(?:js|css|svg|png))(?:\?[^"']*)?["']/g;
    for (const [, link] of text.matchAll(links)) {
      assets.add(link.startsWith('/') ? link.slice(1) : posix.join(directory, link));
    }
  }
  collect(home, '.');
  collect(player, '.');
  for (const name of assets) {
    const path = join(root, name);
    await requireFile(path);
    if (name.endsWith('.js')) collect(await readFile(path, 'utf8'), posix.dirname(name));
  }
}

export async function checkSite(root) {
  const sidecars = await collectSidecars(root);
  const read = name => readFile(join(root, name), 'utf8');
  const home = await read('index.html');
  const player = await read('player.html');
  assert.match(home, /<html\b[^>]*\bdata-pixels-only\b/);
  assert.match(home, /\/northstar\/home\.js/);
  assert.doesNotMatch(home, /href="#play\/(?:3d|tui)"|id="open-menu" hidden/);
  for (const name of Object.values(installers)) {
    const link = 'href="/downloads/' + name + '?v=' + release.version + '"';
    assert.ok(home.includes(link), 'Missing versioned installer link for ' + name);
  }
  assert.match(player, /<html\b[^>]*\bdata-pixels-only\b/);
  assert.match(player, /id="game-client"/);
  assert.match(player, /id="view-navigation" hidden><\/nav>/);
  await checkBrowserAssets(root, home, player);
  assert.match(await read('tui/index.html'), /url=\/#play\/2d/);
  const redirects = await readdir(join(root, 'tui'));
  assert.ok(redirects.every(name => name === 'index.html' || name === 'index.html.gz'));
  const manifest = JSON.parse(await read('renderer-bundles.json'));
  assert.deepEqual(Object.keys(manifest), ['webgl']);
  const { module, binary } = manifest.webgl;
  assert.match(module, /^\.\/crystal-bevy-[a-f0-9]{64}\.js$/);
  assert.equal(binary, module.replace(/\.js$/, '.wasm'));
  const selector = player.match(/\.\/(renderer-bundle-([a-f0-9]{64})\.js)/);
  assert.ok(selector, 'Missing content-addressed renderer selector');
  const selectorSource = await read(selector[1]);
  assert.equal(sha(selectorSource), selector[2]);
  assert.ok(selectorSource.includes(module) && selectorSource.includes(binary));
  const worker = player.match(/\.\/audio-worker-([a-f0-9]{64})\.js/);
  assert.ok(worker, 'Missing versioned audio worker');
  const audio = './crystal-audio-' + worker[1];
  const source = await read(worker[0]);
  for (const suffix of ['.js', '.wasm']) assert.ok(source.includes(audio + suffix));
  for (const [stem, name] of [[module.slice(0, -3), 'crystal-bevy'], [audio, 'crystal-audio']]) {
    const glue = await read(stem + '.js');
    assert.ok(glue.includes(stem.slice(2) + '.wasm'), 'Mismatched WASM import for ' + name);
    const hash = createHash('sha256').update(glue.replaceAll(stem.slice(2) + '.wasm', name + '_bg.wasm'));
    for await (const block of createReadStream(join(root, stem + '.wasm'))) hash.update(block);
    if (name === 'crystal-audio') {
      hash.update(source.replaceAll(audio + '.js', './crystal-audio.js')
        .replaceAll(audio + '.wasm', './crystal-audio_bg.wasm'));
    }
    assert.equal(stem, './' + name + '-' + hash.digest('hex'), 'Bundle digest mismatch for ' + name);
  }
  const files = await readdir(root);
  assert.deepEqual(files.filter(name => name.endsWith('.wasm')).sort(),
    [binary.slice(2), audio.slice(2) + '.wasm'].sort());
  assert.ok(!files.some(name => /^(?:open-(models|people)\.json|install\.sh|flygon)/i.test(name)));
  assert.ok(!(await readdir(join(root, 'downloads'))).includes('terminal'));
  const dex = await read('pokedex/index.html');
  assert.match(dex, /id="guide-page"/);
  // Existing exports can retain versioned media and catalog URLs.
  const catalog = dex.match(/href="\/(pokedex\/(?:releases\/[\w-]+\/)?pokedex\.json)"/);
  assert.ok(catalog, 'Missing local Pokédex catalog link');
  await requireFile(join(root, catalog[1]));
  const explorer = await read('northstar/sounds/index.html');
  const recordings = new Set([...explorer.matchAll(/data-file="(Recordings\/[\w-]+\.js)"/g)].map(m => m[1]));
  assert.ok(recordings.size, 'Empty Sound Explorer');
  const available = await readdir(join(root, 'northstar/sounds/Recordings'));
  const tracks = available.filter(name => !name.endsWith('.gz')).map(name => 'Recordings/' + name);
  assert.deepEqual(new Set(tracks), recordings, 'Recording set mismatch');
  for (const path of recordings) await requireFile(join(root, 'northstar/sounds', path));
  const raw = 'core-modular.browser.crystalpack';
  assert.equal(await fileHash(join(root, raw)), release.raw, 'Wrong desktop pack');
  const hosted = process.env.CRYSTAL_HOSTED_PACK || join(root, 'realtime-clock.browser.crystalpack');
  assert.equal(await fileHash(hosted), release.hosted, 'Wrong hosted pack');
  const packages = await checkDesktop(join(root, 'downloads'));
  for (const path of sidecars) {
    const hash = await streamHash(createReadStream(path).pipe(createGunzip()));
    assert.equal(hash, await fileHash(path.slice(0, -3)), 'Stale compressed asset ' + path);
  }
  return { ...release, binary, audio: audio + '.wasm', recordings: recordings.size, installers: packages };
}

if (import.meta.main) {
  const [action, root] = process.argv.slice(2);
  if (action !== 'check' || !root) throw new Error('Usage: node tools/northstar-release.mjs check WEB_ROOT');
  console.log(JSON.stringify(await checkSite(root)));
}
