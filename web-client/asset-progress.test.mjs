import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { fetchAsset, loadPack, loadWasm, mountAssetProgress } from './asset-progress.js';

test('startup announces phases once and retains measured progress while the pack initializes', t => {
  const { window } = new JSDOM('<p></p><div></div>');
  t.after(() => window.close());
  const status = window.document.querySelector('p');
  const assets = window.document.querySelector('div');
  const label = 'Game data';
  const report = mountAssetProgress(assets, [label, 'Game engine'], status);
  const bar = assets.querySelector('progress');
  assert.equal(status.textContent, 'Connecting…');
  report({ label, loaded: 1, phase: 'downloading' });
  assert.equal(bar.hasAttribute('value'), false);
  assert.equal(status.textContent, 'Downloading game…');
  const announcement = status.firstChild;
  report({ label, loaded: 3, total: 4, phase: 'downloading' });
  assert.equal(status.firstChild, announcement);
  assert.equal(bar.value, 0.75);
  report({ label: 'Game engine', loaded: 2, total: 2, phase: 'ready' });
  assert.equal(status.firstChild, announcement);
  report({ label, loaded: 4, total: 4, phase: 'initializing' });
  assert.equal(bar.value, 1);
  assert.equal(status.textContent, 'Starting game…');
  assert.match(assets.querySelector('span').textContent, /Initializing/);
});

test('Wasm compiles from the original response before the download finishes', async (t) => {
  const original = globalThis.fetch;
  t.after(() => { globalThis.fetch = original; });
  let release, started = false, pulls = 0;
  const finalChunk = new Promise(resolve => { release = resolve; });
  const response = new Response(new ReadableStream({
    async pull(controller) {
      if (++pulls === 1) controller.enqueue(new Uint8Array([0,97,115,109]));
      else {
        await finalChunk;
        assert.equal(started, true);
        controller.enqueue(new Uint8Array([1,0,0,0]));
        controller.close();
      }
    },
  }), { headers: { 'Content-Type':'application/wasm', 'Content-Length':'8' } });
  globalThis.fetch = async () => response;
  const events = [];
  const runtime = await loadWasm(async ({ module_or_path }) => {
    assert.equal(module_or_path, response);
    started = true;
    release();
    return WebAssembly.instantiateStreaming(module_or_path);
  }, '/game.wasm', 'Game engine', event => events.push(event));
  assert.ok(runtime.instance instanceof WebAssembly.Instance);
  assert.deepEqual(events.at(-1), {label:'Game engine',loaded:8,total:8,phase:'ready'});
});

test('progress-only transport retains byte limits without creating a module buffer', async () => {
  const response = new Response(new Uint8Array([1,2,3]), {headers:{'Content-Length':'3'}});
  assert.equal(await fetchAsset('/module', {response,retainBytes:false}), 3);
  await assert.rejects(fetchAsset('/module', {response:new Response(new Uint8Array(5),
    {headers:{'Content-Length':'4'}}),retainBytes:false}), /unexpected download size/);
});

test('failed Wasm initialization aborts its fetch and reports a startup error', async (t) => {
  const original = globalThis.fetch;
  t.after(() => { globalThis.fetch = original; });
  let signal;
  globalThis.fetch = async (_, options) => {
    signal = options.signal;
    return new Response(new Uint8Array([0,97,115,109,1,0,0,0]),
      {headers:{'Content-Type':'application/wasm','Content-Length':'8'}});
  };
  const events = [];
  await assert.rejects(loadWasm(async () => { throw Error('invalid module'); },
    '/game.wasm', 'Game engine', event => events.push(event)), /invalid module/);
  assert.equal(signal.aborted, true);
  assert.equal(events.at(-1).phase, 'error');
});

test('asset download bounds and stream cancellation', async (t) => {
  const original = globalThis.fetch;
  t.after(() => { globalThis.fetch = original; });
  let cancelled = false;
  globalThis.fetch = async () => new Response(new ReadableStream({
    pull(controller) { controller.enqueue(new Uint8Array(5)); },
    cancel() { cancelled = true; },
  }));
  await assert.rejects(fetchAsset('/asset', { maxBytes: 4 }), /size limit/);
  assert.equal(cancelled, true);
  cancelled = false;
  await assert.rejects(fetchAsset('/asset', { expectedBytes: 4 }), /unexpected download size/);
  assert.equal(cancelled, true);
  globalThis.fetch = async () => new Response(new Uint8Array(4), { headers: { 'Content-Length': '999999999999' } });
  await assert.rejects(fetchAsset('/asset'), /size limit/);
  await assert.rejects(fetchAsset('/asset', { expectedBytes: -1 }), /invalid download size/);
  globalThis.fetch = async () => new Response(new Uint8Array([1, 2, 3]));
  assert.deepEqual(await fetchAsset('/asset', { expectedBytes: 3 }), new Uint8Array([1, 2, 3]));
  await assert.rejects(fetchAsset('/asset', { expectedBytes: 4 }), /incomplete download/);
});

test('only validated game data survives reloads and a new release cannot use the previous pack', async t => {
  const entries = new Map();
  const cache = {
    match: async key => entries.get(key.href)?.clone(),
    put: async (key, value) => entries.set(key.href, value),
    delete: async key => entries.delete(key.href ?? key.url),
    keys: async () => [...entries.keys()].map(url => ({ url })),
  };
  for (const [name, value] of Object.entries({
    location: new URL('https://example.org/player.html'),
    caches: { open: async () => cache },
  })) {
    const original = Object.getOwnPropertyDescriptor(globalThis, name);
    Object.defineProperty(globalThis, name, { configurable: true, value });
    t.after(() => original ? Object.defineProperty(globalThis, name, original) : delete globalThis[name]);
  }
  const { createHash } = await import('node:crypto');
  const sha = text => createHash('sha256').update(text).digest('hex');
  const phases = [];
  const load = text => loadPack('./realtime-clock.browser.crystalpack', {
    label: 'Game data', report: event => phases.push(event.phase),
  }, sha(text));
  let body = 'first';
  const network = t.mock.method(globalThis, 'fetch', async () => new Response(body));
  await load('first');
  await load('first');
  assert.equal(network.mock.callCount(), 1);
  assert.equal(phases.at(-1), 'cached');
  entries.set([...entries.keys()][0], new Response('wrong'));
  await load('first');
  assert.equal(network.mock.callCount(), 2);
  await assert.rejects(load('next'), /changed/);
  body = 'next';
  await load('next');
  assert.equal(entries.size, 1);
  assert.ok([...entries.keys()][0].endsWith(sha('next')));
  cache.put = async () => { throw new Error('quota'); };
  body = 'third';
  assert.equal(new TextDecoder().decode(await load('third')), 'third');
});
