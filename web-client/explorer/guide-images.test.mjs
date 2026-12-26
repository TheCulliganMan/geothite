import assert from 'node:assert/strict';
import test from 'node:test';
import {createGuideImageLoader,mapPreviewPeriod} from './guide.js';

const base = 'https://guide.test/explorer/index.html';
function fixture() {
  let src = '', next = 0;
  const timers = new Map(), events = [];
  const img = {currentSrc:'', complete:false, naturalWidth:0, naturalHeight:0,
    get src(){return src;},set src(value){src = new URL(value,base).href; this.complete=false; this.naturalWidth=0; this.naturalHeight=0; events.push(['request',src]);},
    finish(width=1024,height=768,actual=src) {this.currentSrc=actual;this.complete=true; this.naturalWidth=width;this.naturalHeight=height;this.onload?.();},
    error(){this.currentSrc='';this.complete=true;this.naturalWidth=this.naturalHeight=0;this.onerror?.();},
  };
  const loader = createGuideImageLoader(img, {base,wait:1,now:()=>123,
    setTimer:fn=>{timers.set(++next,fn);return next;},clearTimer:id=>timers.delete(id),});
  const show=(file='brainerd-day.png?v=1',label='map',extra={})=>loader.show({file,width:1024,height:768,
    onLoading:()=>events.push(['load',label]),onRetry:()=>events.push(['retry',label]),
    onReady:()=>events.push(['ready',label]),onFailure:reason=>events.push(['failed',label,reason]),...extra});
  return {img,loader,show,events,timers,expire(){const fn=[...timers.values()][0];assert.ok(fn);fn();}};
}
test('mismatched cached terrain is never shown and retries exactly once with a fresh URL',()=>{
  const f=fixture();f.show();f.img.finish(640,640);
  assert.equal(f.events.filter(e=>e[0]==='ready').length,0);
  assert.match(f.img.src,/brainerd-day\.png\?v=1&guideRetry=123-1$/);
  f.img.finish();assert.equal(f.events.at(-1)[0],'ready');assert.equal(f.timers.size,0);
  // Repainting the same validated retry image on audit hydration is immediate.
  f.show();assert.equal(f.events.at(-1)[0],'ready');
  assert.equal(f.events.filter(e=>e[0]==='request').length,2);
});
test('network errors and silent loads receive a single bounded retry; failure can be retried manually',()=>{
  const f=fixture();f.show();f.img.error();assert.match(f.img.src,/guideRetry=/);
  f.expire();assert.deepEqual(f.events.at(-1),['failed','map','timeout']);assert.equal(f.timers.size,0);
  f.show('brainerd-day.png?v=1','manual',{force:true});assert.match(f.img.src,/guideRetry=123-2$/);
  f.img.finish();assert.deepEqual(f.events.at(-1),['ready','manual']);
});
test('late events and timers cannot replace newer maps or an atlas',()=>{
  const f=fixture();f.show('brainerd-day.png','a');const old=f.img.onload;const expiry=[...f.timers.values()][0];
  f.show('mankato-night.png','b');const b=f.img.src;old();expiry();f.img.finish(640,640,new URL('brainerd-day.png',base).href);
  assert.equal(f.events.filter(e=>e[0]==='failed'||e[0]==='retry'||e[0]==='ready').length,0);
  f.img.finish(1024,768,b);assert.deepEqual(f.events.at(-1),['ready','b']);
  f.show('brainerd-day.png','a');const after=f.img.onload;f.loader.cancel();after();
  assert.equal(f.events.at(-1)[0],'request');assert.equal(f.timers.size,0);
});
test('reopening a pending view updates its callbacks without another request or retry loop',()=>{
  const f=fixture();f.show();f.img.error();const url=f.img.src;
  f.show(undefined,'audit');assert.equal(f.img.src,url);assert.equal(f.events.filter(e=>e[0]==='request').length,2);
  f.img.finish();assert.deepEqual(f.events.at(-1),['ready','audit']);
});

test('map and world atlas use the same seasonal and permanently winter artwork',()=>{
  const lake={day:{file:'summer.png'},night:{file:'summer-night.png'},'snow-day':{file:'winter.png'},'snow-night':{file:'winter-night.png'}};
  assert.equal(mapPreviewPeriod(lake,'day','snow'),'snow-day');
  assert.equal(mapPreviewPeriod(lake,'night','snow'),'snow-night');
  assert.equal(mapPreviewPeriod(lake,'night','green'),'night');
  assert.equal(mapPreviewPeriod({...lake,permanentWinter:true},'day','green'),'snow-day');
  assert.equal(mapPreviewPeriod({day:lake.day},'day','snow'),'day');
});
