// Point at a local location-tester build with the Harbor Wilds browser pack.
// PLAYWRIGHT_CHANNEL=chrome node tools/northstar-ui-smoke.mjs http://127.0.0.1:8080 [output]
// The two preview entry points disable multiplayer and save persistence.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

const origin = new URL(process.argv[2]);
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const output = process.argv[3];
if (output) await mkdir(output, { recursive: true });
const browser = await chromium.launch({
  channel: process.env.PLAYWRIGHT_CHANNEL,
  args: ['--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--mute-audio'],
});
const phone = { width: 390, height: 844 };

async function capture(page, name) {
  if (!output) return;
  // Allow the Bevy render world to present a menu change or resized canvas.
  await page.evaluate(async () => {
    for (let i = 0; i < 5; i++) await new Promise(requestAnimationFrame);
  });
  await page.screenshot({ path: join(output, 'web-' + name + '-after.png') });
}

async function fixture(preview, view, touch = false) {
  const page = await browser.newPage({
    viewport: touch ? phone : { width: 1440, height: 900 },
    isMobile: touch, hasTouch: touch, reducedMotion: 'reduce',
  });
  const url = new URL('/', origin);
  url.search = new URLSearchParams({ preview, view, renderer: 'webgl', multiplayer: 'off' });
  await page.goto(url.href, { waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => document.querySelector('#loading')?.hidden ||
    document.querySelector('#startup-error')?.open, null, { timeout: 280000, polling: 250 });
  assert.equal(await page.locator('#startup-error').isVisible(), false,
    await page.locator('#startup-error-message').textContent());
  assert.equal(await page.locator('body').getAttribute('data-view'), view);
  await page.evaluate(async () => {
    const wasm = await import(window.__crystalRendererBundle.module);
    const { createGameBridge } = await import('/webmcp.js');
    window.uiTestBridge = createGameBridge(wasm, { timeoutMs: 60000 });
  });
  const input = button => page.evaluate(button => window.uiTestBridge.execute(
    button ? { kind: 'press', button, frames: 1 } : { kind: 'observe' },
  ), button);
  return { page, input };
}

async function battle(touch) {
  const { page, input } = await fixture('northstar-battle', '3d', touch);
  const start = await input();
  assert.equal(start.map_info.name, 'MnDevilsKettle');
  assert.equal(start.status.screen, 'battle');
  assert.ok(start.presentation.battle_view.active);
  const menu = state => state.observe.menus.find(m => m.kind === 'battle');
  assert.equal(menu(start).surface, 'commands');
  assert.deepEqual(menu(start).entries.map(s => s.trim()), ['>FIGHT', '<PKMN>', 'PACK', 'RUN']);
  if (touch) assert.equal(await page.locator('#touch-controls button:visible').count(), 8);
  const prefix = touch ? 'touch-' : '';
  await capture(page, prefix + 'battle');
  const moves = menu(await input('a'));
  assert.equal(moves.surface, 'moves');
  assert.match(moves.entries[0], /^>.+PP\s+\d+\/\d+/);
  await capture(page, prefix + 'moves');
  assert.deepEqual(menu(await input('right')), moves, 'field view must preserve the move selection');
  await capture(page, prefix + 'field');
  assert.deepEqual(menu(await input('left')), moves);
  assert.deepEqual(menu(await input('b')), menu(start));
  if (!touch) {
    for (const [open, back, surface] of [['right', 'left', 'party'], ['down', 'up', 'items']]) {
      await input(open);
      assert.equal(menu(await input('a')).surface, surface);
      await capture(page, surface);
      assert.equal(menu(await input('b')).surface, 'commands');
      assert.deepEqual(menu(await input(back)), menu(start));
    }
    await page.setViewportSize(phone);
    await capture(page, 'phone');
    assert.deepEqual(menu(await input('a')), moves);
    await capture(page, 'phone-moves');
  }
  await page.close();
  console.log('Battle commands, move details and return passed', touch ? 'with touch controls' : 'at two widths');
}

async function dialogue() {
  const { page, input } = await fixture('northstar-dialogue', '2d');
  const start = await input();
  assert.equal(start.map_info.name, 'MnWinonaHome2F');
  assert.equal(start.status.screen, 'overworld');
  const { x, y } = start.map_info.player;
  assert.deepEqual([x, y], [2, 3]);
  const faced = (await input('left')).map_info.player;
  assert.deepEqual([faced.x, faced.y, faced.facing], [x, y, 'Left']);
  const answer = await input('a');
  assert.match(answer.observe.visible_dialogue, /^COUSIN:/);
  // The observation contains the full page while the printer types it out.
  await page.waitForTimeout(2300);
  await capture(page, 'dialogue');
  await page.close();
  console.log('Winona dialogue passed');
}

try {
  await battle(false);
  await dialogue();
  await battle(true);
} finally {
  await browser.close();
}
