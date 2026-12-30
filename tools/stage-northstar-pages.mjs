// Adapt the standalone exports at build time. The hosted pages need no
// runtime filters and the original media stays available to the artist.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { guideRevision } from './stage-northstar-client.mjs';
import { stageIcons } from './stage-northstar-icons.mjs';

const [, output, player] = process.argv.slice(2);
stageIcons(output);

// A previously versioned player must keep its own renderer and worker hashes.
// Bring its original two-line loading logo up to date from the current template.
let html = readFileSync(player, 'utf8');
const production = process.env.CRYSTAL_NORTHSTAR_RELEASE === '1';
const pixelsOnly = !production && process.env.CRYSTAL_NORTHSTAR_2D === '1';
function releasePage(page) {
  return page.replace(/<html\b([^>]*)>/, (_, attributes) =>
    '<html' + attributes.replace(/ data-(?:pixels-only|northstar-release)\b/g, '') + ' data-northstar-release>');
}
if (production) {
  const { hosted } = JSON.parse(readFileSync(new URL('./northstar-release.json', import.meta.url)));
  html = releasePage(html)
    .replace(/data-pack="[a-f0-9]*"/, 'data-pack="' + hosted + '"')
    .replace(/\s*<a [^>]*data-view="tui"[^>]*>[\s\S]*?<\/a>/g, '');
}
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
if (production) {
  home = releasePage(home)
    .replace(/\s*<a href="#play\/tui">[^<]*<\/a>/g, '')
    .replace('2D · 3D · TUI', '2D · 3D');
}
if (pixelsOnly) {
  home = home.replace('<html lang="en">', '<html lang="en" data-pixels-only>')
    .replace(/\s*<a href="#play\/(?:3d|2d|tui)">[^<]*<\/a>/g, '')
    .replace(/\s*<div><dt>Change view<\/dt>.*?<\/div>/, '');
}
// Manual Cloudflare Web Analytics only. Leave unset with edge injection.
// This is the public site identifier from the snippet, never an API key.
const analytics = process.env.NORTHSTAR_WEB_ANALYTICS_TOKEN;
if (analytics && process.env.CRYSTAL_NORTHSTAR_RELEASE === '1') {
  if (!/^[0-9a-f]{32}$/.test(analytics)) throw Error('Invalid Web Analytics site token');
  home = home.replace('</head>', '<meta name="northstar-analytics" content="' + analytics + '">\n</head>');
}
const revision = await guideRevision(process.env.NORTHSTAR_MAP_DIR);
home = home.replace(/(\/northstar\/(?:home\.(?:css|js)|lake\.js))(?:\?v=[^"]*)?"/g, '$1?v=' + revision + '"');
const downloads = [...home.matchAll(/href="(\/downloads\/[^"]+)"/g)];
if (!downloads.every(([, path]) => existsSync(join(output, path)))) {
  home = home.replace('id="open-menu"', 'id="open-menu" hidden')
    .replace('id="links"', 'id="links" hidden');
} else if (process.env.CRYSTAL_NORTHSTAR_RELEASE === '1') {
  // Edge caches can retain a prior installer for hours at the stable URL.
  // Use the signed release number for a fresh cache key on every platform.
  const { desktopPlan, desktopHas3d, installers } = await import('./northstar-release.mjs');
  // Browser and desktop releases can move independently. Old signed
  // installers have no Graphics switch.
  if (!desktopHas3d()) {
    home = home.replace('Play offline · 2D &amp; 3D', 'Play offline')
      .replace(/\s*<p class="download-views">.*?<\/p>/, '');
  }
  for (const [platform, name] of Object.entries(installers)) {
    const link = '/downloads/' + name;
    home = home.replace('href="' + link + '"', 'href="' + link + '?v=' + desktopPlan(platform).version + '"');
  }
  if (!desktopHas3d() && desktopPlan('macos').views?.includes('3d')) {
    home = home.replace('Intel &amp; Apple Silicon · PKG', 'Intel &amp; Apple Silicon · 2D &amp; 3D · PKG');
  }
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
