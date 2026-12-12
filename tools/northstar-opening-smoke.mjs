// Run against the isolated Northstar player, in a fresh Chromium profile.
// The real Web Audio clock can lag the title's visual frame count on cold boot.
import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const url = new URL(process.argv[2]);
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
const mode = process.argv[3] ?? 'natural';
assert.ok(['natural', 'late', 'skip', 'still'].includes(mode));
const browser = await chromium.launch({
  channel: process.env.NORTHSTAR_CHROME || undefined,
  args: ['--mute-audio', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
});
try {
  const context = await browser.newContext({
    reducedMotion: mode === 'still' ? 'reduce' : 'no-preference',
  });
  await context.addInitScript(() => {
    const sources = new WeakMap();
    window.playback = [];
    const proto = AudioBufferSourceNode.prototype;
    const { start, stop } = proto;
    proto.start = function (...args) {
      const time = this.context.currentTime;
      const result = start.apply(this, args);
      const buffer = this.buffer;
      if (!buffer) return result;
      const cue = {
        start: Math.max(time, args[0] || 0), offset: args[1] || 0,
        frames: buffer.length, hz: buffer.sampleRate, loop: this.loop,
      };
      sources.set(this, cue);
      window.playback.push(cue);
      return result;
    };
    proto.stop = function (...args) {
      const cue = sources.get(this);
      if (cue) cue.stop = Math.max(this.context.currentTime, args[0] || 0);
      return stop.apply(this, args);
    };
  });

  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto(url.href, { waitUntil: 'domcontentloaded' });
  const frame = await (await page.waitForSelector('iframe[data-section=play]')).contentFrame();
  const canvas = frame.locator('#crystal-canvas');
  // Control is a trusted gesture without a mapped game action.
  const unlock = async () => {
    await canvas.focus({ timeout: 120000 });
    await page.keyboard.press('Control');
  };
  if (mode !== 'late') {
    // Wait until the WASM gesture listener exists, before the first scene.
    await frame.waitForFunction(() => document.querySelector('#mute')?.disabled === false,
      null, { polling: 100, timeout: 280000 });
    await unlock();
  }
  await frame.waitForFunction(() => document.querySelector('#loading')?.hidden ||
    document.querySelector('#startup-error')?.open, null, { polling: 250, timeout: 320000 });
  assert.equal(await frame.locator('#startup-error[open]').count(), 0);
  assert.equal(await frame.locator('body').getAttribute('data-view'), '3d');
  if (mode === 'late') {
    await page.waitForTimeout(4500);
    assert.equal(await frame.evaluate(() => window.playback.length), 0);
  }
  await unlock();
  if (mode === 'skip') {
    await frame.waitForFunction(() => window.playback.some(c => c.frames === 1653911));
    await page.keyboard.down('z');
    await page.waitForTimeout(120);
    await page.keyboard.up('z');
  }
  await frame.waitForFunction(() => window.playback.some(c => c.frames === 1417639),
    null, { polling: 200, timeout: 110000 });
  const cues = await frame.evaluate(() => window.playback);
  assert.deepEqual(errors, []);
  const title = cues.filter(c => c.frames === 1417639);
  const film = cues.filter(c => c.frames === 1653911);
  assert.equal(title.length, 1);
  assert.equal(title[0].loop, true);
  assert.equal(title[0].hz, 22050);
  assert.equal(film.length, mode === 'still' ? 0 : 1);
  if (film.length) {
    const [cue] = film;
    assert.equal(cue.loop, false);
    assert.equal(cue.hz, 44100);
    const remaining = cue.frames / cue.hz - cue.offset;
    if (mode === 'skip') {
      assert.ok(cue.stop - cue.start < 5, 'skip waited for the score');
      assert.ok(title[0].start - cue.start < 6, 'title delayed after skip');
    } else {
      if (mode === 'late') assert.ok(cue.offset > 1, 'late unlock restarted the score');
      if (mode === 'natural') assert.equal(cue.offset, 0, 'opening pickup was skipped');
      // Allow one audio render quantum at either end of the measurement.
      assert.ok(cue.stop - cue.start >= remaining - 0.006, 'opening audio stopped early');
      assert.ok(title[0].start >= cue.start + remaining - 0.006, 'title overlaps the score');
      assert.ok(title[0].start < cue.start + remaining + 3, 'title handoff stalled');
    }
  }
  console.log(mode, { film, title });
} finally {
  await browser.close();
}
