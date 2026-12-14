import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const read = name => readFileSync(new URL('../crates/crystal-assets/examples/sound_explorer/' + name, import.meta.url), 'utf8');
const settle = () => new Promise(resolve => setImmediate(resolve));

function explorer(t, extra = []) {
  const track = { id: 'test', name: 'Test', number: 1, kind: 'cry', types: [], frames: 22050, peaks: [] };
  const html = read('index.html').replace('<!--LIBRARY-->', `<script id="catalog" type="application/json">${JSON.stringify([track, ...extra])}</script>`);
  const { window } = new JSDOM(html, { runScripts: 'outside-only', pretendToBeVisual: true });
  t.after(() => window.close());
  t.mock.timers.enable({ apis: ['setTimeout'] });
  window.setTimeout = setTimeout;
  window.clearTimeout = clearTimeout;
  const session = { type: 'auto' };
  Object.defineProperty(window.navigator, 'audioSession', { value: session });
  const events = [];
  const devices = [];
  const sources = [];
  window.AudioContext = class {
    state = 'suspended';
    currentTime = 0;
    constructor() { devices.push(this); events.push('create ' + session.type); }
    createGain() { return { gain: {}, connect() {} }; }
    async resume() { events.push('resume ' + session.type); this.state = 'running'; }
    async close() { this.state = 'closed'; }
    async decodeAudioData() { return {}; }
    createBufferSource() {
      return {
        connect() {}, disconnect() {}, stop() {},
        start(when, offset) { this.offset = offset; sources.push(this); events.push('start'); },
      };
    }
  };
  const load = Promise.withResolvers();
  window.load = () => load.promise;
  window.eval(read('player.js') + '\nrecording = window.load;');
  const play = window.document.querySelector('#play');
  return { window, events, devices, sources, session, play, load };
}

function musicExplorer(t) {
  const song = { kind: 'music', group: 'Battles', locations: [], peaks: [], frames: 88200 };
  const player = explorer(t, [
    // A pickup and a short tail outside the exact three-second game loop.
    { ...song, id: 'pickup', name: 'Pickup', loopStart: 11031, loopEnd: 77181 },
    { ...song, id: 'zero', name: 'From zero', loopStart: 0, loopEnd: 88200 },
    { ...song, id: 'fanfare', name: 'Fanfare', group: 'Events', loopStart: null, loopEnd: null },
    { id: 'bell', name: 'Bell', kind: 'sound_effect', group: 'Items', locations: [], peaks: [], frames: 11025 },
  ]);
  const { document } = player.window;
  player.load.resolve();
  document.querySelector('[data-tab=music]').click();
  return { ...player, document, loop: document.getElementById('loop') };
}

test('a song plays its pickup once and resumes from the game loop after multiple wraps', async t => {
  const { play, loop, devices, sources } = musicExplorer(t);
  assert.equal(loop.getAttribute('aria-pressed'), 'true');
  play.click();
  await settle();
  const first = sources[0];
  assert.equal(first.offset, 0);
  assert.equal(first.loop, true);
  assert.equal(first.loopStart, 11031 / 22050);
  assert.equal(first.loopEnd, 77181 / 22050);
  devices[0].currentTime = 7.25;
  play.click();
  play.click();
  await settle();
  assert.ok(Math.abs(sources[1].offset - 1.25) < 1 / 22050);
});

test('manual loop changes survive pause but a new selection loops from sample zero', async t => {
  const { play, loop, sources, document } = musicExplorer(t);
  play.click();
  await settle();
  loop.click();
  assert.equal(sources[0].loop, false);
  assert.equal(loop.getAttribute('aria-pressed'), 'false');
  play.click();
  play.click();
  await settle();
  assert.equal(sources[1].loop, false);
  document.querySelector('#row-zero .entry').click();
  await settle();
  assert.equal(loop.getAttribute('aria-pressed'), 'true');
  assert.equal(sources[2].loop, true);
  assert.equal(sources[2].loopStart, 0);
  assert.equal(sources[2].loopEnd, 4);
});

test('one-shot songs, cries and effects repeat only when the listener asks', async t => {
  const { play, loop, sources, document } = musicExplorer(t);
  for (const [tab, id] of [['music', 'fanfare'], ['cries', 'test'], ['effects', 'bell']]) {
    document.querySelector(`[data-tab=${tab}]`).click();
    document.querySelector(`#row-${id} .entry`).click();
    await settle();
    assert.equal(loop.getAttribute('aria-pressed'), 'false', id);
    assert.equal(sources.at(-1).loop, false, id);
    sources.at(-1).onended();
    assert.equal(play.title, 'Play');
    loop.click();
    play.click();
    await settle();
    assert.equal(sources.at(-1).loop, true, id);
    assert.equal(sources.at(-1).loopStart, 0);
    assert.equal(sources.at(-1).loopEnd, Number(document.getElementById('seek').max));
  }
});

test('Play category advances past each looping song once and restores single-song playback', async t => {
  const { document, sources, play, loop } = musicExplorer(t);
  document.getElementById('series').click();
  await settle();
  for (const name of ['Pickup', 'From zero']) {
    assert.equal(document.getElementById('name').textContent, name);
    assert.equal(loop.getAttribute('aria-pressed'), 'false');
    assert.equal(sources.at(-1).loop, false);
    sources.at(-1).onended();
    t.mock.timers.tick(1000);
    await settle();
  }
  assert.equal(sources.length, 2);
  assert.equal(play.title, 'Play');
  assert.equal(loop.getAttribute('aria-pressed'), 'true');
  play.click();
  await settle();
  assert.equal(sources[2].loop, true);
});

test('iPhone playback is activated in the tap and a slow load stays cancellable', async t => {
  const { window, events, play, load } = explorer(t);
  play.click();
  assert.deepEqual(events, ['create playback', 'resume playback']);
  await settle();
  t.mock.timers.tick(5000);
  assert.equal(play.title, 'Cancel loading');
  assert.equal(window.document.querySelector('.playing'), null);
  play.click();
  load.resolve();
  await settle();
  assert.equal(play.title, 'Play');
  assert.ok(!events.includes('start'));
});

test('one tap recovers an interrupted device even before its statechange arrives', async t => {
  const { events, devices, session, play, load } = explorer(t);
  load.resolve();
  play.click();
  await settle();
  devices[0].state = 'interrupted';
  session.type = 'auto';
  play.click();
  await settle();
  assert.equal(devices[0].state, 'closed');
  assert.deepEqual(events.slice(3), ['create playback', 'resume playback', 'start']);
  assert.equal(play.title, 'Pause');
});

test('a stuck resume or frozen audio clock releases Play and ignores a late resume', async t => {
  const { window, devices, play, events, load } = explorer(t);
  const resume = Promise.withResolvers();
  const original = window.AudioContext.prototype.resume;
  window.AudioContext.prototype.resume = () => resume.promise;
  play.click();
  t.mock.timers.tick(2000);
  assert.equal(play.title, 'Play');
  assert.equal(devices[0].state, 'closed');
  window.AudioContext.prototype.resume = original;
  load.resolve();
  play.click();
  resume.resolve();
  await settle();
  assert.equal(events.filter(event => event === 'start').length, 1);
  assert.equal(play.title, 'Pause');
  t.mock.timers.tick(2000);
  assert.equal(play.title, 'Play');
  assert.equal(devices[1].state, 'closed');
});
