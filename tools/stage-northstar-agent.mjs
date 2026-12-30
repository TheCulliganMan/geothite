// Static, pack-derived indexes for the same Guide displayed by Northstar.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstat, mkdir, readFile, rename, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { chapterRoute, guideHref, itascaGate, journeyGroups, labelMaps, legs } from '../web-client/explorer/guide.js';
import { caveDetour, crossings, practiceProof, spatialIndex } from './stage-northstar-paths.mjs';
import { agentInstructions, contract } from './stage-northstar-contract.mjs';
import { storyRoute } from './northstar-story-route.mjs';
import { availability, compareMilestones, journeyState, leagueFights, levelBand } from './stage-northstar-progress.mjs';
import { clinicService, repeatedRooms, roomSample } from './stage-northstar-rooms.mjs';

import { worldAtlas } from './world-atlas.mjs';

const base='/guide/v1/';
const path=(kind,id)=>base+kind+'/'+id+'.json';
const digest=data=>createHash('sha256').update(data).digest('hex');
const size=row=>Buffer.byteLength(JSON.stringify(row));
const normalize=text=>text.normalize('NFKD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
const compact=text=>normalize(text).replace(/[^a-z0-9]/g,'');
const unique=values=>[...new Set(values)];
const order=(a,b)=>a<b?-1:a>b?1:0;
const audit=(view,id)=>guideHref(view,{guide:'audit',audit:id});
const roomHref=id=>path('rooms',id);
const mapHref=id=>path('maps',id);
const trainerHref=id=>path('trainers',id);
const copy=text=>text.replace(/\s+/g,' ').trim();
function append(map,key,row) {
  if(!map.has(key)) map.set(key,[]);
  map.get(key).push(row);
}

function records(output,identity) {
  function put(url,value) {
    assert.match(url,/^\/guide\/v1\/(?:[a-z]+\/)?[A-Za-z0-9_-]+\.json$/);
    assert.ok(!output.has(url),'Repeated path '+url);
    const bytes=JSON.stringify({api:1,release:identity,...value})+'\n';
    assert.ok(Buffer.byteLength(bytes)<=65536,'Oversized guide resource '+url+' '+Buffer.byteLength(bytes));
    output.set(url,bytes);
    return url;
  }
  // Pages have explicit links and a fixed first URL. IDs are independent
  // of partition boundaries, which may change at the next release.
  function pages(kind,id,rows,range) {
    const chunks=[];
    let length=0;
    for (const row of rows) {
      const bytes=size(row)+1;
      if(!chunks.length || length+bytes>24576 || chunks.at(-1).length>=100) {
        chunks.push([]);length=0;
      }
      chunks.at(-1).push(row);length+=bytes;
    }
    const href=i=>path(kind,id+(i?'--'+(i+1):''));
    return chunks.map((items,i)=>{
      const url=put(href(i),{kind,id,items,next:i+1<chunks.length?href(i+1):null});
      return {url,count:items.length,...(range?{first:items[0][range],last:items.at(-1)[range]}:{})};
    });
  }
  return {put,pages};
}

function triggerOrder(r,positions) {
  const roots=[...positions,...r.triggers.map((e,i)=>({...e,id:r.id+':trigger:'+i}))];
  const seenForUnlinked=new Set(),scripts=[],sources=new Map(),textCalls=new Map(),seen=new Set();
  // Follow each root separately. A shared line can have multiple speakers.
  function walk(source,label,visited) {
    if (!label || visited.has(label)) return;
    visited.add(label);
    if (source) append(sources,label,source);
    const rows=r.scripts[label];
    if(!rows) return;
    if(!seen.has(label)) {
      seen.add(label);
      scripts.push(label);
      for(const s of rows) {
        for(const field of ['label','seenText','winText','lossText']) {
          if(s[field] && Object.hasOwn(r.dialogue,s[field])) append(textCalls,s[field],{script:label,at:s.at,field});
        }
      }
    }
    for (const s of rows) {
      if(s.kind==='branch') {
        assert.ok(Object.hasOwn(r.scripts,s.target),'Missing branch '+r.id+' '+s.target);
        walk(source,s.target,visited);
      }
      if(s.callback) walk(source,s.callback,visited);
    }
  }
  for (const entry of roots) walk(entry.id,entry.script,new Set());
  for (const label of Object.keys(r.scripts)) if(!seen.has(label)) walk(null,label,seenForUnlinked);
  return {scripts,sources,textCalls};
}

function battle(post, actors, trainers, native, room) {
  const actor=actors.find(o=>o.script===post.object);
  assert.ok(actor,'Missing trainer actor '+post.id);
  return {...post,room:roomHref(post.section),map:mapHref(post.view),
    guide:guideHref(post.view,{guide:'trainers',trainer:post.id}),actor:actor.id,
    portraitSheet:'/explorer/trainer-portraits.png',cell:trainers.portraits.indexOf(post.portrait),
    columns:trainers.columns,teamSheet:'/explorer/trainer-teams.png',
    requirement:post.role==='practice'?'practice-group':post.role==='leader'?'badge-challenge':'see-story-checks',
    sight:actor.sight,visibilityFlag:actor.visibilityFlag,appearance:actor.appearance,
    script:audit(post.view,room.id+':script:'+actor.script),
    guards:room.scripts[actor.script].filter(s=>s.branch==='conditional'),
    teams:post.teams.map(team=>{
      const authored=native.catalog[team.id];
      assert.ok(authored?.length,'Missing authored team '+team.id);
      return {...team,authored,members:team.members.map(m=>({...m,...trainers.dex[m.species]}))};
    })};
}

export function buildAgentGuide(manifest,world,trainers,native) {
  const output=new Map();
  const {source,packSha256,contentSha256,version,edition}=world;
  const release={source,packSha256,contentSha256,version,edition};
  const {layers,weather,date,tilePixels,build,composition}=manifest.capture;
  const capture={layers,weather,date,tilePixels,build,composition,manifest:'/explorer/manifest.json'};
  const motion=manifest.capture.trainerMotion;
  const actorTotals={};
  for(const time of ['day','night']) {
    const periods=manifest.maps.map(view=>view.actors[time]);
    actorTotals[time]={visible:periods.reduce((n,l)=>n+l.visible,0),
      excluded:periods.reduce((n,l)=>n+Object.keys(l.excluded).length,0),
      previewOnly:periods.reduce((n,l)=>n+Object.keys(l.previews).length,0)};
  }
  capture.actors={schema:1,periods:actorTotals,policy:'Fixed clock at map setup. Preview-only actors are omitted from the live layer.'};
  const {put,pages}=records(output,release);
  const maps=labelMaps(structuredClone(manifest.maps));
  const byId=new Map(maps.map(m=>[m.id,m]));
  const rooms=new Map(world.maps.map(r=>[r.id,r]));
  const spatial=spatialIndex(maps,world.maps,native.rooms);
  assert.equal(rooms.size,Object.keys(native.rooms).length);
  const search=new Map(), dependencies=new Map(), dialogue=new Map(), actorStyles=new Map();
  const interiors=[], leagueByMap=new Map();
  const chapterOf=id=>groups.flatMap((g,i)=>g.ids.includes(id)?[i+1]:[]);
  const first=world.maps.find(r=>r.objects.some(o=>o.script===native.practice.actor));
  const practice=practiceProof(native.practice,first,trainers.posts.filter(p=>p.role==='practice'),world.flags);
  const story=storyRoute(world,spatial,practice);
  const radioHatch=story?.stages.find(s=>s.id==='radio-hatch');
  const atlas=native.atlas && worldAtlas(manifest,world,native,story);
  const groups=journeyGroups(maps,atlas);
  const roads=new Map(story?.routes.map(road=>[road.view,road]));
  const witnessUrl=story && put(base+'witness.json',{kind:'witness',...story.witness});
  // Keep the complete route and all stage flags in one bounded resource.
  // Link verbose script offsets by stable stage ID, independent of page size.
  let storyUrl;
  if (story) {
    const proofs=story.stages.map(({id,map,evidence,entry})=>({id,map,steps:evidence,...(entry?{entry}:{})}))
      .sort((a,b)=>order(a.id,b.id));
    const evidencePages=pages('evidence','story',proofs,'id');
    const stages=story.stages.map(s=>({...s,
      evidence:evidencePages.find(page=>page.first<=s.id && s.id<=page.last).url}));
    if(stages.some(s=>s.id==='tamarack-report')) {
      // Full native-authored story grew past a single 64 KiB resource. Keep
      // an ordered, complete lightweight index and independently bounded
      // full stage pages with the same IDs and evidence links.
      const detailed=stages.map((s,ordinal)=>({...s,ordinal})).sort((a,b)=>order(a.id,b.id));
      const stagePages=pages('stages','story',detailed,'id');
      const index=stages.map(({id,chapter,category,title,view,map})=>({id,chapter,category,title,view,map,
        details:stagePages.find(page=>page.first<=id&&id<=page.last).url}));
      storyUrl=put(base+'progression.json',{...story,stages:index,stagePages,evidencePages,witness:witnessUrl});
    } else storyUrl=put(base+'progression.json',{...story,stages,evidencePages,witness:witnessUrl});
  }
  // A location can serve more than one activity. Use its earliest main stop
  // for badge estimates, keeping optional return visits separate.
  const stops=new Map();
  for(const step of story?[...story.routes,...story.stages]:[]) {
    if(step.category!=='required' && step.category!=='main') continue;
    for(const id of step.number?[step.from,step.view,step.to]:[step.view]) {
      stops.set(id,Math.min(stops.get(id)??Infinity,step.chapter));
    }
  }
  const stateFor=v=>{
    if(v.postgame) return journeyState(8,true);
    const leader=postsByMap.get(v.id)?.find(p=>p.role==='leader');
    if(leader) return journeyState(Number(leader.id.split('_').at(-1))-1);
    // Use story order, not sprite order. On the Landing, Grit and Rusk
    // share the floor but the player can only face Rusk on a return visit.
    const opponents=postsByMap.get(v.id)?.filter(p=>p.role==='story');
    const [duel,...later]=story?.stages.filter(s=>s.view===v.id && opponents?.some(p=>p.object===s.script))??[];
    if(duel) {
      const state=journeyState(duel.chapter-1);
      for(const flag of duel.requires) state.flags[flag]=true;
      for(const flag of duel.grants) state.flags[flag]=false;
      for(const flag of duel.until??[]) state.flags[flag]=false;
      if(later.length) {
        const pending=new Set(story.stages.slice(story.stages.indexOf(duel)).flatMap(s=>s.grants));
        state.deferred=new Map();
        for(const step of later) {
          const missing=step.requires.filter(f=>pending.has(f) && !state.flags[f]);
          for(const flag of missing) state.flags[flag]=false;
          if(missing.length) state.deferred.set(step.script,missing);
        }
      }
      return state;
    }
    const road=roads.get(v.id);
    if(road) return journeyState(road.chapter-1);
    if(stops.has(v.id)) return journeyState(stops.get(v.id)-1);
    const index=legs.findIndex(leg=>leg.includes(v.id));
    const n=index<0?Math.min(8,(chapterOf(v.id)[0]||1)-1):index;
    return journeyState(n);
  };
  const postsByMap=new Map(), reviewByMap=new Map();
  const coverage={...world.coverage,views:maps.length,routes:0,trainers:0,wildTables:0,scriptedBattles:0,
    conditionalBranches:0,unknownPredicates:0,dynamicDoors:0,crossings:0};
  const storyKey=(room,label)=>room+':script:'+label;
  function index(room,...aliases) {
    for(const text of aliases.filter(v=>typeof v==='string'&&v)) {
      const words=normalize(text.replace(/([a-z])([A-Z])/g,'$1 $2')).match(/[a-z0-9]+/g)||[];
      if (text.length<80) words.push(compact(text));
      for(const word of words) {
        if(word.length<2 && !/^\d$/.test(word)) continue;
        if(!search.has(word)) search.set(word,new Set());
        search.get(word).add(room);
      }
    }
  }
  function dependency(key,r,script,at,action) {
    if(!key) return;
    const id=storyKey(r.id,script);
    append(dependencies,key,{room:r.id,script,at,action,guide:audit(r.view,id)});
    index(r.id,key);
  }
  for(const post of trainers.posts) append(postsByMap,post.view,post);
  for(const [flag,uses] of Object.entries(world.flags)) {
    for(const u of uses) dependency(flag,rooms.get(u.map),u.script,u.at,u.action);
  }
  for(const r of world.maps) {
    const v=byId.get(r.view), s=spatial.sections.get(r.id), g=native.rooms[r.id];
    index(r.id,r.id,v.name,v.id,v.subtitle,r.name,...v.landmarks.map(p=>p.name));
    const posts=(postsByMap.get(v.id)||[]).filter(p=>p.section===r.id);
    const actors=r.objects.map((o,i)=>{
      const {sight,...state}=g.actors[i];
      const card=posts.find(p=>p.object===o.script);
      index(r.id,o.script,o.name,o.label,o.sprite);
      if(o.trade) index(r.id,'trade','trader',o.trade.id,o.trade.trader,o.trade.nickname,o.trade.playerGives,o.trade.playerReceives);
      const appearance={};
      for (const time of ['day','night']) {
        const layer=v.actors[time];
        const sprite=layer.sprites.find(t=>t.id===o.id);
        const pose=sprite||layer.previews[o.id];
        appearance[time]={visible:Boolean(sprite),reason:sprite?'native snapshot':layer.excluded[o.id],
          ...pose,atlas:pose?'/explorer/'+layer.atlas:undefined};
      }
      const visible={...o,...state,appearance,schedule:v.actors.day.sources[o.id].schedule,
        guide:audit(v.id,o.id),trainer:card&&trainerHref(card.id),
        role:card?.role||(o.trade?'trader':o.kind),sight:sight.map(([x,y])=>[x+s.x,y+s.y])};
      if(!card&&!clinicService(r,o)) append(actorStyles,[o.sprite,state.movement,o.kind].join('/'),{room:r.id,id:o.id,script:o.script});
      return visible;
    });
    for(const p of posts) {
      index(r.id,p.name,p.class,p.id,...p.teams.flatMap(t=>t.members.map(m=>m.species)));
      const late=journeyState(8,true);
      const postgame=availability(p,r,late);
      if (radioHatch && p.object.startsWith('MN_RADIO_')) {
        postgame.blockedBy=radioHatch.until.filter(f=>late.flags[f]);
        if (postgame.blockedBy.length) postgame.status='locked';
      }
      put(trainerHref(p.id),{kind:'trainer',id:p.id,record:{...battle(p,actors,trainers,native,r),
        entrance:{url:'/explorer/'+motion.file,cell:motion.portraits.indexOf(p.portrait),columns:motion.columns,
          tickMs:motion.tickMs,width:motion.width,introX:motion.introX,exitX:motion.exitX,resultX:motion.resultX},
        firstVisit:availability(p,r,stateFor(v)),postgame}});
      coverage.trainers++;
    }
    const {scripts,sources,textCalls}=triggerOrder(r,actors);
    const encounters=g.encounters.map((e,i)=>{
      const species=unique(Object.values(e.slots).flat().map(m=>m.species));
      index(r.id,e.method,e.zone,...species);
      return {...e,id:r.id+':table:'+i,species};
    });
    coverage.wildTables+=encounters.length;
    const events=[];
    for(const label of scripts) {
      const id=storyKey(r.id,label), context=sources.get(label)||[];
      const rows=r.scripts[label];
      index(r.id,label);
      const steps=rows.map((step,i)=>{
        const row={...step,id:id+':'+step.at+':'+i};
        if (step.kind==='dialogue') {
          assert.ok(Object.hasOwn(r.dialogue,step.label),'Unresolved dialogue '+id);
          row.text=r.dialogue[step.label];
        }
        if (step.kind==='battle' || step.kind==='wild battle') {
          coverage.scriptedBattles++;
          index(r.id,step.trainer,step.species);
          const lines={};
          for(const field of ['seenText','winText','lossText']) if(step[field]) lines[field]=r.dialogue[step[field]];
          row.lines=lines;
          encounters.push({id:row.id,method:step.kind,script:label,at:step.at,trainer:step.trainer,
            species:step.species,level:step.level,requires:v.requires,guide:audit(v.id,id)});
        }
        if(step.branch==='conditional') {
          coverage.conditionalBranches++;
          if(!step.predicate) coverage.unknownPredicates++;
          row.evidence=step.predicate?'nearest-indexed-result':'runtime-result-unknown';
        }
        if(step.item) dependency('item-'+step.item,r,label,step.at,step.kind);
        return row;
      });
      events.push({id,label,context,guide:audit(v.id,id),steps});
    }
    const texts=unique([...textCalls.keys(),...Object.keys(r.dialogue)]).map(label=>{
      const text=r.dialogue[label],id=r.id+':text:'+label;
      index(r.id,label,text);

      const calls=textCalls.get(label)||[];
      return {id,label,text,calls,context:unique(calls.flatMap(c=>sources.get(c.script)||[])),guide:audit(v.id,id)};
    });
    for(const line of texts) {
      const speakers=actors.filter(o=>line.context.includes(o.id));
      if(speakers.length && speakers.every(o=>clinicService(r,o))) continue;
      if(copy(line.text).length>=30) append(dialogue,copy(line.text),{room:r.id,id:line.id});
    }
    if(r.environment==='INDOOR') interiors.push(roomSample(r,g,texts));
    const league=leagueFights(r);
    if(league.length) leagueByMap.set(v.id,league);
    const exits=spatial.exits.get(r.id),entries=spatial.entries.get(r.id);
    coverage.dynamicDoors+=exits.filter(e=>e.dynamic).length;
    const triggers=r.triggers.map((t,i)=>{
      const id=r.id+':trigger:'+i;
      return {...t,id,guide:audit(v.id,id)};
    });
    const parts={};
    for(const [name,rows] of Object.entries({npcs:actors,events,dialogue:texts,triggers,encounters,entries,exits})) {
      parts[name]=pages(name,r.id,rows);
    }
    const grid=put(path('grid',r.id),{kind:'grid',id:r.id,width:g.width,height:g.height,origin:[s.x,s.y],legend:g.legend,rows:g.rows,jumps:g.jumps});
    const summary={id:r.id,url:roomHref(r.id),grid,actors:actors.length,trainers:posts.length,scriptedChallenges:league[0]?.battles.length||0,
      dialogue:texts.length,doors:exits.filter(e=>e.kind==='warp').length,story:events.filter(e=>e.steps.length).length};
    append(reviewByMap,v.id,summary);
    put(summary.url,{kind:'room',...summary,map:mapHref(v.id),view:v.id,name:v.name,requires:v.requires,environment:r.environment,
      aliases:[r.name,v.subtitle].filter(Boolean),section:s,parts,guide:guideHref(v.id),cards:posts.map(p=>trainerHref(p.id))});
  }
  const routes=[],summaries=new Map(),risk=[],journey=[];
  const roomViews=new Set(maps.filter(m=>m.generatedRoom).map(m=>m.id));
  const timeline=unique(groups.flatMap(g=>g.ids));
  assert.equal(timeline.length,maps.length,'Incomplete chapters');
  for (const id of timeline) {
    const v=byId.get(id),posts=postsByMap.get(id)||[],members=reviewByMap.get(id);
    const road=roads.get(id);
    const state=stateFor(v), league=leagueByMap.get(id);

    const eligible=posts.filter(p=>['field','gym-challenge','story-battle'].includes(availability(p,rooms.get(p.section),state).status));
    const summary={id,name:v.name,url:mapHref(id),guide:guideHref(id),requires:v.requires,level:levelBand(eligible,league?.[0].battles)};
    const excluded=posts.filter(p=>!eligible.includes(p)).map(p=>({id:p.id,reason:availability(p,rooms.get(p.section),state).status}));
    summaries.set(id,summary);
    const notes=[];
    const {width,height,subtitle,landmarks,sections}=v;
    const renders={};
    for (const hour of ['day','night']) {
      const layer=v.actors[hour];
      renders[hour]={url:'/explorer/'+v[hour].file,sha256:v[hour].sha256,hour:manifest.capture.hours[hour],
        actors:{schema:1,total:layer.total,visible:layer.visible,url:layer.file?'/explorer/'+layer.file:null,
          sha256:layer.sha256,atlas:layer.atlas?'/explorer/'+layer.atlas:null,atlasSha256:layer.atlasSha256}};
    }
    const entrances=unique(sections.flatMap(s=>spatial.entries.get(s.map).map(e=>e.map))).filter(other=>other!==id);
    const destinations=unique(sections.flatMap(s=>spatial.exits.get(s.map).map(e=>e.toMap))).filter(other=>other&&other!==id);
    const neighbors=unique([...entrances,...destinations]).map(other=>({id:other,url:mapHref(other),
      inbound:entrances.includes(other),outbound:destinations.includes(other)}));
    let walking;
    if(v.route || id==='fairgrounds' || id===itascaGate || id==='lake-itasca') {
      if(v.route) coverage.routes++;
      const graph=crossings(v,spatial,rooms,native.rooms,posts,state);
      if(id==='route-20' && byId.has('room-mnr20cave1f')) {
        caveDetour(v,byId.get('room-mnr20cave1f'),spatial,rooms,native.rooms,postsByMap,state,graph.pairs);
        notes.push('Surface minima stay on Route 20. The cave detour lists its own battles and steps for each leg.');
      }
      if(v.route) coverage.crossings+=graph.pairs.length;
      else if(id==='fairgrounds') coverage.fairCrossings=graph.pairs.length;
      for(const pair of graph.pairs) {
        const leg=legs.find(l=>l.includes(id));
        const index=leg?.indexOf(id);
        pair.direction=roomViews.has(pair.from)||roomViews.has(pair.to)?'door':
          !leg?'optional':pair.from===leg[index-1]&&pair.to===leg[index+1]?'outbound':
          pair.from===leg[index+1]&&pair.to===leg[index-1]?'return':'alternate';
        pair.entry={badges:state.badges,access:'conditional on reaching this entrance',initialDefeats:[]};
        if(pair.direction!=='door'||id==='route-19'||pair.from===itascaGate||pair.to===itascaGate) {
          const witness=pair.minimum;
          const encountered=witness?.battles.map(b=>posts.find(p=>p.id===b.id));
          if(encountered) witness.level=levelBand(encountered);
          journey.push({id,from:pair.from,to:pair.to,direction:pair.direction,badges:state.badges,
            evidence:pair.evidence,scope:'within this map',detour:pair.detour,minimum:witness?.count??null,steps:witness?.steps??null,
            firstWins:witness?.battles.map(b=>b.id),level:witness?.level,url:mapHref(id)});
        }
      }
      const {pairs,...stats}=graph;
      const paths=pages('paths',id,pairs);
      const roadPairs=pairs.filter(p=>!roomViews.has(p.from)&&!roomViews.has(p.to));
      walking={...stats,paths,outdoorPairs:roadPairs.length,withBypass:roadPairs.filter(p=>p.bypass).length};
      if(v.route && !roadPairs.length && !pairs.some(p=>p.from===itascaGate||p.to===itascaGate))
        notes.push('Inspect the intermediate gates. No direct pair of outdoor maps was resolved.');
      for(const p of roadPairs) {
        if(!p.shortest) notes.push('No static crossing from '+p.from+' to '+p.to+'. Check movement modes, gates and actors.');
        else if(!p.bypass && p.detour?.count!==0) notes.push('No all-sight bypass from '+p.from+' to '+p.to+' in this snapshot. Check moving actors and alternate doors.');
      }
      if(v.route) routes.push({...summary,number:v.route,chapters:chapterOf(id),category:road?.category,paths});
    }
    if(v.generatedRoom && !members.some(r=>r.actors||r.dialogue)) notes.push('No actors or dialogue. Check this room’s purpose, landmarks and return path.');
    if(notes.length) risk.push({id,notes,url:summary.url});
    const nearby=neighbors.filter(n=>!roomViews.has(n.id)||n.id===itascaGate||n.id==='room-mngrandmaraisshoregate');
    const optional=road?(road.category==='optional'?true:road.category==='main'?false:undefined):!stops.has(id)&&Boolean(groups[chapterOf(id)[0]-1]?.optional);
    const review={kind:'map',...summary,subtitle,route:v.route,chapters:chapterOf(id),width,height,landmarks,capture,
      gates:road?.gates,firstVisit:{badges:state.badges,postgame:v.postgame,excluded,optional,
        scope:'On foot from the specified arrival. Fresh local defeat flags, single-ready party, fixed actors. No global access assertion.'},
      league,inventory:levelBand(posts),note:v.note,rooms:members,renders,nearby,places:v.exits,walking,notes,
      practice:v.id===first.view?practice:undefined,
      trainers:posts.map(p=>({id:p.id,name:p.name,x:p.x,y:p.y,role:p.role,status:availability(p,rooms.get(p.section),state).status,url:trainerHref(p.id)}))};
    put(summary.url,review);
  }
  assert.equal(coverage.routes,20);
  const milestones=[];
  const chapters=groups.map((group,i)=>{
    const id=String(i+1),cards=group.ids.map(k=>summaries.get(k));
    const route=chapterRoute(i,atlas?.progression);
    // A return over the same road does not award another set of first wins.
    const order=unique(route).filter(k=>byId.get(k)?.route || postsByMap.get(k)?.some(p=>p.role==='story'));
    const leader=trainers.posts.find(p=>p.id==='MN_GYM_'+id);
    const badge=story?.stages.find(s=>s.id==='badge-'+id);
    if(leader) order.push(leader.view);
    if(i===8) for(const [view] of [...leagueByMap].sort((a,b)=>a[1][0].run-b[1][0].run)) order.push(view);
    const timeline=order.map(k=>summaries.get(k)).filter(Boolean);
    // Route 4 is walked in reverse after St. Paul. Keep the return in the
    // itinerary without counting its first-visit teams as fresh encounters.
    const firstVisits=timeline.filter(c=>!milestones.includes(c));
    milestones.push(...firstVisits);
    const url=put(path('chapters',id),{id,kind:'chapter',name:group.label,locations:cards,
      itinerary:atlas?.progression?.radio?.chapter===i+1 && leader ? [...route,leader.view] : timeline.map(c=>c.id),
      badgeCount:i<9?i:null,optional:Boolean(group.optional),
      objective:leader?{trainer:leader.id,script:leader.object,
        checks:badge?badge.evidence.filter(s=>badge.requires.includes(s.flag)):
          rooms.get(leader.section).scripts[leader.object].filter(s=>s.action==='requires/checks').map(s=>({flag:s.flag,at:s.at})),
        legacy:badge?.legacy,qualification:badge?.qualification,
        practice:i===0?{any:practice.any,of:practice.of,then:practice.actor,victory:practice.victory}:undefined}:undefined,
      changes:compareMilestones(firstVisits)});
    return {id,name:group.label,url,maps:cards.length};
  });
  const progression=compareMilestones(milestones);
  const quests=[];
  for(const [key,rows] of [...dependencies].sort(([a],[b])=>order(a,b))) {
    for(const row of rows) quests.push({key,...row});
  }
  const questPages=pages('quests','uses',quests,'key');
  put(base+'quests.json',{kind:'quests',pages:questPages});
  const words=[...search].sort(([a],[b])=>order(a,b)).map(([term,matches])=>({term,rooms:[...matches].sort()}));
  const searchPages=pages('search','terms',words,'term');
  put(base+'search.json',{kind:'search',pages:searchPages});
  const duplicates=[];
  for(const [text,uses] of dialogue) {
    if(uses.length<2) continue;
    duplicates.push({text,count:uses.length,uses:uses.slice(0,12)});
  }
  const styles=[...actorStyles].filter(([,uses])=>uses.length>=3)
    .map(([style,uses])=>({style,count:uses.length,examples:uses.slice(0,8)}));
  const byCount=(a,b)=>b.count-a.count;
  put(base+'review.json',{kind:'review',progression,
    crossings:pages('crossings','journey',journey),
    scope:{arrival:'Badges describe journey order. Entry from a neighbor is assumed, not unlocked by this model.',
      alternatives:['Visit the Fair through Gate 5 on Snelling in St. Paul and return through the same gate. Take Route 4 west to Minneapolis for Route 5 north.','Ely Shore Pass links Route 11 to Ely without Routes 12 and 13.',
        'Walk west from Route 14 through the Itasca Gatehouse to Lake Itasca. Route 19 leaves the west bank and uses the Detroit gatehouse at its southern end.',
        'Return trains require prior visits.'],
      excluded:['Canoe and Surf','Changes to the world during a walk','Movement of other actors','Rail and cross-map detours']},
    watch:pages('watch','maps',risk),
    repeatedRooms:pages('layouts','interiors',repeatedRooms(interiors)),
    repeatedLines:pages('duplicates','dialogue',duplicates.sort(byCount)),
    repeatedRoles:pages('patterns','actors',styles.sort(byCount)),
    dynamicExits:world.maps.flatMap(r=>spatial.exits.get(r.id).filter(e=>e.dynamic)),
    template:{release,severity:'',map:'',room:'',npc:'',script:'',trainer:'',at:null,coordinates:[],reproduction:'',
      observed:'',basis:'',uncertainty:'',impact:'',proposedFix:'',recheck:'',links:[]}});
  put(base+'schema.json',{kind:'schema',...contract});
  if (atlas) {
    atlas.gallery=put(base+'gallery.json',{kind:'gallery',slots:native.atlas.slots});
    capture.atlas=put(base+'atlas.json',{kind:'atlas',...atlas});
  }
  put(base+'index.json',{kind:'index',schema:base+'schema.json',coverage,chapters,capture,progression:storyUrl,
    scope:{dialogue:'Indexed map and referenced script text. Unlinked labels are retained.',
      excluded:['Native Journal, radio and keepsake UI text','Live player state and random choices','Unindexed native callbacks'],
      predicates:'Inferred from the nearest indexed result. Verify against runtime code or a focused controller receipt.'},
    routes:routes.sort((a,b)=>a.number-b.number),
    maps:base+'maps.json',rooms:base+'rooms.json',trainers:base+'trainers.json',search:base+'search.json',quests:base+'quests.json',
    review:base+'review.json',coordinateSystem:'Zero-based walk tiles, x east, y south. 16 native pixels per tile. See schema for grid and section offsets.'});
  put(base+'maps.json',{kind:'maps',pages:pages('lists','maps',[...summaries.values()])});
  put(base+'rooms.json',{kind:'rooms',pages:pages('lists','rooms',world.maps.map(r=>({id:r.id,view:r.view,url:roomHref(r.id)})).sort((a,b)=>order(a.id,b.id)),'id')});
  put(base+'trainers.json',{kind:'trainers',pages:pages('lists','trainers',trainers.posts.map(p=>({id:p.id,name:p.name,
    class:p.class,map:p.view,room:p.section,url:trainerHref(p.id)})).sort((a,b)=>order(a.id,b.id)),'id')});
  output.set('/llms.txt',agentInstructions);
  return output;
}

// Build from the allowlisted world indexes and a private renderer sidecar. A
// release rederives all bytes. Directory discovery cannot authorize new files.
export async function publishAgentGuide(root,nativeDir,verify=false) {
  assert.ok(nativeDir,'Set NORTHSTAR_MAP_DIR to the verified native export');
  root=resolve(root);
  const input=async file=>{
    assert.ok((await lstat(file)).isFile(),'Expected regular guide file '+file);
    return readFile(file);
  };
  const raw=await Promise.all(['manifest.json','world-audit.json','trainers.json'].map(f=>input(join(root,'explorer',f))));
  const [manifest,world,trainers]=raw.map(buf=>JSON.parse(buf));
  const native=JSON.parse(await input(join(nativeDir,'review-input.json')));
  const c=manifest.capture;
  for(const item of [world,trainers,native]) {
    assert.ok(item.schema===1 && item.source===c.source && item.packSha256===c.packSha256 &&
      item.contentSha256===c.contentSha256 && item.edition===c.hostedEdition && item.version===c.hostedVersion,'Mixed agent guide identity');
  }
  assert.deepEqual(raw.map(digest),[native.manifestSha256,native.worldSha256,native.trainersSha256],'Stale native review input');
  const files=buildAgentGuide(manifest,world,trainers,native);
  const directories=new Set();
  async function directory(dir) {
    if(dir===root || directories.has(dir)) return;
    await directory(dirname(dir));
    if(!verify) await mkdir(dir,{recursive:true});
    assert.ok((await lstat(dir)).isDirectory(),'Invalid guide directory '+dir);
    directories.add(dir);
  }
  const names=[...files.keys()].map(k=>k.slice(1));
  for(const file of names) {
    const target=join(root,file);
    await directory(dirname(target));
    const text=files.get('/'+file);
    if(verify) assert.ok((await input(target)).equals(Buffer.from(text)),'Stale agent guide '+file);
    else {
      // Preserve restaging of a versioned player. Never follow an existing
      // target link or truncate a file shared with a previous release.
      await writeFile(target+'.next',text,{flag:'wx'});
      await rename(target+'.next',target);
    }
  }
  return names;
}
