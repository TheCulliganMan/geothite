// Check the web release and the independently signed desktop downloads.
// Work from a fresh private staging directory. Nothing here modifies a save.
import assert from 'node:assert/strict';
import { createHash, createPublicKey, verify } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { lstat, readFile, readdir, realpath, writeFile } from 'node:fs/promises';
import { dirname, isAbsolute, join, posix, relative, sep } from 'node:path';
import { createGunzip } from 'node:zlib';
import { playerAssets, shellAssets, verifyWorldGuide, versionedClients } from './stage-northstar-client.mjs';
import { publishAgentGuide } from './stage-northstar-agent.mjs';
import { refreshStagedSite } from './refresh-northstar-dex-shell.mjs';

export const release = JSON.parse(await readFile(new URL('./northstar-release.json', import.meta.url)));
const { desktop } = release;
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
  assert.match(plan.desktop.previousRelease, /^northstar-[a-z0-9-]+$/);
  for (const channel of [plan, plan.desktop]) {
    for (const field of ['version', 'previousVersion']) {
      assert.ok(Number.isSafeInteger(channel[field]) && /^[1-9]\d{9}$/.test(String(channel[field])));
    }
    assert.ok(channel.version > channel.previousVersion, 'Release numbers must increase');
    assert.match(channel.raw, digest);
  }
  for (const field of ['hosted', 'content', 'rendererSha256']) assert.match(plan[field], digest);
  for (const field of ['checksums', 'previousPack', 'previousChecksums', 'previousWindowsClient']) {
    assert.match(plan.desktop[field], digest);
  }
  // The current 2D-only downloads predate the signed views field.
  if (plan.desktop.views !== undefined) {
    assert.deepEqual(plan.desktop.views, ['2d', '3d'], 'Invalid desktop renderer list');
  }
  for (const [platform, retained] of Object.entries(plan.desktop.retained ?? {})) {
    assert.ok(platform === 'windows' || platform === 'linux');
    assert.equal(retained.version, plan.desktop.previousVersion);
    assert.match(retained.rendererSha256, digest);
    assert.match(retained.manifestSha256, digest);
  }
  assert.equal(plan.raw, plan.desktop.raw, 'Browser and desktop must use the same source pack');
  assert.notEqual(plan.raw, plan.hosted, 'Source and hosted archives must be distinct');
}

validateRelease(release);

// Both staging and promotion compare this plan with all three signed manifests.
export function desktopPlan(platform) {
  return desktop.retained?.[platform] ?? desktop;
}

export function desktopHas3d() {
  return Object.keys(installers).every(platform => desktopPlan(platform).views?.includes('3d'));
}

export function readUpdate(bytes, platform) {
  const name = platform + '.signed';
  const body = bytes.subarray(64);
  if (bytes.length > 4096 || !verify(null, body, publicKey, bytes.subarray(0, 64))) {
    throw new Error('Invalid signature: ' + name);
  }
  const update = JSON.parse(body);
  assert.equal(update.platform, platform, name);
  const plan = desktopPlan(platform);
  if (plan !== desktop) assert.equal(sha(bytes), plan.manifestSha256, 'Changed retained update ' + name);
  assert.equal(update.version, plan.version, 'Wrong desktop version in ' + name);
  assert.deepEqual(update.views, plan.views, 'Wrong desktop views in ' + name);
  assert.ok(Array.isArray(update.files) && update.files.length === (platform === 'macos' ? 5 : 2), name);
  for (const hash of update.files) assert.match(hash, digest);
  assert.equal(update.files[1], desktop.raw, 'Wrong game pack in ' + name);
  assert.equal(update.rendererSha256, plan.rendererSha256 ?? release.rendererSha256, 'Unpaired browser renderer in ' + name);
  assert.equal(update.hosted, release.hosted, 'Unpaired hosted pack in ' + name);
  assert.match(update.installer, digest);
  return update;
}

export async function checkInstallers(directory, archived = false) {
  const bytes = await readFile(join(directory, 'SHA256SUMS.txt'));
  if (archived) assert.equal(sha(bytes), desktop.previousChecksums, 'Wrong previous installer archive');
  else assert.equal(sha(bytes), desktop.checksums, 'Wrong desktop checksum list');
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
  const archive = 'releases/' + desktop.previousRelease;
  const previous = await checkInstallers(join(directory, archive), true);
  // Retain verified digests so the release record can reuse them without
  // streaming the installers or their update blobs a second time.
  const downloads = new Map([
    ['downloads/SHA256SUMS.txt', desktop.checksums],
    ['downloads/' + archive + '/SHA256SUMS.txt', desktop.previousChecksums],
  ]);
  for (const [platform, name] of Object.entries(installers)) {
    downloads.set('downloads/' + name, hashes[platform]);
    downloads.set('downloads/' + archive + '/' + name, previous[platform]);
  }
  const blobs = new Set([desktop.previousPack]);
  for (const platform of Object.keys(installers)) {
    const bytes = await readFile(join(updates, platform + '.signed'));
    const item = readUpdate(bytes, platform);
    downloads.set('downloads/updates/' + platform + '.signed', sha(bytes));
    assert.equal(hashes[platform], item.installer, 'Installer differs from signed update for ' + platform);
    for (const hash of item.files) blobs.add(hash);
  }
  for (const hash of blobs) {
    assert.equal(await fileHash(join(updates, hash)), hash, 'Bad update blob ' + hash);
    downloads.set('downloads/updates/' + hash, hash);
  }
  return { hashes, downloads };
}

// ServeDir can substitute precompressed files at any depth. Check the entire
// staged tree, rejecting links before reading their targets.
async function publicFiles(root) {
  assert.ok((await lstat(root)).isDirectory(), 'Expected a local web directory');
  const files = [];
  async function visit(directory) {
    for (const entry of await readdir(join(root, directory), { withFileTypes: true })) {
      const path = posix.join(directory, entry.name);
      if (entry.isDirectory()) await visit(path);
      else {
        assert.ok(entry.isFile(), 'Unexpected entry in web directory: ' + path);
        files.push(path);
      }
    }
  }
  await visit('');
  return files;
}

async function checkBrowserAssets(root, home, player) {
  const allowed = new Set([
    ...playerAssets, ...shellAssets,
    ...(await verifyWorldGuide(join(root,'explorer'), release, process.env.CRYSTAL_SOURCE_COMMIT)).map(file => 'explorer/'+file),
    ...await publishAgentGuide(root,process.env.NORTHSTAR_MAP_DIR,true),
    'index.html', 'player.html', 'renderer-bundles.json', 'apple-touch-icon.png', 'favicon.ico',
    'northstar/index.html', 'northstar/icon.svg', 'northstar/minnesota.mp4',
    'northstar/sounds/index.html', 'tui/index.html', 'pokedex/index.html',
    'pokedex/style.css', 'pokedex/app.js', 'pokedex/moves.html',
    'pokedex/state-fair.html', 'pokedex/state-fair.js',
  ]);
  for (let i = 0; i < 4; i++) allowed.add('northstar/' + i + '.webp');
  // Dependencies must be present, but a page reference cannot grant permission
  // to publish arbitrary files.
  const assets = new Set(allowed);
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
  return allowed;
}

async function requirePrivatePath(root, path) {
  const location = relative(await realpath(root), await realpath(path));
  assert.ok(isAbsolute(location) || location === '..' || location.startsWith('..' + sep),
    'Expected a private path outside the web root');
}

// Reconstruct the exact input to the bundler's pair hash. Worker entry
// scripts participate in their ABI's identity alongside bindgen and WASM.
async function checkModule(root, allowed, name, stem, entry) {
  const path = stem.slice(2);
  const glue = await readFile(join(root, path + '.js'), 'utf8');
  assert.ok(glue.includes(path + '.wasm'), 'Mismatched WASM import for ' + name);
  const hash = createHash('sha256').update(glue.replaceAll(path + '.wasm', name + '_bg.wasm'));
  const decoded = createHash('sha256');
  for await (const block of createReadStream(join(root, path + '.wasm'))) {
    hash.update(block);
    decoded.update(block);
  }
  if (entry) {
    for (const suffix of ['.js', '.wasm']) assert.ok(entry.includes(stem + suffix));
    hash.update(entry.replaceAll(stem + '.js', './' + name + '.js')
      .replaceAll(stem + '.wasm', './' + name + '_bg.wasm'));
  }
  assert.equal(stem, './' + name + '-' + hash.digest('hex'), 'Bundle digest mismatch for ' + name);
  await requireFile(join(root, path + '.wasm.gz'));
  allowed.add(path + '.js');
  allowed.add(path + '.wasm');
  return decoded.digest('hex');
}

async function checkRendererAssets(root, allowed, player, read) {
  const manifest = JSON.parse(await read('renderer-bundles.json'));
  assert.deepEqual(Object.keys(manifest), ['webgl', 'voxel', 'webgpu']);
  const selector = player.match(/\.\/(renderer-bundle-([a-f0-9]{64})\.js)/);
  assert.ok(selector, 'Missing content-addressed renderer selector');
  const selectorSource = await read(selector[1]);
  assert.equal(sha(selectorSource), selector[2]);
  assert.ok(selectorSource.includes('const releaseBundles = ' + JSON.stringify(manifest) + ';'),
    'Renderer selector and manifest differ');
  allowed.add(selector[1]);
  for (const [key, name] of [
    ['webgl', 'crystal-bevy'], ['voxel', 'crystal-bevy-voxel'], ['webgpu', 'crystal-bevy-webgpu'],
  ]) {
    const { module, binary, digest: expected } = manifest[key];
    assert.match(module, new RegExp('^\\./' + name + '-[a-f0-9]{64}\\.js$'));
    assert.equal(binary, module.replace(/\.js$/, '.wasm'));
    const decoded = await checkModule(root, allowed, name, module.slice(0, -3));
    assert.equal(decoded, expected, 'Wrong decoded digest for ' + key);
  }
  assert.ok(player.includes('data-engine="' + manifest.webgl.digest + '"'), 'Wrong player engine digest');
  assert.equal(manifest.webgl.binary, './crystal-bevy-' + release.rendererSha256 + '.wasm',
    'Staged renderer does not match the signed desktop release');
  for (const field of ['models', 'people']) {
    const path = manifest.voxel[field];
    assert.equal(manifest.webgpu[field], path, 'Mismatched 3D artwork');
    assert.match(path, new RegExp('^\\./open-' + field + '-[a-f0-9]{64}\\.json$'));
    const hash = await fileHash(join(root, path));
    assert.equal(path, './open-' + field + '-' + hash + '.json', 'Wrong model digest for ' + field);
    await requireFile(join(root, path + '.gz'));
    allowed.add(path.slice(2));
  }

  // Check the dependency graph from page to leaf. Only the named modules
  // below are publishable, including when an import is conditional.
  let imports = player;
  for (const name of [...versionedClients, 'view-navigation.css'].reverse()) {
    const stem = name.split('.')[0];
    const extension = name.endsWith('.css') ? 'css' : 'js';
    const match = imports.match(new RegExp('/(' + stem + '-([a-f0-9]{64})\\.' + extension + ')'));
    assert.ok(match, 'Missing versioned player asset ' + name);
    const content = await read(match[1]);
    assert.equal(sha(content), match[2], 'Stale player dependency ' + name);
    allowed.add(match[1]);
    imports += '\n' + content;
  }
  let audio;
  for (const role of ['audio', 'terrain', 'actor']) {
    const worker = imports.match(new RegExp('\\./(' + role + '-worker-([a-f0-9]{64})\\.js)'));
    assert.ok(worker, 'Missing versioned worker ' + role);
    const name = role === 'audio' ? 'crystal-audio' : 'crystal-' + role + '-worker';
    const stem = './' + name + '-' + worker[2];
    const decoded = await checkModule(root, allowed, name, stem, await read(worker[1]));
    allowed.add(worker[1]);
    if (role === 'audio') {
      assert.ok(player.includes(worker[0] + "?csp=20261229-v2'"), 'Missing versioned audio worker CSP revision');
      assert.ok(player.includes('data-audio="' + decoded + '"'), 'Wrong player audio digest');
      audio = stem + '.wasm';
    }
  }
  return { binary: manifest.webgl.binary, renderers: manifest, audio };
}

// The source identifiers come from the builder. All SHA-256 values describe
// checked staging bytes. The record contains no host paths, credentials or keys.
async function recordRelease(root, files, downloads, summary, { output, policy, server }) {
  const { CRYSTAL_SOURCE_COMMIT: commit, CRYSTAL_SOURCE_TREE: tree } = process.env;
  for (const id of [commit, tree]) assert.match(id, /^(?!0+$)[a-f0-9]{40}(?:[a-f0-9]{24})?$/, 'Expected a full Git object ID');
  assert.equal(commit.length, tree.length, 'Mixed Git object formats');
  for (const path of [dirname(output), policy, server]) await requirePrivatePath(root, path);
  const policyBytes = await readFile(policy);
  const served = files.filter(file => !file.endsWith('.gz')).map(file => '/' + file).sort();
  assert.deepEqual(JSON.parse(policyBytes).files, served, 'Policy and staged files differ');
  const assets = Object.create(null);
  for (const name of files.sort()) {
    assets[name] = downloads.get(name) ?? await fileHash(join(root, name));
  }
  const record = {
    schema: 1,
    source: { commit, tree },
    release: summary,
    desktopSignerSpkiSha256: sha(publicKey.export({ type: 'spki', format: 'der' })),
    serverSha256: await fileHash(server),
    policySha256: sha(policyBytes),
    assetsSha256: sha(JSON.stringify(assets)),
    assets,
  };
  await writeFile(output, JSON.stringify(record) + '\n', { flag: 'wx', mode: 0o600 });
}

export async function checkSite(root, record) {
  const files = await publicFiles(root);
  const read = name => readFile(join(root, name), 'utf8');
  const home = await read('index.html');
  const player = await read('player.html');
  assert.match(home, /<html\b[^>]*\bdata-northstar-release\b/);
  assert.match(home, /\/northstar\/home\.js/);
  assert.doesNotMatch(home, /href="#play\/tui"|id="open-menu" hidden/);
  assert.equal(home.includes('class="download-views"'), desktopHas3d(),
    'Downloads must describe the signed desktop views');
  for (const [platform, name] of Object.entries(installers)) {
    const link = 'href="/downloads/' + name + '?v=' + desktopPlan(platform).version + '"';
    assert.ok(home.includes(link), 'Missing versioned installer link for ' + name);
  }
  assert.match(player, /<html\b[^>]*\bdata-northstar-release\b/);
  assert.match(player, /id="game-client"/);
  assert.doesNotMatch(player, /data-view="tui"/);
  for (const view of ['2d', '3d']) {
    assert.ok(home.includes('href="#play/' + view + '"') && player.includes('data-view="' + view + '"'),
      'Missing graphical view ' + view);
  }
  const allowed = await checkBrowserAssets(root, home, player);
  assert.match(await read('tui/index.html'), /url=\/#play\/2d/);
  assert.ok(player.includes('data-pack="' + release.hosted + '"'), 'Wrong player pack digest');
  const bundles = await checkRendererAssets(root, allowed, player, read);
  // Copied predecessor Dex templates may carry an obsolete site shell. Every
  // staged page must share the canonical home navigation and current revision.
  await refreshStagedSite(root,true);
  const dex = await read('pokedex/index.html');
  assert.match(dex, /id="guide-page"/);
  // Existing exports can retain versioned media and catalog URLs.
  const catalog = dex.match(/href="\/(pokedex\/(?:releases\/[\w-]+\/)?pokedex\.json)"/);
  assert.ok(catalog, 'Missing local Pokédex catalog link');
  await requireFile(join(root, catalog[1]));
  allowed.add(catalog[1]);
  const explorer = await read('northstar/sounds/index.html');
  const recordings = new Set([...explorer.matchAll(/data-file="(Recordings\/[\w-]+\.wavz)"/g)].map(m => m[1]));
  assert.ok(recordings.size, 'Empty Sound Explorer');
  const available = await readdir(join(root, 'northstar/sounds/Recordings'));
  const tracks = available.filter(name => !name.endsWith('.gz')).map(name => 'Recordings/' + name);
  assert.deepEqual(new Set(tracks), recordings, 'Recording set mismatch');
  for (const path of recordings) {
    allowed.add('northstar/sounds/' + path);
    await requireFile(join(root, 'northstar/sounds', path));
  }
  const { CRYSTAL_SOURCE_PACK, CRYSTAL_HOSTED_PACK } = process.env;
  assert.ok(CRYSTAL_SOURCE_PACK && CRYSTAL_HOSTED_PACK, 'Set CRYSTAL_SOURCE_PACK and CRYSTAL_HOSTED_PACK outside the web root');
  for (const path of [CRYSTAL_SOURCE_PACK, CRYSTAL_HOSTED_PACK]) {
    await requirePrivatePath(root, path);
  }
  assert.equal(await fileHash(CRYSTAL_SOURCE_PACK), release.raw, 'Wrong source pack');
  assert.equal(await fileHash(CRYSTAL_HOSTED_PACK), release.hosted, 'Wrong hosted pack');
  const { hashes, downloads } = await checkDesktop(join(root, 'downloads'));
  allowed.add('minnesota-moves.html');
  const guideAsset = /^pokedex\/(?:species\/[\w-]+\.html|(?:[\w-]+\/)*[\w-]+\.(?:png|webp|gif|jpg|mp4))$/i;
  for (const file of files) {
    const name = file.replace(/\.gz$/, '');
    assert.ok(allowed.has(name) || downloads.has(name) || guideAsset.test(name), 'Unexpected public asset: ' + file);
    if (file === name) continue;
    const path = join(root, file);
    const hash = await streamHash(createReadStream(path).pipe(createGunzip()));
    assert.equal(hash, await fileHash(path.slice(0, -3)), 'Stale compressed asset ' + path);
  }
  const summary = { ...release, ...bundles, recordings: recordings.size, installers: hashes };
  if (record) await recordRelease(root, files, downloads, summary, record);
  return summary;
}

if (import.meta.main) {
  const [action, root, flag, output, policy, server] = process.argv.slice(2);
  const record = flag === '--record' && output && policy && server && process.argv.length === 8;
  if (action !== 'check' || !root || (!record && process.argv.length !== 4)) {
    throw new Error('Usage: node tools/northstar-release.mjs check WEB_ROOT [--record PRIVATE_JSON PRIVATE_POLICY SERVER_BINARY]');
  }
  console.log(JSON.stringify(await checkSite(root, record && { output, policy, server })));
}
