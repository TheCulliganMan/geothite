// The favicon is a 32-unit grid of solid rectangles. Use that same artwork
// for the small browser icons and the padded, opaque home-screen tile.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';

const source = new URL('../web-client/northstar/icon.svg', import.meta.url);

function chunk(type, payload) {
  const data = Buffer.alloc(12 + payload.length);
  data.writeUInt32BE(payload.length);
  data.write(type, 4);
  payload.copy(data, 8);
  data.writeUInt32BE(crc32(data.subarray(4, -4)), data.length - 4);
  return data;
}

function png(svg, size, touch = false) {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size);
  header.writeUInt32BE(size, 4);
  header[8] = 8;
  header[9] = 6; // RGBA
  // One zero filter byte begins each row. Round both edges from the center
  // so the tiny corner stars stay symmetric at half-pixel scales.
  const stride = 1 + 4 * size;
  const rows = Buffer.alloc(stride * size);
  const scale = size / (touch ? 40 : 32);
  const edge = u => size / 2 + Math.sign(u - 16) * Math.round(Math.abs(u - 16) * scale);
  function paint(left, top, right, bottom, hex) {
    const rgba = Buffer.from(hex + 'ff', 'hex');
    for (let y = top; y < bottom; y++) {
      const start = y * stride + 1;
      rows.fill(rgba, start + 4 * left, start + 4 * right);
    }
  }
  if (touch) paint(0, 0, size, size, '16223a');
  for (const [element] of svg.matchAll(/<rect\b[^>]*>/g)) {
    const attributes = Object.fromEntries(Array.from(element.matchAll(/(\w+)="([^"]+)"/g),
      ([, key, value]) => [key, value]));
    const [x, y, width, height] = ['x', 'y', 'width', 'height'].map(key => Number(attributes[key]));
    if (![x, y, width, height].every(Number.isInteger) || !/^#[0-9a-f]{6}$/i.test(attributes.fill)) {
      throw new Error('Expected a solid pixel rectangle in ' + element);
    }
    paint(edge(x), edge(y), edge(x + width), edge(y + height), attributes.fill.slice(1));
  }
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(rows)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function favicon(svg) {
  const sizes = [16, 32, 48, 64];
  const directory = Buffer.alloc(6 + 16 * sizes.length);
  directory.writeUInt16LE(1, 2); // ICO
  directory.writeUInt16LE(sizes.length, 4);
  let offset = directory.length;
  const images = sizes.map((size, i) => {
    const image = png(svg, size);
    const entry = 6 + i * 16;
    directory[entry] = directory[entry + 1] = size;
    directory.writeUInt16LE(1, entry + 4);
    directory.writeUInt16LE(32, entry + 6);
    directory.writeUInt32LE(image.length, entry + 8);
    directory.writeUInt32LE(offset, entry + 12);
    offset += image.length;
    return image;
  });
  return Buffer.concat([directory, ...images]);
}

export function stageIcons(output) {
  const svg = readFileSync(source, 'utf8');
  const ico = favicon(svg);
  const apple = png(svg, 180, true);
  mkdirSync(join(output, 'northstar'), { recursive: true });
  writeFileSync(join(output, 'northstar/icon.svg'), svg);
  writeFileSync(join(output, 'favicon.ico'), ico);
  writeFileSync(join(output, 'apple-touch-icon.png'), apple);
}

if (import.meta.main) {
  if (process.argv.length !== 3) throw new Error('Usage: node tools/stage-northstar-icons.mjs WEB_DIRECTORY');
  stageIcons(process.argv[2]);
}
