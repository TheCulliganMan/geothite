// Repackage the supplied Explorer HTML in the exporter's existing --linked
// format. Leave every Rust-produced recording, comparison and part unchanged.
import { createReadStream } from 'node:fs';
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';

const [source, destination] = process.argv.slice(2);
if (!destination || resolve(source) === resolve(destination, 'index.html')) {
  throw new Error('Pass a source Explorer HTML file and a separate output directory');
}
const recordings = join(destination, 'Recordings');
await mkdir(recordings, { recursive: true });
const page = [];
const ids = new Set();
const lines = createInterface({ input: createReadStream(source), crlfDelay: Infinity });
for await (const line of lines) {
  if (line.startsWith('<script type="application/json" id="catalog">')) {
    page.push(line.replaceAll('"Minnesota Route ', '"North Star Route ')
      .replaceAll('"place":"Minnesota"', '"place":"North Star"')
      .replaceAll(' · Minnesota River Valley', ' · North Star River Valley'));
    continue;
  }
  if (!line.startsWith('<script type="application/octet-stream"')) {
    page.push(line);
    continue;
  }
  const tag = /^<script type="application\/octet-stream" id="wav-([\w-]+)"(?: data-file="(Recordings\/[\w-]+\.js)")?>/.exec(line);
  if (!tag || !line.endsWith('</script>') || ids.has(tag[1])) throw new Error('Invalid Explorer recording tag');
  const [, id, linked] = tag;
  ids.add(id);
  const path = `Recordings/${id}.js`;
  const output = join(destination, path);
  if (linked) {
    await copyFile(join(dirname(source), linked), output);
  } else {
    const payload = line.slice(tag[0].length, -'</script>'.length);
    if (!/^[A-Za-z0-9+/]+=*$/.test(payload)) throw new Error(`Invalid recording data for ${id}`);
    await writeFile(output, `document.currentScript.wav='${payload}';\n`);
  }
  page.push(`<script type="application/octet-stream" id="wav-${id}" data-file="${path}"></script>`);
}
if (!ids.size) throw new Error('Missing Explorer recordings');
const bridge = '<script src="../sounds.js"></script>';
// Existing exports embed their own player. Ship playback fixes with the
// site without requiring the artist to re-export the recording library.
const player = await readFile(new URL('../crates/crystal-assets/examples/sound_explorer/player.js', import.meta.url), 'utf8');
const inlinePlayer = /<script>'use strict';[\s\S]*?<\/script>/;
const exported = page.join('\n').replace(bridge, '');
if (!inlinePlayer.test(exported)) throw new Error('Missing Explorer player');
// Match the Explorer's exact route search to the renamed location captions.
const html = exported.replace(inlinePlayer, () => `<script>${player}</script>`)
  .replace('<title>Northstar · ', '<title>North Star · ')
  .replace('class="wordmark">Northstar<', 'class="wordmark">North Star<')
  .replace('(?:minnesota )?route', '(?:north star )?route')
  .replace("place==='Minnesota Route '", "place==='North Star Route '");
await writeFile(join(destination, 'index.html'), html.replace('</body>', bridge + '</body>'));
console.log(`Linked ${ids.size} Explorer recordings`);
