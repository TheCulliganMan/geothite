// Focused production gate fixture. Does not launch a game or use a user save.
import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtemp, writeFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {verifyWorldGuide,verifyWorldViewExtent} from './stage-northstar-client.mjs';
import {entranceFixture,hiddenActorLayers} from './agent-guide-fixture.mjs';

test('world guide requires all rendered rooms and verified release identity', async t => {
  const root=await mkdtemp(join(tmpdir(),'guide-check-'));
  t.after(()=>rm(root,{recursive:true,force:true}));
  const sha=x=>createHash('sha256').update(x).digest('hex');
  const source='a'.repeat(40);
  const plan={hosted:sha('pack'),content:sha('content'),version:2026122202,edition:'minnesota-fixture'};
  const identity={schema:1,source,packSha256:plan.hosted,contentSha256:plan.content,edition:plan.edition,version:plan.version};
  const write=async(name,body)=>writeFile(join(root,name),typeof body==='string'?body:JSON.stringify(body));
  for(const file of ['winona-day.png','winona-night.png','room-mnwinonahouse-day.png','room-mnwinonahouse-night.png','trainer-portraits.png','trainer-teams.png']) await write(file,file);
  const view=(id,map,exits)=>({id,sections:[{map}],exits,day:{file:id+'-day.png',sha256:sha(id+'-day.png')},night:{file:id+'-night.png',sha256:sha(id+'-night.png')}});
  const manifest={capture:{source,packSha256:plan.hosted,contentSha256:plan.content,hostedEdition:plan.edition,hostedVersion:plan.version},
    maps:[view('winona','MnWinona',[{to:'room-mnwinonahouse'}]),view('room-mnwinonahouse','MnWinonaHouse',[{to:'winona'}])]};
  const room=(id,view)=>({id,view,objects:[{}],dialogue:{greeting:'Hi'},scripts:{},triggers:[],doors:[]});
  const audit={...identity,maps:[room('MnWinona','winona'),room('MnWinonaHouse','room-mnwinonahouse')],coverage:{mapSections:2,objects:2,dialogueLabels:2,scripts:0,storySteps:0,triggers:0,doors:0}};
  for (let route=1; route<=20; ++route) {
    const id='route-'+route, map='MnR'+route;
    manifest.maps.push({...view(id,map,[]),route});
    audit.maps.push(room(map,id));
    for (const name of ['mapSections','objects','dialogueLabels']) audit.coverage[name]++;
    for (const file of [id+'-day.png',id+'-night.png']) await write(file,file);
  }
  audit.maps[2].objects=[{script:'Brook',kind:'OBJECTTYPE_TRAINER',x:40,y:25}];
  for(const room of audit.maps) room.objects[0].id=room.id+':object:1';
  hiddenActorLayers(manifest.maps,audit.maps);
  manifest.capture.trainerMotion=entranceFixture(['youngster']);
  await write('trainer-entrance.png','trainer-entrance.png');
  for (const time of ['day','night']) await write('atlas-'+time+'.png','atlas-'+time+'.png');
  await write('review-input.json',{atlas:{day:sha('atlas-day.png'),night:sha('atlas-night.png')}});
  const trainers={...identity,portraitSha256:sha('trainer-portraits.png'),teamSha256:sha('trainer-teams.png'),
    portraits:['youngster'],dex:{NIBBIN:{}},posts:[
      {id:'brook',object:'Brook',portrait:'youngster',section:'MnR1',view:'route-1',x:40,y:25,
       teams:[{members:[{species:'NIBBIN',low:2,high:2}]}]}]};
  await write('trainers.json',trainers);
  await write('world-audit.json',audit);
  await write('manifest.json',{...manifest,maps:manifest.maps.slice(0,-1)});
  await assert.rejects(verifyWorldGuide(root,plan,source),/Missing numbered route 20/);
  await write('manifest.json',manifest);
  await write('trainers.json',{...trainers,posts:[{...trainers.posts[0],x:3}]});
  await assert.rejects(verifyWorldGuide(root,plan,source),/Unmatched world trainer/);
  await write('trainers.json',trainers);
  assert.equal((await verifyWorldGuide(root,plan,source)).length,52);
  // A perfectly matching hash is not proof that map and image have the same
  // geometry. Reject a newly signed/hashed but stale-size terrain asset.
  const header=Buffer.alloc(26);
  Buffer.from('89504e470d0a1a0a','hex').copy(header);
  header.writeUInt32BE(13,8);header.write('IHDR',12);
  header.writeUInt32BE(32,16);header.writeUInt32BE(32,20);
  const original=manifest.maps[0];
  const altered={...original,width:3,height:2,day:{...original.day,sha256:sha(header)}};
  await writeFile(join(root,original.day.file),header);
  await write('manifest.json',{...manifest,capture:{...manifest.capture,tilePixels:16},maps:[altered,...manifest.maps.slice(1)]});
  await assert.rejects(verifyWorldGuide(root,plan,source),/image dimensions mismatch/);
  await write(original.day.file,original.day.file);
  await write('manifest.json',manifest);
  // Complete section metadata on an otherwise lightweight fixture: PNG, view,
  // and section sizes all agree, but a shifted origin can hide the final tile.
  header.writeUInt32BE(48,16);
  const hash=sha(header);
  const exact={...original,width:3,height:2,sections:[{map:'MnWinona',x:0,y:0,width:3,height:2}],
    day:{...original.day,sha256:hash},night:{...original.night,sha256:hash}};
  await writeFile(join(root,original.day.file),header);
  await writeFile(join(root,original.night.file),header);
  const withView=async view=>write('manifest.json',{...manifest,capture:{...manifest.capture,tilePixels:16},maps:[view,...manifest.maps.slice(1)]});
  await withView(exact);
  assert.equal((await verifyWorldGuide(root,plan,source)).length,52);
  await withView({...exact,sections:[{...exact.sections[0],x:1}]});
  await assert.rejects(verifyWorldGuide(root,plan,source),/section outside view/);
  await withView({...exact,sections:[{...exact.sections[0],width:2}]});
  await assert.rejects(verifyWorldGuide(root,plan,source),/section extent mismatch/);
  await write(original.day.file,original.day.file);
  await write(original.night.file,original.night.file);
  await write('manifest.json',manifest);
  const layer=manifest.maps[2].actors.day;
  layer.sources['MnR1:object:1'].local[0]=45;
  await write('manifest.json',manifest);
  await assert.rejects(verifyWorldGuide(root,plan,source),/Native actor source mismatch/);
  layer.sources['MnR1:object:1'].local[0]=40;
  layer.excluded={unknown:'runtime-hidden'};
  await write('manifest.json',manifest);
  await assert.rejects(verifyWorldGuide(root,plan,source),/Invalid native actor layer/);
  hiddenActorLayers(manifest.maps,audit.maps);
  await write('manifest.json',manifest);
  await assert.rejects(verifyWorldGuide(root,plan,'b'.repeat(40)),/source and pack/);
  await write('world-audit.json',{...audit,maps:audit.maps.slice(0,1)});
  await assert.rejects(verifyWorldGuide(root,plan,source),/Incomplete/);
  await write('world-audit.json',audit);
  await write('manifest.json',{...manifest,maps:[{...manifest.maps[0],day:{file:'../secret.png',sha256:sha('secret')}},manifest.maps[1]]});
  await assert.rejects(verifyWorldGuide(root,plan,source),/Unexpected world image name/);
  await write('manifest.json',manifest);
  await write('room-mnwinonahouse-night.png','wrong');
  await assert.rejects(verifyWorldGuide(root,plan,source),/hash mismatch/);
});

test('native composite extent allows staggered transparent space but no clipping, overlap, or padding',()=>{
  const parts=[{map:'north',x:0,y:0,width:3,height:2},{map:'south',x:2,y:2,width:2,height:3}];
  const view={id:'staggered-route',width:4,height:5,sections:parts};
  assert.doesNotThrow(()=>verifyWorldViewExtent(view));
  assert.throws(()=>verifyWorldViewExtent({...view,sections:[parts[0],{...parts[1],y:1}]}),/Overlapping world sections/);
  assert.throws(()=>verifyWorldViewExtent({...view,sections:[parts[0],{...parts[1],x:3}]}),/section outside view/);
  assert.throws(()=>verifyWorldViewExtent({...view,width:5}),/section extent mismatch/);
  assert.throws(()=>verifyWorldViewExtent({...view,sections:[]}),/Invalid world view extent/);
  assert.throws(()=>verifyWorldViewExtent({...view,sections:[{...parts[0],x:0.5},parts[1]]}),/section outside view/);
});
