import test from 'node:test';
import assert from 'node:assert/strict';
import {checkedOverview} from './overview3d.js';
const hash='a'.repeat(64);
const capture={source:'s',packSha256:'p',catalogSha256:'c',contentSha256:'d',hostedVersion:1,terrainDates:{green:{year:2026,month:7,day:1}},hours:{day:12,night:22},tilePixels:16};
const source={map:'MnRoom',x:0,y:0,width:2,height:3};
const view={id:'room',width:2,height:3,sections:[source],day:{file:'classic-day.png'},night:{file:'classic-night.png'}};
const manifest={capture,maps:[view]};
const row=p=>({file:`overview3d-room-${p}-${hash}.png`,sha256:hash,width:32,height:48,sections:[source]});
function sidecar(){return {schema:1,renderer:'native-orthographic-north-up',executableSha256:hash,identity:structuredClone(capture),maps:{room:{day:row('day'),night:row('night')}}}}
test('complete, matching overhead assets preserve every classic map coordinate',()=>{
 assert.ok(checkedOverview(sidecar(),manifest));
});
test('stale, partial, foreign and misregistered surveys remain unavailable',()=>{
 for(const mutate of [
  s=>s.identity.packSha256='old',s=>delete s.maps.room.night,s=>s.maps.room.day.width++,
  s=>s.maps.room.day.sections=[{...source,x:1}],s=>s.maps.room.day.file='classic-day.png',
  s=>s.maps.room2=s.maps.room,s=>s.renderer='perspective'
 ]){const s=sidecar();mutate(s);assert.equal(checkedOverview(s,manifest),null);}
});
