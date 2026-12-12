// Run only against an independently staged local campaign. Fresh browser
// contexts keep the title/first-save checks separate from player profiles.
import assert from 'node:assert/strict';
import { chromium } from 'playwright';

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
  assert.equal(await frame.locator('body').getAttribute('data-view'), '3d');
  assert.equal(page.url(), new URL('/#play', base).href);
  assert.equal(frame.url(), new URL('/player.html?multiplayer=off', base).href);
  await frame.evaluate(async () => {
    const wasm = await import(new URL(window.__crystalRendererBundle.module, document.baseURI));
    const { createGameBridge } = await import('/webmcp.js');
    window.testBridge = createGameBridge(wasm, { timeoutMs: 60000 });
  });
  return frame;
}

const observe = frame => frame.evaluate(() => window.testBridge.execute({ kind: 'observe' }));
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
    state = await frame.evaluate(({ button, frames }) => window.testBridge.execute({
      kind: 'press', button, frames,
    }), { button, frames: input ? 1 : 6 });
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
  const restored = await observe(reloaded);
  assert.equal(restored.status.screen, 'overworld');
  assert.equal(restored.status.player_name, state.status.player_name);
  await reloaded.click('#quick-saves');
  await reloaded.waitForFunction(text => document.querySelector('#save-games-dialog [data-summary]').textContent === text, summary);
  console.log('New Game, first save and automatic resume passed');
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
  const open = async name => {
    await press(page.locator('nav [data-section=' + name + ']'));
    const element = await page.waitForSelector('iframe[data-section=' + name + ']');
    return element.contentFrame();
  };
  await page.goto(base.href);
  assert.equal(page.url(), base.href);
  assert.ok(!paths.some(path => /\.wasm|\.crystalpack|\.mp4|pokedex|sounds|atlas|studio/.test(path)));
  await press(page.locator('#play'));
  const frame = await game(page);
  assert.equal(await page.locator('iframe').count(), 1);
  for (let i = 0; i < 8 && !(await observe(frame)).observe.text.includes('NEW GAME'); i++) {
    if (mobile) await frame.tap('[data-game-button=start]');
    else await page.keyboard.press('Space', { delay: 120 });
    await page.waitForTimeout(220);
  }
  const title = (await observe(frame)).observe.text;
  assert.match(title, /NEW GAME/);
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
  const sounds = await open('sounds');
  await sounds.waitForSelector('.track');
  assert.equal(await frame.locator('#mute').getAttribute('data-audible'), 'false');
  assert.ok(!paths.some(path => path.includes('/Recordings/')));
  assert.equal(await sounds.locator('#before, #after').count(), 0);
  await press(sounds.locator('[data-tab=effects]'));
  assert.equal(await sounds.locator('.track').count(), 155);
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
  const dex = await open('pokedex');
  assert.equal(await sounds.locator('.playing').count(), 0);
  await dex.waitForSelector('#dex-search');
  assert.equal(await dex.locator('.pokemon-card:not([hidden])').count(), 225);
  await dex.fill('#dex-search', 'Borealynx');
  await dex.waitForFunction(() => document.querySelectorAll('.pokemon-card:not([hidden])').length === 1);
  await press(dex.locator('.pokemon-card:not([hidden]) .card-link'));
  await press(dex.locator('.explore-cry'));
  await sounds.waitForFunction(() => document.querySelector('#name').textContent === 'Borealynx');
  await press(sounds.locator('#play'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  assert.ok(paths.some(path => path.includes('/Recordings/CRY_MN_')));
  assert.equal(await open('play'), frame);
  assert.equal((await observe(frame)).observe.text, title);
  assert.equal(await frame.evaluate(() => document.activeElement.id), 'crystal-canvas');
  const binary = await frame.evaluate(() => new URL(window.__crystalRendererBundle.binary, document.baseURI).pathname);
  assert.equal(paths.filter(path => path === binary).length, 1);
  assert.equal(await frame.locator('#mute').getAttribute('data-audible'), 'true');
  if (!mobile) {
    await page.keyboard.press('?');
    await frame.click('#help-dialog .guide-link');
    await page.waitForSelector('iframe[data-section=pokedex]:visible');
    await open('play');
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
