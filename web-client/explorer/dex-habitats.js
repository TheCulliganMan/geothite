import { createGuideImageLoader, guideAsset, guideHref, labelMaps, mapPreviewPeriod } from './guide.js';
import { encounterOdds, habitatQuery, habitatRegions, loadHabitats, methodColor } from './habitats.js';

const periods = { morning: 'Morning', day: 'Day', night: 'Night' };
const seasons = { green: 'Green', snow: 'Snow' };
const percent = new Intl.NumberFormat('en', { style: 'percent', maximumFractionDigits: 1 });
const category = method => ['Local habitat', 'Safari grass'].includes(method) ? 'Grass'
  : method === 'Safari Surf' ? 'Surf' : method;
const sample = cells => cells[Math.floor(cells.length / 2)];
const asset = file => guideAsset('/explorer/' + file);

let guide;
async function readGuide() {
  const response = await fetch(asset('manifest.json'), { cache: 'no-cache' });
  if (!response.ok) throw Error('Missing map manifest');
  const { maps, capture } = await response.json();
  if (!capture.terrainDates?.snow) return null;
  return { maps: labelMaps(maps), capture, index: await loadHabitats(capture) };
}

// One table per actual patch and condition. A land table and a rod table
// on the same route can have different clocks, story gates and winter cells.
export function speciesSites({ maps, index }, species) {
  const sites = new Map();
  for (const map of maps) {
    for (const weather of map.permanentWinter ? ['snow'] : Object.keys(seasons)) {
      const regions = habitatRegions(index, map, { species, weather, time: null, story: null });
      for (const { room, id, label, cells, methods } of regions) {
        for (const method of methods) {
          const { story, condition } = method;
          const key = [map.id, room, id, method.method, condition, story].join('|');
          if (!sites.has(key)) {
            sites.set(key, { map, label, method: method.method, condition, story, slots: [] });
          }
          const mon = method.entries.find(entry => entry.species === species);
          const chance = percent.format(encounterOdds(method, mon).conditional);
          for (const time of method.time ? [method.time] : Object.keys(periods)) {
            sites.get(key).slots.push({ weather, time, chance, cells, mon });
          }
        }
      }
    }
  }
  // Lead with walkable grass and sort routes by their actual numbers.
  return [...sites.values()].sort((a, b) =>
    Number(category(b.method) === 'Grass') - Number(category(a.method) === 'Grass') ||
    (a.map.route || Infinity) - (b.map.route || Infinity) ||
    a.map.name.localeCompare(b.map.name, 'en', { numeric: true }));
}

function query(site, slot, tile) {
  return habitatQuery(site.map.id, tile, {
    time: slot.time, weather: slot.weather, method: site.method, story: site.story,
  });
}

export function habitatLink(site, slot, tile = sample(slot.cells)) {
  return guideHref(site.map.id, {
    ...query(site, slot, tile), time: slot.time === 'night' ? 'night' : 'day',
    habitatMode: 'browse', habitatSpecies: slot.mon.species,
  });
}

function element(tag, text) {
  const node = document.createElement(tag);
  if (text != null) node.textContent = text;
  return node;
}

function siteTitle(site, { x, y }) {
  const details = [site.method];
  if (![site.method, 'Water', 'Grass'].includes(site.label)) details.push(site.label);
  if (!['Ordinary encounters', 'Ordinary fishing'].includes(site.condition)) details.push(site.condition);
  if (site.story !== 'All journeys') details.push(site.story);
  details.push('X ' + x + ' · Y ' + y);
  return details.join(' · ');
}

function timetable(site, slots, times, weathers, controls) {
  const table = element('table');
  table.createCaption().textContent = siteTitle(site, sample(slots[0].cells));
  const header = table.createTHead().insertRow();
  header.append(element('th', 'Season'), ...times.map(time => element('th', periods[time])));
  const body = table.createTBody();
  for (const weather of weathers) {
    const row = body.insertRow();
    const label = element('th', seasons[weather]);
    label.append(element('small', weather === 'snow' ? 'Winter' : 'Spring–fall'));
    row.append(label);
    for (const time of times) {
      const slot = slots.find(s => s.time === time && s.weather === weather);
      const cell = row.insertCell();
      if (!slot) {
        cell.textContent = '—';
        continue;
      }
      const button = element('button', slot.chance);
      button.type = 'button';
      button.setAttribute('aria-pressed', 'false');
      button.setAttribute('aria-label', [siteTitle(site, sample(slot.cells)), seasons[weather], periods[time], slot.chance].join(', '));
      controls.set(button, { site, slot });
      cell.append(button);
    }
  }
  return table;
}

function linkedTile({ site, slot }, params) {
  if (params.get('map') !== site.map.id || params.get('habitatMethod') !== site.method ||
      params.get('weather') !== slot.weather || params.get('habitatTime') !== slot.time ||
      (params.has('condition') && params.get('condition') !== site.condition) ||
      (site.story !== 'All journeys' && site.story !== params.get('habitatStory'))) return;
  const x = Number(params.get('habitatX')), y = Number(params.get('habitatY'));
  return slot.cells.find(cell => cell.x === x && cell.y === y);
}

function drawPatch(canvas, site, cells, tile) {
  // The preview layers share one aspect ratio and object-fit. Keep the
  // highlighted cells in walk tiles, even on tall or staggered routes.
  const { width, height } = site.map;
  const scale = 8;
  canvas.width = width * scale;
  canvas.height = height * scale;
  const ctx = canvas.getContext('2d');
  ctx.scale(scale, scale);
  ctx.fillStyle = methodColor(site.method);
  for (const cell of cells) ctx.fillRect(cell.x, cell.y, 1, 1);
  const radius = Math.max(1, Math.max(width, height) / 40);
  ctx.beginPath();
  ctx.arc(tile.x + .5, tile.y + .5, radius, 0, 2 * Math.PI);
  ctx.lineWidth = radius * .65;
  ctx.strokeStyle = '#071427';
  ctx.stroke();
  ctx.lineWidth = radius * .3;
  ctx.strokeStyle = 'white';
  ctx.stroke();
}

function renderFinder(finder, sites, capture, signal) {
  finder.innerHTML = `
    <div class="habitat-controls">
      <label><span>Location</span><select name="place"></select></label>
      <label>Method<select name="method"><option value="">All methods</option></select></label>
      <label>Season<select name="season"><option value="">Any season</option>
        <option value="green">Green ground</option><option value="snow">Winter snow</option></select></label>
      <label>Time<select name="time"><option value="">Any time</option>
        <option value="morning">Morning</option><option value="day">Day</option><option value="night">Night</option></select></label>
    </div>
    <p class="habitat-empty" role="status" hidden>No locations match these conditions.
      <button type="button">Clear filters</button></p>
    <div class="habitat-results">
      <div class="habitat-preview">
        <a><div class="habitat-art"><img alt=""><canvas aria-hidden="true"></canvas><span></span></div>
          <div class="habitat-open"><strong></strong><span>Open in World Guide →</span></div></a>
        <p role="status"></p>
      </div>
      <div class="habitat-schedules">
        <p>Choose a percentage to see the patch. Odds are per encounter or bite.</p>
        <div class="habitat-tables"></div>
      </div>
    </div>
    <p class="habitat-key"><span>Morning 4–10 am</span> · <span>Day 10 am–6 pm</span> · <span>Night 6 pm–4 am</span><br>
      Follow ground cover during thaws. Snow can freeze lakes. The guide uses sample forecasts.
      Weather and story progress can affect encounters.</p>`;
  const get = selector => finder.querySelector(selector);
  const [place, method, season, period] = finder.querySelectorAll('select');
  const tables = get('.habitat-tables');
  const art = get('.habitat-art');
  const image = get('img');
  const loader = createGuideImageLoader(image);
  signal.addEventListener('abort', loader.cancel, { once: true });
  const overlay = get('canvas');
  const empty = get('.habitat-empty');
  const saved = history.state?.dexFilters;
  for (const name of new Set(sites.map(site => category(site.method)))) {
    method.add(new Option(name, name));
  }
  if (saved) {
    method.value = saved.method;
    season.value = saved.season;
    period.value = saved.period;
  }

  const controls = new Map();
  function select(button, initial = false) {
    const { site, slot } = controls.get(button);
    tables.querySelector('[aria-pressed=true]')?.setAttribute('aria-pressed', 'false');
    button.setAttribute('aria-pressed', 'true');
    const { map } = site;
    const { cells, time, weather, mon } = slot;
    const params = new URLSearchParams(location.search);
    const tile = linkedTile({ site, slot }, params) ?? sample(cells);
    button.closest('table').caption.textContent = siteTitle(site, tile);
    const level = mon.low === mon.high ? mon.low : mon.low + '–' + mon.high;
    get('a').href = habitatLink(site, slot, tile);
    get('.habitat-open strong').textContent = map.name;
    get('.habitat-preview p').textContent = [site.method, seasons[weather], periods[time],
      'Base Lv. ' + level, 'X ' + tile.x + ' · Y ' + tile.y].join(' · ');
    art.style.setProperty('--habitat-color', methodColor(site.method));
    image.alt = map.name + ' with ' + cells.length + ' highlighted ' + site.method + ' tiles for ' + mon.name;
    drawPatch(overlay, site, cells, tile);
    const preview = mapPreviewPeriod(map, time === 'night' ? 'night' : 'day', weather);
    loader.show({
      file: asset(map[preview].file), width: map.width * capture.tilePixels, height: map.height * capture.tilePixels,
      onLoading: () => { art.dataset.state = 'loading'; get('.habitat-art span').textContent = 'Loading map…'; },
      onReady: () => { art.dataset.state = 'ready'; },
      onFailure: () => { art.dataset.state = 'failed'; get('.habitat-art span').textContent = 'Preview unavailable. Open the World Guide →'; },
    });
    if (!initial) {
      const dexFilters = { method: method.value, season: season.value, period: period.value };
      const selected = new URLSearchParams({ ...query(site, slot, tile), condition: site.condition });
      history.replaceState({ ...history.state, dexFilters }, '', '?' + selected + '#locations-title');
    }
  }

  function update(initial = false) {
    const times = period.value ? [period.value] : Object.keys(periods);
    const weathers = season.value ? [season.value] : Object.keys(seasons);
    const maps = new Map();
    for (const site of sites) {
      if (method.value && category(site.method) !== method.value) continue;
      const slots = site.slots.filter(s => times.includes(s.time) && weathers.includes(s.weather));
      if (!slots.length) continue;
      if (!maps.has(site.map.id)) maps.set(site.map.id, []);
      maps.get(site.map.id).push({ site, slots });
    }
    const params = new URLSearchParams(location.search);
    const current = initial ? params.get('map') : place.value;
    place.replaceChildren();
    for (const [id, entries] of maps) place.add(new Option(entries[0].site.map.name, id));
    if (maps.has(current)) place.value = current;
    get('.habitat-controls span').textContent = 'Location (' + maps.size + ')';
    place.disabled = !maps.size;
    empty.hidden = Boolean(maps.size);
    get('.habitat-results').hidden = !maps.size;
    tables.replaceChildren();
    controls.clear();
    if (!maps.size) return;
    for (const { site, slots } of maps.get(place.value)) {
      tables.append(timetable(site, slots, times, weathers, controls));
    }
    const selected = [...controls.keys()].find(button => linkedTile(controls.get(button), params)) ?? get('table button');
    select(selected, initial);
    tables.scrollTop = selected.closest('table').offsetTop;
  }
  tables.onclick = event => { if (controls.has(event.target)) select(event.target); };
  for (const control of [place, method, season, period]) control.onchange = () => update();
  get('.habitat-empty button').onclick = () => {
    method.value = season.value = period.value = '';
    update();
  };
  update(true);
}

function locationHeading(page) {
  let title = page.querySelector('#locations-title');
  if (!title) {
    // Older media exports can predate the AREA list.
    const panel = element('section');
    panel.className = 'locations-panel';
    panel.setAttribute('aria-labelledby', 'locations-title');
    title = element('h2', 'Where to find');
    title.id = 'locations-title';
    panel.append(title);
    page.querySelector('.move-panel').before(panel);
    if (location.hash === '#locations-title') title.scrollIntoView({ block: 'start' });
  }
  if (!page.querySelector('.entry-sections a[href="#locations-title"]')) {
    const link = element('a', 'Locations');
    link.href = '#locations-title';
    page.querySelector('.entry-sections a[href="#moves-title"]')?.before(link);
  }
  return title;
}

export async function mountDexHabitats(root, signal) {
  const page = root.querySelector('.dex-page');
  const name = page.querySelector('.entry-intro h1').textContent.trim();
  const title = locationHeading(page);
  const finder = element('div', 'Loading habitat maps…');
  finder.className = 'dex-habitats';
  title.after(finder);
  try {
    guide ??= readGuide().catch(error => { guide = null; throw error; });
    const data = await guide;
    if (signal.aborted) return;
    if (!data) {
      if (finder.nextElementSibling) finder.remove();
      else finder.textContent = 'This preview has no habitat data.';
      return;
    }
    // The native guide exports the roster name in uppercase as its species key.
    const sites = speciesSites(data, name.toUpperCase());
    if (!sites.length) {
      finder.textContent = 'No wild encounters are mapped for ' + name + '.';
      const previous = page.querySelector('.evolution-step.current')?.previousElementSibling;
      if (previous?.matches('.evolution-step') && !page.querySelector('.location-evolution')) {
        const from = element('a', previous.querySelector('strong').textContent);
        from.href = previous.getAttribute('href') + '#locations-title';
        finder.classList.add('location-evolution');
        finder.append(' See locations for its earlier evolution, ', from, '.');
      }
      return;
    }
    renderFinder(finder, sites, data.capture, signal);
    if (!finder.nextElementSibling) return;
    const notes = element('details');
    notes.className = 'more-locations';
    notes.append(element('summary', 'In-game area list and notes'));
    while (finder.nextSibling) notes.append(finder.nextSibling);
    finder.after(notes);
  } catch (error) {
    if (signal.aborted) return;
    finder.textContent = 'Habitat maps are unavailable.' + (finder.nextElementSibling ? ' See the area list below.' : '');
    console.error(error);
  }
}
