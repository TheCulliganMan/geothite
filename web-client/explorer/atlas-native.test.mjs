import test from 'node:test';
import assert from 'node:assert/strict';
import {createAtlasRequests} from './atlas.js';
const fixture=()=>{
 const q=createAtlasRequests(2),calls=[],done=new Map();
 const add=key=>q.add(key,finish=>{calls.push('start:'+key);done.set(key,finish);},()=>calls.push('cancel:'+key));
 return {q,calls,done,add};
};
test('native Atlas loads visible sections with bounded concurrency and no duplicate requests',()=>{
 const f=fixture();
 for(const k of ['A','B','C','D','C'])f.add(k);
 assert.deepEqual(f.calls,['start:A','start:B']);
 f.done.get('A')();
 assert.deepEqual(f.calls,['start:A','start:B','start:C']);
 f.done.get('B')();
 assert.deepEqual(f.calls,['start:A','start:B','start:C','start:D']);
});
test('panning cancels off-screen active and queued requests before new work, including late callbacks',()=>{
 const f=fixture();
 for(const k of ['A','B','C','D'])f.add(k);
 const late=f.done.get('A');
 f.q.retain(new Set(['B','D']));
 assert.deepEqual(f.calls,['start:A','start:B','cancel:C','cancel:A','start:D']);
 late();
 assert.equal(f.calls.at(-1),'start:D');
 f.q.dispose();
 assert.deepEqual(f.calls.slice(-2),['cancel:B','cancel:D']);
 f.done.get('B')();f.add('E');
 assert.equal(f.calls.at(-1),'cancel:D');
});
import {JSDOM} from 'jsdom';
import {displayAtlas} from './atlas.js';

test('native world Atlas visibly requests only the exact season/time native file even at overview zoom',()=>{
 const dom=new JSDOM('<div id="atlas"></div><div id="areas"></div><input id="area-search"><details id="audit-areas"></details><select id="area-kind"></select>',{url:'https://guide.test/explorer/index.html'});
 const old={document:globalThis.document,location:globalThis.location,Image:globalThis.Image};
 globalThis.document=dom.window.document;globalThis.location=dom.window.location;globalThis.Image=dom.window.Image;
 dom.window.HTMLCanvasElement.prototype.getContext=()=>({measureText:s=>({width:s.length*7})});
 const view={id:'lake',name:'Lake',width:2,height:3,day:{file:'classic-day.png'},night:{file:'classic-night.png'},'snow-night':{file:'classic-snow-night.png'}};
 const data={tilePixels:16,addressed:false,sheet:{width:32,height:48,slots:{lake:[0,0,32,48]},day:'sheet'},panels:[{id:'lake',x:0,y:0,width:2,height:3,town:true}],links:[]};
 const native={lake:{'snow-night':{file:'native-snow-night.png'}}};
 let paint;
 try {
  paint=displayAtlas(data,[view],'night','snow',()=>{},native);
  paint(1,1,1,100,100,true);
  const a=document.querySelector('.atlas-cell'),img=a.querySelector('img');
  assert.ok(a.classList.contains('native-atlas-cell'));
  assert.equal(a.style.backgroundImage,'','no 2D sheet fallback while native loads');
  assert.match(img.src,/native-snow-night\.png$/);
  assert.equal(img.hidden,true);
  Object.defineProperties(img,{currentSrc:{value:img.src,configurable:true},complete:{value:true,configurable:true},
   naturalWidth:{value:32,configurable:true},naturalHeight:{value:48,configurable:true}});
  img.onload();
  assert.equal(img.hidden,false);assert.equal(a.dataset.terrain,'ready');
  paint.dispose();document.getElementById('atlas').replaceChildren();
  paint=displayAtlas(data,[view],'night','snow',()=>{},{lake:{}});
  paint(1,1,1,100,100,true);
  assert.equal(document.querySelector('.atlas-cell').dataset.terrain,'failed');
  assert.equal(document.querySelector('.atlas-cell').style.backgroundImage,'');
  assert.equal(document.querySelector('.atlas-cell img').hasAttribute('src'),false);
  paint.dispose();document.getElementById('atlas').replaceChildren();
  paint=displayAtlas(data,[view],'night','snow',()=>{});
  paint(1,1,1,100,100,true);
  assert.match(document.querySelector('.atlas-cell').style.backgroundImage,/atlas-night\.png/);
  assert.equal(document.querySelector('.atlas-cell img'),null);
 } finally {
  paint?.dispose();dom.window.close();
  for(const [k,value] of Object.entries(old)) if(value===undefined)delete globalThis[k];else globalThis[k]=value;
 }
});
