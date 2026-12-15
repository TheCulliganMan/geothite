import { copyFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

// The self-contained gallery is an external render, like the sound library.
// Keep the guide usable when a local preview has no gallery.
const [, , output, gallery] = process.argv;
if (!output || !gallery) throw new Error('Expected a web root and move gallery');
const destination = join(output, 'minnesota-moves.html');
copyFileSync(gallery, destination);
writeFileSync(destination + '.gz', gzipSync(readFileSync(destination), { level: 9 }));
const guide = join(output, 'pokedex', 'moves.html');
if (existsSync(guide)) {
  const original = readFileSync(guide, 'utf8');
  const link = '<p><a href="/minnesota-moves.html" target="_blank" rel="noopener">Watch all 100 Minnesota moves ↗</a></p>';
  const updated = original.replace(link, '').replace('<h1>Moves</h1>', '<h1>Moves</h1>' + link);
  writeFileSync(guide, updated);
  writeFileSync(guide + '.gz', gzipSync(updated));
}
