// Read offline exports as data. Only the original compressed WAV bytes enter
// the public recordings directory, never executable wrappers from the export.
import { createReadStream } from 'node:fs';
import { lstat, mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { gunzipSync } from 'node:zlib';

const [source, destination] = process.argv.slice(2);
if (!destination || resolve(source) === resolve(destination, 'index.html')) {
  throw new Error('Pass a source Explorer HTML file and a separate output directory');
}
const recordings = join(destination, 'Recordings');
await mkdir(recordings, { recursive: true });
const tags = [];
let panorama, catalog;
const ids = new Set();
const lines = createInterface({ input: createReadStream(source), crlfDelay: Infinity });
for await (const line of lines) {
  if (line.includes('class="cover"')) {
    panorama = line.match(/background-image:url\((data:image\/png;base64,[A-Za-z0-9+/]+=*)\)/)?.[1];
  }
  if (line.startsWith('<script type="application/json" id="catalog">')) {
    if (catalog || !line.endsWith('</script>')) throw new Error('Invalid Explorer catalog');
    const entries = JSON.parse(line.slice(line.indexOf('>') + 1, -'</script>'.length));
    if (!Array.isArray(entries) || !entries.length) throw new Error('Empty Explorer catalog');
    const data = JSON.stringify(entries).replaceAll('<', '\\u003c')
      .replaceAll('"Minnesota Route ', '"Northstar Route ')
      .replaceAll('"place":"Minnesota"', '"place":"Northstar"')
      .replaceAll(' · Minnesota River Valley', ' · Northstar River Valley');
    catalog = '<script type="application/json" id="catalog">' + data + '</script>';
    continue;
  }
  if (!line.startsWith('<script type="application/octet-stream"')) continue;
  const tag = /^<script type="application\/octet-stream" id="wav-([\w-]+)"(?: data-file="(Recordings\/[\w-]+\.js)")?>/.exec(line);
  if (!tag || !line.endsWith('</script>') || ids.has(tag[1])) throw new Error('Invalid Explorer recording tag');
  const [, id, linked] = tag;
  ids.add(id);
  const path = `Recordings/${id}.wavz`;
  let payload = line.slice(tag[0].length, -'</script>'.length);
  if (linked) {
    const file = join(dirname(source), linked);
    if (payload || linked !== `Recordings/${id}.js` || !(await lstat(file)).isFile()) {
      throw new Error(`Invalid recording link for ${id}`);
    }
    const wrapper = await readFile(file, 'utf8');
    payload = /^document\.currentScript\.wav='([A-Za-z0-9+/]+=*)';(?:\r?\n)?$/.exec(wrapper)?.[1];
  }
  const bytes = Buffer.from(payload || '', 'base64');
  if (!bytes.length || bytes.toString('base64') !== payload) throw new Error(`Invalid recording data for ${id}`);
  const wav = gunzipSync(bytes, { maxOutputLength: 64 * 1024 * 1024 });
  if (wav.toString('ascii', 0, 4) !== 'RIFF' || wav.toString('ascii', 8, 12) !== 'WAVE') {
    throw new Error(`Invalid WAV for ${id}`);
  }
  await writeFile(join(destination, path), bytes);
  tags.push(`<script type="application/octet-stream" id="wav-${id}" data-file="${path}"></script>`);
}
if (!ids.size || !catalog || !panorama) throw new Error('Missing Explorer recordings, catalog or panorama');
const bridge = '<script src="../sounds.js"></script>';
// Pair the current controls and styles with their player, even when the
// supplied Rust export predates a change to the playback UI.
const root = new URL('../crates/crystal-assets/examples/sound_explorer/', import.meta.url);
const [template, style, player] = await Promise.all(['index.html', 'style.css', 'player.js']
  .map(name => readFile(new URL(name, root), 'utf8')));
const library = [catalog, `<script>${player}</script>`, ...tags, bridge].join('\n');
// Match the Explorer's exact route search to the renamed location captions.
const html = template.replace('/*STYLE*/', () => style).replace('{{PANORAMA}}', panorama)
  .replace('<!--LIBRARY-->', () => library)
  .replaceAll('North Star', 'Northstar')
  .replace('(?:minnesota )?route', '(?:north star )?route')
  .replace("place==='Minnesota Route '", "place==='Northstar Route '");
await writeFile(join(destination, 'index.html'), html);
console.log(`Linked ${ids.size} Explorer recordings`);
