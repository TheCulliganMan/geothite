// Bounded inspection of a static on-foot graph, never a gameplay dispatcher.
// Rust supplies each allowed directed step, seam landing and sight cell.
import assert from 'node:assert/strict';

const steps = [[0,-1],[1,0],[0,1],[-1,0]];
export function spatialIndex(views, rooms, geometry) {
  const byId = new Map(rooms.map(room => [room.id,room]));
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
      connect(r.id,'warp',d.x,d.y,d.dynamic?null:d.toMap,d.toX,d.toY,
        {id:r.id+':door:'+i,dynamic:d.dynamic,targetWarp:d.targetWarp,...(d.dynamic?{declared:d.toMap}:{})});
    });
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

export function crossings(route, index, rooms, geometry, posts) {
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
    for(const npc of room.objects) forbidden.add(pos(npc.x,npc.y));
    for(const [i,e] of room.triggers.entries()) if(e.kind==='walk over') add(events,pos(e.x,e.y),room.id+':trigger:'+i);
    for(const p of posts.filter(p=>p.section===room.id)) {
      const actor=g.actors.find(a=>a.script===p.object);
      for(const [x,y] of actor.sight) add(sight,pos(x+s.x,y+s.y),p.id);
    }
    for(const e of index.entries.get(s.map)) {
      if (e.map!==route.id) add(starts,e.map,pos(e.toX,e.toY));
    }
    for(const e of index.exits.get(s.map)) {
      if (e.kind==='warp') warps.add(pos(e.x,e.y));
      if (e.dynamic) continue;
      if (e.toMap!==route.id) add(ends,e.toMap,pos(e.x,e.y));
      else if (e.kind==='seam') links.push(e);
    }
  }
  for(const e of links) {
    assert.equal(Math.abs(e.x-e.toX)+Math.abs(e.y-e.toY),1,'Non-contiguous composite '+route.id);
    cells.get(pos(e.x,e.y))?.push(pos(e.toX,e.toY));
  }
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
    pairs.push({from,to,shortest,bypass:bypass===shortest && shortest?'shortest':bypass,individual});
  }
  return {walkable:cells.size,actorFootprints:forbidden.size,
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
