// Run with NORTHSTAR_AGENT_SITE and NORTHSTAR_MAP_DIR to check a native stage.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { writeGuideFixture } from './agent-guide-fixture.mjs';
import { stageClient, verifyWorldGuide } from './stage-northstar-client.mjs';
import { publishAgentGuide } from './stage-northstar-agent.mjs';

import { minimumBattles } from './stage-northstar-minimum.mjs';
import { actorVisibility, availability, journeyState, leagueFights } from './stage-northstar-progress.mjs';

test('cheapest crossing keeps different victories at the same fork, uses directed edges and respects defeat flags',()=>{
  const graph={cells:new Map([[0,[1,3]],[1,[4]],[3,[4]],[4,[5]],[5,[8]],[8,[]]]),
    sight:new Map([[1,['X']],[3,['Y']],[8,['Y']]]),events:new Map(),warps:new Set(),
    entry:new Set([0]),exit:new Set([8]),forbidden:new Set()};
  const flags=new Map([['X','beat-X'],['Y','beat-Y']]);
  const best=minimumBattles(graph,3,flags);
  assert.deepEqual(best.battles.map(b=>b.id),['Y']);
  assert.equal(best.steps,4);
  assert.equal(minimumBattles(graph,3,flags,new Set(['beat-Y'])).count,0);
  assert.equal(minimumBattles({...graph,entry:graph.exit,exit:graph.entry},3),null);
  graph.forbidden.add(3);
  assert.equal(minimumBattles(graph,3,flags).count,2);
  graph.cells.set(0,[1,2]);
  graph.cells.set(2,[5]);
  assert.equal(minimumBattles(graph,3,flags).jumps.length,1);
});

const load=async file=>JSON.parse(await readFile(file));
test('staging binds the agent entry point, grid, source, pack and every generated page',async t=>{
  const root=await mkdtemp(join(tmpdir(),'northstar-agent-'));
  t.after(()=>rm(root,{force:true,recursive:true}));
  const plan={hosted:'a'.repeat(64),content:'d'.repeat(64),version:2026122007,edition:'fixture'};
  const source=process.env.NORTHSTAR_MAP_SOURCE||'1'.repeat(40);
  await writeGuideFixture(root,plan,source);
  const site=join(root,'site');
  await stageClient(site,true,root,plan);
  const explorer = file => readFile(join(site, 'explorer', file), 'utf8');
  const html = await explorer('index.html');
  const revision = html.match(/src="explorer\.js(\?v=[a-f0-9]{20})"/)?.[1];
  assert.ok(revision);
  for (const asset of ['explorer.css', 'guide.css', 'manifest.json'])
    assert.ok(html.includes('href="' + asset + revision + '"'));
  const entry = await explorer('explorer.js');
  for (const source of ['guide.js', 'world-audit.js', 'atlas.js', 'habitats.js','overview3d.js'])
    assert.ok(entry.includes("from './" + source + revision + "'"));
  assert.ok((await explorer('habitats.js')).includes("from './guide.js" + revision + "'"));
  const habitats = await explorer('dex-habitats.js');
  for (const source of ['guide.js', 'habitats.js'])
    assert.ok(habitats.includes("from './" + source + revision + "'"));
  assert.ok((await explorer('dex-habitats.css')).includes('.habitat-preview'));
  assert.ok((await explorer('world-audit.js')).includes("from './guide.js" + revision + "'"));
  const verify=()=>publishAgentGuide(site,root,true);
  const files=await verify();
  assert.ok(files.includes('llms.txt')&&files.includes('guide/v1/index.json'));
  await stageClient(site,true,root,plan);
  assert.deepEqual(await verify(),files);
  assert.ok(!files.some(f=>f.includes('review-input') || f.includes('guide-coverage')));
  const sidecar=join(root,'review-input.json');
  const data=await load(sidecar);
  for(const [field,value] of [['source','b'.repeat(40)],['packSha256','b'.repeat(64)],['manifestSha256','a'.repeat(64)]]) {
    await writeFile(sidecar,JSON.stringify({...data,[field]:value}));
    await assert.rejects(verify(),/Mixed agent guide|Stale native review/);
  }
  await writeFile(sidecar,JSON.stringify(data));
  await writeFile(join(site,'guide/v1/grid/Room1.json'),'{}');
  await assert.rejects(verify(),/Stale agent guide/);
});

test('release navigation covers all maps, actor IDs, text, story, teams and every path witness',
  {skip:!process.env.NORTHSTAR_AGENT_SITE},async()=>{
    const site=process.env.NORTHSTAR_AGENT_SITE;
    const plan=await load(new URL('./northstar-release.json',import.meta.url));
    const open=url=>load(join(site,url));
    const root=await open('/guide/v1/index.json');
    await verifyWorldGuide(join(site,'explorer'),plan,process.env.NORTHSTAR_MAP_SOURCE);
    await publishAgentGuide(site,process.env.NORTHSTAR_MAP_DIR,true);
    const read=async url=>{
      assert.match(url,/^\/guide\/v1\/[\w/-]+\.json$/);
      const page=await open(url);
      assert.equal(page.api,1);
      assert.deepEqual(page.release,root.release);
      assert.ok(Buffer.byteLength(JSON.stringify(page))<=65536);
      return page;
    };
    async function rows(pages) {
      return (await Promise.all(pages.map(async (p,i)=>{
        const page=await read(p.url);
        assert.equal(page.next,pages[i+1]?.url??null);
        assert.equal(page.items.length,p.count);
        return page.items;
      }))).flat();
    }
    const audit=await open('/explorer/world-audit.json');
    const manifest=await open('/explorer/manifest.json');
    const views=new Map(manifest.maps.map(v=>[v.id,v]));
    const atlas=await read(root.capture.atlas);
    const gallery=await read(atlas.gallery);
    assert.deepEqual(new Set(Object.keys(gallery.slots)),new Set(views.keys()));
    const panels=new Map(atlas.panels.map(p=>[p.id,p]));
    assert.deepEqual(new Set(panels.keys()),new Set(audit.maps
      .filter(r=>['TOWN','ROUTE'].includes(r.environment)).map(r=>r.view)));
    for(const p of panels.values()) {
      assert.ok(p.x>=0 && p.y>=0 && p.x+p.width<=atlas.width && p.y+p.height<=atlas.height);
      for (const q of panels.values()) if (p!==q) {
        for (const a of views.get(p.id).sections) for (const b of views.get(q.id).sections) {
          assert.ok(p.x+a.x+a.width<=q.x+b.x || q.x+b.x+b.width<=p.x+a.x ||
            p.y+a.y+a.height<=q.y+b.y || q.y+b.y+b.height<=p.y+a.y, a.map+' overlaps '+b.map);
        }
      }
      if(p.category==='optional') assert.equal(p.approach.at(-1),p.id);
    }
    for(const s of atlas.seams.filter(s=>s.joined)) {
      const a=panels.get(s.from), b=panels.get(s.to);
      assert.deepEqual([b.x-a.x,b.y-a.y],[s.x,s.y]);
    }
    for (const [id,w,h] of [['ely-shore-pass',78,76],['route-13',128,128],['boundary-waters',128,48]]) {
      for (const view of [views.get(id),panels.get(id)]) assert.deepEqual([view.width,view.height],[w,h]);
      assert.deepEqual(gallery.slots[id].slice(2),[2*w,2*h]);
    }
    for (const [a,b] of [['ely','ely-shore-pass'],['ely-shore-pass','route-11'],['route-11','grand-marais'],
      ['route-12','marais-cedar-approach'],['boundary-waters','route-12'],['route-13','route-12'],
      ['boundary-waters','route-13'],['route-13','ely']]) {
      for (const [from,to] of [[a,b],[b,a]]) {
        assert.ok(atlas.seams.some(s=>s.from===from && s.to===to && s.joined),from+' to '+to);
      }
    }
    assert.ok(atlas.progression.reviewed);
    assert.ok(atlas.progression.itinerary.every(Boolean));
    assert.equal(panels.get('route-1').category,'journey');
    for (const id of ['moorhead','fairgrounds','ely-shore-pass','lower-woods','upstream-woods',
      'winona-river-mouth','mississippi-confluence']) assert.equal(panels.get(id).category,'optional',id);
    assert.equal(panels.get('room-mnstillrootgrove').category,'postgame');
    assert.notEqual(panels.get('lake-itasca').category,'optional');
    assert.equal(panels.get('ely').champion[0],'MnEly');
    for(const period of ['day','night']) {
      const totals=root.capture.actors.periods[period];
      assert.equal(totals.visible+totals.excluded,root.coverage.objects);
      assert.ok(totals.visible>0);
    }
    const trainers=await open('/explorer/trainers.json');
    assert.deepEqual(root.routes.map(v=>v.number),Array.from({length:20},(_,i)=>i+1));
    assert.equal(root.coverage.mapSections,audit.maps.length);
    assert.equal(root.coverage.trainers,trainers.posts.length);
    const grids=new Map();
    const trades=new Map();
    for(const src of audit.maps) {
      const room=await read('/guide/v1/rooms/'+src.id+'.json');
      const grid=await read(room.grid);
      grids.set(src.id,grid);
      assert.equal(grid.rows.length,room.section.height);
      const npcs=await rows(room.parts.npcs);
      assert.deepEqual(npcs.map(o=>[o.id,o.script,o.x,o.y]),src.objects.map(o=>[o.id,o.script,o.x,o.y]));
      for(const period of ['day','night']) {
        const layer=views.get(src.view).actors[period];
        for(const actor of npcs) {
          const appearance=actor.appearance[period];
          const sprite=layer.sprites.find(s=>s.id===actor.id);
          assert.equal(appearance.visible,Boolean(sprite));
          if(sprite) {
            assert.deepEqual(appearance.frames,sprite.frames);
            assert.deepEqual(appearance.bounds,sprite.bounds);
            assert.equal(appearance.atlas,'/explorer/'+layer.atlas);
          } else assert.equal(appearance.reason,layer.excluded[actor.id]);
        }
      }
      const texts=await rows(room.parts.dialogue);
      assert.deepEqual(Object.fromEntries(texts.map(t=>[t.label,t.text])),src.dialogue);
      const events=await rows(room.parts.events);
      assert.equal(events.length,Object.keys(src.scripts).length);
      for(const event of events) {
        const steps=src.scripts[event.label];
        assert.equal(event.steps.length,steps.length);
        for(const [i,step] of steps.entries()) {
          for(const key of Object.keys(step)) assert.deepEqual(event.steps[i][key],step[key]);
          if(step.kind==='Pokemon trade') {
            const trader=npcs.find(o=>o.script===event.label);
            assert.equal(trader?.role,'trader',event.id);
            assert.ok(event.context.includes(trader.id));
            assert.deepEqual(trader.trade,step.trade);
            const {id,playerGives,playerReceives,trader:name,nickname}=trader.trade;
            assert.ok(playerGives && playerReceives && playerGives!==playerReceives,event.id);
            assert.ok(!trades.has(id),'Duplicate trade '+id);
            trades.set(id,{room:src.id,playerGives,playerReceives,name,nickname});
          }
        }
      }
      const doors=(await rows(room.parts.exits)).filter(e=>e.kind==='warp');
      // The opening snapshot cannot distinguish a sealed hatch from a
      // passive arrival or prove access beyond a shutter or a guard.
      const stairs={
        MnStPaulUnionDepot:[[4,11,'MnDepotSorting',15,22,'MnRadioHatch',
          'ENGINE_GLACIERBADGE','EVENT_MN_LIGHTHOUSE_SIGNAL','EVENT_MN_RADIO_ICE_ALERT']],
        MnDepotSorting:[[29,19,'MnDepotExchange',29,4,'MnRadioSortingDoors','EVENT_MN_RADIO_ICE_PASS']],
        MnDepotVault:[[15,3,'MnIceLineRoom',9,14,'MnRadioVaultDoors','EVENT_MN_RADIO_ICE_POWER']],
        MnIceLineRoom:[[15,3,'MnDepotYard',23,30,'MnRadioLineDoors','EVENT_MN_RADIO_ICE_FEED']],
        MnDepotYard:[[41,3,'MnDepotUplink',5,30,'MnRadioYardTracks','EVENT_MN_RADIO_ICE_TRAIN']],
        MnBoundaryWatersSurveyShelter:[[13,8,'MnBoundaryLanding',43,68,'MnArcShelterHatch',
          'EVENT_MN_RADIO_ICE_CLEAR','EVENT_MN_ARC_LINK_SENT']],
        MnBoundaryLanding:[[7,3,'MnBoundaryReservoir',7,68,'MnBasinLiftTiles','EVENT_MN_BASIN_RESCUE'],
          [79,3,'MnBoundaryReservoir',79,4,'MnBasinLiftTiles','EVENT_MN_BASIN_EVAC'],
          [43,3,'MnBoundaryCrossing',49,76,'MnBasinLiftTiles','EVENT_MN_BASIN_EVAC'],
          [71,3,'MnBoundaryIntake',4,19,'MnBasinTurbineObjects','EVENT_MN_BASIN_FOREMAN']],
        MnBoundaryReservoir:[[79,3,'MnBoundaryLanding',79,4,'MnBasinCisternTiles','EVENT_MN_BASIN_EVAC']],
      }[src.id]??[];
      for(const [x,y,toRoom,toX,toY,script,...flags] of stairs) {
        const stair=doors.find(d=>d.x===x && d.y===y);
        assert.deepEqual([stair.toRoom,stair.toX,stair.toY,stair.script,stair.requires],
          [toRoom,toX,toY,script,flags]);
      }
      const departures=src.doors.filter(d=>{
        if(d.arrivalOnly) return false;
        if(stairs.some(([x,y,to])=>d.x===x && d.y===y && d.toMap===to)) return true;
        const x=(d.x-grid.origin[0])*4;
        const code=parseInt(grid.rows[d.y-grid.origin[1]].slice(x,x+2),16);
        return (code>=112 && code<=127) || grid.legend[code].startsWith('PIT');
      });
      assert.deepEqual(doors.map(d=>[d.x,d.y]),departures.map(d=>[d.x,d.y]));
      if(src.id==='MnR17C00R01')
        assert.deepEqual(doors.filter(d=>d.x===45).map(d=>d.y),[49]);
      for(const d of doors.filter(d=>d.dynamic)) assert.equal(d.toRoom,null);
    }
    for(const post of trainers.posts) {
      const {record}=await read('/guide/v1/trainers/'+post.id+'.json');
      assert.deepEqual(record.local,post.local);
      assert.equal(manifest.capture.trainerMotion.portraits[record.entrance.cell],post.portrait);
      assert.equal(record.entrance.introX.length,73);
      assert.equal(record.entrance.exitX.length,24);
      assert.equal(record.entrance.resultX.length,64);
      if(post.id==='MN_R01_T01') {
        assert.ok(record.appearance.day.visible && record.appearance.night.visible);
        assert.ok(record.appearance.day.frames.up.length>1);
      }
      for(const [i,team] of post.teams.entries()) {
        assert.deepEqual(record.teams[i].members.map(({species,low,high})=>({species,low,high})),team.members);
      }
    }
    let checked=0;
    for(const entry of root.routes) {
      const route=await read(entry.url),cells=new Map(),seams=new Set(),sight=new Map(),ledges=new Set();
      const footprints=new Set(),activeFootprints=new Set();
      const scenario=journeyState(route.firstVisit.badges);
      for(const section of route.rooms) {
        const room=await read(section.url);
        const grid=grids.get(room.id);
        for(const [x,y,u,v] of grid.jumps||[]) {
          const [ox,oy]=grid.origin;
          ledges.add([ox+x,oy+y,ox+u,oy+v].join(','));
        }
        grid.rows.forEach((row,y)=>{
          for(let x=0;x<grid.width;x++) cells.set((x+grid.origin[0])+','+(y+grid.origin[1]),parseInt(row.slice(x*4+2,x*4+4),16));
        });
        for(const e of await rows(room.parts.exits)) if(e.kind==='seam' && e.toMap===route.id)
          seams.add([e.x,e.y,e.toX,e.toY].join(','));
        for(const p of await rows(room.parts.npcs)) {
          const key=[p.x,p.y].join(',');
          footprints.add(key);
          const rawRoom=audit.maps.find(r=>r.id===room.id);
          const rawActor=rawRoom.objects.find(o=>o.id===p.id);
          assert.ok(rawActor);
          if(actorVisibility(rawRoom,rawActor,scenario).visible!==false) activeFootprints.add(key);
          if(p.trainer) sight.set((await read(p.trainer)).id,new Set(p.sight.map(xy=>xy.join(','))));
        }
      }
      function witness(path,avoid=null,conditional=false) {
        const blocked=conditional?activeFootprints:footprints;
        if(!path) return;
        const points=[path.turns[0]];
        for(const [tx,ty] of path.turns.slice(1)) {
          let [x,y]=points.at(-1);
          assert.ok(x===tx || y===ty);
          const dx=Math.sign(tx-x),dy=Math.sign(ty-y);
          const bit=dx===1?2:dx===-1?8:dy===1?4:1;
          while(x!==tx||y!==ty) {
            const jump=path.jumps?.find(j=>j.step===points.length);
            if(jump) {
              assert.ok(ledges.has([x,y,jump.x,jump.y].join(',')));
              assert.deepEqual([jump.x,jump.y],[x+2*dx,y+2*dy]);
              x=jump.x;y=jump.y;points.push([x,y]);
              continue;
            }
            assert.ok((cells.get(x+','+y)&bit)||seams.has([x,y,x+dx,y+dy].join(',')), JSON.stringify({route:route.id, from:[x,y], to:[x+dx,y+dy], cell:cells.get(x+','+y), path, avoid}));
            x+=dx;y+=dy;points.push([x,y]);
          }
        }
        assert.equal(points.length,path.steps+1);
        if(path.battles) {
          assert.equal(path.count,new Set(path.battles.map(b=>b.defeatFlag)).size);
          for(const b of path.battles) {
            assert.deepEqual(points[b.step],[b.x,b.y]);
            assert.ok(sight.get(b.id).has([b.x,b.y].join(',')));
          }
        }
        for(const xy of points) {
          const key=xy.join(',');
          assert.ok(cells.get(key)&16);
          assert.ok(!blocked.has(key), route.id+' occupied actor footprint '+key);
          for(const [id,set] of sight) if(avoid==='all'||avoid===id) assert.ok(!set.has(key));
        }
      }
      for(const pair of await rows(route.walking.paths)) {
        if(route.id==='route-20' && ['rainy-river-icefields','boundary-waters'].includes(pair.from)
          && ['rainy-river-icefields','boundary-waters'].includes(pair.to)) {
          assert.equal(pair.minimum.count,3);
          assert.equal(pair.detour.count,2);
          const outer = ['MN_R20_T11','MN_R20_T12'];
          if(pair.from==='boundary-waters') outer.reverse();
          assert.deepEqual(pair.minimum.battles.map(b=>b.id),[outer[0],'MN_R20_T03',outer[1]]);
          assert.deepEqual(pair.detour.legs.map(l=>l.battles.map(b=>b.id)),[[outer[0]],[],[outer[1]]]);
          assert.deepEqual(pair.detour.legs.map(l=>l.steps),
            pair.from==='rainy-river-icefields'?[78,64,55]:[56,45,77]);
        }
        witness(pair.minimum,null,true);
        witness(pair.withPartner,null,true);
        witness(pair.shortest);
        witness(pair.bypass==='shortest'?pair.shortest:pair.bypass,'all');
        for(const [id,proof] of Object.entries(pair.individual)) witness(proof,id);
        checked++;
      }
    }
    assert.equal(checked,root.coverage.crossings);
    const view=id=>read('/guide/v1/maps/'+id+'.json');
    const josie=trainers.posts.find(p=>p.id==='MN_FRIEND_WINONA');
    const home=audit.maps.find(r=>r.id===josie.section);
    const first=journeyState(0);
    assert.equal(availability(josie,home,first).status,'hidden');
    first.flags.EVENT_MN_JOSIE_LEAGUE_WON=true;
    assert.equal(availability(josie,home,first).status,'locked');
    assert.equal(availability(josie,home,journeyState(8,true)).status,'story-choice');
    assert.equal((await view('winona')).level.posts,0);
    const league=audit.maps.flatMap(leagueFights);
    assert.deepEqual(league.filter(f=>f.phase==='first').sort((a,b)=>a.run-b.run)
      .map(f=>f.battles[0].trainer),['MN_LEAGUE_1','MN_LEAGUE_2','MN_LEAGUE_3','MN_HALDEN_FIRST','MN_CHAMPION']);
    const changes=(await read(root.review)).progression;
    assert.equal(changes.find(c=>c.to==='route-4').from,'room-mnminneapolisgym');
    assert.equal(changes.find(c=>c.to==='route-4').fromLevel.high,22);
    for(const city of ['minneapolis','st-paul']) {
      const posts=(await view(city)).trainers.filter(p=>p.role==='field');
      assert.ok(posts.length && posts.every(p=>p.status==='opt-in'));
    }
    const fair=await view('fairgrounds');
    assert.ok(fair.trainers.some(t=>t.status==='field'));
    const route5=await view('route-5');
    for(const [map,other] of [[fair,'route-5'],[route5,'fairgrounds']]) {
      assert.ok(!map.nearby.some(n=>n.id===other));
      assert.ok(!map.places.some(p=>p.to===other));
      assert.ok(!(await rows(map.walking.paths)).some(p=>p.from===other||p.to===other));
    }
    assert.equal(fair.walking.outdoorPairs,0);
    assert.ok(fair.nearby.some(n=>n.id==='st-paul' && n.inbound && n.outbound));
    assert.ok((await rows(route5.walking.paths)).some(p=>p.from==='minneapolis' && p.to==='st-cloud' && p.direction==='outbound'));
    const story=await read(root.progression);
    const witness=await read(story.witness);
    assert.deepEqual(witness.missing,[]);
    assert.equal(witness.complete,true);
    assert.equal(witness.wins,5);
    assert.equal(witness.flags.filter(f=>/^ENGINE_.*BADGE$/.test(f)).length,8);
    assert.ok(witness.flags.includes('EVENT_MN_LEAGUE_CHAMPION'));
    const proofs=await rows(story.evidencePages);
    const cinematic=Boolean(story.stagePages);
    const stages=cinematic?(await rows(story.stagePages)).sort((a,b)=>a.ordinal-b.ordinal):story.stages;
    if(cinematic) {
      assert.deepEqual(stages.map(s=>s.id),story.stages.map(s=>s.id));
      for(const index of story.stages) {
        const s=stages.find(s=>s.id===index.id);
        assert.deepEqual([s.title,s.map,s.view,s.category,s.chapter],[index.title,index.map,index.view,index.category,index.chapter]);
        assert.ok(Array.isArray(s.requires) && Array.isArray(s.grants));
        assert.ok(story.stagePages.some(page=>page.url===index.details && page.first<=index.id && index.id<=page.last));
      }
    }
    for(const stage of stages) {
      const page=story.evidencePages.find(p=>p.url===stage.evidence);
      assert.ok(page.first<=stage.id && stage.id<=page.last);
      const proof=proofs.find(p=>p.id===stage.id);
      assert.equal(proof.map,stage.map);
      const scripts=audit.maps.find(r=>r.id===stage.map).scripts;
      for(const e of proof.steps) assert.ok(scripts[e.script].some(s=>
        s.at===e.at && s.flag===e.flag && s.action===e.action),stage.id);
      if(cinematic&&stage.automatic) {
        const room=audit.maps.find(r=>r.id===stage.map);
        assert.deepEqual(proof.entry,stage.entry);
        assert.ok(stage.entry?.path?.length);
        const path=stage.entry.path;
        assert.equal(path.at(-1),stage.script);
        if(stage.entry.trigger) assert.ok(room.triggers.some(t=>JSON.stringify(t)===JSON.stringify(stage.entry.trigger)));
        else assert.ok(room.objects.some(o=>o.id===stage.entry.actor&&o.script===path[0]));
        for(let i=1;i<path.length;i++) assert.ok(scripts[path[i-1]].some(o=>o.kind==='branch'&&o.target===path[i]));
      }
    }
    const chapter=witness.steps.map(s=>s.stage);
    const stageById=id=>stages.find(s=>s.id===id);
    const via=id=>witness.steps.find(s=>s.stage===id).via;
    assert.deepEqual(chapter.filter(id=>/^(radio-|basin-)/.test(id) ||
      ['badge-6','badge-7','signal','chief','cedar-latch','link','hatch','landing','intake','badge-8'].includes(id)),
      ['badge-6','badge-7','signal','radio-alert','radio-hatch','radio-pass','radio-rook','radio-power',
        'radio-guard','radio-tech','radio-middle','radio-right','radio-tune','radio-feed',
        'radio-token','radio-train','radio-bell',
        'radio-clear','chief','cedar-latch',...(cinematic?[]:['link']),'hatch','basin-guard','basin-worker','basin-valve','basin-rescue',
        'basin-watch','basin-cut','basin-power','basin-drain','basin-winch','basin-evac',
        'basin-west','basin-east','basin-keeper','basin-reedbed','basin-lake','basin-foreman','landing','intake','badge-8']);
    assert.deepEqual([...(cinematic?via('sorting-cue'):[]),...via('radio-pass')].map(e=>e.at),[[4,11],[3,3],[3,3],[31,7]]);
    assert.deepEqual(via('radio-rook').map(e=>e.at),[[3,3],[29,19]]);
    assert.equal(via('radio-guard')[0].shortcut.flag,'EVENT_MN_RADIO_ICE_POWER');
    assert.equal(via('radio-token').at(-1).toWing,'east');
    assert.deepEqual(via('radio-train').map(e=>e.to),['MnDepotRings','MnDepotYard']);
    assert.deepEqual(via(cinematic?'tower-cue':'radio-bell').map(e=>e.to),['MnDepotUplink','MnIceTransmitter']);
    assert.equal(views.get(stageById('chief').view).name,'Cedar Tackle');
    assert.deepEqual(stageById('cedar-latch').grants,['EVENT_MN_BASIN_LATCH',...(cinematic?['EVENT_MN_ARC_LINK_SENT']:[])]);
    assert.equal(stageById('link').script,'MnCedarPaddles');
    assert.ok(stageById('link').requires.includes('EVENT_MN_BASIN_LATCH'));
    assert.deepEqual(stageById('link').grants,['EVENT_MN_ARC_LINK_SENT']);
    assert.ok(!stageById('hatch').requires.includes('EVENT_MN_BASIN_LATCH'));
    const keeper=trainers.posts.find(p=>p.id==='MN_BASIN_KEEPER');
    assert.deepEqual([keeper.section,keeper.role,keeper.class,keeper.name],['MnBoundaryCrossing','story','LODE GUARD','VALE']);
    assert.deepEqual(stageById('basin-foreman').requires,['EVENT_MN_BASIN_EVAC','EVENT_MN_BASIN_LAKE']);
    const foreman=(await read('/guide/v1/trainers/MN_BASIN_FOREMAN.json')).record;
    assert.equal(foreman.firstVisit.status,'locked');
    assert.deepEqual(foreman.firstVisit.blockedBy,stageById('basin-foreman').requires);
    const firstLanding=(await view(stageById('basin-guard').view)).trainers;
    assert.equal(firstLanding.find(p=>p.id==='MN_BASIN_FOREMAN').status,'locked');
    assert.equal(firstLanding.find(p=>p.id==='MN_BASIN_GUARD').status,'story-battle');
    assert.deepEqual(stageById('basin-lake').requires,['EVENT_MN_BASIN_KEEPER','EVENT_MN_BASIN_REEDBED']);
    assert.ok(witness.skipped.includes('basin-kit'));
    assert.ok(!witness.flags.includes('EVENT_MN_BASIN_KIT'));
    for(const id of ['basin-west','basin-east','basin-keeper','basin-reedbed','basin-lake'])
      assert.ok(stageById(id).until.includes('EVENT_MN_BASIN_FOREMAN'));
    for(const [order,steps] of [
      [['basin-west','basin-east','basin-keeper'],witness.steps.filter(s=>['basin-west','basin-east','basin-keeper'].includes(s.stage))],
      [['basin-east','basin-west','basin-keeper'],witness.eastFirst],
    ]) {
      assert.deepEqual(steps.map(s=>s.stage),order);
      const approach=cinematic?via('crossing-cue'):steps[0].via;
      assert.deepEqual(approach.map(e=>e.to),['MnBoundaryLanding','MnBoundaryCrossing']);
      assert.deepEqual(approach.at(-1).landing,[49,76]);
      assert.deepEqual(steps[1].via,[]);
      assert.deepEqual(steps[2].via,[]);
      for(const step of steps.slice(0,2)) {
        assert.deepEqual(stageById(step.stage).requires,['EVENT_MN_BASIN_EVAC']);
        assert.equal(stageById(step.stage).wing,undefined);
      }
    }
    assert.deepEqual(stageById('basin-keeper').requires,['EVENT_MN_BASIN_WEST','EVENT_MN_BASIN_EAST']);
    for(const id of ['basin-worker','basin-valve','basin-rescue','basin-cut','basin-power','basin-drain',
      'basin-winch','basin-evac','basin-reedbed','basin-lake']) assert.deepEqual(via(id),[],id);
    assert.deepEqual(via(cinematic?'reservoir-cue':'basin-watch').map(e=>e.to),['MnBoundaryReservoir']);
    assert.deepEqual(via('basin-foreman').map(e=>[e.to,e.at,e.landing]),[['MnBoundaryLanding',[49,77],[43,4]]]);
    assert.deepEqual(via(cinematic?'intake-cue':'landing').map(e=>e.to),['MnBoundaryIntake']);
    for(const stage of stages.filter(s=>['optional','postgame'].includes(s.category)))
      assert.ok(witness.skipped.includes(stage.id));
    assert.ok(witness.flags.includes('EVENT_MN_RADIO_ICE_CLEAR'));
    assert.deepEqual(stageById('badge-7').requires,['ENGINE_MINERALBADGE','EVENT_MN_GYM_7_COURT_OPEN',...(cinematic?['EVENT_MN_HEADWATERS_REPORT']:[])]);
    if(cinematic) {
      const mandatory=['parcel','tamarack-report','badge-1','varel-handoff','route2-witness','mankato-blockade','badge-2',
        'convoy-left','convoy-tail','jo-meet','jo-search','recruitment','rescue','dispatch-sketch','ellis-reunion','badge-3','mina-tip',
        'sera','brainerd-crisis','badge-6','brainerd-expedition','leech-handoff','itasca-request','itasca','proof','report','badge-7',
        'rail-warning','nell-warning','mine-crew','rapids-arrival','depot','ship-brief','ship-deck','ship-guard','ship-manifest',
        'signal','radio-alert','depot-arrival','sorting-cue','studio-cue','yard-cue','tower-cue','radio-clear','gale-handoff',
        'cedar-cue','cedar-latch','landing-cue','reservoir-cue','crossing-cue','intake-cue','intake','harbor-restored','badge-8','ely-arrival','champion'];
      let prior=-1;
      for(const id of mandatory) {
        const at=chapter.indexOf(id); assert.ok(at>prior,'Cinematic required order: '+id); prior=at;
        assert.ok(witness.steps[at].grants.every(f=>witness.flags.includes(f)));
      }
      assert.ok(witness.skipped.includes('notebook')&&!witness.flags.includes('EVENT_MN_PRAIRIE_NOTEBOOK'));
      assert.ok(!stages.filter(s=>s.category==='required').some(s=>s.requires.includes('EVENT_MN_PRAIRIE_NOTEBOOK')));
      assert.ok(stageById('signal').requires.includes('EVENT_MN_N2_NORTH_BELL_CLEARED'));
      assert.equal(stageById('rail-warning').map,'MnR09C00R01');
      assert.ok(witness.skipped.includes('rail-warning-mnr09c00r00')&&witness.skipped.includes('rail-warning-mnr09c01r00'));
      const blockade=story.routes.find(r=>r.number===3).gates.find(g=>g.map==='MnMankato');
      assert.deepEqual([blockade.direction,blockade.requires,blockade.next],['north',['ENGINE_HIVEBADGE'],'route-3']);
      const depotGate=story.routes.find(r=>r.number===10).gates.find(g=>g.map==='MnGrandRapids');
      assert.deepEqual([depotGate.direction,depotGate.requires,depotGate.next],['east',['EVENT_MN_DEPOT_CLEARED'],'route-10']);
      assert.ok(depotGate.legacy.anyOf.includes('EVENT_MN_SURVEY_RESTORED'));
      assert.equal(stageById('radio-alert').script,'MnN2LateMaraisAlert');
      for(const id of ['fair-welcome','fair-chase','fair-reunion','mille-welcome','mille-pier','detroit-welcome','detroit-patrol',
        'detroit-dock','moorhead-welcome','moorhead-press','falls-welcome','falls-weather-register','manor-arrival','manor-organ','manor-gallery','manor-model','manor-attic','manor-reunion','manor-prize','stillroot-welcome',
        'stillroot-solve','stillroot-capture','kettle-welcome','kettle-wake','kettle-capture','home-finale']) assert.ok(witness.skipped.includes(id),id);
      assert.deepEqual(atlas.progression.tamarack.stops,['rochester','route-1','winona',stageById('tamarack-report').view,'winona','route-1','rochester']);
      assert.ok(atlas.progression.ship.stops.includes(stageById('ship-guard').view));
    }
    const south=stageById('radio-flight-south'), north=stageById('radio-flight-north');
    assert.deepEqual([south.flight.position,south.flight.landing],[[14,11],[8,9]]);
    assert.deepEqual([north.flight.position,north.flight.landing],[[6,9],[15,11]]);
    assert.ok(south.until.includes('EVENT_MN_RADIO_ICE_CLEAR'));
    assert.deepEqual(north.until,stageById('radio-hatch').until);
    assert.ok(!north.until.includes('EVENT_MN_RADIO_ICE_CLEAR'));
    for(const id of ['chief','cedar-latch','link','hatch']) {
      assert.ok(stageById(id).requires.includes('EVENT_MN_RADIO_ICE_CLEAR'));
      if(cinematic&&id==='cedar-latch') continue;
      assert.deepEqual(stageById(id).legacy.anyOf,north.until);
      assert.ok(stageById(id).legacy.anyOf.includes('EVENT_MN_BASIN_BACKSTAIR'));
      assert.ok(!stageById(id).legacy.anyOf.some(f=>['EVENT_MN_GYM_7_DEFEATED','ENGINE_GLACIERBADGE'].includes(f)));
    }
    const {radio,basin}=atlas.progression;
    assert.equal(radio.chapter,8);
    if(!cinematic) assert.deepEqual(radio.stops,['grand-marais','st-paul','room-mnstpauluniondepot',
      'room-mndepotsorting','room-mndepotexchange','room-mndepotsorting','room-mndepotvault',
      'room-mndepotsorting','room-mndepotexchange','room-mndepotvault','room-mnicelineroom',
      'room-mnicestudio','room-mnicelineroom','room-mndepotyard','room-mndepotrings','room-mndepotuplink',
      'room-mndepotrings','room-mndepotyard','room-mndepotuplink','room-mnicetransmitter',
      'room-mndepotuplink','room-mndepotyard','room-mnicelineroom',
      'room-mndepotvault','room-mndepotsorting','room-mnstpauluniondepot','st-paul','grand-marais']);
    if(cinematic) for(const id of ['depot-arrival','sorting-cue','radio-pass','radio-rook','studio-cue','yard-cue','tower-cue'])
      assert.ok(radio.stops.includes(stageById(id).view),id);
    assert.deepEqual(basin.stops,['boundary-waters',stageById('chief').view,'room-mnboundarylanding',
      'room-mnboundaryreservoir','room-mnboundarylanding','room-mnboundarycrossing','room-mnboundarylanding',
      stageById('intake').view,'room-mnboundarylanding',stageById('chief').view,'boundary-waters']);
    const chapter8=await read(root.chapters[7].url);
    for(const trip of [radio,basin,...(cinematic?[atlas.progression.ship]:[])]) {
      const start=chapter8.itinerary.indexOf(trip.stops[0]);
      assert.deepEqual(chapter8.itinerary.slice(start,start+trip.stops.length),trip.stops);
    }
    for(const panel of panels.values()) if(panel.category==='optional')
      assert.ok(!witness.visited.includes(panel.id));
    for(const gate of story.routes.flatMap(r=>r.gates)) {
      assert.ok(gate.keeper && gate.reopened && gate.affectedExits.length);
      const source=stages.find(s=>s.id===gate.resolution);
      assert.ok(source && gate.requires.every(f=>source.grants.includes(f)));
    }
    const chapter5=await read(root.chapters[4].url);
    assert.deepEqual(chapter5.itinerary.slice(0,2),['route-4','route-5']);
    assert.ok(!chapter5.itinerary.includes('fairgrounds'));
    assert.equal(changes.filter(c=>c.to==='route-4').length,1);
    const practice=(await read(root.routes[0].url)).practice;
    assert.equal(practice.outcomes.filter(o=>o.target===practice.ready).length,4);
    assert.deepEqual(practice.individuallyRequired,[]);
    const amy=(await read('/guide/v1/trainers/MN_R02_T03.json')).record;
    const road=await read(amy.map);
    const section=await read(amy.room);
    const actor=(await rows(section.parts.npcs)).find(o=>o.id===amy.actor);
    assert.deepEqual([actor.localX,actor.localY],amy.local);
    assert.notDeepEqual(amy.local,[47,37]);
    const line=(await rows(section.parts.dialogue)).find(t=>t.label==='MN_R02_T03ReturnText');
    assert.ok(line.context.includes(amy.actor));
    const forward=(await rows(road.walking.paths)).find(p=>p.from==='rochester' && p.to==='mankato');
    const contact=forward.shortest.encounters.find(e=>e.id===amy.id);
    assert.ok(actor.sight.some(([x,y])=>contact.x===x && contact.y===y));
    assert.ok(!forward.individual[amy.id].trainers.includes(amy.id));
    assert.ok(forward.individual[amy.id].steps>=forward.shortest.steps);
    const offers=await load(new URL('../planning/minnesota/towns/trades.json',import.meta.url));
    assert.equal(trades.size,offers.length,'Resident trade count');
    const search=new Map((await rows((await read(root.search)).pages)).map(r=>[r.term,r.rooms]));
    for(const {id,room,wants:playerGives,offers:playerReceives,trainer:name,nickname} of offers) {
      assert.deepEqual(trades.get('NPC_TRADE_MN_'+id),{room,playerGives,playerReceives,name,nickname},id);
      for(const term of ['trader',playerGives,playerReceives,name,nickname]) {
        const key=term.toLowerCase().replace(/[^a-z0-9]/g,'');
        assert.ok(search.get(key)?.includes(room),'Missing '+term+' in '+room);
      }
    }
    const quests=await read(root.quests);
    const canoe=(await rows(quests.pages)).find(r=>r.key==='item-CANOE'&&r.action==='reward');
    assert.equal(canoe.script,'MnCanoeShopOwner');
    assert.equal(canoe.room,'MnStPaulAnglerHouse');
    const coords=e=>[e.x,e.y,e.toX,e.toY];
    const gate='room-mnitascagatehouse';
    const cedar='marais-cedar-approach', shore='room-mngrandmaraisshoregate', kettle='devils-kettle';
    for(const [source,room,target,lanes] of [
      ['st-paul','MnStPaul','fairgrounds',[[28,1,92,69],[29,1,93,69]]],
      ['fairgrounds','MnStateFairgrounds','st-paul',[[92,70,28,2],[93,70,29,2]]],
      ['route-14','MnR14C00R00',gate,[[4,42,9,4],[4,43,9,5]]],
      ['lake-itasca','MnLakeItasca',gate,[[43,24,0,4],[43,25,0,5]]],
      [gate,'MnItascaGatehouse','route-14',[[9,4,5,42],[9,5,5,43]]],
      [gate,'MnItascaGatehouse','lake-itasca',[[0,4,42,24],[0,5,42,25]]],
      [cedar,'MnMaraisCedarApproach',shore,[[19,14,0,4],[19,15,0,5],[24,14,9,4],[24,15,9,5]]],
      [shore,'MnGrandMaraisShoreGate',cedar,[[0,4,18,14],[0,5,18,15],[9,4,25,14],[9,5,25,15]]],
      [cedar,'MnMaraisCedarApproach',kettle,[[12,4,30,32],[13,4,30,32]]],
      [kettle,'MnDevilsKettle',cedar,[[28,32,12,5],[28,33,12,5]]]
    ]) {
      const doors=await rows((await read('/guide/v1/rooms/'+room+'.json')).parts.exits);
      const links=doors.filter(e=>e.toMap===target);
      assert.deepEqual(links.map(coords),lanes);
      if(source===kettle||target===kettle) {
        const script=source===kettle?'MnKettleTrailExit':'MnKettleTrailEntry';
        assert.ok(links.every(e=>e.kind==='walk' && e.script===script && e.triggers.includes(e.id)));
      }
      const pins=views.get(source).exits.filter(e=>e.to===target);
      assert.deepEqual(pins.map(coords),lanes);
      assert.deepEqual((await view(source)).places.filter(e=>e.to===target),pins);
    }
    const approach=await view(cedar);
    for(const id of [shore,kettle]) {
      const side=await view(id);
      assert.deepEqual(side.chapters,approach.chapters);
      assert.ok(approach.nearby.some(e=>e.id===id && e.inbound && e.outbound));
      assert.ok(side.nearby.some(e=>e.id===cedar && e.inbound && e.outbound));
    }
    assert.equal((await view(shore)).places.length,4);
    assert.equal((await view(kettle)).places.length,2);
    const gatehouse=await view(gate);
    assert.equal(gatehouse.places.length,4);
    assert.deepEqual(audit.maps.find(r=>r.id==='MnItascaGatehouse').doors
      .filter(d=>d.arrivalOnly).map(d=>[d.x,d.y]),[[1,4],[1,5],[8,4],[8,5]]);
    const route14=await view('route-14'), lake=await view('lake-itasca');
    assert.deepEqual(gatehouse.chapters,route14.chapters);
    assert.deepEqual(lake.chapters,route14.chapters);
    for(const [map,other] of [[lake,route14],[route14,lake]]) {
      assert.ok(!map.places.some(e=>e.to===other.id));
      assert.ok(!map.nearby.some(e=>e.id===other.id));
      assert.ok(map.nearby.some(e=>e.id===gate && e.inbound && e.outbound));
    }
    for(const [map,a,b] of [[route14,'bemidji',gate],[gatehouse,'route-14','lake-itasca'],
      [lake,gate,'route-19']]) {
      const paths=await rows(map.walking.paths);
      for(const [from,to] of [[a,b],[b,a]]) {
        const journey=paths.find(p=>p.from===from && p.to===to);
        assert.ok(journey?.minimum,from+' through '+map.id+' to '+to);
        if(map===gatehouse) assert.equal(journey.minimum.steps,9);
      }
    }
  });
