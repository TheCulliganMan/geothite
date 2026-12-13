// Stage the three verified desktop packages without copying other games,
// loose content packs, or the local build tree into the web root.
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { copyFile, mkdir, mkdtemp, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { basename, join } from 'node:path';

const [site, linux, mac, windows] = process.argv.slice(2);
if (!site || !linux || !mac || !windows || process.argv.length !== 6) {
  throw new Error('Usage: node tools/stage-northstar-downloads.mjs SITE LINUX_TAR_GZ MAC_ZIP WINDOWS_ZIP');
}

const packages = [
  [linux, 'Geothite-Linux-x86_64.tar.gz', /linux-x86_64\.tar\.gz$/i],
  [mac, 'Geothite-macOS.zip', /macos\.zip$/i],
  [windows, 'Geothite-Windows.zip', /windows(-x64)?\.zip$/i],
];
const destination = join(site, 'downloads');
await mkdir(destination, { recursive: true });
const pending = await mkdtemp(join(destination, '.desktop-'));
try {
  const sums = [];
  for (const [source, name, pattern] of packages) {
    if (!pattern.test(basename(source))) throw new Error(`Unexpected package for ${name}`);
    const checksum = (await readFile(source + '.sha256', 'utf8')).trim();
    const staged = join(pending, name);
    await copyFile(source, staged);
    const hash = createHash('sha256');
    for await (const block of createReadStream(staged)) hash.update(block);
    const digest = hash.digest('hex');
    if (checksum !== digest + '  ' + basename(source)) throw new Error(`Checksum mismatch for ${name}`);
    sums.push(digest + '  ' + name + '\n');
  }
  await writeFile(join(pending, 'SHA256SUMS.txt'), sums.join(''));
  for (const name of [...packages.map(([, name]) => name), 'SHA256SUMS.txt']) {
    await rename(join(pending, name), join(destination, name));
  }
} finally {
  await rm(pending, { recursive: true, force: true });
}
