import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { mountDisplaySettings } from './player-display.js';
import { mountTouchControls } from './touch-controls.js';

const markup = readFileSync(new URL('./index.html', import.meta.url), 'utf8');
const storageKey = 'geothite.display.v1';

function harness(t, preference) {
  const { window } = new JSDOM(markup, { url: 'https://geothite.test/', pretendToBeVisual: true });
  t.after(() => window.close());
  const { document, localStorage } = window;
  const dialog = document.querySelector('#display-dialog');
  dialog.showModal = () => { dialog.open = true; };
  dialog.close = () => { dialog.open = false; dialog.dispatchEvent(new window.Event('close')); };
  const click = selector => document.querySelector(selector).click();
  if (preference) localStorage.setItem(storageKey, preference);
  localStorage.setItem('crystal.display.mode.northstar', '3d');
  mountDisplaySettings({ document, window });
  click('#display');
  return { click, root: document.documentElement, localStorage, dialog, window, document };
}

function touchHarness(t, preference) {
  const fixture = harness(t, preference);
  const { window, document } = fixture;
  Object.defineProperty(window.navigator, 'maxTouchPoints', { value: 5 });
  const canvas = document.querySelector('#crystal-canvas');
  const controls = document.querySelector('#touch-controls');
  mountTouchControls({ document, window, canvas });
  return { ...fixture, canvas, controls };
}

test('on-screen controls can be hidden, restored and cancelled on the same touch device', async t => {
  const { root, controls, click, localStorage } = touchHarness(t, '{"pad":"right"}');
  assert.ok(root.classList.contains('touch-capable'));
  click('[name=deck]');
  await Promise.resolve();
  assert.ok(root.classList.contains('touch-device'));
  assert.ok(!root.classList.contains('touch-capable'));
  assert.ok(controls.hidden);
  assert.ok(controls.disabled, 'preview must not enable input during startup');
  click('#display-dialog [value=apply]');
  const saved = localStorage.getItem(storageKey);
  assert.equal(JSON.parse(saved).deck, false);
  const next = touchHarness(t, saved);
  assert.ok(next.root.classList.contains('touch-device'));
  assert.ok(!next.root.classList.contains('touch-capable'));
  next.click('#display-dialog [type=reset]');
  await Promise.resolve();
  assert.ok(next.root.classList.contains('touch-capable'));
  next.click('[data-dismiss]');
  await Promise.resolve();
  assert.ok(!next.root.classList.contains('touch-capable'));
  assert.equal(next.root.dataset.pad, 'right');
  next.click('#display');
  next.click('[name=deck]');
  next.click('#display-dialog [value=apply]');
  await Promise.resolve();
  assert.ok(next.root.classList.contains('touch-capable'));
  assert.equal(JSON.parse(next.localStorage.getItem(storageKey)).deck, true);
});

test('hiding the touch layout releases a held button and preserves keyboard movement', async t => {
  const { canvas, controls, dialog, window, click } = touchHarness(t);
  dialog.close();
  controls.disabled = false;
  const events = [];
  for (const type of ['keydown', 'keyup']) canvas.addEventListener(type, event => events.push([type, event.code]));
  click('[data-game-button=a]');
  assert.deepEqual(events, [['keydown', 'KeyZ']]);
  click('[name=deck]');
  await Promise.resolve();
  assert.deepEqual(events.at(-1), ['keyup', 'KeyZ']);
  assert.equal(controls.disabled, false);
  for (const type of ['keydown', 'keyup']) window.dispatchEvent(new window.KeyboardEvent(type, { code: 'KeyW' }));
  assert.deepEqual(events.slice(-2), [['keydown', 'ArrowUp'], ['keyup', 'ArrowUp']]);
});

test('color, handedness and size preview without saving until Done or changing the renderer', t => {
  const { root, click, localStorage, dialog } = harness(t);
  click('[value=dusk]');
  click('[value=right]');
  click('[value=large]');
  click('[name=previews]');
  assert.equal(root.dataset.theme, 'dusk');
  assert.equal(root.dataset.pad, 'right');
  assert.equal(root.dataset.buttonSize, 'large');
  assert.ok(root.classList.contains('hide-previews'));
  assert.equal(localStorage.getItem(storageKey), null);
  click('#display-dialog [value=apply]');
  assert.equal(dialog.open, false);
  assert.equal(localStorage.getItem('crystal.display.mode.northstar'), '3d');
  const saved = localStorage.getItem(storageKey);
  assert.equal(JSON.parse(saved).previews, false);
  const next = harness(t, saved);
  assert.equal(next.root.dataset.pad, 'right');
  assert.equal(next.root.dataset.buttonSize, 'large');
  next.click('#display-dialog [type=reset]');
  assert.equal(next.root.dataset.theme, 'lake');
  next.click('[data-dismiss]');
  assert.equal(next.root.dataset.theme, 'dusk');
  assert.equal(next.localStorage.getItem(storageKey), saved);
});

test('invalid display preferences fall back individually, including checkbox types', t => {
  for (const preference of ['{broken', '{"pad":"up","size":true,"theme":"ink","previews":"false"}']) {
    const { root } = harness(t, preference);
    assert.equal(root.dataset.theme, 'lake');
    assert.equal(root.dataset.pad, 'left');
    assert.equal(root.dataset.buttonSize, 'auto');
    assert.equal(root.classList.contains('hide-previews'), false);
  }
});

test('storage failures leave the notice visible and allow a session-only choice', t => {
  const { root, click, localStorage, dialog } = harness(t);
  Object.defineProperty(Object.getPrototypeOf(localStorage), 'setItem', {
    value() { throw Error('Storage full'); },
  });
  click('[value=contrast]');
  click('#display-dialog [value=apply]');
  assert.ok(dialog.open);
  assert.match(dialog.querySelector('[role=status]').textContent, /until you reload/);
  click('#display-dialog [value=apply]');
  assert.ok(!dialog.open);
  assert.equal(root.dataset.theme, 'contrast');
  assert.equal(localStorage.getItem(storageKey), null);
});
