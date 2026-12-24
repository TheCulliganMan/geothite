// Coordinates are runtime walking tiles, north up. Only an actual boundary
// crossing constrains geography. Doors never imply a shared edge.
import assert from 'node:assert/strict';
import { legs } from '../web-client/explorer/guide.js';

// Reviewed side trips off the earned-party itinerary. Never classify an
// unfamiliar area from its shape. In particular, the headwaters field trip
// has a League denial branch even though it leaves the numbered gym legs.
const branches = [
  ['brainerd','route-15','detroit-lakes','detroit-lakes-approach','route-16','moorhead'],
  ['route-15','staples-rail-junction'], ['route-16','prairie-field-margin'],
  ['route-16','former-shores'], ['lake-itasca','route-19'],
  ['brainerd','route-18','mille-lacs'],
  ['bemidji','bemidji-northwoods','route-17','international-falls'],
  ['bemidji-northwoods','bemidji-layered-fen'], ['bemidji-northwoods','bemidji-tall-tale-trail'],
  ['boundary-waters','route-20','rainy-river-icefields'],
  ['boundary-waters','preserve-pine-entry','boundary-preserve'],
  ['marais-cedar-approach','devils-kettle'],
  ['st-paul','fairgrounds'], ['route-11','ely-shore-pass'],

];

// The two flights shorten the return to St. Paul. The walking witness still
// has to reach the depot, use each real stair and come back outside.
function radioTrip(world,story,links) {
  const south=story?.stages.find(s=>s.id==='radio-flight-south')?.flight;
  if (!south || !story.witness.complete) return;
  const north=story.stages.find(s=>s.id==='radio-flight-north').flight;
  const station=story.stages.find(s=>s.id==='radio-hatch');
  const steps=story.witness.steps;
  const start=steps.findIndex(s=>s.stage==='radio-hatch');
  const end=steps.findIndex(s=>s.stage==='radio-clear');
  const route=steps.slice(start,end+2).flatMap(s=>s.via);
  const views=new Map(world.maps.map(r=>[r.id,r.view]));
  const first=route.findIndex(e=>views.get(e.from)===south.to && e.to===station.map);
  const last=route.findIndex(e=>e.from===station.map && views.get(e.to)===north.from);
  assert.ok(first>=0 && last>first && north.to===south.from, 'Incomplete Union Depot return');
  links.push(south,north);
  const stops=[south.from,south.to];
  for (const edge of route.slice(first,last+1)) {
    const from=views.get(edge.from), to=views.get(edge.to);
    assert.equal(stops.at(-1),from);
    if (!links.some(l=>l.from===from && l.to===to && l.kind==='door'))
      links.push({from,to,kind:'door',requires:edge.requires});
    stops.push(to);
  }
  stops.push(north.to);
  return {chapter:station.chapter, city:south.to, depot:station.view, stops};
}

function progression(panels,links,world,story) {
  const radio=radioTrip(world,story,links);
  const journey=new Set(legs.flat());
  const lobby=world.maps.find(r=>r.id==='MnLeagueLobby')?.scripts;
  const register=lobby?.MnElyRegister || [];
  const required=new Set([...register,...(lobby?.MnElySurveyDenied||[])]
    .filter(s=>s.action==='requires/checks' && s.flag).map(s=>s.flag));
  const travel=(from,to)=>links.find(l=>l.from===from && l.to===to && !['exit','water'].includes(l.kind));
  const itinerary=legs.flatMap((leg,i)=>{
    const path=radio?.chapter===i+1 ? [...radio.stops,...leg.slice(1)] : leg;
    return path.slice(1).map((to,j)=>travel(path[j],to));
  });
  const reviewed=Boolean(story?.witness.complete) && itinerary.every(Boolean) && required.has('EVENT_MN_SURVEY_RESTORED') &&
    [...required].filter(f=>/^ENGINE_.*BADGE$/.test(f)).length===8 &&
    required.has('EVENT_MN_HEADWATERS_READING');
  const paths=new Map();
  for (const branch of branches) {
    for (let i=1;i<branch.length;i++) {
      if (!travel(branch[i-1],branch[i])) break;
      paths.set(branch[i],branch.slice(0,i+1));
    }
  }
  // These crossings require water travel. They are never evidence for a
  // walking itinerary, even if both banks appear in the same chapter.
  const waterways = new Map([
    ['mississippi-confluence','route-3'], ['lower-woods','st-paul'],
    ['winona-river-mouth','winona'], ['upstream-woods','route-5'],
  ]);
  for (const [to,from] of waterways) {
    if (links.some(l=>l.from===from && l.to===to && l.kind==='water')) paths.set(to,[from,to]);
  }
  for (const p of panels) {
    const rooms=world.maps.filter(r=>r.view===p.id);
    const scripts=rooms.flatMap(r=>Object.entries(r.scripts).map(([id,ops])=>({room:r.id,id,ops})));
    const grants=scripts.some(s=>s.ops.some(o=>o.action==='sets' && required.has(o.flag)));
    const category=journey.has(p.id)?'journey':reviewed && !story.witness.visited.includes(p.id) && paths.has(p.id) && !grants?'optional':'review';
    const champion=scripts.find(s=>s.ops.some(o=>o.action==='requires/checks' && o.flag==='EVENT_MN_LEAGUE_CHAMPION'));
    p.category=category;
    if (radio) {
      const ride=story.stages.find(s=>s.flight?.from===p.id);
      if (ride) p.access=ride.title+(ride.until.includes('EVENT_MN_RADIO_ICE_CLEAR')
        ? ' · After badge 6, before the all clear' : ' · After badge 6, before badge 7');
    }
    if (category==='optional' && waterways.has(p.id)) p.access='Water crossing';
    if (p.id==='room-mnstillrootgrove') {
      const trail=world.maps.find(m=>m.id==='MnR08C00R00')?.scripts.MnStillrootTrail;
      if (trail?.some(o=>o.predicate?.flag==='EVENT_MN_LEAGUE_CHAMPION' &&
          o.condition==='false / no' && o.target==='MnStillrootClosed')) {
        p.category='postgame';
        p.entry={room:'MnR08C00R00',script:'MnStillrootTrail',requires:['EVENT_MN_LEAGUE_CHAMPION']};
      }
    }
    // These are checks made by named actions, never a claim about walking
    // across the boundary. Unknown and dynamic dispatch stays in local Guide.
    const actions = {MnFallsArrivalQualify:'Winter arrival credit',
      MN_ITASCA_MARKER:'Headwaters marker',MnElyRegister:'League registration'};
    const context=[...rooms];
    for (const l of links.filter(l=>l.from===p.id&&l.kind==='door'))
      context.push(...world.maps.filter(r=>r.view===l.to && r.id==='MnLeagueLobby'));
    for (const room of context) for (const [script,name] of Object.entries(actions)) {
      const checks=(room.scripts[script]||[]).filter(o=>o.action==='requires/checks'&&o.flag).map(o=>o.flag);
      if (checks.length) (p.actions??=[]).push({name,room:room.id,view:room.view,script,checks});
    }
    if (category==='optional') p.approach=paths.get(p.id);
    if (champion) p.champion=[champion.room,champion.id];
  }
  return {registration:register.length?'MnLeagueLobby:MnElyRegister':null,
    checks:[...required],reviewed,itinerary,radio};
}

const steps = {west:[-1,0], east:[1,0], north:[0,-1], south:[0,1]};
const overlaps = (a,b,gap=0) => a.x < b.x+b.width+gap && b.x < a.x+a.width+gap &&
  a.y < b.y+b.height+gap && b.y < a.y+a.height+gap;
const shift = (p,x,y) => ({...p,x:p.x+x,y:p.y+y});

export function worldAtlas(manifest,world,native,story) {
  const {atlas,rooms} = native;
  const views = new Map(manifest.maps.map(v=>[v.id,v]));
  const sections = new Map();
  for (const view of views.values()) for (const section of view.sections)
    sections.set(section.map,{...section,id:view.id});
  const towns = new Set(world.maps.filter(r=>r.environment==='TOWN').map(r=>r.view));
  const outside = new Set(world.maps.filter(r=>r.environment==='ROUTE'||towns.has(r.view)).map(r=>r.view));
  assert(outside.size && !views.has('atlas'));
  assert.deepEqual(new Set(Object.keys(atlas.slots)),outside);
  const groups = new Map(), links = [], seams = new Map();
  const add = (from,to,kind,via) => {
    if (from!==to && to && !links.some(l=>l.from===from && l.to===to && l.kind===kind))
      links.push({from,to,kind,via});
  };
  for (const id of outside) {
    const {width,height,exits} = views.get(id);
    assert.deepEqual(atlas.slots[id].slice(2),[2*width,2*height]);
    const [x,y,w,h]=atlas.slots[id];
    assert(x>=0 && y>=0 && x+w<=atlas.width && y+h<=atlas.height);
    groups.set(id,[{id,width,height,x:0,y:0,town:towns.has(id)}]);
    for (const e of exits) if (!e.generatedWarp) add(id,e.to,e.water?'water':'exit');
  }
  for (const room of world.maps) {
    const a=sections.get(room.id);
    if (!outside.has(a.id)) continue;
    for (const door of room.doors) if (!door.dynamic && !door.arrivalOnly) add(a.id,door.toView,'door');
    for (const e of rooms[room.id].seams) {
      const b=sections.get(e.to);
      if (!b || !outside.has(b.id) || a.id===b.id) continue;
      const [dx,dy]=steps[e.direction];
      const x=a.x+e.x+dx-b.x-e.toX, y=a.y+e.y+dy-b.y-e.toY;
      const key=[a.id,b.id,x,y].join(':');
      if (!seams.has(key)) seams.set(key,{from:a.id,to:b.id,x,y,count:0});
      seams.get(key).count++;
    }
  }
  // Keep the actual intervening gate, even when the authored travel list
  // abbreviates a pair of warps as a town-to-town link.
  for (const gate of world.maps.filter(r=>r.environment==='GATE')) {
    for (const incoming of links.filter(l=>l.kind==='door' && l.to===gate.view)) {
      for (const d of gate.doors) if (!d.dynamic && !d.arrivalOnly && outside.has(d.toView) && d.toView!==incoming.from)
        add(incoming.from,d.toView,'gate',gate.view);
    }
  }
  // Join wider crossings first. Leave inconsistent loops or colliding
  // rectangles as travel links instead of overwriting any terrain.
  for (const edge of [...seams.values()].sort((a,b)=>b.count-a.count)) {
    const {from,to,x,y}=edge, left=groups.get(from), right=groups.get(to);
    if (left===right) continue;
    const a=left.find(p=>p.id===from), b=right.find(p=>p.id===to);
    const moved=right.map(p=>shift(p,a.x+x-b.x,a.y+y-b.y));
    if (moved.some(p=>left.some(q=>overlaps(p,q)))) continue;
    left.push(...moved);
    for (const p of moved) groups.set(p.id,left);
  }
  const regions=[...new Set(groups.values())].sort((a,b)=>b.length-a.length);
  const placed=[];
  for (const [i,region] of regions.entries()) {
    const ids=new Set(region.map(p=>p.id));
    const anchor=placed.find(p=>links.some(l=>(ids.has(l.from)&&l.to===p.id)||(ids.has(l.to)&&l.from===p.id)));
    let dx=0,dy=0;
    if (i) {
      const cx=(anchor?.x??0)-region[0].x, cy=(anchor?.y??0)-region[0].y;
      // Search outwards in tile space for a free inset near a travel link.
      search: for (let r=0;;r+=12) for (let k=-r;k<=r;k+=12)
        for (const [x,y] of [[r,k],[-r,k],[k,r],[k,-r]]) {
          dx=cx+x; dy=cy+y;
          if (!region.some(p=>placed.some(q=>overlaps(shift(p,dx,dy),q,18)))) break search;
        }
    }
    placed.push(...region.map(p=>({...shift(p,dx,dy),region:i})));
  }
  const minX=Math.min(...placed.map(p=>p.x)), minY=Math.min(...placed.map(p=>p.y));
  const panels=placed.map(p=>shift(p,-minX,-minY));
  const byId=new Map(panels.map(p=>[p.id,p]));
  for (const e of seams.values()) {
    const a=byId.get(e.from), b=byId.get(e.to);
    e.joined=a.region===b.region && b.x-a.x===e.x && b.y-a.y===e.y;
    add(a.id,b.id,e.joined?'seam':'inset');
  }
  for (const p of panels) assert(!panels.some(q=>p!==q&&overlaps(p,q)));
  return {progression:progression(panels,links,world,story),id:'atlas',name:'World atlas',width:Math.max(...panels.map(p=>p.x+p.width)),
    height:Math.max(...panels.map(p=>p.y+p.height)),panels,links,seams:[...seams.values()],sheet:atlas};
}
