import { guideAsset } from './guide.js';

// Both the inspector and species pages resolve tiles against the very same
// map capture. A stale grid must never be drawn over a different release.
export async function loadHabitats(capture) {
  const response=await fetch(guideAsset('/explorer/encounters.json'));
  if (!response.ok) throw Error('Habitat index unavailable');
  const index=await response.json();
  if (index.schema!==1 || index.source!==capture.source || index.packSha256!==capture.packSha256 ||
      index.contentSha256!==capture.contentSha256 || index.catalogSha256!==capture.catalogSha256 ||
      index.edition!==capture.hostedEdition || index.version!==capture.hostedVersion)
    throw Error('Habitat data belongs to a different release');
  return index;
}

// The same room can be a section inside an outdoor composite. Convert view
// coordinates to room-local tiles before indexing the compiled habitat grid.
export function habitatAt(index, map, x, y,weather="green") {
  if (!Number.isInteger(x) || !Number.isInteger(y)) return null;
  const section = map.sections?.find(s=>x>=s.x && x<s.x+s.width && y>=s.y && y<s.y+s.height);
  const room = section && index.rooms[section.map];
  if (!room || room.width!==section.width || room.height!==section.height) return null;
  const localX=x-section.x, localY=y-section.y;
  const rows=weather==="snow"&&room.snowRows?room.snowRows:room.rows;
  const cell=Number.parseInt(rows[localY].slice(localX*2,localX*2+2),16);
  const group=room.groups[cell];
  return group && {group, room:section.map, localX, localY};
}

export function habitatSamples(index,map,weather="green") {
  const results=[];
  for (const section of map.sections || []) {
    const room=index.rooms[section.map];
    if (!room) continue;
    const found=new Set();
    const rows=weather==="snow"&&room.snowRows?room.snowRows:room.rows;
    for (let y=0;y<room.height;y++) for (let x=0;x<room.width;x++) {
      const cell=Number.parseInt(rows[y].slice(x*2,x*2+2),16);
      if (!cell || found.has(cell)) continue;
      found.add(cell);
      results.push({x:x+section.x,y:y+section.y,label:room.groups[cell].label});
    }
  }
  return results;
}

// Derived only from exact native habitat cells. One view may contain several
// rooms with different encounter tables; never combine them by visual terrain.
// Null time or story requests every scenario for a species timetable.
export function habitatRegions(index,map,{weather='green',time='day',story='After the League',method='',species=''}={}) {
  const regions=[];
  for(const section of map.sections||[]) {
    const room=index.rooms[section.map];
    if(!room||room.width!==section.width||room.height!==section.height) continue;
    const rows=weather==='snow'&&room.snowRows?room.snowRows:room.rows;
    const groups=new Map();
    for(const [id,group] of room.groups.entries()) {
      const methods=group.methods.filter(m=>m.chance!==0 && (!m.time||time===null||m.time===time)&&
        (!m.weather||m.weather===weather)&&(story===null||m.story==='All journeys'||m.story===story)&&
        (!method||m.method===method)&&m.entries.some(e=>e.weight>0&&(!species||e.species===species)));
      if(methods.length)groups.set(id,{id,label:group.label,room:section.map,methods,cells:[]});
    }
    if(!groups.size)continue;
    for(let y=0;y<room.height;y++) {
      if(typeof rows[y]!=='string'||rows[y].length!==room.width*2)continue;
      for(let x=0;x<room.width;x++) {
        const id=Number.parseInt(rows[y].slice(x*2,x*2+2),16);
        groups.get(id)?.cells.push({x:x+section.x,y:y+section.y});
      }
    }
    regions.push(...[...groups.values()].filter(region=>region.cells.length));
  }
  return regions;
}
export function methodColor(method) {
  if (['Grass','Local habitat','Safari grass'].includes(method)) return '#79ef73';
  if (method.endsWith('Surf')) return '#63bfff';
  if (method.endsWith('Rod')) return '#ffd06d';
  if (method==='Cave floor') return '#b8a0ff';
  return method==='Headbutt'?'#fda477':'#f390d6';
}
const regionColor=r=>methodColor(r.methods[0].method);
const element=(tag,text,cls)=>{const node=document.createElement(tag); if(text)node.textContent=text;if(cls)node.className=cls;return node;};
const percent=(n,d)=>new Intl.NumberFormat(undefined,{style:'percent',maximumFractionDigits:1}).format(n/d);
// Native species selection follows a successful encounter/bite check. Show
// both conditional species odds and their combined base chance per attempt.
export function encounterOdds(method,mon) {
  return {
    conditional: mon.weight/method.weightOutOf,
    perAttempt: method.chance*mon.weight/(method.chanceOutOf*method.weightOutOf),
  };
}
const title=value=>value[0].toUpperCase()+value.slice(1);

// Keep encounter-specific state separate from the map's visual Day/Night.
// These keys are written only for the current view, never ordinary map links.
export const habitatViewKeys=['habitatMode','habitatTime','habitatStory','habitatSpecies','habitatMethod'];
export function habitatQuery(map, {x,y}, {time,weather,method,story}) {
  return {map,weather,habitatX:x,habitatY:y,habitatTime:time,habitatMethod:method,
    ...(story==='All journeys'?{}:{habitatStory:story})};
}
const validTimes=['morning','day','night'];
function readView(params,time) {
  const value=params.get('habitatTime');
  return {time:validTimes.includes(value)?value:time,
    story:params.get('habitatStory')||'After the League',
    species:params.get('habitatSpecies')||'',method:params.get('habitatMethod')||''};
}

export function createHabitats(capture, focusTile, closeTile, browseView=()=>{}, changed=()=>{}) {
  const panel=document.getElementById('habit-detail');
  const button=document.getElementById('habit-browse');
  const marker=document.getElementById('habit-marker');
  const toggle=document.getElementById('habit-toggle');
  const overlay=document.getElementById('habitat-overlay');
  const stage=document.getElementById('stage');
  let current=0, request, overlayOn=false, activeMap=null, selection={time:'day',weather:'green',story:'After the League',species:'',method:''};
  function restoreFocus(label) {
    if(label && (document.activeElement===document.body || document.activeElement===panel)) [...panel.querySelectorAll('select')].find(control=>control.getAttribute('aria-label')===label)?.focus({preventScroll:true});
  }
  function startBrowse(map,weather,time,focus) {
    const pending=browse(map,weather,time,focus);
    browseView();
    return pending;
  }
  function setOverlayMode(on) {
    overlayOn=on;
    toggle.setAttribute('aria-pressed',String(on));
    toggle.textContent=on?'Encounters on':'Encounters';
    toggle.title=on?'Inspect exact encounter tiles; turn off to select map pins and people':'Highlight exact catchable areas and find Pokémon';
    // While inspecting habitats, a catchable tile under a trainer or map
    // badge must receive the map tap, not open a different NPC or exit.
    stage.toggleAttribute('data-habitat-mode',on);
  }
  function hideOverlay() {
    setOverlayMode(false);overlay.hidden=true;
  }
  function drawOverlay(map,regions) {
    overlay.width=map.width;overlay.height=map.height;
    overlay.classList.toggle('species-focus',Boolean(selection.species));
    const ctx=overlay.getContext('2d');ctx.clearRect(0,0,map.width,map.height);
    ctx.globalAlpha=selection.species?0.8:0.46;
    for(const region of regions) {
      ctx.fillStyle=regionColor(region);
      for(const cell of region.cells)ctx.fillRect(cell.x,cell.y,1,1);
    }
    overlay.hidden=!overlayOn;
  }
  function read() {
    request ??= loadHabitats(capture).catch(error=>{request=null;throw error;});
    return request;
  }
  function header(heading) {
    const row=element('div',null,'audit-detail-head');
    row.append(element('h3',heading));
    const close=element('button','×','audit-close');
    close.setAttribute('aria-label','Close wild encounters');
    close.onclick=closeTile;
    row.append(close);
    panel.replaceChildren(row);
    panel.hidden=false;
  }
  function select(label,choices,selected,onchange) {
    const wrap=element('label',label,'habitat-field');
    const control=element('select');
    control.setAttribute('aria-label',label);
    for (const [value,text] of choices) control.add(new Option(text,value));
    control.value=selected;
    control.onchange=()=>onchange(control.value,document.activeElement===control?label:null);
    wrap.append(control);
    return wrap;
  }
  function render(at, selection, coords, index) {
    const {group,room,localX,localY}=at;
    header(group.label);
    const back=element('button','← All catchable areas','habitat-back');
    back.onclick=()=>startBrowse(activeMap,selection.weather,selection.time,document.activeElement===back?'Pokémon':null);
    panel.append(back);
    panel.append(element('p',coords+' · Wild encounters','habitat-caption'));
    if (!group.methods.length) {
      if(overlayOn)drawOverlay(activeMap,habitatRegions(index,activeMap,selection));
      panel.append(element('p','No ordinary wild encounter is configured at this tile. Try grass, cave floor, open water or a marked field encounter.'));return;
    }
    const story=[...new Set(group.methods.map(m=>m.story).filter(s=>s!=='All journeys'))];
    if (story.length && !story.includes(selection.story)) selection.story=story[0];
    // A weather/time change restores the selected coordinate immediately.
    // Recompute the overlay in this same completed request so an older
    // asynchronous browse request cannot leave a pressed but blank overlay.
    if(overlayOn)drawOverlay(activeMap,habitatRegions(index,activeMap,selection));
    const filters=element('div',null,'habitat-filters');
    filters.append(select('Encounter time',[['morning','Morning (4–10 am)'],['day','Day (10 am–6 pm)'],['night','Night (6 pm–4 am)']],selection.time,(value,focus)=>{selection.time=value;render(at,selection,coords,index);restoreFocus(focus);changed();}));
    if (story.length) filters.append(select('Story state',story.map(s=>[s,s]),selection.story,(value,focus)=>{selection.story=value;render(at,selection,coords,index);restoreFocus(focus);changed();}));
    panel.append(filters);
    const methods=group.methods.filter(m=>m.chance!==0 && (!m.time||m.time===selection.time) &&
      (!m.weather||m.weather===selection.weather) &&
      (m.story==='All journeys'||m.story===selection.story));
    if (selection.method) {
      const matches=m=>m.method===selection.method && m.entries.some(e=>e.species===selection.species);
      methods.sort((a,b)=>Number(matches(b))-Number(matches(a)));
    }
    const summary=element('p','Rates use the installed game’s tables. Each row shows the species chance after a bite or encounter and its combined base chance per attempt.','habitat-caption');
    panel.append(summary);
    for (const method of methods) {
      const card=element('article',null,'habitat-method');
      const head=element('div',null,'habitat-method-head');
      head.append(element('strong',method.method));
      const odds=element('span',percent(method.chance,method.chanceOutOf),'habitat-chance');
      odds.title=method.chance+' / '+method.chanceOutOf+' native roll outcomes';
      head.append(odds);
      card.append(head);
      let event=method.method.endsWith('Rod') && group.label==='Ice fishing hole'
        ?'per cast · fish from dry shore if adjacent, or from ice (Surf badge to walk on ice)'
        :method.method.endsWith('Rod')?'per cast · needs rod and a bank or permitted canoe'
        : ['Headbutt','Rock Smash'].includes(method.method)?'per use'
        : 'base chance per eligible step';
      if (method.method.endsWith('Surf')) event+=' · water traversal required';
      card.append(element('small',event+' · '+method.condition+(method.forecast?' · Sample: '+method.forecast.toLowerCase():'')));
      if (!method.entries.length) card.append(element('p','None under these conditions.'));
      else {
        const table=element('table',null,'habitat-table');
        const thead=element('thead'),labels=element('tr');
        for (const column of ['Pokémon','Base Lv.','Species odds']) labels.append(element('th',column));
        thead.append(labels);table.append(thead);
        const body=element('tbody');
        const params=new URLSearchParams(habitatQuery(activeMap.id,at,{...selection,method:method.method}));
        if(method.condition)params.set('condition',method.condition);
        for (const mon of method.entries) {
          const row=element('tr'),name=element('td');
          const link=element('a',mon.name);
          link.href='/pokedex/species/'+encodeURIComponent(mon.name.toLowerCase())+'.html?'+params+'#locations-title';
          name.append(link);
          const levels=mon.low===mon.high?String(mon.low):mon.low+'–'+mon.high;
          const chance=element('td',percent(mon.weight,method.weightOutOf),'habitat-weight');
          chance.title=mon.weight+' / '+method.weightOutOf+' species outcomes after a successful roll';
          const odds=encounterOdds(method,mon);
          const unit=method.method.endsWith('Rod')?'cast':['Headbutt','Rock Smash'].includes(method.method)?'use':'step';
          const perAttempt=element('small',percent(odds.perAttempt,1)+' / '+unit,'habitat-attempt');
          perAttempt.title=method.chance+' / '+method.chanceOutOf+' successful outcomes × '+mon.weight+' / '+method.weightOutOf+' species outcomes; native base odds before modifiers';
          chance.append(perAttempt);
          if(selection.species===mon.species)row.classList.add('habitat-species-match');
          const bar=element('span',null,'habitat-bar');
          bar.style.width=(100*mon.weight/method.weightOutOf)+'%';bar.setAttribute('aria-hidden','true');
          chance.append(bar);
          row.append(name,element('td',levels),chance);body.append(row);
        }
        table.append(body);card.append(table);
      }
      if (method.scaling) card.append(element('p','Base levels shown. Journey scaling, opening caps and native-level refuges can change the live level.','habitat-caption'));
      panel.append(card);
    }
    if (!methods.length) panel.append(element('p','No encounter table for the selected time and conditions.'));
    const note=element('details');
    note.append(element('summary','How these rates work'));
    note.append(element('p','This is a fixed clear/snow-cover forecast sample, not your save. Frozen lakes have separate habitat grids; open water encounters are unavailable under the ice. Swarms show alternate tables when active; local zones take precedence. Repel, held items, radio effects, scripted encounters and contest rules can change live results. Tree score depends on the target tile and trainer ID. Surf tables include native level variance.'));
    note.append(element('p',room+' · Local tile '+localX+', '+localY));
    panel.append(note);
  }
  async function show(map,x,y,weather,time) {
    const token=++current;
    if(activeMap?.id!==map.id)selection.time=time;
    activeMap=map;selection.weather=weather;
    marker.hidden=false;
    marker.style.left=x/map.width*100+'%';marker.style.top=y/map.height*100+'%';
    marker.style.width=100/map.width+'%';marker.style.height=100/map.height+'%';
    header('Wild encounters');
    panel.append(element('p','Loading native habitat data…'));
    panel.parentElement.scrollTop=0;
    try {
      const index=await read();
      if (token!==current) return;
      const at=habitatAt(index,map,x,y,weather);
      if (!at) {panel.append(element('p','No mapped room at this coordinate.'));return;}
      render({...at,x,y},selection,'X '+x+' · Y '+y,index);
      panel.focus({preventScroll:true});
    } catch(error) {
      if(token===current) {header('Wild encounters unavailable');panel.append(element('p',error.message));}
    }
  }
  async function browse(map,weather,time,focus) {
    if(!map)return;
    const token=++current;
    activeMap=map;selection.weather=weather;selection.time=time;
    setOverlayMode(true);
    marker.hidden=true;
    header('Catchable Pokémon');
    panel.append(element('p','Highlighted tiles are exact native encounter areas. Select a Pokémon or method, then tap any tile, even underneath a person or pin. Turn off Encounters to inspect people and doors.','habitat-caption'));
    panel.parentElement.scrollTop=0;
    try {
      const index=await read();
      if(token!==current)return;
      const stories=[...new Set((map.sections||[]).flatMap(s=>index.rooms[s.map]?.groups.flatMap(g=>g.methods.map(m=>m.story))||[]))].filter(s=>s!=='All journeys');
      if(selection.story!=='After the League'&&!stories.includes(selection.story))selection.story='After the League';
      const unfiltered=habitatRegions(index,map,{...selection,method:'',species:''});
      const allMethods=[...new Set(unfiltered.flatMap(r=>r.methods.map(m=>m.method)))].sort();
      const names=new Map(unfiltered.flatMap(r=>r.methods.flatMap(m=>m.entries.map(e=>[e.species,e.name]))));
      if(selection.species&&!names.has(selection.species))selection.species='';
      if(selection.method&&!allMethods.includes(selection.method))selection.method='';
      const refresh=(key,value,focus)=>{selection[key]=value;browse(map,weather,selection.time,focus);};
      const filters=element('div',null,'habitat-filters');
      filters.append(select('Pokémon',[['','All Pokémon'],...[...names].sort((a,b)=>a[1].localeCompare(b[1]))],selection.species,(v,focus)=>refresh('species',v,focus)));
      filters.append(select('Method',[['','All methods'],...allMethods.map(m=>[m,m])],selection.method,(v,focus)=>refresh('method',v,focus)));
      filters.append(select('Time',[['morning','Morning'],['day','Day'],['night','Night']],selection.time,(v,focus)=>refresh('time',v,focus)));
      if(stories.length)filters.append(select('Story',[['After the League','After the League'],...stories.filter(s=>s!=='After the League').map(s=>[s,s])],selection.story,(v,focus)=>refresh('story',v,focus)));
      panel.append(filters);
      const regions=habitatRegions(index,map,selection);
      drawOverlay(map,regions);
      const legend=element('div',null,'habitat-legend');
      for(const method of [...new Set(regions.flatMap(r=>r.methods.map(m=>m.method)))]) {
        const item=element('span'),chip=element('i',null,'habitat-chip');chip.style.background=methodColor(method);
        item.append(chip,document.createTextNode(method));legend.append(item);
      }
      panel.append(legend);
      const count=regions.reduce((n,r)=>n+r.cells.length,0);
      panel.append(element('p',count+' catchable tiles · '+regions.length+(regions.length===1?' habitat group':' habitat groups'),'habitat-caption'));
      if(!regions.length)panel.append(element('p','No matching catchable tiles for these conditions.'));
      for(const region of regions) {
        const coord=region.cells[Math.floor(region.cells.length/2)];
        const choice=element('button',null,'habitat-choice');
        const head=element('span',null,'habitat-choice-head');
        const chip=element('i',null,'habitat-chip');chip.style.background=regionColor(region);
        head.append(chip,element('strong',region.label),element('span',region.cells.length+' tiles','habitat-choice-count'));
        const speciesNames=[...new Set(region.methods.flatMap(m=>m.entries.filter(e=>!selection.species||e.species===selection.species).map(e=>e.name)))];
        choice.append(head,element('small',speciesNames.join(' · ')),element('small',region.room+' · X '+coord.x+', Y '+coord.y));
        choice.onclick=()=>focusTile(coord.x,coord.y);
        panel.append(choice);
      }
      restoreFocus(focus);changed();
    } catch(error) {
      if(token===current){hideOverlay();header('Wild encounters unavailable');panel.append(element('p',error.message));}
    }
  }
  return {
    clear({preserveOverlay=false}={}) {
      current++;panel.hidden=true;panel.replaceChildren();marker.hidden=true;overlay.hidden=true;
      if(!preserveOverlay)hideOverlay();
    },
    open:show,
    browse,
    setPeriod(time) {selection.time=time;},
    writeView(params,period) {
      for(const key of habitatViewKeys)params.delete(key);
      if(panel.hidden)return;
      if(overlayOn)params.set('habitatMode','browse');
      if(selection.time!==period)params.set('habitatTime',selection.time);
      if(selection.story!=='After the League')params.set('habitatStory',selection.story);
      if(selection.species)params.set('habitatSpecies',selection.species);
      if(selection.method)params.set('habitatMethod',selection.method);
    },
    setMap(map,weather,time,available,params) {
      button.hidden=!available;toggle.hidden=!available;
      if(!available){hideOverlay();activeMap=null;return;}
      const same=activeMap?.id===map.id;
      if(!same){selection.species='';selection.method='';selection.story='After the League';}
      activeMap=map;selection.weather=weather;selection.time=time;
      if(params) {
        Object.assign(selection,readView(params,time));
        setOverlayMode(params.get('habitatMode')==='browse');
      }
      button.onclick=()=>startBrowse(map,weather,selection.time);
      toggle.onclick=event=>{event.stopPropagation();if(overlayOn)closeTile();else startBrowse(map,weather,selection.time);};
      if(overlayOn)browse(map,weather,selection.time);
    },
  };
}
