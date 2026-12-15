// Stage the three verified desktop packages without copying other games,
// loose content packs, or the local build tree into the web root.
import { createHash, createPublicKey, verify } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { copyFile, lstat, mkdir, mkdtemp, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { basename, join } from 'node:path';

const [site, linux, mac, windows] = process.argv.slice(2);
const bundle = process.argv.length === 4 ? linux : null;
if (!site || (!bundle && (!linux || !mac || !windows || process.argv.length !== 6))) {
  throw new Error('Usage: node tools/stage-northstar-downloads.mjs SITE (VERIFIED_DIRECTORY | LINUX_RUN MAC_PKG WINDOWS_EXE)');
}
const manifest = bundle
  ? (await readFile(join(bundle, 'SHA256SUMS.txt'), 'utf8')).trim().split(/\r?\n/)
  : null;

const packages = [
  [linux, 'Northstar-Linux-x86_64.run', /linux-x86_64\.run$/i],
  [mac, 'Northstar-macOS.pkg', /macos\.pkg$/i],
  [windows, 'Northstar-Windows.exe', /windows(-x64)?\.exe$/i],
];
const destination = join(site, 'downloads');
const updates = process.env.CRYSTAL_NORTHSTAR_UPDATES;
if (process.env.CRYSTAL_NORTHSTAR_RELEASE === '1' && !updates) {
  throw new Error('Desktop releases require signed updates for Linux / Steam Deck, Mac and Windows. Set CRYSTAL_NORTHSTAR_UPDATES.');
}
async function stageUpdates(source, output) {
  const key = createPublicKey({
    format: 'der', type: 'spki',
    key: Buffer.from('302a300506032b6570032100930d10b22be07279833860323829f49ff79bd8100b18cc21f09197263a710ff7', 'hex'),
  });
  await mkdir(output, { recursive: true });
  const versions = new Set(), packs = new Set(), blobs = new Set();
  for (const platform of ['windows', 'linux', 'macos']) {
    const name = platform + '.signed';
    const bytes = await readFile(join(source, name));
    const body = bytes.subarray(64);
    if (!verify(null, body, key, bytes.subarray(0, 64))) throw new Error('Invalid signature: ' + name);
    const release = JSON.parse(body);
    if (bytes.length > 4096 || release.platform !== platform ||
        !Number.isSafeInteger(release.version) || !/^[1-9]\d{9}$/.test(String(release.version)) ||
        !Array.isArray(release.files) ||
        release.files.length !== (platform === 'macos' ? 5 : 2)) throw new Error('Invalid update: ' + name);
    versions.add(release.version);
    packs.add(release.files[1]);
    for (const digest of release.files) {
      if (!/^[a-f0-9]{64}$/.test(digest)) throw new Error('Invalid blob name');
      if (blobs.has(digest)) continue;
      const path = join(output, digest);
      await copyFile(join(source, digest), path);
      const hash = createHash('sha256');
      for await (const block of createReadStream(path)) hash.update(block);
      if (hash.digest('hex') !== digest) throw new Error('Invalid update blob: ' + digest);
      blobs.add(digest);
    }
    await writeFile(join(output, name), bytes);
  }
  if (versions.size !== 1 || packs.size !== 1) throw new Error('Mixed desktop releases');
  if (process.env.NORTHSTAR_RELEASE && !versions.has(Number(process.env.NORTHSTAR_RELEASE))) {
    throw new Error('Signed updates do not match NORTHSTAR_RELEASE');
  }
  return [...blobs, 'windows.signed', 'linux.signed', 'macos.signed'];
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
    const hash = createHash('sha256');
    for await (const block of createReadStream(staged)) hash.update(block);
    const digest = hash.digest('hex');
    if (checksum !== digest + '  ' + basename(source)) throw new Error(`Checksum mismatch for ${name}`);
    sums.push(digest + '  ' + name + '\n');
  }
  await writeFile(join(pending, 'SHA256SUMS.txt'), sums.join(''));
  const names = [...packages.map(([, name]) => name), 'SHA256SUMS.txt'];
  if (updates) {
    const files = await stageUpdates(updates, join(pending, 'updates'));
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
