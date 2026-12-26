// Run against a complete staged Guide or production after publication:
// node tools/guide-images-browser.mjs URL [RECEIPT_DIR]
// Optional executable paths let Windows test real Chrome and WebKit:
// GUIDE_CHROMIUM_PATH / GUIDE_WEBKIT_PATH. Local source override is strictly
// for testing an undeployed client with the genuine hosted map assets:
// GUIDE_LOCAL_SHELL=1 (do not use as a publication receipt).
import assert from 'node:assert/strict';
import {chromium,webkit} from 'playwright';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
const [base,out]=process.argv.slice(2);
if(!base)throw Error('Usage: node tools/guide-images-browser.mjs URL [RECEIPT_DIR]');
const get=async path=>{
  const r=await fetch(new URL(path,base));assert.ok(r.ok,path);return r;
};
const manifest=await (await get('/explorer/manifest.json')).json();
const b=manifest.maps.find(m=>m.id==='brainerd');
const other=manifest.maps.find(m=>m.width!==b.width && m.height!==b.height);
assert.ok(b&&other);
const wrong=Buffer.from(await (await get('/explorer/'+other.day.file)).arrayBuffer());
const atlas=await (await get('/guide/v1/atlas.json')).json();
const panel=atlas.panels.find(p=>p.id===b.id);
const options=new URLSearchParams({map:'atlas',weather:'snow',x:String(panel.x+panel.width/2),y:String(panel.y+panel.height/2),z:'.5'});
const obsolete='brainerd-day-obsolete-qa.png';
const stale=structuredClone(manifest);
stale.capture.hostedVersion--;
stale.maps.find(m=>m.id===b.id).day.file=obsolete;
let local={};
if(process.env.GUIDE_LOCAL_SHELL==='1'){
  const html=await (await get('/explorer/index.html?embedded=1')).text();
  const rev= /explorer\.js(\?[^"]+)"/.exec(html)?.[1] || '';
  local=Object.fromEntries(await Promise.all(['guide.js','explorer.js','atlas.js','explorer.css'].map(async f=>[
    f,(await readFile(new URL('../web-client/explorer/'+f,import.meta.url),'utf8')).replace(
      /(from '\.\/[^']+\.js)(?=')/g,'$1'+rev),
  ])));
}
const screenshots=async (page,name)=>{
  if(out){await mkdir(out,{recursive:true});await page.screenshot({path:join(out,name+'.png')});}
};
const reports=[];
const engines=[['chromium',chromium,process.env.GUIDE_CHROMIUM_PATH]];
if(process.env.GUIDE_WEBKIT_PATH)engines.push(['webkit',webkit,process.env.GUIDE_WEBKIT_PATH]);
for(const [engine,kind,executablePath] of engines){
  const browser=await kind.launch({headless:true,...(executablePath?{executablePath}:{})});
  try{
    for(const mobile of [false,true]){
      const name=engine+(mobile?'-mobile':'-desktop');
      const context=await browser.newContext({viewport:mobile?{width:390,height:844}:{width:1440,height:960},
        isMobile:mobile,hasTouch:mobile});
      const page=await context.newPage(),errors=[],faults=[];
      let fault='stale',staleServed=false,missing=0,refreshed=0;
      page.on('pageerror',e=>errors.push(e.message));
      await page.route(/\/explorer\//,route=>{
        const url=new URL(route.request().url()),file=url.pathname.split('/').at(-1),fresh=url.searchParams.has('guideRetry');
        if(local[file])return route.fulfill({contentType:file.endsWith('.css')?'text/css; charset=utf-8':'text/javascript; charset=utf-8',body:local[file]});
        if(file==='manifest.json'&&fault==='stale'&&!staleServed){
          staleServed=true;return route.fulfill({contentType:'application/json',body:JSON.stringify(stale)});
        }
        if(file==='manifest.json'&&url.searchParams.has('guideRefresh'))refreshed++;
        if(file===obsolete){missing++;return route.fulfill({status:404,body:''});}
        if(file===b.night.file&&fault==='mismatch'&&!fresh){faults.push('wrong-size');return route.fulfill({contentType:'image/png',body:wrong});}
        if(file===b['snow-night'].file&&fault==='network'&&!fresh){faults.push('HTTP 503');return route.fulfill({status:503,body:''});}
        if(file===b.actors['snow-night'].file&&fault==='network'&&!fresh){faults.push('wrong-size sprite');return route.fulfill({contentType:'image/png',body:wrong});}
        if(file===b['snow-day'].file&&fault==='permanent')return route.fulfill({status:503,body:''});
        return route.continue();
      });
      await page.goto(new URL('/',base).href,{waitUntil:'domcontentloaded'});
      await page.evaluate(()=>window.guideQaPage='outer shell remains');
      const go=params=>page.goto(new URL('/#maps?'+new URLSearchParams(params),base).href,{waitUntil:'domcontentloaded'});
      const f=page.frameLocator('iframe[title="World guide"]');
      async function verify(p){
        const a=f.locator('#scene:not([hidden]) #art[src^="'+b[p].file+'"]');
        await a.waitFor({state:'visible',timeout:25000});
        const info=await a.evaluate(img=>{const s=document.getElementById('stage').getBoundingClientRect(),r=document.getElementById('scene').getBoundingClientRect();return {w:img.naturalWidth,h:img.naturalHeight,src:img.currentSrc,fit:r.width<=s.width+1&&r.height<=s.height+1};});
        assert.deepEqual([info.w,info.h],[b.width*manifest.capture.tilePixels,b.height*manifest.capture.tilePixels]);
        assert.ok(info.fit,'Initial map should fit the entire frame');
        return info;
      }
      await go({map:b.id,weather:'green'});
      await verify('day');
      assert.ok(missing>=2&&refreshed>=1,'Old manifest should trigger fresh metadata and iframe recovery');
      assert.equal(await page.evaluate(()=>window.guideQaPage),'outer shell remains');
      fault='mismatch';await f.locator('#night').click();assert.match((await verify('night')).src,/guideRetry/);
      fault='network';await f.locator('#weather').selectOption('snow');assert.match((await verify('snow-night')).src,/guideRetry/);
      const actor=f.locator('#actor-layer:not([hidden])');await actor.waitFor({state:'visible'});
      assert.match(await actor.getAttribute('src'),/guideRetry/);
      fault='permanent';await f.locator('#day').click();await f.getByRole('button',{name:'Retry map'}).waitFor();await f.getByRole('button',{name:'Reload guide'}).waitFor();
      await screenshots(page,name+'-recovery');
      fault='';await f.getByRole('button',{name:'Retry map'}).click();await verify('snow-day');
      await screenshots(page,name+'-brainerd');
      await go(options);
      const high=f.locator('#atlas .atlas-cell[data-map="'+b.id+'"] img[src^="'+b['snow-day'].file+'"]');
      await high.waitFor({state:'visible'});assert.ok((await high.evaluate(i=>i.currentSrc)).includes(b['snow-day'].file));
      await screenshots(page,name+'-snow-atlas');
      assert.deepEqual(errors,[]);
      reports.push({name,version:manifest.capture.hostedVersion,localShell:Boolean(Object.keys(local).length),staleManifestRecovered:true,outerShellPreserved:true,errors,faults,fit:true,snowAtlas:true});
      await context.close();
    }
  }finally{await browser.close();}
}
if(out)await writeFile(join(out,'guide-image-browser.json'),JSON.stringify(reports,null,2));
console.log(JSON.stringify(reports,null,2));

