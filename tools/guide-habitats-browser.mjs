// Focused actual Guide entry-point receipt, with no game or save. Run against
// a freshly staged release: node tools/guide-habitats-browser.mjs URL [DIR].
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {chromium} from 'playwright';

const base=process.argv[2],out=process.argv[3];
if (!base) throw Error('Usage: node tools/guide-habitats-browser.mjs URL [DIR]');
const browser=await chromium.launch({headless:true,args:['--disable-gpu']});
const results=[];
try {
  for (const mobile of [false,true]) {
    const context=await browser.newContext({
      viewport:mobile?{width:390,height:844}:{width:1440,height:900},
      locale:'en-US',isMobile:mobile,hasTouch:mobile,
    });
    const page=await context.newPage();
    const get=async path=>{
      const r=await page.request.get(new URL(path,base).href);
      assert.ok(r.ok(),path);return r.json();
    };
    const manifest=await get('/explorer/manifest.json');
    const encounters=await get('/explorer/encounters.json');
    assert.equal(encounters.catalogSha256,manifest.capture.catalogSha256);
    assert.equal(encounters.packSha256,manifest.capture.packSha256);
    const matched=method=>(!method.weather||method.weather==='green') &&
      (!method.time||method.time==='day') &&
      ['All journeys','After the League'].includes(method.story);
    function find(predicate,weather="green") {
      for (const view of manifest.maps) for (const section of view.sections) {
        const room=encounters.rooms[section.map];
        for (let yy=0;yy<room.height;yy++) for (let xx=0;xx<room.width;xx++) {
          const rows=weather==="snow"&&room.snowRows?room.snowRows:room.rows;
          const group=room.groups[parseInt(rows[yy].slice(xx*2,xx*2+2),16)];
          if (predicate(group.methods.filter(matched),view,room,group,xx,yy)) return {view,
            x:section.x+xx,y:section.y+yy,group};
        }
      }
    }
    const grass=find(methods=>methods.some(m=>m.method==='Grass'&&m.entries.length));
    const cave=find(methods=>methods.some(m=>m.method==='Cave floor'&&m.entries.length));
    const water=find(methods=>methods.some(m=>m.method==='Surf'&&m.entries.length)
      && methods.some(m=>m.method.endsWith('Rod')&&m.entries.length));
    const empty=find((methods,view,room)=>!methods.length && view.id===grass?.view.id
      && room.groups.some(g=>g.methods.length));
    const hole=find((methods,view,room,group)=>view.id==='mille-lacs'&&group.label==='Ice fishing hole'&&methods.some(m=>m.method.endsWith('Rod')&&m.entries.length),'snow');
    const ice=find((methods,view,room,group,xx,yy)=>view.id==='mille-lacs'&&!methods.length&&
      room.groups[parseInt(room.rows[yy].slice(xx*2,xx*2+2),16)]?.methods.some(m=>m.method==='Surf'),'snow');
    assert.ok(grass&&cave&&water&&empty&&hole&&ice,'Missing native coverage for key habitat types, including winter');
    const lake=manifest.maps.find(v=>v.id==='mille-lacs');
    const iceFisherIds=Object.entries(lake.actors.day.sources).filter(([,src])=>src.script.startsWith('MN_ICE_FISHER_')).map(([id])=>id);
    assert.ok(iceFisherIds.length>0,'No winter-only fishermen');
    for(const id of iceFisherIds){
      assert.ok(!lake.actors.day.sprites.some(actor=>actor.id===id),'Ice fisher in summer');
      assert.ok(lake.actors['snow-day'].sprites.some(actor=>actor.id===id),'Missing ice fisher in winter');
    }
    const guide=page.frameLocator('iframe[data-section=maps]');
    async function mapView(view,weather='green',time='day',tile) {
      const params=new URLSearchParams({map:view.id,weather,time,actors:'off',pins:'off'});
      if(tile){params.set('x',tile.x+.5);params.set('y',tile.y+.5);params.set('z','1.5');}
      await page.goto(new URL('/#maps?'+params,base).href,{waitUntil:'domcontentloaded'});
      const expected=view[weather==='snow'&&view.snowPreview?'snow-'+time:time];
      const art=guide.locator('#scene:not([hidden]) #art[src^="'+expected.file+'"]');
      await art.waitFor();
      assert.deepEqual(await art.evaluate(img=>[img.naturalWidth,img.naturalHeight]),
        [view.width*manifest.capture.tilePixels,view.height*manifest.capture.tilePixels]);
      assert.ok((await art.getAttribute('src')).includes(expected.file));
      return art;
    }
    for (const [id,sample] of [['grass',grass],['cave',cave],['water',water],['empty',empty],['ice-hole',hole],['ice-surface',ice]]) {
      await mapView(sample.view,id.startsWith('ice-')?'snow':'green','day',sample);
      const rect=await guide.locator('#scene').boundingBox();
      const stage=await guide.locator('#stage').boundingBox();
      const x=rect.x+(sample.x+.5)/sample.view.width*rect.width;
      const y=rect.y+(sample.y+.5)/sample.view.height*rect.height;
      assert.ok(x>=stage.x && x<=stage.x+stage.width && y>=stage.y && y<=stage.y+stage.height,
        'Target tile lies outside camera');
      if(mobile) await page.touchscreen.tap(x,y); else await page.mouse.click(x,y);
      const panel=guide.locator('#habit-detail:not([hidden])');
      await panel.getByRole('heading',{name:sample.group.label,exact:true}).waitFor();
      const rows=panel.locator('.habitat-table tbody tr');
      if(id==='empty'||id==='ice-surface') assert.equal(await rows.count(),0);
      else {
        await rows.first().waitFor();
        const names=(await rows.allTextContents()).join(' ');
        const expected=sample.group.methods.filter(matched).flatMap(m=>m.entries.map(mon=>mon.name));
        for(const name of expected) assert.ok(names.includes(name),'Missing native species '+name);
      }
      if(out && id==='water') {
        await mkdir(out,{recursive:true});await page.screenshot({path:join(out,(mobile?'mobile':'desktop')+'-water.png')});
      }
    }
    // Verify exact native per-species highlighting, including mobile and
    // multiple rooms in composites. Canvas alpha is one pixel per tile.
    await mapView(grass.view,'green','day');
    await guide.locator('#habit-toggle').click();
    const directory=guide.locator('#habit-detail:not([hidden])');
    const species=directory.getByLabel('Pokémon',{exact:true});
    await species.locator('option').nth(1).waitFor({state:'attached'});
    const selected=await species.locator('option').nth(1).getAttribute('value');
    await species.selectOption(selected);
    let expectedTiles=0;
    for(const section of grass.view.sections){
      const room=encounters.rooms[section.map];
      for(const row of room.rows)for(let x=0;x<room.width;x++){
        const group=room.groups[parseInt(row.slice(x*2,x*2+2),16)];
        if(group.methods.some(m=>matched(m)&&m.entries.some(e=>e.species===selected&&e.weight>0)))expectedTiles++;
      }
    }
    await directory.getByText(new RegExp('^'+expectedTiles+' catchable tiles')).waitFor();
    const painted=await guide.locator('#habitat-overlay').evaluate(c=>Array.from(
      c.getContext('2d').getImageData(0,0,c.width,c.height).data).filter((v,i)=>i%4===3&&v>0).length);
    assert.equal(painted,expectedTiles);
    if(out)await page.screenshot({path:join(out,(mobile?'mobile':'desktop')+'-species.png')});
    await directory.locator('.habitat-choice').first().click();
    await directory.locator('.habitat-table').first().waitFor();
    await directory.getByRole('button',{name:'← All catchable areas'}).click();
    await directory.getByRole('heading',{name:'Catchable Pokémon'}).waitFor();
    await guide.locator('#habit-toggle').click();
    assert.equal(await guide.locator('#habitat-overlay').isVisible(),false);
    const grove=manifest.maps.find(v=>v.id==='room-mnstillrootgrove');
    await mapView(grove,'snow','day');
    assert.equal(await guide.locator('#weather').isDisabled(),true);
    assert.equal(await guide.locator('#weather option:checked').textContent(),'Always winter');
    for(const id of ['bemidji-tall-tale-trail','bemidji-layered-fen','marais-cedar-approach']) {
      const view=manifest.maps.find(v=>v.id===id);
      assert.ok(view?.snowPreview,id+' has no winter preview');
      await mapView(view,'snow','day');
      await guide.locator('#night').click();
      await guide.locator('#scene:not([hidden]) #art[src^="'+view['snow-night'].file+'"]').waitFor();
      await guide.locator('#weather').selectOption('green');
      await guide.locator('#scene:not([hidden]) #art[src^="'+view.night.file+'"]').waitFor();
      if(out && id==='marais-cedar-approach') {
        await guide.locator('#weather').selectOption('snow');
        await guide.locator('#day').click();
        await guide.locator('#scene:not([hidden]) #art[src^="'+view['snow-day'].file+'"]').waitFor();
        await page.screenshot({path:join(out,(mobile?'mobile':'desktop')+'-cedar-snow.png')});
      }
    }
    results.push({mobile,grass:grass.view.id,cave:cave.view.id,water:water.view.id,
      empty:empty.view.id,weather:['bemidji-tall-tale-trail','bemidji-layered-fen','marais-cedar-approach']});
    await context.close();
  }
} finally {await browser.close();}
if(out) await writeFile(join(out,'guide-habitats.json'),JSON.stringify(results,null,2));
console.log(JSON.stringify(results,null,2));
