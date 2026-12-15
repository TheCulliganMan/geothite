/** Check the shipped North Star shell and stop at the title in disposable profiles. */
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { chromium, devices, webkit } from 'playwright';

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

async function check(page, base, result, oldGlue) {
  const responses = new Set();
  page.on('pageerror', error => result.errors.push(error.message));
  page.on('request', request => {
    if (unversioned.test(request.url())) result.staleRequests++;
  });
  page.on('response', response => {
    if (response.ok()) responses.add(response.url());
    else if (response.status() >= 400) result.errors.push(response.status() + ' ' + response.url());
  });
  if (result.stale) {
    await page.route(unversioned, route => route.fulfill({ contentType: 'text/javascript', body: oldGlue }));
  }
  const response = await page.goto(new URL(result.entry, base).href, { waitUntil: 'domcontentloaded' });
  assert.ok(response?.ok(), 'North Star homepage failed to load');
  const frame = await waitForNorthstarPlayer(page, base, true);
  result.shell = page.url();
  result.player = frame.url();
  result.startup = await frame.evaluate(() => ({
    worker: typeof window.__crystalPollMidi, bundle: window.__crystalRendererBundle, view: document.body.dataset.view,
  }));
  assert.equal(result.startup.worker, 'function');
  verifyBundle(result.startup.bundle, responses, base);
  result.state = await readTitle(frame);
  assert.equal(result.state.screen, 'title');
  assert.match(result.state.text, /^> NEW GAME$/m);
  assert.doesNotMatch(result.state.text, /CONTINUE/);
  assert.equal(await frame.locator('#startup-error[open]').count(), 0);
  assert.equal(result.staleRequests, 0, 'Player requested unversioned glue');
  assert.deepEqual(result.errors, []);
}

async function main([url, ...files]) {
  const output = files.pop();
  assert.ok(url && output?.endsWith('.json') && files.length <= 1,
    'usage: node tools/browser-deployment-smoke.mjs URL [OLD_GLUE_JS] REPORT.json');
  const base = new URL('/', url);
  const oldGlue = files.length ? await readFile(files[0], 'utf8') : 'throw Error("Stale unversioned game module")';
  await mkdir(dirname(output), { recursive: true });
  const results = [];
  try {
    for (const [engine, type, options, oldLink] of [
      ['chromium', chromium, { viewport: { width: 1280, height: 900 } }, '/#play/3d'],
      ['mobile-webkit', webkit, devices['iPhone 13'], '/#play/tui'],
    ]) {
      const browser = await type.launch(engine === 'chromium' ? {
        headless: true, channel: process.env.NORTHSTAR_CHROME || undefined,
        args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--mute-audio'],
      } : { headless: true });
      try {
        for (const stale of [false, true]) {
          const context = await browser.newContext(options);
          const page = await context.newPage();
          const screenshot = output.replace(/\.json$/, '-' + engine + (stale ? '-stale' : '-fresh') + '.png');
          const result = { engine, entry: stale ? oldLink : '/#play', stale, staleRequests: 0, errors: [], screenshot };
          results.push(result);
          try {
            await check(page, base, result, oldGlue);
            await page.screenshot({ path: screenshot });
            console.log(JSON.stringify(result));
          } catch (error) {
            result.errors.push(error.message);
            await page.screenshot({ path: screenshot, timeout: 5000 }).catch(() => delete result.screenshot);
            throw error;
          } finally {
            await context.close();
          }
        }
      } finally {
        await browser.close();
      }
    }
  } finally {
    await writeFile(output, JSON.stringify({ url: base.href, results }, null, 2) + '\n');
  }
}

if (import.meta.main) await main(process.argv.slice(2));
