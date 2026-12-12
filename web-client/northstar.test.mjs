import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const source = file => readFileSync(new URL('./northstar/' + file, import.meta.url), 'utf8');
function openHome(t, path) {
  const { window } = new JSDOM(source('index.html'), {
    url: new URL(path, 'https://game.example'), runScripts: 'outside-only',
  });
  t.after(() => window.close());
  window.eval(source('home.js'));
  return window;
}

test('the homepage opens one player and retains it across companion visits', t => {
  const window = openHome(t, '/');
  const { document } = window;
  assert.equal(document.querySelector('iframe'), null);
  assert.equal(document.querySelector('#land').getAttribute('src'), '/northstar/3.webp');
  function visit(hash) {
    window.history.pushState(null, '', hash);
    window.dispatchEvent(new window.HashChangeEvent('hashchange'));
    return document.querySelector('iframe:not([hidden])');
  }
  const frame = visit('#play');
  assert.equal(frame.getAttribute('src'), '/player.html?view=3d&multiplayer=off');
  assert.equal(visit('#pokedex').getAttribute('src'), '/pokedex/');
  assert.equal(visit('#pokedex/effects').getAttribute('src'), '/northstar/sounds/');
  assert.equal(visit('#atlas').getAttribute('src'), '/northstar/atlas/');
  assert.equal(visit('#studio').getAttribute('src'), '/northstar/studio/');
  assert.equal(visit('#play'), frame);
  assert.equal(document.querySelectorAll('iframe[data-section=play]').length, 1);
});

test('old player links retain their save slot and expose only the section in the address bar', t => {
  for (const [link, section] of [
    ['?view=tui&multiplayer=off', '#play/tui'],
    ['?view=2d&player_id=17&token=example', '#play/multiplayer/2d'],
    ['?multiplayer=off#geothite-save=1.abc', '#play'],
    ['#geothite-save=1.abc', '#play/multiplayer'],
  ]) {
    const window = openHome(t, '/' + link);
    assert.equal(window.document.querySelector('iframe').getAttribute('src'), '/player.html' + link);
    assert.equal(window.location.href, 'https://game.example/' + section);
  }
});
