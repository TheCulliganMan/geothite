// Stage the three verified desktop packages without copying other games,
// loose content packs, or the local build tree into the web root.
import { checkInstallers, fileHash, installers, readUpdate, release } from './northstar-release.mjs';
import { copyFile, lstat, mkdir, mkdtemp, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { basename, join } from 'node:path';

const { desktop } = release;
const [site, linux, mac, windows] = process.argv.slice(2);
const bundle = process.argv.length === 4 ? linux : null;
if (!site || (!bundle && (!linux || !mac || !windows || process.argv.length !== 6))) {
  throw new Error('Usage: node tools/stage-northstar-downloads.mjs SITE (VERIFIED_DIRECTORY | LINUX_RUN MAC_PKG WINDOWS_EXE)');
}
const manifest = bundle
  ? (await readFile(join(bundle, 'SHA256SUMS.txt'), 'utf8')).trim().split(/\r?\n/)
  : null;

const packages = [
  [linux, installers.linux, /linux-x86_64\.run$/i],
  [mac, installers.macos, /macos\.pkg$/i],
  [windows, installers.windows, /windows(-x64)?\.exe$/i],
];
const destination = join(site, 'downloads');
const updates = process.env.CRYSTAL_NORTHSTAR_UPDATES;
if (process.env.CRYSTAL_NORTHSTAR_RELEASE === '1' && !updates) {
  throw new Error('Desktop releases require signed updates for Linux / Steam Deck, Mac and Windows. Set CRYSTAL_NORTHSTAR_UPDATES.');
}
async function stageUpdates(source, pending) {
  const output = join(pending, 'updates');
  await mkdir(output);
  const hashes = await checkInstallers(pending);
  const files = new Set();
  for (const platform of Object.keys(installers)) {
    const name = platform + '.signed';
    const bytes = await readFile(join(source, name));
    const update = readUpdate(bytes, platform);
    if (update.installer !== hashes[platform]) throw new Error('Unsigned installer replacement: ' + platform);
    for (const digest of update.files) files.add(digest);
    await writeFile(join(output, name), bytes);
  }
  if (process.env.NORTHSTAR_RELEASE && Number(process.env.NORTHSTAR_RELEASE) !== desktop.version) {
    throw new Error('Signed updates do not match NORTHSTAR_RELEASE');
  }
  for (const digest of files) {
    const path = join(output, digest);
    await copyFile(join(source, digest), path);
    if (await fileHash(path) !== digest) throw new Error('Invalid update blob: ' + digest);
  }
  return [...files, ...Object.keys(installers).map(platform => platform + '.signed')];
}

async function stageArchive(pending) {
  const folder = join('releases', desktop.previousRelease);
  const source = process.env.CRYSTAL_NORTHSTAR_PREVIOUS || (bundle && join(bundle, folder));
  if (!source) throw new Error('Release staging requires the previous verified installer directory');
  const archive = join(pending, folder);
  await mkdir(archive, { recursive: true });
  const files = [...Object.values(installers), 'SHA256SUMS.txt'];
  for (const name of files) await copyFile(join(source, name), join(archive, name));
  await checkInstallers(archive, true);
  const paths = files.map(name => join(folder, name));
  if (desktop.previousPack !== desktop.raw) {
    const blob = join('updates', desktop.previousPack);
    await copyFile(join(source, blob), join(pending, blob));
    if (await fileHash(join(pending, blob)) !== desktop.previousPack) {
      throw new Error('Wrong previous save-migration pack');
    }
    paths.push(blob);
  }
  for (const directory of ['releases', folder]) {
    const target = join(destination, directory);
    await mkdir(target, { recursive: true });
    if (!(await lstat(target)).isDirectory()) throw new Error('Unexpected release directory: ' + target);
  }
  return paths;
}

// The web root can be staged repeatedly. Publish immutable blobs before the
// manifests that reference them, keeping the previous files until all succeed.
async function publish(pending, names) {
  const changes = [];
  try {
    for (const name of names) {
      const target = join(destination, name);
      const old = await lstat(target).catch(error => {
        if (error.code !== 'ENOENT') throw error;
      });
      if (old && !old.isFile()) throw new Error('Unexpected download destination: ' + name);
      const backup = old && join(pending, 'old-' + changes.length);
      if (backup) await rename(target, backup);
      changes.push({ target, backup });
      await rename(join(pending, name), target);
    }
  } catch (error) {
    for (const { target, backup } of changes.reverse()) {
      if (backup) await rename(backup, target);
      else await rm(target, { force: true });
    }
    throw error;
  }
}
await mkdir(destination, { recursive: true });
const pending = await mkdtemp(join(destination, '.desktop-'));
try {
  const sums = [];
  for (const [file, name, pattern] of packages) {
    const source = bundle ? join(bundle, name) : file;
    if (!pattern.test(basename(source))) throw new Error(`Unexpected package for ${name}`);
    const checksum = manifest
      ? manifest.find(line => line.endsWith('  ' + name))
      : (await readFile(source + '.sha256', 'utf8')).trim();
    const staged = join(pending, name);
    await copyFile(source, staged);
    const digest = await fileHash(staged);
    if (checksum !== digest + '  ' + basename(source)) throw new Error(`Checksum mismatch for ${name}`);
    sums.push(digest + '  ' + name + '\n');
  }
  // The desktop checksum list is itself a pinned artifact, including line endings.
  if (bundle) await copyFile(join(bundle, 'SHA256SUMS.txt'), join(pending, 'SHA256SUMS.txt'));
  else await writeFile(join(pending, 'SHA256SUMS.txt'), sums.join(''));
  const names = [...packages.map(([, name]) => name), 'SHA256SUMS.txt'];
  if (updates) {
    const files = await stageUpdates(updates, pending);
    if (process.env.CRYSTAL_NORTHSTAR_RELEASE === '1') names.push(...await stageArchive(pending));
    await mkdir(join(destination, 'updates'), { recursive: true });
    if (!(await lstat(join(destination, 'updates'))).isDirectory()) {
      throw new Error('Expected a local updates directory');
    }
    names.push(...files.map(file => join('updates', file)));
  }
  await publish(pending, names);
} finally {
  await rm(pending, { recursive: true, force: true });
}
