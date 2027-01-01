// Update a local copy of a Rust-exported Pokédex. Its catalog and media may
// belong to a versioned release, so only redirect the presentation files.
import { copyFileSync, cpSync, lstatSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join, resolve } from 'node:path';
import { JSDOM } from 'jsdom';
import { refreshDexShell } from './refresh-northstar-dex-shell.mjs';
import { applySpriteCraft, loadSpriteCraft } from './northstar-sprite-craft.mjs';

const [input, output] = process.argv.slice(2);
if (!output || process.argv.length !== 4) {
  throw new Error('Usage: node tools/stage-northstar-dex.mjs EXPORTED_POKEDEX STAGED_SITE/pokedex');
}
// Copy only artwork and data. Older export directories contain entire sites.
const shell = readFileSync(join(output, '../index.html'), 'utf8');
if (!shell.includes('id="pokedex"')) throw new Error('Stage the Northstar shell before the guide');
mkdirSync(join(output, 'species'), { recursive: true });
const catalog = readFileSync(join(input, 'index.html'), 'utf8')
  .match(/href="\/pokedex\/((?:releases\/[\w-]+\/)?pokedex\.json)"/)?.[1];
if (!catalog) throw new Error('Missing local Pokédex catalog link');
cpSync(input, output, { recursive: true, filter: file => {
  const info = lstatSync(file);
  if (info.isDirectory()) return true;
  return info.isFile() && (resolve(file) === resolve(input, catalog) || /\.(?:png|webp|gif|jpg|mp4)$/i.test(file));
} });
// Art also ships when the site reuses an export without a new game record set.
const craft = loadSpriteCraft();
mkdirSync(join(output, craft.prefix), { recursive: true });
for (const [name, png] of craft.assets) writeFileSync(join(output, craft.prefix, name), png);
const data = JSON.parse(readFileSync(join(input, catalog), 'utf8'));
let download = catalog;
if (Array.isArray(data.species)) {
  for (const row of data.species) {
    const words = craft.normal.get(row.identity.id);
    if (words) row.normal_rgb555 = words;
  }
  data.sprite_craft_release = craft.prefix;
  const body = JSON.stringify(data);
  const hash = createHash('sha256').update(body).digest('hex').slice(0, 20);
  download = 'releases/northstar-' + hash + '/pokedex.json';
  mkdirSync(join(output, dirname(download)), { recursive: true });
  writeFileSync(join(output, download), body);
}
const source = name => new URL(`../web-client/pokedex/${name}`, import.meta.url);
const read = name => readFileSync(source(name), 'utf8');
const entryTemplate = JSDOM.fragment(read('entry.html'));
const movesTemplate = JSDOM.fragment(read('moves.html'));
// Join the Rust-exported move credits at staging time. A shared battle effect
// may have a completely different name from the move that plays it.
const player = new JSDOM(readFileSync(join(output, '../northstar/sounds/index.html'), 'utf8'));
const effects = JSON.parse(required(player.window.document, '#catalog').textContent)
  .filter(track => track.kind === 'sound_effect');
player.window.close();
if (!effects.length) throw new Error('Stage the Northstar Sound Explorer with effects before the Pokédex');
const moveKey = name => name.toUpperCase().replace(/[^A-Z0-9]+/g, '_');

function required(root, selector) {
  const node = root.querySelector(selector);
  if (!node) throw new Error(`Expected an exported Pokédex with ${selector}`);
  return node;
}

function updateIndex(document) {
  const cards = required(document, '#species-grid');
  const families = required(document, '#family-grid');
  required(cards, '.pokemon-card[data-id]');
  required(families, '.family-card[data-family]');
  // Older releases can retain stale encounter and media data for cut designs.
  for (const card of cards.querySelectorAll('.pokemon-card[data-cut=true]')) {
    card.querySelector('.species-media')?.remove();
    card.removeAttribute('data-location-search');
  }
  const slots = {
    ASSET_BASE: '/pokedex',
    HEADER: required(document, '.site-header').outerHTML,
    FOOTER: required(document, '.site-footer').outerHTML,
    SPECIES_COUNT: cards.querySelectorAll('.pokemon-card:not([data-cut=true])').length,
    FAMILY_COUNT: families.querySelectorAll('.family-card:not([data-cut=true])').length,
    CARDS: cards.innerHTML,
    FAMILIES: families.innerHTML,
    TYPE_FILTERS: required(document, '.type-options').innerHTML,
    REGIONS: [...required(document, '#region-filter').options]
      .filter(option => option.value).map(option => option.outerHTML).join(''),
    MOTION_CONTROL: document.querySelector('.results-heading [data-walking-toggle]')?.outerHTML ?? '',
  };
  const html = read('index.html').replace(/\{\{(\w+)\}\}/g, (_, key) => {
    if (!Object.hasOwn(slots, key)) throw new Error(`Unknown Pokédex template field ${key}`);
    return slots[key];
  });
  const updated = new JSDOM(html);
  for (const selector of ['.data-download']) {
    required(updated.window.document, selector).replaceWith(required(document, selector));
  }
  const locations = cards.querySelectorAll('.pokemon-card:not([data-cut=true])[data-location-search]');
  if (![...locations].some(card => card.dataset.locationSearch.trim())) {
    const search = required(updated.window.document, '#dex-search');
    search.placeholder = 'Name, #, type or move';
    search.labels[0].textContent = 'Search Pokémon, numbers, types or moves';
  }
  return updated;
}

function updateEntry(document) {
  // Keep generated stats, encounters, learnsets, variants and move animations
  // in place. Only the navigation and comparison link changed in this template.
  const id = document.body.dataset.species;
  const name = required(document, '.entry-intro h1').textContent;
  if (!id) throw new Error(`Missing species ID for ${name}`);
  if (document.querySelector('.cut-notice')) {
    document.querySelector('.species-media')?.remove();
    document.querySelector('.locations-panel')?.remove();
  }
  document.querySelector('.entry-sections')?.remove();
  const sections = required(entryTemplate, '.entry-sections').cloneNode(true);
  for (const link of sections.querySelectorAll('a[href^="#"]')) {
    if (!document.getElementById(link.getAttribute('href').slice(1))) link.remove();
  }
  required(document, '.entry-hero').before(sections);
  document.querySelector('.stat-panel .compare-button')?.remove();
  const compare = required(entryTemplate, '.compare-button').cloneNode(true);
  compare.href = compare.getAttribute('href').replace('{{ID}}', encodeURIComponent(id));
  compare.firstChild.textContent = compare.firstChild.textContent.replace('{{NAME}}', () => name);
  required(document, '.stat-panel .stat-bars').after(compare);
}

function updateMoves(document) {
  const index = required(document, '.move-index');
  const tools = required(movesTemplate, '.move-tools').cloneNode(true);
  required(tools, '.move-index').replaceWith(index.cloneNode(true));
  (index.closest('.move-tools') ?? index).replaceWith(tools);
  required(document, '.moves-intro').replaceWith(required(movesTemplate, '.moves-intro').cloneNode(true));
}

function addSounds(document) {
  // Re-staging an existing Northstar export must not duplicate the controls.
  document.querySelectorAll('.dex-effects, .move-sounds, script[src="/northstar/dex-sounds.js"]').forEach(node => node.remove());
  const link = document.createElement('a');
  link.className = 'dex-effects';
  link.textContent = 'Sound Effects';
  link.href = '/#pokedex/effects';
  required(document, '.main-nav').append(link);
  if (document.querySelector('.cut-notice')) return;
  for (const preview of document.querySelectorAll('.battle-preview[data-move-name]')) {
    const move = preview.dataset.moveName;
    const matches = effects.filter(t => t.locations.some(place => moveKey(place) === moveKey(move)));
    if (!matches.length) continue;
    const panel = document.createElement('div');
    panel.className = 'move-sounds';
    panel.setAttribute('role', 'group');
    panel.setAttribute('aria-label', move + ' sound effects');
    const open = link.cloneNode(true);
    open.href += '/' + moveKey(move);
    open.setAttribute('aria-label', 'Explore ' + move + ' sound effects');
    panel.append(open);
    for (const effect of matches) {
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.effect = effect.id;
      button.textContent = effect.name;
      button.setAttribute('aria-label', 'Play ' + effect.name + ' sound effect');
      button.setAttribute('aria-pressed', 'false');
      panel.append(button);
    }
    preview.append(panel);
  }
}

// Older exports supply the card labels, region options and species copy.
// Keep filter values, links and embedded data intact across editions.
function updateRegion(document) {
  const rename = value => value.replace(/\bMinnesota\b/g, 'Northstar');
  const text = document.createTreeWalker(document, document.defaultView.NodeFilter.SHOW_TEXT);
  while (text.nextNode()) {
    const node = text.currentNode;
    if (node.data.includes('Minnesota') && !node.parentElement.matches('script, style')) {
      node.data = rename(node.data);
    }
  }
  const description = document.querySelector('meta[name=description]');
  if (description) description.content = rename(description.content);
  for (const name of ['aria-label', 'alt', 'title', 'data-search', 'data-location-search']) {
    for (const element of document.querySelectorAll(`[${name}*="Minnesota"]`)) {
      element.setAttribute(name, rename(element.getAttribute(name)));
    }
  }
}

function stage(file, page) {
  const path = join(output, file);
  let dom = new JSDOM(readFileSync(join(input, file), 'utf8'));
  if (dom.window.document.body.dataset.page !== page) throw new Error(`Unexpected Pokédex page: ${path}`);
  if (page === 'index') {
    const updated = updateIndex(dom.window.document);
    dom.window.close();
    dom = updated;
  }
  const { document } = dom.window;
  if (page === 'index') required(document, '.data-download').setAttribute('href', '/pokedex/' + download);
  applySpriteCraft(craft, document.body);
  if (page === 'entry') updateEntry(document);
  if (page === 'moves') updateMoves(document);
  updateRegion(document);
  addSounds(document);
  // Only generated guide content goes in the shell. Never ship the old
  // export's scripts, site navigation, icons, or a second audio player.
  document.querySelectorAll('.site-header .brand, .site-header .play-link, .footer-brand').forEach(node => node.remove());
  required(document, '.main-nav').setAttribute('aria-label', 'Pokédex sections');
  const media = document.querySelector('.entry-hero .species-media');
  const species = document.body.dataset.species;
  if (media && /^MN_\d+$/.test(species)) {
    const cry = document.createElement('a');
    cry.href = '/#sounds/CRY_' + species;
    cry.className = 'explore-cry';
    cry.textContent = 'Open in Sound Explorer →';
    media.after(cry);
  }
  const title = document.title.replace(/ · Geothite$/, '');
  const template = document.createElement('template');
  template.id = 'guide-page';
  template.dataset.title = 'Northstar · ' + title;
  template.dataset.page = page;
  const container = document.createElement('div');
  container.tabIndex = -1;
  container.className = 'dex-page';
  Object.assign(container.dataset, document.body.dataset);
  for (const node of document.body.querySelectorAll('script, style, link, iframe')) node.remove();
  container.append(...document.body.childNodes);
  template.content.append(container);
  const description = document.querySelector('meta[name=description]');
  const html = shell
    .replace('<title>Northstar</title>', () => '<title>Northstar · ' + title.replaceAll('&', '&amp;').replaceAll('<', '&lt;') + '</title>')
    .replace(/<meta name="description"[^>]*>/, original => description?.outerHTML ?? original)
    .replace('</body>', () => template.outerHTML.replaceAll('Geothite battles', 'Northstar battles') + '\n</body>');
  if (/(?:\{\{|\}\}|%7B|%7D)/i.test(html)) throw new Error(`Unresolved Pokédex template field in ${path}`);
  writeFileSync(path, refreshDexShell(shell, html));
  dom.window.close();
}

const entries = readdirSync(join(input, 'species')).filter(name => name.endsWith('.html'));
if (!entries.length) throw new Error('Missing exported Pokédex entries');
stage('index.html', 'index');
stage('moves.html', 'moves');
stage('state-fair.html', 'state-fair');
for (const file of entries) stage(join('species', file), 'entry');

// Scope the export's document selectors to the guide's shadow root. The
// same source styles still apply directly to the artist's standalone export.
const styles = ['style.css', 'media.css', 'locations.css', 'state-fair-nav.css', 'state-fair.css', '../northstar/pokedex.css'];
const scoped = styles.map(read).join('\n')
  .replaceAll(':root', ':host')
  .replace(/^html\b/gm, ':host')
  .replace(/^body\b/gm, '.dex-page');
writeFileSync(join(output, 'style.css'), scoped);
for (const file of ['app.js', 'state-fair.js']) {
  copyFileSync(source(file), join(output, file));
}
console.log(`Staged the Northwoods Pokédex with ${entries.length} species pages`);
