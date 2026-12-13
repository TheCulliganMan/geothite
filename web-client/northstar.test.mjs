import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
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

test('North Star is the single game title on the homepage, player and companion tabs', t => {
  const window = openHome(t, '/');
  const { document } = window;
  assert.equal(document.title, 'North Star');
  assert.equal(document.querySelector('h1').textContent.trim(), 'North Star');
  assert.equal(document.querySelector('.brand').textContent.trim(), 'North Star');
  for (const [hash, title] of [
    ['#play', 'North Star'],
    ['#pokedex', 'North Star · Northwoods Pokédex'],
    ['#pokedex/effects', 'North Star · Pokédex sound effects'],
    ['#home', 'North Star'],
  ]) {
    window.history.pushState(null, '', hash);
    window.dispatchEvent(new window.HashChangeEvent('hashchange'));
    assert.equal(document.title, title);
  }
  assert.equal(document.querySelector('iframe[data-section=play]').title, 'North Star');
});

test('the homepage offers three direct downloads and their checksums without starting the player', t => {
  const window = openHome(t, '/');
  const { document } = window;
  const button = document.querySelector('button[aria-label="Downloads"]');
  const group = document.getElementById(button.getAttribute('aria-controls'));
  button.click();
  assert.equal(button.getAttribute('aria-expanded'), 'true');
  assert.ok(group.classList.contains('show'));
  assert.deepEqual([...group.querySelectorAll('a[download]')].map(link => [
    link.querySelector('strong').textContent, link.getAttribute('href'),
  ]), [
    ['Linux / Steam Deck', '/downloads/Geothite-Linux-x86_64.tar.gz'],
    ['Mac', '/downloads/Geothite-macOS.zip'],
    ['Windows', '/downloads/Geothite-Windows.zip'],
  ]);
  assert.ok(group.querySelector('a[href="/downloads/SHA256SUMS.txt"]'));
  assert.equal(document.querySelector('a[href="#atlas"], a[href="#studio"], a[href$="guide.pdf"]'), null);
  group.querySelector('a[download]').focus();
  document.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape' }));
  assert.equal(button.getAttribute('aria-expanded'), 'false');
  assert.equal(document.activeElement, button);
  assert.equal(document.querySelector('iframe'), null);
});

test('staging hides missing downloads and preserves a verified set on checksum failure', t => {
  const root = mkdtempSync(join(tmpdir(), 'northstar-downloads-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const run = (name, ...args) => execFileSync(process.execPath, [
    fileURLToPath(new URL('../tools/stage-northstar-' + name + '.mjs', import.meta.url)), ...args,
  ], { stdio: 'pipe' });
  const stage = () => {
    run('pages', root, root, fileURLToPath(new URL('./index.html', import.meta.url)));
    return readFileSync(join(root, 'index.html.next'), 'utf8');
  };
  assert.match(stage(), /id="open-menu" hidden/);
  const files = ['Geothite-0.1.0-linux-x86_64.tar.gz', 'Geothite-macOS.zip',
    'Geothite-0.1.0-windows-x64.zip'].map(name => {
    const path = join(root, name);
    writeFileSync(path, name);
    writeFileSync(path + '.sha256', createHash('sha256').update(name).digest('hex') + '  ' + name + '\n');
    return path;
  });
  run('downloads', root, ...files);
  assert.doesNotMatch(stage(), /id="(?:links|open-menu)" hidden/);
  const read = name => readFileSync(join(root, 'downloads', name), 'utf8');
  const manifest = read('SHA256SUMS.txt');
  const release = join(root, 'release');
  run('downloads', release, join(root, 'downloads'));
  assert.equal(readFileSync(join(release, 'downloads', 'SHA256SUMS.txt'), 'utf8'), manifest);
  for (const line of manifest.trim().split('\n')) {
    const [digest, name] = line.split('  ');
    assert.equal(createHash('sha256').update(read(name)).digest('hex'), digest);
  }
  writeFileSync(files[2], 'corrupt');
  assert.throws(() => run('downloads', root, ...files), /Checksum mismatch/);
  assert.equal(read('SHA256SUMS.txt'), manifest);
  assert.equal(read('Geothite-Windows.zip'), 'Geothite-0.1.0-windows-x64.zip');
});

test('the 2D distribution keeps the requested save slot for old renderer links', t => {
  const root = mkdtempSync(join(tmpdir(), 'northstar-pixels-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  execFileSync(process.execPath, [
    fileURLToPath(new URL('../tools/stage-northstar-pages.mjs', import.meta.url)),
    root, root, fileURLToPath(new URL('./index.html', import.meta.url)),
  ], { env: { ...process.env, CRYSTAL_NORTHSTAR_2D: '1' } });
  const shell = readFileSync(join(root, 'index.html.next'), 'utf8');
  const player = readFileSync(join(root, 'player.html.next'), 'utf8');
  assert.match(shell, /data-pixels-only/);
  assert.match(player, /data-pixels-only/);
  assert.doesNotMatch(shell, /#play\/(3d|tui)|Change view/);
  assert.doesNotMatch(player, /data-view="(3d|tui)"/);
  for (const slot of ['', '/multiplayer']) {
    const window = openHome(t, '/');
    window.document.documentElement.setAttribute('data-pixels-only', '');
    window.location.hash = '#play' + slot + '/tui';
    window.dispatchEvent(new window.HashChangeEvent('hashchange'));
    const src = new URL(window.document.querySelector('iframe').src);
    assert.equal(src.searchParams.get('view'), '2d');
    assert.equal(src.searchParams.get('multiplayer'), slot ? null : 'off');
  }
});

test('landscape previews, arrows and keyboard share one selection without opening the game', t => {
  const window = openHome(t, '/');
  const { document } = window;
  const gallery = document.querySelector('#postcards');
  gallery.showModal = () => { gallery.open = true; };
  document.querySelector('#gallery').click();
  assert.ok(gallery.open);
  const previews = document.querySelectorAll('#previews button');
  function check(index, label, image) {
    assert.equal(document.querySelectorAll('#previews [aria-pressed=true]').length, 1);
    assert.equal(previews[index].getAttribute('aria-pressed'), 'true');
    assert.equal(previews[index].getAttribute('aria-label'), label);
    assert.equal(document.querySelector('#land').getAttribute('src'), '/northstar/' + image);
    assert.equal(document.querySelector('#counter').textContent, (index + 1) + ' / 4');
  }
  check(0, 'Grand Marais · Northern lights', '3.webp');
  previews[2].focus();
  previews[2].click();
  check(2, 'Duluth · Aerial lift bridge', '2.webp');
  previews[2].dispatchEvent(new window.KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  assert.equal(document.activeElement, previews[3]);
  check(3, 'Grand Marais · Breakwater light', '0.webp');
  document.querySelector('#next').click();
  check(0, 'Grand Marais · Northern lights', '3.webp');
  document.querySelector('#prev').click();
  check(3, 'Grand Marais · Breakwater light', '0.webp');
  document.querySelector('#land').dispatchEvent(new window.Event('error'));
  assert.equal(document.querySelector('#unavailable').hidden, false);
  gallery.open = false;
  document.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'ArrowRight' }));
  check(3, 'Grand Marais · Breakwater light', '0.webp');
  assert.equal(document.querySelector('iframe'), null);
});

test('the title and lake are drawn inline without requesting postcards', t => {
  const { document } = openHome(t, '/');
  assert.ok(document.querySelector('#home .lake #north-shore'));
  assert.ok(document.querySelector('h1 #northstar-letters'));
  assert.equal(document.querySelector('#land').getAttribute('src'), null);
  for (const use of document.querySelectorAll('#home use')) {
    const target = use.getAttribute('href');
    assert.ok(target.startsWith('#') && document.getElementById(target.slice(1)), target);
  }
});

test('the homepage opens one player and retains it across companion visits', t => {
  const window = openHome(t, '/');
  const { document } = window;
  assert.equal(document.querySelector('iframe'), null);
  assert.equal(document.querySelector('#play span').textContent, 'Play');
  assert.equal(document.querySelector('#modes a[href="#play/3d"]').textContent, 'Play in 3D');
  assert.equal(document.querySelector('#modes a[href="#play/2d"]').textContent, 'Play in 2D');
  function visit(hash) {
    window.history.pushState(null, '', hash);
    window.dispatchEvent(new window.HashChangeEvent('hashchange'));
    return document.querySelector('iframe:not([hidden])');
  }
  const frame = visit('#play');
  assert.equal(frame.getAttribute('src'), '/player.html?multiplayer=off');
  assert.equal(visit('#pokedex').getAttribute('src'), '/pokedex/');
  assert.equal(visit('#pokedex/effects').getAttribute('src'), '/northstar/sounds/');
  assert.equal(visit('#atlas').getAttribute('src'), '/northstar/atlas/');
  assert.equal(visit('#studio').getAttribute('src'), '/northstar/studio/');
  assert.equal(visit('#play'), frame);
  assert.equal(document.querySelectorAll('iframe[data-section=play]').length, 1);
});

test('both slots leave the default to the player and retain explicit views across refresh', t => {
  for (const slot of ['', '/multiplayer']) {
    const base = '#play' + slot;
    for (const mode of ['', '2d', '3d', 'tui']) {
      const window = openHome(t, '/' + base + (mode ? '/' + mode : ''));
      const { document, location } = window;
      const src = mode ? '/player.html?view=' + mode + (slot ? '' : '&multiplayer=off')
        : slot ? '/player.html' : '/player.html?multiplayer=off';
      assert.equal(document.querySelector('iframe').getAttribute('src'), src);
      assert.equal(location.hash, base + (mode ? '/' + mode : ''));
      assert.equal(document.querySelector('#play').hash, location.hash);
      assert.equal(document.querySelector('nav [data-section=play]').hash, location.hash);
      assert.equal(openHome(t, location.href).document.querySelector('iframe').getAttribute('src'), src);
    }
  }
});

test('switching views in the game updates both return links without replacing the player', async t => {
  const window = openHome(t, '/#play');
  const { document } = window;
  const frame = document.querySelector('iframe');
  frame.contentDocument.write('<body data-view="2d"></body>');
  frame.dispatchEvent(new window.Event('load'));
  assert.equal(window.location.hash, '#play');
  for (const mode of ['3d', 'tui', '2d']) {
    const hash = '#play/' + mode;
    frame.contentDocument.body.dataset.view = mode;
    frame.contentWindow.history.replaceState(null, '', '?multiplayer=off&view=' + mode);
    await Promise.resolve();
    assert.equal(window.location.hash, hash);
    assert.equal(document.querySelector('#play').hash, hash);
    assert.equal(document.querySelector('nav [data-section=play]').hash, hash);
    assert.equal(document.querySelector('iframe'), frame);
    assert.equal(frame.getAttribute('src'), '/player.html?multiplayer=off');
  }
});

test('old player links retain their save slot and expose only the section in the address bar', t => {
  for (const [link, section] of [
    ['?view=tui&multiplayer=off', '#play/tui'],
    ['?view=2d&player_id=17&token=example', '#play/multiplayer/2d'],
    ['?view=3d&player_id=17&token=example', '#play/multiplayer/3d'],
    ['?view=3d&multiplayer=off', '#play/3d'],
    ['?multiplayer=off#geothite-save=1.abc', '#play'],
    ['#geothite-save=1.abc', '#play/multiplayer'],
  ]) {
    const window = openHome(t, '/' + link);
    assert.equal(window.document.querySelector('iframe').getAttribute('src'), '/player.html' + link);
    assert.equal(window.location.href, 'https://game.example/' + section);
  }
});
