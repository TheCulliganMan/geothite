// The staged module URL carries the same revision as its data and art.
const revision = new URL(import.meta.url).search;
export const guideAsset = file => file + revision;
// Main view and zoomed world atlas must use the same seasonal artwork.
export function mapPreviewPeriod(view, period, weather) {
  return (weather === 'snow' || view?.permanentWinter) && view?.['snow-' + period]?.file
    ? 'snow-' + period : period;
}


// Shared with the static guide builder. The exporter supplies teams and levels.
export function labelMaps(maps) {
  for (const room of maps.filter(m => m.generatedRoom)) {
    room.name = room.name.replace(/^St /,'St. ').replace(/Poke ?center/i,'Pokémon Center').replace(/(\d) F\b/,'$1F');
    if (room.sections.some(s => s.map === 'MnStPaulAnglerHouse')) {
      room.name = 'Canoe Shop';
      room.subtitle = 'St. Paul waterfront · Angler House';
      room.waterfront = true;
    }
  }
  return maps;
}

export function guideHref(map, options = {}) {
  return '/#maps?' + new URLSearchParams({map,...options});
}

export function guideAction(anchor, href, action) {
  anchor.href = href;
  anchor.onclick = event => {
    if (event.button || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    action();
  };
}

const title = value => value.toLowerCase().replace(/(^| )\w/g, c => c.toUpperCase());
const range = (low, high) => 'Lv. ' + low + (low === high ? '' : '–' + high);
const level = team => range(Math.min(...team.members.map(m => m.low)), Math.max(...team.members.map(m => m.high)));
const scales = team => team.members.some(m => m.low !== m.high);
const mode = team => team.kind === 'rematch' ? 'Rematch' : scales(team) ? 'Scaled' : 'Journey';
export const trainerName = p => title(p.class) + ' ' + title(p.name);
const requirement = p => {
  if (p.role === 'practice') return 'Win 2 of 3';
  if (p.role === 'leader') return 'Badge challenge';
  if (p.role === 'story') return 'Story battle';
  if (p.id === 'MN_FRIEND_BLUFF') return 'First Gym test';
  if (p.view === 'fairgrounds') return 'Fair challenge';
  if (p.view === 'minneapolis' || p.view === 'st-paul') return 'Ask first';
  if (p.view.startsWith('route-')) return 'Route trainer';
  return 'Field trainer';
};

// The gauge and the intake both lead back to a gym. Keep the return in
// journey order so chapter selection opens the city where the badge is won.
const shore = ['duluth', 'route-11', 'grand-marais', 'marais-cedar-approach', 'route-12', 'boundary-waters'];
const roundTrip = stops => [...stops, ...stops.slice(0, -1).reverse()];
export const legs = [
  ['winona', 'route-1', 'rochester'],
  ['rochester', 'route-2', 'mankato'],
  ['mankato', 'route-3', 'minneapolis'],
  ['minneapolis', 'route-4', 'st-paul'],
  ['st-paul', 'route-4', 'minneapolis', 'route-5', 'st-cloud'],
  ['st-cloud', 'route-6', 'brainerd'],
  ['brainerd', 'route-7', 'leech-lake', 'route-8', ...roundTrip(['bemidji', 'route-14', 'lake-itasca'])],
  ['bemidji', 'route-9', 'grand-rapids', 'route-10', ...roundTrip(shore)],
  [...shore, 'route-13', 'ely'],
];

export const itascaGate = 'room-mnitascagatehouse';

// Insert native out-and-back trips on the first pass through each stop.
// The League journey shares the North Shore roads after the rescue.
export function chapterRoute(index, progression) {
  const path = [...(legs[index] ?? [])];
  for (const trip of [progression?.tamarack, progression?.ship, progression?.radio, progression?.basin]) {
    if (trip?.chapter !== index + 1) continue;
    const at = path.indexOf(trip.stops[0]);
    if (at < 0 || trip.stops[0] !== trip.stops.at(-1))
      throw new Error('Disconnected chapter trip at ' + trip.stops[0]);
    path.splice(at, 1, ...trip.stops);
  }
  return path;
}

// Keep the narrative milestones separate from reachable side rooms: the
// presence of a connection does not imply its warp is currently unlocked.
export function journeyGroups(maps, atlas) {
  const byId = new Map(maps.map(m => [m.id, m]));
  const groups = legs.map((route, i) => ({
    label: i < 8 ? 'Badge ' + (i + 1) + ' · ' + (byId.get(route.at(-1))?.name || route.at(-1))
      : 'League · North Shore',
    destination: route.at(-1),
    ids: [...new Set(chapterRoute(i, atlas?.progression).filter(id => byId.has(id)))]
  }));
  const radio = atlas?.progression?.radio;
  if (radio) {
    // Keep the first Union Depot visit with St. Paul and put the rooms
    // below the station with the later visit that opens them.
    groups[3].ids.push(radio.depot);
    const chapter = groups[radio.chapter - 1];
    chapter.label = 'Badge ' + radio.chapter + ' · ' + byId.get(radio.city).name + ' return → ' + byId.get(chapter.destination).name;
  }
  const assigned = new Map();
  groups.forEach((group, i) => group.ids.forEach(id => {
    if (!assigned.has(id)) assigned.set(id, i);
  }));
  // Branches follow the badge chapters in the directory, independent of access.
  for (const route of maps.filter(m => m.route && !assigned.has(m.id)).sort((a,b) => a.route-b.route)) {
    const ids = [route.id];
    // Keep the lake on the Bemidji side of the itinerary even though the
    // gatehouse makes it one room farther from Route 14 than from Route 19.
    if (route.route === 14 && route.exits?.some(e => e.to === itascaGate) &&
        byId.get(itascaGate)?.exits.some(e => e.to === 'lake-itasca') && byId.has('lake-itasca')) {
      ids.push(itascaGate, 'lake-itasca');
    }
    for (const id of ids) assigned.set(id, groups.length);
    const optional = atlas?.panels.find(p=>p.id===route.id)?.category === 'optional';
    groups.push({label:'Branch · ' + route.name, ids, optional});
  }
  // A return trip to an early route shouldn't reveal its postgame destinations
  // alongside that route's first badge itinerary.
  const postgame = maps.filter(m => m.postgame && !assigned.has(m.id)).map(m => m.id);
  if (postgame.length) {
    for (const id of postgame) assigned.set(id, groups.length);
    groups.push({label:'After the League', ids:postgame, optional:true});
  }
  // Walk the actual bidirectional location graph to group every interior,
  // side trail and gate with a nearby named stop. Stable order resolves ties.
  const adjacency = new Map(maps.map(m => [m.id, new Set()]));
  for (const map of maps) for (const exit of map.exits || []) {
    if (!adjacency.has(exit.to)) continue;
    adjacency.get(map.id).add(exit.to);
    adjacency.get(exit.to).add(map.id);
  }
  const queue = [...assigned.keys()];
  for (let i = 0; i < queue.length; i++) {
    const parent = queue[i];
    for (const to of adjacency.get(parent)) {
      if (assigned.has(to)) continue;
      const group = assigned.get(parent);
      assigned.set(to, group);
      groups[group].ids.push(to);
      queue.push(to);
    }
  }
  // The Cedar crossing is used on the badge trip and again on the way to
  // Ely. Keep its two linked stops visible in both chapters.
  for (const group of groups) {
    if (!group.ids.includes('marais-cedar-approach')) continue;
    for (const id of ['room-mngrandmaraisshoregate', 'devils-kettle']) {
      if (adjacency.get('marais-cedar-approach')?.has(id) && !group.ids.includes(id))
        group.ids.push(id);
    }
  }
  const other = maps.filter(m => !assigned.has(m.id)).map(m => m.id);
  if (other.length) groups.push({label:'Other locations', ids:other});
  return groups.filter(g => g.ids.length);
}

export function journeyOrder(maps, atlas) {
  return [...new Set(journeyGroups(maps, atlas).flatMap(g => g.ids))];
}

export function trainerGuide(index, element) {
  const posts = new Map(index.posts.map(p => [p.section + ':' + p.object, p]));
  const rows = [index.portraits.length, Object.keys(index.dex).length].map(n => Math.ceil(n / index.columns));
  function sprite(cell, partner = false) {
    if (cell < 0) return null;
    const frame = element('span', 'portrait');
    frame.setAttribute('aria-hidden', 'true');
    // The browser loads one sheet when its first visible frame is created.
    // An oversized lazy <img> can be culled inside a clipped mobile marker.
    const x = cell % index.columns, y = Math.floor(cell / index.columns);
    const height = rows[Number(partner)];
    frame.style.backgroundImage = 'url(' + guideAsset(partner ? 'trainer-teams.png' : 'trainer-portraits.png') + ')';
    frame.style.backgroundSize = index.columns * 100 + '% auto';
    frame.style.backgroundPosition = (x * 100 / (index.columns - 1)) + '% ' + (y * 100 / Math.max(1, height - 1)) + '%';
    return frame;
  }

  function details(p, body, summarize) {
    const choice = element('select', '');
    choice.setAttribute('aria-label', 'Battle or starter variant');
    const party = element('div', 'party');
    const labels = { first: 'First battle', workshop: 'First battle · Workshop', rematch: 'Leader rematch' };
    p.teams.forEach((t, i) => choice.add(new Option(labels[t.kind] || 'Josie’s starter · ' + title(t.kind), i)));
    function fill() {
      const team = p.teams[choice.selectedIndex];
      summarize(team);
      party.replaceChildren();
      if (p.role !== 'leader') {
        party.append(element('h3', '', 'First battle · ' + mode(team) + ' levels'));
      }
      for (const mon of team.members) {
        const species = index.dex[mon.species];
        const row = element('a', 'member');
        row.href = '/pokedex/species/' + species.name.toLowerCase() + '.html';
        row.target = '_self';
        const info = element('span', '', species.name);
        const types = element('span', 'types');
        for (const type of species.types) types.append(element('small', type, title(type.replace('_TYPE', ''))));
        info.append(types);
        row.append(sprite(species.cell, true), info, element('small', 'level', range(mon.low, mon.high)));
        party.append(row);
      }
      if (scales(team)) {
        party.append(element('p', '', 'Levels scale with your strongest party member within the range shown.'));
      }
      if (p.role === 'friend') {
        party.append(element('p', '', 'Example lineup. Josie keeps her starter and can adapt to your party.'));
      }
    }
    choice.onchange = fill;
    fill();
    if (p.teams.length > 1) body.append(choice);
    body.append(party);
    if (!p.field) return;
    const phone = element('details', 'phone');
    phone.append(element('summary', '', 'Rematch · Field Line'));
    const first = p.field[0];
    phone.append(element('p', '', 'After beating this trainer, win ' + first.wins +
      ' more battles and book by phone.' + (first.pair ? ' Bring two partners.' : '') +
      ' The ace scales with your party and badges. Partners can evolve.'));
    phone.append(element('h3', '', 'Rematch ace by badge count'));
    for (const t of p.field) {
      const row = element('div', '', t.badges === 9 ? 'Hall of Fame' : t.badges + (t.badges < 8 ? '–' + (t.badges + 1) : '') + ' badges');
      row.append(element('span', 'level', range(t.low, t.high)));
      phone.append(row);
    }
    body.append(phone);
  }

  function showCard(p, card) {
    const summary = element('p', 'battle-summary');
    function summarize(team) {
      const goal = team.kind === 'rematch' ? 'Optional' : requirement(p);
      summary.textContent = goal + (p.double ? ' · Double' : '') + ' · ' + mode(team) + ' ' + level(team);
    }
    summarize(p.teams[0]);
    const button = element('button', 'reveal', 'Show team');
    const team = element('div', 'team');
    team.hidden = true;
    button.setAttribute('aria-expanded', 'false');
    button.onclick = () => {
      if (!team.children.length) details(p, team, summarize);
      team.hidden = !team.hidden;
      if (team.hidden) {
        team.replaceChildren();
        summarize(p.teams[0]);
      }
      button.setAttribute('aria-expanded', String(!team.hidden));
      button.textContent = team.hidden ? 'Show team' : 'Hide team';
      if (!team.hidden) team.querySelector('.member')?.scrollIntoView({block:'nearest'});
    };
    card.append(summary, button, team);
  }
  return {
    showCard,
    portrait: p => sprite(index.portraits.indexOf(p.portrait)),
    talking(p) {
      const cell=index.portraits.indexOf(p.portrait), rect=index.talkingPortraits?.[p.portrait];
      if(cell<0||!rect) return null;
      const [x,y,w,h]=rect, scale=56/w;
      const frame=element('span','portrait talking-pose');
      frame.style.width=w*scale+'px';frame.style.height=h*scale+'px';
      frame.style.backgroundImage='url('+guideAsset('trainer-portraits.png')+')';
      frame.style.backgroundSize=index.columns*56*scale+'px auto';
      frame.style.backgroundPosition=-((cell%index.columns)*56+x)*scale+'px '+-((Math.floor(cell/index.columns))*56+y)*scale+'px';
      frame.setAttribute('role','img');frame.setAttribute('aria-label','Native conversation portrait of '+p.name);
      return frame;
    },
    forActor(room, actor) {
      return posts.get(room + ':' + actor.script) ?? posts.get(room + ':' + actor.label);
    },
    byId: id => index.posts.find(p => p.id === id),
  };
}
// One image request owns the load, dimension check and retry for the current
// Guide view. Cached, obsolete and slow image events cannot reveal another
// map's pixels. Retry once with a fresh URL before offering recovery controls.
export function createGuideImageLoader(image, {
  base = globalThis.location?.href, wait = 18000, now = Date.now,
  setTimer = setTimeout, clearTimer = clearTimeout,
} = {}) {
  let request, timer, serial = 0, good;
  const absolute = file => new URL(file, base).href;
  const source = () => image.currentSrc || image.src;
  const matches = url => source() === absolute(url) && image.src === absolute(url);
  const valid = state => image.complete && image.naturalWidth === state.width && image.naturalHeight === state.height;
  const stop = () => {
    clearTimer(timer);
    image.onload = image.onerror = null;
  };
  const cancel = () => {
    stop();
    request = undefined;
  };
  function fail(state, reason) {
    if (request !== state || state.done) return;
    stop();
    if (!state.retried) {
      state.retried = true;
      state.onRetry?.();
      if (request === state && !state.done) attempt(state, true);
    } else {
      state.done = true;
      state.onFailure?.(reason);
    }
  }
  function attempt(state, fresh) {
    const url = fresh ? state.file + (state.file.includes('?') ? '&' : '?') + 'guideRetry=' + now() + '-' + ++serial : state.file;
    state.url = url;
    const accept = () => {
      if (request !== state || state.done || state.url !== url || !matches(url) || !image.complete) return;
      if (!valid(state)) return fail(state, 'dimensions');
      stop();
      state.done = true;
      good = {file: state.file, url, width: state.width, height: state.height};
      state.onReady?.();
    };
    image.onload = accept;
    image.onerror = () => {
      // A late event for a superseded src should not start a retry. An
      // unsuccessful network load can have an empty currentSrc.
      if (request === state && !state.done && state.url === url &&
          image.src === absolute(url) && image.complete && !image.naturalWidth)
        fail(state, 'unavailable');
    };
    timer = setTimer(() => {if (state.url === url) fail(state, 'timeout');}, wait);
    if (image.src !== absolute(url)) image.src = url;
    else if (image.complete) image.naturalWidth ? accept() : fail(state, 'unavailable');
  }
  return {
    show({file, width, height, force = false, onLoading, onRetry, onReady, onFailure}) {
      const callbacks = {onLoading, onRetry, onReady, onFailure};
      if (!force && request && !request.done && request.file === file && request.width === width && request.height === height) {
        Object.assign(request, callbacks);
        (request.retried ? onRetry : onLoading)?.();
        return;
      }
      cancel();
      if (!force && good?.file === file && good.width === width && good.height === height && matches(good.url) && valid({width,height})) {
        onReady?.();
        return;
      }
      const state = request = {file, width, height, ...callbacks, retried: false, done: false};
      onLoading?.();
      attempt(state, force);
    },
    cancel,
  };
}
