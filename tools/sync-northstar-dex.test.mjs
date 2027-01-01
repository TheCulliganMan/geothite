/** Optional native release fixture: verify the reconciler against real
 * exported records and the staged predecessor without executing any HTML. */
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { JSDOM } from 'jsdom';
import { loadSpriteCraft, craftSpriteUrl } from './northstar-sprite-craft.mjs';
const craft = loadSpriteCraft();

const data = process.env.NORTHSTAR_DEX_NATIVE_RECORDS;
const baseline = process.env.NORTHSTAR_DEX_STAGED_BASELINE;
const read = path => readFileSync(path, 'utf8');
const json = path => JSON.parse(read(path));
const all = (root, selector) => [...root.querySelectorAll(selector)];
const page = (root, path) => {
  const source = read(join(root, path));
  const match = /<template id="guide-page"[^>]*>([\s\S]+?)<\/template>/.exec(source);
  assert(match, path);
  return {
    doc: JSDOM.fragment(match[1]),
    shell: source.replace(match[1], 'GUIDE-FRAGMENT'),
  };
};
const num = n => String(n).padStart(3, '0');
const href = node => node.getAttribute('href');
const cards = (root, kind, cut) => all(root, `.${kind}-card[data-cut=${cut}]`);
const media = node => all(node, 'img, [data-cry], [data-save]').map(node =>
  ['src','alt','data-walk-normal','data-walk-shiny','data-cry','data-save'].map(key => node.getAttribute(key)));

test('actual native regional order preserves archive, media and idempotent deployment', {
  skip: !(data && baseline) && 'set NORTHSTAR_DEX_NATIVE_RECORDS and NORTHSTAR_DEX_STAGED_BASELINE',
}, () => {
  const output = mkdtempSync(join(tmpdir(), 'northstar-dex-reconciler-'));
  try {
    const reconcile = (...args) => {
      const result = spawnSync(process.execPath, ['tools/sync-northstar-dex.mjs', ...args], { encoding: 'utf8' });
      assert.equal(result.status, 0, result.stderr || result.stdout);
      return JSON.parse(result.stdout);
    };
    const result = reconcile(data, baseline, output);
    const records = json(join(data, 'records.json'));
    const areas = new Map(json(join(data, 'areas.json')).map(row => [row.id, row.areas]));
    const ids = records.map(r => r.id);
    const before = page(baseline, 'index.html');
    const after = page(output, 'index.html');
    assert.equal(after.shell, before.shell);
    const catalogPath = doc => href(doc.querySelector('.data-download')).replace(/^\/pokedex\//, '');
    const oldCatalog = json(join(baseline, catalogPath(before.doc)));
    const catalog = json(join(output, catalogPath(after.doc)));
    const oldById = new Map(oldCatalog.species.map(row => [row.identity.id, row]));
    assert.equal(catalog.species.length, 225);
    assert.deepEqual(catalog.species.map(row => row.identity.id), ids);
    assert.deepEqual(catalog.cut_species, oldCatalog.cut_species, 'preserve archived JSON exactly');
    assert.equal(catalog.media_pack_content_hash, oldCatalog.media_pack_content_hash);
    const active = cards(after.doc, 'pokemon', 'false');
    const oldCards = new Map(cards(before.doc, 'pokemon', 'false').map(c => [c.dataset.id,c]));
    const family = new Map();
    assert.deepEqual(active.map(c => c.dataset.id), ids);
    const links = active.map(c => href(c.querySelector('.card-link')));
    for (const [i,row] of records.entries()) {
      const c = active[i];
      const archived = oldById.get(row.id);
      const published = catalog.species[i];
      assert.equal(published.identity.regional_number, i+1);
      assert.deepEqual(published.identity.types, row.types);
      assert.deepEqual(published.profile.base_stats, row.base_stats);
      assert.deepEqual(published.profile.level_moves, row.level_moves);
      assert.deepEqual(published.profile.tmhm_moves, row.tmhm_moves);
      assert.deepEqual(published.profile.egg_moves, row.egg_moves);
      assert.deepEqual(published.areas, areas.get(row.id));
      assert.equal(published.family, archived.family);
      assert.deepEqual(published.normal_rgb555, craft.normal.get(row.id) ?? archived.normal_rgb555);
      assert.deepEqual(published.shiny_rgb555, archived.shiny_rgb555);
      if (!family.has(published.family)) family.set(published.family, row.number);
      assert.equal(c.dataset.number, String(i+1));
      assert.equal(c.querySelector('.card-top span').textContent, '#' + num(i+1));
      assert.deepEqual([...c.dataset.search.matchAll(/(?:^|\s)#(\d{3})(?=\s|$)/g)].map(m => m[1]), [num(i+1)]);
      assert.deepEqual(media(c), media(oldCards.get(row.id)).map(row => row.map((value, i) => i === 0 && value ? craftSpriteUrl(craft, value) : value)), row.id + ' index media');
      const path = links[i].replace(/^\/pokedex\//, '');
      const a = page(output,path);
      const b = page(baseline,path);
      assert.equal(a.shell,b.shell,row.id+' shell');
      assert.equal(a.doc.querySelector('.dex-page').dataset.species,row.id);
      assert.equal(a.doc.querySelector('.breadcrumb span').textContent, 'REGIONAL NO. '+num(i+1));
      assert.equal(a.doc.querySelector('.portrait-meta span').textContent, 'POKÉDEX / '+num(i+1));
      const pager = a.doc.querySelector('.entry-pager');
      assert.equal(pager.children.length,3);
      assert.equal(href(pager.children[1]),'/pokedex/#guide');
      for (const [slot,d] of [[0,-1],[2,1]]) {
        const child = pager.children[slot];
        if (!records[i+d]) {
          assert.equal(child.tagName,'SPAN');
          assert.equal(child.textContent,'');
        } else {
          assert.equal(href(child),links[i+d]);
          assert.equal(child.querySelector('span').textContent,'NO. '+num(i+d+1));
          assert.equal(child.querySelector('strong').textContent,records[i+d].name);
        }
      }
      // Move clips change with learnsets. Only registered portrait IDs may change.
      // Compare the immutable portrait controls independently from animation clips.
      assert.deepEqual(media(a.doc.querySelector('.portrait-meta')),media(b.doc.querySelector('.portrait-meta')).map(row => row.map((value, i) => i === 0 && value ? craftSpriteUrl(craft, value) : value)));
      assert.deepEqual(all(a.doc,'.evolution-step img').map(n=>n.getAttribute('src')),
        all(b.doc,'.evolution-step img').map(n=>craftSpriteUrl(craft,n.getAttribute('src'))));
    }
    const familyCards = cards(after.doc,'family','false');
    assert.deepEqual(familyCards.map(c=>[c.dataset.family,Number(c.dataset.number)]),[...family]);
    assert.equal(familyCards.length,99);
    for (const kind of ['pokemon','family']) {
      assert.deepEqual(cards(after.doc,kind,'true').map(c=>c.outerHTML),
        cards(before.doc,kind,'true').map(c=>c.outerHTML),kind+' archived cards');
    }
    for (const [name, bytes] of craft.assets) assert.deepEqual(readFileSync(join(output, craft.prefix + name)), bytes);
    assert.deepEqual(reconcile(data,output,'--check').counts,{},'second run is drift-free');
    assert.equal(result.entries,225);
  } finally {
    assert.equal(dirname(resolve(output)), resolve(tmpdir()), 'only clean temporary fixture output');
    assert(basename(output).startsWith('northstar-dex-reconciler-'));
    rmSync(output,{recursive:true,force:true});
  }
});
