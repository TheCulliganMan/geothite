import test from 'node:test';
import assert from 'node:assert/strict';
import {habitatAt,habitatSamples,habitatRegions} from './habitats.js';
import {habitatLink,speciesSites} from './dex-habitats.js';

test('habitat clicks resolve exact local grid, not the visual section or a whole route',()=>{
  const grass={label:'Grass',methods:[{method:'Grass'}]};
  const water={label:'Water',methods:[{method:'Surf'},{method:'Old Rod'}]};
  const index={rooms:{A:{width:3,height:2,rows:['000101','000000'],groups:[{label:'None',methods:[]},grass]},
    B:{width:2,height:2,rows:['0001','0101'],groups:[{label:'None',methods:[]},water]}}};
  const map={sections:[{map:'A',x:0,y:1,width:3,height:2},{map:'B',x:4,y:0,width:2,height:2}]};
  assert.equal(habitatAt(index,map,1,1).group,grass);
  assert.equal(habitatAt(index,map,0,2).group.methods.length,0);
  assert.equal(habitatAt(index,map,5,0).group,water);
  assert.equal(habitatAt(index,map,5,0).localX,1);
  assert.equal(habitatAt(index,map,3,1),null);
  assert.equal(habitatAt(index,map,1.5,1),null);
  assert.deepEqual(habitatSamples(index,map),[{x:1,y:1,label:'Grass'},{x:5,y:0,label:'Water'}]);
});

test('frozen surface does not expose summer Surf encounters, holes expose only rods',()=>{
  const ice={label:'Ice fishing hole',methods:[{method:'Old Rod'}]};
  const water={label:'Water',methods:[{method:'Surf'},{method:'Old Rod'}]};
  const index={rooms:{LAKE:{width:2,height:2,rows:['0101','0101'],snowRows:['0000','0200'],groups:[{label:'None',methods:[]},water,ice]}}};
  const map={sections:[{map:'LAKE',x:0,y:0,width:2,height:2}]};
  assert.equal(habitatAt(index,map,0,0,'green').group,water);
  assert.equal(habitatAt(index,map,0,0,'snow').group.methods.length,0);
  assert.equal(habitatAt(index,map,0,1,'snow').group,ice);
  assert.deepEqual(habitatSamples(index,map,'snow'),[{x:0,y:1,label:'Ice fishing hole'}]);
});

test('exact species, method, time, story, climate filters select only native cells',()=>{
  const entry=(species)=>({species,name:species,weight:30});
  const m=(method,time,weather,story,species)=>({method,time,weather,story,entries:[entry(species)]});
  const index={rooms:{LAKE:{width:3,height:2,rows:['010102','000203'],
    snowRows:['000002','040203'],groups:[
    {label:'None',methods:[]},
    {label:'Lake',methods:[m('Surf','day','green','All journeys','A'),m('Old Rod','night','green','All journeys','B')]},
    {label:'Grass',methods:[m('Grass','day',null,'All journeys','C')]},
    {label:'Local',methods:[m('Local habitat','day',null,'After the League','D')]},
    {label:'Hole',methods:[m('Good Rod','day','snow','All journeys','A')]}
  ]}}};
  const map={sections:[{map:'LAKE',x:6,y:8,width:3,height:2}]};
  assert.deepEqual(habitatRegions(index,map,{species:'A',method:'Surf'}).flatMap(r=>r.cells),[{x:6,y:8},{x:7,y:8}]);
  assert.equal(habitatRegions(index,map,{species:'A',weather:'snow',method:'Surf'}).length,0);
  assert.deepEqual(habitatRegions(index,map,{species:'A',weather:'snow'}).flatMap(r=>r.cells),[{x:6,y:9}]);
  assert.equal(habitatRegions(index,map,{species:'B',time:'day'}).length,0);
  assert.equal(habitatRegions(index,map,{species:'B',time:'night'})[0].cells.length,2);
  assert.equal(habitatRegions(index,map,{species:'D',story:'Birchit chosen'}).length,0);
  assert.equal(habitatRegions(index,map,{species:'D'})[0].cells.length,1);
  assert.equal(habitatRegions(index,{sections:[{...map.sections[0],width:2}]}).length,0);
});
import {readFile} from 'node:fs/promises';
import {JSDOM} from 'jsdom';
import {createHabitats,encounterOdds} from './habitats.js';

async function withInspector(index,capture,run,callbacks={}) {
  const css=await readFile(new URL('./explorer.css',import.meta.url),'utf8');
  const dom=new JSDOM(`<!doctype html><style>${css}</style>
    <div id="stage"><div id="pins"><button class="pin">Door</button></div>
    <div id="targets"><button class="pin actor">Trainer</button></div>
    <canvas id="habitat-overlay" hidden></canvas><button id="habit-toggle"></button>
    <div id="habit-marker" hidden></div></div>
    <aside><section id="habit-detail" tabindex="-1" hidden></section><button id="habit-browse"></button></aside>`);
  const old={document:globalThis.document,Option:globalThis.Option,fetch:globalThis.fetch};
  globalThis.document=dom.window.document;
  globalThis.Option=dom.window.Option;
  globalThis.fetch=async()=>({ok:true,json:async()=>index});
  dom.window.HTMLCanvasElement.prototype.getContext=()=>({clearRect(){},fillRect(){}});
  const inspector=createHabitats(capture,()=>{},()=>inspector.clear(),callbacks.browse,callbacks.changed);
  try { await run(inspector,dom.window); }
  finally {
    dom.window.close();
    Object.assign(globalThis,old);
  }
}

const fixtureCapture={source:'a',packSha256:'b',contentSha256:'c',catalogSha256:'d',hostedEdition:'e',hostedVersion:1};
const fixtureIndex={schema:1,source:'a',packSha256:'b',contentSha256:'c',catalogSha256:'d',edition:'e',version:1,rooms:{
  LAKE:{width:2,height:1,rows:['0101'],snowRows:['0200'],groups:[
    {label:'None',methods:[]},
    {label:'Water',methods:[{method:'Surf',story:'All journeys',weather:'green',time:'day',chance:128,chanceOutOf:256,weightOutOf:256,entries:[{species:'A',name:'A',low:5,high:6,weight:256}]}]},
    {label:'Ice fishing hole',methods:[{method:'Old Rod',story:'All journeys',weather:'snow',time:'day',chance:128,chanceOutOf:256,weightOutOf:256,entries:[{species:'A',name:'A',low:5,high:5,weight:218}]}]},
  ]}
}};
const fixtureMap={id:'lake',width:2,height:1,sections:[{map:'LAKE',x:0,y:0,width:2,height:1}]};

test('species links round-trip a local grass patch, clock, season and starter through the inspector',async()=>{
  const index=structuredClone(fixtureIndex);
  const room=index.rooms.LAKE;
  const grass={...room.groups[1].methods[0],method:'Local habitat',time:'morning',
    condition:'Ordinary encounters',story:'Birchit chosen'};
  room.groups.push({label:'PINE BANK',methods:[grass,{...grass,time:'night',chance:0}]});
  room.rows=['0103'];
  const map={id:'route-3',name:'Route 3',width:7,height:9,
    sections:[{map:'LAKE',x:5,y:8,width:2,height:1}]};
  const sites=speciesSites({maps:[map],index},'A');
  const site=sites[0];
  assert.equal(site.method,'Local habitat');
  assert.deepEqual(site.slots.map(s=>[s.weather,s.time,s.cells]),[['green','morning',[{x:6,y:8}]]]);
  const href=habitatLink(site,site.slots[0]);
  assert.ok(href.startsWith('/#maps?'));
  const params=new URLSearchParams(href.split('?')[1]);
  assert.equal(params.get('habitatSpecies'),'A');
  assert.equal(params.get('time'),'day');
  await withInspector(index,fixtureCapture,async(inspector,win)=>{
    inspector.setMap(map,'green','day',true,params);
    await inspector.open(map,Number(params.get('habitatX')),Number(params.get('habitatY')),'green','day');
    const link=win.document.querySelector('.habitat-species-match a');
    const back=new URL(link.getAttribute('href'),'https://game.example');
    assert.equal(back.pathname,'/pokedex/species/a.html');
    assert.equal(back.hash,'#locations-title');
    for(const key of ['map','weather','habitatTime','habitatStory','habitatMethod','habitatX','habitatY']) {
      assert.equal(back.searchParams.get(key),params.get(key),key);
    }
  });
});

test('species schedules drop frozen Surf, keep ice holes and expand untimed permit tables',()=>{
  const index=structuredClone(fixtureIndex);
  const room=index.rooms.LAKE;
  const method={...room.groups[1].methods[0],method:'Safari grass',condition:'Safari permit required',
    time:null,weather:null};
  room.groups.push({label:'PINE PORTAGE',methods:[method]});
  room.snowRows=['0203'];
  const map={...fixtureMap,name:'Lake'};
  const sites=speciesSites({maps:[map],index},'A');
  const clocks=method=>sites.find(site=>site.method===method).slots.map(s=>[s.weather,s.time]);
  assert.deepEqual(clocks('Surf'),[['green','day']]);
  assert.deepEqual(clocks('Old Rod'),[['snow','day']]);
  assert.deepEqual(clocks('Safari grass'),[['snow','morning'],['snow','day'],['snow','night']]);
  assert.equal(speciesSites({maps:[map],index},'ABSENT').length,0);
  assert.ok(!speciesSites({maps:[{...map,permanentWinter:true}],index},'A').some(site=>site.method==='Surf'));
});

test('encounter picking leaves visible map pins passive and restores them on close',async()=>{
  await withInspector(fixtureIndex,fixtureCapture,async(inspector,win)=>{
    const stage=win.document.getElementById('stage');
    const actor=win.document.querySelector('#targets .pin');
    assert.equal(win.getComputedStyle(actor).pointerEvents,'auto');
    await inspector.browse(fixtureMap,'green','day');
    assert.ok(stage.hasAttribute('data-habitat-mode'));
    assert.equal(win.getComputedStyle(actor).pointerEvents,'none');
    assert.equal(win.getComputedStyle(win.document.querySelector('#pins .pin')).pointerEvents,'none');
    inspector.clear();
    assert.equal(stage.hasAttribute('data-habitat-mode'),false);
    assert.equal(win.getComputedStyle(actor).pointerEvents,'auto');
  });
});

test('a weather change on selected tile refreshes overlay and exact base odds',async()=>{
  await withInspector(fixtureIndex,fixtureCapture,async(inspector,win)=>{
    const overlay=win.document.getElementById('habitat-overlay');
    const panel=win.document.getElementById('habit-detail');
    await inspector.browse(fixtureMap,'green','day');
    await inspector.open(fixtureMap,0,0,'green','day');
    assert.match(panel.textContent,/Surf/);
    inspector.clear({preserveOverlay:true});
    inspector.setMap(fixtureMap,'snow','day',true);
    // openView restores the selected coordinate while browse is in flight.
    await inspector.open(fixtureMap,0,0,'snow','day');
    assert.equal(overlay.hidden,false);
    assert.match(panel.querySelector('h3').textContent,/Ice fishing hole/);
    assert.equal(panel.querySelectorAll('.habitat-method').length,1);
    assert.equal(panel.querySelector('.habitat-method strong').textContent,'Old Rod');
    assert.match(panel.querySelector('.habitat-method small').textContent,/fish from dry shore if adjacent, or from ice \(Surf badge to walk on ice\)/);
    assert.equal(panel.querySelector('.habitat-attempt').textContent,'42.6% / cast');
    assert.equal(encounterOdds({chance:128,chanceOutOf:256,weightOutOf:256},{weight:218}).perAttempt,0.42578125);
    await inspector.open(fixtureMap,1,0,'snow','day');
    assert.match(panel.textContent,/No ordinary wild encounter/);
    assert.equal(overlay.hidden,false);
  });
});

test('keyboard filters retain focus, exact view state reloads and returning to all areas clears the tile',async()=>{
  let selectedTile=true, browseCount=0;
  const index=structuredClone(fixtureIndex);
  const source=index.rooms.LAKE.groups[1].methods[0];
  index.rooms.LAKE.groups[1].methods.push({...source,time:'morning',story:'Birchit chosen'});
  await withInspector(index,fixtureCapture,async(inspector,win)=>{
    const byLabel=label=>win.document.querySelector(`select[aria-label="${label}"]`);
    const select=async(label,value)=>{
      const old=byLabel(label);old.focus();old.value=value;old.dispatchEvent(new win.Event('change'));
      await Promise.resolve();await Promise.resolve();
      assert.equal(win.document.activeElement,byLabel(label),label+' retains focus');
      assert.equal(byLabel(label).value,value);
    };
    await inspector.browse(fixtureMap,'green','day');
    await select('Story','Birchit chosen');
    await select('Time','morning');
    await select('Method','Surf');
    await select('Pokémon','A');
    await inspector.open(fixtureMap,0,0,'green','day');
    const params=new URLSearchParams('map=lake&weather=green&habitatX=0&habitatY=0');
    inspector.writeView(params,'day');
    assert.equal(params.get('habitatMode'),'browse');
    assert.equal(params.get('habitatTime'),'morning');
    assert.equal(params.get('habitatStory'),'Birchit chosen');
    assert.equal(params.get('habitatSpecies'),'A');
    assert.equal(params.get('habitatMethod'),'Surf');
    inspector.clear();
    inspector.setMap(fixtureMap,'green','day',true,new URLSearchParams(params.toString()));
    await inspector.open(fixtureMap,0,0,'green','day');
    assert.equal(byLabel('Encounter time').value,'morning');
    assert.equal(byLabel('Story state').value,'Birchit chosen');
    await select('Encounter time','day');
    await select('Encounter time','morning');
    const back=win.document.querySelector('.habitat-back');back.focus();back.click();
    await Promise.resolve();await Promise.resolve();
    assert.equal(browseCount,1);assert.equal(selectedTile,false);
    assert.equal(win.document.activeElement,byLabel('Pokémon'));
    assert.equal(byLabel('Pokémon').value,'A');
    // Map navigation without encounter keys must reset the mode and filters.
    inspector.clear({preserveOverlay:true});
    inspector.setMap({...fixtureMap,id:'other'},'green','day',true,new URLSearchParams('map=other'));
    const next=new URLSearchParams('map=other');inspector.writeView(next,'day');
    assert.equal(next.toString(),'map=other');
    assert.equal(win.document.getElementById('habit-toggle').getAttribute('aria-pressed'),'false');
  },{browse:()=>{selectedTile=false;browseCount++;}});
});

test('actual 2603/native guide parity: grass under a trainer, thawed/frozen Fen, cave floor', {
  skip:!process.env.NORTHSTAR_HABITAT_FIXTURE_DIR
},async()=>{
  const dir=process.env.NORTHSTAR_HABITAT_FIXTURE_DIR;
  const index=JSON.parse(await readFile(dir+'/encounters.json','utf8'));
  const manifest=JSON.parse(await readFile(dir+'/manifest.json','utf8'));
  const fen=manifest.maps.find(v=>v.id==='bemidji-layered-fen');
  const route=manifest.maps.find(v=>v.id==='route-1');
  const cave=manifest.maps.find(v=>v.id==='room-mnr03cave1f');
  assert.ok(fen&&route&&cave);
  // These coordinates are the authenticated actual original native cells,
  // not guessed by visual color in a map preview.
  assert.equal(habitatAt(index,fen,15,7,'green').group.label,'Water');
  assert.equal(habitatAt(index,fen,15,7,'snow').group.label,'Ice fishing hole');
  assert.equal(habitatAt(index,route,14,22,'green').group.label,'Grass');
  assert.equal(habitatAt(index,cave,10,3,'green').group.label,'Cave floor');
  assert.ok(route.actors.day.sprites.some(a=>{
    const [l,t,w,h]=a.bounds;
    return Math.floor((l+w/2)/manifest.capture.tilePixels)===14 &&
      Math.floor((t+h/2)/manifest.capture.tilePixels)===22;
  }),'native trainer hitbox covers a real encounter tile');
  await withInspector(index,manifest.capture,async(inspector,win)=>{
    const panel=win.document.getElementById('habit-detail');
    await inspector.browse(fen,'snow','night');
    await inspector.open(fen,15,7,'snow','night');
    assert.equal(panel.querySelector('h3').textContent,'Ice fishing hole');
    assert.deepEqual([...panel.querySelectorAll('.habitat-method strong')].map(v=>v.textContent),['Old Rod','Good Rod','Super Rod']);
    const native=habitatAt(index,fen,15,7,'snow').group.methods.find(m=>m.method==='Old Rod'&&m.time==='night');
    const actual=panel.querySelector('.habitat-method .habitat-attempt');
    const expected=new Intl.NumberFormat(undefined,{style:'percent',maximumFractionDigits:1}).format(encounterOdds(native,native.entries[0]).perAttempt);
    assert.equal(actual.textContent,expected+' / cast');
    await inspector.open(cave,10,3,'green','day');
    assert.ok([...panel.querySelectorAll('.habitat-method strong')].some(v=>v.textContent==='Cave floor'));
  });
});


// Actual native release data, not a fabricated climate grid. The actor source
// catalog is carried only by day; the other layers carry visible IDs.
test('actual native Mille and Leech ice anglers and winter rod tables', {
  skip:!process.env.NORTHSTAR_HABITAT_FIXTURE_DIR
},async()=>{
  const dir=process.env.NORTHSTAR_HABITAT_FIXTURE_DIR;
  const index=JSON.parse(await readFile(dir+'/encounters.json','utf8'));
  const manifest=JSON.parse(await readFile(dir+'/manifest.json','utf8'));
  for(const [id,actors,holes] of [
    ['mille-lacs',['MN_ICE_FISHER_MILLE_GUS','MN_ICE_FISHER_MILLE_BECK'],[[17,29],[30,15],[36,23]]],
    ['leech-lake',['MN_ICE_FISHER_LEECH_HOLT','MN_ICE_FISHER_LEECH_INEZ'],[[35,23],[51,40],[55,6],[57,24]]],
  ]){
    const view=manifest.maps.find(v=>v.id===id);
    for(const actor of actors){
      const [actorId]=Object.entries(view.actors.day.sources).find(([,a])=>a.script===actor);
      for(const period of ['day','night','snow-day','snow-night']){
        assert.equal(view.actors[period].sprites.some(a=>a.id===actorId),period.startsWith('snow-'));
      }
    }
    for(const [x,y] of holes){
      const green=habitatAt(index,view,x,y,'green').group;
      const snow=habitatAt(index,view,x,y,'snow').group;
      assert.equal(snow.label,'Ice fishing hole');
      assert.ok(green.methods.some(m=>m.method==='Surf'));
      assert.deepEqual(snow.methods,green.methods.filter(m=>m.method.endsWith('Rod')),'unchanged exact native rods and odds');
    }
  }
});

// Enable this only for a freshly generated candidate containing both new
// authored ice masks. Explicit opt-in keeps the retained 2603 fixture honest.
test('fresh native candidate: Minneapolis ponds and Leech mainland hole, river remains open', {
  skip:!(process.env.NORTHSTAR_HABITAT_FIXTURE_DIR&&process.env.NORTHSTAR_HABITAT_FRESH_PONDS)
},async()=>{
  const dir=process.env.NORTHSTAR_HABITAT_FIXTURE_DIR;
  const index=JSON.parse(await readFile(dir+'/encounters.json','utf8'));
  const manifest=JSON.parse(await readFile(dir+'/manifest.json','utf8'));
  for(const [id,holes,ice,open] of [
    ['leech-lake',[[32,22]],[[32,23]],[]],
    ['minneapolis',[[5,36],[15,41],[23,58],[10,40],[26,60]],[[9,40],[23,60],[25,60]],[[34,30]]]
  ]){
    const view=manifest.maps.find(v=>v.id===id);
    for(const [x,y] of holes){
      const green=habitatAt(index,view,x,y,'green').group;
      const snow=habitatAt(index,view,x,y,'snow').group;
      assert.equal(snow.label,'Ice fishing hole');
      assert.deepEqual(snow.methods,green.methods.filter(m=>m.method.endsWith('Rod')));
      assert.ok(snow.methods.length>0);
      await withInspector(index,manifest.capture,async(inspector,win)=>{
        await inspector.open(view,x,y,'snow','day');
        const panel=win.document.getElementById('habit-detail');
        assert.match(panel.textContent,/fish from dry shore if adjacent/);
        assert.ok(![...panel.querySelectorAll('.habitat-method strong')].some(v=>v.textContent==='Surf'));
      });
    }
    // Central holes are authored fishing openings; adjacent ordinary ice must be dry to the inspector.
    for(const [x,y] of ice){
      assert.ok(habitatAt(index,view,x,y,'green').group.methods.some(m=>m.method==='Surf'));
      assert.equal(habitatAt(index,view,x,y,'snow').group.methods.length,0);
    }
    for(const [x,y] of open)assert.ok(habitatAt(index,view,x,y,'snow').group.methods.some(m=>m.method==='Surf'));
  }
});
