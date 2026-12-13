// Isolated shell checks. No game session, save, network or WASM build required.
// PLAYWRIGHT_CHANNEL=msedge node tools/browser-player-layout.mjs [screenshot-directory]
import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, webkit } from 'playwright';

const output = process.argv[2];
if (output) await mkdir(output, { recursive: true });
const engine = process.env.BROWSER_ENGINE === 'webkit' ? webkit : chromium;
const browser = await engine.launch({ channel: process.env.PLAYWRIGHT_CHANNEL, headless: true });
const errors = [];

async function setup(page) {
  page.on('pageerror', error => errors.push(error.message));
  page.setDefaultTimeout(6500);
  await page.route('**/*', async route => {
    const { pathname } = new URL(route.request().url());
    // Stop at the loading screen, before the page creates any workers.
    if (pathname === '/server-clock.js') return route.fulfill({
      contentType: 'text/javascript', body: 'export const startServerClock = () => new Promise(() => {});',
    });
    const name = pathname === '/' ? 'index.html' : pathname.slice(1);
    if (!/^[a-z-]+\.(html|css|js)$/.test(name)) return route.abort();
    const body = await readFile(new URL('../web-client/' + name, import.meta.url));
    const type = name.endsWith('.js') ? 'text/javascript' : name.endsWith('.css') ? 'text/css' : 'text/html';
    await route.fulfill({ contentType: type + ';charset=utf-8', body });
  });
  await page.goto('https://geothite.test/?multiplayer=off', { waitUntil: 'domcontentloaded' });
  await page.locator('.asset-progress').first().waitFor();
  assert.equal(await page.locator('#view-navigation [aria-current]').count(), 0, 'no inferred 2D preference during startup');
  assert.ok(await page.locator('#mute').isDisabled());
  assert.ok(await page.locator('#quick-saves').isHidden());
  await page.evaluate(async () => {
    const { mountAssetProgress } = await import('./asset-progress.js');
    const assets = document.querySelector('#game-loading-assets');
    assets.replaceChildren();
    const report = mountAssetProgress(assets, [], document.querySelector('#loading-message'));
    report({ label: 'Game engine', phase: 'downloading', loaded: 10485760, total: 84000000 });
    report({ label: 'Game data', phase: 'downloading', loaded: 73485760, total: 140000000 });
    report({ label: 'Audio engine', phase: 'ready', loaded: 4118576, total: 4118576 });
    const { mountPlayerCustomization } = await import('./player-customization.js');
    const { mountSaveManagement } = await import('./save-management.js');
    const { mountSocialChat } = await import('./social-chat.js');
    const profile = { enabled: true, can_edit: true, profile: { name: 'NOVA', handle: 'nova', sprite: 1 } };
    const players = ['Skylark', 'NOVA', 'Winterhaven', 'August', 'Gale'].map((display_name, i) => ({
      display_name, user_id: 'player-' + (i === 1 ? 'fixture' : i), online: i !== 3,
    }));
    const messages = players.slice(0, 3).map((trainer, i) => ({
      type: 'chat', channel: ['say', 'general', 'trade'][i], from_user_id: trainer.user_id,
      from_display_name: trainer.display_name, text: ['Are you at the pier?', 'Just crossing the bridge.', 'Anyone free to trade?'][i],
    }));
    const events = [];
    const stub = {
      crystal_social_poll: () => JSON.stringify({ connected: true, players: players.slice(0, 2), events: events.splice(0) }),
      crystal_social_focus() {},
      crystal_social_send(json) {
        const request = JSON.parse(json);
        if (request.type === 'social_list') events.push({ ...request, type: 'social_users', users: players, total: players.length });
        if (request.type === 'leaderboard') events.push({ ...request, total: players.length,
          entries: players.map((player, i) => ({ ...player, rank: i + 1, value: 38 - i * 3 })) });
      },
      crystal_customization_open() { profile.open = true; },
      crystal_customization_close() { profile.open = false; },
      crystal_customization_poll: () => JSON.stringify(profile),
      crystal_save_manager_open() {}, crystal_save_manager_close() {},
      crystal_save_manager_request() {},
      crystal_save_manager_poll: () => JSON.stringify({ result: {
        save: { trainer: 'NOVA', trainer_id: 1234 }, can_save: true, can_replace: true,
      } }),
    };
    mountPlayerCustomization(stub, { window, document });
    mountSaveManagement(stub, { window, document });
    mountSocialChat(stub, { window, document, playerId: 'fixture' });
    document.querySelector('.chat-toggle').addEventListener('click', () => events.push(...messages), { once: true });
    for (const selector of ['[data-view="3d"]', '#view-toggle', '[data-voxel-controls]', '#tui-style-toggle']) {
      document.querySelector(selector).hidden = false;
    }
    document.querySelector('#tui-style-toggle').textContent = 'Paint';
    document.querySelector('#touch-controls').disabled = false;
    document.querySelector('#view-toggle').disabled = false;
  });
}

async function resize(page, width, height) {
  await page.setViewportSize({ width, height });
  // WebKit can report the new viewport while still using the previous
  // orientation's media queries. Measure after it has painted the resize.
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
}

async function checkScreen(page, label) {
  const stage = await page.locator('#game-stage').boundingBox();
  const scale = Math.min(stage.width / 160, stage.height / 144);
  for (const selector of ['#game-screen', '#crystal-canvas', '#loading']) {
    const screen = await page.locator(selector).boundingBox();
    if (!screen && selector === '#loading') continue;
    const message = label + ' ' + selector + ' ' + JSON.stringify({ stage, screen });
    assert.ok(Math.abs(screen.width - 160 * scale) < 1, message);
    assert.ok(Math.abs(screen.height - 144 * scale) < 1, message);
    assert.ok(Math.abs(screen.x + screen.width / 2 - stage.x - stage.width / 2) < 1, message);
    assert.ok(Math.abs(screen.y + screen.height / 2 - stage.y - stage.height / 2) < 1, message);
  }
  assert.equal(await page.locator('#game-screen').evaluate(e => getComputedStyle(e).overflow), 'hidden');
  return stage;
}

async function checkControls(page, touch, label) {
  const boxes = await page.evaluate(() => {
    const selectors = '#touch-controls button, #view-navigation a, #view-navigation button, #player-options summary, #mute, .chat-toggle, #quick-actions button, #field-guide';
    return [...document.querySelectorAll(selectors)].filter(e => e.getClientRects().length).map(e => {
      const { x, y, width, height } = e.getBoundingClientRect();
      return {
        id: e.dataset.gameButton || e.id || e.dataset.view || e.className || e.tagName,
        game: e.hasAttribute('data-game-button'), x, y, width, height,
        hit: e.contains(document.elementFromPoint(x + width/2, y + height/2)),
      };
    });
  });
  assert.equal(boxes.filter(b => b.game).length, touch ? 8 : 0, label);
  const viewport = page.viewportSize();
  const actions = viewport.width >= 1000 ? (await page.evaluate(() => document.fullscreenEnabled) ? 3 : 2) : 0;
  assert.equal(boxes.filter(b => !b.game).length, 7 + actions, label);
  const stage = await checkScreen(page, label);
  assert.ok(stage.width >= 160 && stage.height >= 144, label + JSON.stringify(stage));
  if (await page.locator('#loading').isVisible()) {
    const progress = page.locator('.transfer-panel');
    assert.ok(await progress.evaluate(e => e.scrollHeight <= e.clientHeight && e.scrollWidth <= e.clientWidth),
      label + ' transfer details clipped');
    const title = await page.locator('.game-title').boundingBox();
    assert.ok(title.y >= stage.y && title.y + title.height <= (await progress.boundingBox()).y, label + ' obscured title');
  }
  for (const [i, b] of boxes.entries()) {
    const message = label + ' ' + JSON.stringify(b);
    if (touch && b.game) {
      const overlapX = Math.min(b.x+b.width, stage.x+stage.width) - Math.max(b.x, stage.x);
      const overlapY = Math.min(b.y+b.height, stage.y+stage.height) - Math.max(b.y, stage.y);
      assert.ok(overlapX <= 0.5 || overlapY <= 0.5, message + ' covers game');
    }
    assert.ok(b.hit && b.width >= 44 && b.height >= 44, message);
    assert.ok(b.x >= 0 && b.y >= 0 && b.x+b.width <= viewport.width+0.5 && b.y+b.height <= viewport.height+0.5, message);
    for (const other of boxes.slice(i+1)) {
      const dx = Math.min(b.x+b.width, other.x+other.width) - Math.max(b.x, other.x);
      const dy = Math.min(b.y+b.height, other.y+other.height) - Math.max(b.y, other.y);
      assert.ok(dx <= 0.5 || dy <= 0.5, message + ' overlaps ' + other.id);
    }
  }
}

try {
  for (const touch of [false, true]) {
    const page = await browser.newPage({ hasTouch: touch, isMobile: touch });
    await setup(page);
    if (touch) {
      for (const [width, height] of [[320,420], [375,480], [480,480], [480,300], [568,320], [812,375], [1024,768], [768,1024]]) {
        await resize(page, width, height);
        for (const pad of ['right', 'left']) {
          for (const size of ['compact', 'large', 'auto']) {
            await page.evaluate(({ pad, size }) => {
              Object.assign(document.documentElement.dataset, { pad, buttonSize: size });
            }, { pad, size });
            await checkControls(page, touch, `${width}x${height} ${pad} ${size}`);
          }
        }
      }
    }
    const sizes = touch ? [[320,568], [390,844], [568,320], [844,390], [768,1024], [1024,768], [320,420]]
      : [[1440,900], [1024,640], [1000,600], [850,560], [850,500], [390,844], [320,568]];
    for (const [width, height] of sizes) {
      const label = (touch ? 'touch-' : 'desktop-') + width + 'x' + height;
      const capture = async name => {
        if (output) await page.screenshot({ path: join(output, label + '-' + name + '.png') });
      };
      await resize(page, width, height);
      await checkControls(page, touch, label);
      await capture('loading');
      const activate = selector => touch ? page.locator(selector).tap() : page.locator(selector).click();
      const settings = '#player-options summary';
      await activate(settings);
      await page.waitForFunction(() => document.activeElement.id === 'close-settings');
      await capture('settings');
      await page.keyboard.press('Shift+Tab');
      await page.keyboard.press('Shift+Tab');
      assert.ok(await page.evaluate(() => document.activeElement.closest('#player-options') !== null));
      await page.keyboard.press('Escape');
      await page.waitForFunction(() => document.activeElement.id === 'crystal-canvas');
      for (const name of ['display', 'save-games', 'personalization', 'help']) {
        await activate(settings);
        await activate('#' + name);
        const dialog = page.locator('#' + name + '-dialog[open]');
        await dialog.waitFor();
        assert.ok(await dialog.evaluate(e => e.scrollWidth <= e.clientWidth + 1), label + ' ' + name);
        await capture(name);
        if (name === 'display') {
          if (touch && width === 390) {
            await activate('[name=deck]');
            await page.waitForFunction(() => !document.documentElement.classList.contains('touch-capable'));
            assert.ok(await page.locator('#touch-controls').isHidden());
            assert.ok(await page.locator('[name=deck]').isVisible());
            await activate('[name=deck]');
            await page.locator('#dpad').waitFor();
          }
          await activate('[name=theme][value=dusk]');
          if (touch) {
            await activate('[name=pad][value=right]');
            await activate('[name=size][value=large]');
          }
          await capture('display-preview');
          await activate('#display-dialog .menu-header button');
          await checkControls(page, touch, label + ' mirrored');
          if (touch) {
            const pad = await page.locator('#dpad').boundingBox();
            assert.ok(pad.x + pad.width / 2 > width / 2, label + ' mirrored D-pad');
          }
          await capture('dusk');
          await activate(settings);
          await activate('#display');
          await activate('[name=theme][value=contrast]');
          if (touch) await activate('[name=size][value=compact]');
          await activate('[data-dismiss]');
          await page.waitForFunction(() => document.documentElement.dataset.theme === 'dusk');
          await activate(settings);
          await activate('#display');
          await activate('#display-dialog [type=reset]');
        }
        if (name === 'save-games') {
          await activate('[data-action="delete"]');
          assert.equal(await dialog.locator('[data-confirm]').textContent(), 'Delete & restart');
          assert.ok(await dialog.locator('[data-cancel]').evaluate(e => e === document.activeElement));
          await capture('confirmation');
          await activate('[data-cancel]');
          assert.ok(await dialog.locator('[data-confirmation]').isHidden());
          assert.ok(await dialog.locator('[data-action="delete"]').evaluate(e => e === document.activeElement));
        }
        if (name === 'personalization') {
          const details = dialog.locator('.keyboard-settings');
          if (!await details.evaluate(e => e.open)) await activate('.keyboard-settings summary');
          const record = '[data-record="chat-key"]';
          await activate(record);
          await page.keyboard.press('Escape');
          assert.ok(await dialog.isVisible(), label + ' Escape dismissed the profile while recording');
          await activate(record);
          await page.keyboard.press('Enter');
          assert.equal(await dialog.locator('#start-key').inputValue(), 'Space');
          assert.equal(await dialog.locator('#chat-key').inputValue(), 'Enter');
          await activate('[data-reset-bindings]');
          assert.equal(await dialog.locator('#start-key').inputValue(), 'Enter');
          assert.equal(await dialog.locator('#chat-key').inputValue(), 'Space');
          assert.equal(await dialog.locator('#select-key').inputValue(), 'Backspace');
          assert.ok(await dialog.evaluate(e => e.scrollWidth <= e.clientWidth + 1), label + ' key bindings');
          await capture('key-bindings');
        }
        await activate('#' + name + '-dialog .menu-header button');
        await page.waitForFunction(() => document.activeElement.id === 'crystal-canvas');
      }
      await page.locator('#loading').evaluate(node => { node.hidden = true; });
      await checkControls(page, touch, label + ' ready');
      if (width >= 1000) {
        await activate('#quick-saves');
        await page.locator('#save-games-dialog[open]').waitFor();
        await activate('#save-games-dialog [data-close]');
      }
      if (!touch && width >= 850 && height >= 560) {
        await activate('#open-controls');
        await activate('#close-help');
      }
      await page.locator('#crystal-canvas').focus();
      await page.keyboard.press('?');
      await page.locator('#help-dialog[open]').waitFor();
      assert.deepEqual(await page.locator('.help-controls kbd').allTextContents(),
        ['X', 'Z', 'Enter', 'Backspace'], label + ' default emulator keys');
      await page.keyboard.press('Escape');
      await page.waitForFunction(() => document.activeElement.id === 'crystal-canvas');
      if (!touch && width === 1024) await page.keyboard.press('Space');
      else await activate('.chat-toggle');
      await page.locator('#chat-message').waitFor();
      if (!touch && width >= 1024) {
        const stage = await checkScreen(page, label + ' docked chat');
        const chat = await page.locator('#social-chat').boundingBox();
        assert.ok(stage.x + stage.width <= chat.x + 0.5, label + ' dock overlaps game');
      }
      await page.locator('#chat-message').fill('A draft');
      await page.keyboard.press('?');
      assert.ok(await page.locator('#help-dialog').isHidden(), label + ' chat shortcut conflict');
      await page.locator('#chat-message').fill('A draft');
      if (touch) {
        // Simulate the visual viewport shrinking around a software keyboard.
        await page.evaluate(() => {
          Object.defineProperty(visualViewport, 'height', { configurable: true, value: 250 });
          visualViewport.dispatchEvent(new Event('resize'));
        });
        const input = await page.locator('#chat-message').boundingBox();
        assert.ok(input.y >= 0 && input.y + input.height <= 250, label + ' composer under keyboard');
        await capture('keyboard');
        await page.evaluate(() => {
          delete visualViewport.height;
          visualViewport.dispatchEvent(new Event('resize'));
        });
      }
      for (const tab of ['chat', 'social', 'leaderboard']) {
        await activate('[data-tab="' + tab + '"]');
        if (tab !== 'chat') await page.locator('#community-' + tab + ' .community-player').first().waitFor();
        assert.ok(await page.locator('#social-chat').evaluate(e => e.scrollWidth <= e.clientWidth + 1), label + ' ' + tab);
        await capture(tab);
      }
      await activate('[data-tab="chat"]');
      assert.equal(await page.locator('#chat-message').inputValue(), 'A draft');
      await activate('.chat-close');
      await page.locator('#loading').evaluate(node => { node.hidden = false; });
      console.log('PASS', label);
    }
    // A failed network request should leave a usable retry path, even after
    // pressing Escape. No access to an actual save or a game session is needed.
    await page.evaluate(() => {
      window.dispatchEvent(new ErrorEvent('error', { error: new TypeError('Failed to fetch') }));
    });
    await page.keyboard.press('Escape');
    assert.ok(await page.locator('#retry-start').isVisible());
    assert.equal(await page.locator('#startup-error button').count(), 1);
    assert.match(await page.locator('#startup-error-message').textContent(), /connection/);
    await page.close();
  }
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
