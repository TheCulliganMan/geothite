/** Reconcile the staged Northwoods guide with the game's exported records.
 * The release owns the shell, asset paths, animations, archives and artwork.
 * Only the 225 active entries, Moves, index and versioned download change.
 */
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { JSDOM } from 'jsdom';
import { loadSpriteCraft, craftSpriteUrl } from './northstar-sprite-craft.mjs';

const [data, site, output, report] = process.argv.slice(2);
assert(output, 'Usage: node tools/sync-northstar-dex.mjs RECORD_DIR STAGED_DEX DELTA_DIR|--check [REPORT.json]');
const read = path => readFileSync(path, 'utf8');
const load = name => JSON.parse(read(join(data, name + '.json')));
const records = load('records');
const moves = load('moves');
const provenance = load('provenance');
const areas = new Map(load('areas').map(row => [row.id, row.areas]));
const byId = new Map(records.map(row => [row.id, row]));
const byName = new Map(records.map(row => [row.runtime_name, row]));
assert.equal(records.length, 225);
assert.equal(byId.size, 225);
assert.equal(byName.size, 225);
assert.match(provenance.pack_sha256, /^[a-f0-9]{64}$/);
assert.match(provenance.pack_content_hash, /^[a-f0-9]{64}$/);
assert.equal(areas.size, records.length);

const changes = [];
const spriteCraft = loadSpriteCraft();
function change(id, field, before, after, apply) {
  if (isDeepStrictEqual(before, after)) return;
  changes.push({ id, field, before, after });
  apply();
}
function field(id, prefix, obj, key, value) {
  change(id, prefix + key, obj[key], value, () => { obj[key] = value; });
}
function write(path, body) {
  if (output === '--check') return;
  const destination = join(output, path);
  mkdirSync(dirname(destination), { recursive: true });
  writeFileSync(destination, body);
}

// Parse only the inert guide fragment. Never execute downloaded HTML, rewrite
// the surrounding game's release shell, or fetch linked assets.
function page(path) {
  const source = read(join(site, path));
  const match = /<template id="guide-page"[^>]*>([\s\S]+?)<\/template>/.exec(source);
  assert(match, 'Missing Northstar guide template in ' + path);
  const root = JSDOM.fragment(match[1]).querySelector('.dex-page');
  assert(root, 'Missing guide content in ' + path);
  // All card, evolution, and specimen state URLs for these exact stable
  // species point at the same immutable artwork release as the native edit.
  for (const image of root.querySelectorAll('img')) {
    for (const attr of [...image.attributes]) {
      const revised = craftSpriteUrl(spriteCraft, attr.value);
      change(path, 'sprite.' + attr.name, attr.value, revised,
        () => image.setAttribute(attr.name, revised));
    }
  }
  return { root, save: () => write(path, source.replace(match[0],
    () => match[0].replace(match[1], () => root.outerHTML))) };
}
const all = (root, selector) => [...root.querySelectorAll(selector)];
const one = (root, selector) => {
  const node = root.querySelector(selector);
  assert(node, 'Missing ' + selector + ' on ' + (root.dataset?.species ?? 'guide'));
  return node;
};
const text = (root, selector) => one(root, selector).textContent.trim();
const element = (tag, content, className) => {
  const node = index.root.ownerDocument.createElement(tag);
  if (content != null) node.textContent = content;
  if (className) node.className = className;
  return node;
};
const index = page('index.html');
const link = one(index.root, '.data-download');
const sourcePath = link.getAttribute('href').match(/^\/pokedex\/((?:releases\/[\w-]+\/)?pokedex\.json)$/)?.[1];
assert(sourcePath, 'Invalid catalog download path');
const catalog = JSON.parse(read(join(site, sourcePath)));
const cards = all(index.root, '.pokemon-card[data-cut=false]');
const ids = records.map(row => row.id);
function assertMembership(actual, expected, label) {
  assert.equal(new Set(actual).size, actual.length, label + ' duplicate ID');
  assert.deepEqual(actual.toSorted(), expected.toSorted(), label + ' membership diverged');
}
// Stable IDs, not legacy display numbers, are the release join key. Never
// create a card or rewrite a media URL to accommodate an order revision.
const previousIds = catalog.species.map(row => row.identity.id);
assertMembership(previousIds, ids, 'Catalog');
assertMembership(cards.map(card => card.dataset.id), ids, 'Guide');
const catalogById = new Map(catalog.species.map(row => [row.identity.id, row]));
const cardsById = new Map(cards.map(card => [card.dataset.id, card]));
change('guide', 'catalog.order', previousIds, ids, () => {
  catalog.species = ids.map(id => catalogById.get(id));
});
// Move the existing active nodes through their original slots. Archived
// cards, section headings and all non-card nodes remain exactly where they
// were and no active artwork or saved-notebook identity is replaced.
function reorderActive(nodes, expected, key, label) {
  const actual = nodes.map(node => node.dataset[key]);
  assertMembership(actual, expected, label);
  const byKey = new Map(nodes.map(node => [node.dataset[key], node]));
  assert(nodes.every(node => node.parentElement === nodes[0].parentElement), label + ' split parent');
  change('guide', label + '.order', actual, expected, () => {
    const slots = nodes.map(node => {
      const placeholder = node.ownerDocument.createComment('active-card-slot');
      node.replaceWith(placeholder);
      return placeholder;
    });
    slots.forEach((slot, index) => slot.replaceWith(byKey.get(expected[index])));
  });
}
reorderActive(cards, ids, 'id', 'cards');
const links = new Map(cards.map(card => [card.dataset.id, one(card, '.card-link').getAttribute('href')]));
const badges = new Map(all(index.root, '.pokemon-card .type-badge').map(el => [el.textContent.toUpperCase(), el]));
function badge(type) {
  const base = badges.get(type === 'CURSE_TYPE' ? 'NORMAL' : type);
  assert(base, 'Unsupported type ' + type);
  const node = base.cloneNode(true);
  if (type === 'CURSE_TYPE') {
    node.textContent = 'Curse Type';
    node.setAttribute('aria-label', 'Curse Type type');
  }
  return node;
}
const title = id => id.toLowerCase().split('_').map(s => s[0].toUpperCase() + s.slice(1)).join(' ');
// Preserve the guide's spacing for cartridge labels such as SOLARBEAM.
const moveNames = new Map(catalog.moves.map(m => [m.id, m.display_name]));
for (const [id, name] of Object.entries({
  PSYCHIC_M: 'Psychic', SOLARBEAM: 'Solar Beam', THUNDERSHOCK: 'Thunder Shock',
  ANCIENTPOWER: 'Ancient Power', EXTREMESPEED: 'Extreme Speed', DRAGONBREATH: 'Dragon Breath',
  DYNAMICPUNCH: 'Dynamic Punch', SANDATTACK: 'Sand Attack', POISONPOWDER: 'Poison Powder',
  THUNDERPUNCH: 'Thunder Punch', SONICBOOM: 'Sonic Boom', BUBBLEBEAM: 'Bubble Beam',
  DOUBLESLAP: 'Double Slap', SELFDESTRUCT: 'Self-Destruct', VICEGRIP: 'Vice Grip',
})) moveNames.set(id, name);
const display = id => {
  const move = moves[id];
  assert(move, 'Missing game move ' + id);
  return moveNames.get(id) ?? title((move.display_name || id).replace(/[ -]/g, '_'));
};
const number = row => String(row.number).padStart(3, '0');
const total = row => Object.values(row.base_stats).reduce((a, b) => a + b, 0);
const machines = new Set(catalog.machine_catalog.map(item => item.move_id));
const lines = new Map();
for (const [i, row] of records.entries()) {
  const { id } = row;
  const species = catalogById.get(id);
  const { identity, family, profile } = species;
  assert.equal(row.number, i + 1);
  field(id, 'catalog.', identity, 'regional_number', row.number);
  assert.equal(identity.name, row.name, id + ' name');
  assert.equal(profile.id, id);
  assert(row.evolutions.length <= 1, id + ' needs a branching evolution layout');
  const next = row.evolutions[0];
  assert.equal(identity.evolves_to, next ? byName.get(next.species)?.id : null, id + ' evolution target');
  assert.deepEqual(profile.evolution, next ? { method: next.method, level: next.level } : null, id + ' evolution method');
  if (!lines.has(family)) lines.set(family, []);
  lines.get(family).push(row);
  field(id, 'catalog.', identity, 'types', row.types);
  for (const key of ['base_stats', 'classification', 'dex_pages', 'level_moves', 'egg_moves', 'tmhm_moves',
    'height_inches', 'weight_tenths_lb', 'catch_rate', 'growth_rate', 'base_exp', 'held_items',
    'gender_ratio', 'egg_groups', 'hatch_cycles']) {
    assert(Object.hasOwn(row, key), id + ' missing ' + key);
    field(id, 'catalog.', profile, key, row[key]);
  }
  field(id, 'catalog.', species, 'machine_learnset',
    catalog.machine_catalog.filter(item => row.tmhm_moves.includes(item.move_id)));
  field(id, 'catalog.', species, 'tutor_moves', row.tmhm_moves.filter(move => !machines.has(move)));
  assert(areas.has(id), id + ' missing field guide');
  field(id, 'catalog.', species, 'areas', areas.get(id));
}

// Keep the animation library scoped to clips that really exist. Newly taught
// moves without a recorded clip still belong in the searchable learnsets.
const gallery = page('moves.html');
const clips = new Map(all(gallery.root, '.move-animation-card').map(node => [node.dataset.moveId, node]));
const learned = new Map();
for (const move of catalog.moves) {
  const clip = clips.get(move.id);
  assert(clip, 'Missing animation for ' + move.id);
  const learners = records.flatMap(r => r.level_moves.filter(([, id]) => id === move.id)
    .map(([level]) => ({ level, runtime_name: r.runtime_name, species_id: r.id })));
  assert.deepEqual(Object.fromEntries(Object.keys(move.battle).map(k => [k, moves[move.id][k]])),
    move.battle, move.id + ' move metadata');
  const sort = list => list.toSorted((a, b) => a.species_id.localeCompare(b.species_id) || a.level - b.level);
  if (!isDeepStrictEqual(sort(move.learners), sort(learners))) {
    field(move.id, 'catalog.', move, 'learners', learners);
  }
  learned.set(move.id, move.learners);
}
function updateLearners(root, owner) {
  for (const clip of all(root, '.move-animation-card')) {
    const move = clip.dataset.moveId;
    const list = one(clip, '.move-learners');
    const entries = learned.get(move).map(({ species_id, level }) =>
      [links.get(species_id), byId.get(species_id).name, 'Lv. ' + level]);
    const actual = all(list, 'a').map(a => [a.getAttribute('href'), a.firstChild.textContent.trim(), text(a, 'span')]);
    change(owner, 'learners.' + move, actual, entries, () => {
      list.replaceChildren(one(list, '.eyebrow'));
      for (const [url, name, level] of entries) {
        const a = element('a', name + ' ');
        a.setAttribute('href', url);
        a.append(element('span', level));
        list.append(' ', a);
      }
    });
  }
}
updateLearners(gallery.root, 'moves');
gallery.save();

function setText(root, selector, value, id) {
  const node = one(root, selector);
  change(id, selector, node.textContent.trim(), String(value), () => { node.textContent = value; });
}
function setTypes(root, selector, row) {
  const node = one(root, selector);
  change(row.id, selector, all(node, '.type-badge').map(el => el.textContent.toUpperCase()), row.types,
    () => node.replaceChildren(...row.types.map(badge)));
}
function showMoves(root, id, kind, moveset) {
  const pane = one(root, '#moves-' + kind);
  const expected = moveset.map(([label, move]) => {
    const { type, power, accuracy, pp } = moves[move];
    return [label, display(move), type, power ? String(power) : '—', accuracy ? accuracy + '%' : '—', String(pp)];
  });
  const actual = all(pane, 'tbody tr').map(tr => all(tr, 'td').map((td, i) =>
    i === 2 ? td.textContent.toUpperCase().replaceAll(' ', '_') : td.textContent));
  change(id, 'moves.' + kind, actual, expected, () => {
    if (!expected.length) {
      pane.replaceChildren(element('div', 'No moves listed for this learning method.', 'move-empty'));
      return;
    }
    const table = element('table', null, 'move-table');
    const header = table.createTHead().insertRow();
    for (const title of [kind === 'level' ? 'LEVEL' : 'METHOD', 'MOVE', 'TYPE', 'POWER', 'ACCURACY', 'PP']) {
      header.append(element('th', title));
    }
    const body = table.createTBody();
    for (const values of expected) {
      const tr = body.insertRow();
      for (const [i, value] of values.entries()) {
        const td = tr.insertCell();
        if (i === 0) td.className = 'move-level';
        if (i === 2) td.append(badge(value));
        else td.textContent = value;
      }
    }
    pane.replaceChildren(table);
  });
  setText(root, '#tab-' + kind + ' span', moveset.length, id);
}

function showClips(root, row) {
  const section = root.querySelector('.move-animation-entry');
  const wanted = [...learned].filter(([, list]) => list.some(l => l.species_id === row.id)).map(([id]) => id);
  const before = all(root, '.move-animation-card').map(el => el.dataset.moveId);
  change(row.id, 'clips', before, wanted, () => {
    section?.remove();
    if (!wanted.length) return;
    const replacement = element('section', null, 'move-animation-entry');
    replacement.setAttribute('aria-label', 'Move animations');
    replacement.append(element('h2', 'Move animations'), ...wanted.map(id => clips.get(id).cloneNode(true)));
    one(root, '.move-panel').before(replacement);
  });
  updateLearners(root, row.id);
}

function showAreas(root, card, row) {
  const entries = areas.get(row.id);
  // These are the game's own AREA rows. Raw map slots can be unused, have
  // zero rates, or be replaced by a local habitat. Never publish them here.
  const rows = entries.map(({ name, method, time, chance }) =>
    [name, [method, time || 'ALL DAY', chance == null ? '' : chance + '%'].filter(Boolean).join(' · ')]);
  const existing = root.querySelector('.locations-panel');
  const actual = existing ? all(existing, 'li').map(li => [text(li, 'strong'), text(li, 'span')]) : null;
  change(row.id, 'areas', actual, rows, () => {
    existing?.remove();
    const panel = element('section', null, 'locations-panel');
    panel.setAttribute('aria-labelledby', 'locations-title');
    const heading = element('h2', 'Where to find');
    heading.id = 'locations-title';
    panel.append(heading);
    function list(items) {
      const ul = element('ul', null, 'location-list');
      for (const [name, detail] of items) {
        const li = element('li');
        li.append(element('strong', name), element('span', detail, 'location-method'));
        ul.append(li);
      }
      return ul;
    }
    if (rows.length) panel.append(list(rows.slice(0, 6)));
    if (rows.length > 6) {
      const more = element('details', null, 'more-locations');
      more.append(element('summary', 'Show more (' + (rows.length - 6) + ')'), list(rows.slice(6)));
      panel.append(more);
    }
    panel.append(element('p', rows.length
      ? 'Access can depend on story progress, events and starter choice. Percentages are shares of encounters at that site.'
      : 'No wild area appears in the default Pokédex. Starter choice or events may change availability.', 'location-caption'));
    root.querySelector('.habitat-note small')?.remove();
    root.querySelector('.planned-location')?.remove();
    one(root, '.move-panel').before(panel);
    if (!root.querySelector('.entry-sections a[href="#locations-title"]')) {
      const a = element('a', 'Locations');
      a.setAttribute('href', '#locations-title');
      one(root, '.entry-sections a[href="#moves-title"]').before(a);
    }
  });
  const search = [...new Set(entries.map(area => area.name))].join(' ');
  field(row.id, 'card.', card.dataset, 'locationSearch', search);
}

for (const [i, row] of records.entries()) {
  const { id, name, classification, level_moves: lessons } = row;
  const { family, machine_learnset: machines, tutor_moves: tutors, theme } = catalogById.get(id);
  const card = cardsById.get(id);
  assert.equal(card.dataset.name, name);
  field(id, 'card.', card.dataset, 'number', String(row.number));
  setText(card, '.card-top span', '#' + number(row), id);
  assert.equal(card.dataset.family, family);
  field(id, 'card.', card.dataset, 'types', row.types.join(' '));
  field(id, 'card.', card.dataset, 'total', String(total(row)));
  setTypes(card, '.type-badges', row);
  setText(card, '.card-classification', classification, id);
  const search = [name, ...row.types, theme, card.dataset.region, classification,
    ...lessons.map(([, m]) => display(m)), ...row.tmhm_moves.map(display), ...row.egg_moves.map(display),
    ...machines.map(m => m.code), card.querySelector('.starter-label')?.textContent, '#' + number(row)];
  field(id, 'card.', card.dataset, 'search', search.filter(Boolean).join(' '));

  const path = links.get(id).match(/^\/pokedex\/(species\/[\w-]+\.html)$/)?.[1];
  assert(path, id + ' invalid species link');
  const entry = page(path);
  const { root } = entry;
  assert.equal(root.dataset.species, id, path);
  assert.equal(text(root, '.entry-intro h1'), name);
  setText(root, '.breadcrumb span', 'REGIONAL NO. ' + number(row), id);
  setText(root, '.portrait-meta span', 'POKÉDEX / ' + number(row), id);
  const pager = one(root, '.entry-pager');
  assert.equal(pager.children.length, 3, id + ' pager slots');
  assert.equal(pager.children[1].getAttribute('href'), '/pokedex/#guide', id + ' index link');
  for (const [slot, offset, arrow] of [[0, -1, '←'], [2, 1, '→']]) {
    const member = records[i + offset];
    const current = pager.children[slot];
    const expected = member ? [links.get(member.id), 'NO. ' + number(member), member.name] : null;
    const before = current.tagName === 'A'
      ? [current.getAttribute('href'), text(current, 'span'), text(current, 'strong')]
      : null;
    assert(current.tagName === 'A' || (current.tagName === 'SPAN' && !current.textContent.trim()), id + ' invalid pager slot');
    change(id, 'pager.' + (offset < 0 ? 'previous' : 'next'), before, expected, () => {
      const replacement = element(member ? 'a' : 'span', member ? arrow : '');
      if (member) {
        replacement.setAttribute('href', expected[0]);
        replacement.append(element('span', expected[1]), element('strong', expected[2]));
      }
      current.replaceWith(replacement);
    });
  }
  setTypes(root, '.entry-types', row);
  const category = one(root, '.entry-intro .eyebrow').firstChild;
  change(id, 'classification', category.textContent.trim(), classification + ' POKÉMON',
    () => { category.textContent = classification + ' POKÉMON '; });
  setText(root, '.dex-prose p', row.dex_pages.join(' ').replaceAll(' @ ', ' '), id);
  const stats = ['hp', 'attack', 'defense', 'special_attack', 'special_defense', 'speed'];
  const bars = all(root, '.stat-bars > div');
  assert.equal(bars.length, stats.length);
  for (const [i, stat] of stats.entries()) {
    const value = row.base_stats[stat];
    change(id, 'stats.' + stat, Number(text(bars[i], 'dd')), value, () => {
      one(bars[i], 'dd').textContent = value;
      one(bars[i], 'span').style.setProperty('--value', Math.round(value / 255 * 100) + '%');
    });
  }
  setText(root, '.stat-total b', total(row), id);
  const values = [row.catch_rate, row.base_exp, row.hatch_cycles, title(row.growth_rate.replace(/^GROWTH_/, '')),
    row.egg_groups.map(g => title(g.replace(/^EGG_/, ''))).join(' / ')];
  for (const [n, value] of values.entries()) setText(root, '.training-grid div:nth-child(' + (n + 1) + ') dd', value, id);
  const inches = row.height_inches;
  setText(root, '.measurements div:first-child dd', Math.floor(inches / 12) + '′ ' + inches % 12 + '″', id);
  setText(root, '.measurements div:nth-child(2) dd', (row.weight_tenths_lb / 10).toFixed(1) + ' lb', id);
  const line = lines.get(family);
  const steps = all(root, '.evolution-step');
  assert.deepEqual(steps.map(a => a.getAttribute('href')), line.map(r => links.get(r.id)), id + ' family');
  for (const [n, member] of line.entries()) {
    const next = member.evolutions[0];
    const method = next ? 'Evolves at Lv. ' + next.level : line.length === 1 ? 'Single stage' : 'Final evolution';
    assert.equal(text(steps[n], 'strong'), member.name, id);
    setText(steps[n], 'span', method, id);
  }
  showMoves(root, id, 'level', lessons.map(([level, move]) => ['Lv. ' + level, move]));
  showMoves(root, id, 'machine', machines.map(({ code, move_id }) => [code, move_id]));
  showMoves(root, id, 'tutor', tutors.map(move => ['Tutor', move]));
  showMoves(root, id, 'egg', row.egg_moves.map(move => ['Inherited', move]));
  showAreas(root, card, row);
  showClips(root, row);
  entry.save();
}

const familyCards = all(index.root, '.family-card[data-cut=false]');
reorderActive(familyCards, [...lines.keys()], 'family', 'families');
for (const card of familyCards) {
  const family = card.dataset.family;
  const line = lines.get(family);
  assert.deepEqual(all(card, '.family-art a').map(a => a.getAttribute('href')), line.map(r => links.get(r.id)), family);
  // LINE xxx is the stable family identifier, not the regional entry number.
  field(family, 'family.', card.dataset, 'number', String(line[0].number));
  field(family, 'family.', card.dataset, 'total', String(Math.max(...line.map(total))));
}
const search = one(index.root, '#dex-search');
field('guide', '', search, 'placeholder', 'Name, #, type, place or move');
setText(index.root, 'label[for=dex-search]', 'Search Pokémon, numbers, types, places or moves', 'guide');

const fingerprint = value => createHash('sha256').update(value).digest('hex');
catalog.media_pack_content_hash ??= catalog.pack_content_hash;
field('guide', '', catalog, 'pack_content_hash', provenance.pack_content_hash);
field('guide', '', catalog, 'game_data', {
  pack_sha256: provenance.pack_sha256,
  records_sha256: fingerprint(JSON.stringify(records)),
  moves_sha256: fingerprint(JSON.stringify(moves)),
  areas_sha256: fingerprint(JSON.stringify([...areas])),
});
for (const [name, bytes] of spriteCraft.assets) {
  const assetPath = spriteCraft.prefix + name;
  if (output === '--check') assert.deepEqual(readFileSync(join(site, assetPath)), bytes, assetPath);
  else write(assetPath, bytes);
}
field('guide', '', catalog, 'sprite_craft_release', spriteCraft.prefix);
const body = JSON.stringify(catalog);
const destination = 'releases/northstar-' + fingerprint(body).slice(0, 20) + '/pokedex.json';
write(destination, body);
change('guide', 'download', sourcePath, destination, () => link.setAttribute('href', '/pokedex/' + destination));
index.save();
const counts = {};
for (const { field } of changes) counts[field] = (counts[field] ?? 0) + 1;
if (report) writeFileSync(report, JSON.stringify({ sourcePath, destination, counts, changes }, null, 2));
console.log(JSON.stringify({ entries: records.length, destination, counts }));
if (output === '--check') assert.equal(changes.length, 0, 'Pokédex drift from game data');
