import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const read = name => readFileSync(new URL('../crates/crystal-assets/examples/sound_explorer/' + name, import.meta.url), 'utf8');
const settle = () => new Promise(resolve => setImmediate(resolve));

function explorer(t) {
  const track = { id: 'test', name: 'Test', number: 1, kind: 'cry', types: [], frames: 22050, peaks: [] };
  const html = read('index.html').replace('<!--LIBRARY-->', `<script id="catalog" type="application/json">${JSON.stringify([track])}</script>`);
  const { window } = new JSDOM(html, { runScripts: 'outside-only', pretendToBeVisual: true });
  t.after(() => window.close());
  t.mock.timers.enable({ apis: ['setTimeout'] });
  window.setTimeout = setTimeout;
  window.clearTimeout = clearTimeout;
  const session = { type: 'auto' };
  Object.defineProperty(window.navigator, 'audioSession', { value: session });
  const events = [];
  const devices = [];
  window.AudioContext = class {
    state = 'suspended';
    currentTime = 0;
    constructor() { devices.push(this); events.push('create ' + session.type); }
    createGain() { return { gain: {}, connect() {} }; }
    async resume() { events.push('resume ' + session.type); this.state = 'running'; }
    async close() { this.state = 'closed'; }
    async decodeAudioData() { return {}; }
    createBufferSource() {
      return { connect() {}, disconnect() {}, stop() {}, start() { events.push('start'); } };
    }
  };
  const load = Promise.withResolvers();
  window.load = () => load.promise;
  window.eval(read('player.js') + '\nrecording = window.load;');
  const play = window.document.querySelector('#play');
  return { window, events, devices, session, play, load };
}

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
