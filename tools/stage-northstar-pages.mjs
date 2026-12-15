// Adapt the standalone exports at build time. The hosted pages need no
// runtime filters and the original media stays available to the artist.
import { copyFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { join } from 'node:path';
import { stageIcons } from './stage-northstar-icons.mjs';

const [, output, player] = process.argv.slice(2);
stageIcons(output);

// The self-contained gallery is an external render, like the sound library.
// Keep the guide usable when a local preview has no gallery.
const gallery = process.env.CRYSTAL_NORTHSTAR_MOVE_GALLERY;
if (gallery) {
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
}

// A previously versioned player must keep its own renderer and worker hashes.
// Bring its original two-line loading logo up to date from the current template.
let html = readFileSync(player, 'utf8');
// Public Northstar releases always use the classic renderer. The separate
// preview flag lets a local build exercise the same routes without signing.
const pixelsOnly = process.env.CRYSTAL_NORTHSTAR_RELEASE === '1' ||
  process.env.CRYSTAL_NORTHSTAR_2D === '1';
if (pixelsOnly) {
  html = html.replace('<html lang="en">', '<html lang="en" data-pixels-only>')
    .replace('/view-navigation.css"', '/view-navigation.css?v=20261213-pixels"')
    .replace(/<nav id="view-navigation"[\s\S]*?<\/nav>/, '<nav id="view-navigation" hidden></nav>')
    .replace('./view-navigation.js\'', './view-navigation.js?v=20261213-pixels\'');
}
if (html.includes('<title>Northstar · Minnesota</title>')) {
  const template = readFileSync(new URL('../web-client/index.html', import.meta.url), 'utf8');
  const logo = /<h1 class="game-title">[\s\S]*?<\/h1>/;
  html = html.replace(logo, template.match(logo)[0])
    .replace('Northstar · Minnesota', 'Northstar')
    .replace('Play Northstar in Minnesota', 'Play Northstar')
    .replaceAll('Minnesota Pokédex', 'Northwoods Pokédex');
}
// A browser-only preview can be staged without any desktop archives.
let home = readFileSync(new URL('../web-client/northstar/index.html', import.meta.url), 'utf8');
if (pixelsOnly) {
  home = home.replace('<html lang="en">', '<html lang="en" data-pixels-only>')
    .replace(/\s*<a href="#play\/(?:3d|2d|tui)">[^<]*<\/a>/g, '')
    .replace(/\s*<div><dt>Change view<\/dt>.*?<\/div>/, '');
}
const downloads = [...home.matchAll(/href="(\/downloads\/[^"]+)"/g)];
if (!downloads.every(([, path]) => existsSync(join(output, path)))) {
  home = home.replace('id="open-menu"', 'id="open-menu" hidden')
    .replace('id="links"', 'id="links" hidden');
} else if (process.env.CRYSTAL_NORTHSTAR_RELEASE === '1') {
  // Edge caches can retain a prior installer for hours at the stable URL.
  // Use the signed release number for a fresh cache key on every platform.
  const { release } = await import('./northstar-release.mjs');
  home = home.replace(/href="(\/downloads\/Northstar-[^"]+)"/g, 'href="$1?v=' + release.version + '"');
}
writeFileSync(join(output, 'index.html.next'), home);

const icons = home.match(/<link rel="(?:icon|apple-touch-icon)"[^>]*>/g).join('\n');
// Raw player and Explorer URLs remain valid bookmarks, but always open in
// the main navigation. Install these before either embedded client starts.
function companion(page, section, destination) {
  const clean = page.replace(/<link rel="stylesheet" href="\/northstar\/companion\.css[^"]*">\s*/g, '')
    .replace(/<link rel="(?:icon|apple-touch-icon)"[^>]*>\s*/g, '')
    .replace(/<!-- northstar-frame -->[\s\S]*?<!-- \/northstar-frame -->\s*/, '');
  const head = [
    '<!-- northstar-frame -->',
    icons,
    // Some versioned game pages already handle direct player links.
    ...(section === 'play' && clean.includes("location.pathname === '/player.html'") ? [] :
      ['<script>if (self === top) location.replace(' + destination + ');</script>']),
    '<!-- /northstar-frame -->',
  ].join('\n');
  return clean.replace(/<html([^>]*)>/, (_, attributes) =>
    '<html' + attributes.replace(/ data-companion="[^"]*"/, '') + ' data-companion="' + section + '">')
    .replace(/<head>/i, '<head>\n' + head)
    .replace(/<\/head>/i, '<link rel="stylesheet" href="/northstar/companion.css?v=20261214-guide">\n</head>');
}
writeFileSync(join(output, 'player.html.next'), companion(html.replaceAll(
  'href="https://geothite.ryanculligan.com/pokedex/"', 'href="/pokedex/"'
).replaceAll('href="/#pokedex"', 'href="/pokedex/"'), 'play', "'/' + location.search + (location.hash.startsWith('#geothite-save=') ? location.hash : '#play')"));
const explorer = join(output, 'northstar/sounds/index.html');
if (existsSync(explorer)) {
  writeFileSync(explorer, companion(readFileSync(explorer, 'utf8'), 'sounds',
    "'/#sounds' + (location.hash ? '/' + location.hash.slice(1) : '')"));
}
