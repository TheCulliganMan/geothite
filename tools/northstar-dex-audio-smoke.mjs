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

// Compare the actual browser buffer with the pack's stereo i16 checksum.
// Run the same source through a loop boundary without waiting a minute per song.
async function checkGameMixes(sounds, press) {
  for (const cue of ['SPARK_PLUG', 'WHITECAPS', 'JACKRABBIT', 'SWITCHBACK', 'NO_GROUND_GIVEN', 'SCREEN_DOOR']) {
    const id = 'MUSIC_MN_' + cue;
    await sounds.evaluate(id => select(catalog.find(t => t.id === id), false), id);
    await press(sounds.locator('#play'));
    await sounds.waitForFunction(id => current.id === id && source?.buffer, id);
    const result = await sounds.evaluate(async () => {
      const { buffer, loop, loopStart, loopEnd } = source;
      const { sampleRate, numberOfChannels, length } = buffer;
      const left = buffer.getChannelData(0);
      const right = buffer.getChannelData(1);
      // Chrome maps positive i16 samples to [0, 1] using 32767. Other
      // decoders use 32768 for both signs. Detect that once for the buffer.
      const positive = left.find(sample => sample > 0);
      const positiveMax = Number.isInteger(positive * 32768) && positive < 1 ? 32768 : 32767;
      const pcm = value => Math.round(value * (value > 0 ? positiveMax : 32768));
      let hash = 2166136261;
      for (let i = 0; i < length; i++) {
        for (const channel of [left, right]) {
          const sample = pcm(channel[i]);
          hash = Math.imul(hash ^ (sample & 255), 16777619);
          hash = Math.imul(hash ^ ((sample >> 8) & 255), 16777619);
        }
      }
      const offline = new OfflineAudioContext(2, current.loopEnd + sampleRate, sampleRate);
      const voice = offline.createBufferSource();
      Object.assign(voice, { buffer, loop, loopStart, loopEnd });
      voice.connect(offline.destination);
      voice.start();
      const output = await offline.startRendering();
      const mismatch = [0, 1].map(channel => {
        const original = buffer.getChannelData(channel);
        return output.getChannelData(channel).findIndex((sample, i) => {
          if (i < current.loopEnd) return sample !== original[i];
          // Web Audio subtracts the loop times in seconds. A fraction of a
          // frame of rounding can change the last float bit on the return.
          // Require the same i16 sample and bound the float error as well.
          const expected = original[current.loopStart + i - current.loopEnd];
          return pcm(sample) !== pcm(expected) || Math.abs(sample - expected) > 2 ** -23;
        });
      });
      return {
        actual: [sampleRate, numberOfChannels, length, (hash >>> 0).toString(16).padStart(8, '0'),
          loop, Math.round(loopStart * sampleRate), Math.round(loopEnd * sampleRate), ...mismatch],
        expected: [22050, 2, current.frames, current.checksum, true, current.loopStart, current.loopEnd, -1, -1],
      };
    });
    assert.deepEqual(result.actual, result.expected, id + ' PCM or loop mismatch ' + JSON.stringify(result));
    console.log(id, 'PCM and loop match', result.actual.slice(2, 7));
  }
}

// Exercise the ordinary Play button without enabling repeat or previewing the score.
async function checkDefaultLoop(sounds, press, track) {
  await sounds.getByRole('heading', { name: track.name, exact: true }).waitFor();
  const repeat = sounds.getByRole('button', { name: 'Game loop', exact: true });
  assert.equal(await repeat.getAttribute('aria-pressed'), 'true');
  const caption = sounds.locator('#loopStatus');
  assert.ok(await caption.isVisible());
  const seconds = Math.floor(track.loopStart / 22050);
  assert.equal(await caption.innerText(),
    'Game loop on · from ' + Math.floor(seconds / 60) + ':' + String(seconds % 60).padStart(2, '0'));
  const loaded = sounds.page().waitForResponse(r => new URL(r.url()).pathname.endsWith('/Recordings/' + track.id + '.wavz'));
  await press(sounds.locator('#play'));
  assert.equal(new URL((await loaded).url()).searchParams.get('v'), track.checksum);
  await sounds.waitForFunction(() => source?.buffer && position() > 0);
  assert.deepEqual(await sounds.evaluate(() => [
    source.loop, Math.round(source.loopStart * 22050), Math.round(source.loopEnd * 22050), source.buffer.length,
  ]), [true, track.loopStart, track.loopEnd, track.frames]);
  await sounds.locator('#seek').evaluate((seek, end) => {
    seek.value = end - 0.75;
    seek.dispatchEvent(new Event('input'));
  }, track.loopEnd / 22050);
  await sounds.waitForFunction(start => {
    const at = document.querySelector('#seek').valueAsNumber;
    return source?.loop && at >= start && at < start + 1;
  }, track.loopStart / 22050);
  await press(sounds.locator('#play'));
  console.log(track.name, 'returned to its game cue with default playback');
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
  const dex = page.locator('#pokedex .dex-page');
  const explorer = async () => {
    const element = await page.waitForSelector('iframe[data-section=sounds]:visible');
    assert.equal(await page.locator('iframe').count(), 1);
    const frame = await element.contentFrame();
    await frame.locator('.track').first().waitFor({ state: 'attached' });
    return frame;
  };
  const back = page.frameLocator('iframe[data-section=sounds]').getByRole('button', { name: 'Back to Pokédex' });
  const checkGuide = async (path, selector, value) => {
    await page.waitForURL(url => url.pathname === path);
    await dex.locator('audio[data-preview]').waitFor({ state: 'attached' });
    const input = dex.locator(selector);
    await input.waitFor();
    assert.equal(await page.locator('iframe').count(), 0);
    assert.equal(await input.inputValue(), value);
    if (value) assert.equal(new URL(page.url()).searchParams.get('q'), value);
  };
  // An old bookmark should open the same section as the current link.
  const entryUrl = mobile ? new URL('#pokedex', shell) : new URL('/northstar/#pokedex', base);
  await page.goto(entryUrl.href, { waitUntil: 'commit' });
  await checkGuide('/pokedex/', '#dex-search', '');
  const entry = dex.locator('.main-nav .dex-effects');
  await entry.waitFor();
  assert.ok(!paths.some(path => path.includes('/sounds/')));
  await dex.locator('#dex-search').fill('Taconarch');
  await page.waitForFunction(() => document.querySelector('#pokedex').shadowRoot
    .querySelectorAll('.pokemon-card:not([hidden])').length === 1);
  await press(entry);
  const effects = await explorer();
  assert.equal(page.url(), new URL('/#pokedex/effects', base).href);
  await back.waitFor();
  assert.equal(await effects.locator('[data-tab=effects]').getAttribute('aria-pressed'), 'true');
  const catalog = JSON.parse(await effects.locator('#catalog').textContent());
  const iceOut = catalog.some(t => t.id === 'MUSIC_MN_KEEPSAKES_OPENING');
  const firstLight = catalog.some(t => t.id === 'MUSIC_MN_FRIEND');
  // The Wilds script omits three fairground effects from the older edition.
  assert.equal(await effects.locator('.track').count(), firstLight ? 176 : iceOut ? 152 : 155);
  assert.equal(await effects.locator('#before, #after').count(), 0);
  await press(effects.locator('#loop'));
  await press(effects.locator('#play'));
  await effects.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  await press(back);
  await checkGuide('/pokedex/', '#dex-search', 'Taconarch');

  async function preview(selector, id) {
    const button = dex.locator(selector).first();
    const previous = await dex.locator('audio[data-preview]').evaluate(player => player.currentSrc);
    const response = page.waitForResponse(r => r.url().endsWith('/Recordings/' + id + '.wavz'));
    await press(button);
    assert.ok((await response).ok());
    await page.waitForFunction(src => {
      const player = document.querySelector('#pokedex').shadowRoot.querySelector('audio[data-preview]');
      return player.currentSrc !== src && player.currentTime > 0 && player.readyState >= 2;
    }, previous);
    await dex.locator('[data-effect][aria-pressed=true], [data-cry][aria-pressed=true]').waitFor({ state: 'detached' });
    assert.equal(await dex.locator('.media-status').textContent(), '');
  }

  await press(dex.locator('.pokemon-card:not([hidden]) .card-link'));
  const cry = dex.locator('.entry-hero [data-cry]');
  await cry.waitFor();
  assert.match(new URL(page.url()).pathname, /^\/pokedex\/species\/[^/]+\.html$/);
  const id = await dex.getAttribute('data-species');
  await preview('.entry-hero [data-cry]', 'CRY_' + id);
  await preview('[data-effect=SFX_RAGE]', 'SFX_RAGE');
  await press(dex.locator('.main-nav a[href="/pokedex/moves.html"]'));
  await checkGuide('/pokedex/moves.html', '#move-search', '');
  assert.equal(await dex.locator('.move-sounds').count(), firstLight ? 19 : 18);
  const voice = dex.locator('#disarming_voice .move-sounds');
  assert.equal(await voice.count(), firstLight ? 1 : 0);
  if (firstLight) {
    assert.deepEqual(await voice.locator('[data-effect]').evaluateAll(
      buttons => buttons.map(button => button.dataset.effect)), ['SFX_COMET_PUNCH', 'SFX_SING']);
  }
  await dex.locator('#move-search').fill('Magnetic Rail');
  const card = dex.locator('#magnetic_rail');
  await preview('#magnetic_rail [data-effect=SFX_COMET_PUNCH]', 'SFX_COMET_PUNCH');
  await press(card.locator('.dex-effects'));
  const magnetic = await explorer();
  await back.waitFor();
  assert.equal(await magnetic.inputValue('#search'), 'Magnetic Rail');
  assert.deepEqual(await magnetic.locator('.track').evaluateAll(rows => rows.map(row => row.id)),
    ['row-SFX_COMET_PUNCH', 'row-SFX_RAGE']);
  if (mobile) await press(back);
  else await page.keyboard.press('Escape');
  await checkGuide('/pokedex/moves.html', '#move-search', 'Magnetic Rail');
  await card.waitFor();
  await press(page.locator('nav [data-section=sounds]'));
  const sounds = await explorer();
  await back.waitFor({ state: 'hidden' });

  const headwaters = catalog.find(track => track.id === 'MUSIC_MN_HEADWATERS');
  await checkDefaultLoop(sounds, press, headwaters);
  const repeat = sounds.locator('#loop');
  await press(repeat);
  assert.equal(await sounds.locator('#loopStatus').innerText(), 'Game loop off');
  await press(sounds.getByRole('button', { name: 'Score', exact: true }));
  const score = sounds.locator('#score');
  await press(score.locator('#opening'));
  await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0);
  assert.match(await score.locator('#measure').textContent(), /^Intro 1 /);
  if (mobile) await press(score.getByRole('button', { name: 'Bass' }));
  await press(score.locator('#hearLoop'));
  const { loopStart, loopEnd } = headwaters;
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
    if (overture) {
      const leader = songs.find(track => track.id === 'MUSIC_MN_NO_GROUND_GIVEN');
      await page.goto(new URL('/#sounds/' + leader.id, base).href);
      await checkDefaultLoop(sounds, press, leader);
      if (!mobile) await checkGameMixes(sounds, press);
    }
    const games = songs.filter(t => t.group === 'MN · Minigames & Casino');
    assert.equal(games.length, 30);
    assert.equal(new Set(games.map(t => t.checksum)).size, games.length);
    assert.ok(games.every(t => t.chart && t.loopStart > 0 && t.loopStart < t.loopEnd &&
      t.loopEnd <= t.frames && t.frames - t.loopEnd <= 256));
    const campaignTracks = overture ? 90 : nightfall ? 84 : firstLight ? 83 : 80;
    const extraBattles = ['CAVE', 'FISHING', 'CANOE', 'TREE', 'RYAN', 'ADENA'];
    assert.equal(songs.length - games.length, campaignTracks + extraBattles.length);
    for (const cue of extraBattles) {
      const theme = songs.find(t => t.id === `MUSIC_MN_${cue}_BATTLE`);
      assert.ok(theme?.chart && theme.loopStart > 0 && theme.loopStart < theme.loopEnd, cue);
    }
    await page.goto(new URL('/#sounds/games', base).href);
    await sounds.locator('#row-MUSIC_MN_SLOTS').waitFor({ state: 'attached' });
    await sounds.waitForFunction(() => document.querySelector('#filter').value === 'MN · Minigames & Casino');
    assert.equal(await sounds.locator('.track').count(), games.length);
    assert.ok(songs.every(t => t.id.startsWith('MUSIC_MN_') &&
      (t.chart || (!overture && t.note === ''))));
    for (const [cue, name, loops] of [
      ['KEEPSAKES_OPENING', 'Ice-Out', false],
      ['FIRST_PAGE', 'First Page', true],
      ['PROFESSOR', 'Then It Winked', true],
      ['REED', 'Second Guess', true],
      ['DARE_YOU_TWICE', 'Dare You Twice', true],
      ['RYAN_BATTLE', 'The Last Word', true],
      ['ADENA_BATTLE', 'The Third Tap', true],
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
      await page.goto(new URL('/#sounds/MUSIC_MN_' + cue, base).href);
      await sounds.getByRole('heading', {name, exact: true}).first().waitFor();
      await press(sounds.getByRole('button', { name: 'Score', exact: true }));
      assert.equal(await repeat.getAttribute('aria-pressed'), String(loops), name);
      assert.equal(await score.locator('#hearLoop').isVisible(), loops);
      assert.equal(await score.locator('#refrain').isVisible(), loops);
      await press(score.locator('#opening'));
      await sounds.waitForFunction(() => document.querySelector('#seek').valueAsNumber > 0.12);
      await press(score.locator('#exitScore'));
    }
    console.log(firstLight ? 'First Light openings passed, including Lena, Grand Marais and the Elite Four' :
      'Film, creator, professor, rival, approaches, legendary, credits and healing passed');
  }

  await page.goto(new URL('/pokedex/moves.html', base).href);
  await checkGuide('/pokedex/moves.html', '#move-search', '');
  await dex.locator('#move-search').fill('X-Scissor');
  await press(dex.locator('#x_scissor .dex-effects'));
  const panel = await explorer();
  await back.waitFor();
  if (firstLight) {
    assert.deepEqual(await panel.locator('.track').evaluateAll(rows => rows.map(row => row.id)),
      ['row-SFX_COMET_PUNCH', 'row-SFX_CUT']);
    await press(panel.locator('#row-SFX_CUT'));
  }
  assert.equal(await panel.locator('#name').innerText(), 'Cut');
  await press(panel.locator('#play'));
  await panel.locator('#wave .heard').first().waitFor({ state: 'attached' });
  await press(back);
  await checkGuide('/pokedex/moves.html', '#move-search', 'X-Scissor');
  assert.ok(!paths.some(path => /\.crystalpack$|\.wasm$/.test(path)));
  assert.deepEqual(errors, []);
  console.log((mobile ? 'Touch' : 'Desktop') + ' passed effects, cries, move previews, filter restoration and direct links');
  await context.close();
}

try {
  await check(false);
  await check(true);
} finally {
  await browser.close();
}
