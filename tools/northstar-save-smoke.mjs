// Local Beacon v7 to Polish upgrade check. Use disposable profiles and title-screen
// save controls only. No controller input or access to an existing browser.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';
import { createSaveLink } from '../web-client/save-management.js';
import { inspectPlayer } from './browser-deployment-smoke.mjs';

const [url, fixtures] = process.argv.slice(2);
assert.ok(url && fixtures, 'usage: node tools/northstar-save-smoke.mjs LOCAL_URL FIXTURE_DIRECTORY');
const base = new URL('/', url);
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(base.hostname), 'Requires a local candidate');
const previousPath = join(fixtures, 'previous.crystalsave');
const previous = await readFile(previousPath);
const expected = await readFile(join(fixtures, 'current.crystalsave'));
const browser = await chromium.launch({
  channel: process.env.NORTHSTAR_CHROME || undefined,
  headless: true,
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--mute-audio'],
});

async function ready(frame) {
  await frame.waitForLoadState('domcontentloaded', { timeout: 60000 });
  const result = await frame.waitForFunction(inspectPlayer, undefined, { timeout: 280000, polling: 250 });
  const { pixelsOnly, release, view } = await result.jsonValue();
  assert.ok(pixelsOnly || release, 'Expected a staged player');
  assert.equal(view, '2d');
  const current = new URL(frame.url());
  assert.equal(current.origin, base.origin);
  assert.equal(current.searchParams.get('multiplayer'), 'off');
}

async function confirmRestart(frame, label) {
  const confirm = frame.locator('#save-games-dialog [data-confirm]:enabled');
  await confirm.waitFor({ state: 'visible' });
  assert.equal(await confirm.textContent(), label);
  await Promise.all([
    frame.page().waitForEvent('framenavigated', { predicate: value => value === frame, timeout: 60000 }),
    confirm.click(),
  ]);
  await ready(frame);
}

async function rejectDeletionAtQuota(frame) {
  // Only the next marker write fails. Keep the real save store and the two
  // generations available to inspect after the error and on the retry.
  await frame.evaluate(() => {
    const original = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      if (this === localStorage && key.startsWith('crystal.deleted.v1.')) {
        Storage.prototype.setItem = original;
        throw new DOMException('Simulated full storage', 'QuotaExceededError');
      }
      return original.call(this, key, value);
    };
  });
  await frame.click('#save-games-dialog [data-confirm]:enabled');
  await frame.locator('#save-games-dialog [role=status]').filter({ hasText: 'record save deletion' })
    .waitFor({ state: 'visible' });
  assert.equal(await frame.evaluate(() =>
    Object.keys(localStorage).some(key => key.startsWith('crystal.deleted.v1.'))), false);
}

async function check(useLink) {
  const context = await browser.newContext({ reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.route('**/*', route => {
      const request = new URL(route.request().url());
      return request.origin === base.origin ? route.continue() : route.abort();
    });
    const response = await page.request.get(new URL('/v1/status', base).href, { maxRedirects: 0 });
    assert.ok(response.ok(), 'Expected local Rust server status');
    const { modpacks } = await response.json();
    const packs = modpacks.filter(pack => pack.id.endsWith(
      '+northstar-beacon-v7+northstar-polish-v1+realtime-clock+player-customization'));
    assert.equal(packs.length, 1, 'Expected a single hosted Polish campaign');
    const key = 'crystal.save.v1.saves/' + packs[0].id + '-local.crystalsave';
    const oldKey = key.replace('+northstar-polish-v1+', '+');
    const assertCopies = async present => {
      const unchanged = await page.evaluate(({ oldKey, key, before, after }) =>
        ['', '.bak'].every(suffix => localStorage.getItem(oldKey + suffix) === before
          && localStorage.getItem(key + suffix) === after),
      { oldKey, key, before: useLink ? null : previous.toString('base64'),
        after: present ? expected.toString('base64') : null });
      assert.ok(unchanged, 'Unexpected prior or current primary/backup bytes');
    };

    if (useLink) {
      const link = await createSaveLink(previous, new URL('/player.html?multiplayer=off', base).href);
      await page.goto(link, { waitUntil: 'domcontentloaded' });
    } else {
      await page.goto(base.href, { waitUntil: 'domcontentloaded' });
      await page.evaluate(({ oldKey, data }) => {
        for (const suffix of ['', '.bak']) localStorage.setItem(oldKey + suffix, data);
      }, { oldKey, data: previous.toString('base64') });
      await page.click('#play');
    }
    const frame = await (await page.waitForSelector('iframe[data-section=play]')).contentFrame();
    await frame.waitForURL(value => value.pathname === '/player.html', { waitUntil: 'domcontentloaded' });
    await ready(frame);
    if (!useLink) {
      await assertCopies(true);
      await frame.click('#quick-saves');
      await frame.click('#save-games-dialog [data-action=delete]:enabled');
      await rejectDeletionAtQuota(frame);
      await assertCopies(true);
      await confirmRestart(frame, 'Delete & restart');
      await assertCopies(false);
      await frame.click('#quick-saves');
      await frame.locator('#save-import:enabled').setInputFiles(previousPath);
    }
    await frame.locator('#save-games-dialog [data-confirm]:enabled').waitFor({ state: 'visible' });
    assert.match(await frame.textContent('#save-confirmation-message'), /^Restore .+ \(ID \d+\)\?/);
    await assertCopies(false);
    await confirmRestart(frame, 'Restore & restart');
    await assertCopies(true);
    assert.deepEqual(errors, []);
    console.log(useLink ? 'Beacon v7 link restored in a fresh profile' :
      'Automatic migration, failed deletion at quota, retry, reload and Beacon v7 file restore passed');
  } finally {
    await context.close();
  }
}

try {
  await check(false);
  await check(true);
} finally {
  await browser.close();
}
