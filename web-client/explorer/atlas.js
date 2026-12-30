import { guideAsset, mapPreviewPeriod, createGuideImageLoader } from './guide.js';
import { overviewRow } from './overview3d.js';

const get = id => document.getElementById(id);

async function readSheet(url, capture, kind) {
  const response = await fetch(guideAsset(url), {cache:'no-cache'});
  if (!response.ok) throw Error('Missing '+kind);
  const data = await response.json();
  if (data.kind !== kind || data.release?.source !== capture.source || data.release.packSha256 !== capture.packSha256 ||
      data.release.contentSha256 !== capture.contentSha256 || data.release.version !== capture.hostedVersion ||
      data.release.edition !== capture.hostedEdition) throw Error('Atlas release mismatch');
  return data;
}

export async function loadAtlas(capture) {
  const data = await readSheet('/guide/v1/atlas.json',capture,'atlas');
  return {...data, tilePixels:capture.tilePixels, addressed:capture.terrainAddressing==='sha256', exits:[], landmarks:[]};
}

// Fit these panels in the real world, preserving the rest of the geography
// around them. No inset or alternate scale is used for the coast.
export function northShore(atlas) {
  const ids = ['ely','ely-shore-pass','boundary-waters','route-13','route-12','route-11',
    'grand-marais','marais-cedar-approach'];
  const panels = ids.map(id=>atlas.panels.find(p=>p.id===id));
  if (panels.some(p=>!p)) return null;
  const x = Math.min(...panels.map(p=>p.x)), y = Math.min(...panels.map(p=>p.y));
  const width = Math.max(...panels.map(p=>p.x+p.width))-x;
  const height = Math.max(...panels.map(p=>p.y+p.height))-y;
  return {...atlas, region:'north-shore',name:'Ely & North Shore',bounds:{x,y,width,height},focus:ids};
}

// Every view has the same walking-tile scale. An index has no geographic
// adjacency, so give its tiles visible gutters and no implied road links.
export async function loadGallery(atlas, maps, capture) {
  const {slots} = await readSheet(atlas.gallery,capture,'gallery');
  const panels = [];
  const gap=5;
  const area = maps.reduce((n,m)=>n+(m.width+gap)*(m.height+gap),0);
  const limit = Math.sqrt(area*1.35);
  let x=0, y=0, width=0, height=0;
  for (const {id,width:w,height:h} of [...maps].sort((a,b)=>b.height-a.height || b.width-a.width)) {
    if (slots[id]?.[2] !== w*2 || slots[id]?.[3] !== h*2) throw Error('Invalid preview for '+id);
    if (x+w>limit) {x=0; y=height+gap;}
    panels.push({x,y,id,width:w,height:h});
    width=Math.max(width,x+w);
    height=Math.max(height,y+h);
    x+=w+gap;
  }
  return {...atlas, id:'all',name:'All maps',sheet:{...atlas.sheet,slots},panels,width,height,links:[]};
}

// Keep the world atlas responsive when native overheads are much larger
// than the compact Classic sprite sheet. Only visible sections enter the
// bounded queue; panning or changing season cancels superseded requests.
export function createAtlasRequests(limit=4) {
  const waiting=new Map(),active=new Map();
  let disposed=false;
  function drain() {
    if(disposed) return;
    while(active.size<limit && waiting.size) {
      const [key,job]=waiting.entries().next().value;
      waiting.delete(key);active.set(key,job);
      job.start(()=>{
        if(active.get(key)!==job || disposed) return;
        active.delete(key);drain();
      });
    }
  }
  function stop(key) {
    const job=active.get(key)||waiting.get(key);
    if(!job)return;
    active.delete(key);waiting.delete(key);job.cancel();
  }
  return {
    add(key,start,cancel) {
      if(disposed||active.has(key)||waiting.has(key))return;
      waiting.set(key,{start,cancel});drain();
    },
    retain(visible) {
      for(const key of [...waiting.keys(),...active.keys()]) if(!visible.has(key))stop(key);
      drain();
    },
    dispose() {
      disposed=true;
      for(const key of [...waiting.keys(),...active.keys()])stop(key);
    },
  };
}

export function displayAtlas(data, maps, period, weather, focus, nativeOverviews=null, onFailure) {
  const host = get('atlas'), list = get('areas'), input = get('area-search');
  const views = new Map(maps.map(v=>[v.id,v]));
  const {sheet,panels} = data;
  const gallery = data.id==='all';
  const nodes = new Map();
  const requests=createAtlasRequests();
  const viewParams=nativeOverviews?{render:'3d'}:{};
  const atlasPeriod=weather==='snow' && sheet['snow-'+period] ? 'snow-'+period : period;
  const preview = guideAsset('atlas-'+atlasPeriod+(data.addressed?'-'+sheet[atlasPeriod]:'')+'.png');
  const featured = data.focus ?? (gallery ? [] : ['ely-shore-pass','ely','boundary-waters']);
  const priority = p => featured.includes(p.id) ? featured.length-featured.indexOf(p.id) : 0;
  const byPriority = [...panels].sort((a,b)=>priority(b)-priority(a) || Number(b.town)-Number(a.town) ||
    Number(!!views.get(b.id).route)-Number(!!views.get(a.id).route) || b.width*b.height-a.width*a.height);
  for (const p of byPriority) {
    const view = views.get(p.id);
    const a = document.createElement('a');
    a.className = 'atlas-cell'+(p.region?' inset':'')+(p.town?' town':'')+(nativeOverviews?' native-atlas-cell':'');
    a.dataset.map = p.id;
    a.title = view.name+' · '+p.width+' × '+p.height+' tiles';
    a.setAttribute('aria-label',a.title);
    a.draggable = false;
    // The north end of Route 11 wraps around Grand Marais. Give irregular
    // panels pointer targets only on the sections the game actually renders.
    if (view.sections?.reduce((area,s)=>area+s.width*s.height,0)<p.width*p.height) {
      a.classList.add('irregular');
      for (const s of view.sections) {
        const hit=document.createElement('i');
        Object.assign(hit.style,{left:s.x/p.width*100+'%',top:s.y/p.height*100+'%',
          width:s.width/p.width*100+'%',height:s.height/p.height*100+'%'});
        a.append(hit);
      }
    }
    if(!nativeOverviews) {
      const [x,y,w,h] = sheet.slots[p.id];
      a.style.backgroundSize = sheet.width/w*100+'% '+sheet.height/h*100+'%';
      a.style.backgroundPosition = x/(sheet.width-w||1)*100+'% '+y/(sheet.height-h||1)*100+'%';
    } else {
      a.dataset.terrain='pending';
      a.title=view.name+' - Native 3D overhead pending';
      a.setAttribute('aria-label',a.title);
    }
    const label = document.createElement('span');
    label.textContent = data.focus && p.id==='route-11' ? 'North Shore' : view.route ? 'Route '+view.route : view.name;
    a.append(label);
    host.append(a);
    nodes.set(p.id,{a,label});
  }
  // One checked sheet backs every overview tile, including retry after a
  // release change. A failed request must not leave a grid of empty links.
  const sheetImage=new Image();
  const sheetLoader=createGuideImageLoader(sheetImage);
  if (!nativeOverviews) sheetLoader.show({
    file:preview,width:sheet.width,height:sheet.height,
    onReady:()=>{
      host.style.setProperty('--atlas-sheet','url("'+sheetImage.src+'")');
      host.setAttribute('aria-busy','false');
    },
    onLoading:()=>host.setAttribute('aria-busy','true'),
    onFailure,
  });
  const audit=get('audit-areas'), kind=get('area-kind');
  function highlight(row,id) {
    const cell=nodes.get(id)?.a;
    if (!cell) return;
    row.onpointerenter=row.onfocusin=()=>cell.classList.add('locating');
    row.onpointerleave=row.onfocusout=()=>cell.classList.remove('locating');
  }
  for (const row of get('shore-sizes').children) highlight(row,row.dataset.map);
  audit.hidden=gallery;
  const matches=p=>gallery || !audit.open || !kind.value || (kind.value==='champion'?p?.champion:p?.category===kind.value);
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
    row.dataset.search = [view.name,view.id,view.subtitle].join(' ').toLowerCase().replace(/[^a-z0-9]/g,'');
    if (p) {
      highlight(row,p.id);
      const size=document.createElement('small');
      size.textContent=p.width+' × '+p.height+' tiles';
      a.append(size);
      const find = document.createElement('button');
      find.textContent = 'Locate';
      find.setAttribute('aria-label','Locate '+view.name);
      find.onclick = ()=>focus(p);
      row.append(find);
      if (gallery) {list.append(row);continue;}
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
        script.href='/#maps?'+new URLSearchParams({map:action.view,time:period,weather,guide:'audit',audit:action.room+':script:'+action.script,...viewParams});
        script.textContent=action.name+' · '+action.script+' checks '+action.checks.join(', ');
        evidence.append(script);
      }
      if (p.champion) {
        const proof=document.createElement('a');
        proof.href='/#maps?'+new URLSearchParams({map:p.id,time:period,weather,guide:'audit',audit:p.champion.join(':script:'),...viewParams});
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
    let found=0;
    for (const row of list.children) {
      const p=locations.get(row.firstChild.dataset.map);
      row.hidden=!matches(p) || (number ? row.dataset.route!==String(Number(number[1]))
        : q ? !row.dataset.search.includes(q) : !p);
      if (!row.hidden) found++;
      if (p) nodes.get(p.id).a.classList.toggle('dim',row.hidden);
    }
    const empty=get('no-areas');
    if (empty) empty.hidden=found>0;
    list.classList.toggle('audit',!gallery && audit.open);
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
  paint.dispose = () => {
    sheetLoader.cancel();
    host.style.removeProperty('--atlas-sheet');
    host.removeAttribute('aria-busy');
    requests.dispose();
    for (const node of nodes.values()) {
      node.loader?.cancel();
      node.a.querySelector('img')?.removeAttribute('src');
    }
  };
  return paint;
  function paint(unit,x,y,w,h,labels) {
    last=[unit,x,y,w,h,labels];
    host.classList.toggle('native-scale',unit>=data.tilePixels);
    const used=[];
    const left=Math.round(x*unit-w/2), top=Math.round(y*unit-h/2);
    const panelBox=p=>{
      const l=Math.round(p.x*unit), t=Math.round(p.y*unit);
      const pw=Math.round((p.x+p.width)*unit)-l, ph=Math.round((p.y+p.height)*unit)-t;
      const cx=l+pw/2-left, cy=t+ph/2-top;
      return {l,t,pw,ph,cx,cy,visible:cx+pw/2>=0 && cx-pw/2<w && cy+ph/2>=0 && cy-ph/2<h};
    };
    const details = nativeOverviews || unit>2.2;
    requests.retain(new Set(details ? panels.filter(p=>panelBox(p).visible).map(p=>p.id) : []));
    for (const p of byPriority) {
      const node=nodes.get(p.id);
      const {a,label,width}=node;
      const {l,t,pw,ph,cx,cy,visible}=panelBox(p);
      a.hidden=!visible;
      const image=a.querySelector('img');
      if (visible && details) {
        if (!image) {
          const img=new Image();
          img.draggable=false;
          img.alt='';
          img.decoding='async';
          const view=views.get(p.id);
          const status=newState=>{
            if(!nativeOverviews)return;
            a.dataset.terrain=newState;
            a.title=view.name+' - Native 3D overhead'+(newState==='ready'?'':newState==='failed'?' unavailable; open map to retry':' pending');
            a.setAttribute('aria-label',a.title);
            a.setAttribute('aria-busy',newState==='pending');
          };
          // Classic may retain its matching compact sheet. Native mode has
          // no Classic fallback: a pending section is explicitly a placeholder.
          img.hidden=true;
          a.prepend(img);
          node.loader=createGuideImageLoader(img);
          const row=overviewRow(view,mapPreviewPeriod(view,period,weather),nativeOverviews,nativeOverviews?'3d':'2d');
          const start=done=>{
            if(!row) {status('failed');done();return;}
            node.loader.show({
              file:guideAsset(row.file),
              width:view.width*data.tilePixels,height:view.height*data.tilePixels,
              onLoading:()=>status('pending'),
              onReady:()=>{img.hidden=false;status('ready');done();},
              onFailure:()=>{status('failed');done();},
            });
          };
          requests.add(p.id,start,()=>{node.loader.cancel();img.removeAttribute('src');});
        }
      } else if (image) {
        node.loader?.cancel();
        image.removeAttribute('src');
        image.remove();
        if(nativeOverviews) {
          a.dataset.terrain='pending';
          a.title=views.get(p.id).name+' - Native 3D overhead pending';
          a.setAttribute('aria-label',a.title);
        }
      }
      if (!visible) continue;
      Object.assign(a.style,{left:l+'px',top:t+'px',width:pw+'px',height:ph+'px'});
      label.hidden=true;
      if (!labels || a.classList.contains('dim') || (gallery ? pw<width+8 || ph<32 : !priority(p) && !p.town && pw<35)) continue;
      const offset=pw/2+width/2+9;
      const side=cx<w/2?-1:1;
      const choices=pw<width+14 ? [side*offset,-side*offset] : [];
      // Leave the pass visible even when the adjacent coast fills the usual
      // label space. Extend the leader to the first clear margin at this scale.
      if (choices.length && priority(p) && !data.focus) {
        const row=panels.filter(q=>q.y*unit-top<cy+10 && (q.y+q.height)*unit-top>cy-10);
        const right=Math.max(...row.map(q=>(q.x+q.width)*unit-left));
        const west=Math.min(...row.map(q=>q.x*unit-left));
        choices.push(right+width/2+10-cx,west-width/2-10-cx);
      }
      choices.push(0);
      for (const dx of choices) {
        const lx=cx+dx-width/2, ly=cy-10;
        if (lx<1||lx+width>w-1||ly<1||ly+20>h-1 || (lx<Math.min(w*.25,125)+28 && ly+20>h-48) ||
            used.some(r=>lx<r.right+6 && lx+width>r.x-6 && Math.abs(ly-r.y)<24)) continue;
        if (dx && byPriority.some(q=>q!==p && lx+width>q.x*unit-left && lx<(q.x+q.width)*unit-left &&
            ly+20>q.y*unit-top && ly<(q.y+q.height)*unit-top)) continue;
        label.style.marginLeft=dx+'px';
        label.style.setProperty('--leader',Math.max(10,Math.abs(dx)-(pw+width)/2+1)+'px');
        label.className=dx<0?'west':dx>0?'east':'';
        label.hidden=false;
        used.push({x:dx>0?cx+pw/2:lx,right:dx<0?cx-pw/2:lx+width,y:ly});
        break;
      }
    }
  };
}
