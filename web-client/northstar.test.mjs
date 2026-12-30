import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';

const source = file => readFileSync(new URL('./northstar/' + file, import.meta.url), 'utf8');
const home = source('index.html');
const species = [['MN_103', 'Taconarch'], ['MN_276', 'Borealynx']];
const slots = {
  HEADER: '<nav class="main-nav"><a class="dex-effects" href="/#pokedex/effects">Sound Effects</a></nav>',
  CARDS: species.map(([id, name]) =>
    `<article class="pokemon-card" data-id="${id}" data-family="${name}" data-search="${name}"></article>`).join(''),
  FAMILIES: species.map(([, name]) => `<article class="family-card" data-family="${name}"></article>`).join(''),
};
const index = source('../pokedex/index.html').match(/<body[^>]*>([\s\S]*)<\/body>/)[1]
  .replace(/\{\{(\w+)\}\}/g, (_, key) => slots[key] ?? '');
const guide = home.replace('</body>', `
  <template id="guide-page" data-page="index" data-title="Northstar · Northwoods Pokédex">
    <div class="dex-page" tabindex="-1" data-page="index">${index}</div>
  </template></body>`);

function openHome(t, path, { inline = false, requests = [], pixelsOnly = false, release = false } = {}) {
  const { window } = new JSDOM(inline ? guide : home, {
    url: new URL(path, 'https://game.example'), runScripts: 'outside-only',
  });
  t.after(() => window.close());
  window.fetch = async path => {
    requests.push(path);
    return { ok: path === '/pokedex/', text: async () => guide };
  };
  window.matchMedia = () => new window.EventTarget();
  window.HTMLMediaElement.prototype.pause = () => {};
  if (pixelsOnly) window.document.documentElement.setAttribute('data-pixels-only', '');
  if (release) window.document.documentElement.setAttribute('data-northstar-release', '');
  const script = window.document.querySelector('script[src*="home.js"]');
  Object.defineProperty(window.document, 'currentScript', { value: script, configurable: true });
  window.eval(source('../pokedex/app.js'));
  window.eval(source('home.js'));
  return window;
}

async function mountGuide(window) {
  // jsdom does not load the stylesheet inside the shadow root.
  await new Promise(setImmediate);
  const host = window.document.getElementById('pokedex');
  const root = host.shadowRoot;
  root.querySelector('link[rel=stylesheet]').dispatchEvent(new window.Event('load'));
  await new Promise(setImmediate);
  assert.equal(host.hidden, false);
  assert.equal(root.querySelectorAll('.dex-page').length, 1);
  assert.equal(root.querySelector('iframe, script'), null);
  return root;
}

test('Northstar is the single game title on the homepage, player and companion tabs', t => {
  const window = openHome(t, '/');
  const { document } = window;
  assert.equal(document.title, 'Northstar');
  assert.equal(document.querySelector('h1').textContent.trim(), 'Northstar');
  assert.equal(document.querySelector('.brand').textContent.trim(), 'Northstar');
  for (const [hash, title] of [
    ['#play', 'Northstar'],
    ['#pokedex', 'Northstar · Northwoods Pokédex'],
    ['#pokedex/effects', 'Northstar · Pokédex sound effects'],
    ['#home', 'Northstar'],
  ]) {
    window.history.pushState(null, '', '/' + hash);
    window.dispatchEvent(new window.HashChangeEvent('hashchange'));
    assert.equal(document.title, title);
  }
  assert.equal(document.querySelector('iframe[data-section=play]').title, 'Northstar');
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
    ['Linux / Steam Deck', '/downloads/Northstar-Linux-x86_64.run'],
    ['Mac', '/downloads/Northstar-macOS.pkg'],
    ['Windows', '/downloads/Northstar-Windows.exe'],
  ]);
  assert.ok(group.querySelector('a[href="/downloads/SHA256SUMS.txt"]'));
  const guide = group.querySelector('details');
  guide.querySelector('summary').click();
  assert.ok(guide.open && group.classList.contains('show'));
  assert.match(guide.textContent, /sh Northstar-Linux-x86_64\.run/);
  assert.match(guide.textContent, /\.local\/share\/northstar\/Northstar/);
  assert.match(guide.textContent, /reopen the same shortcut/);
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
  const files = ['Geothite-0.1.0-linux-x86_64.run', 'Northstar-macOS.pkg',
    'Geothite-0.1.0-windows-x64.exe'].map(name => {
    const path = join(root, name);
    writeFileSync(path, name);
    writeFileSync(path + '.sha256', createHash('sha256').update(name).digest('hex') + '  ' + name + '\n');
    return path;
  });
  run('downloads', root, ...files);
  assert.doesNotMatch(stage(), /id="(?:links|open-menu)" hidden/);
  const read = name => readFileSync(join(root, 'downloads', name), 'utf8');
  const manifest = read('SHA256SUMS.txt');
  const stageRelease = updates => execFileSync(process.execPath, [
    fileURLToPath(new URL('../tools/stage-northstar-downloads.mjs', import.meta.url)),
    root, join(root, 'downloads'),
  ], { stdio: 'pipe', env: { ...process.env, CRYSTAL_NORTHSTAR_RELEASE: '1',
    CRYSTAL_NORTHSTAR_UPDATES: updates } });
  assert.throws(() => stageRelease(''), /require signed updates/);
  for (const platform of ['linux', 'macos', 'windows']) {
    writeFileSync(join(root, platform + '.signed'), 'untrusted');
  }
  assert.throws(() => stageRelease(root), /Wrong desktop checksum list/);
  assert.equal(read('SHA256SUMS.txt'), manifest);
  const release = join(root, 'release');
  run('downloads', release, join(root, 'downloads'));
  assert.equal(readFileSync(join(release, 'downloads', 'SHA256SUMS.txt'), 'utf8'), manifest);
  // A late copy failure must restore a Linux installer already replaced.
  const previous = join(release, 'downloads', 'Northstar-Linux-x86_64.run');
  writeFileSync(previous, 'previous installer');
  const blocked = join(release, 'downloads', 'Northstar-Windows.exe');
  rmSync(blocked);
  mkdirSync(blocked);
  assert.throws(() => run('downloads', release, join(root, 'downloads')), /Unexpected download destination/);
  assert.equal(readFileSync(previous, 'utf8'), 'previous installer');
  for (const line of manifest.trim().split('\n')) {
    const [digest, name] = line.split('  ');
    assert.equal(createHash('sha256').update(read(name)).digest('hex'), digest);
  }
  writeFileSync(files[2], 'corrupt');
  assert.throws(() => run('downloads', root, ...files), /Checksum mismatch/);
  assert.equal(read('SHA256SUMS.txt'), manifest);
  assert.equal(read('Northstar-Windows.exe'), 'Geothite-0.1.0-windows-x64.exe');
});

test('the release offers both graphical views in each slot and keeps TUI links in 2D', t => {
  const root = mkdtempSync(join(tmpdir(), 'northstar-pixels-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  execFileSync(process.execPath, [
    fileURLToPath(new URL('../tools/stage-northstar-pages.mjs', import.meta.url)),
    root, root, fileURLToPath(new URL('./index.html', import.meta.url)),
  ], { env: { ...process.env, CRYSTAL_NORTHSTAR_RELEASE: '1', CRYSTAL_NORTHSTAR_2D: '0' } });
  const shell = readFileSync(join(root, 'index.html.next'), 'utf8');
  const player = readFileSync(join(root, 'player.html.next'), 'utf8');
  assert.match(shell, /<html [^>]*data-northstar-release/);
  assert.match(player, /<html [^>]*data-northstar-release/);
  assert.equal(player.match(/location\.pathname === '\/player\.html'/g)?.length, 1);
  assert.match(player, /id="recover-2d"/);
  assert.equal(player.match(/rel="icon"/g)?.length, 1);
  assert.match(player, /href="\/pokedex\/"/);
  assert.match(shell, /#play\/3d/);
  assert.match(shell, /2D · 3D<\/dd>/);
  assert.match(player, /data-view="3d"/);
  assert.doesNotMatch(shell, /#play\/tui/);
  assert.doesNotMatch(player, /data-view="tui"/);
  for (const slot of ['', '/multiplayer']) {
    for (const mode of ['', '/3d', '/2d', '/tui']) {
      const window = openHome(t, '/#play' + slot + mode, { release: true });
      const src = new URL(window.document.querySelector('iframe').src);
      assert.equal(src.searchParams.get('view'), !mode ? null : mode === '/3d' ? '3d' : '2d');
      assert.equal(src.searchParams.get('multiplayer'), slot ? 'on' : 'off');
    }
  }
  const window = openHome(t, '/?view=3d&token=secret&player_id=42&multiplayer=on', { release: true });
  assert.equal(window.document.querySelector('iframe').getAttribute('src'), '/player.html?multiplayer=off&view=3d');
  assert.equal(window.location.href, 'https://game.example/#play/3d');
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

test('the player stays mounted while the inline guide and sound explorer take turns', async t => {
  const requests = [];
  const window = openHome(t, '/', { requests });
  const { document } = window;
  assert.equal(document.querySelector('iframe'), null);
  assert.equal(document.querySelector('#play span').textContent, 'Play');
  assert.equal(document.querySelector('#modes a[href="#play/3d"]').textContent, 'Play in 3D');
  assert.equal(document.querySelector('#modes a[href="#play/2d"]').textContent, 'Play in 2D');
  document.getElementById('play').click();
  const frame = document.querySelector('iframe');
  assert.equal(frame.getAttribute('src'), '/player.html?multiplayer=off');
  document.querySelector('nav [data-section=pokedex]').click();
  const root = await mountGuide(window);
  assert.deepEqual(requests, ['/pokedex/']);
  assert.equal(document.querySelector('iframe:not([hidden])'), null);
  assert.equal(document.querySelectorAll('.brand').length, 1);
  root.querySelector('.dex-effects').click();
  const sounds = document.querySelector('iframe:not([hidden])');
  assert.equal(sounds.getAttribute('src'), '/northstar/sounds/');
  assert.equal(root.childElementCount, 0);
  document.querySelector('nav [data-section=play]').click();
  assert.equal(sounds.isConnected, false);
  assert.equal(document.querySelectorAll('iframe').length, 1);
  assert.equal(document.querySelector('iframe:not([hidden])'), frame);
});

test('direct family search and Back restore the inline guide without launching the player', async t => {
  const requests = [];
  const path = '/pokedex/?view=families&q=Taconarch#guide';
  const window = openHome(t, path, { inline: true, requests });
  const { document, location, history } = window;
  const content = document.getElementById('content');
  async function checkIndex() {
    const root = await mountGuide(window);
    assert.equal(location.pathname + location.search + location.hash, path);
    assert.equal(document.querySelector('iframe'), null);
    assert.equal(document.querySelector('nav [aria-current=page]').dataset.section, 'pokedex');
    assert.equal(root.getElementById('dex-search').value, 'Taconarch');
    assert.equal(root.getElementById('species-grid').hidden, true);
    assert.equal(root.getElementById('family-grid').hidden, false);
    assert.deepEqual([...root.querySelectorAll('.family-card:not([hidden])')].map(card => card.dataset.family), ['Taconarch']);
    return root;
  }
  const root = await checkIndex();
  content.scrollTop = 230;
  root.querySelector('.dex-effects').click();
  assert.equal(location.href, 'https://game.example/#pokedex/effects');
  assert.ok(document.querySelector('iframe[data-section=sounds][data-dex-effects][data-from-guide]'));
  const back = new Promise(resolve => window.addEventListener('popstate', resolve, { once: true }));
  history.back();
  await back;
  await checkIndex();
  assert.equal(content.scrollTop, 230);
  assert.deepEqual(requests, []);
});

test('the old Pokédex hash resolves to the canonical guide in place', async t => {
  const requests = [];
  const window = openHome(t, '/#pokedex', { requests });
  await mountGuide(window);
  assert.equal(window.location.href, 'https://game.example/pokedex/');
  assert.equal(window.history.length, 1);
  assert.deepEqual(requests, ['/pokedex/']);
  assert.equal(window.document.querySelector('iframe'), null);
});

test('leaving before a guide request completes discards the late page', async t => {
  const { document } = openHome(t, '/');
  document.querySelector('nav [data-section=pokedex]').click();
  document.querySelector('.brand').click();
  await new Promise(setImmediate);
  const host = document.getElementById('pokedex');
  assert.equal(host.hidden, true);
  assert.equal(host.shadowRoot.childElementCount, 0);
  assert.equal(document.getElementById('home').hidden, false);
  assert.equal(document.getElementById('status').hidden, true);
});

test('retired section bookmarks never load another app', t => {
  for (const path of ['/#atlas', '/#studio', '/#flygon', '/?flygon=1']) {
    const requests = [];
    const { document } = openHome(t, path, { requests });
    assert.equal(document.body.dataset.section, 'home', path);
    assert.equal(document.querySelector('iframe'), null, path);
    assert.equal(document.getElementById('pokedex').shadowRoot, null, path);
    assert.deepEqual(requests, []);
  }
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

test('public links never select an identity, transport or server', t => {
  for (const path of ['/?view=tui&multiplayer=on', '/?view=3d&token=example&player_id=42',
    '/?multiplayer_server=wss://other.test&preview=example', '/?multiplayer=meshtastic#play']) {
    const window = openHome(t, path, { pixelsOnly: true });
    assert.equal(window.document.querySelector('iframe').getAttribute('src'), '/player.html?multiplayer=off&view=2d');
    assert.equal(window.location.href, 'https://game.example/#play/2d');
  }
  const window = openHome(t, '/?token=example#geothite-save=1.abc', { pixelsOnly: true });
  const frame = window.document.querySelector('iframe');
  assert.equal(frame.northstarSave, '#geothite-save=1.abc');
  assert.equal(frame.getAttribute('src'), '/player.html?multiplayer=off&view=2d');
  assert.equal(window.location.href, 'https://game.example/#play/2d');
});

test('standalone development links retain their fixture and expose only the section in the address bar', t => {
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
