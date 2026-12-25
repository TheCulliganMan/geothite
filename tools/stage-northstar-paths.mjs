// Bounded inspection of a static on-foot graph, never a gameplay dispatcher.
// Rust supplies each allowed directed step, seam landing and sight cell.
import assert from 'node:assert/strict';

import { minimumBattles } from './stage-northstar-minimum.mjs';
import { actorVisibility, availability } from './stage-northstar-progress.mjs';

const steps = [[0,-1],[1,0],[0,1],[-1,0]];

// Each ladder has a separate arrival anchor. Some are in isolated parts
// of the same map. Entering one does not reach every other ladder.
function stairWing(room, warp) {
  const pair=Math.ceil(warp/2);
  if (room==='MnDepotSorting' && (pair===3 || pair===4)) return 'annex';
  if (room==='MnDepotExchange' && pair===4) return 'east';
  if (room==='MnDepotVault' && pair===3) return 'east';
  if (room==='MnDepotUplink' && pair===2) return 'east';
  // The Narrows cross under the river. The two return stairs at the
  // Falls lead directly to the Fork and stay on their respective banks.
  if (room==='MnBoundaryNarrows') return pair===1 || pair===3 ? 'west' : 'east';
  if (room==='MnBoundaryFalls') return pair===1 || pair===4 ? 'west' : 'east';
}

function passage(room, door, retired) {
  function gate(script, requires, details={}) {
    const callback=room.triggers.find(t=>t.script===script && t.scene?.startsWith('MAPCALLBACK_'));
    const ops=room.scripts[script];
    assert.ok(callback && ops, 'Missing passage callback '+script);
    const labels=ops.some(s=>s.target===script+'OnAir')?[script,script+'OnAir']:[script];
    const checks=requires.map(flag=>labels.flatMap(id=>room.scripts[id]).find(s=>s.action==='requires/checks' && s.flag===flag));
    assert.ok(checks.every(Boolean),'Missing passage requirement in '+script);
    return {script,at:checks[0].at,requires,...details};
  }
  function guarded(script, requirements, replaces=requirements) {
    const ops=room.scripts[script];
    const anyOf=ops.some(s=>s.condition==='true / yes' && s.predicate?.flag==='EVENT_MN_BASIN_FOREMAN')
      && !requirements.includes('EVENT_MN_BASIN_FOREMAN') ? [...retired,'EVENT_MN_BASIN_FOREMAN'] : retired;
    assert.ok(retired.length && anyOf.every(flag=>ops.some(s=>
      s.condition==='true / yes' && s.predicate?.flag===flag)), 'Missing return path in '+script);
    return gate(script,requirements,{legacy:{anyOf,replaces}});
  }
  switch (room.id+'>'+door.toMap) {
    case 'MnStPaulUnionDepot>MnDepotSorting':
      return gate('MnRadioHatch',['ENGINE_GLACIERBADGE','EVENT_MN_LIGHTHOUSE_SIGNAL','EVENT_MN_RADIO_ICE_ALERT'],
        {until:retired});
    case 'MnDepotSorting>MnDepotExchange':
      if (door.targetWarp===8) return gate('MnRadioSortingDoors',['EVENT_MN_RADIO_ICE_PASS']);
      break;
    case 'MnDepotVault>MnIceLineRoom':
      return gate('MnRadioVaultDoors',['EVENT_MN_RADIO_ICE_POWER']);
    case 'MnIceLineRoom>MnDepotYard':
      return gate('MnRadioLineDoors',['EVENT_MN_RADIO_ICE_FEED']);
    case 'MnDepotYard>MnDepotUplink':
      return gate('MnRadioYardTracks',['EVENT_MN_RADIO_ICE_TRAIN']);
    case 'MnBoundaryWatersSurveyShelter>MnBoundaryLift':
      return guarded('MnArcShelterHatch',['EVENT_MN_RADIO_ICE_CLEAR','EVENT_MN_ARC_LINK_SENT'],['EVENT_MN_RADIO_ICE_CLEAR']);
    case 'MnBoundaryLift>MnBoundarySluice':
      return guarded('MnBasinLiftTiles',['EVENT_MN_BASIN_WORKER']);
    case 'MnBoundaryLift>MnBoundaryCistern':
      return guarded('MnBasinLiftTiles',['EVENT_MN_BASIN_RESCUE']);
    case 'MnBoundaryCistern>MnBoundaryDocks':
      return guarded('MnBasinCisternTiles',['EVENT_MN_BASIN_DRAINED']);
    case 'MnBoundaryDocks>MnBoundaryLift':
      return guarded('MnBasinDocksTiles',['EVENT_MN_BASIN_EVAC']);
    case 'MnBoundaryLift>MnBoundaryDocks':
    case 'MnBoundaryLift>MnBoundaryTurbine':
      return guarded('MnBasinLiftTiles',['EVENT_MN_BASIN_EVAC']);
    case 'MnBoundaryForkHall>MnBoundaryLocks':
      return guarded('MnBasinForkTiles',['EVENT_MN_BASIN_WEST','EVENT_MN_BASIN_EAST']);
    case 'MnBoundaryForkHall>MnBoundaryFalls':
      return guarded('MnBasinForkTiles',[door.targetWarp===6 ? 'EVENT_MN_BASIN_WEST' : 'EVENT_MN_BASIN_EAST']);
    case 'MnBoundaryFalls>MnBoundaryForkHall':
      return guarded('MnBasinFallsTiles',[door.targetWarp===10 ? 'EVENT_MN_BASIN_WEST' : 'EVENT_MN_BASIN_EAST']);
    case 'MnBoundaryTurbine>MnBoundaryIntake':
      return guarded('MnBasinTurbineObjects',['EVENT_MN_BASIN_FOREMAN']);
  }
}

export function spatialIndex(views, rooms, geometry) {
  const byId = new Map(rooms.map(room => [room.id,room]));
  // The conditions that retire the depot stair also let returning players
  // back through the basin. The local gate flags differ from room to room.
  const retired=(byId.get('MnStPaulUnionDepot')?.scripts.MnRadioHatch ?? [])
    .filter(s=>s.condition==='true / yes' && s.target==='MnRadioShut').map(s=>s.predicate.flag);
  const sections = new Map(), entries = new Map(), exits = new Map();
  for (const v of views) for (const s of v.sections) {
    sections.set(s.map,{...s,view:v.id});
    entries.set(s.map,[]);
    exits.set(s.map,[]);
  }
  function connect(source, kind, x,y,target,toX,toY,extra) {
    const a=sections.get(source), b=target && sections.get(target);
    const edge={kind,room:source,map:a.view,x,y,toRoom:target,toMap:b?.view,toX,toY,...extra};
    edge.destination=edge.dynamic?'runtime-selected':'static';
    edge.access='unproven';
    edge.triggers=byId.get(source).triggers.flatMap((t,i)=>t.x===x && t.y===y ? [source+':trigger:'+i] : []);
    exits.get(source).push(edge);
    if (b && !edge.dynamic && Number.isFinite(toX) && Number.isFinite(toY)) entries.get(target).push(edge);
  }
  for (const r of rooms) {
    const s=sections.get(r.id), g=geometry[r.id];
    assert.ok(g && g.width===s.width && g.height===s.height && g.rows.length===s.height && g.actors.length===r.objects.length, 'Stale geometry '+r.id);
    for (const row of g.rows) assert.ok(/^[a-f0-9]+$/.test(row) && row.length===s.width*4,'Invalid grid '+r.id);
    g.actors.forEach((actor,i)=>assert.equal(actor.script,r.objects[i].script,'Actor mismatch '+r.id));
    for (const e of g.seams) {
      const b=sections.get(e.to);
      assert.ok(b && e.toX>=0 && e.toX<b.width && e.toY>=0 && e.toY<b.height,'Broken seam '+r.id);
      connect(r.id,'seam',s.x+e.x,s.y+e.y,e.to,b.x+e.toX,b.y+e.toY,{direction:e.direction});
    }
    r.doors.forEach((d,i)=>{
      assert.ok(d.dynamic || sections.get(d.toMap)?.view===d.toView,'Invalid warp '+r.id);
      if(d.arrivalOnly) return;
      if(d.walkTrigger!=null) {
        const t=r.triggers[d.walkTrigger];
        assert.ok(t.kind==='walk over' && t.x===d.x && t.y===d.y && t.toMap===d.toMap,'Stale trail trigger '+r.id);
        connect(r.id,'walk',t.x,t.y,t.toMap,t.toX,t.toY,
          {id:r.id+':trigger:'+d.walkTrigger,script:t.script,direction:d.direction,targetWarp:d.targetWarp});
        return;
      }
      // A numbered return destination can be an ordinary walkable mat.
      // Mirror the session's warp/pit collision check on departure only.
      const offset=(d.x-s.x)*4;
      const tile=parseInt(g.rows[d.y-s.y].slice(offset,offset+2),16);
      const gate=passage(r,d,retired);
      if (!gate && (tile&0xf0)!==0x70 && !g.legend[tile]?.startsWith('PIT')) return;
      connect(r.id,'warp',d.x,d.y,d.dynamic?null:d.toMap,d.toX,d.toY,
        {id:r.id+':door:'+i,dynamic:d.dynamic,targetWarp:d.targetWarp,...(d.dynamic?{declared:d.toMap}:{}),
          wing:stairWing(r.id,i+1),toWing:stairWing(d.toMap,d.targetWarp),...gate});
    });
  }
  // Scripted paths have separate interaction tiles and landings. Preserve the
  // trigger and its condition in both room indexes without adding a floor warp.
  for (const view of views) for (const path of view.exits) {
    if (!path.script) continue;
    const {room,script,x,y,toRoom,toX,toY,requires}=path;
    assert.equal(sections.get(room)?.view,view.id,'Invalid script origin '+script);
    assert.equal(sections.get(toRoom)?.view,path.to,'Invalid script destination '+script);
    assert.ok(byId.get(room).triggers.some(t=>t.script===script && t.x===x && t.y===y),
      'Missing trail trigger '+script);
    connect(room,'script',x,y,toRoom,toX,toY,{script,requires});
  }
  return {sections,entries,exits};
}

function trace(route, graph, avoid) {
  const {cells,forbidden,warps,sight,events,entry,exit}=graph;
  const previous=new Map(), queue=[];
  const blocked = i => forbidden.has(i) || (avoid && sight.has(i) && (avoid==='all' || sight.get(i).includes(avoid)));
  for (const i of entry) if (cells.has(i) && !blocked(i)) {
    queue.push(i); previous.set(i,null);
  }
  for (let n=0;n<queue.length;n++) {
    const i=queue[n];
    if (exit.has(i)) {
      const chain=[];
      for (let p=i;p!=null;p=previous.get(p)) chain.push(p);
      chain.reverse();
      const turns=[], seen=new Set(), triggers=new Set(), encounters=[];
      chain.forEach((p,j)=>{
        if (!j || j===chain.length-1 || p-chain[j-1]!==chain[j+1]-p) turns.push([p%route.width,Math.floor(p/route.width)]);
        for (const [source,found,kind] of [[sight,seen,'trainer'],[events,triggers,'trigger']]) {
          for (const id of source.get(p)||[]) {
            if (!found.has(id)) encounters.push({step:j,x:p%route.width,y:Math.floor(p/route.width),kind,id});
            found.add(id);
          }
        }
      });
      return {steps:chain.length-1,turns,trainers:[...seen],triggers:[...triggers],encounters};
    }
    // An intermediate doorway would leave this view. Returning from a
    // building is a valid entry point, walking through its door is not.
    if (warps.has(i) && !entry.has(i)) continue;
    for (const next of cells.get(i)) {
      if (!previous.has(next) && !blocked(next) && cells.has(next)) {
        previous.set(next,i); queue.push(next);
      }
    }
  }
  return null;
}

export function crossings(route, index, rooms, geometry, posts, state, mouths=false) {
  const occupied=new Set(), active=new Map(),defeats=new Map(),jumps=[],uncertain=[];
  const cells=new Map(), forbidden=new Set(), warps=new Set(), events=new Map(), sight=new Map();
  const starts=new Map(),ends=new Map(),links=[];
  const pos=(x,y)=>y*route.width+x;
  function add(table,id,value) {
    if (!table.has(id)) table.set(id,[]);
    table.get(id).push(value);
  }
  for (const s of route.sections) {
    const room=rooms.get(s.map), g=geometry[s.map];
    g.rows.forEach((row,y)=>{
      for(let x=0;x<g.width;x++) {
        const mask=parseInt(row.slice(4*x+2,4*x+4),16);
        if (!(mask&16)) continue;
        const edges=[];
        for (const [i,[dx,dy]] of steps.entries()) if(mask&(1<<i)) edges.push(pos(x+s.x+dx,y+s.y+dy));
        cells.set(pos(x+s.x,y+s.y),edges);
      }
    });
    for(const [x,y,u,v] of g.jumps||[]) jumps.push([pos(x+s.x,y+s.y),pos(u+s.x,v+s.y)]);
    for(const [i,npc] of room.objects.entries()) {
      const tile=pos(npc.x,npc.y);
      forbidden.add(tile);
      const {visible}=actorVisibility(room,npc,state);
      if(visible!==false) occupied.add(tile);
      if(visible===null && npc.kind!=='OBJECTTYPE_ITEMBALL') uncertain.push(npc.id);
      const post=posts.find(p=>p.section===room.id&&p.object===npc.script);
      if(!post) continue;
      const {status,defeat}=availability(post,room,state);
      if(status==='unknown') uncertain.push(post.id);
      if(status==='party-dependent' && defeat) defeats.set(post.id,defeat);
      if(status!=='field' || !defeat || npc.kind!=='OBJECTTYPE_TRAINER') continue;
      defeats.set(post.id,defeat);
      for(const [x,y] of g.actors[i].sight) add(active,pos(x+s.x,y+s.y),post.id);
    }
    for(const [i,e] of room.triggers.entries()) if(e.kind==='walk over') add(events,pos(e.x,e.y),room.id+':trigger:'+i);
    for(const p of posts.filter(p=>p.section===room.id)) {
      const actor=g.actors.find(a=>a.script===p.object);
      for(const [x,y] of actor.sight) add(sight,pos(x+s.x,y+s.y),p.id);
    }
    for(const e of index.entries.get(s.map)) {
      if (e.kind==='script') continue;
      if (e.map!==route.id) add(starts,e.map,pos(e.toX,e.toY));
    }
    for(const e of index.exits.get(s.map)) {
      if (e.kind==='script') continue;
      // A self-target at identical coordinates marks the arrival mat.
      if ((e.kind==='warp'||e.kind==='walk') && (e.dynamic||e.toRoom!==room.id||e.x!==e.toX||e.y!==e.toY))
        warps.add(pos(e.x,e.y));
      if (e.dynamic) continue;
      if (e.toMap!==route.id) add(ends,e.toMap,pos(e.x,e.y));
      else if (e.kind==='seam') links.push(e);
    }
  }
  for(const e of links) {
    assert.equal(Math.abs(e.x-e.toX)+Math.abs(e.y-e.toY),1,'Non-contiguous composite '+route.id);
    cells.get(pos(e.x,e.y))?.push(pos(e.toX,e.toY));
  }
  const walking=new Map(cells);
  for(const [from,to] of jumps) if(cells.has(from)&&cells.has(to)) walking.set(from,[...walking.get(from),to]);
  const doubles=new Set(posts.filter(p=>p.double&&defeats.has(p.id)).map(p=>p.id));
  const twoReady=new Map(active);
  for(const [tile,ids] of sight) {
    if(ids.some(id=>doubles.has(id)))
      twoReady.set(tile,ids.filter(id=>doubles.has(id)||active.get(tile)?.includes(id)));
  }
  // For a through-cave, test the actual paired landings independently.
  // Never concatenate two minima that start and end at different mouths.
  if (mouths) return (arrival,departure)=>minimumBattles({
    cells:walking,forbidden:occupied,warps,sight:active,events,
    entry:new Set(arrival.map(([x,y])=>pos(x,y))),
    exit:new Set(departure.map(([x,y])=>pos(x,y)))
  },route.width,defeats);
  const pairs=[];
  for (const [from,entry] of starts) for(const [to,dest] of ends) {
    if (to===from) continue;
    const graph={cells,forbidden,warps,events,sight,entry:new Set(entry),exit:new Set(dest)};
    const shortest=trace(route,graph);
    const bypass=shortest?.trainers.length ? trace(route,graph,'all') : shortest;
    const individual={};
    if (!bypass && shortest) {
      for(const id of shortest.trainers) individual[id]=trace(route,graph,id);
    }
    const scenario={...graph,cells:walking,forbidden:occupied,sight:active};
    const minimum=minimumBattles(scenario,route.width,defeats);
    const evidence=!minimum?'unresolved':minimum.triggers.length||uncertain.length?'conditional':'static';
    const withPartner=doubles.size ? minimumBattles({...scenario,sight:twoReady},route.width,defeats):undefined;
    // A member of one best team set is not necessarily unavoidable.
    // For each one, try excluding its entire sightline from this scenario.
    const unavoidable=[];
    for(const {id} of minimum?.battles||[]) {
      const blocked=new Set(occupied);
      for(const [tile,ids] of active) if(ids.includes(id)) blocked.add(tile);
      if(!minimumBattles({...scenario,forbidden:blocked},route.width,defeats))
        unavoidable.push(id);
    }
    if(minimum) minimum.unavoidableSight=unavoidable;
    pairs.push({from,to,minimum,withPartner,evidence,shortest,bypass:bypass===shortest && shortest?'shortest':bypass,individual});
  }
  return {uncertainActors:uncertain,ledgeCount:jumps.length,walkable:cells.size,actorFootprints:forbidden.size,
    deadEnds:[...cells].filter(([id,next])=>next.length===1&&!warps.has(id)).length,
    entrances:[...starts.keys()],destinations:[...ends.keys()],pairs};
}

// Evaluate only the flat, typed flag checks in the practice gate. Stop at
// the first other effect or external condition. Never execute a game script.
export function practiceProof(rule,room,posts,flags) {
  const ids=rule.flags.map(flag=>posts.find(p=>room.scripts[p.object]?.some(s=>s.defeatFlag===flag))?.id);
  assert.ok(ids.length===3 && ids.every(Boolean) && new Set(ids).size===3,'Unmapped practice wins');
  const outcomes=[];
  for(let bits=0;bits<8;bits++) {
    const visited=new Set();
    let name=rule.actor;
    while(true) {
      assert.ok(!visited.has(name) && room.scripts[name],'Unexpected practice branch '+name);
      visited.add(name);
      let next;
      for(const step of room.scripts[name]) {
        if(step.kind==='flag' && step.action==='requires/checks') continue;
        if(step.kind!=='branch') break;
        if(step.branch==='transfer') {next=step.target;break;}
        const i=rule.flags.indexOf(step.predicate?.flag);
        if(i<0 && step.predicate?.flag!==rule.completion) break;
        assert.ok(step.branch==='conditional' && ['true / yes','false / no'].includes(step.condition));
        if ((i>=0 && Boolean(bits & (1<<i)))===(step.condition==='true / yes')) {next=step.target;break;}
      }
      if(!next) break;
      name=next;
    }
    outcomes.push({wins:ids.filter((_,i)=>bits&(1<<i)),target:name,via:[...visited]});
  }
  const ready=outcomes.at(-1).target;
  assert.ok(ready!==outcomes[0].target && outcomes.every(row=>(row.wins.length>=2)===(row.target===ready)),
    'Practice threshold changed. Review the authored guard before publishing.');
  return {basis:'derived from exported guard branches with the bluff victory flag unset',
    room:room.id,actor:rule.actor,any:2,of:ids,individuallyRequired:[],ready,outcomes,
    victory:rule.completion,dependencies:flags[rule.completion]};
}

// A cave route can now include battles. Count each defeat flag once across
// the three connected legs. Never assume a story trigger can be skipped.
export function caveDetour(surface,cave,index,rooms,geometry,posts,state,pairs) {
  const solve=v=>crossings(v,index,rooms,geometry,posts.get(v.id)||[],state,true);
  const outside=solve(surface), inside=solve(cave);
  const edges=(v,table)=>v.sections.flatMap(s=>table.get(s.map));
  const arrivals=edges(surface,index.entries), exits=edges(surface,index.exits);
  const landing=e=>[e.toX,e.toY], point=e=>[e.x,e.y];
  for(const pair of pairs) {
    if(pair.from===cave.id || pair.to===cave.id || !pair.minimum) continue;
    const start=arrivals.filter(e=>e.map===pair.from).map(landing);
    const end=exits.filter(e=>e.toMap===pair.to).map(point);
    for(const enter of exits.filter(e=>e.toMap===cave.id && !e.dynamic)) {
      for(const leave of arrivals.filter(e=>e.map===cave.id && e.room===enter.toRoom)) {
        if(leave.x===enter.toX && leave.y===enter.toY) continue;
        const legs=[outside(start,[point(enter)]),inside([landing(enter)],[point(leave)]),
          outside([landing(leave)],end)];
        if(!legs.every(l=>l && !l.triggers.length)) continue;
        const steps=legs.reduce((sum,l)=>sum+l.steps,0);
        const count=new Set(legs.flatMap(l=>l.battles.map(b=>b.defeatFlag))).size;
        if(!pair.detour || count<pair.detour.count || (count===pair.detour.count && steps<pair.detour.steps))
          pair.detour={via:cave.id,steps,count,legs,scope:'Static foot path, excluding wild encounters and transitions'};
      }
    }
  }
}
