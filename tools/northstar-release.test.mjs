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
import { stageClient } from './stage-northstar-client.mjs';
import { refreshDexShell } from './refresh-northstar-dex-shell.mjs';
import { writeGuideFixture } from './agent-guide-fixture.mjs';
import { documentPolicy } from './northstar-policy.mjs';

const sha = data => createHash('sha256').update(data).digest('hex');
const root = join(import.meta.dirname, '..');

test('release plan requires a newer version, safe slugs and separate archive hashes', () => {
  validateRelease(release);
  for (const change of [
    { version: release.previousVersion }, { version: 123 }, { edition: '../other' },
    { content: 'A'.repeat(64) }, { hosted: release.raw }, { desktop: null },
  ]) assert.throws(() => validateRelease({ ...release, ...change }));
  for (const change of [
    { previousRelease: '../../old' }, { previousChecksums: 'bad' }, { checksums: undefined },
    { version: release.desktop.previousVersion }, { raw: '' }, { previousWindowsClient: undefined },
    { views: ['3d'] }, { views: '3d' },
  ]) assert.throws(() => validateRelease({ ...release, desktop: { ...release.desktop, ...change } }));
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
  const archive = join(downloads, 'releases', release.desktop.previousRelease);
  const previousChecksums = await writePackages(archive, 'previous');
  const checksums = await writePackages(downloads, 'current');
  await mkdir(updates);
  const plan = {
    ...release, raw: sha('raw'), hosted: sha('hosted'),
    rendererSha256: sha("const path = 'crystal-bevy_bg.wasm';\ntest bytes for crystal-bevy"),
    desktop: { ...release.desktop, raw: sha('raw'), previousPack: sha('previous'), previousChecksums, checksums },
  };
  // These fixtures sign a fresh set on all platforms.
  delete plan.desktop.retained;
  await writeFile(join(updates, plan.desktop.previousPack), 'previous');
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
      platform, version: plan.desktop.version, rendererSha256: plan.rendererSha256, hosted: plan.hosted,
      files: blobs.map(sha), installer: sha('current ' + name),
      ...(plan.desktop.views && { views: plan.desktop.views }),
    };
    await writeFile(join(updates, platform + '.signed'), signed(items[platform]));
  }

  // Load the unmodified verifier with its own temporary plan and public key.
  // The production verifier remains pinned. Both perform real Ed25519 checks.
  const tools = join(folder,'tools');
  await mkdir(tools);
  await mkdir(join(folder,'web-client/explorer'),{recursive:true});
  for(const asset of ['guide.js','overview3d.js']) await copyFile(join(root,'web-client/explorer',asset),join(folder,'web-client/explorer',asset));
  await writeFile(join(folder,'package.json'),JSON.stringify({type:'module'}));
  const verifierPath = join(tools, 'northstar-release.mjs');
  for (const name of ['northstar-release','stage-northstar-client','stage-northstar-agent','stage-northstar-contract','stage-northstar-paths','stage-northstar-minimum','stage-northstar-progress','stage-northstar-rooms','world-atlas','northstar-story-route','refresh-northstar-dex-shell'])
    await copyFile(join(import.meta.dirname,name+'.mjs'),join(tools,name+'.mjs'));
  await writeFile(join(tools, 'northstar-release.json'), JSON.stringify(plan));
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

test('only a matching signed set can advertise both desktop views', async t => {
  const { verifier, items, signed } = await fixture(t);
  delete verifier.release.desktop.views;
  assert.equal(verifier.desktopHas3d(), false);
  for (const item of Object.values(items)) {
    delete item.views;
    verifier.readUpdate(signed(item), item.platform);
    const dual = { ...item, views: ['2d', '3d'] };
    assert.throws(() => verifier.readUpdate(signed(dual), item.platform), /Wrong desktop views/);
    verifier.release.desktop.views = dual.views;
    assert.equal(verifier.desktopHas3d(), true);
    verifier.readUpdate(signed(dual), item.platform);
    assert.throws(() => verifier.readUpdate(signed(item), item.platform), /Wrong desktop views/);
    delete verifier.release.desktop.views;
  }
});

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
    { platform: 'windows' }, { version: release.desktop.previousVersion }, { installer: undefined },
    { hosted: sha('old pack') }, { rendererSha256: undefined }, { rendererSha256: sha('old client') },
    { files: [sha('linux'), sha('source')] }, { files: items.macos.files },
    { files: ['bad', items.linux.files[1]] }, { padding: 'x'.repeat(4096) },
  ]) assert.throws(() => verifier.readUpdate(signed({ ...items.linux, ...change }), 'linux'));
});

async function stageWeb({ folder, site, plan }) {
  const client = join(root, 'web-client');
  const guide = join(folder, 'guide-fixture');
  await mkdir(guide);
  const source = 'a'.repeat(40);
  await writeGuideFixture(guide,plan,source);
  const env = { ...process.env, CRYSTAL_NORTHSTAR_RELEASE: '1' };
  execFileSync(process.execPath, [
    join(import.meta.dirname, 'stage-northstar-pages.mjs'), folder, site, join(client, 'index.html'),
  ], { env });
  for (const page of ['index.html', 'player.html']) await rename(join(site, page + '.next'), join(site, page));
  const player = join(site, 'player.html');
  await writeFile(player, (await readFile(player, 'utf8')).replace(release.hosted, plan.hosted));
  await stageClient(site,true,guide,plan);
  // Windows staging can supply authored worker entries with CRLF.
  const workerPath = join(site, 'actor-worker.js');
  await writeFile(workerPath, (await readFile(workerPath, 'utf8')).replace(/\r?\n/g, '\r\n'));
  for (const name of ['crystal-bevy', 'crystal-audio', 'crystal-bevy-voxel', 'crystal-bevy-webgpu',
    'crystal-actor-worker', 'crystal-terrain-worker']) {
    await writeFile(join(site, name + '.js'), "const path = '" + name + "_bg.wasm';\n");
    await writeFile(join(site, name + '_bg.wasm'), 'test bytes for ' + name);
  }
  for (const name of ['open-models', 'open-people']) await writeFile(join(site, name + '.json'), name);
  const script = await readFile(join(import.meta.dirname, 'version-browser-bundle.sh'), 'utf8');
  const shell = process.platform === 'win32' ? join(process.env.ProgramFiles, 'Git', 'bin', 'sh.exe') : 'sh';
  execFileSync(shell, ['-s', '--', 'web'], { cwd: folder, input: script.replaceAll('\r\n', '\n') });
  await mkdir(join(site, 'tui'));
  await mkdir(join(site, 'pokedex/releases/fixture-1'), { recursive: true });
  await mkdir(join(site, 'pokedex/species'), { recursive: true });
  const dexShell = await readFile(join(site,'index.html'),'utf8');
  const dexPage = (page, data='') => refreshDexShell(dexShell,'<title>Northstar Dex '+page+'</title><template id="guide-page" data-page="'+page+'">'+data+'</template>');
  await mkdir(join(site, 'northstar/sounds/Recordings'), { recursive: true });
  for (const file of ['app.js', 'state-fair.js', 'style.css']) {
    await copyFile(join(client, 'pokedex', file), join(site, 'pokedex', file));
  }
  for (let i = 0; i < 4; i++) await writeFile(join(site, 'northstar', i + '.webp'), 'photo');
  for (const [file, data] of Object.entries({
    'northstar/index.html': 'redirect',
    'tui/index.html': '<meta content="0;url=/#play/2d">',
    'pokedex/index.html': dexPage('index','<a href="/pokedex/releases/fixture-1/pokedex.json"></a>'),
    'pokedex/moves.html': dexPage('moves'),
    'pokedex/species/fixture.html': dexPage('entry'),
    'pokedex/releases/fixture-1/pokedex.json': '[]',
    'pokedex/state-fair.html': dexPage('state-fair'),
    'northstar/minnesota.mp4': 'movie',
    'northstar/sounds/index.html': '<script data-file="Recordings/track.wavz"></script>',
    'northstar/sounds/Recordings/track.wavz': 'track',
  })) await writeFile(join(site, file), data);
}

test('staged graphical views, signed downloads and prior archive must agree byte for byte', async t => {
  const setup = await fixture(t);
  const { site, updates, archive, signed, items, verifier } = setup;
  const previousGuide = process.env.NORTHSTAR_MAP_DIR;
  process.env.NORTHSTAR_MAP_DIR = join(setup.folder,'guide-fixture');
  t.after(() => {
    if(previousGuide===undefined) delete process.env.NORTHSTAR_MAP_DIR;
    else process.env.NORTHSTAR_MAP_DIR=previousGuide;
  });
  await stageWeb(setup);
  for (const [key, data] of [['CRYSTAL_SOURCE_PACK', 'raw'], ['CRYSTAL_HOSTED_PACK', 'hosted']]) {
    const old = process.env[key];
    process.env[key] = join(setup.folder, data + '.crystalpack');
    await writeFile(process.env[key], data);
    t.after(() => {
      if (old === undefined) delete process.env[key];
      else process.env[key] = old;
    });
  }
  const check = () => verifier.checkSite(site);
  const result = await check();
  const currentPlayer = await readFile(join(site, 'player.html'), 'utf8');
  const worker = currentPlayer.match(/\.\/audio-worker-[a-f0-9]{64}\.js\?csp=20261229-v2/);
  assert.ok(worker, 'Explicit worker CSP cache revision is required');
  const oldPlayer = currentPlayer.replace('?csp=20261229-v2', '');
  const revisedPolicy = documentPolicy(currentPlayer, '/player.html');
  const oldPolicy = documentPolicy(oldPlayer, '/player.html');
  assert.equal(revisedPolicy.scripts.length, oldPolicy.scripts.length);
  assert.equal(revisedPolicy.scripts.filter(hash => !oldPolicy.scripts.includes(hash)).length, 1);
  assert.deepEqual(revisedPolicy.styles, oldPolicy.styles);
  await writeFile(join(site, 'player.html'), oldPlayer);
  await assert.rejects(check(), /Missing versioned audio worker CSP revision/);
  await writeFile(join(site, 'player.html'), currentPlayer);
  const speciesPage=join(site,'pokedex/species/fixture.html');
  const currentSpecies=await readFile(speciesPage,'utf8');
  await writeFile(speciesPage,currentSpecies.replace('href="/#maps"','href="#maps"'));
  await assert.rejects(check(), /Stale Dex shell pages/);
  await writeFile(speciesPage,currentSpecies);
  assert.equal(result.recordings, 1);
  assert.equal(result.installers.windows, items.windows.installer);
  const record = {
    output: join(setup.folder, 'release.json'),
    policy: join(setup.folder, 'policy.json'),
    server: join(setup.folder, 'server'),
  };
  const files = (await readdir(site, { recursive: true, withFileTypes: true }))
    .filter(entry => entry.isFile() && !entry.name.endsWith('.gz'))
    .map(entry => join(entry.parentPath, entry.name).slice(site.length).replaceAll('\\', '/')).sort();
  const policy = JSON.stringify({ files });
  await writeFile(record.policy, policy);
  await writeFile(record.server, 'server bytes');
  for (const [name, value] of [['CRYSTAL_SOURCE_COMMIT', 'a'.repeat(40)], ['CRYSTAL_SOURCE_TREE', 'b'.repeat(40)]]) {
    const old = process.env[name];
    process.env[name] = value;
    t.after(() => {
      if (old === undefined) delete process.env[name];
      else process.env[name] = old;
    });
  }
  await assert.rejects(verifier.checkSite(site, { ...record, output: join(site, 'release.json') }), /private path/);
  await verifier.checkSite(site, record);
  const evidence = JSON.parse(await readFile(record.output, 'utf8'));
  assert.equal(evidence.source.tree, 'b'.repeat(40));
  assert.equal(evidence.policySha256, sha(policy));
  assert.equal(evidence.serverSha256, sha('server bytes'));
  assert.equal(evidence.assetsSha256, sha(JSON.stringify(evidence.assets)));
  assert.equal(evidence.assets['downloads/' + installers.windows], items.windows.installer);
  assert.equal(evidence.assets['downloads/updates/windows.signed'], sha(await readFile(join(updates, 'windows.signed'))));
  assert.equal(evidence.assets['index.html.gz'], sha(await readFile(join(site, 'index.html.gz'))));
  const replace = async (path, data, reason) => {
    const original = await readFile(path);
    await writeFile(path, data);
    try {
      await assert.rejects(check, reason);
    } finally {
      await writeFile(path, original);
    }
  };
  for (const renderer of Object.values(result.renderers)) {
    await replace(join(site, renderer.binary), 'mixed game', /Bundle digest mismatch/);
  }
  for (const field of ['models', 'people']) {
    await replace(join(site, result.renderers.voxel[field]), 'mixed scene', /Wrong model digest/);
  }
  const actor = Object.keys(evidence.assets).find(name => /^actor-worker-[a-f0-9]{64}\.js$/.test(name));
  await replace(join(site, actor), (await readFile(join(site, actor), 'utf8')) + ' ', /Bundle digest mismatch/);
  const homepage = await readFile(join(site, 'index.html'), 'utf8');
  await replace(join(site, 'index.html'), homepage.replace('?v=' + release.desktop.version, ''), /versioned installer link/);
  await replace(join(site, result.audio), 'mixed synth', /Bundle digest mismatch/);
  await replace(process.env.CRYSTAL_SOURCE_PACK, 'other', /Wrong source pack/);
  await replace(process.env.CRYSTAL_HOSTED_PACK, 'other', /Wrong hosted pack/);
  await replace(join(site, 'downloads/SHA256SUMS.txt'), 'other', /Wrong desktop checksum list/);
  for (const name of ['core-modular.browser.crystalpack', 'realtime-clock.browser.crystalpack',
    'cpu-worker-policy.js', 'flygon.js', 'install.sh', 'pokedex/unknown.js', 'downloads/updates/notes.txt',
    'northstar/unused.css.gz', 'policy.json', '.env', 'browser-session.test.js']) {
    const path = join(site, name);
    await writeFile(path, 'unexpected');
    await assert.rejects(check, /Unexpected public asset/);
    await rm(path);
  }
  await replace(join(site, 'index.html.gz'), await readFile(join(site, 'player.html.gz')), /Stale compressed asset/);
  await replace(join(site, 'guide/v1/maps/route-1.json'), '{}', /Stale agent guide/);
  await replace(join(site, 'llms.txt'), 'stale', /Stale agent guide/);
  const nested = join(site, 'northstar/home.js.gz');
  await writeFile(nested, gzipSync(await readFile(join(site, 'northstar/home.js'))));
  await check();
  await replace(nested, gzipSync('stale navigation'), /Stale compressed asset/);
  const navigation = Object.keys(evidence.assets).find(name => /^view-navigation-[a-f0-9]{64}\.css$/.test(name));
  for (const file of ['browser-session.js', 'server-clock.js', 'link-club.js', navigation,
    'northstar/companion.css', 'pokedex/app.js', 'northstar/sounds/Recordings/track.wavz']) {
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
  await replace(join(updates, setup.plan.desktop.previousPack), 'stale pack', /Bad update blob/);
  await replace(join(archive, 'SHA256SUMS.txt'), 'other', /Wrong previous installer archive/);
  await replace(join(archive, installers.macos), 'other', /Wrong checksum/);
  await writeFile(join(site, 'northstar/sounds/Recordings/unused.js'), 'old');
  await assert.rejects(check, /Recording set mismatch/);
});
