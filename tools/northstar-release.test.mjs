// Isolated, inert release fixtures. No installer, game or production signing key is used.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import crypto, { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { copyFile, mkdir, mkdtemp, readFile, readdir, rename, rm, symlink, writeFile } from 'node:fs/promises';
import { syncBuiltinESMExports } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { pathToFileURL } from 'node:url';
import { gzipSync } from 'node:zlib';
import { installers, readUpdate, release, validateRelease } from './northstar-release.mjs';

const sha = data => createHash('sha256').update(data).digest('hex');
const root = join(import.meta.dirname, '..');

test('release plan requires a newer version, safe slugs and separate archive hashes', () => {
  validateRelease(release);
  for (const change of [
    { version: release.previousVersion }, { version: 123 }, { edition: '../other' },
    { previousRelease: '../../old' }, { previousChecksums: 'bad' },
    { content: 'A'.repeat(64) }, { hosted: release.raw }, { previousWindowsClient: undefined },
  ]) assert.throws(() => validateRelease({ ...release, ...change }));
});

async function writePackages(directory, edition) {
  await mkdir(directory, { recursive: true });
  const checksums = [];
  for (const name of Object.values(installers)) {
    const data = edition + ' ' + name;
    await writeFile(join(directory, name), data);
    checksums.push(sha(data) + '  ' + name + '\n');
  }
  await writeFile(join(directory, 'SHA256SUMS.txt'), checksums.join(''));
  return sha(checksums.join(''));
}

async function fixture(t) {
  const folder = await mkdtemp(join(tmpdir(), 'northstar-verifier-'));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const site = join(folder, 'web');
  const downloads = join(site, 'downloads');
  const updates = join(downloads, 'updates');
  const archive = join(downloads, 'releases', release.previousRelease);
  const previousChecksums = await writePackages(archive, 'previous');
  await writePackages(downloads, 'current');
  await mkdir(updates);
  const plan = {
    ...release, raw: sha('raw'), hosted: sha('hosted'), previousPack: sha('previous'), previousChecksums,
  };
  await writeFile(join(updates, plan.previousPack), 'previous');
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  const signed = item => {
    const body = Buffer.from(JSON.stringify(item));
    return Buffer.concat([sign(null, body, privateKey), body]);
  };
  const items = {};
  for (const [platform, name] of Object.entries(installers)) {
    const blobs = [platform, 'raw'];
    if (platform === 'macos') blobs.push('plist', 'icon', 'resources');
    for (const data of blobs) await writeFile(join(updates, sha(data)), data);
    items[platform] = {
      platform, version: plan.version, files: blobs.map(sha), installer: sha('current ' + name),
    };
    await writeFile(join(updates, platform + '.signed'), signed(items[platform]));
  }

  // Load the unmodified verifier with its own temporary plan and public key.
  // The production verifier remains pinned. Both perform real Ed25519 checks.
  const verifierPath = join(folder, 'northstar-release.mjs');
  await copyFile(join(import.meta.dirname, 'northstar-release.mjs'), verifierPath);
  await writeFile(join(folder, 'northstar-release.json'), JSON.stringify(plan));
  const key = t.mock.method(crypto, 'createPublicKey', () => publicKey);
  let verifier;
  try {
    syncBuiltinESMExports();
    verifier = await import(pathToFileURL(verifierPath));
  } finally {
    key.mock.restore();
    syncBuiltinESMExports();
  }
  return { folder, site, downloads, updates, archive, plan, items, signed, verifier };
}

test('signed updates bind platform, pack, version and installer to the release', async t => {
  const { verifier, items, signed } = await fixture(t);
  for (const item of Object.values(items)) {
    const bytes = signed(item);
    assert.deepEqual(verifier.readUpdate(bytes, item.platform), item);
    assert.throws(() => readUpdate(bytes, item.platform), /Invalid signature/);
    bytes[0] ^= 1;
    assert.throws(() => verifier.readUpdate(bytes, item.platform), /Invalid signature/);
  }
  for (const change of [
    { platform: 'windows' }, { version: release.previousVersion }, { installer: undefined },
    { files: [sha('linux'), sha('wrong pack')] }, { files: items.macos.files },
    { files: ['bad', items.linux.files[1]] }, { padding: 'x'.repeat(4096) },
  ]) assert.throws(() => verifier.readUpdate(signed({ ...items.linux, ...change }), 'linux'));
});

async function stageWeb({ folder, site }) {
  const client = join(root, 'web-client');
  const env = { ...process.env, CRYSTAL_NORTHSTAR_RELEASE: '1' };
  execFileSync(process.execPath, [
    join(import.meta.dirname, 'stage-northstar-pages.mjs'), folder, site, join(client, 'index.html'),
  ], { env });
  for (const page of ['index.html', 'player.html']) await rename(join(site, page + '.next'), join(site, page));
  // Match the production context. The optional CPU workers and TUI are absent.
  for (const file of await readdir(client)) {
    if (!/\.(js|css)$/.test(file) || /^(flygon|actor-worker|terrain-worker|cpu-worker-(lifecycle|pool))/.test(file)) continue;
    const text = await readFile(join(client, file), 'utf8');
    await writeFile(join(site, file), text.replaceAll('\r\n', '\n'));
  }
  for (const file of await readdir(join(client, 'northstar'))) {
    if (/\.(js|css)$/.test(file)) await copyFile(join(client, 'northstar', file), join(site, 'northstar', file));
  }
  for (const name of ['crystal-bevy', 'crystal-audio']) {
    await writeFile(join(site, name + '.js'), "const path = '" + name + "_bg.wasm';\n");
    await writeFile(join(site, name + '_bg.wasm'), 'test bytes for ' + name);
  }
  const script = await readFile(join(import.meta.dirname, 'version-browser-bundle.sh'), 'utf8');
  const shell = process.platform === 'win32' ? join(process.env.ProgramFiles, 'Git', 'bin', 'sh.exe') : 'sh';
  execFileSync(shell, ['-s', '--', 'web'], { cwd: folder, input: script.replaceAll('\r\n', '\n') });
  await mkdir(join(site, 'tui'));
  await mkdir(join(site, 'pokedex/releases/fixture-1'), { recursive: true });
  await mkdir(join(site, 'northstar/sounds/Recordings'), { recursive: true });
  for (const file of ['app.js', 'state-fair.js', 'style.css']) {
    await copyFile(join(client, 'pokedex', file), join(site, 'pokedex', file));
  }
  for (let i = 0; i < 4; i++) await writeFile(join(site, 'northstar', i + '.webp'), 'photo');
  for (const [file, data] of Object.entries({
    'core-modular.browser.crystalpack': 'raw',
    'realtime-clock.browser.crystalpack': 'hosted',
    'tui/index.html': '<meta content="0;url=/#play/2d">',
    'pokedex/index.html': '<template id="guide-page"><a href="/pokedex/releases/fixture-1/pokedex.json"></a></template>',
    'pokedex/moves.html': 'moves',
    'pokedex/releases/fixture-1/pokedex.json': '[]',
    'pokedex/state-fair.html': 'fair',
    'northstar/minnesota.mp4': 'movie',
    'northstar/sounds/index.html': '<script data-file="Recordings/track.js"></script>',
    'northstar/sounds/Recordings/track.js': 'track',
  })) await writeFile(join(site, file), data);
}

test('staged 2D site, signed downloads and prior archive must agree byte for byte', async t => {
  const setup = await fixture(t);
  const { site, updates, archive, signed, items, verifier } = setup;
  await stageWeb(setup);
  const oldPack = process.env.CRYSTAL_HOSTED_PACK;
  process.env.CRYSTAL_HOSTED_PACK = join(site, 'realtime-clock.browser.crystalpack');
  t.after(() => {
    if (oldPack === undefined) delete process.env.CRYSTAL_HOSTED_PACK;
    else process.env.CRYSTAL_HOSTED_PACK = oldPack;
  });
  const check = () => verifier.checkSite(site);
  const result = await check();
  assert.equal(result.recordings, 1);
  assert.equal(result.installers.windows, items.windows.installer);
  const replace = async (path, data, reason) => {
    const original = await readFile(path);
    await writeFile(path, data);
    try {
      await assert.rejects(check, reason);
    } finally {
      await writeFile(path, original);
    }
  };
  await replace(join(site, result.binary), 'mixed game', /Bundle digest mismatch for crystal-bevy/);
  const homepage = await readFile(join(site, 'index.html'), 'utf8');
  await replace(join(site, 'index.html'), homepage.replace('?v=' + release.version, ''), /versioned installer link/);
  await replace(join(site, result.audio), 'mixed synth', /Bundle digest mismatch for crystal-audio/);
  await replace(join(site, 'core-modular.browser.crystalpack'), 'other', /Wrong desktop pack/);
  await replace(join(site, 'realtime-clock.browser.crystalpack'), 'other', /Wrong hosted pack/);
  await replace(join(site, 'index.html.gz'), await readFile(join(site, 'player.html.gz')), /Stale compressed asset/);
  const nested = join(site, 'northstar/home.js.gz');
  await writeFile(nested, gzipSync(await readFile(join(site, 'northstar/home.js'))));
  await check();
  await replace(nested, gzipSync('stale navigation'), /Stale compressed asset/);
  for (const file of ['browser-session.js', 'server-clock.js', 'link-club.js', 'view-navigation.css',
    'northstar/companion.css', 'pokedex/app.js', 'northstar/sounds/Recordings/track.js']) {
    await replace(join(site, file), '', /Expected a nonempty file/);
  }
  const linked = join(site, 'northstar', 'linked');
  await symlink(archive, linked, 'junction');
  await assert.rejects(check, /Unexpected entry/);
  await rm(linked);
  await replace(join(site, 'tui/index.html'), 'old TUI', /url=/);
  await replace(join(updates, 'windows.signed'),
    signed({ ...items.windows, installer: sha('replacement') }), /Installer differs/);
  await replace(join(updates, items.linux.files[0]), 'stale client', /Bad update blob/);
  await replace(join(updates, setup.plan.previousPack), 'stale pack', /Bad update blob/);
  await replace(join(archive, 'SHA256SUMS.txt'), 'other', /Wrong previous installer archive/);
  await replace(join(archive, installers.macos), 'other', /Wrong checksum/);
  await writeFile(join(site, 'northstar/sounds/Recordings/unused.js'), 'old');
  await assert.rejects(check, /Recording set mismatch/);
});
