import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { mountRendererViews, mountViewNavigation, preferredRendererView } from './view-navigation.js';
import { mountViewToggle } from './view-toggle.js';
const markup='<nav id="view-navigation"><a href="/?view=2d" data-view="2d">2D</a><a href="/?view=3d" data-view="3d">3D</a><a href="/?view=tui" data-view="tui">TUI</a></nav>';
for (const dual of [false, true]) test(`public player keeps the slot and records only applied views (dual: ${dual})`, t => {
  const initial = dual ? '3d' : '2d';
  const dom = new JSDOM('<html data-northstar-release><body>' + markup +
    '<button id="view-toggle"></button><button id="reset-camera" hidden></button><canvas tabindex="0"></canvas>', {
    url: 'https://game.test/player.html?multiplayer=on&view=' + initial,
  });
  const { window } = dom;
  t.after(() => window.close());
  const { document, localStorage: storage } = window;
  const canvas = document.querySelector('canvas');
  const button = document.querySelector('#view-toggle');
  const calls = [];
  const wasm = {
    crystal_voxel_view_allowed: () => dual, crystal_voxel_view_default: () => dual,
    crystal_configure_text_view() {}, crystal_set_voxel_camera() {},
    crystal_set_voxel_view: enabled => calls.push(enabled),
  };
  const controls = dual ? mountViewToggle(wasm, { button, canvas, storage, startIn3D: true }) : null;
  let loads = 0;
  const views = mountRendererViews(wasm, controls, {
    document, window, canvas, startIn3D: dual, explicitView: dual,
    load3D: dual ? null : () => { loads++; },
  });
  const saved = () => storage.getItem('crystal.display.mode.northstar.explicit');
  const current = () => document.querySelector('[aria-current]').dataset.view;
  assert.equal(saved(), dual ? '3d' : null);
  assert.equal(current(), initial);
  assert.equal(button.hidden, false);
  document.querySelector('[data-view="' + (dual ? '2d' : '3d') + '"]').click();
  assert.equal(current(), '2d');
  assert.equal(saved(), dual ? '2d' : null);
  assert.equal(window.location.search, '?multiplayer=on&view=2d');
  assert.equal(document.querySelector('#reset-camera').hidden, true);
  canvas.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'F3', bubbles: true }));
  assert.equal(current(), initial);
  assert.equal(saved(), dual ? '3d' : null);
  assert.equal(window.location.search, '?multiplayer=on&view=' + initial);
  assert.equal(document.querySelector('#reset-camera').hidden, !dual);
  assert.equal(views.setMode('tui'), false);
  assert.equal(loads, dual ? 0 : 2);
  assert.deepEqual(calls, dual ? [true, false, true] : []);
});
test('a minimal client ignores unsupported 3D URLs and display preferences',()=>{
 const storage={getItem:()=> '3d'};
 assert.equal(preferredRendererView({search:'?view=3d',pathname:'/'},storage,true,false),'2d');
 assert.equal(preferredRendererView({search:'',pathname:'/'},storage,true,false),'2d');
 assert.equal(preferredRendererView({search:'?view=tui',pathname:'/'},storage,true,false),'tui');
 assert.equal(preferredRendererView({search:'?view=3d',pathname:'/'},storage,true),'3d');
});

test('a minimal client hides 3D navigation and rejects clicks after loading-time rebinding',()=>{
 const dom=new JSDOM(markup,{url:'https://game.test/'});
 const {document,location,history}=dom.window;let mode='3d';
 const settings={document,location,history,currentMode:()=>mode,setMode:value=>{mode=value;}};
 mountViewNavigation(settings);
 mountViewNavigation({...settings,allow3D:false});
 const link=document.querySelector('[data-view="3d"]');
 assert.equal(link.hidden,true);
 assert.equal(document.querySelector('[aria-current]'),null);
 mode='2d';
 link.click();assert.equal(mode,'2d');assert.equal(location.search,'');
 link.dispatchEvent(new dom.window.MouseEvent('click',{bubbles:true,cancelable:true,ctrlKey:true}));
 assert.equal(mode,'2d');
 document.querySelector('[data-view="tui"]').click();assert.equal(mode,'tui');
 dom.window.close();
});

test('Minnesota starts in 3D without recording a preference until the player chooses',()=>{
 const dom=new JSDOM(markup.replace('</nav>','<button id="tui-style-toggle"></button></nav>')+
  '<canvas></canvas><button id="view-toggle"></button><details data-voxel-controls></details>'+
  '<div id="tui-surface"><pre id="tui-screen"></pre><canvas id="tui-canvas"></canvas></div>',
  {url:'https://game.test/?multiplayer=off'});
 const {window}=dom;const {document,localStorage:storage}=window;
 window.matchMedia=()=>({matches:false});
 storage.setItem('crystal.display.mode','2d');storage.setItem('crystal.display.voxel','false');
 const enabled=[];
 const wasm={crystal_voxel_view_allowed:()=>true,crystal_voxel_view_default:()=>true,
  crystal_configure_text_view:()=>{},crystal_set_voxel_view:value=>enabled.push(value),crystal_set_voxel_camera:()=>{}};
 const canvas=document.querySelector('canvas'),button=document.querySelector('#view-toggle');
 const controls=mountViewToggle(wasm,{button,canvas,storage});
 mountRendererViews(wasm,controls,{document,window,canvas});
 assert.deepEqual(enabled,[true]);
 assert.equal(document.body.dataset.view,'3d');
 assert.equal(storage.getItem('crystal.display.mode.northstar.explicit'),null);
 assert.equal(document.querySelector('[data-view="3d"]').hidden,false);
 assert.equal(document.querySelector('[data-voxel-controls]').hidden,false);
 const savedView=()=>preferredRendererView({search:'',pathname:'/'},storage,false,true,true);
 assert.equal(savedView(),'3d');
 document.querySelector('[data-view="2d"]').click();
 assert.equal(savedView(),'2d');assert.equal(enabled.at(-1),false);
 button.click();assert.equal(savedView(),'3d');assert.equal(enabled.at(-1),true);
 assert.equal(storage.getItem('crystal.display.mode'),'2d');
 assert.equal(storage.getItem('crystal.display.voxel'),'false');
 assert.equal(preferredRendererView({search:'',pathname:'/tui/'},storage,false,true,true),'tui');
 assert.equal(preferredRendererView({search:'?view=2d',pathname:'/'},storage,false,true,true),'2d');
 dom.window.close();
});

test('Northstar restores only chosen views and respects direct links',()=>{
 const dom=new JSDOM(markup,{url:'https://game.test/'});
 const storage=dom.window.localStorage;
 const view=search=>preferredRendererView({search,pathname:'/'},storage,false,true,true);
 assert.equal(view(''),'3d');
 storage.setItem('crystal.display.mode.northstar','2d');
 assert.equal(view(''),'2d');
 assert.equal(view('?view=3d'),'3d');
 storage.setItem('crystal.display.mode.northstar','tui');
 assert.equal(view(''),'tui');
 storage.setItem('crystal.display.mode.northstar.explicit','3d');
 assert.equal(view(''),'3d');
 assert.equal(view('?view=2d'),'2d');
 assert.equal(view('?view=tui'),'tui');
 storage.setItem('crystal.display.mode.northstar.explicit','2d');
 assert.equal(view(''),'2d');
 assert.equal(view('?view=3d'),'3d');
 dom.window.close();
});

for (const compiled3D of [true,false]) test(`unavailable 3D stays disabled through preview and API requests (voxel build: ${compiled3D})`,()=>{
 const dom=new JSDOM(markup.replace('</nav>','<button id="tui-style-toggle"></button></nav>')+
  '<canvas></canvas><button id="view-toggle"></button><details data-voxel-controls></details>'+
  '<div id="tui-surface"><pre id="tui-screen"></pre><canvas id="tui-canvas"></canvas></div>',
  {url:'https://game.test/?view=3d&multiplayer=off'});
 const {window}=dom;const {document,localStorage:storage}=window;
 window.matchMedia=()=>({matches:false});
 storage.setItem('crystal.display.mode','3d');storage.setItem('crystal.display.voxel','true');
 const enabled=[];
 const wasm={crystal_voxel_view_allowed:()=>false,crystal_configure_text_view:()=>{},
  ...(compiled3D?{crystal_set_voxel_view:value=>enabled.push(value),crystal_set_voxel_camera:()=>{}}:{})};
 const canvas=document.querySelector('canvas'),button=document.querySelector('#view-toggle');
 const controls=mountViewToggle(wasm,{button,canvas,storage,startIn3D:true});
 const renderer=mountRendererViews(wasm,controls,{document,window,canvas,startIn3D:true});
 renderer.setMode('3d');controls.setEnabled(true);button.click();
 assert.equal(enabled.every(value=>value===false),true);
 assert.equal(button.hidden,true);assert.equal(button.disabled,true);
 assert.equal(document.querySelector('[data-view="3d"]').hidden,true);
 assert.equal(document.querySelector('[data-voxel-controls]').hidden,true);
 assert.equal(document.body.dataset.view,'2d');
 assert.equal(storage.getItem('crystal.display.mode'),'2d');
 assert.equal(new URL(window.location.href).searchParams.get('view'),'2d');
 assert.equal(new URL(window.location.href).searchParams.get('multiplayer'),'off');
 dom.window.close();
});
test('all three choices swap the current renderer without navigating or replacing the session',()=>{
 const dom=new JSDOM(markup,{url:'https://game.test/?multiplayer=off'});
 const {document,location,history}=dom.window;
 let mode='2d';const swaps=[];
 mountViewNavigation({document,location,history,currentMode:()=>mode,setMode:value=>{mode=value;swaps.push(value);}});
 for(const value of ['3d','tui','2d']){
  const event=new dom.window.MouseEvent('click',{bubbles:true,cancelable:true});
  assert.equal(document.querySelector(`[data-view="${value}"]`).dispatchEvent(event),false);
  assert.equal(location.pathname,'/');
  assert.equal(new URL(location.href).searchParams.get('multiplayer'),'off');
  assert.equal(new URL(location.href).searchParams.get('view'),value);
  assert.equal(document.querySelector('[aria-current]').dataset.view,value);
 }
 assert.deepEqual(swaps,['3d','tui','2d']);dom.window.close();
});
test('direct TUI routes stay in place when swapping and modified clicks retain normal link behavior',()=>{
 for(const route of ['/tui','/tui/']){
  const dom=new JSDOM(markup,{url:'https://game.test'+route});
  const {document,location,history}=dom.window;let mode='tui';
  mountViewNavigation({document,location,history,currentMode:()=>mode,setMode:value=>{mode=value;}});
  assert.equal(document.querySelector('[aria-current]').dataset.view,'tui');
  const link=document.querySelector('[data-view="2d"]');
  const event=new dom.window.MouseEvent('click',{bubbles:true,cancelable:true,ctrlKey:true});
  link.dispatchEvent(event);assert.equal(event.defaultPrevented,false);assert.equal(mode,'tui');
  link.dispatchEvent(new dom.window.MouseEvent('click',{bubbles:true,cancelable:true}));
  assert.equal(location.pathname,route);assert.equal(mode,'2d');dom.window.close();
 }
});

test('loading-time selection rebinds to the live renderer without duplicate clicks',()=>{
 const dom=new JSDOM(markup,{url:'https://game.test/'});
 const {document,location,history}=dom.window;let mode='2d',pending=0,live=0;
 mountViewNavigation({document,location,history,currentMode:()=>mode,setMode:value=>{mode=value;pending++;}});
 document.querySelector('[data-view="tui"]').click();
 assert.equal(pending,1);assert.equal(mode,'tui');
 mountViewNavigation({document,location,history,currentMode:()=>mode,setMode:value=>{mode=value;live++;}});
 document.querySelector('[data-view="3d"]').click();
 assert.equal(pending,1);assert.equal(live,1);assert.equal(mode,'3d');
 dom.window.close();
});
