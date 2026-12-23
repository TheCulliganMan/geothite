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
const get = id => document.getElementById(id);
const title = value => value.toLowerCase().replace(/(^| )\w/g, c => c.toUpperCase());
const range = (low, high) => 'Lv. ' + low + (low === high ? '' : '–' + high);
const level = team => range(Math.min(...team.members.map(m => m.low)), Math.max(...team.members.map(m => m.high)));
const scales = team => team.members.some(m => m.low !== m.high);
const mode = team => team.kind === 'rematch' ? 'Rematch' : scales(team) ? 'Scaled' : 'Journey';
const name = p => title(p.class) + ' ' + title(p.name);
const later = p => p.teams[0].members.some(m => m.high >= 30)
  || (p.role === 'friend' && !['route-1', 'route-2'].includes(p.view));
const requirement = p => {
  if (p.role === 'practice') return 'Win 2 of 3';
  if (p.role === 'leader') return 'Badge challenge';
  if (p.id === 'MN_FRIEND_BLUFF') return 'First Gym test';
  if (p.view === 'fairgrounds') return 'Fair challenge';
  if (p.view === 'minneapolis' || p.view === 'st-paul') return 'Ask first';
  if (p.view.startsWith('route-')) return 'Route trainer';
  return 'Field trainer';
};

// Gate 5 joins the Fair plaza. Take its East Gate for Route 5.
export const legs = [
  ['winona', 'route-1', 'rochester'],
  ['rochester', 'route-2', 'mankato'],
  ['mankato', 'route-3', 'minneapolis'],
  ['minneapolis', 'route-4', 'st-paul'],
  ['st-paul', 'fairgrounds', 'route-5', 'st-cloud'],
  ['st-cloud', 'route-6', 'brainerd'],
  ['brainerd', 'route-7', 'leech-lake', 'route-8', 'bemidji'],
  ['bemidji', 'route-9', 'grand-rapids', 'route-10', 'duluth'],
  ['duluth', 'route-11', 'grand-marais', 'marais-cedar-approach', 'route-12', 'boundary-waters', 'route-13', 'ely'],
];

// Keep the narrative milestones separate from reachable side rooms: the
// presence of a connection does not imply its warp is currently unlocked.
export function journeyGroups(maps) {
  const byId = new Map(maps.map(m => [m.id, m]));
  const groups = legs.map((route, i) => ({
    label: i < 8 ? 'Badge ' + (i + 1) + ' · ' + (byId.get(route.at(-1))?.name || route.at(-1))
      : 'League · North Shore',
    ids: route.filter(id => byId.has(id))
  }));
  const assigned = new Map();
  groups.forEach((group, i) => group.ids.forEach(id => {
    if (!assigned.has(id)) assigned.set(id, i);
  }));
  // Optional numbered routes have their own chapters, after the League.
  for (const route of maps.filter(m => m.route && !assigned.has(m.id)).sort((a,b) => a.route-b.route)) {
    assigned.set(route.id, groups.length);
    groups.push({label: 'Optional · ' + route.name, ids:[route.id], optional:true});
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
  const other = maps.filter(m => !assigned.has(m.id)).map(m => m.id);
  if (other.length) groups.push({label:'Other locations', ids:other});
  return groups.filter(g => g.ids.length);
}

export function journeyOrder(maps) {
  return [...new Set(journeyGroups(maps).flatMap(g => g.ids))];
}

export function trainerGuide(index, maps, change, element, zoomTo) {
  const byMap = new Map(maps.map(m => [m.id, m]));
  const query = get('trainer-search');
  const spoilers = get('spoilers');
  const card = get('trainer-card');
  const list = get('opponents');
  const pins = get('pins');
  const posts = index.posts;
  const counts = new Map();
  const numbers = new Map();
  for (const p of posts) {
    const number = (counts.get(p.view) || 0) + 1;
    counts.set(p.view, number);
    numbers.set(p.id, number);
  }
  function number(p) {
    const tag = element('span', 'post-number ' + (p.double ? 'pair' : p.role), String(numbers.get(p.id)));
    tag.setAttribute('aria-hidden', 'true');
    return tag;
  }
  const rows = [index.portraits.length, Object.keys(index.dex).length].map(n => Math.ceil(n / index.columns));
  let view, selected, scale;
  const markers = [];
  card.tabIndex = -1;
  function sprite(cell, partner = false) {
    const frame = element('span', 'portrait');
    frame.setAttribute('aria-hidden', 'true');
    // The browser loads one sheet when its first visible frame is created.
    // An oversized lazy <img> can be culled inside a clipped mobile marker.
    const x = cell % index.columns, y = Math.floor(cell / index.columns);
    const height = rows[Number(partner)];
    frame.style.backgroundImage = partner ? 'url(trainer-teams.png)' : 'url(trainer-portraits.png)';
    frame.style.backgroundSize = index.columns * 100 + '% auto';
    frame.style.backgroundPosition = (x * 100 / (index.columns - 1)) + '% ' + (y * 100 / Math.max(1, height - 1)) + '%';
    return frame;
  }

  // Collapse only posts that would cover each other at this camera scale.
  // Keep the individual rows available to touch and keyboard users.
  function layout(unit) {
    if (scale === unit) return;
    scale = unit;
    const anchors = [];
    const gap = pins.classList.contains('overview') ? 23 : 38;
    for (const marker of markers) {
      const { p, pin } = marker;
      const near = p.id !== selected && anchors.find(a =>
        a.p.id !== selected && Math.hypot(p.x - a.p.x, p.y - a.p.y) * unit < gap);
      pin.hidden = Boolean(near);
      if (near) {
        near.count++;
      } else {
        marker.count = 1;
        anchors.push(marker);
      }
    }
    for (const { pin, p, count, select, tag } of anchors) {
      const grouped = count > 1;
      pin.classList.toggle('grouped', grouped);
      const label = grouped ? 'Zoom to ' + count + ' trainers' : name(p);
      pin.setAttribute('aria-label', label);
      pin.lastElementChild.textContent = label;
      tag.textContent = grouped ? '×' + count : numbers.get(p.id);
      pin.onclick = grouped ? () => zoomTo(p.x + .5, p.y + .5) : select;
    }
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

  function showCard(p) {
    card.replaceChildren();
    card.hidden = !p;
    if (!p) return;
    const heading = element('div', 'identity');
    const back = element('button', '', '×');
    back.setAttribute('aria-label', 'Back to trainers');
    back.onclick = () => change(true);
    const label = element('div', '', name(p));
    const summary = element('small', '');
    function summarize(team) {
      const goal = team.kind === 'rematch' ? 'Optional' : requirement(p);
      summary.textContent = goal + (p.double ? ' · Double' : '') + ' · ' + mode(team) + ' ' + level(team);
    }
    summarize(p.teams[0]);
    label.append(summary);
    heading.append(sprite(index.portraits.indexOf(p.portrait)), label, back);
    const direction = p.direction === 'PATROL' ? 'Patrol start' : p.direction === 'MOVING' ?
      'Starting square' : 'Faces ' + p.direction.toLowerCase();
    const location = element('details', 'location');
    const where = p.role === 'leader' && !view.generatedRoom ? 'Gym door at ' + p.x + ', ' + p.y + ' · Inside at ' + p.local.join(', ') :
      'Map position ' + p.x + ', ' + p.y;
    location.append(element('summary', '', 'Location details'), element('p', '', where),
      element('p', '', direction + (p.range ? ' · Sight range ' + p.range + (p.range === 1 ? ' tile' : ' tiles') : '')));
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
      if (!team.hidden && matchMedia('(max-width: 580px)').matches && card.getBoundingClientRect().bottom > innerHeight) {
        const start = team.getBoundingClientRect().bottom - get('itinerary').getBoundingClientRect().top;
        if (start <= innerHeight) get('itinerary').scrollIntoView({ block: 'start' });
        else card.scrollIntoView({ block: 'nearest' });
      }
    };
    card.append(heading, button, team, location);
  }

  function render() {
    const search = query.value.trim().toLowerCase().replaceAll('.', '');
    const visible = posts.filter(p => spoilers.checked || !later(p));
    const local = visible.filter(p => p.view === view.id);
    const route = /^(?:route\s*)?(\d+)$/.exec(search);
    const matches = search ? visible.filter(p => route ? byMap.get(p.view).route === Number(route[1])
      : [name(p), byMap.get(p.view).name, p.id, requirement(p)]
        .join(' ').toLowerCase().replaceAll('.', '').includes(search)) : local;
    const active = local.find(p => p.id === selected);
    const locked = posts.some(p => p.view === view.id && later(p)) && !spoilers.checked;
    const hint = get('requirements');
    hint.textContent = locked ? 'Show later battles to see hidden trainers here.' : view.id === 'route-1' ?
      'Win any two practice battles, then meet Josie at the bluff for the first Gym.' :
      view.id === 'route-11' ? 'The west turn onto Ely Shore Pass skips Grand Marais and Routes 12 and 13.' :
      view.id === 'st-paul' ? 'Gate 5 leads straight to the Fair. You can also return through Rose Walk and Minneapolis.' : '';
    if (!search && selected && !active && !locked) hint.textContent = 'This trainer is unavailable here.';
    get('results').textContent = (search ? 'All maps' : 'On this map') + ' · ' + matches.length +
      (locked && !search ? ' visible' : '');
    list.replaceChildren();
    pins.replaceChildren();
    markers.length = 0;
    if (!matches.length && !locked) list.append(element('p', '', search ? 'No visible matches. Try another name or show later battles.' : 'No trainer posts on this map.'));
    for (const p of matches) {
      const select = () => change(true, p.view, p.id);
      const row = element('a', 'opponent');
      const text = element('span', '', name(p));
      text.append(element('small', '', (search ? byMap.get(p.view).name + ' · ' : '') + requirement(p) +
        (p.double ? ' · Double' : '') + (scales(p.teams[0]) ? ' · Scaled' : '')));
      row.append(number(p), sprite(index.portraits.indexOf(p.portrait)), text, element('small', 'level', level(p.teams[0])));
      guideAction(row, guideHref(p.view, {guide:'trainers',trainer:p.id}), select);
      if (active === p) row.setAttribute('aria-current', 'true');
      list.append(row);
      if (p.view !== view.id) continue;
      const pin = element('button', 'pin coach' + (active === p ? ' active' : ''));
      pin.style.left = (p.x + .5) / view.width * 100 + '%';
      pin.style.top = (p.y + .5) / view.height * 100 + '%';
      pin.tabIndex = -1;
      const tag = number(p);
      pin.append(tag, sprite(index.portraits.indexOf(p.portrait)), element('span', 'caption', name(p)));
      markers.push({ p, pin, tag, select });
      pins.append(pin);
    }
    const current = scale;
    scale = null;
    if (current) layout(current);
    if (!hint.textContent && local.length > 12) hint.textContent = 'Tap a × marker to zoom in on nearby trainers.';
    showCard(active);
    return active;
  }
  query.oninput = render;
  query.onkeydown = e => {
    if (e.key === 'Enter') list.querySelector('a')?.click();
  };
  spoilers.onchange = () => {
    const post = render();
    if (post) change(true, view.id, post.id);
  };
  return {
    layout,
    forActor(room, actor) {
      return posts.find(p => p.section === room && (p.object === actor.label || p.object === actor.script));
    },
    showTrainer(post) { change(true, post.view, post.id); },
    badgeFor(id) {
      const i = legs.findIndex(route => route.includes(id));
      return i >= 0 ? i + 1 : null;
    },
    open(map, enabled, id, preferred) {
      view = map;
      selected = id;
      get('count').textContent = counts.get(view.id) || 0;
      if (!enabled) return;
      get('finder').hidden = false;
      query.value = '';
      return render();
    },
  };
}
