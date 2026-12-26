// Inert staging fixture. No pack, executable or player state.
import {createHash} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {join} from 'node:path';

const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
export function entranceFixture(portraits) {
  const file='trainer-entrance.png';
  return {schema:1,file,sha256:sha(file),portraits,columns:10,cell:56,width:160,tickMs:17,
    introX:[-48,96],exitX:[96,160],resultX:[160,96]};
}
export function hiddenActorLayers(maps,rooms) {
  for (const view of maps) {
    const actors=rooms.filter(r=>r.view===view.id).flatMap(r=>r.objects);
    const ids=actors.map(o=>o.id);
    for(const o of actors) {o.localX ??= o.x??0;o.localY ??= o.y??0;}
    const sources=Object.fromEntries(actors.map(o=>[o.id,{script:o.script,local:[o.localX,o.localY]}]));
    const layer={schema:1,total:ids.length,visible:0,file:null,atlas:null,sprites:[],previews:{},
      excluded:Object.fromEntries(ids.map(id=>[id,'runtime-hidden']))};
    view.actors={day:{...layer,sources},night:layer};
  }
}
export async function writeGuideFixture(dir,plan,source) {
  async function save(name,data=name) {
    const bytes=Buffer.isBuffer(data)||typeof data==='string'?data:JSON.stringify(data);
    await writeFile(join(dir,name),bytes);
    return sha(bytes);
  }
  const maps=[],rooms=[],grids={};
  for(let n=1;n<=20;n++) {
    const id='route-'+n,room='Room'+n;
    const art=async phase=>{
      const file=id+'-'+phase+'.png';
      // Only the IHDR dimensions matter to the staging fixture. The native
      // release exporter writes actual PNGs; this fixture has no raster.
      const header=Buffer.alloc(26);
      Buffer.from('89504e470d0a1a0a','hex').copy(header);
      header.writeUInt32BE(13,8);header.write('IHDR',12);
      header.writeUInt32BE(80,16);header.writeUInt32BE(32,20);
      return {file,sha256:await save(file,header)};
    };
    maps.push({id,route:n,name:'Route '+n,width:5,height:2,exits:[],landmarks:[],
      sections:[{map:room,x:0,y:0,width:5,height:2}],day:await art('day'),night:await art('night')});
    grids[room]={width:5,height:2,rows:['0016001e001e001e001c','0013001b001b001b0019'],legend:{0:'FLOOR'},actors:[],encounters:[],seams:[]};
    rooms.push({id:room,view:id,environment:"ROUTE",objects:[],scripts:{},dialogue:{},triggers:[],doors:[]});
  }
  const first=rooms[0],posts=[],catalog={};
  const practice={actor:'gate',completion:'done',flags:['a','b','c']};
  for(const [x,script] of [...practice.flags,'gate'].entries()) {
    first.objects.push({id:'Room1:object:'+(x+1),x,y:0,script,kind:x<3?'OBJECTTYPE_TRAINER':'OBJECTTYPE_SCRIPT'});
    grids.Room1.actors.push({script,sight:[]});
    if(x===3) continue;
    first.scripts[script]=[{kind:'battle',at:0,defeatFlag:script}];
    catalog[script]=[{species:'NIBBIN',level:2}];
    posts.push({id:script,name:script,view:'route-1',section:'Room1',object:script,x,y:0,role:'practice',portrait:'test',
      teams:[{kind:'first',id:script,members:[{species:'NIBBIN',low:2,high:2}]}]});
  }
  const guard=(flag,target,yes=true)=>({kind:'branch',at:1,branch:'conditional',predicate:{kind:'flag',flag},
    condition:yes?'true / yes':'false / no',target});
  const jump=target=>({kind:'branch',branch:'transfer',at:2,target});
  Object.assign(first.scripts,{gate:[guard('a','both',false),guard('b','ready'),guard('c','ready'),jump('retry')],
    both:[guard('b','retry',false),guard('c','ready'),jump('retry')],ready:[],retry:[]});
  const identity={schema:1,source,packSha256:plan.hosted,contentSha256:plan.content,version:plan.version,edition:plan.edition};
  const capture={...identity,hostedVersion:plan.version,hostedEdition:plan.edition,hours:{day:12,night:22},tilePixels:16};
  hiddenActorLayers(maps,rooms);
  capture.trainerMotion=entranceFixture(['test']);
  await save(capture.trainerMotion.file);
  const manifestSha256=await save('manifest.json',{capture,maps});
  const trainersSha256=await save('trainers.json',{...identity,posts,portraits:['test'],dex:{NIBBIN:{name:'Nibbin'}},
    portraitSha256:await save('trainer-portraits.png'),teamSha256:await save('trainer-teams.png')});
  const coverage={mapSections:rooms.length,objects:4,dialogueLabels:0,scripts:7,storySteps:10,triggers:0,doors:0,unresolvedDialogueLabels:0};
  const worldSha256=await save('world-audit.json',{...identity,maps:rooms,coverage,flags:{}});
  const atlas={width:200,height:4,day:await save('atlas-day.png'),night:await save('atlas-night.png'),
    slots:Object.fromEntries(maps.map((m,i)=>[m.id,[i*10,0,10,4]]))};
  await save('review-input.json',{...identity,atlas,rooms:grids,practice,catalog,manifestSha256,trainersSha256,worldSha256});
}
