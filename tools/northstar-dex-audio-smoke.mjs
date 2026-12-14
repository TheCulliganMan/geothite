// Exercise only the Pokédex and Explorer in a fresh local browser context.
import assert from 'node:assert/strict';
import { chromium, webkit } from 'playwright';

const base = new URL('/', process.argv[2] || 'http://127.0.0.1:3047');
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(base.hostname));
const shell = new URL(process.env.NORTHSTAR_MOUNT === '/northstar/' ? '/northstar/' : '/', base);
const browser = process.env.NORTHSTAR_WEBKIT === '1'
  ? await webkit.launch()
  : await chromium.launch({ channel: process.env.NORTHSTAR_CHROME || undefined });

// A moving seek bar can outlive audible output. Sample the real full mix
// downstream of volume control, including after the device is interrupted.
async function checkResume(sounds, press) {
  const play = sounds.locator('#play[aria-label=Play]');
  for (let attempt = 0; attempt < 3; attempt++) {
    await sounds.evaluate(() => context.suspend());
    await play.waitFor();
    const paused = await sounds.locator('#seek').inputValue();
    await press(play);
    await sounds.waitForFunction(t => document.querySelector('#seek').valueAsNumber > t + 0.1, Number(paused));
    await sounds.evaluate(() => {
      const meter = context.createAnalyser();
      gain.connect(meter);
      const samples = new Float32Array(meter.fftSize);
      window.hasSignal = () => {
        meter.getFloatTimeDomainData(samples);
        return samples.some(sample => Math.abs(sample) > 0.001);
      };
    });
    await sounds.waitForFunction(() => window.hasSignal());
  }
}

async function check(mobile) {
  const context = await browser.newContext({
    viewport: mobile ? { width: 375, height: 812 } : { width: 1350, height: 910 },
    isMobile: mobile, hasTouch: mobile,
  });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  const errors = [];
  const paths = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('response', response => {
    const path = new URL(response.url()).pathname;
    paths.push(path);
    // Returning from a solo part can revalidate a cached full mix. Check
    // that playback actually advances after the switch below.
    if (path.includes('Recordings/') && !response.ok() && response.status() !== 304) {
      errors.push([path, response.status()]);
    }
  });
  const press = locator => mobile ? locator.tap() : locator.click();
  const companion = async name => (await page.waitForSelector('iframe[data-section=' + name + ']:visible')).contentFrame();
  // An old bookmark should open the same section as the current link.
  const entryUrl = mobile ? new URL('#pokedex', shell) : new URL('/northstar/#pokedex', base);
  await page.goto(entryUrl.href, { waitUntil: 'commit' });
  await page.waitForURL(new URL('#pokedex', shell).href);
  const dex = await companion('pokedex');
  const entry = dex.locator('.main-nav .dex-effects');
  await entry.waitFor();
  assert.ok(!paths.some(path => path.includes('/sounds/')));
  await dex.fill('#dex-search', 'Taconarch');
  await dex.waitForFunction(() => document.querySelectorAll('.pokemon-card:not([hidden])').length === 1);
  await press(entry);
  const sounds = await companion('sounds');
  assert.equal(page.url(), new URL('#pokedex/effects', shell).href);
  const back = sounds.getByRole('button', { name: 'Back to Pokédex' });
  await back.waitFor();
  assert.equal(await sounds.locator('[data-tab=effects]').getAttribute('aria-pressed'), 'true');
  const catalog = JSON.parse(await sounds.locator('#catalog').textContent());
  const iceOut = catalog.some(t => t.id === 'MUSIC_MN_KEEPSAKES_OPENING');
  const firstLight = catalog.some(t => t.id === 'MUSIC_MN_FRIEND');
  // The Wilds script omits three fairground effects from the older edition.
  assert.equal(await sounds.locator('.track').count(), firstLight ? 176 : iceOut ? 152 : 155);
  assert.equal(await sounds.locator('#before, #after').count(), 0);
  await press(sounds.locator('#loop'));
  await press(sounds.locator('#play'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  await press(back);
  await entry.waitFor();
  assert.equal(await sounds.locator('.playing').count(), 0);
  assert.equal(await dex.inputValue('#dex-search'), 'Taconarch');

  async function preview(frame, selector, id) {
    const button = frame.locator(selector).first();
    const response = page.waitForResponse(r => r.url().endsWith('/Recordings/' + id + '.js'));
    await press(button);
    assert.ok((await response).ok());
    await frame.waitForFunction(() => previewPlayer.currentTime > 0 && previewPlayer.readyState >= 2);
    await frame.waitForFunction(() => !document.querySelector('[data-effect][aria-pressed=true], [data-cry][aria-pressed=true]'));
    assert.equal(await frame.locator('.media-status').textContent(), '');
  }

  await press(dex.locator('.pokemon-card:not([hidden]) .card-link'));
  const cry = dex.locator('.entry-hero [data-cry]');
  await cry.waitFor();
  const id = await dex.locator('body').getAttribute('data-species');
  await preview(dex, '.entry-hero [data-cry]', 'CRY_' + id);
  await preview(dex, '[data-effect=SFX_RAGE]', 'SFX_RAGE');
  await press(dex.locator('.main-nav a[href="/pokedex/moves.html"]'));
  await dex.waitForSelector('#move-search');
  assert.equal(await dex.locator('.move-sounds').count(), firstLight ? 19 : 18);
  const voice = dex.locator('#disarming_voice .move-sounds');
  assert.equal(await voice.count(), firstLight ? 1 : 0);
  if (firstLight) {
    assert.deepEqual(await voice.locator('[data-effect]').evaluateAll(
      buttons => buttons.map(button => button.dataset.effect)), ['SFX_COMET_PUNCH', 'SFX_SING']);
  }
  await dex.fill('#move-search', 'Magnetic Rail');
  const card = dex.locator('#magnetic_rail');
  await preview(dex, '#magnetic_rail [data-effect=SFX_COMET_PUNCH]', 'SFX_COMET_PUNCH');
  await press(card.locator('.dex-effects'));
  await back.waitFor();
  assert.equal(await sounds.inputValue('#search'), 'Magnetic Rail');
  assert.deepEqual(await sounds.locator('.track').evaluateAll(rows => rows.map(row => row.id)),
    ['row-SFX_COMET_PUNCH', 'row-SFX_RAGE']);
  if (mobile) await press(back);
  else await page.keyboard.press('Escape');
  await card.waitFor();
  assert.equal(await dex.inputValue('#move-search'), 'Magnetic Rail');
  await press(page.locator('nav [data-section=sounds]'));
  await sounds.locator('.back-to-dex').waitFor({ state: 'hidden' });
  assert.equal(await page.locator('iframe[data-section=sounds]').count(), 1);
  assert.equal(paths.filter(path => path === '/northstar/sounds/').length, 1);

  await page.goto(shell + '#sounds/MUSIC_MN_HEADWATERS');
  await sounds.getByRole('heading', { name: 'Headwaters' }).waitFor();
  const repeat = sounds.locator('#loop');
  if (await repeat.getAttribute('aria-pressed') === 'true') await press(repeat);
  await press(sounds.getByRole('button', { name: 'Score', exact: true }));
  const score = sounds.locator('#score');
  await press(score.locator('#opening'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  assert.match(await score.locator('#measure').textContent(), /^Intro 1 /);
  if (mobile) await press(score.getByRole('button', { name: 'Bass' }));
  await press(score.locator('#hearLoop'));
  const { loopStart, loopEnd } = JSON.parse(await sounds.locator('#catalog').textContent())
    .find(track => track.id === 'MUSIC_MN_HEADWATERS');
  await sounds.waitForFunction(end => document.querySelector('#seek').valueAsNumber > end - 1, loopEnd / 22050);
  await sounds.waitForFunction(start => {
    const t = document.querySelector('#seek').valueAsNumber;
    return t >= start && t < start + 1;
  }, loopStart / 22050);
  assert.match(await score.locator('#measure').textContent(), /^Bar 5 /);
  await press(score.locator('#exitScore'));
  await sounds.locator('#loop[aria-pressed=false]').waitFor();
  const returned = await sounds.locator('#seek').inputValue();
  await sounds.waitForFunction(t => document.querySelector('#seek').valueAsNumber > t + 0.25, Number(returned));
  assert.equal(await sounds.locator('.playing').count(), 1);
  await checkResume(sounds, press);
  console.log('Headwaters opening and loop return passed', mobile ? 'on solo bass' : 'in the full mix');

  if (iceOut) {
    const songs = catalog.filter(t => t.kind === 'music');
    const nightfall = songs.some(t => t.id === 'MUSIC_MN_MOTHLIGHT_LODGE');
    const overture = songs.some(t => t.id === 'MUSIC_MN_JACKRABBIT');
    assert.equal(songs.length, overture ? 90 : nightfall ? 84 : firstLight ? 83 : 80);
    assert.ok(songs.every(t => t.id.startsWith('MUSIC_MN_') &&
      (t.chart || (!overture && t.note === ''))));
    for (const [cue, name, loops] of [
      ['KEEPSAKES_OPENING', 'Ice-Out', false],
      ['FIRST_PAGE', 'First Page', true],
      ['PROFESSOR', 'Then It Winked', true],
      ['REED', 'Second Guess', true],
      ['DARE_YOU_TWICE', 'Dare You Twice', true],
      ['EYES_UP', 'Eyes Up', true],
      ['CHALLENGE', 'Across the Tracks', true],
      ['LEGENDARY', 'The River Runs Both Ways', true],
      ['LONG_WAY_HOME', 'Long Way Home', true],
      ['HEAL', 'Right as Rain', false],
      ...(firstLight ? [
        ['FRIEND', 'Six Frames Left', true],
        ['FRIEND_BATTLE', 'Hold Still!', true],
        ['GRAND_MARAIS', 'Canvas Sails', true],
        ['ARTIST_POINT', 'Harbor Lights', true],
        ['FOUR_FRONTS', 'Four Fronts', true],
      ] : []),
      ...(nightfall ? [['MOTHLIGHT_LODGE', 'No One at the Piano', true]] : []),
      ...(overture ? [
        ['TIGHT_LINE', 'Tight Line!', true],
        ['WHITECAPS', 'Whitecaps', true],
        ['ON_YOUR_MARK', 'On Your Mark!', true],
        ['JACKRABBIT', 'Jackrabbit', true],
        ['LOOSE_ROCK', 'Loose Rock!', true],
        ['SWITCHBACK', 'Switchback', true],
      ] : []),
    ]) {
      await page.goto(shell + '#sounds/MUSIC_MN_' + cue);
      await sounds.getByRole('heading', {name, exact: true}).first().waitFor();
      await press(sounds.getByRole('button', { name: 'Score', exact: true }));
      assert.equal(await score.locator('#hearLoop').isVisible(), loops);
      assert.equal(await score.locator('#refrain').isVisible(), loops);
      await press(score.locator('#opening'));
      await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0.12);
      await press(score.locator('#exitScore'));
    }
    console.log(firstLight ? 'First Light openings passed, including Josie, Grand Marais and the Elite Four' :
      'Film, creator, professor, rival, approaches, legendary, credits and healing passed');
  }

  await page.goto(new URL('/pokedex/moves.html', base).href);
  await page.fill('#move-search', 'X-Scissor');
  await press(page.locator('#x_scissor .dex-effects'));
  const panel = page.frameLocator('.dex-player iframe');
  await panel.locator('.back-to-dex').waitFor();
  if (firstLight) {
    assert.deepEqual(await panel.locator('.track').evaluateAll(rows => rows.map(row => row.id)),
      ['row-SFX_COMET_PUNCH', 'row-SFX_CUT']);
    await press(panel.locator('#row-SFX_CUT'));
  }
  assert.equal(await panel.locator('#name').innerText(), 'Cut');
  await press(panel.locator('#play'));
  await panel.locator('#wave .heard').first().waitFor({ state: 'attached' });
  await press(panel.locator('.back-to-dex'));
  await page.locator('.dex-player').waitFor({ state: 'detached' });
  assert.equal(await page.inputValue('#move-search'), 'X-Scissor');
  assert.ok(!paths.some(path => /\.crystalpack$|\.wasm$/.test(path)));
  assert.deepEqual(errors, []);
  console.log((mobile ? 'Touch' : 'Desktop') + ' passed: effects, cries, move previews, filters, return, standalone playback');
  await context.close();
}

try {
  await check(false);
  await check(true);
} finally {
  await browser.close();
}
