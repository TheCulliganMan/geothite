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
  return { pixelsOnly, player: frames[0].src };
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
  return { pixelsOnly, view: doc.body.dataset.view };
}

export async function waitForNorthstarPlayer(page, base, pixelsOnly) {
  const shell = await page.evaluate(inspectShell);
  assert.equal(shell.pixelsOnly, pixelsOnly, 'Incorrect shell build');
  const player = new URL('/player.html?multiplayer=off', base);
  if (pixelsOnly) player.searchParams.set('view', '2d');
  assert.equal(shell.player, player.href, 'Wrong player or save slot');
  const element = await page.waitForSelector('iframe[data-section=play]', { state: 'visible' });
  const frame = await element.contentFrame();
  assert.ok(frame, 'Missing game frame');
  await frame.waitForURL(player.href, { waitUntil: 'domcontentloaded', timeout: 60000 });
  // Cold WASM compilation on a software renderer can take several minutes.
  const ready = await frame.waitForFunction(inspectPlayer, undefined, { timeout: 280000, polling: 250 });
  assert.deepEqual(await ready.jsonValue(), { pixelsOnly, view: pixelsOnly ? '2d' : '3d' });
  assert.equal(frame.url(), player.href);
  assert.equal(page.url(), new URL(pixelsOnly ? '/#play/2d' : '/#play', base).href);
  return frame;
}

export function verifyBundle(bundle, responses, base) {
  const module = new URL(bundle.module, base);
  const binary = new URL(bundle.binary, base);
  assert.match(module.pathname, /^\/crystal-bevy(?:-webgpu)?-[a-f0-9]{64}\.js$/, 'Unversioned game module');
  assert.equal(module.origin, base.origin);
  const expected = new URL(module.pathname.replace(/\.js$/, '.wasm'), base);
  assert.equal(binary.href, expected.href, 'Mismatched game module and WASM');
  for (const url of [module, binary, new URL('/realtime-clock.browser.crystalpack', base)]) {
    assert.ok(responses.has(url.href), 'Missing successful response for ' + url.pathname);
  }
}

// Never confirm a menu entry. Start only skips the intro and opens the title.
async function readTitle(frame) {
  return frame.evaluate(async () => {
    const module = new URL(window.__crystalRendererBundle.module, document.baseURI);
    const wasm = await import(module.href);
    if (wasm.crystal_voxel_view_allowed() !== false) throw new Error('Expected the 2D-only WASM build');
    const { createGameBridge } = await import('/webmcp.js');
    const bridge = createGameBridge(wasm, { timeoutMs: 60000 });
    let state = await bridge.execute({ kind: 'observe' });
    for (let i = 0; i < 30 && !state.observe.text.includes('NEW GAME'); i++) {
      if (!['intro', 'title'].includes(state.status.screen)) throw new Error('Unexpected screen before title');
      state = await bridge.execute({ kind: 'press', button: 'start', frames: 1 });
    }
    return { screen: state.status.screen, text: state.observe.text };
  });
}

const unversioned = /\/crystal-bevy(?:-webgpu)?\.js(?:\?.*)?$/;

// Follow the same Maps link a player sees. Keep the game at the title and
// compare the actual guide responses with the private staging record.
async function checkGuide(page, base, record, result) {
  const { sample } = record.release.guide;
  const seen = new Map();
  const remember = response => {
    const url = new URL(response.url());
    if (url.origin === base.origin && url.pathname.startsWith('/explorer/')) {
      seen.set(url.pathname.slice('/explorer/'.length) || 'index.html', response);
    }
  };
  const context = page.context();
  context.on('response', remember);
  const [guide] = await Promise.all([
    page.waitForEvent('popup'), page.locator('nav a[href="/explorer/"]').click(),
  ]);
  try {
    await guide.waitForURL(url => url.origin === base.origin && url.pathname === '/explorer/');
    await guide.locator('#scene:not([hidden])').waitFor();
    await guide.getByRole('button', { name: 'All maps' }).click();
    await guide.locator('#groups a[data-map="' + sample.view + '"]').click();
    await guide.locator('#trainers').click();
    await guide.locator('.opponent[data-trainer="' + sample.id + '"]').click();
    const card = guide.locator('#trainer-card');
    const selected = new URLSearchParams(new URL(guide.url()).hash.slice(1));
    assert.equal(selected.get('map'), sample.view);
    assert.equal(selected.get('trainer'), sample.id);
    assert.ok((await card.locator('.identity').innerText()).toUpperCase().includes(sample.name.toUpperCase()));
    assert.equal(await card.locator('.identity .portrait').getAttribute('data-art'), sample.portrait);
    const marker = guide.locator('.pin.active .portrait');
    assert.equal(await marker.getAttribute('data-art'), sample.portrait);
    await marker.waitFor({ state: 'visible' });
    const tile = await guide.locator('.pin.active').evaluate((pin, tilePixels) => {
      const art = document.getElementById('art');
      return [pin.style.left, pin.style.top].map((offset, axis) =>
        Math.floor(parseFloat(offset) / 100 * (axis ? art.naturalHeight : art.naturalWidth) / tilePixels));
    }, record.release.guide.tilePixels);
    assert.deepEqual(tile, sample.tile);
    assert.ok(await card.locator('.team').isHidden());
    await card.getByRole('button', { name: 'Show team' }).click();
    const members = card.locator('.member');
    assert.equal(await members.count(), sample.team.length);
    for (const [i, mon] of sample.team.entries()) {
      const row = members.nth(i);
      assert.ok(await row.isVisible() && (await row.innerText()).includes(mon.name));
      assert.equal(await row.locator('.portrait').getAttribute('data-art'), mon.species);
      const level = 'Lv. ' + mon.low + (mon.low === mon.high ? '' : '–' + mon.high);
      assert.equal(await row.locator('.level').textContent(), level);
    }
    const map = sample.view + '-day.png';
    await guide.waitForFunction(file => {
      const art = document.getElementById('art');
      return art.src.endsWith('/' + file) && art.naturalWidth && ['trainer-portraits.png', 'trainer-teams.png']
        .every(name => performance.getEntriesByName(new URL(name, location.href).href).length);
    }, map);
    for (const name of ['index.html', 'explorer.js', 'guide.js', 'explorer.css', 'guide.css',
      'manifest.json', 'trainers.json', 'trainer-portraits.png', 'trainer-teams.png', map]) {
      const response = seen.get(name);
      assert.ok(response?.ok(), 'Missing published Explorer asset ' + name);
      const bytes = await response.body();
      const hash = createHash('sha256').update(bytes).digest('hex');
      result.loaded['/explorer/' + name] = { hash, bytes: bytes.length };
      assert.equal(hash, record.assets['explorer/' + name], 'Stale Explorer asset ' + name);
    }
    result.guide = { ...sample, url: guide.url(), source: record.release.guide.source };
  } finally {
    context.off('response', remember);
    await guide.close();
  }
}

async function check(page, base, record, result) {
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
    }).catch(() => errors.push('response unavailable for ' + path)));
  });
  page.on('pageerror', () => errors.push('uncaught browser error'));
  page.on('websocket', () => errors.push('socket opened during local play'));
  page.on('request', request => {
    const url = new URL(request.url());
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
  const frame = await waitForNorthstarPlayer(page, base, true);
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
  for (const path of ['/', '/player.html']) {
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
  await checkGuide(page, base, record, result);
  assert.deepEqual(errors, []);
}

async function main([url, release, output]) {
  assert.ok(url && release && output?.endsWith('.json'),
    'usage: node tools/browser-deployment-smoke.mjs URL PRIVATE_RELEASE.json REPORT.json');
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
    await check(page, base, record, result);
    result.passed = true;
  } finally {
    await browser.close();
    await writeFile(output, JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
  }
}

if (import.meta.main) await main(process.argv.slice(2));
