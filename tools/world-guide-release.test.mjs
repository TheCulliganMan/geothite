// Focused production gate fixture. Does not launch a game or use a user save.
import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtemp, writeFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {verifyWorldGuide} from './stage-northstar-client.mjs';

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
  await write('manifest.json',manifest);
  await write('trainers.json',{...identity,portraitSha256:sha('trainer-portraits.png'),teamSha256:sha('trainer-teams.png')});
  await write('world-audit.json',audit);
  assert.equal((await verifyWorldGuide(root,plan,source)).length,9);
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
