import { guideAsset } from './guide.js';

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

const element=(tag,text,cls)=>{const node=document.createElement(tag); if(text)node.textContent=text;if(cls)node.className=cls;return node;};
const percent=(n,d)=>new Intl.NumberFormat(undefined,{style:'percent',maximumFractionDigits:1}).format(n/d);
const title=value=>value[0].toUpperCase()+value.slice(1);

export function createHabitats(capture, focusTile, closeTile) {
  const panel=document.getElementById('habit-detail');
  const button=document.getElementById('habit-browse');
  const marker=document.getElementById('habit-marker');
  let current=0, request;
  function read() {
    request ??= fetch(guideAsset('encounters.json')).then(async response=>{
      if (!response.ok) throw Error('Habitat index unavailable');
      const index=await response.json();
      if (index.schema!==1 || index.source!==capture.source || index.packSha256!==capture.packSha256 ||
          index.contentSha256!==capture.contentSha256 || index.catalogSha256!==capture.catalogSha256 ||
          index.edition!==capture.hostedEdition || index.version!==capture.hostedVersion)
        throw Error('Habitat data belongs to a different release');
      return index;
    }).catch(error=>{request=null;throw error;});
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
    for (const [value,text] of choices) control.add(new Option(text,value));
    control.value=selected;
    control.onchange=()=>onchange(control.value);
    wrap.append(control);
    return wrap;
  }
  function render(at, selection, coords) {
    const {group,room,localX,localY}=at;
    header(group.label);
    panel.append(element('p',coords+' · Wild encounters','habitat-caption'));
    if (!group.methods.length) {
      panel.append(element('p','No ordinary wild encounter is configured at this tile. Try grass, cave floor, open water or a marked field encounter.'));return;
    }
    const story=[...new Set(group.methods.map(m=>m.story).filter(s=>s!=='All journeys'))];
    if (story.length && !story.includes(selection.story)) selection.story=story[0];
    const filters=element('div',null,'habitat-filters');
    filters.append(select('Encounter time',[['morning','Morning (4–10 am)'],['day','Day (10 am–6 pm)'],['night','Night (6 pm–4 am)']],selection.time,value=>{selection.time=value;render(at,selection,coords);}));
    if (story.length) filters.append(select('Story state',story.map(s=>[s,s]),selection.story,value=>{selection.story=value;render(at,selection,coords);}));
    panel.append(filters);
    const methods=group.methods.filter(m=>(!m.time||m.time===selection.time) &&
      (!m.weather||m.weather===selection.weather) &&
      (m.story==='All journeys'||m.story===selection.story));
    const summary=element('p','Rates are from the installed game’s tables. Species % is conditional on a successful encounter or bite.','habitat-caption');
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
        ?'per cast · fish from the frozen surface with a rod (Surf badge for ice access)'
        :method.method.endsWith('Rod')?'per cast · needs rod and a bank or permitted canoe'
        : ['Headbutt','Rock Smash'].includes(method.method)?'per use'
        : 'base chance per eligible step';
      if (method.method==='Surf') event+=' · water traversal required';
      card.append(element('small',event+' · '+method.condition+(method.forecast?' · Sample: '+method.forecast.toLowerCase():'')));
      if (!method.entries.length) card.append(element('p','None under these conditions.'));
      else {
        const table=element('table',null,'habitat-table');
        const thead=element('thead'),labels=element('tr');
        for (const column of ['Pokémon','Base Lv.','Chance']) labels.append(element('th',column));
        thead.append(labels);table.append(thead);
        const body=element('tbody');
        for (const mon of method.entries) {
          const row=element('tr'),name=element('td');
          const link=element('a',mon.name);
          link.href='/pokedex/species/'+encodeURIComponent(mon.name.toLowerCase())+'.html';
          name.append(link);
          const levels=mon.low===mon.high?String(mon.low):mon.low+'–'+mon.high;
          const chance=element('td',percent(mon.weight,method.weightOutOf),'habitat-weight');
          chance.title=mon.weight+' / '+method.weightOutOf+' species outcomes';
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
      render(at,{time,weather,story:'After the League'},'X '+x+' · Y '+y);
      panel.focus({preventScroll:true});
    } catch(error) {
      if(token===current) {header('Wild encounters unavailable');panel.append(element('p',error.message));}
    }
  }
  async function browse(map,weather,time) {
    const token=++current;
    marker.hidden=true;
    header('Habitats in '+map.name);
    panel.append(element('p','Tap a map tile to inspect exactly what can appear there, or choose a habitat below.'));
    panel.parentElement.scrollTop=0;
    try {
      const index=await read();
      if (token!==current) return;
      const samples=habitatSamples(index,map,weather);
      if(!samples.length) panel.append(element('p','No ordinary wild encounter locations in this map.'));
      for (const sample of samples) {
        const choice=element('button',sample.label+' · '+sample.x+', '+sample.y,'habitat-choice');
        choice.onclick=()=>focusTile(sample.x,sample.y);panel.append(choice);
      }
      panel.focus({preventScroll:true});
    } catch(error) {
      if(token===current) {header('Wild encounters unavailable');panel.append(element('p',error.message));}
    }
  }
  return {
    clear() {current++;panel.hidden=true;panel.replaceChildren();marker.hidden=true;},
    open:show,
    browse,
    setMap(map,weather,time,available) {
      button.hidden=!available;
      button.onclick=()=>browse(map,weather,time);
    },
  };
}
