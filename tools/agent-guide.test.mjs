// Run with NORTHSTAR_AGENT_SITE and NORTHSTAR_MAP_DIR to check a native stage.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { writeGuideFixture } from './agent-guide-fixture.mjs';
import { stageClient, verifyWorldGuide } from './stage-northstar-client.mjs';
import { publishAgentGuide } from './stage-northstar-agent.mjs';

const load=async file=>JSON.parse(await readFile(file));
test('staging binds the agent entry point, grid, source, pack and every generated page',async t=>{
  const root=await mkdtemp(join(tmpdir(),'northstar-agent-'));
  t.after(()=>rm(root,{force:true,recursive:true}));
  const plan={hosted:'a'.repeat(64),content:'d'.repeat(64),version:2026122007,edition:'fixture'};
  const source=process.env.NORTHSTAR_MAP_SOURCE||'1'.repeat(40);
  await writeGuideFixture(root,plan,source);
  const site=join(root,'site');
  await stageClient(site,true,root,plan);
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
    const trainers=await open('/explorer/trainers.json');
    assert.deepEqual(root.routes.map(v=>v.number),Array.from({length:20},(_,i)=>i+1));
    assert.equal(root.coverage.mapSections,audit.maps.length);
    assert.equal(root.coverage.trainers,trainers.posts.length);
    const grids=new Map();
    for(const src of audit.maps) {
      const room=await read('/guide/v1/rooms/'+src.id+'.json');
      const grid=await read(room.grid);
      grids.set(src.id,grid);
      assert.equal(grid.rows.length,room.section.height);
      const npcs=await rows(room.parts.npcs);
      assert.deepEqual(npcs.map(o=>[o.id,o.script,o.x,o.y]),src.objects.map(o=>[o.id,o.script,o.x,o.y]));
      const texts=await rows(room.parts.dialogue);
      assert.deepEqual(Object.fromEntries(texts.map(t=>[t.label,t.text])),src.dialogue);
      const events=await rows(room.parts.events);
      assert.equal(events.length,Object.keys(src.scripts).length);
      for(const event of events) {
        const steps=src.scripts[event.label];
        assert.equal(event.steps.length,steps.length);
        for(const [i,step] of steps.entries()) {
          for(const key of Object.keys(step)) assert.deepEqual(event.steps[i][key],step[key]);
        }
      }
      const doors=(await rows(room.parts.exits)).filter(e=>e.kind==='warp');
      assert.equal(doors.length,src.doors.length);
      for(const d of doors.filter(d=>d.dynamic)) assert.equal(d.toRoom,null);
    }
    for(const post of trainers.posts) {
      const {record}=await read('/guide/v1/trainers/'+post.id+'.json');
      assert.deepEqual(record.local,post.local);
      for(const [i,team] of post.teams.entries()) {
        assert.deepEqual(record.teams[i].members.map(({species,low,high})=>({species,low,high})),team.members);
      }
    }
    let checked=0;
    for(const entry of root.routes) {
      const route=await read(entry.url),cells=new Map(),seams=new Set(),sight=new Map();
      for(const section of route.rooms) {
        const room=await read(section.url);
        const grid=grids.get(room.id);
        grid.rows.forEach((row,y)=>{
          for(let x=0;x<grid.width;x++) cells.set((x+grid.origin[0])+','+(y+grid.origin[1]),parseInt(row.slice(x*4+2,x*4+4),16));
        });
        for(const e of await rows(room.parts.exits)) if(e.kind==='seam' && e.toMap===route.id)
          seams.add([e.x,e.y,e.toX,e.toY].join(','));
        for(const p of await rows(room.parts.npcs)) {
          cells.delete([p.x,p.y].join(','));
          if(p.trainer) sight.set((await read(p.trainer)).id,new Set(p.sight.map(xy=>xy.join(','))));
        }
      }
      function witness(path,avoid=null) {
        if(!path) return;
        const points=[path.turns[0]];
        for(const [tx,ty] of path.turns.slice(1)) {
          let [x,y]=points.at(-1);
          assert.ok(x===tx || y===ty);
          const dx=Math.sign(tx-x),dy=Math.sign(ty-y);
          const bit=dx===1?2:dx===-1?8:dy===1?4:1;
          while(x!==tx||y!==ty) {
            assert.ok((cells.get(x+','+y)&bit)||seams.has([x,y,x+dx,y+dy].join(',')));
            x+=dx;y+=dy;points.push([x,y]);
          }
        }
        assert.equal(points.length,path.steps+1);
        for(const xy of points) {
          const key=xy.join(',');
          assert.ok(cells.get(key)&16);
          for(const [id,set] of sight) if(avoid==='all'||avoid===id) assert.ok(!set.has(key));
        }
      }
      for(const pair of await rows(route.walking.paths)) {
        witness(pair.shortest);
        witness(pair.bypass==='shortest'?pair.shortest:pair.bypass,'all');
        for(const [id,proof] of Object.entries(pair.individual)) witness(proof,id);
        checked++;
      }
    }
    assert.equal(checked,root.coverage.crossings);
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
    const quests=await read(root.quests);
    const canoe=(await rows(quests.pages)).find(r=>r.key==='item-CANOE'&&r.action==='reward');
    assert.equal(canoe.script,'MnCanoeShopOwner');
    assert.equal(canoe.room,'MnStPaulAnglerHouse');
    const door=(await rows((await read('/guide/v1/rooms/MnStPaul.json')).parts.exits)).find(e=>e.toMap==='fairgrounds');
    assert.deepEqual([door.x,door.y,door.toX,door.toY],[28,1,92,69]);
  });
