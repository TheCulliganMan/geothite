/** Check the shipped North Star shell and stop at the title in disposable profiles. */
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { createHash } from 'node:crypto';
import { chromium } from 'playwright';

// These two probes run in different documents. An old standalone player at /
// can have a working canvas and still be missing the entire North Star site.
export function inspectShell(doc = document) {
  if (!doc.documentElement.hasAttribute('data-northstar') || doc.body.dataset.section !== 'play') {
    throw new Error('Expected the North Star shell with Play open');
  }
  const frames = doc.querySelectorAll('iframe[data-section="play"]');
  if (frames.length !== 1 || frames[0].hidden) throw new Error('Expected one active North Star player frame');
  const pixelsOnly = doc.documentElement.hasAttribute('data-pixels-only');
  if (pixelsOnly && doc.querySelector('a[href$="#play/3d"], a[href$="#play/tui"]')) {
    throw new Error('Unexpected renderer link in the 2D shell');
  }
  const release = doc.documentElement.hasAttribute('data-northstar-release');
  if (release && (!doc.querySelector('a[href$="#play/3d"]') || !doc.querySelector('a[href$="#play/2d"]') ||
      doc.querySelector('a[href$="#play/tui"]'))) throw new Error('Incorrect public renderer links');
  return { pixelsOnly, release, player: frames[0].src };
}

export function inspectPlayer(doc = document) {
  const error = doc.querySelector('#startup-error');
  const loading = doc.querySelector('#loading');
  if (error?.open) throw new Error('North Star startup failed: ' + error.textContent.trim());
  if (!doc.querySelector('#game-client') || !doc.querySelector('#crystal-canvas') || !error || !loading) {
    throw new Error('Incomplete North Star player document');
  }
  if (!loading.hidden) return null;
  const pixelsOnly = doc.documentElement.hasAttribute('data-pixels-only');
  if (pixelsOnly && doc.querySelector('#view-navigation a, #view-toggle:not([hidden]), [data-voxel-controls]:not([hidden])')) {
    throw new Error('Unexpected renderer controls in the 2D player');
  }
  const release = doc.documentElement.hasAttribute('data-northstar-release');
  if (release && (!doc.querySelector('#view-navigation:not([hidden]) [data-view="3d"]:not([hidden])') ||
      !doc.querySelector('#view-toggle:enabled:not([hidden])') || doc.querySelector('[data-view="tui"]') ||
      doc.querySelector('#view-navigation [aria-current=page]')?.dataset.view !== doc.body.dataset.view)) {
    throw new Error('Incorrect public renderer controls');
  }
  return { pixelsOnly, release, view: doc.body.dataset.view };
}

export async function waitForNorthstarPlayer(page, base, pixelsOnly, release = false) {
  const shell = await page.evaluate(inspectShell);
  assert.equal(shell.pixelsOnly, pixelsOnly, 'Incorrect shell build');
  assert.equal(shell.release, release, 'Incorrect release mode');
  const player = new URL('/player.html?multiplayer=off', base);
  if (pixelsOnly) player.searchParams.set('view', '2d');
  assert.equal(shell.player, player.href, 'Wrong player or save slot');
  // A fresh profile has no saved view and starts the lightweight client.
  if (release) player.searchParams.set('view', '2d');
  const element = await page.waitForSelector('iframe[data-section=play]', { state: 'visible' });
  const frame = await element.contentFrame();
  assert.ok(frame, 'Missing game frame');
  await frame.waitForURL(player.href, { waitUntil: 'domcontentloaded', timeout: 60000 });
  // Cold WASM compilation on a software renderer can take several minutes.
  const ready = await frame.waitForFunction(inspectPlayer, undefined, { timeout: 280000, polling: 250 });
  assert.deepEqual(await ready.jsonValue(), { pixelsOnly, release, view: pixelsOnly || release ? '2d' : '3d' });
  assert.equal(frame.url(), player.href);
  assert.equal(page.url(), new URL(pixelsOnly || release ? '/#play/2d' : '/#play', base).href);
  return frame;
}

export function verifyBundle(bundle, responses, base) {
  const module = new URL(bundle.module, base);
  const binary = new URL(bundle.binary, base);
  assert.match(module.pathname, /^\/crystal-bevy(?:-webgpu|-voxel)?-[a-f0-9]{64}\.js$/, 'Unversioned game module');
  assert.equal(module.origin, base.origin);
  const expected = new URL(module.pathname.replace(/\.js$/, '.wasm'), base);
  assert.equal(binary.href, expected.href, 'Mismatched game module and WASM');
  for (const url of [module, binary, new URL('/realtime-clock.browser.crystalpack', base)]) {
    assert.ok(responses.has(url.href), 'Missing successful response for ' + url.pathname);
  }
}

// Never confirm a menu entry. Start only skips the intro and opens the title.
async function readTitle(frame, dual = false, skipIntro = true) {
  return frame.evaluate(async ({ dual, skipIntro }) => {
    const module = new URL(window.__crystalRendererBundle.module, document.baseURI);
    const wasm = await import(module.href);
    if (wasm.crystal_voxel_view_allowed() !== dual) throw new Error('Unexpected renderer capabilities');
    const { createGameBridge } = await import('/webmcp.js');
    const bridge = createGameBridge(wasm, { timeoutMs: 60000 });
    let state = await bridge.execute({ kind: 'observe' });
    for (let i = 0; skipIntro && i < 30 && !state.observe.text.includes('NEW GAME'); i++) {
      if (!['intro', 'title'].includes(state.status.screen)) throw new Error('Unexpected screen before title');
      state = await bridge.execute({ kind: 'press', button: 'start', frames: 1 });
    }
    return { screen: state.status.screen, text: state.observe.text };
  }, { dual, skipIntro });
}

// Stay on the title. The first 3D request replaces the small 2D-only engine.
// Subsequent switches must keep the dual renderer and the current controller.
async function checkViewSwitch(page, frame, base, record, responses) {
  const start = Date.now();
  await frame.locator('#view-navigation [data-view="3d"]').click();
  await frame.waitForURL(new URL('/player.html?multiplayer=off&view=3d', base).href,
    { waitUntil: 'domcontentloaded', timeout: 60000 });
  // Allow the first full 3D download and software GPU compilation on slow links.
  const progress = setInterval(async () => {
    const message = await frame.locator('#loading').innerText({ timeout: 3000 }).catch(() => '');
    if (message) console.log('3D startup', Math.round((Date.now() - start) / 1000), 's', message.trim());
  }, 30000);
  const ready = await frame.waitForFunction(inspectPlayer, undefined, { timeout: 900000, polling: 250 })
    .finally(() => clearInterval(progress));
  assert.deepEqual(await ready.jsonValue(), { pixelsOnly: false, release: true, view: '3d' });
  const handle = await frame.evaluateHandle(() => window.__crystalRendererBundle);
  const bundle = await handle.jsonValue();
  verifyBundle(bundle, responses, base);
  const backend = bundle.module.startsWith('./crystal-bevy-webgpu-') ? 'webgpu' : 'voxel';
  assert.deepEqual(bundle, record.release.renderers[backend]);
  for (const asset of [bundle.models, bundle.people]) {
    assert.ok(responses.has(new URL(asset, base).href), 'Missing 3D artwork ' + asset);
  }
  const title = await readTitle(frame, true);
  assert.equal(title.screen, 'title');
  assert.match(title.text, /^> NEW GAME$/m);
  assert.doesNotMatch(title.text, /CONTINUE/);
  const elapsedMs = Date.now() - start;
  for (const view of ['2d', '3d']) {
    if (view === '2d') await frame.locator('#crystal-canvas').press('F3');
    else await frame.locator('#view-navigation [data-view="3d"]').click();
    await page.waitForURL(new URL('/#play/' + view, base).href);
    assert.equal((await frame.evaluate(inspectPlayer)).view, view);
    assert.equal(await frame.locator('#view-toggle').getAttribute('aria-pressed'), String(view === '3d'));
    assert.equal(await frame.evaluate(original => window.__crystalRendererBundle === original, handle), true);
    const state = await readTitle(frame, true, false);
    assert.equal(state.screen, 'title');
    assert.match(state.text, /^> NEW GAME$/m);
  }
  await handle.dispose();
  return { backend, binary: bundle.binary, elapsedMs, views: ['2d', '3d', '2d', '3d'] };
}

const unversioned = /\/crystal-bevy(?:-webgpu|-voxel)?\.js(?:\?.*)?$/;

// Enter through the public shell. Never confirm a game choice or touch a save.
async function checkGuide(page,record) {
  const instructions = await page.request.get(new URL('/llms.txt',page.url()).href);
  assert.ok(instructions.ok() && (await instructions.text()).includes('/guide/v1/index.json'));
  const get = async path => {
    const reply = await page.request.get(new URL(path,page.url()).href);
    assert.ok(reply.ok(),path);
    const data = await reply.json();
    assert.equal(data.api,1);
    assert.equal(data.release.source,record.source.commit);
    assert.equal(data.release.packSha256,record.release.hosted);
    return data;
  };
  const start = await get('/guide/v1/index.json');
  assert.deepEqual(start.routes.map(r => r.number),Array.from({length:20},(_,i)=>i+1));
  const route = await get(start.routes[0].url);
  const brook = await get(route.trainers.find(t=>t.id==='MN_R01_T01').url);
  assert.equal(route.practice.any,2);
  await page.locator('nav [data-section=maps]').click();
  const guide = page.frameLocator('iframe[data-section=maps]');
  // The shell renders the button before the manifest installs its click handler.
  await guide.locator('#groups a[data-map="route-1"]').waitFor({state:'attached'});
  for (const [chapter, city] of [['6','bemidji'], ['7','duluth']]) {
    if (!await guide.locator('#leg').isVisible()) break;
    await guide.locator('#leg').selectOption(chapter);
    await guide.locator('#stops [aria-current][data-map="'+city+'"]').waitFor();
    assert.equal(new URLSearchParams(new URL(page.url()).hash.slice(6)).get('map'), city);
  }
  for (const [room,x,y] of [['room-mnnorthshorepieshop',31,84], ['room-mnr11splitrocklighthouse',51,100]]) {
    await guide.locator('#browse').click();
    await guide.locator('#groups a[data-map="'+room+'"]').click();
    const exit = guide.locator('#back[title="Exit to Route 11"]');
    await exit.click();
    const route = new URLSearchParams(new URL(page.url()).hash.slice(6));
    assert.equal(route.get('map'),'route-11');
    assert.equal(Number(route.get('x')),x+.5);
    assert.equal(Number(route.get('y')),y+.5);
  }
  await guide.locator('#browse').click();
  const routes = guide.locator('#groups a[data-map^="route-"]');
  assert.equal(await routes.count(), 20);
  await guide.locator('#groups a[data-map="route-1"]').click();
  await guide.locator('#scene:not([hidden]) #art[src^="route-1-"][src*="-day-"]').waitFor();
  await guide.locator('#actor-layer:not([hidden])').waitFor();
  await guide.locator('#targets .actor[aria-label*="Brook"]').click();
  await guide.locator('.pose img').evaluate(img => img.decode());
  await guide.locator('.travel img').evaluate(img => img.decode());
  const portrait = guide.locator('.art > div > .portrait');
  await portrait.waitFor();
  const magnify = guide.getByRole('button', { name: 'Toggle sprite magnification' });
  const pose = guide.locator('.pose > .crop');
  const width = locator => locator.evaluate(element => element.offsetWidth);
  const original = await width(pose);
  assert.ok(original > 0);
  await magnify.click();
  assert.equal(await width(portrait), 112);
  assert.ok(await width(pose) > original);
  await magnify.click();
  assert.equal(await width(portrait), 56);
  await guide.getByText('Battle motion', {exact:true}).click();
  await guide.getByLabel('Next battle frame').click();
  await guide.locator('.travel').waitFor();
  await guide.getByText('Battle motion', {exact:true}).click();
  const reveal = guide.locator('#trainer-card .reveal');
  assert.equal(await reveal.getAttribute('aria-expanded'), 'false');
  await reveal.click();
  await guide.locator('#trainer-card .member').first().waitFor();
  await page.waitForURL(url => url.hash.includes('trainer=MN_R01_T01'));
  const team = await guide.locator('#trainer-card .member').allInnerTexts();
  assert.ok(team.length && team.every(member => /Lv\. \d+/.test(member)));
  assert.deepEqual(team.map(line=>line.split('\n')[0]),brook.record.teams[0].members.map(m=>m.name));
  const hash = new URL(page.url()).hash;
  await page.locator('nav [data-section=play]').click();
  await page.locator('iframe[data-section=play]:visible').waitFor();
  return { hash, team, agentCoverage:start.coverage };
}

async function check(page, base, record, result, viewsOnly) {
  const responses = new Set();
  const required = new Map();
  const documents = new Map();
  const errors = [];
  const digests = [];
  const binary = new URL(record.release.binary, base);
  assert.equal(binary.origin, base.origin);
  for (const path of [binary.pathname, binary.pathname.replace(/\.wasm$/, '.js')]) {
    required.set(path, record.assets[path.slice(1)]);
  }
  required.set('/realtime-clock.browser.crystalpack', record.release.hosted);
  for (const hash of required.values()) assert.match(hash, /^[0-9a-f]{64}$/);
  // The pack and renderer each exceed Chromium's default per-resource
  // inspector cache. Reserve space for both before either request starts.
  const session = await page.context().newCDPSession(page);
  const pending = new Map();
  await session.send('Network.enable', {
    maxResourceBufferSize: 96 * 1024 * 1024,
    maxTotalBufferSize: 224 * 1024 * 1024,
  });
  session.on('Network.responseReceived', ({ requestId, response }) => {
    const url = new URL(response.url);
    if (url.origin === base.origin && response.status === 200 && required.has(url.pathname)) {
      pending.set(requestId, url.pathname);
    }
  });
  session.on('Network.loadingFinished', ({ requestId }) => {
    const path = pending.get(requestId);
    if (!path) return;
    pending.delete(requestId);
    const expected = required.get(path);
    required.delete(path);
    // Use the decoded response from this very load, never a second GET.
    digests.push(session.send('Network.getResponseBody', { requestId }).then(response => {
      const body = Buffer.from(response.body, response.base64Encoded ? 'base64' : 'utf8');
      const hash = createHash('sha256').update(body).digest('hex');
      result.loaded[path] = { hash, bytes: body.length };
      if (hash !== expected) errors.push('wrong digest for ' + path);
    }).catch(() => {
      if (path !== binary.pathname) errors.push('response unavailable for ' + path);
    }));
  });
  page.on('pageerror', error => errors.push('uncaught browser error: ' + error.message));
  page.on('websocket', () => errors.push('socket opened during local play'));
  let requested3D = false;
  page.on('request', request => {
    const url = new URL(request.url());
    if (!requested3D && /^\/(?:crystal-bevy-(?:voxel|webgpu)|open-(?:people|models)|(?:crystal-)?(?:terrain|actor)-worker|cpu-worker|gpu-shaders|view-toggle)-/.test(url.pathname)) {
      errors.push('unexpected 3D download during classic startup');
    }
    if (unversioned.test(url.href) || /^\/v1\/(session|ws|safety|status)$/.test(url.pathname)) {
      errors.push('unexpected request during local play');
    }
  });
  page.on('response', response => {
    const url = new URL(response.url());
    if (url.origin !== base.origin) return;
    if (!response.ok()) {
      if (response.status() >= 400) errors.push('HTTP ' + response.status());
      return;
    }
    responses.add(url.href);
    if (response.request().resourceType() === 'document') documents.set(url.pathname, response.headers());
  });
  const start = Date.now();
  const response = await page.goto(new URL('/#play', base).href, { waitUntil: 'domcontentloaded' });
  assert.ok(response?.ok(), 'North Star homepage failed to load');
  const frame = await waitForNorthstarPlayer(page, base, false, true);
  const bundle = await frame.evaluate(() => window.__crystalRendererBundle);
  verifyBundle(bundle, responses, base);
  assert.equal(new URL(bundle.binary, base).href, binary.href);
  result.state = await readTitle(frame);
  result.elapsedMs = Date.now() - start;
  assert.equal(result.state.screen, 'title');
  assert.match(result.state.text, /^> NEW GAME$/m);
  assert.doesNotMatch(result.state.text, /CONTINUE/);
  await Promise.all(digests);
  await session.detach();
  assert.deepEqual([...required.keys()], []);
  // Some Chromium builds release the streamed WASM body before CDP can read it.
  // Check the same download in this fresh profile, without a second request.
  if (!result.loaded[binary.pathname]) {
    const expected = record.assets[binary.pathname.slice(1)];
    const cached = await frame.evaluate(async ({ href, expected }) => {
      const url = new URL(href);
      url.searchParams.set('sha256', expected);
      const response = await caches.match(url);
      if (!response) throw Error('Missing cached renderer for ' + url.pathname);
      const bytes = await response.arrayBuffer();
      const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
      return { hash: Array.from(digest, b => b.toString(16).padStart(2, '0')).join(''), bytes: bytes.byteLength };
    }, { href: binary.href, expected });
    assert.equal(cached.hash, expected, 'Incorrect cached 2D renderer');
    result.loaded[binary.pathname] = cached;
  }
  assert.deepEqual(errors, []);
  const paths = ['/', '/player.html'];
  if (viewsOnly) {
    requested3D = true;
    result.switch = await checkViewSwitch(page, frame, base, record, responses);
  } else {
    result.guide = await checkGuide(page, record);
    paths.push('/explorer/index.html');
  }
  const player = await page.waitForSelector('iframe[data-section=play]:visible');
  assert.equal(await player.contentFrame(), frame);
  for (const path of paths) {
    const headers = documents.get(path);
    const policy = headers?.['content-security-policy'] ?? '';
    assert.match(policy, /default-src 'none'/);
    assert.match(policy, /base-uri 'none'/);
    assert.doesNotMatch(policy, /'unsafe-eval'|script-src[^;]*'unsafe-inline'/);
    assert.ok(policy.includes(path === '/' ? "frame-ancestors 'none'" : "frame-ancestors 'self'"));
    assert.equal(headers['x-content-type-options'], 'nosniff');
    assert.equal(headers['referrer-policy'], 'no-referrer');
    if (base.protocol === 'https:') assert.match(headers['strict-transport-security'] ?? '', /max-age=[1-9]\d*/i);
  }
  assert.deepEqual(errors, []);
}

async function main([url, release, output, flag]) {
  assert.ok(url && release && output?.endsWith('.json') && (!flag || flag === '--views-only'),
    'usage: node tools/browser-deployment-smoke.mjs URL PRIVATE_RELEASE.json REPORT.json [--views-only]');
  const base = new URL('/', url);
  assert.ok(!base.username && !base.password && (base.protocol === 'https:' || base.hostname === '127.0.0.1'));
  const record = JSON.parse(await readFile(release, 'utf8'));
  assert.equal(record.schema, 1);
  await mkdir(dirname(output), { recursive: true });
  const browser = await chromium.launch({
    headless: true, channel: process.env.NORTHSTAR_CHROME || undefined,
    args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--mute-audio'],
  });
  const result = { origin: base.origin, source: record.source, loaded: {}, passed: false };
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    await check(page, base, record, result, flag === '--views-only');
    result.passed = true;
  } finally {
    await browser.close();
    await writeFile(output, JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
  }
}

if (import.meta.main) await main(process.argv.slice(2));
