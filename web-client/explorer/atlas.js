import { guideAsset, mapPreviewPeriod, createGuideImageLoader } from './guide.js';

const get = id => document.getElementById(id);

export async function loadAtlas(capture) {
  const response = await fetch(guideAsset('/guide/v1/atlas.json'));
  if (!response.ok) return null;
  const data = await response.json();
  if (data.release?.source !== capture.source || data.release.packSha256 !== capture.packSha256 ||
      data.release.contentSha256 !== capture.contentSha256) throw Error('Atlas release mismatch');
  return {...data, tilePixels:capture.tilePixels, addressed:capture.terrainAddressing==='sha256', exits:[], landmarks:[]};
}

export function displayAtlas(data, maps, period, weather, focus) {
  const host = get('atlas'), list = get('areas'), input = get('area-search');
  const views = new Map(maps.map(v=>[v.id,v]));
  const {sheet,panels} = data;
  const nodes = new Map();
  const atlasPeriod=weather==='snow' && sheet['snow-'+period] ? 'snow-'+period : period;
  const preview = guideAsset('atlas-'+atlasPeriod+(data.addressed?'-'+sheet[atlasPeriod]:'')+'.png');
  const byPriority = [...panels].sort((a,b)=>Number(b.town)-Number(a.town) ||
    Number(!!views.get(b.id).route)-Number(!!views.get(a.id).route) || b.width*b.height-a.width*a.height);
  for (const p of byPriority) {
    const view = views.get(p.id);
    const a = document.createElement('a');
    a.className = 'atlas-cell'+(p.region?' inset':'')+(p.town?' town':'');
    a.dataset.map = p.id;
    a.title = view.name;
    a.setAttribute('aria-label',view.name);
    a.draggable = false;
    const [x,y,w,h] = sheet.slots[p.id];
    a.style.backgroundImage = 'url("'+preview+'")';
    a.style.backgroundSize = sheet.width/w*100+'% '+sheet.height/h*100+'%';
    a.style.backgroundPosition = x/(sheet.width-w||1)*100+'% '+y/(sheet.height-h||1)*100+'%';
    const label = document.createElement('span');
    label.textContent = view.route ? 'Route '+view.route : view.name;
    a.append(label);
    host.append(a);
    nodes.set(p.id,{a,label});
  }
  const audit=get('audit-areas'), kind=get('area-kind');
  const matches=p=>!audit.open || !kind.value || (kind.value==='champion'?p?.champion:p?.category===kind.value);
  const locations = new Map(panels.map(p=>[p.id,p]));
  list.replaceChildren();
  input.value='';
  for (const view of [...maps].sort((a,b)=>a.name.localeCompare(b.name,'en',{numeric:true}))) {
    const p = locations.get(view.id);
    const row = document.createElement('div');
    const a = document.createElement('a');
    a.dataset.map = view.id;
    a.textContent = view.name;
    row.append(a);
    row.dataset.route = view.route || '';
    row.dataset.search = (view.name+' '+view.id).toLowerCase().replace(/[^a-z0-9]/g,'');
    if (p) {
      const find = document.createElement('button');
      find.textContent = 'Locate';
      find.setAttribute('aria-label','Locate '+view.name);
      find.onclick = ()=>focus(p);
      row.append(find);
      const evidence=document.createElement('small');
      evidence.className='evidence';
      const info={journey:'Badge journey',optional:'Optional branch',postgame:'After the League',review:'Review access'};
      const route=p.approach?.map(id=>views.get(id).name).join(' → ');
      evidence.textContent=[info[p.category],p.access,route,view.note].filter(Boolean).join(' · ');
      for (const trip of [data.progression?.radio, data.progression?.basin]) {
        if (trip?.city!==p.id) continue;
        for (const id of new Set(trip.stops)) {
          if (locations.has(id)) continue;
          const room=document.createElement('a');
          room.dataset.map=id;
          room.dataset.chapter=trip.chapter-1;
          room.textContent=views.get(id).name;
          evidence.append(room);
        }
      }
      for (const action of p.actions || []) {
        const script=document.createElement('a');
        script.href='/#maps?'+new URLSearchParams({map:action.view,time:period,weather,guide:'audit',audit:action.room+':script:'+action.script});
        script.textContent=action.name+' · '+action.script+' checks '+action.checks.join(', ');
        evidence.append(script);
      }
      if (p.champion) {
        const proof=document.createElement('a');
        proof.href='/#maps?'+new URLSearchParams({map:p.id,time:period,guide:'audit',audit:p.champion.join(':script:')});
        proof.textContent='Champion check · '+p.champion[1];
        evidence.append(proof);
      }
      for (const edge of data.links.filter(l=>l.from===p.id && l.via)) {
        const gate=document.createElement('a');
        gate.dataset.map=edge.via;
        gate.textContent=views.get(edge.to).name+' via '+views.get(edge.via).name;
        evidence.append(gate);
      }
      row.append(evidence);
      const exits = new Set(data.links.filter(l=>l.from===p.id&&locations.has(l.to))
        .map(l=>(l.kind==='flight'?'Flight to ':'')+views.get(l.to).name));
      if (exits.size) {
        const small = document.createElement('small');
        small.textContent = '→ '+[...exits].join(' · ');
        row.append(small);
      }
    } else row.hidden = true;
    list.append(row);
  }
  function filter(){
    const q=input.value.toLowerCase().replace(/[^a-z0-9]/g,'');
    const number=/^(?:route)?(\d+)$/.exec(q);
    for (const row of list.children) {
      const p=locations.get(row.firstChild.dataset.map);
      row.hidden=!matches(p) || (number ? row.dataset.route!==String(Number(number[1]))
        : q ? !row.dataset.search.includes(q) : !p);
    }
    for (const p of panels) nodes.get(p.id).a.classList.toggle('dim',!matches(p));
    list.classList.toggle('audit',audit.open);
  }
  filter();
  input.onkeydown = e=>{
    if (e.key==='Enter') list.querySelector('div:not([hidden]) a')?.click();
  };
  const font = document.createElement('canvas').getContext('2d');
  font.font='bold 12px system-ui';
  for (const item of nodes.values()) item.width=Math.ceil(font.measureText(item.label.textContent).width)+14;
  let last;
  audit.ontoggle=kind.onchange=input.oninput=()=>{filter();if (last) paint(...last);};
  paint.dispose = () => { for (const node of nodes.values()) node.loader?.cancel(); };
  return paint;
  function paint(unit,x,y,w,h,labels) {
    last=[unit,x,y,w,h,labels];
    const used=[];
    const left=Math.round(x*unit-w/2), top=Math.round(y*unit-h/2);
    for (const p of byPriority) {
      const node=nodes.get(p.id);
      const {a,label,width}=node;
      const l=Math.round(p.x*unit), t=Math.round(p.y*unit);
      const pw=Math.round((p.x+p.width)*unit)-l, ph=Math.round((p.y+p.height)*unit)-t;
      const cx=l+pw/2-left, cy=t+ph/2-top;
      const visible=cx+pw/2>=0 && cx-pw/2<w && cy+ph/2>=0 && cy-ph/2<h;
      a.hidden=!visible;
      const image=a.querySelector('img');
      if (visible && unit>2.2) {
        if (!image) {
          const img=new Image();
          img.draggable=false;
          img.alt='';
          img.decoding='async';
          // Keep the correctly colored atlas sheet visible while the detailed
          // image loads. Never replace it with a bad or opposite-season tile.
          const view=views.get(p.id);
          img.hidden=true;
          a.prepend(img);
          node.loader=createGuideImageLoader(img);
          node.loader.show({
            file:guideAsset(view[mapPreviewPeriod(view,period,weather)].file),
            width:view.width*data.tilePixels,height:view.height*data.tilePixels,
            onReady:()=>{img.hidden=false;},
          });
        }
      } else if (image) {
        node.loader?.cancel();
        image.remove();
      }
      if (!visible) continue;
      Object.assign(a.style,{left:l+'px',top:t+'px',width:pw+'px',height:ph+'px'});
      label.hidden=true;
      if (!labels || !matches(p) || (!p.town && pw<35)) continue;
      const offset=pw/2+width/2+9;
      const choices=pw<width+14 ? (cx<w/2?[-offset,offset,0]:[offset,-offset,0]) : [0];
      for (const dx of choices) {
        const lx=cx+dx-width/2, ly=cy-10;
        if (lx<1||lx+width>w-1||ly<1||ly+20>h-1 ||
            used.some(r=>lx<r.right+6 && lx+width>r.x-6 && Math.abs(ly-r.y)<24)) continue;
        if (dx && byPriority.some(q=>q!==p && lx+width>q.x*unit-left && lx<(q.x+q.width)*unit-left &&
            ly+20>q.y*unit-top && ly<(q.y+q.height)*unit-top)) continue;
        label.style.marginLeft=dx+'px';
        label.className=dx<0?'west':dx>0?'east':'';
        label.hidden=false;
        used.push({x:lx,right:lx+width,y:ly});
        break;
      }
    }
  };
}
