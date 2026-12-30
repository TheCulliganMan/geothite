export const agentInstructions = `# Northstar world guide

> Read-only game and route review. No sign-in or game session. GET static JSON relative to this origin. Data includes spoilers.

- [Start here](/guide/v1/index.json) links all chapters and 20 routes. Compare release.source and release.packSha256 on every read.
- [World overview](/guide/v1/atlas.json) places outdoor maps in walking tiles. Its gallery links to the preview rectangles for every map, including interiors. Open [Ely and the North Shore](/#maps?map=atlas&region=north-shore) to compare the crossings.
- [Story progression](/guide/v1/progression.json) separates the recommended journey, local road closures, optional trips and activity prerequisites. Follow each stage’s evidence URL and match its ID to find the room script offsets.
- [Schema, field meanings and examples](/guide/v1/schema.json)
- [Review queue and report template](/guide/v1/review.json)
- [Search](/guide/v1/search.json) lists sorted word ranges. Read the page containing a lowercase token such as canoe, then its rooms.
- [Quest evidence](/guide/v1/quests.json) lists inclusive key ranges for item-CANOE, ENGINE_FOGBADGE and other checks or effects. Read every matching range.
- [Route 1](/guide/v1/maps/route-1.json) includes practice outcomes and links to walking paths, NPCs, trainer teams and native images.
- [Route 14](/guide/v1/maps/route-14.json) reaches [Lake Itasca](/guide/v1/maps/lake-itasca.json) through the [Itasca Gatehouse](/guide/v1/maps/room-mnitascagatehouse.json). Follow the lake's west trail to [Route 19](/guide/v1/maps/route-19.json).
- [Devil’s Kettle](/guide/v1/maps/devils-kettle.json) is a side trip from [Cedar Approach](/guide/v1/maps/marais-cedar-approach.json), west of the [Shore Gate](/guide/v1/maps/room-mngrandmaraisshoregate.json). Follow the walk triggers at the north end of the stone steps.
- [Canoe Shop](/guide/v1/rooms/MnStPaulAnglerHouse.json) links actors, ordered script steps, dialogue and exits.
- [Amy on Route 2](/guide/v1/trainers/MN_R02_T03.json) links initial sight, first battle, Field Line tiers and the actor's room. Compare individual bypasses in [Route 2 paths](/guide/v1/paths/route-2.json).
- [Interactive Guide](/#maps) uses the same map IDs. Guide links are for browsers. Fetch JSON URLs for evidence.

Follow parts and next links. Cite IDs, coordinates, step numbers and release source. Overlay renders.day.actors.url on renders.day.url at identical dimensions. Use each NPC's appearance.day or appearance.night for visibility and inspector poses. The map text index excludes native Journal, radio and keepsake screens. Paths model static walking. Missing paths, detector hints and inferred branch conditions need review before drawing conclusions.
`;

const string={type:'string'};
const url={type:'string',pattern:'^/guide/v1/'};
const xy={type:'array',minItems:2,maxItems:2,items:{type:'integer',minimum:0}};
const hex=length=>({type:'string',pattern:'^[0-9a-f]{'+length+'}$'});
const record=(properties, required=Object.keys(properties))=>({type:'object',properties,required});
const list=items=>({type:'array',items});
const page=record({url,count:{type:'integer',minimum:1}});
const appearance=record({visible:{type:'boolean'},reason:string,atlas:string,
  frames:{type:'object'},bounds:list({type:'integer'})},['visible','reason']);
const trade=record({id:string,trader:string,playerGives:string,playerReceives:string,nickname:string});
const coordinate=record({id:string,x:{type:'integer'},y:{type:'integer'},guide:string,
  appearance:record({day:appearance,night:appearance}),trade},['id','x','y','guide','appearance']);
const chapter={type:'integer',minimum:1};
const category={enum:['main','required','alternate','optional','postgame']};
const stageDetail=record({id:string,chapter,category,title:string,view:string,map:string,script:string,requires:list(string),grants:list(string),evidence:url});
const stageIndex=record({id:string,chapter,category,title:string,view:string,map:string,details:url});
const witnessSteps=list(record({stage:string,via:{anyOf:[{type:'null'},list(record({from:string,to:string,kind:string}))]},
  local:list({type:'object'}),grants:list(string)}));
const shapes={
  index:{routes:list(record({number:{type:'integer'},url})),chapters:list(record({id:string,url})),search:url,quests:url,review:url,capture:{type:'object'},scope:{type:'object'}},
  progression:{
    routes:list(record({number:{type:'integer'},chapter,category,view:string,maps:list(string),from:string,to:string,exits:list(string),gates:list(record({map:string,script:string,direction:string,requires:list(string)}))})),
    stages:list({oneOf:[stageDetail,stageIndex]}),stagePages:list(page),
    evidencePages:list(page),witness:url,
  },
  witness:{
    complete:{type:'boolean'},missing:list({type:'object'}),wins:{type:'integer'},
    visited:list(string),flags:list(string),skipped:list(string),
    steps:witnessSteps,eastFirst:witnessSteps,
  },
  atlas:{gallery:url,panels:list(record({id:string,category:string})),links:list(record({from:string,to:string,kind:string})),
    progression:record({reviewed:{type:'boolean'},itinerary:list({type:['object','null']})})},
  gallery:{slots:{type:'object',additionalProperties:{type:'array',minItems:4,maxItems:4,items:{type:'integer',minimum:0}}}},
  map:{id:string,width:{type:'integer'},height:{type:'integer'},rooms:list(record({id:string,url,grid:url})),renders:{type:'object'},guide:string},
  room:{id:string,view:string,map:url,grid:url,parts:{type:'object',additionalProperties:list(page)}},
  grid:{id:string,origin:xy,rows:list({type:'string',pattern:'^(?:[0-9a-f]{4})+$'}),legend:{type:'object'}},
  trainer:{id:string,record:record({actor:string,guide:string,teams:list(record({id:string,kind:string,members:list(record({species:string,low:{type:'integer'},high:{type:'integer'}})),authored:list({type:'object'})})),sight:list(xy)})},
  chapter:{id:string,locations:list(record({id:string,url})),changes:list({type:'object'}),itinerary:list(string)},
  review:{watch:list(page),template:{type:'object'},dynamicExits:list({type:'object'})}
};
const itemTypes={
  evidence:record({id:string,map:string,steps:list(record({script:string,at:{type:'integer'},flag:string,action:string}))}),
  stages:stageDetail,
  npcs:coordinate,events:record({id:string,label:string,context:list(string),steps:list(record({kind:string,id:string,at:{type:'integer'},trade},['id','kind']))}),
  dialogue:record({id:string,label:string,text:string,calls:list({type:'object'}),context:list(string)}),
  triggers:record({id:string,kind:string}),encounters:record({id:string,method:string}),
  paths:record({from:string,to:string,shortest:{type:['object','null']},bypass:{type:['object','string','null']}}),
  entries:record({room:string,map:string,kind:string}),exits:record({room:string,map:string,kind:string}),
  crossings:record({id:string,from:string,to:string,evidence:string}),
  layouts:record({left:string,right:string,actors:list({type:"object"})}),
  lists:record({id:string,url}),watch:record({id:string,notes:list(string)}),patterns:record({style:string}),duplicates:record({text:string}),
  search:record({term:string,rooms:list(string)}),quests:record({key:string,room:string,script:string,action:string})
};
export const contract={
  $schema:'https://json-schema.org/draft/2020-12/schema',
  title:'Northstar Guide v1 response',
  ...record({api:{const:1},kind:string,release:record({source:hex(40),packSha256:hex(64),contentSha256:hex(64),version:{type:'integer'},edition:string})}),
  oneOf:[
    ...Object.entries(shapes).map(([kind,fields])=>record({kind:{const:kind},...fields},
      kind==='progression'?['kind','routes','stages','evidencePages','witness']:undefined)),
    record({kind:{enum:['maps','rooms','trainers','search','quests']},pages:list(page)}),
    ...Object.entries(itemTypes).map(([kind,row])=>record({kind:{const:kind},id:string,items:list(row),next:{anyOf:[url,{type:'null'}]}})),
    record({kind:{const:'schema'}})
  ],
  'x-resources':{
    atlas:'/guide/v1/atlas.json',gallery:'/guide/v1/gallery.json',
    start:'/guide/v1/index.json',progression:'/guide/v1/progression.json',map:'/guide/v1/maps/{slug}.json',room:'/guide/v1/rooms/{room}.json',
    grid:'/guide/v1/grid/{room}.json',trainer:'/guide/v1/trainers/{trainer}.json',chapter:'/guide/v1/chapters/{number}.json',
    catalogs:['maps','rooms','trainers','search','quests'].map(k=>'/guide/v1/'+k+'.json'),
    roomCollections:['npcs','dialogue','events','triggers','encounters','entries','exits']
  },
  'x-evidence':{
    crossing:'After basin-evac the witness returns to the Landing and descends to the Crossing. It turns the west wheel before raising the east fish ladder. Its eastFirst steps show the reverse order. Both controls and the challenge at the center bridge are on the same floor.',
    trails:'A walk exit is a fixed transfer owned by a walk-over script. Its id links to the trigger at that tile. The return anchor is a landing point. Walking the trail and starting a local encounter have separate requirements.',
    progression:'Follow index.progression for the Journal itinerary and its witness URL for a directed room and flag trace through all five League battles. Check complete and missing before inferring optional branches. A route category describes its role in the journey. Gates apply only to the listed directions. Stage requires and grants are local flag checks and effects. Any set flag in until closes a temporary action. A legacy.anyOf match replaces only the named checks. Read the stage details page when present, then its evidence URL and select the item with the same stage ID. Automatic cinematic stages include the actual native trigger and branch path. Resolve its steps by map, script and at in room events.',
    trades:'Search for trader or either species. A trader NPC and its Pokemon trade step share the trade ID. The player hands over playerGives and gets playerReceives. The Guide cannot see whether the save has used the offer.',
    actors:'Each renders[period].actors URL is a transparent overlay matching terrain dimensions. NPC and trainer appearance[period] gives native visibility, facing, view coordinates and bounds [left,top,width,height] in pixels. Frames by direction are atlas crops in the same format. Hidden previews are inspector-only. Static directions have one crop. Timed opponent entrance uses entrance.url and cell, then the regular portrait for withdrawal and result. Clip x arrays to width at tickMs per sample.',
    identity:'Require api 1 and equal release objects. Each URL is relative to the site origin. Follow the listed page URLs OR the first page and next to null. Ranges are inclusive ASCII order. Use IDs for joins, not page numbers.',
    search:'Look up a lower-case unaccented alphanumeric token or compact alias. Results list room IDs. Intersect room sets for multiple terms. Inspect matching room parts for exact words.',
    geometry:'Grid row y contains four hex digits per local tile x. First byte indexes the decimal permission legend. Bit 16 of byte two means occupiable on foot. Bits 1,2,4,8 allow ordinary outgoing steps north, east, south, west. Add origin to local points. Pins, paths and warp destinations are zero-based view tiles. Each tile spans 16 native pixels.',
    gates:'For a postgame map, requires identifies the entry flag. A script edge lists its trigger, script and landing. Inspect the corresponding events and quest reads before assuming access. Script edges are excluded from walking paths.',
    paths:'Each pair groups ordinary arrivals from one neighbor and exits to another. BFS uses compiled steps, resolved seams and fixed actor footprints. Turns are inclusive view coordinates. Bypass omits all initial sight tiles. shortest means reuse shortest. Individual witnesses omit one trainer. Null means no witness here. No timing, cut, surf, ledge jumps, callbacks, state changes or cross-building detours. Check triggers and other entrances. Never infer a mandatory fight from a missing path.',
    scripts:'Context references actor and trigger IDs, including all possible callers. Order follows map object order and branch discovery, then unlinked scripts. Steps within each script follow runtime command order. at is the compiled position. Predicate means nearest indexed result, not a simulated flag value. Unknown results and dynamic doors have no guaranteed outcome. Check room events and quest reads/writes before asserting a gate is open.',
    encounters:'Base grass/water and field slots, zones, swarms, scripted battles. Zone bounds are inclusive local tiles. No inferred odds or guarantee of encounter. Fishing, specials, player state and random rolls are outside these tables.',
    teams:'authored is the catalog. members are runtime low/high endpoints with a level 1 or 100 Kindlit. Starter variants and leader rematches have distinct kinds. field lists phone tiers. Neither endpoint predicts a particular save.',
    minimum:'A directed walking witness minimizing distinct new defeat flags, then inputs. Jump landings use grid.jumps [x,y,toX,toY]. Arrival is not a step. Single-ready party unless withPartner is present for the two-ready case. Counts cover initial sight only. No route-wide or story guarantee. Conditional means scripts or actor state need review. Null means unresolved.',
    review:'Compare first field teams, gym objectives and first League scripts in badge order. Return, optional, invitation and rematch teams are separate. A level delta is not required XP. Layout candidates use same-size movement masks and doors, plus non-service actor positions, roles and lines.'
  },
  'x-examples':[
    {question:'Who gives the canoe?',key:'item-CANOE',resource:'/guide/v1/quests.json',follow:'reward to room and matching events, then context to npcs'},
    {question:'Can the Route 4 sightline be avoided?',resource:'/guide/v1/maps/route-4.json',follow:'walking.paths to the matching from and to pair'},
    {question:'What does Brook use?',resource:'/guide/v1/trainers/MN_R01_T01.json',follow:'record.teams and record.sight'}
  ]
};
