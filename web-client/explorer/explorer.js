import { guideAsset, labelMaps, trainerGuide, journeyOrder, journeyGroups, createGuideImageLoader, mapPreviewPeriod } from './guide.js';
import { loadAtlas, loadGallery, northShore, displayAtlas } from './atlas.js';
import { checkedOverview, overviewRow } from './overview3d.js';
import { loadWorldAudit } from './world-audit.js';
import { createHabitats, habitatViewKeys } from './habitats.js';

const embedded = window.parent !== window && new URLSearchParams(location.search).get('embedded') === '1';
if (embedded) document.documentElement.dataset.embedded = '';
else if (window.parent === window) {
  const query = new URLSearchParams(location.search);
  const params = new URLSearchParams();
  for (const key of ['map','region','chapter','guide','trainer','audit','time','actors','pins','x','y','z','place','weather','render','habitatX','habitatY',...habitatViewKeys]) {
    if (query.has(key)) params.set(key,query.get(key));
  }
  for (const [key,value] of new URLSearchParams(location.hash.slice(1).replaceAll('&amp;', '&'))) params.set(key,value);
  location.replace('/#maps' + (params.size ? '?' + params : ''));
}

// The outer document owns the history entry. Never create a second iframe
// entry or queue a delayed camera update across a Back/Forward traversal.
const host = embedded && window.frameElement;
const currentRoute = () => host?.dataset.route ?? location.hash.slice(1);
function updateHistory(hash, push = false) {
  if (!host) {
    history[push ? 'pushState' : 'replaceState'](null, '', hash);
    return;
  }
  if (!host.hidden) host.dispatchEvent(new CustomEvent('northstar-route', {
    detail: {hash:hash.slice(1),push},
  }));
}
function shareUrl() {
  return embedded ? new URL('/#maps?' + currentRoute(), location.origin).href : location.href;
}

const byId = id => document.getElementById(id);
const stage = byId('stage');
const scene = byId('scene');
const pins = byId('pins');
const art = byId('art');
const message = byId('message');
const chapter = byId('leg');
const stops = byId('stops');
const directory = byId('directory');
const arrows = { north: '↑', west: '←', east: '→', south: '↓', gate: '↗', path: '↗' };
const clamp = (x, min, max) => Math.max(min, Math.min(max, x));
const touches = new Map();
let maps, chapters, ordered, tile, map, period, fit, zoom, x, y, active, saveTimer, noticeTimer;
let fitting = true;
let markers = true;
let guide, worldAudit, selection, people = true;
const trail = [];
let atlas, shore, gallery, drawAtlas, labels = true;
let weather = "green", weatherAvailable = false, habitats, habitat;
let capture, viewRequest = 0, nativeOverviews = null, mapRender = '2d';
const layer = byId('actor-layer');
const targets = byId('targets');
const terrainLoader = createGuideImageLoader(art);
const actorLoader = createGuideImageLoader(layer);

function link(id, view = false) {
  const params = new URLSearchParams({ map: id });
  if (view && id==='atlas' && map.region) params.set('region',map.region);
  if (chapter.value && chapters?.[Number(chapter.value)]?.ids.includes(id)) params.set('chapter', chapter.value);
  if (!people) params.set('actors','off');
  if (view && selection) {
    params.set('guide','audit');
    params.set('audit',selection);
    const trainer = worldAudit?.trainer(selection);
    if (trainer) params.set('trainer', trainer.id);
  }
  if (period === 'night') params.set('time', period);
  if (weatherAvailable) params.set('weather', weather);
  if (mapRender === '3d' && nativeOverviews) params.set('render','3d');
  if (view && id===map.id && !selection) {
    if(habitat){params.set('habitatX',habitat.x); params.set('habitatY',habitat.y);}
    habitats?.writeView(params,period);
  }
  if (id === 'atlas' || id === 'all' ? !labels : !markers) params.set('pins', 'off');
  if (view && !fitting) {
    params.set('x', x.toFixed(3));
    params.set('y', y.toFixed(3));
    params.set('z', zoom.toFixed(4));
    if (active) params.set('place', active);
  }
  return '#' + params;
}

function saveView() {
  clearTimeout(saveTimer);
  if (!map) return;
  updateHistory(link(map.id, true));
}

function updateLinks() {
  for (const a of document.querySelectorAll('a[data-map]')) {
    const hash = new URLSearchParams(link(a.dataset.map).slice(1));
    if (a.dataset.region) hash.set('region',a.dataset.region);
    if (a.dataset.chapter) hash.set('chapter', a.dataset.chapter);
    if (a.dataset.x && a.dataset.y) { hash.set('x', a.dataset.x); hash.set('y', a.dataset.y); hash.set('z', '1.5'); }
    a.href = '/#maps?' + hash;
    if (a.dataset.map === map?.id && a.dataset.region === map?.region) a.setAttribute('aria-current', 'page');
    else a.removeAttribute('aria-current');
  }
}

function imagePeriod(view) {
  return mapPreviewPeriod(view, period, weather);
}

function terrainFile(view) {
  const p = imagePeriod(view);
  const row=overviewRow(view,p,nativeOverviews,mapRender);
  if(!row) throw Error('The requested native overhead is unavailable for this map and time');
  return guideAsset(row.file);
}

function showHabitat(hx,hy,focus=false) {
  if (!habitats || !map || map.panels || hx<0 || hy<0 || hx>=map.width || hy>=map.height) return;
  habitat={x:hx,y:hy};
  if (selection) {
    const params=new URLSearchParams(link(map.id,true).slice(1));
    for (const key of ['trainer','guide','audit']) params.delete(key);
    params.set('habitatX',hx);params.set('habitatY',hy);
    habitats.writeView(params,period);
    updateHistory('#'+params,true);
    openView();return;
  }
  if (focus) {
    fitting=false;zoom=Math.max(zoom,1.5);
    // Center only directory choices; a direct map tap must not shift the map.
    x=hx+.5;y=hy+.5;draw();
  }
  habitats.open(map,hx,hy,weather,period);
  saveView();
}

function mapMessage(text, actions = []) {
  message.replaceChildren(element('span', '', text));
  if (actions.length) {
    const controls = element('span', 'map-recovery');
    for (const [name, action] of actions) {
      const button = element('button','',name);
      button.type = 'button';
      button.onclick = action;
      controls.append(button);
    }
    message.append(controls);
  }
  message.hidden = false;
  scene.hidden = true;
}

function refreshGuide() {
  // Reload only the Guide iframe. The outer shell may own a running game;
  // refreshing it would discard the player's session.
  const url = new URL(location.href);
  url.searchParams.set('guideRefresh', Date.now());
  location.replace(url.href);
}

async function recoverChangedRelease(token, view, file) {
  // Old tabs can retain a manifest across an atomic server release. If a
  // hash-addressed file no longer exists, query fresh metadata once and
  // refresh the embedded Guide (not the game) only when its release changed.
  if (new URLSearchParams(location.search).has('guideRefresh')) return;
  try {
    const url = new URL(guideAsset('manifest.json'), location.href);
    url.searchParams.set('guideRefresh', Date.now());
    const response = await fetch(url,{cache:'no-store'});
    if (!response.ok) return;
    const data = await response.json();
    if (token !== viewRequest || map !== view || !scene.hidden || message.hidden) return;
    const entry = data.maps?.find(m => m.id === view.id);
    if (!entry || !data.capture) return;
    const next = entry[mapPreviewPeriod(entry,period,weather)]?.file;
    if (next && ((mapRender === "2d" && guideAsset(next) !== file) || data.capture.source !== capture.source ||
        data.capture.hostedVersion !== capture.hostedVersion || data.capture.packSha256 !== capture.packSha256))
      refreshGuide();
  } catch {
    // A persistently offline browser still has the explicit recovery buttons.
  }
}

function showImage(force = false) {
  const file = terrainFile(map);
  const name = map.name, view = map, token = ++viewRequest;
  byId('day').setAttribute('aria-pressed', period === 'day');
  byId('night').setAttribute('aria-pressed', period === 'night');
  byId('download').href = file;
  art.classList.toggle('native-overview',mapRender==='3d');
  art.alt = name + (mapRender==='3d'?' · native 3D overhead':'') + (map.snowPreview ? ' · '+weather+' cover' : '') + ' · full ' + period + ' map, north up';
  terrainLoader.show({file,width:map.width*tile,height:map.height*tile,force,
    onLoading: () => mapMessage('Loading ' + name + '…'),
    onRetry: () => mapMessage('Refreshing ' + name + ' map…'),
    onReady: () => {scene.hidden = false;message.hidden = true;},
    onFailure: reason => {
      mapMessage(reason === 'dimensions'
        ? name + ' map does not match this release.' : name + ' map could not be loaded.', [
          ['Retry map', () => {showImage(true);displayActors(true);}],
          ['Reload guide', refreshGuide],
        ]);
      recoverChangedRelease(token,view,file);
    },
  });
}

function draw() {
  const w = stage.clientWidth, h = stage.clientHeight;
  if (w < 1 || h < 1 || !map) return;
  const pad = w < 600 ? 15 : 24;
  const fitZoom = bounds => clamp(Math.min((w-pad*2)/(bounds.width*tile), (h-pad*2)/(bounds.height*tile)), .001, 4);
  fit = fitZoom(map);
  if (fitting) {
    const bounds = map.bounds ?? map;
    zoom = fitZoom(bounds);
    x = (bounds.x ?? 0) + bounds.width/2;
    y = (bounds.y ?? 0) + bounds.height/2;
  } else zoom = clamp(zoom, fit, 8);
  pins.classList.toggle('overview', fitting || zoom < .7);
  const unit = zoom * tile;
  const bound = (extent, screen, center, focus) => {
    const margin = clamp((screen / 2 - pad) / unit, 0, extent / 2);
    return clamp(center, Math.min(margin,focus), Math.max(extent-margin,focus));
  };
  const frame = map.bounds ?? map;
  x = bound(map.width, w, x, (frame.x ?? 0)+frame.width/2);
  y = bound(map.height, h, y, (frame.y ?? 0)+frame.height/2);
  scene.style.width = map.width * unit + 'px';
  scene.style.height = map.height * unit + 'px';
  scene.style.transform = 'translate(' + Math.round(w / 2 - x * unit) + 'px,' + Math.round(h / 2 - y * unit) + 'px)';
  art.style.imageRendering = zoom >= 1 ? 'pixelated' : 'auto';
  byId('position').textContent = 'X ' + Math.floor(x) + '   Y ' + Math.floor(y);
  byId('scale').textContent = Math.round(zoom * 100) + '%';
  byId('less').disabled = zoom <= fit;
  byId('more').disabled = zoom >= 8;
  pins.hidden = !markers;
  const ruler = byId('ruler');
  const length = [200,100,50,20,10,5,2,1].find(n=>n*unit<=Math.min(w*.25,125)) ?? 1;
  ruler.style.width = length*unit+'px';
  ruler.firstElementChild.textContent = length+(length===1?' tile':' tiles');
  if (map.panels) drawAtlas(unit,x,y,w,h,labels);
  scene.style.setProperty('--tile', unit + 'px');
  byId('markers').setAttribute('aria-pressed', markers);
  // Mobile Safari rate limits history updates during pinches and trackpad scrolls.
  clearTimeout(saveTimer);
  if (worldAudit) saveTimer = setTimeout(saveView, 160);
}

function selectPlace(number) {
  active = number;
  for (const el of document.querySelectorAll('[data-place]')) {
    el.classList.toggle('active', Number(el.dataset.place) === number);
  }
}

function focusPlace(place, number) {
  selectPlace(number);
  fitting = false;
  x = place.x + .5;
  y = place.y + .5;
  zoom = Math.max(zoom, stage.clientWidth < 580 ? 1.5 : 2);
  draw();
  stage.focus({ preventScroll: true });
  if (stage.getBoundingClientRect().top < 0) stage.scrollIntoView({ block: 'start' });
}

function element(type, className, text) {
  const el = document.createElement(type);
  el.className = className;
  if (text) el.textContent = text;
  return el;
}

// Group touching exits only when their full landing and travel requirements
// agree. An authored path may sit alongside a generated gate for the same warp.
function entrances(exits) {
  const remaining = new Set(exits);
  const groups = [];
  for (const first of remaining) {
    remaining.delete(first);
    const group = [first];
    for (const tile of group) {
      for (const other of remaining) {
        if (!tile.to || tile.to !== other.to || tile.toX !== other.toX || tile.toY !== other.toY ||
            Boolean(tile.water) !== Boolean(other.water) ||
            Math.abs(tile.x - other.x) + Math.abs(tile.y - other.y) > 1) continue;
        remaining.delete(other);
        group.push(other);
      }
    }
    groups.push(group);
  }
  return groups;
}

function point(place, index, tiles = []) {
  const exit = Boolean(place.dir);
  const destination = !place.dynamic && maps.find(m => m.id === place.to);
  const baseName = place.dynamic ? 'Floor selected in game' : place.name ?? destination?.name ?? place.to ?? 'Unresolved connection';
  const name = place.weatherCondition === 'snowing' ? baseName + (weather === 'snow' ? ' (open)' : ' (closed in this view)') : baseName;
  const label = exit ? arrows[place.dir] : String(index + 1);
  const action = destination ? 'a' : exit ? 'span' : 'button';
  const row = element(action, 'row' + (exit ? ' exit' : ''));
  const pin = element(action, 'pin' + (exit ? ' exit' : ''));
  if (place.generatedWarp && map.exits.length > 8 && !destination?.waterfront) pin.classList.add('minor-door');
  for (const el of [pin, row]) {
    const badge = element('span', 'badge', label);
    badge.setAttribute('aria-hidden', 'true');
    el.append(badge);
    if (destination) {
      el.dataset.map = destination.id;
      if (Number.isFinite(place.toX) && Number.isFinite(place.toY)) { el.dataset.x = place.toX + .5; el.dataset.y = place.toY + .5; }
    }
    if (!exit) {
      el.dataset.place = index + 1;
      el.onclick = () => focusPlace(place, index + 1);
    }
  }
  const direction = (place.dir === 'gate' ? 'Door' : place.dir === 'path' ? 'Path' : place.dir || '') + (place.water ? ' · water' : '');
  if (place.water) {
    row.classList.add('water');
    pin.classList.add('water');
  }
  row.append(name, element('small', '', exit ? direction : place.x + ', ' + place.y));
  byId(exit ? 'exits' : 'places').append(row);
  // The list provides equivalent keyboard controls even when a pin is off screen.
  pin.tabIndex = -1;
  pin.title = exit ? name + ' · ' + direction : name;
  if (tiles.length > 1) {
    pin.title += ' · ' + tiles.map(t => '(' + t.x + ', ' + t.y + ')').join(' / ');
    row.title = pin.title;
    row.setAttribute('aria-label', pin.title);
  }
  pin.setAttribute('aria-label', pin.title);
  pin.style.left = (place.x + .5) / map.width * 100 + '%';
  pin.style.top = (place.y + .5) / map.height * 100 + '%';
  pins.append(pin);
}

function displayActors(force = false) {
  layer.hidden = true;
  targets.replaceChildren();
  byId('actors').setAttribute('aria-pressed',people);
  const snapshot = map.actors?.[imagePeriod(map)];
  if (!people || !snapshot?.file) {
    actorLoader.cancel();
    layer.removeAttribute('src');
    return;
  }
  const view = map;
  actorLoader.show({file:guideAsset(snapshot.file),width:map.width*tile,height:map.height*tile,force,
    onReady: () => {
      if (map !== view || !people || map.actors?.[imagePeriod(map)] !== snapshot) return;
      if (byId('audit-summary').textContent.startsWith('Sprite layer ')) byId('audit-summary').textContent = '';
      layer.hidden = false;
      targets.replaceChildren();
      for (const actor of snapshot.sprites) {
        const [left,top,width,height] = actor.bounds;
        const hit = element('button','pin actor');
        hit.dataset.actor = actor.id;
        hit.title = worldAudit?.label(actor.id) || actor.id;
        hit.setAttribute('aria-label',hit.title);
        hit.tabIndex = -1;
        hit.classList.toggle('selected',actor.id === selection);
        Object.assign(hit.style,{
          left: left / (map.width * tile) * 100 + '%', top: top / (map.height * tile) * 100 + '%',
          width: width / (map.width * tile) * 100 + '%', height: height / (map.height * tile) * 100 + '%',
        });
        hit.onclick = () => changeAudit(map.id,actor.id);
        targets.append(hit);
      }
    },
    onFailure: () => {
      if (people && map === view && map.actors?.[imagePeriod(map)] === snapshot)
        byId('audit-summary').textContent = 'Sprite layer unavailable. People are still listed below.';
    },
  });
}

function returnExit(previous) {
  const exits = map.exits.filter(e => !e.dynamic && e.to !== map.id &&
    Number.isFinite(e.toX) && Number.isFinite(e.toY));
  const outside = exits.filter(e => maps.some(m => m.id === e.to && !m.generatedRoom));
  const candidates = outside.length ? outside : exits;
  const adjacent = candidates.filter(e => e.to === previous?.id);
  const options = adjacent.length ? adjacent : candidates;
  const first = options[0];
  // Only offer an unambiguous landing. Multi-exit rooms retain their individual pins.
  return options.every(e => e.to === first.to && e.toX === first.toX && e.toY === first.toY)
    ? first : undefined;
}

function describeOverview() {
  byId('region-heading').textContent = map.name;
  byId('area-count').textContent = map===gallery ? maps.length+' maps' :
    (map.focus?.length ?? map.panels.length)+' areas';
  byId('region-help').textContent = map===gallery
    ? 'Every map at one scale, including interiors. This grid is sorted by size. Select a map to open it.'
    : map===shore ? 'From Boundary Waters, follow Route 13 south to Ely. The pass leads east to Route 11 on the North Shore. Sizes are in walking tiles.'
    : 'North is up. Every area uses the same tile scale. Dashed areas are separate insets. Select a map to open it.';
  const sizes=byId('shore-sizes');
  sizes.replaceChildren();
  sizes.hidden=map!==shore;
  if (map===shore) {
    for (const id of map.focus) {
      const area=maps.find(m=>m.id===id);
      const row=element('a','',area.name);
      row.dataset.map=id;
      row.append(element('strong','',area.width+' × '+area.height));
      sizes.append(row);
    }
  }
}

function openView() {
  clearTimeout(saveTimer);
  const params = new URLSearchParams(currentRoute());
  const prior = map;
  const previousHash = prior && link(prior.id,true);
  const requested = params.get('map') || 'atlas';
  map = requested==='all' ? gallery : requested==='atlas' && params.get('region')==='north-shore' ?
    shore : maps.find(m=>m.id===requested) ?? atlas;
  if (!map) {
    drawAtlas?.dispose();
    terrainLoader.cancel();
    updateLinks();
    byId('ruler').hidden=true;
    mapMessage('This overview could not load the maps for this game release.', [
      ['Retry overview',refreshGuide], ['Find a map',()=>byId('browse').click()],
    ]);
    return;
  }
  if (prior && prior !== map) {
    if (trail.at(-1)?.map === map) trail.pop();
    else trail.push({map:prior, hash:previousHash});
    byId('audit-search').value = '';
    byId('audit-mode').value = 'All';
    byId('audit-world').checked = false;
  }
  const back = byId('back');
  const previous = trail.at(-1);
  const exit = map.generatedRoom && returnExit(previous?.map);
  const target = map.generatedRoom ? maps.find(m => m.id === exit?.to) : previous?.map;
  back.hidden = !target;
  back.title = target ? (exit ? 'Exit to ' : 'Back to ') + target.name : '';
  back.setAttribute('aria-label', back.title);
  back.onclick = () => {
    if (exit) return changeAudit(exit.to, '', {x:exit.toX, y:exit.toY});
    if (!previous) return;
    updateHistory(previous.hash,true);
    openView();
    stage.focus({preventScroll:true});
  };
  period = params.get('time') === 'night' ? 'night' : 'day';
  weather = map.permanentWinter || (weatherAvailable && params.get('weather')!=='green') ? 'snow' : 'green';
  byId('weather').hidden = !weatherAvailable;
  byId('weather').value = weather;
  byId('weather').disabled=Boolean(map.permanentWinter);
  byId('weather').options[0].text=map.permanentWinter?'Always winter':'Snow';
  habitat=null;
  habitats?.clear({preserveOverlay:true});
  const overview = Boolean(map.panels);
  mapRender = nativeOverviews && params.get('render') === '3d' ? '3d' : '2d';
  byId('map-render').hidden = !nativeOverviews;
  byId('map-render').value = mapRender;
  const unavailable3D='Native 3D overhead is not available for this release. Showing classic 2D.';
  if(params.get('render')==='3d' && !nativeOverviews) byId('notice').textContent=unavailable3D;
  else if(byId('notice').textContent===unavailable3D) byId('notice').textContent='';
  if (overview) labels = params.get('pins') !== 'off';
  else markers = params.get('pins') !== 'off';
  document.body.classList.toggle('overview-mode',overview);
  document.body.classList.toggle('gallery-mode',map===gallery);
  document.body.classList.toggle('expanded-map',overview && byId('expand').getAttribute('aria-pressed')==='true');
  stage.setAttribute('aria-label',map.name+' · '+map.width+' by '+map.height+' tiles');
  byId('expand').hidden=byId('ruler').hidden=!overview;
  byId('fit').title=map===shore?'Fit Ely & North Shore (0)':'Fit full map (0)';
  byId('shore-link').hidden=!shore;
  byId('gallery-link').textContent='All '+maps.length+' maps';
  drawAtlas?.dispose?.();
  byId('atlas').replaceChildren();
  byId('regions').hidden = byId('labels').hidden = !overview;
  byId('labels').setAttribute('aria-pressed',labels);
  if (!overview) {
    byId('areas').replaceChildren();
    drawAtlas = null;
  }
  people = params.get('actors') !== 'off';
  selection = params.get('audit') || worldAudit?.trainerId(params.get('trainer')) || '';
  if (params.get('guide') === 'trainers' && !selection) byId('audit-mode').value = 'Trainers';
  document.title = map.name + ' · Northstar Guide';
  byId('city').textContent = map.name;
  if (overview) {
    describeOverview();
    drawAtlas = displayAtlas(map,maps,period,weather,p=>{
      x=p.x+p.width/2; y=p.y+p.height/2;
      zoom=Math.min(1,stage.clientWidth/(p.width*24),stage.clientHeight/(p.height*24));
      fitting=false;
      draw();
      stage.focus({preventScroll:true});
    },mapRender==='3d'?nativeOverviews:null,()=>mapMessage('The overview image could not load.', [
      ['Retry overview',refreshGuide], ['Find a map',()=>byId('browse').click()],
    ]));
  }
  byId('review').href = overview ? (map===gallery ? atlas.gallery : '/guide/v1/atlas.json') : '/guide/v1/maps/' + map.id + '.json';
  byId('subtitle').textContent = (map.subtitle || '')+(overview && mapRender==='3d'?' · Native overheads load as you move. Blank panels are pending or unavailable, never classic art.':'');
  byId('sequence').hidden = false;
  for (const [id, delta] of [['previous', -1], ['next', 1]]) {
    const control = byId(id);
    const nearby = ordered[ordered.indexOf(map.id) + delta];
    control.hidden = !nearby;
    if (nearby) {
      control.dataset.map = nearby;
      control.title = maps.find(m => m.id === nearby).name;
    } else delete control.dataset.map;
  }
  byId('size').textContent = map.width + ' × ' + map.height + ' tiles · ' + map.width * tile + ' × ' + map.height * tile + ' px';
  byId('note').textContent = map.note || '';
  byId('exit-heading').hidden = !map.exits.length;
  byId('place-heading').hidden = !map.landmarks.length;
  for (const el of [pins, byId('places'), byId('exits')]) el.replaceChildren();
  showChapter(params.get('chapter'));
  map.landmarks.forEach((place, index) => point(place, index));
  for (const tiles of entrances(map.exits)) {
    point(tiles.find(t => !t.generatedWarp) ?? tiles[0], null, tiles);
  }
  const post = !overview && worldAudit?.open(map,selection,pins,imagePeriod(map));
  displayActors();
  fitting = !['x', 'y', 'z'].every(k => params.has(k) && Number.isFinite(Number(params.get(k))));
  zoom = Number(params.get('z'));
  x = fitting ? map.width / 2 : Number(params.get('x'));
  y = fitting ? map.height / 2 : Number(params.get('y'));
  selectPlace(Number(params.get('place')));
  if (post && post.x != null && !params.has('z')) {
    fitting = false;
    zoom = 2;
    x = post.x + .5;
    y = post.y + .5;
  }
  updateLinks();
  const current = stops.querySelector('a[aria-current]');
  if (current) {
    const left = current.offsetLeft;
    if (left < stops.scrollLeft || left + current.offsetWidth > stops.scrollLeft + stops.clientWidth)
      stops.scrollLeft = left - (stops.clientWidth - current.offsetWidth) / 2;
    if (current.offsetTop < stops.scrollTop || current.offsetTop > stops.scrollTop + stops.clientHeight - 45)
      stops.scrollTop = current.offsetTop - 50;
  }
  document.querySelector('aside').scrollTop = 0;
  if (overview) {
    terrainLoader.cancel();
    scene.hidden = false;
    message.hidden = true;
    for (const id of ['day','night']) byId(id).setAttribute('aria-pressed',id===period);
  } else showImage();
  draw();
  habitats?.setMap(map,weather,period,!overview && weatherAvailable,selection?new URLSearchParams():params);
  if (!overview && !selection && params.has('habitatX') && params.has('habitatY')) {
    const hx=Number(params.get('habitatX')),hy=Number(params.get('habitatY'));
    if (Number.isInteger(hx) && Number.isInteger(hy) && hx>=0 && hy>=0 && hx<map.width && hy<map.height) {
      habitat={x:hx,y:hy};
      habitats?.open(map,hx,hy,weather,period);
    }
  }
}

function showChapter(preferred) {
  const index = Number(preferred ?? -1);
  const choice = Number.isInteger(index) && chapters[index]?.ids.includes(map.id)
    ? index : chapters.findIndex(g => g.ids.includes(map.id));
  chapter.value = map.panels ? '' : String(choice);
  stops.replaceChildren();
  if (map.panels) {
    stops.textContent = map.panels.length+' areas · Zoom or select a map';
    chapters.forEach((group,i)=>{
      const a=element('a','city',group.label);
      a.dataset.map=group.destination ?? group.ids[0];
      a.dataset.chapter=i;
      stops.append(a);
    });
    return;
  }
  for (const id of chapters[choice]?.ids || []) {
    const entry = maps.find(m => m.id === id);
    const a = element('a', '', entry.name);
    a.dataset.map = id;
    a.className = entry.generatedRoom ? 'room' : entry.route ? 'route' : 'city';
    if (!entry.generatedRoom) {
      const thumb = new Image();
      thumb.src = terrainFile(entry);
      thumb.alt = '';
      thumb.loading = 'lazy';
      a.prepend(thumb);
    }
    a.dataset.chapter = choice;
    stops.append(a);
  }
}

function changeAudit(view = map.id, id = '', landing) {
  // Explicitly selecting an NPC from the details list exits encounter
  // picking, restoring ordinary pin interactions.
  if(id){habitat=null;habitats?.clear();}
  saveView();
  const params = new URLSearchParams(link(view, !id && view === map.id && !landing).slice(1));
  for (const key of ['trainer','audit','guide','habitatX','habitatY',...habitatViewKeys]) params.delete(key);
  if (id) {
    params.set('guide','audit');
    params.set('audit',id);
    const post = worldAudit?.trainer(id);
    if (post) params.set('trainer',post.id);
    params.delete('pins');
    params.delete('actors');
  }
  if (landing && Number.isFinite(landing.x) && Number.isFinite(landing.y)) {
    params.set('x',landing.x+.5); params.set('y',landing.y+.5); params.set('z','2');
  }
  updateHistory('#'+params,true);
  openView();
  (id ? byId('audit-detail') : stage).focus({preventScroll:true});
}

function move(factor, from = [0, 0], to = from) {
  if (!map) return;
  const next = clamp(zoom * factor, fit, 8);
  x += (from[0] / zoom - to[0] / next) / tile;
  y += (from[1] / zoom - to[1] / next) / tile;
  zoom = next;
  fitting = zoom === fit && !map.bounds;
  selectPlace(0);
  draw();
}

function local(event) {
  const rect = stage.getBoundingClientRect();
  return [event.clientX - rect.left - rect.width / 2, event.clientY - rect.top - rect.height / 2];
}

function gesture() {
  const [a, b = a] = touches.values();
  return {
    center: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2],
    span: Math.max(1, Math.hypot(a[0] - b[0], a[1] - b[1])),
  };
}

function controls() {
  chapter.onchange = () => {
    // A chapter is named for its destination. Its first stop is often the previous badge.
    const choice = chapter.value;
    const group = chapters[Number(choice)];
    const id = group.destination ?? group.ids[0];
    if (!id) return;
    const previous = stops.querySelector('[aria-current]')?.dataset.chapter;
    if (previous != null) chapter.value=previous;
    saveView();
    chapter.value=choice;
    const params = new URLSearchParams(link(id).slice(1)); params.set('chapter', choice);
    updateHistory('#' + params, true); openView();
  };
  byId('actors').onclick = () => {
    people = !people;
    displayActors();
    updateLinks();
    saveView();
  };
  byId('map-render').onchange=()=>{
    mapRender=byId('map-render').value;
    saveView();openView();
  };
  byId('weather').onchange=()=>{
    weather=byId('weather').value;
    saveView();openView();
  };
  for (const time of ['day', 'night']) {
    byId(time).onclick = () => {
      period = time;
      habitats?.setPeriod(time);
      saveView();
      openView();
    };
  }
  document.addEventListener('keydown', event => {
    if (!map || directory.open || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.key === 'Escape' && selection) changeAudit();
    else if (event.key === 'Escape' && !byId('habit-detail').hidden) {habitats?.clear();habitat=null;saveView();byId('habit-toggle').focus();}
    if (event.key === '/' && event.target.tagName !== 'INPUT') {
      event.preventDefault();
      if (selection) changeAudit();
      byId(map.panels ? 'area-search' : 'audit-search').focus();
    }
  });
  byId('labels').onclick = () => {
    labels = !labels;
    byId('labels').setAttribute('aria-pressed',labels);
    updateLinks();
    draw();
  };
  byId('markers').onclick = () => {
    markers = !markers;
    updateLinks();
    draw();
  };
  byId('expand').onclick = () => {
    const expanded = document.body.classList.toggle('expanded-map');
    const button=byId('expand');
    button.setAttribute('aria-pressed',expanded);
    button.title=expanded?'Show map details':'Expand map';
    button.setAttribute('aria-label',button.title);
  };
  byId('fit').onclick = () => {
    fitting = true;
    selectPlace(0);
    draw();
  };
  byId('more').onclick = () => move(1.5);
  byId('less').onclick = () => move(1 / 1.5);
  byId('scale').onclick = () => move(1 / zoom);
  byId('share').onclick = async () => {
    saveView();
    try {
      await navigator.clipboard.writeText(shareUrl());
      byId('notice').textContent = 'View link copied';
      clearTimeout(noticeTimer);
      noticeTimer = setTimeout(() => { byId('notice').textContent = ''; }, 2300);
    } catch {
      window.prompt('Copy this view link', shareUrl());
    }
  };
  stage.addEventListener('wheel', event => {
    event.preventDefault();
    const delta = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? stage.clientHeight : 1);
    move(Math.exp(-clamp(delta, -240, 240) * .0025), local(event));
  }, { passive: false });
  let start, dragged;
  stage.onpointerdown = event => {
    if (!map || event.button !== 0 || touches.size === 2 || event.target.closest('#message,#habit-toggle')) return;
    const pos = local(event);
    if (!touches.size) start = pos;
    dragged = touches.size > 0;
    touches.set(event.pointerId, pos);
    (event.target.closest('.pin,.atlas-cell') ?? stage).setPointerCapture(event.pointerId);
  };
  stage.onpointermove = event => {
    if (!touches.has(event.pointerId)) return;
    const pos = local(event);
    if (!dragged && Math.hypot(pos[0] - start[0], pos[1] - start[1]) < 4) return;
    dragged = true;
    const before = gesture();
    touches.set(event.pointerId, pos);
    const after = gesture();
    move(after.span / before.span, before.center, after.center);
  };
  stage.onpointerup = stage.onpointercancel = stage.onlostpointercapture = event => {
    touches.delete(event.pointerId);
  };
  stage.addEventListener('click', event => {
    if (dragged && event.detail && !event.target.closest('#message,#habit-toggle')) {
      event.preventDefault();
      event.stopPropagation();
    }
  }, true);
  stage.addEventListener('click', event=>{
    if (!map || event.defaultPrevented || map.panels || scene.hidden || !weatherAvailable ||
        event.target.closest('.pin,.atlas-cell,#message,#habit-toggle') || !event.detail) return;
    const box=scene.getBoundingClientRect();
    const hx=Math.floor((event.clientX-box.left)/box.width*map.width);
    const hy=Math.floor((event.clientY-box.top)/box.height*map.height);
    showHabitat(hx,hy);
  });
  stage.onkeydown = event => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const keys = {
      '+': 'more', '=': 'more', '-': 'less', '0': 'fit', '1': 'scale',
      ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60],
    };
    const action = keys[event.key];
    if (!action) return;
    event.preventDefault();
    if (typeof action === 'string') byId(action).click();
    else move(1, [0, 0], action);
  };
  document.addEventListener('click', event => {
    const internal = event.target.closest('a[href]');
    if (event.defaultPrevented) return;
    if (host && internal && !internal.dataset.map && !internal.hasAttribute('download') && !event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey) {
      const url = new URL(internal.href);
      if (url.origin === location.origin && (url.pathname === '/' || url.pathname.startsWith('/pokedex/'))) {
        event.preventDefault();
        host.dispatchEvent(new CustomEvent('northstar-link', {detail:url.href}));
        return;
      }
    }
    const a = event.target.closest('a[data-map]');
    if (!a || event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    if (directory.open) directory.close();
    saveView();
    updateHistory('#' + a.hash.slice('#maps?'.length), true);
    openView();
    stage.focus({ preventScroll: true });
    window.scrollTo(0, 0);
    document.querySelector('aside').scrollTop = 0;
  });
  (host || window).addEventListener(host ? 'northstar-open' : 'hashchange', () => {
    if (directory.open) directory.close();
    openView();
  });
  new ResizeObserver(draw).observe(stage);
}

function setupDirectory() {
  const query = byId('query');
  const groups = byId('groups');
  const previews = byId('previews');
  const normalize = text => text.toLowerCase().replace(/[.’']/g, '').replaceAll('-', ' ');
  const shown = new Set();
  for (const [i, group] of chapters.entries()) {
    const column = element('section', '');
    const entries = group.ids.filter(id => !shown.has(id)).map(id => maps.find(m => m.id === id));
    entries.forEach(entry => shown.add(entry.id));
    if (!entries.length) continue;
    column.append(element('h3', '', group.label + ' · ' + entries.length));
    const list = element('ul','map-list');
    list.setAttribute('aria-label',group.label);
    column.append(list);
    for (const entry of entries) {
      const a = element('a', '', entry.name);
      a.dataset.map = entry.id;
      a.dataset.chapter = i;
      a.dataset.search = normalize([entry.name, entry.subtitle, entry.id].join(' '));
      if (entry.subtitle) a.append(element('small', '', entry.subtitle));
      const item = element('li','');
      item.append(a);
      list.append(item);
    }
    groups.append(column);
  }
  function filter() {
    const value = normalize(query.value.trim());
    for (const a of groups.querySelectorAll('a')) {
      a.hidden = /^\d+$/.test(value) ? a.dataset.map !== 'route-' + Number(value)
        : !a.dataset.search.includes(value);
      a.parentElement.hidden = a.hidden;
    }
    for (const column of groups.children) column.hidden = !column.querySelector('a:not([hidden])');
    byId('empty').hidden = Boolean(groups.querySelector('a:not([hidden])'));
  }
  query.oninput = filter;
  query.onkeydown = event => {
    if (event.key === 'Enter') groups.querySelector('a:not([hidden])')?.click();
  };
  function showPreviews() {
    const enabled = directory.open && previews.checked;
    groups.classList.toggle('gallery', enabled);
    for (const img of groups.querySelectorAll('img')) img.remove();
    if (!enabled) return;
    for (const a of groups.querySelectorAll('a')) {
      const img = new Image();
      img.alt = '';
      img.loading = 'lazy';
      img.decoding = 'async';
      img.src = terrainFile(maps.find(m => m.id === a.dataset.map));
      a.prepend(img);
    }
  }
  previews.onchange = showPreviews;
  directory.onclose = showPreviews;
  byId('browse').onclick = () => {
    query.value = '';
    filter();
    directory.showModal();
    showPreviews();
    if (matchMedia('(pointer: fine)').matches) query.focus();
    directory.scrollTop = 0;
  };
  byId('dismiss').onclick = () => directory.close();
  directory.onclick = event => {
    if (event.target === directory) directory.close();
  };
}

async function init() {
  const response = await fetch(guideAsset('manifest.json'),{cache:'no-cache'});
  if (!response.ok) throw new Error('Missing manifest');
  const data = await response.json();
  capture = data.capture;
  try {
    const overviewResponse=await fetch(guideAsset('overview3d.json'),{cache:'no-cache'});
    if(overviewResponse.ok) nativeOverviews=checkedOverview(await overviewResponse.json(),data);
  } catch {}
  maps = labelMaps(data.maps);
  for (const room of maps.filter(m => m.generatedRoom)) {
    room.name = room.name.replace(/^R0?(\d+) /, 'Route $1 · ').replace(/([a-z])(\d+F)\b/, '$1 $2');
  }
  tile = data.capture.tilePixels;
  weatherAvailable = Boolean(data.capture.terrainDates?.snow);
  habitats = createHabitats(data.capture, (hx,hy)=>showHabitat(hx,hy,true), ()=>{
    habitat=null;habitats.clear();saveView();byId('habit-toggle').focus();
  }, ()=>{
    habitat=null;
    if(selection) {
      const params=new URLSearchParams(link(map.id,true).slice(1));
      for(const key of ['trainer','audit','guide'])params.delete(key);
      habitats.writeView(params,period);
      updateHistory('#'+params,true);openView();
    } else saveView();
  }, saveView);
  try {
    atlas = await loadAtlas(data.capture);
    shore = northShore(atlas);
    gallery = await loadGallery(atlas,maps,data.capture);
  } catch (error) {
    console.error('World overview unavailable',error);
  }
  chapters = journeyGroups(maps,atlas);
  ordered = journeyOrder(maps,atlas);
  const placeholder = new Option('Journey chapters','');
  placeholder.disabled = true;
  chapter.add(placeholder);
  chapters.forEach((group, i) => chapter.add(new Option(group.label, i)));
  setupDirectory();
  const audit = loadWorldAudit(data.capture,maps,changeAudit,(cx,cy)=>{
    x=cx;y=cy;fitting=false;zoom=Math.max(2,zoom);draw();stage.focus({preventScroll:true});
  }, () => guide).catch(() => null);
  // Let navigation and terrain work while the full dialogue index loads.
  openView();
  controls();
  try {
    const response = await fetch(guideAsset('trainers.json'));
    if (!response.ok) throw new Error('Missing trainer index');
    const index = await response.json();
    if (index.schema !== 1 || index.source !== data.capture.source ||
        index.packSha256 !== data.capture.packSha256 || index.contentSha256 !== data.capture.contentSha256 ||
        index.version !== data.capture.hostedVersion || index.edition !== data.capture.hostedEdition) {
      throw new Error('Mismatched trainer index');
    }
    guide = trainerGuide(index, element);
  } catch {
    byId('audit-summary').textContent = 'Trainer data unavailable for this release.';
  }
  worldAudit = await audit;
  if (!worldAudit) byId('audit-summary').textContent = 'People and story data unavailable for this release.';
  else if (map?.panels) saveView();
  else if (map) openView();
}

if (embedded || window.parent !== window) init().catch(error => {
  console.error('Guide startup failed', error);
  mapMessage('Maps unavailable.', [['Reload guide', refreshGuide]]);
});
