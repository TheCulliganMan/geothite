// Isolated template checks run without a generated Pokédex, media pack or player session.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8');

function page(t, name, slots = {}, configure = () => {}) {
  const html = read(`${name}.html`).replace(/\{\{(\w+)\}\}/g, (_, key) => slots[key] || '');
  const dom = new JSDOM(html, { url: 'https://example.test/pokedex/', runScripts: 'outside-only' });
  t.after(() => dom.window.close());
  const { window } = dom;
  window.matchMedia = query => ({ matches: query.includes('max-width'), addEventListener() {} });
  window.HTMLElement.prototype.scrollIntoView = () => {};
  configure(window);
  window.eval(read(name === 'state-fair' ? 'state-fair.js' : 'app.js'));
  return selector => window.document.querySelector(selector);
}

test('comparison loads only on demand, prioritizes favorites and shares a pair independently of filters', async t => {
  const entries = ['MN_001', 'MN_002', 'MN_003'].map((id, index) => ({
    identity: { id },
    profile: { base_stats: { hp: 40 + index, attack: 25, defense: 20, speed: 50, special_attack: 40, special_defense: 45 } },
  }));
  const cards = entries.map(({ identity: { id } }) => `
    <article class="pokemon-card" data-id="${id}" data-name="${id}" data-search="${id}">
      <button data-save="${id}"></button><div class="card-top">${id}</div>
      <a class="card-link" href="/pokedex/species/${id}.html"><div class="card-art"><img src="/${id}.png"></div></a>
    </article>`).join('');
  let fetches = 0;
  const $ = page(t, 'index', { CARDS: cards }, window => {
    window.HTMLDialogElement.prototype.showModal = function () { this.open = true; };
    window.fetch = async () => {
      fetches++;
      return { ok: fetches > 1, json: async () => ({ species: entries }) };
    };
  });
  $('[data-save=MN_002]').click();
  $('[data-save=MN_003]').click();
  $('#notebook-filter').click();
  assert.equal(fetches, 0);
  $('#compare-open').click();
  await new Promise(setImmediate);
  assert.equal($('#compare-retry').hidden, false);
  $('#compare-retry').click();
  await new Promise(setImmediate);
  assert.equal($('#compare-sheet').hidden, false);
  assert.equal($('.compare-pair select').value, 'MN_002');
  assert.equal($('.compare-pair select option[value=MN_003]').disabled, true);
  assert.equal($('[data-stat=hp] td:last-child small').textContent, '+1');
  assert.equal($('[data-stat=attack] small'), null);
  assert.equal($('[data-stat=speed] td').style.getPropertyValue('--level'), '100%');
  assert.equal($('.comparison-stats tfoot td:first-child').textContent, '221');
  $('#compare-swap').click();
  assert.equal($('.compare-profile').pathname, '/pokedex/species/MN_003.html');
  assert.equal($('[data-stat=hp] td:first-child small').textContent, '+1');
  const link = new URL($('#compare-link').value);
  assert.deepEqual([...link.searchParams], [['compare', 'MN_003,MN_002']]);
  assert.equal(fetches, 2);
});

test('mobile filters report matches and restore focus without moving favorite buttons', t => {
  const $ = page(t, 'index', {
    TYPE_FILTERS: '<button data-type="GRASS">Grass</button>',
    CARDS: `<article class="pokemon-card" data-id="MN_001" data-types="GRASS" data-search="Pouchid">
      <button data-save="MN_001" data-name="Pouchid"></button>
    </article>
    <article class="pokemon-card" data-id="MN_002" data-types="GRASS FAIRY" data-search="Slipperina"></article>`,
  });
  const pane = $('.filter-pane');
  assert.equal(pane.open, false);
  pane.open = true;
  $('[data-type]').click();
  assert.equal($('#show-results').textContent, 'Show 2 Pokémon');
  $('#show-results').click();
  assert.equal(pane.open, false);
  assert.equal($('#filter-summary').textContent, '1 active');
  assert.ok($('.filter-pane summary:focus'));
  const favorite = $('[data-save]');
  favorite.focus();
  favorite.click();
  assert.equal($(':focus'), favorite);
  assert.equal(favorite.getAttribute('aria-pressed'), 'true');
  $('#notebook-filter').click();
  assert.ok($('[data-id="MN_002"]').hidden);
  $('#clear-filters').click();
  assert.equal($('#filter-summary').textContent, '');
  assert.equal($('[data-id="MN_002"]').hidden, false);
});

test('move search matches multiple terms and keeps links, statistics and previews in sync', t => {
  const $ = page(t, 'moves', {
    MOVE_INDEX: '<a href="#slipper_waltz">Slipper Waltz</a><a href="#fairy_wind">Fairy Wind</a>',
    SIGNATURE_MOVES: `<article id="slipper_waltz" class="move-animation-card">
      <h3>Slipper Waltz</h3><div data-animation-base="waltz"><img>
      <button data-animation-play></button><button data-animation-side></button>
      <button data-animation-shiny></button><a class="animation-download"></a></div></article>`,
    IMPORTED_ANIMATIONS: `<article id="fairy_wind" class="move-animation-card">
      <h3>Fairy Wind</h3><span class="type-badge">Fairy</span>
      <div class="move-learners"><a>Cyprielle</a></div></article>`,
    IMPORTED_MOVES: '<table class="imported-moves"><tr><td><a href="#fairy_wind">Fairy Wind</a></td></tr></table>',
  });
  function filter(value) {
    const input = $('#move-search');
    input.value = value;
    input.dispatchEvent(new input.ownerDocument.defaultView.Event('input'));
  }
  $('[data-animation-play]').click();
  filter('cyprielle fairy');
  assert.equal($('#move-count').textContent, '1 move');
  assert.equal($('[data-animation-play]').getAttribute('aria-pressed'), 'false');
  assert.ok($('.move-index a[href="#slipper_waltz"]').hidden);
  assert.equal($('.imported-moves tr').hidden, false);
  filter('Slipper_Waltz');
  assert.ok($('.imported-moves tr').hidden);
  filter('missing');
  assert.ok($('.move-tools details').hidden);
  assert.match($('#move-count').textContent, /No moves/);
  filter('');
  assert.equal($('#move-count').textContent, '2 moves');
  assert.equal($('.move-tools details').hidden, false);
});

test('Fair chapter indicator follows the video without requesting media', t => {
  const $ = page(t, 'state-fair');
  const video = $('video');
  for (const [time, chapter] of [[0, 0], [27, 24], [5, 4]]) {
    video.currentTime = time;
    video.dispatchEvent(new video.ownerDocument.defaultView.Event('timeupdate'));
    assert.equal($('[aria-current="time"]').dataset.showcaseTime, String(chapter));
  }
  assert.equal(video.hasAttribute('src'), false);
});
