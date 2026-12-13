// Adapt the standalone exports at build time. The hosted pages need no
// runtime filters and the original media stays available to the artist.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { atlasPage, studioPage } from './northstar-scenery.mjs';

const [media, output, player] = process.argv.slice(2);
for (const [tool, prepare] of [['atlas', atlasPage], ['studio', studioPage]]) {
  if (!existsSync(join(media, tool, 'index.html'))) continue;
  const page = prepare(readFileSync(join(media, tool, 'index.html'), 'utf8'))
    .replace('<title>Northstar · ', '<title>North Star · ')
    .replace('<span>Northstar</span>', '<span>North Star</span>')
    .replace('Visit three Minnesota towns', 'Visit three North Star towns')
    .replace('.download="Northstar - "', '.download="North Star - "')
    .replaceAll('"room":"Minnesota"', '"room":"North Star"');
  writeFileSync(join(output, 'northstar', tool, 'index.html'), page);
}

// A previously versioned player must keep its own renderer and worker hashes.
// Bring its original two-line loading logo up to date from the current template.
let html = readFileSync(player, 'utf8');
if (html.includes('<title>Northstar · Minnesota</title>')) {
  const template = readFileSync(new URL('../web-client/index.html', import.meta.url), 'utf8');
  const logo = /<h1 class="game-title">[\s\S]*?<\/h1>/;
  html = html.replace(logo, template.match(logo)[0])
    .replace('Northstar · Minnesota', 'North Star')
    .replace('Play Northstar in Minnesota', 'Play North Star')
    .replaceAll('Minnesota Pokédex', 'Northwoods Pokédex')
    .replaceAll(/(>|aria-label="|content="|textContent = ')Northstar\b/g, '$1North Star');
}
writeFileSync(join(output, 'player.html.next'),
  html.replaceAll('href="https://geothite.ryanculligan.com/pokedex/"', 'href="/#pokedex"'));

// A browser-only preview can be staged without any desktop archives.
let home = readFileSync(new URL('../web-client/northstar/index.html', import.meta.url), 'utf8');
const downloads = [...home.matchAll(/href="(\/downloads\/[^"]+)"/g)];
if (!downloads.every(([, path]) => existsSync(join(output, path)))) {
  home = home.replace('id="open-menu"', 'id="open-menu" hidden')
    .replace('id="links"', 'id="links" hidden');
}
writeFileSync(join(output, 'index.html.next'), home);
