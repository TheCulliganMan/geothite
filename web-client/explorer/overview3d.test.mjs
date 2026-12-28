import test from 'node:test';
import assert from 'node:assert/strict';
import {checkedOverview,overviewRow} from './overview3d.js';
const hash='a'.repeat(64), imageHash='b'.repeat(64);
const capture={source:'s',packSha256:'p',catalogSha256:'c',contentSha256:'d',hostedVersion:1,
 terrainDates:{green:{year:2026,month:7,day:1},snow:{year:2026,month:1,day:3}},hours:{day:12,night:22},tilePixels:16};
const source={map:'MnRoom',x:0,y:0,width:2,height:3};
const view={id:'room',width:2,height:3,sections:[source],day:{file:'classic-day.png'},night:{file:'classic-night.png'},
 'snow-day':{file:'classic-snow-day.png'},'snow-night':{file:'classic-snow-night.png'}};
const manifest={capture,maps:[view]};
function row(p,id='room'){
 const season=p.startsWith('snow-')?'snow':'green',hour=capture.hours[p.replace(/^snow-/,'')];
 const receipt={map:source.map,date:capture.terrainDates[season],hour,coreSize:[2,3],pixels:[32,48],sourceGrid:[4,6],origin:[0,0],
 projection:'native-orthographic-north-up',imageSha256:imageHash,
 binding:{source:capture.source,packSha256:capture.packSha256,executableSha256:hash}};
 return {file:`overview3d-${id}-${p}-${hash}.png`,sha256:hash,width:32,height:48,sections:[{...source,imageSha256:imageHash,receipt:structuredClone(receipt)}]};
}
function sidecar(){return {schema:1,renderer:'native-orthographic-north-up',executableSha256:hash,identity:structuredClone(capture),
 maps:{room:Object.fromEntries(['day','night','snow-day','snow-night'].map(p=>[p,row(p)]))}}}
test('complete exact receipts preserve every classic map coordinate and snow/light variants',()=>{
 const native=checkedOverview(sidecar(),manifest);
 assert.ok(native);
 assert.equal(overviewRow(view,'snow-night',native,'3d').file,`overview3d-room-snow-night-${hash}.png`);
 assert.equal(overviewRow(view,'snow-night',native,'2d').file,'classic-snow-night.png');
 assert.equal(overviewRow(view,'snow-night',null,'3d'),null,'never silently presents 2D as 3D');
});
test('stale, partial, foreign, wrong-season and misregistered surveys remain unavailable',()=>{
 for(const mutate of [
  s=>s.identity.packSha256='old',s=>delete s.maps.room.night,s=>s.maps.room.day.width++,
  s=>s.maps.room.day.sections=[{...source,x:1}],s=>s.maps.room.day.file='classic-day.png',
  s=>s.maps.room2=s.maps.room,s=>s.renderer='perspective',
  s=>delete s.maps.room.day.sections[0].receipt,
  s=>s.maps.room.day.sections[0].receipt.projection='perspective',
  s=>s.maps.room.day.sections[0].receipt.origin=[1,0],
  s=>s.maps.room.day.sections[0].receipt.sourceGrid=[2,3],
  s=>s.maps.room.day.sections[0].receipt.pixels=[31,48],
  s=>s.maps.room.day.sections[0].receipt.binding.executableSha256='c'.repeat(64),
  s=>s.maps.room.day.sections[0].receipt.binding.packSha256='old',
  s=>s.maps.room.day.sections[0].imageSha256='c'.repeat(64),
  s=>s.maps.room.day.sections[0].receipt.hour=22,
  s=>s.maps.room['snow-day'].sections[0].receipt.date=capture.terrainDates.green,
 ]){const s=sidecar();mutate(s);assert.equal(checkedOverview(s,manifest),null);}
});
test('reuse of a source/time requires one immutable native image; overlapping/duplicate sections fail',()=>{
 const m={capture,maps:[view,{...view,id:'second'}]},s=sidecar();
 s.maps.second=Object.fromEntries(['day','night','snow-day','snow-night'].map(p=>[p,row(p,'second')]));
 assert.ok(checkedOverview(s,m));
 s.maps.second.day.sections[0].imageSha256=s.maps.second.day.sections[0].receipt.imageSha256='c'.repeat(64);
 assert.equal(checkedOverview(s,m),null);
 const bad={capture,maps:[{...view,sections:[source,source]}]};
 assert.equal(checkedOverview(sidecar(),bad),null);
 assert.equal(checkedOverview(sidecar(),{capture,maps:[view,view]}),null);
 assert.equal(checkedOverview(sidecar(),null),null);
});
