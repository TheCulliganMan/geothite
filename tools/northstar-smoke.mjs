// Run only against an independently staged local campaign. Fresh browser
// contexts keep the title/first-save checks separate from player profiles.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { chromium } from 'playwright';
import { attachGameBridge, continueBrowserSave, observe, press as pressButton } from './browser-title.mjs';

const base = new URL('/', process.argv[2] || 'http://127.0.0.1:3047');
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(base.hostname));
const browser = await chromium.launch({
  channel: process.env.NORTHSTAR_CHROME || undefined,
  headless: true,
  args: ['--mute-audio', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
});

async function game(page) {
  const frame = await (await page.waitForSelector('iframe[data-section=play]')).contentFrame();
  // Cold WASM compilation plus software rendering can take several minutes on a
  // busy development host. Poll the readiness flag independently of rendering.
  await frame.waitForFunction(() => document.querySelector('#loading')?.hidden ||
    document.querySelector('#startup-error')?.open, null, { timeout: 280000, polling: 250 });
  assert.equal(await frame.locator('#startup-error[open]').count(), 0, await frame.locator('#startup-error').textContent());
  const pixelsOnly = process.argv.includes('--2d');
  assert.equal(await frame.locator('body').getAttribute('data-view'), pixelsOnly ? '2d' : '3d');
  assert.equal(page.url(), new URL(pixelsOnly ? '/#play/2d' : '/#play', base).href);
  assert.equal(frame.url(), new URL('/player.html?multiplayer=off' + (pixelsOnly ? '&view=2d' : ''), base).href);
  if (pixelsOnly) assert.equal(await frame.locator('#view-navigation a').count(), 0);
  await attachGameBridge(frame);
  return frame;
}

async function checkSave(page, frame) {
  // Name the trainer on the creator keyboard, then stop at the first save boundary.
  let state = await observe(frame);
  const keys = ['a', 'left', 'down', 'a', 'up', 'a', 'start', 'a']; // ARI
  for (let step = 0; state.status.screen !== 'overworld' && step < 150; step++) {
    const menus = state.observe.menus ?? [];
    assert.ok(!menus.some(menu => menu.kind === 'name_choices'), 'unexpected preset menu');
    const input = menus.find(menu => menu.kind === 'name_input');
    const button = input ? keys.shift() : 'a';
    assert.ok(button, 'creator requested a second name');
    if (state.status.screen === 'introduction') {
      assert.equal(state.status.player_name, 'ARI');
      assert.doesNotMatch(state.observe.text, /what is your name/i);
    }
    state = await pressButton(frame, button, input ? 1 : 6);
  }
  assert.equal(keys.length, 0);
  assert.equal(state.status.screen, 'overworld');
  assert.equal(state.status.player_name, 'ARI');
  await frame.click('#quick-saves');
  await frame.click('#save-games-dialog [data-action=save]:enabled');
  await frame.waitForFunction(() => document.querySelector('#save-games-dialog [role=status]').textContent.includes('Progress saved'));
  const summary = await frame.locator('#save-games-dialog [data-summary]').textContent();
  assert.match(summary, /ARI/);
  await page.reload({ timeout: 120000 });
  const reloaded = await game(page);
  const restored = await continueBrowserSave(reloaded, { expectIntro: true });
  assert.equal(restored.status.screen, 'overworld');
  assert.equal(restored.status.player_name, state.status.player_name);
  assert.equal(restored.map_info.name, state.map_info.name);
  assert.deepEqual(restored.map_info.player, state.map_info.player);
  await reloaded.click('#quick-saves');
  await reloaded.waitForFunction(text => document.querySelector('#save-games-dialog [data-summary]').textContent === text, summary);
  console.log('New Game, first save, opening on reload and Continue passed');
}

async function checkDownloads(page, press, mobile) {
  const downloads = page.locator('#open-menu');
  const group = page.locator('#links');
  const verify = process.argv.includes('--downloads');
  if (!verify && await group.evaluate(element => element.hidden)) {
    assert.ok(await downloads.isHidden());
    return;
  }
  assert.ok(await downloads.isVisible());
  assert.ok(await group.isHidden());
  await press(downloads);
  const links = group.locator('a[download]:visible');
  assert.deepEqual(await links.evaluateAll(items => items.map(item => item.pathname)), [
    '/downloads/Northstar-Linux-x86_64.run',
    '/downloads/Northstar-macOS.pkg',
    '/downloads/Northstar-Windows.exe',
  ]);
  assert.ok(await group.locator('a[href="/downloads/SHA256SUMS.txt"]').isVisible());
  if (verify && !mobile) {
    const response = await page.request.get(new URL('/downloads/SHA256SUMS.txt', base).href);
    assert.ok(response.ok());
    const sums = [];
    for (const link of await links.all()) {
      if (await group.isHidden()) await press(downloads);
      const pending = page.waitForEvent('download');
      await press(link);
      const file = await pending;
      const hash = createHash('sha256');
      for await (const block of createReadStream(await file.path())) hash.update(block);
      sums.push(hash.digest('hex') + '  ' + file.suggestedFilename());
      await file.delete();
    }
    assert.equal(sums.join('\n'), (await response.text()).trim());
    console.log('All three browser downloads match SHA256SUMS.txt');
  }
  if (await group.isVisible()) await press(downloads);
  assert.ok(await group.isHidden());
}

async function check(mobile) {
  const context = await browser.newContext({
    viewport: mobile ? { width: 390, height: 844 } : { width: 1366, height: 850 },
    isMobile: mobile, hasTouch: mobile, reducedMotion: mobile ? 'reduce' : 'no-preference',
  });
  const page = await context.newPage();
  const errors = [];
  const paths = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('response', response => { if (response.status() >= 400) errors.push(response.url()); });
  page.on('request', request => paths.push(new URL(request.url()).pathname));
  const press = locator => mobile ? locator.tap() : locator.click();
  const navigate = name => press(page.locator('nav [data-section=' + name + ']'));
  const visibleFrame = async name =>
    (await page.waitForSelector('iframe[data-section=' + name + ']:visible')).contentFrame();
  await page.goto(base.href);
  assert.equal(page.url(), base.href);
  assert.deepEqual(await page.locator('nav [data-section]').evaluateAll(links =>
    links.map(link => link.dataset.section)), ['play', 'pokedex', 'sounds']);
  assert.equal(await page.locator('nav [data-section=pokedex]').getAttribute('href'), '/pokedex/');
  await checkDownloads(page, press, mobile);
  assert.ok(!paths.some(path => /\.wasm|\.crystalpack|\.mp4|pokedex|sounds/.test(path)));
  await press(page.locator('#play'));
  const frame = await game(page);
  assert.equal(await page.locator('iframe').count(), 1);
  assert.equal((await observe(frame)).status.screen, mobile ? 'title' : 'intro');
  for (let i = 0; i < 8 && !(await observe(frame)).observe.text.includes('NEW GAME'); i++) {
    if (mobile) await frame.tap('[data-game-button=start]');
    else await page.keyboard.press('Enter', { delay: 120 });
    await page.waitForTimeout(220);
  }
  const title = (await observe(frame)).observe.text;
  assert.match(title, /^> NEW GAME$/m);
  assert.doesNotMatch(title, /CONTINUE/);
  if (await frame.locator('#mute').getAttribute('data-audible') !== 'true') {
    await press(frame.locator('#mute'));
  }
  await frame.waitForSelector('#mute[data-audible=true]');
  if (mobile) {
    for (const [width, height] of [[320, 568], [568, 320], [844, 390], [390, 844]]) {
      await page.setViewportSize({ width, height });
      await frame.waitForFunction(() => {
        const keys = [...document.querySelectorAll('#touch-controls button')];
        return keys.length === 8 && keys.every(button => {
          const r = button.getBoundingClientRect();
          return r.width >= 44 && r.height >= 44 &&
            document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) === button;
        });
      });
    }
  }
  await navigate('sounds');
  const sounds = await visibleFrame('sounds');
  await sounds.waitForSelector('.track');
  assert.equal(await frame.locator('#mute').getAttribute('data-audible'), 'false');
  assert.ok(!paths.some(path => path.includes('/Recordings/')));
  assert.equal(await sounds.locator('#before, #after').count(), 0);
  await press(sounds.locator('[data-tab=effects]'));
  const effects = await sounds.locator('#catalog').evaluate(element =>
    JSON.parse(element.textContent).filter(track => track.kind === 'sound_effect').length);
  assert.ok(effects > 0);
  assert.equal(await sounds.locator('.track').count(), effects);
  await press(sounds.locator('#play'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  await press(sounds.locator('[data-tab=music]'));
  await sounds.selectOption('#filter', 'MN · Routes');
  assert.equal(await sounds.locator('.track').count(), 20);
  await press(sounds.locator('.track .entry').first());
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  await press(sounds.locator('[data-tab=music]'));
  await press(sounds.locator('#row-MUSIC_MN_ARTIST_POINT .entry'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  await navigate('pokedex');
  await page.waitForURL(url => url.pathname === '/pokedex/');
  const dex = page.locator('#pokedex .dex-page');
  await dex.locator('audio[data-preview]').waitFor({ state: 'attached' });
  await dex.locator('#dex-search').waitFor();
  assert.ok(sounds.isDetached());
  assert.equal(await page.locator('iframe').count(), 1);
  assert.equal(await dex.locator('.pokemon-card:not([hidden])').count(), 225);
  await dex.locator('#dex-search').fill('Borealynx');
  await page.waitForFunction(() => document.querySelector('#pokedex').shadowRoot
    .querySelectorAll('.pokemon-card:not([hidden])').length === 1);
  await press(dex.locator('.pokemon-card:not([hidden]) .card-link'));
  await page.waitForURL(url => url.pathname.startsWith('/pokedex/species/'));
  await press(dex.locator('.explore-cry'));
  const cries = await visibleFrame('sounds');
  await cries.waitForFunction(() => document.querySelector('#name')?.textContent === 'Borealynx');
  await press(cries.locator('#play'));
  await cries.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  assert.ok(paths.some(path => path.includes('/Recordings/CRY_MN_')));
  await navigate('play');
  assert.equal(await visibleFrame('play'), frame);
  assert.ok(cries.isDetached());
  assert.equal((await observe(frame)).observe.text, title);
  assert.equal(await frame.evaluate(() => document.activeElement.id), 'crystal-canvas');
  const binary = await frame.evaluate(() => new URL(window.__crystalRendererBundle.binary, document.baseURI).pathname);
  assert.equal(paths.filter(path => path === binary).length, 1);
  assert.equal(await frame.locator('#mute').getAttribute('data-audible'), 'true');
  if (!mobile) {
    await page.keyboard.press('?');
    await frame.click('#help-dialog .guide-link');
    await dex.locator('.main-nav').waitFor();
    await navigate('play');
    assert.equal(await visibleFrame('play'), frame);
    assert.equal(await frame.locator('dialog[open]').count(), 0);
    assert.equal(await frame.evaluate(() => document.activeElement.id), 'crystal-canvas');
  }
  console.log((mobile ? 'Touch' : 'Keyboard') + ' title, Pokédex, sound and live return passed');
  if (!mobile && process.argv.includes('--save')) await checkSave(page, frame);
  assert.deepEqual(errors, []);
  await context.close();
}

try {
  await check(true);
  await check(false);
} finally {
  await browser.close();
}
