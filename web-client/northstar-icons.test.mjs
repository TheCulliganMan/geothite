import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { crc32, inflateSync } from 'node:zlib';
import { stageIcons } from '../tools/stage-northstar-icons.mjs';

const source = path => readFileSync(new URL(path, import.meta.url), 'utf8');

test('home and player use the shared Northstar browser and home-screen icons', () => {
  for (const path of ['./northstar/index.html', './index.html']) {
    const head = source(path).split('</head>')[0];
    assert.deepEqual(head.match(/<link rel="(?:icon|apple-touch-icon)"[^>]*>/g), [
      '<link rel="icon" href="/northstar/icon.svg" type="image/svg+xml" sizes="any">',
      '<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180">',
    ]);
  }
});

function decode(png, size) {
  assert.equal(png.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
  let offset = 8;
  function chunk(name) {
    const length = png.readUInt32BE(offset);
    const start = offset + 4;
    const end = start + 4 + length;
    assert.equal(png.toString('ascii', start, start + 4), name);
    assert.equal(png.readUInt32BE(end), crc32(png.subarray(start, end)));
    offset = end + 4;
    return png.subarray(start + 4, end);
  }
  const header = chunk('IHDR');
  assert.equal(header.readUInt32BE(), size);
  assert.equal(header.readUInt32BE(4), size);
  assert.deepEqual([...header.subarray(8)], [8, 6, 0, 0, 0]);
  const rows = inflateSync(chunk('IDAT'));
  assert.equal(chunk('IEND').length, 0);
  assert.equal(offset, png.length);
  const stride = size * 4 + 1;
  assert.equal(rows.length, stride * size);
  for (let y = 0; y < size; y++) assert.equal(rows[y * stride], 0);
  return (x, y) => rows.readUInt32BE(y * stride + 1 + 4 * x);
}

test('CLI and module stage the same multi-size ICO, crisp star and opaque Apple tile', t => {
  const dir = mkdtempSync(join(tmpdir(), 'northstar-icons-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const cli = fileURLToPath(new URL('../tools/stage-northstar-icons.mjs', import.meta.url));
  execFileSync(process.execPath, [cli, join(dir, 'cli')]);
  stageIcons(dir);
  function staged(path) {
    const bytes = readFileSync(join(dir, path));
    assert.deepEqual(bytes, readFileSync(join(dir, 'cli', path)));
    return bytes;
  }
  assert.equal(staged('northstar/icon.svg').toString(), source('./northstar/icon.svg'));
  const ico = staged('favicon.ico');
  assert.deepEqual([...ico.subarray(0, 6)], [0, 0, 1, 0, 4, 0]);
  let offset = 6 + 4 * 16;
  for (const [i, size] of [16, 32, 48, 64].entries()) {
    const entry = 6 + i * 16;
    assert.deepEqual([...ico.subarray(entry, entry + 8)], [size, size, 0, 0, 1, 0, 32, 0]);
    assert.equal(ico.readUInt32LE(entry + 12), offset);
    const end = offset + ico.readUInt32LE(entry + 8);
    const pixel = decode(ico.subarray(offset, end), size);
    assert.equal(pixel(0, 0), 0);
    assert.equal(pixel(size / 2, 0), 0x72efc4ff);
    assert.equal(pixel(size / 2, 3 * size / 8), 0x16223aff);
    assert.equal(pixel(size / 2, size / 2), 0xfff0a8ff);
    assert.equal(pixel(size / 8, size / 8), 0xfff0a8ff);
    offset = end;
  }
  assert.equal(offset, ico.length);
  const tile = decode(staged('apple-touch-icon.png'), 180);
  assert.equal(tile(0, 0), 0x16223aff);
  assert.equal(tile(90, 17), 0x16223aff);
  assert.equal(tile(90, 18), 0x72efc4ff);
  assert.equal(tile(90, 90), 0xfff0a8ff);
  for (let y = 0; y < 180; y++) {
    for (let x = 0; x < 180; x++) assert.equal(tile(x, y) & 255, 255);
  }
});
