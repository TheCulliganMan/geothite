// Chapter order follows the Journal. A road's role describes that itinerary,
// never permission to cross it. Check flags on the particular activity instead.
import assert from 'node:assert/strict';
import { legs } from '../web-client/explorer/guide.js';

const detours = {
  15: [7, 'brainerd', 'detroit-lakes', 'optional'],
  16: [7, 'detroit-lakes-approach', 'moorhead', 'optional'],
  17: [8, 'bemidji-northwoods', 'international-falls', 'optional'],
  18: [7, 'brainerd', 'mille-lacs', 'optional'],
  19: [7, 'room-mnr19detroitgate', 'lake-itasca', 'alternate'],
  20: [9, 'rainy-river-icefields', 'boundary-waters', 'optional'],
};
const notes = {
  1: 'Meet Lena, visit the farm and return for the field test.',
  5: 'Return west through the park to Minneapolis, then take the north road. The Fair is a side trip from St. Paul.',
  9: 'Meet the foreman in the Route 9 cave. Bring the meter to the survey depot.',
  10: 'Send the lighthouse signal at the harbor workshop.',
  11: 'After the harbor signal, hear the alert in Grand Marais. Return to Duluth after the intake for badge 8.',
  12: 'Follow the cedar approach to Boundary Waters. Stop at Cedar Tackle for news of the lake.',
  13: 'The League registrar checks eligibility inside the lobby. Ely Shore Pass also reaches Ely.',
  14: 'Read the bridge gauge at Lake Itasca and return to Bemidji. Route 19 is another approach.',
  19: 'The Detroit gatehouse connects this approach to the headwaters.',
  20: 'Travel west to Rainy River first. Only the border circuit checks for a qualifying eastbound arrival.',
};

const cinematicNotes = {
  1:'Meet Lena and visit Nelson. After Ivy receives the parcel in Rochester, return to Tamarack in Winona before Varel’s challenge.',
  2:'A worker warns about stolen pumps. Torven at Mankato Gym explains the convoy blocking the north road.',
  3:'Win the Mankato badge, watch ICE leave, challenge the trailing grunt and meet Jo on arrival in Minneapolis.',
  4:'After rescuing Ellis and reuniting him with Jo, challenge Avrin and follow Mina’s lead to Union Depot.',
  6:'Saven gives HM Fly after the Wind Badge. With a Good Rod, fish for Loobit on Route 6 if you need a compatible partner.',
  9:'A railway keeper warns you about the drill. See Nell in the survey cave, rescue Finn, then return the meter to Grand Rapids.',
  10:'The depot reads the meter; the east road opens. Board the North Bell cargo ship, defeat the guard and deliver the manifest to the harbor workshop.',
  11:'After Pine and the Duluth signal, hear Gale’s fake-warning report. Return to St. Paul, stop the broadcast, then come back to Grand Marais. After restoring the water, the Cedar assistant offers a free ride to Duluth.',
  12:'Follow Gale to Cedar Tackle. Confront Hale; the assistant reveals the stairs and workers explain each floor’s controls.',
  14:'Mina sends you to the keeper at Lake Itasca. Hear the actual eyewitness statement and return for her signature before Orlis.',
};
function routeOrder(number, view) {
  const i = legs.findIndex(leg => leg.includes(view));
  if (i < 0) return detours[number];
  const at = legs[i].indexOf(view);
  return [i+1, legs[i][at-1], legs[i][at+1], 'main'];
}

const badgeFlags = ['ZEPHYR', 'HIVE', 'PLAIN', 'FOG', 'STORM', 'MINERAL', 'GLACIER', 'RISING']
  .map(name => 'ENGINE_' + name + 'BADGE');
const flagId = name => /^(EVENT_|ENGINE_)/.test(name) ? name : 'EVENT_MN_' + name;

// A false result denies the action. A true result can bypass that particular
// check on a returning save. Read the branch, not other flags in its hint text.
function branchFlags(steps, condition, target) {
  return steps.filter(s => s.condition === condition && s.target === target).map(s => {
    assert.ok(s.predicate?.flag, 'Missing guard predicate for ' + target);
    return s.predicate.flag;
  });
}

function crossing(room, number) {
  const script = 'MnRescueEast' + number;
  const tiles = room.triggers.filter(t => t.kind === 'walk over' && t.script === script).map(t => [t.x, t.y]);
  if (!tiles.length) return [];
  const steps = room.scripts[script], open = script + 'Open';
  assert.ok(steps.some(s => s.condition === 'does not equal RIGHT' && s.target === open),
    'Changed crossing direction ' + script);
  const [first, ...anyOf] = branchFlags(steps, 'true / yes', open);
  assert.ok(first, 'No clearance condition ' + script);
  const keeper = number === 4 ? 'MN_R04_BRIDGE_KEEPER' : 'MN_R09_RAIL_KEEPER';
  const actor = room.objects.find(o => o.script === keeper);
  const signal = number === 4 ? 'Bridge bell' : 'Rail crossing';
  const redirect = number === 4 ? 'Minneapolis dispatch office' : 'Route 9 mine';
  const warning = script+'KeeperText', reopened = script+'KeeperClear';
  assert.ok(actor && room.scripts[keeper] && room.scripts[reopened], 'Missing crossing keeper '+keeper);
  return [{map:room.id, script, signal, redirect, actor:actor.id, keeper, reopened, position:[actor.x,actor.y],
    warning:room.scripts[keeper]?.some(o=>JSON.stringify(o).includes(warning)) ? warning : script+'Text',
    cleared:keeper+'Text', alternative:'Westbound return stays open.',
    direction:'east', tiles, requires:[first], legacy:{anyOf, replaces:[first]}}];
}

// Publish only authored prerequisites, not every conditional in a conversation.
// Repeat dialogue, reminders and optional shortcuts often read unrelated flags.
export function storyRoute(world, spatial, practice) {
  const rooms = new Map(world.maps.map(room => [room.id, room]));
  if (!rooms.has('MnWinona')) return;
  const cinematic = Boolean(rooms.get('MnRochesterPokecenter1F')?.scripts.MnN2SouthIvyReport);
  const N = (map, name) => 'MnN2North' + map + name;

  const routes = Array.from({length:20}, (_, i) => {
    const number = i + 1, view = 'route-' + number;
    const [chapter, from, to, category] = routeOrder(number, view);
    const maps = world.maps.filter(room => room.view === view).map(room => room.id);
    assert.ok(maps.length, 'Missing road ' + view);
    const gates = maps.flatMap(map => crossing(rooms.get(map), number));
    if (cinematic && number===3) {
      const city=rooms.get('MnMankato'), script='MnN2SouthMankatoGate';
      const tiles=city.triggers.filter(t=>t.kind==='walk over' && t.script===script).map(t=>[t.x,t.y]);
      const actor=city.objects.find(o=>o.script==='MnN2SouthConvoyCaptain');
      const steps=city.scripts[script];
      assert.ok(tiles.length && actor && steps.some(o=>o.condition==='does not equal UP' && o.target==='MnN2SouthEnd')
        && branchFlags(steps,'true / yes','MnN2SouthMankatoEntry').includes(badgeFlags[1]),'Missing Mankato northbound blockade');
      gates.push({map:city.id,script,signal:'Team Ice convoy',redirect:'Mankato Gym',
        actor:actor.id,keeper:actor.script,reopened:'MnN2SouthRoadClear',position:[actor.x,actor.y],
        cleared:'MnN2SouthConvoyDepartureText',warning:'MnN2SouthRoadBlockText',
        alternative:'Southbound return remains open.',direction:'north',tiles,requires:[badgeFlags[1]],toView:view});
    }
    if (cinematic && number===10) {
      const city=rooms.get('MnGrandRapids'), script=N(city.id,'EastGate');
      const tiles=city.triggers.filter(t=>t.kind==='walk over'&&t.script===script).map(t=>[t.x,t.y]);
      const keeper=N(city.id,'EastOfficer');
      const actor=city.objects.find(o=>o.script===keeper), steps=city.scripts[script], open=N(city.id,'End');
      assert.ok(tiles.length&&actor&&steps.some(o=>o.condition==='does not equal RIGHT'&&o.target===open),
        'Missing Grand Rapids eastbound depot checkpoint');
      const [first,...anyOf]=branchFlags(steps,'true / yes',open);
      assert.equal(first,flagId('DEPOT_CLEARED'));
      assert.deepEqual(anyOf,[flagId('LIGHTHOUSE_SIGNAL'),flagId('SURVEY_RESTORED'),badgeFlags[7]]);
      gates.push({map:city.id,script,signal:'Survey depot checkpoint',redirect:'Grand Rapids Survey Depot',
        actor:actor.id,keeper,reopened:N(city.id,'EastClear'),position:[actor.x,actor.y],
        warning:'MnGrandRapidsEastCheckEvidenceText',cleared:N(city.id,'EastClearText'),
        alternative:'Westbound return remains open.',direction:'east',tiles,requires:[first],
        legacy:{anyOf,replaces:[first]},toView:view});
    }
    const exits = new Set();
    for (const map of maps) {
      for (const edge of spatial.exits.get(map)) {
        if (!edge.dynamic && edge.toMap && edge.toMap !== view) exits.add(edge.toMap);
      }
    }
    const gate = 'room-mnitascagatehouse';
    if (number===14 && exits.has(gate)) {
      const through = spatial.exits.get('MnItascaGatehouse');
      assert.ok(through.some(e=>e.toMap===to && !e.dynamic));
      assert.ok(through.some(e=>e.toMap===view && !e.dynamic));
      return {number, view, maps, chapter, category, from, to, via:gate, exits:[...exits].sort(), gates, note:cinematic?(cinematicNotes[number]??notes[number]):notes[number]};
    }
    for (const end of [from, to]) assert.ok(exits.has(end), 'No exit from ' + view + ' to ' + end);
    return {number, view, maps, chapter, category, from, to, exits:[...exits].sort(), gates, note:cinematic?(cinematicNotes[number]??notes[number]):notes[number]};
  });

  const stages = [];
  function stage(chapter, id, title, map, script, grants, requires = [], details = {}) {
    const {category = 'required', via = [], ...extra} = details;
    const room = rooms.get(map);
    const labels = [script, ...via, ...(extra.choices ?? [])];
    // Station staff resume their ordinary tasks off air. The shelter's
    // former scripts run only through the clearance branch.
    for (const entry of [...labels]) for (const suffix of ['OffAir','OnAir']) {
      const original = entry + suffix;
      if (room?.scripts[entry]?.some(s => s.target === original)) labels.push(original);
    }
    for (const label of labels) assert.ok(room?.scripts[label], 'Missing story script ' + map + '/' + label);
    for (const item of extra.items ?? []) {
      assert.ok(room.scripts[script].some(s => s.kind === 'item gate' && s.item === item), 'Missing item check ' + script);
    }
    const evidence = [];
    function locate(flag, action) {
      for (const label of labels) {
        const step = room.scripts[label].find(s => s.flag === flag && s.action === action);
        if (step) {
          evidence.push({script:label, at:step.at, flag, action});
          return;
        }
      }
      assert.fail([map, script, 'no longer', action, flag].join(' '));
    }
    requires = requires.map(flagId);
    grants = [grants].flat().map(flagId);
    for (const flag of requires) locate(flag, 'requires/checks');
    for (const flag of grants) locate(flag, 'sets');
    for (const flag of extra.legacy?.anyOf ?? []) locate(flag, 'requires/checks');
    for (const flag of extra.until ?? []) locate(flag, 'requires/checks');
    let entry;
    if (cinematic && extra.automatic) {
      const roots = room.triggers.filter(t=>['scene','walk over','callback','interact'].includes(t.kind));
      const pending=[...roots.map(t=>({trigger:t,path:[t.script]})), ...room.objects.filter(o=>o.script).map(o=>({actor:o.id,path:[o.script]}))], seen=new Set();
      while(pending.length) {
        const item=pending.shift(), last=item.path.at(-1);
        if(seen.has(last)) continue;
        seen.add(last);
        if(last===script) {entry=item; break;}
        for(const step of room.scripts[last]??[]) if(step.kind==='branch' && room.scripts[step.target])
          pending.push({...item,path:[...item.path,step.target]});
      }
      // A prior automatic scene can finish a second stage within the same
      // encounter. Record the declared actor interaction as a secondary root
      // only when it really has a branch path to the same program.
      if(!entry) {
        const actor=room.objects.find(o=>o.script===script);
        if(actor) entry={actor:actor.id,path:[script]};
      }
      assert.ok(entry,'Automatic stage has no native entry/actor path: '+map+'/'+script);
    }
    stages.push({id, chapter, category, title, map, view:room.view, script, requires, grants, evidence, ...(entry?{entry}:{}), ...extra});
  }

  // Source-backed cinematic dispatchers and bodies are identified independently
  // from earned action flags. Never derive these stages from handbook prose.
  function scene(chapter,id,title,map,script,grants,requires,details={}) {
    stage(chapter,id,title,map,script,grants,requires,{automatic:true,...details});
  }
  function north(chapter,id,title,map,name,grants,requires,details={}) {
    scene(chapter,id,title,map,N(map,name),grants,requires,{...details,via:[N(map,name+'Body'),...(details.via??[])]});
  }
  function late(chapter,id,title,map,name,grants,requires,details={}) {
    scene(chapter,id,title,map,'MnN2Late'+name+'Dispatch0',grants,requires,
      {...details,via:['MnN2Late'+name+'Scene',...(details.via??[])]});
  }

  function badge(n, town) {
    const map = 'Mn' + town + 'Gym', script = map + 'Leader';
    const scripts = rooms.get(map).scripts;
    const court = 'GYM_' + n + '_COURT_OPEN';
    const prior = n === 1 ? ['DELIVERED_ROCHESTER_PARCEL', 'JOSIE_BLUFF_WON'] : [badgeFlags[n-2]];
    const prefix = 'MnRescue' + n, ready = prefix + 'Ready';
    const via = n === 4 ? ['MnCapitolWon'] : [];
    let legacy, current = [];
    const leader=scripts[script];
    if (cinematic && n===7) via.push(N(map,'LeaderProof'));
    if (cinematic && n===1) via.push('MnN2SouthVarelCheck');
    if (leader.some(s => s.branch === 'call' && s.target === ready)) {
      via.push(ready, prefix + 'Court');
      current = branchFlags(scripts[ready], 'false / no', prefix + 'Hold');
      const anyOf = branchFlags(scripts[ready], 'true / yes', prefix + 'Court');
      assert.ok(current.length, 'Missing rescue guard ' + ready);
      if (anyOf.length) legacy = {anyOf, replaces:current};
    }
    if (cinematic && n===1) current.push(flagId('N2_TAMARACK_DEBRIEF'));
    if (cinematic && n===7) {
      current.push(flagId('HEADWATERS_REPORT'));
      legacy={anyOf:[flagId('GYM_7_DEFEATED'),badgeFlags[6]],replaces:[flagId('HEADWATERS_REPORT')]};
    }
    const qualification = map + 'V2Qualify';
    assert.ok(scripts[qualification], 'Missing gym court check ' + qualification);
    stage(n, 'badge-' + n, 'Badge ' + n + ' at ' + town.replace(/([a-z])([A-Z])/g, '$1 $2'),
      map, script, [badgeFlags[n-1], 'GYM_' + n + '_DEFEATED'], [...prior, court, ...current],
      {via, legacy, qualification});
  }

  stage(1, 'home', 'Talk to Mom before leaving Winona', 'MnWinonaHome1F', 'MnOverhaulMomTalk', 'HOME_INTRO');
  stage(1, 'starter', 'Choose a partner at the Field Station', 'MnWinonaFieldStation', 'MN_W_CHIKORITA',
    ['STARTER_RECEIVED', 'R01_PARCEL_RECEIVED'], ['HOME_INTRO'],
    {via:['MnWFollowup'], choices:['MN_W_CHIKORITA', 'MN_W_CYNDAQUIL', 'MN_W_TOTODILE']});
  stage(1, 'first-reed', 'Meet Reed at the Field Station. A loss still counts as meeting him.',
    'MnWinonaFieldStation', 'MnNSEReedEncounter', 'REED_FIRST_MET', [], {automatic:true});
  stage(1, 'warden', 'Leave Winona for Route 1', 'MnWinona', 'MnWTrailWardenNorth',
    [], ['STARTER_RECEIVED'], {via:['MnWTrailWardenSouth']});
  stage(1, 'trail', 'Meet Lena on Route 1', 'MnR01C00R00', 'MN_FRIEND_TRAIL', 'JOSIE_MET', [],
    {via:['MnJosieTrailPlan']});
  stage(1, 'farm', 'Find Nelson in the farmhouse', 'MnR01Farmhouse', 'MN_FRIEND_NELSON',
    'JOSIE_FARM_VISIT', ['JOSIE_MET'], {via:['MnJosieNelsonActors']});
  stage(1, 'field-test', 'Win two practice battles and challenge Lena', 'MnR01C00R00', 'MN_FRIEND_BLUFF',
    'JOSIE_BLUFF_WON', ['JOSIE_FARM_VISIT'], {via:['MnJosieFarmActors', 'MnJosieFarmVictory'],
      practice:practice && {any:practice.any, of:practice.of}});
  if (cinematic) {
    scene(1,'parcel','Ivy urgently sends her report back to Tamarack','MnRochesterPokecenter1F','MnN2SouthClinicEntry',
      ['DELIVERED_ROCHESTER_PARCEL','N2_IVY_REPORT_SENT'],['STARTER_RECEIVED','R01_PARCEL_RECEIVED'],
      {via:['MnN2SouthIvyReport'],choices:['MN_ROCHESTER_RECIPIENT']});
    scene(1,'tamarack-report','Return to Tamarack in Winona before challenging Varel','MnWinonaFieldStation',
      'MnN2SouthStationEntry','N2_TAMARACK_DEBRIEF',['N2_IVY_REPORT_SENT'],
      {via:['MnN2SouthDebrief'],choices:['MN_W_TAMARACK']});
  } else {
    stage(1, 'parcel', 'Deliver the parcel to Ivy', 'MnRochesterPokecenter1F', 'MN_ROCHESTER_RECIPIENT',
      'DELIVERED_ROCHESTER_PARCEL', ['STARTER_RECEIVED', 'R01_PARCEL_RECEIVED'], {via:['MnLifeCut']});
  }
  stage(1, 'clinic-reed', 'Accept Reed’s challenge at the Rochester clinic',
    'MnRochesterPokecenter1F', 'MN_ARC_RC_REED', 'REED_ROCHESTER_DEFEATED',
    ['DELIVERED_ROCHESTER_PARCEL'], {category:'optional', via:['MnArcRCBattle']});
  badge(1, 'Rochester');
  if (cinematic) {
    scene(1,'varel-handoff','Varel sends you west to Torven','MnRochesterGym','MnN2SouthVarelEntry',
      'N2_B1_HANDOFF',[badgeFlags[0],'N2_TAMARACK_DEBRIEF'],{via:['MnN2SouthVarelCue']});
    scene(2,'route2-witness','Hear the fleeing worker describe stolen pumps','MnR02C00R00','MnN2SouthWitnessEntry',
      'N2_ROUTE2_WITNESS',[badgeFlags[0],'N2_B1_HANDOFF'],{via:['MnN2SouthWitness']});
    scene(2,'mankato-blockade','Torven warns that Team Ice has blocked the north road','MnMankato','MnN2SouthMankatoEntry',
      'N2_R3_CONVOY_ACTIVE',[badgeFlags[0]],{via:['MnN2SouthMankatoWarning']});
  }
  stage(2, 'prairie', 'Challenge Lena on Route 2', 'MnR02C00R00', 'MN_FRIEND_PRAIRIE',
    'JOSIE_PRAIRIE_WON', ['JOSIE_BLUFF_WON', 'GYM_1_DEFEATED'],
    {category:'optional', via:['MnJosiePrairieActors', 'MnJosiePrairieVictory']});
  stage(2, 'notebook', 'Collect a sample for the ink comparison', 'MnMankato', 'MN_MANKATO_NOTEBOOK',
    'PRAIRIE_NOTEBOOK', [], {category:'optional'});
  badge(2, 'Mankato');
  if (cinematic) {
    scene(3,'convoy-left','See the convoy rush toward Minneapolis after Badge 2','MnMankato','MnN2SouthMankatoEntry',
      'N2_CONVOY_LEFT',[badgeFlags[1],'N2_R3_CONVOY_ACTIVE'],{via:['MnN2SouthMankatoWon','MnN2SouthConvoySpeech']});
    scene(3,'convoy-tail','Defeat the retreating Team Ice grunt on Route 3','MnR03C00R01','MnN2SouthTailApproach',
      'N2_CONVOY_TAIL_DEFEATED',['N2_CONVOY_LEFT'],{via:['MnN2SouthTailFight','MnN2SouthTailEntry'],choices:['MnN2SouthTailGrunt']});
    scene(3,'jo-meet','Meet Jo on arrival in Minneapolis','MnMinneapolis','MnN2SouthMetroEntry','N2_JO_MET',
      ['N2_CONVOY_LEFT'],{via:['MnN2SouthJoWords'],choices:['MnN2SouthJoStreet']});
    scene(3,'jo-search','Go to Jo’s house and learn where Ellis disappeared','MnMinneapolisDispatcherHouse','MnN2SouthJoHouseEntry',
      'N2_JO_SEARCH_STARTED',['N2_JO_MET'],{via:['MnN2SouthJoPromise'],choices:['MN_MP_DISPATCHER_PARTNER']});
  }

  stage(3, 'recruitment', 'See Reed join Team Ice at Rail Dispatch', 'MnMinneapolisDispatchOffice',
    'MnNICEJoin', 'REED_JOINED_ICE', cinematic?['N2_JO_SEARCH_STARTED']:[], {automatic:true,
      via:cinematic?['MnNICEJoinRight','MnN2SouthJoinLeft','MnN2SouthJoinRight']:['MnNICEJoinRight']});
  stage(3, 'cargo', 'Cut the cargo feed', 'MnIceCargoBasement', 'MnNICEBreaker', 'ICE_CARGO_FEED_OFF');
  stage(3, 'card', 'Ask Ada for the Card Key', 'MnIceRecords', 'MN_ICE_HQ_ADA', 'ICE_HQ_CARD_RECEIVED');
  for (const door of ['RETURN', 'OPERATIONS']) {
    stage(3, 'door-' + door.toLowerCase(), 'Open the ' + door + ' shutter', 'MnIceOperations', 'MnIceHQDoor' + door,
      'ICE_HQ_DOOR_' + door, ['ICE_HQ_CARD_RECEIVED'], {items:['CARD_KEY'], category:'alternate'});
  }
  stage(3, 'relay', 'Challenge Reed at the relay', 'MnIceRelayFloor', 'MN_NICE_RELAY_REED', 'REED_RELAY_DEFEATED');
  stage(3, 'holding', 'Cut power to the cell', 'MnIceRelayFloor', 'MnNICEHolding',
    'ICE_HOLDING_POWER_OFF', ['REED_RELAY_DEFEATED', 'ICE_CARGO_FEED_OFF']);
  const office = 'MnMinneapolisDispatchOffice';
  stage(3, 'enforcer', 'Defeat the Dispatch enforcer', office, 'MN_ICE_ENFORCER', 'ICE_ENFORCER_DEFEATED', [badgeFlags[1]]);
  stage(3, 'rescue', 'Free Ellis at the cell latch', office, 'MnMPCellLatch',
    'ICE_CAPTIVE_RESCUED', ['ICE_HOLDING_POWER_OFF', 'ICE_ENFORCER_DEFEATED']);
  stage(3, 'dispatch-sketch', 'Read the sketch on the Dispatch desk at (9, 11)', office,
    'MnMPDispatchCopy', 'DISPATCH_NOTE', ['ICE_CAPTIVE_RESCUED', 'ICE_HOLDING_POWER_OFF', 'ICE_ENFORCER_DEFEATED']);
  if (cinematic) scene(3,'ellis-reunion','Return to Minneapolis and reunite Ellis and Jo',
    'MnMinneapolis','MnN2SouthMetroEntry','N2_ELLIS_REUNION',['ICE_CAPTIVE_RESCUED','N2_JO_MET'],
    {via:['MnN2SouthMetroRescued','MnN2SouthReunite','MnN2SouthReuniteActed']});
  badge(3, 'Minneapolis');
  if(cinematic) scene(4,'mina-tip','A runner directs you to Mina at Union Depot','MnStPaul',
    'MnN2SouthStPaulEntry','N2_MINA_MET',['ICE_CAPTIVE_RESCUED','DISPATCH_NOTE','N2_JO_MET'],
    {via:['MnN2SouthMinaTip']});

  const station = 'MnStPaulUnionDepot';
  stage(4, 'courier', 'Show the sketch to the Union Depot courier', station, 'MN_ST_PAUL_DEPOT_COURIER',
    'COURIER_DEFEATED', ['DISPATCH_NOTE']);
  stage(4, 'reed', 'Challenge Reed at Union Depot', station, 'MN_ARC_SP_REED',
    'REED_STPAUL_DEFEATED', ['COURIER_DEFEATED'], {via:['MnArcSPBattle']});
  stage(4, 'manifest', 'Get the flood date from Mina', station, 'MN_NSTP_MINA',
    'DEEP_BORE_MANIFEST_READ', ['COURIER_DEFEATED', 'REED_STPAUL_DEFEATED'],
    {via:['MnSurveyMinaReturn', 'MnFlowMinaOfferDate']});
  badge(4, 'StPaul');
  const fair = 'MnStateFairgrounds', prize = 'MnFairPrizeClerk', oldPrize = 'MnFestivalPrizeOld';
  const fairScripts = rooms.get(fair).scripts;
  const expandedFair = fairScripts[prize].some(step => step.condition === 'false / no' && step.target === oldPrize);
  const stamps = ['FAIR_BARN_STAMP', 'FAIR_DAIRY_STAMP', 'FAIR_MIDWAY_STAMP'];
  if (expandedFair) {
    assert.deepEqual(branchFlags(fairScripts[prize], 'false / no', oldPrize), ['EVENT_MN_FAIR_PRIZE_CLAIMED']);
    assert.deepEqual(branchFlags(fairScripts[oldPrize], 'false / no', 'MnFairPrizeNeed'), stamps.map(flagId));
    stage(5, 'fair', 'Collect three State Fair stamps for the Rare Candy', fair, prize,
      'FAIR_PRIZE_CLAIMED', stamps, {category:'optional', via:[oldPrize]});
    const games = ['FAIR_ROAST', 'FAIR_HERD', 'FAIR_SKY', 'FAIR_ENCORE'];
    const blueReq = ['FAIR_PRIZE_CLAIMED', 'FAIR_CROP_ART', 'FAIR_GAME_PRIZE', ...games.slice(0,3),
      'FAIR_RING_DEFEATED', 'FAIR_JUNIOR_DEFEATED', 'FAIR_ENCORE'];
    assert.deepEqual(branchFlags(fairScripts.MnFairBalloonKid, 'false / no', 'MnFestivalBalloonOld'),
      games.map(flagId));
    assert.deepEqual(fairScripts[prize].filter(step =>
      step.condition === 'false / no' && step.predicate?.flag).map(step => step.predicate.flag), blueReq.map(flagId));
    stage(5, 'fair-crop-art', 'Identify the two crop-art panels with the north volunteer', fair,
      'MnFairNorthVolunteer', 'FAIR_CROP_ART', [],
      {category:'optional', via:['MnFestivalCropA','MnFestivalCropB','MnFestivalCropDone']});
    stage(5, 'fair-family-photo', 'Complete Corn Roast, Hay Slide, Sky Wheel and the Grandstand encore; meet the balloon girl',
      fair, 'MnFairBalloonKid', 'FAIR_FAMILY', games, {category:'optional'});
    stage(5, 'fair-blue-ribbon', 'Finish the passport, crop art, ring toss, three games, two show-ring trainers and encore for the Blue Ribbon (PP Up)',
      fair, prize, 'FAIR_BLUE_RIBBON', blueReq, {category:'optional'});
  } else {
    stage(5, 'fair', 'Collect three State Fair stamps for the prize', fair, prize,
      'FAIR_PRIZE_CLAIMED', stamps, {category:'optional'});
  }
  if (cinematic) {
    north(5,'sera','Meet Sera and hear her radio warning','MnStCloud','Arrival',
      ['REED_WORKER_RELEASED','SERA_RADIO_SENT'],['REED_STPAUL_DEFEATED']);
    stage(5,'sera-retry','Speak to Sera if the radio handoff was missed','MnStCloud','MN_ARC_SC_SERA',
      'REED_WORKER_RELEASED',['REED_STPAUL_DEFEATED'],{category:'alternate',via:['MnArcSCScene']});
  } else stage(5, 'sera', 'Meet Sera outside the station', 'MnStCloud', 'MN_ARC_SC_SERA',
    'REED_WORKER_RELEASED', ['REED_STPAUL_DEFEATED'], {via:['MnArcSCScene']});
  badge(5, 'StCloud');
  if (cinematic && rooms.get('MnStCloudGym').scripts.MnQFlySavenGift) {
    stage(5,'fly-handoff','Saven hands you HM Fly with the Wind Badge. Teach it to a compatible partner, then choose Fly in the party menu outdoors.',
      'MnStCloudGym','MnQFlySavenGift',[],[badgeFlags[4]],{automatic:true});
    stage(6,'fly-recovery','A Wind Badge owner missing HM Fly receives the spare by travel mail on arrival.',
      'MnBrainerd','MnQFlyMnBrainerdEntry0',[],[badgeFlags[4]],{category:'alternate',automatic:true});
  }
  if(cinematic) north(6,'brainerd-crisis','The stranded survey boat reveals a new crisis','MnBrainerd','Crisis',
    ['N2_BRAINERD_CRISIS','BRAINERD_REPORT'],[badgeFlags[4]]);
  badge(6, 'Brainerd');
  if(cinematic) {
    north(7,'brainerd-expedition','The ranger sends you toward Leech Lake','MnBrainerd','Expedition',
      ['N2_NORTH_EXPEDITION','BRAINERD_REPORT'],[badgeFlags[5]]);
    north(7,'leech-handoff','Elle describes an ICE truck and directs you to Bemidji','MnLeechLake','Arrival',
      'N2_LEECH_HANDOFF',[badgeFlags[5]]);
    north(7,'itasca-request','Mina sends you to the headwaters keeper','MnBemidji','Request','N2_ITASCA_REQUEST',[badgeFlags[5]]);
  }

  stage(7, 'ranger', 'Ask the Brainerd ranger for the lake date', 'MnBrainerd', 'MN_BRAINERD_RANGER',
    'BRAINERD_REPORT', [badgeFlags[5]], {category:'optional'});
  if(cinematic) {
    north(7,'itasca','Hear the headwaters keeper’s eyewitness statement','MnLakeItasca','Arrival',
      ['HEADWATERS_READING','N2_ITASCA_WITNESSED'],['N2_ITASCA_REQUEST'],{choices:['MN_ITASCA_OBSERVER']});
    stage(7,'itasca-gauge','Inspect the old gauge as optional corroboration','MnLakeItasca','MN_ITASCA_MARKER',
      'HEADWATERS_READING',[],{category:'optional',via:['MnFlowItascaCopy']});
    north(7,'proof','Return to Mina with the eyewitness statement','MnBemidji','Signed',
      'SURVEY_PROVEN',['N2_ITASCA_WITNESSED'],{choices:['MN_BEMIDJI_OFFICER'],via:[N('MnBemidji','OfficerProof')]});
  } else {
    stage(7, 'itasca', 'Read the bridge gauge or ask a witness at Lake Itasca', 'MnLakeItasca', 'MN_ITASCA_MARKER',
      'HEADWATERS_READING', [], {via:['MnFlowItascaCopy'],
        choices:['MN_ITASCA_MARKER', 'MN_ITASCA_OBSERVER', 'MN_ITASCA_TRAIL_WALKER']});
    stage(7, 'proof', 'Compare reports with the Bemidji field officer', 'MnBemidji', 'MN_BEMIDJI_OFFICER',
      'SURVEY_PROVEN', ['HEADWATERS_READING'], {via:['MnSurveyProof']});
  }
  const witnesses = ['ICE_CAPTIVE_RESCUED', 'DISPATCH_NOTE', 'COURIER_DEFEATED', 'REED_STPAUL_DEFEATED',
    'DEEP_BORE_MANIFEST_READ', 'REED_WORKER_RELEASED'];
  stage(7, 'report', 'Get the signed headwaters report', 'MnBemidji', 'MnSurveyWitnesses',
    'HEADWATERS_REPORT', ['SURVEY_PROVEN', ...witnesses], {via:['MN_BEMIDJI_OFFICER']});
  for (const [id, map, script] of [['mina', station, 'MnSurveyMinaSigns'], ['sera', 'MnStCloud', 'MnSurveySeraSigns']]) {
    stage(7, 'report-' + id, 'Finish a pending report with the last witness', map, script,
      'HEADWATERS_REPORT', ['SURVEY_PROVEN', ...witnesses], {category:'alternate'});
  }
  badge(7, 'Bemidji');
  assert.deepEqual(stages.at(-1).requires, [badgeFlags[5], flagId('GYM_7_COURT_OPEN'),...(cinematic?[flagId('HEADWATERS_REPORT')]:[])], 'Unexpected Orlis check');
  if(cinematic) {
    north(8,'rail-warning','A railway keeper intercepts the first Bemidji approach','MnR09C00R01','Arrival',
      'N2_RAIL_WARNING',[badgeFlags[6],'HEADWATERS_REPORT']);
    for(const map of ['MnR09C00R00','MnR09C01R00'])
      north(8,'rail-warning-'+map.toLowerCase(),'The keeper repeats the warning on an alternate railway approach',map,'Arrival',
        'N2_RAIL_WARNING',[badgeFlags[6],'HEADWATERS_REPORT'],{category:'alternate'});
    north(8,'nell-warning','Nell asks you to rescue Finn and the trapped mining crew','MnR09Cave1F','Arrival',
      'N2_NELL_WARNING',[badgeFlags[6],'HEADWATERS_REPORT']);
  }

  stage(8, 'foreman', 'Challenge the foreman inside the Route 9 cave', 'MnR09Cave1F', 'MN_R09_DEPOT_FOREMAN',
    'DEPOT_FOREMAN_DEFEATED', [badgeFlags[6], 'HEADWATERS_REPORT']);
  stage(8, 'mine', 'Enter the mine from the cave', 'MnR09Cave1F', 'MnNDrillPublicTiles',
    [], ['DEPOT_FOREMAN_DEFEATED']);
  if(cinematic) north(8,'mine-crew','The trapped worker explains the drill shutdown steps','MnIronDrillApproach','Arrival',
    'N2_MINE_CREW',['DEPOT_FOREMAN_DEFEATED']);
  stage(8, 'haul', 'Release haulage pressure', 'MnIronHaulage', 'MnIronPressureHAUL', 'IRON_HAUL_PRESSURE_OFF');
  stage(8, 'vent', 'Release ventilation pressure', 'MnIronVentilation', 'MnIronPressureVENT', 'IRON_VENT_PRESSURE_OFF');
  stage(8, 'sump', 'Pass through the sump', 'MnIronSump', 'MnIronSumpGate',
    [], ['IRON_HAUL_PRESSURE_OFF', 'IRON_VENT_PRESSURE_OFF']);
  stage(8, 'feed', 'Isolate the drill feed', 'MnIronPumpGallery', 'MnNDrillGalleryFeed', 'DRILL_FEED_ISOLATED');
  const core = 'MnIronDrillCore';
  stage(8, 'drill-test', 'Witness the drill test', core, 'MnNDrillWitness', 'DRILL_TEST_WITNESSED');
  stage(8, 'mine-reed', 'Challenge Reed at the drill', core, 'MN_NDRILL_REED', 'REED_MINE_DEFEATED');
  stage(8, 'drill', 'Stop the drill', core, 'MnNDrillStop',
    'DRILL_STOPPED', ['DRILL_FEED_ISOLATED', 'REED_MINE_DEFEATED', 'DRILL_TEST_WITNESSED']);
  stage(8, 'meter', 'Recover the meter from Finn', core, 'MN_NDRILL_FINN',
    'MINE_INSTRUMENT_RECOVERED', ['DRILL_STOPPED']);
  if(cinematic) {
    north(8,'rapids-arrival','The Grand Rapids technician leads you to the survey depot','MnGrandRapids','Arrival',
      'N2_RAPIDS_ARRIVAL',['MINE_INSTRUMENT_RECOVERED']);
    north(8,'depot','Read Finn’s meter and trace the shipment to North Bell','MnGrandRapidsSurveyDepot','Arrival',
      ['DEPOT_CLEARED','N2_DULUTH_WITNESS_CALL'],['DEPOT_FOREMAN_DEFEATED','MINE_INSTRUMENT_RECOVERED'],
      {choices:['MN_DEPOT_RECIPIENT']});
    late(8,'ship-brief','The harbor engineer points you to the North Bell','MnDuluth','DuluthCargo',
      'N2_NORTH_BELL_BRIEFED',['DEPOT_CLEARED']);
    late(8,'ship-deck','Board the North Bell and hear the mate’s warning','MnDuluthOreDeck','NorthBellDeck',
      ['N2_NORTH_BELL_DECK_SEEN','N2_NORTH_BELL_BRIEFED'],['DEPOT_CLEARED']);
    scene(8,'ship-guard','Challenge the Team Ice freight guard in the cargo hold','MnDuluthOreHold',
      'MnN2LateFreightDispatch0','N2_NORTH_BELL_GUARD_WON',['DEPOT_CLEARED'],
      {via:['MnN2LateFreightBattle','MnN2LateFreightConfront']});
    scene(8,'ship-manifest','Captain Eero reveals the pumps’ destination','MnDuluthOreHold','MnN2LateFreightCleared',
      ['N2_NORTH_BELL_CLEARED','N2_NORTH_BELL_BRIEFED'],['N2_NORTH_BELL_GUARD_WON'],{via:['MnN2LateFreightBattle']});
    stage(8,'signal','Deliver North Bell’s evidence and send the lighthouse signal','MnDuluthHarborWorkshop','MN_HARBOR_RECEIVER',
      'LIGHTHOUSE_SIGNAL',['DEPOT_CLEARED','N2_NORTH_BELL_CLEARED'],
      {via:['MnN2LateReceiverAccept'],legacy:{anyOf:[flagId('SURVEY_RESTORED'),badgeFlags[7]],replaces:[flagId('N2_NORTH_BELL_CLEARED')]}});
  } else {
    stage(8, 'depot', 'Bring the meter to the Grand Rapids survey depot', 'MnGrandRapidsSurveyDepot',
      'MN_DEPOT_RECIPIENT', 'DEPOT_CLEARED', ['DEPOT_FOREMAN_DEFEATED', 'MINE_INSTRUMENT_RECOVERED']);
    stage(8, 'signal', 'Send the lighthouse signal from Duluth', 'MnDuluthHarborWorkshop', 'MN_HARBOR_RECEIVER',
      'LIGHTHOUSE_SIGNAL', ['DEPOT_CLEARED']);
  }

  const alert = flagId('RADIO_ICE_ALERT'), clear = flagId('RADIO_ICE_CLEAR');
  const marais = 'MnGrandMarais';
  const briefing = [badgeFlags[6], flagId('LIGHTHOUSE_SIGNAL')];
  const hatch = spatial.exits.get(station).find(e => e.script === 'MnRadioHatch');
  assert.ok(hatch && [...briefing, alert].every(f => hatch.requires.includes(f)), 'Missing west stair guard');
  const alarmScript=cinematic?'MnN2LateMaraisAlert':'MnRadioAlert';
  const until = branchFlags(rooms.get(marais).scripts[alarmScript], 'true / yes', 'MnRadioEnd');
  assert.ok(rooms.get(marais).scripts.MN_RADIO_JOSIE.some(s => s.target === alarmScript));
  stage(8, 'radio-alert', 'Hear the false warning in Grand Marais', marais, alarmScript,
    alert, briefing, {automatic:true, until, choices:['MN_RADIO_JOSIE']});
  function flight(id, title, map, script, offer) {
    const room = rooms.get(map);
    const actor = room.objects.find(o => o.script === script);
    const jump = room.scripts[offer]?.find(s => s.kind === 'map transition' && !s.dynamic);
    const steps = room.scripts[script];
    assert.ok(actor && jump?.toView && steps.some(s => s.target === offer), 'Missing radio flight ' + offer);
    const until = steps.filter(s => s.condition === 'true / yes' && s.target !== offer).map(s => s.predicate.flag);
    const requires = steps.filter(s => s.condition === 'false / no').map(s => s.predicate.flag);
    assert.ok(briefing.every(f => requires.includes(f)), 'Missing flight guard '+offer);
    stage(8, 'radio-flight-' + id, title, map, script, [], requires, {category:'alternate', until,
      flight:{from:room.view, to:jump.toView, kind:'flight', actor:actor.id, position:[actor.x, actor.y],
        script:offer, at:jump.at, landing:[jump.x, jump.y]}});
  }
  flight('south', 'Fly to St. Paul with Lena at the Grand Marais clinic', marais,
    'MN_RADIO_JOSIE', 'MnRadioFlightSouth');
  if(cinematic) late(8,'depot-arrival','Mina points out the newly opened west mail stairs',station,'Depot',
    'N2_DEPOT_INTRO_SEEN',['RADIO_ICE_ALERT']);
  stage(8, 'radio-hatch', 'Take the west stairs in Union Depot', station, hatch.script,
    [], hatch.requires, {automatic:true, until:hatch.until});
  const vault = 'MnDepotVault', exchange = 'MnDepotExchange';
  if(cinematic) late(8,'sorting-cue','The sorting clerk explains lift A, B, C and D','MnDepotSorting','Sorting',
    'N2_SORTING_SEEN',['RADIO_ICE_ALERT']);
  stage(8, 'radio-pass', 'Take A through the sorting annex, then B to challenge Pax', vault,
    'MN_RADIO_PAX', 'RADIO_ICE_PASS', [], {wing:'east'});
  stage(8, 'radio-rook', 'Return to Sorting and take C to challenge Rook', exchange,
    'MN_RADIO_ROOK', 'RADIO_ICE_ROOK', ['RADIO_ICE_PASS'], {wing:'east'});
  stage(8, 'radio-power', 'Use the exchange breaker to restore power', exchange,
    'MnRadioBreaker', 'RADIO_ICE_POWER', ['RADIO_ICE_PASS','RADIO_ICE_ROOK'], {wing:'east'});
  stage(8, 'radio-medic', 'Ask the exchange nurse for a one-time heal', exchange,
    'MN_RADIO_MEDIC', 'RADIO_ICE_MEDIC', ['RADIO_ICE_POWER'], {category:'optional'});
  const line = 'MnIceLineRoom', studio = 'MnIceStudio', tower = 'MnIceTransmitter';
  stage(8, 'radio-guard', 'Defeat Dax in the line room', line, 'MN_RADIO_DAX', 'RADIO_ICE_GUARD', ['RADIO_ICE_POWER']);
  if(cinematic) late(8,'studio-cue','A technician explains the recording and console order',studio,'Studio',
    'N2_STUDIO_SEEN',['RADIO_ICE_ALERT']);
  stage(8, 'radio-tech', 'Defeat Tova in the studio', studio, 'MN_RADIO_TOVA', 'RADIO_ICE_TECH', ['RADIO_ICE_GUARD']);
  stage(8, 'radio-middle', 'Start with the middle switch', studio, 'MnRadioMiddle',
    'RADIO_ICE_FIRST', ['RADIO_ICE_TECH']);
  stage(8, 'radio-right', 'Press the right switch next', studio, 'MnRadioRight',
    'RADIO_ICE_SECOND', ['RADIO_ICE_TECH', 'RADIO_ICE_FIRST']);
  stage(8, 'radio-tune', 'Finish with the left switch', studio, 'MnRadioLeft',
    'RADIO_ICE_TUNED', ['RADIO_ICE_TECH', 'RADIO_ICE_SECOND']);
  stage(8, 'radio-feed', 'Connect the dam keeper at the recorder', studio, 'MnRadioMaster',
    'RADIO_ICE_FEED', ['RADIO_ICE_GUARD', 'RADIO_ICE_TECH', 'RADIO_ICE_TUNED']);
  stage(8, 'radio-parcel', 'Collect the Hyper Potion in the rings', 'MnDepotRings',
    'MnRadioParcel', 'RADIO_ICE_PARCEL', [], {category:'optional'});
  if(cinematic) late(8,'yard-cue','The yard porter explains the train token and the west rail','MnDepotYard','Yard',
    'N2_YARD_SEEN',['RADIO_ICE_FEED']);
  stage(8, 'radio-token', 'Reach the east uplink through the rings and defeat Moss', 'MnDepotUplink',
    'MN_RADIO_MOSS', 'RADIO_ICE_TOKEN', ['RADIO_ICE_FEED'], {wing:'east'});
  stage(8, 'radio-train', 'Return to the yard and use the token to move the train', 'MnDepotYard',
    'MnRadioShunt', 'RADIO_ICE_TRAIN', ['RADIO_ICE_TOKEN']);
  if(cinematic) late(8,'tower-cue','The technician points out Bell and the live microphone',tower,'Tower',
    'N2_TRANSMITTER_SEEN',['RADIO_ICE_FEED','RADIO_ICE_TRAIN']);
  stage(8, 'radio-bell', 'Defeat Bell at the transmitter', tower, 'MN_RADIO_BELL',
    'RADIO_ICE_BELL', ['RADIO_ICE_FEED','RADIO_ICE_TRAIN']);
  stage(8, 'radio-clear', 'Broadcast the all clear at the microphone', tower, 'MnRadioMic',
    'RADIO_ICE_CLEAR', ['RADIO_ICE_BELL', 'RADIO_ICE_FEED'], cinematic ? {via:['MnN2LateRadioMicAct','MnN2LateRadioMicFallback']} : {});
  flight('north', 'Ask the pilot outside Union Depot to fly back to Grand Marais', 'MnStPaul',
    'MN_ST_PAUL_DEPOT_PASSENGER', 'MnRadioFlightNorth');

  if(cinematic) {
    late(8,'gale-handoff','Gale redirects you to the real water emergency at Cedar Tackle',marais,'GaleHandoff',
      'N2_GALE_RESCUE_HANDOFF',['RADIO_ICE_CLEAR']);
    for(const [map,name] of [['MnMaraisCedarApproach','CedarApproach'],['MnBoundaryWaters','BoundaryApproach']])
      late(8,'gale-'+name.toLowerCase(),'A ranger repeats Gale’s rescue handoff',map,name,'N2_GALE_RESCUE_HANDOFF',
        ['RADIO_ICE_CLEAR'],{category:'alternate'});
  }
  const shelter = 'MnBoundaryWatersSurveyShelter';
  stage(8, 'radio-shelter', 'Ask the assistant or check the radio at Cedar Tackle for a missed alert', shelter,
    'MnRadioAlert', alert, briefing, {category:'alternate', until,
      choices:['MN_SURVEY_CHIEF','MN_BOUNDARY_SURVEY_RECEIVER','MN_BOUNDARY_SURVEY_ASSISTANT']});
  const clearance = {anyOf:hatch.until, replaces:[clear]};
  if(cinematic) late(8,'cedar-cue','The assistant reveals there is machinery beneath the shop',shelter,'Cedar',
    'N2_CEDAR_INTRO_SEEN',['RADIO_ICE_CLEAR']);
  stage(8, 'chief', 'Challenge Hale at Cedar Tackle after the all clear', shelter, 'MN_SURVEY_CHIEF',
    'SURVEY_CHIEF_DEFEATED', ['LIGHTHOUSE_SIGNAL', clear], {legacy:clearance});
  if(cinematic) {
    scene(8,'cedar-latch','Ivy calls for help and the assistant reveals the hidden stair',shelter,
      'MnShelterBoatOnAir',['BASIN_LATCH','ARC_LINK_SENT'],['SURVEY_CHIEF_DEFEATED',clear],
      {via:['MnN2LateCedarLegacyDispatch0','MnShelterBoat','MN_BOUNDARY_SURVEY_RECEIVER','MnN2LateCedarAssistantReveal','MnN2LateCedarRevealFallback']});
    stage(8,'link','Use the old paddle-rack action if a previous save still needs it',shelter,
      'MnCedarPaddles','ARC_LINK_SENT',['BASIN_LATCH',clear],
      {category:'alternate',legacy:clearance,via:['MnCedarLatch','MnCedarSlide']});
  } else {
    stage(8, 'cedar-latch', 'Hear the rescue call after Hale. Use the receiver if the call is still pending.',
      shelter, 'MnShelterBoat', 'BASIN_LATCH', ['SURVEY_CHIEF_DEFEATED', clear],
      {legacy:clearance, via:['MN_SURVEY_CHIEF', 'MnBoundarySurveyChiefAfter', 'MN_BOUNDARY_SURVEY_RECEIVER']});
    stage(8, 'link', 'Inspect the rack at Cedar Tackle and pull the short paddle', shelter,
      'MnCedarPaddles', 'ARC_LINK_SENT', ['BASIN_LATCH', clear],
      {legacy:clearance, via:['MnCedarLatch','MnCedarSlide']});
  }
  stage(8, 'hatch', 'Take the stairs revealed when the paddle rack moves', shelter, 'MnArcShelterHatch',
    [], ['ARC_LINK_SENT',clear], {legacy:clearance});
  const landing = 'MnBoundaryLanding', reservoir = 'MnBoundaryReservoir', maze = 'MnBoundaryCrossing';
  const basin = {until:hatch.until};
  if(cinematic) late(8,'landing-cue','Worker describes the sluice, trapped fish and northwest stairs',landing,'Landing',
    'N2_LANDING_SEEN',['RADIO_ICE_CLEAR','ARC_LINK_SENT']);
  stage(8, 'basin-guard', 'Defeat Grit on the Landing', landing, 'MN_BASIN_GUARD', 'BASIN_GUARD', [], basin);
  stage(8, 'basin-worker', 'Speak to the worker to open the west gate', landing, 'MN_BASIN_WORKER',
    'BASIN_WORKER', ['BASIN_GUARD'], basin);
  stage(8, 'basin-valve', 'Divert the water at the sluice valve', landing, 'MnBasinValve',
    'BASIN_DIVERTED', ['BASIN_WORKER'], basin);
  stage(8, 'basin-rescue', 'Free the trapped Barbelisk', landing, 'MN_BASIN_FISH',
    'BASIN_RESCUE', ['BASIN_DIVERTED'], basin);
  if(cinematic) late(8,'reservoir-cue','Worker describes CUT, START, DRAIN, WINCH and the pilot',reservoir,'Reservoir',
    'N2_RESERVOIR_SEEN',['RADIO_ICE_CLEAR','ARC_LINK_SENT']);
  stage(8, 'basin-watch', 'Take the northwest stairs to the Reservoir and beat Wick', reservoir,
    'MN_BASIN_WATCH', 'BASIN_WATCH', ['BASIN_RESCUE'], basin);
  stage(8, 'basin-cut', 'Isolate the circuit before starting the power', reservoir,
    'MnBasinCut', 'BASIN_ISOLATED', ['BASIN_WATCH'], basin);
  stage(8, 'basin-power', 'Restore power to the pumps', reservoir, 'MnBasinStart',
    'BASIN_POWER', ['BASIN_WATCH','BASIN_ISOLATED'], basin);
  stage(8, 'basin-drain', 'Lower the water at the drain', reservoir,
    'MnBasinDrain', 'BASIN_DRAINED', ['BASIN_POWER'], basin);
  stage(8, 'basin-winch', 'Use the winch to bring the pontoon alongside', reservoir,
    'MnBasinWinch', 'BASIN_PONTOON', ['BASIN_DRAINED'], basin);
  stage(8, 'basin-evac', 'Speak to the pilot, then return to the Landing and take the center stairs', reservoir,
    'MN_BASIN_PILOT', 'BASIN_EVAC', ['BASIN_PONTOON'], basin);
  const channels = {until:[...basin.until, flagId('BASIN_FOREMAN')]};
  stage(8, 'basin-kit', 'Pick up the Hyper Potion on the west side of the Crossing', maze,
    'MnBasinKit', 'BASIN_KIT', [], {category:'optional'});
  if(cinematic) late(8,'crossing-cue','Worker explains the independent river switches and Vale',maze,'Crossing',
    'N2_CROSSING_SEEN',['RADIO_ICE_CLEAR','ARC_LINK_SENT']);
  stage(8, 'basin-west', 'Turn the brass wheel on the west side of the Crossing',
    maze, 'MnBasinWest', 'BASIN_WEST', ['BASIN_EVAC'], channels);
  stage(8, 'basin-east', 'Raise the fish ladder for Barbelisk on the east side of the Crossing',
    maze, 'MnBasinEast', 'BASIN_EAST', ['BASIN_EVAC'], channels);
  stage(8, 'basin-keeper', 'Once both sides are clear, cross the center bridge and challenge Vale',
    maze, 'MN_BASIN_KEEPER', 'BASIN_KEEPER', ['BASIN_WEST','BASIN_EAST'], channels);
  stage(8, 'basin-reedbed', 'Restore the reed bed with the REEDS switch', maze,
    'MnBasinReedbed', 'BASIN_REEDBED', ['BASIN_KEEPER'], channels);
  stage(8, 'basin-lake', 'Use the LAKE switch to divert the channel into the lake', maze,
    'MnBasinLake', 'BASIN_LAKE', ['BASIN_KEEPER','BASIN_REEDBED'], channels);
  stage(8, 'basin-foreman', 'Take the south stairs back to the Landing and face Rusk',
    landing, 'MN_BASIN_FOREMAN', 'BASIN_FOREMAN', ['BASIN_EVAC','BASIN_LAKE'], basin);
  const intake = 'MnBoundaryIntake';
  if(cinematic) late(8,'intake-cue','Ivy explains Kettlurk is trapped and the order of controls',intake,'Intake',
    'N2_INTAKE_SEEN',['RADIO_ICE_CLEAR','ARC_LINK_SENT']);
  stage(8, 'landing', 'Take the stairs past Rusk to the Intake', intake, 'MnArcIntakeEntry',
    'VERDIGRIM_COUNTER_CURRENT', [], {via:['MnVerdigrimExposure']});
  stage(8, 'intake-reed', 'Challenge Reed at the intake', intake, 'MN_ARC_INTAKE_REED',
    'REED_BOUNDARY_DEFEATED', ['ARC_LINK_SENT'], {via:['MnArcFinalBattle']});
  const controls = ['VERDIGRIM_COUNTER_CURRENT', 'REED_BOUNDARY_DEFEATED'];
  stage(8, 'drive', 'Stop the intake drill', intake, 'MnArcIntakeStop',
    'VERDIGRIM_DRILL_STOPPED', [...controls, 'ARC_LINK_SENT']);
  stage(8, 'outlet', 'Close the outlet', intake, 'MnVerdigrimOutlet',
    'VERDIGRIM_OUTLET_CLOSED', [...controls, 'VERDIGRIM_DRILL_STOPPED']);
  stage(8, 'intake', 'Open the clean bypass and release Kettlurk', intake, 'MnVerdigrimBypass',
    cinematic?['SURVEY_RESTORED','KETTLURK_RELEASED']:'SURVEY_RESTORED',
    [...controls, 'VERDIGRIM_DRILL_STOPPED', 'VERDIGRIM_OUTLET_CLOSED']);
  if(cinematic) late(8,'harbor-restored','The harbor has recovered and Norek reopens the Gym','MnDuluth','HarborThanks',
    'N2_HARBOR_RESTORED_SEEN',['SURVEY_RESTORED']);
  badge(8, 'Duluth');

  if(cinematic) late(9,'ely-arrival','The Ely ranger directs you to League registration','MnEly','ElyArrival',
    'N2_ELY_ARRIVAL_SEEN',['SURVEY_RESTORED','GYM_8_DEFEATED'],{via:['MnN2LateElyArrivalFallback','MnN2LateEinoArrival']});
  stage(9, 'league', 'Register in Ely', 'MnLeagueLobby', 'MnElyRegister',
    'LEAGUE_RUN_ACTIVE', [...badgeFlags, 'SURVEY_RESTORED']);
  for (const [run, suffix] of ['Room1', 'Room2', 'Room3', 'Room4', 'Champion'].entries()) {
    const map = 'MnLeague' + suffix;
    stage(9, 'league-' + (run+1), 'League battle ' + (run+1), map, map + 'Challenge',
      [], ['LEAGUE_RUN_ACTIVE'], {run});
  }
  stage(9, 'champion', 'Record the title in the Hall of Fame', 'MnLeagueHallOfFame', 'MnElyRecordVictory',
    'LEAGUE_CHAMPION', ['LEAGUE_RUN_ACTIVE'], {run:5});

  const optional = {category:'optional'};
  // Authored local adventures are opt-in and do not qualify the badge route.
  if (rooms.get('MnGrandRapidsLoggingMuseum')?.scripts.MnWqnMillAccept) {
    const museum='MnGrandRapidsLoggingMuseum', mill='MnGrandRapidsRiverLibrary';
    stage(7,'wqn-mill-start','Accept Arlo’s apprentice test',museum,'MnGrandRapidsLoggingMuseumTalk1','WQN_MILL_START',[],{...optional,via:['MnWqnMillAccept']});
    stage(7,'wqn-mill-note','Read the river library’s working mill notebook',mill,'MnGrandRapidsRiverLibraryRead0','WQN_MILL_NOTE',['WQN_MILL_START'],{...optional,via:['MnWqnLibraryRead']});
    stage(7,'wqn-mill-wheel','Operate the side gate on the museum wheel model',museum,'MnGrandRapidsLoggingMuseumRead1','WQN_MILL_WHEEL',['WQN_MILL_START','WQN_MILL_NOTE'],{...optional,via:['MnWqnWheelTurn']});
    stage(7,'wqn-mill-battle','Complete Arlo’s optional apprentice battle',museum,'MnGrandRapidsLoggingMuseumTalk1','WQN_MILL_WON',['WQN_MILL_NOTE','WQN_MILL_WHEEL'],{...optional,via:['MnWqnMillBattle']});
    stage(7,'wqn-mill-prize','Join the apprentice book and claim Arlo’s gift',museum,'MnGrandRapidsLoggingMuseumTalk1','WQN_MILL_PRIZE',['WQN_MILL_WON'],{...optional,via:['MnWqnMillPrize']});
    const archive='MnBemidjiHeritageHouse', gate='MnTallTaleForestGate';
    stage(7,'wqn-tale-start','Help the archivist label her grandfather’s drawing',archive,'MN_BEMIDJI_ARCHIVIST','WQN_TALE_START',[],{...optional,via:['MnWqnTaleAccept']});
    stage(7,'wqn-tale-logger','Ask the logger what the three cuts mean',archive,'MN_BEMIDJI_LOGGER','WQN_TALE_MARK',['WQN_TALE_START'],{...optional,via:['MnWqnLoggerTestimony']});
    stage(7,'wqn-tale-gate','Verify the mark at the forest gate',gate,'MnTaleGateAttendant','WQN_TALE_GATE',['WQN_TALE_MARK'],{...optional,via:['MnWqnGateRight']});
    stage(7,'wqn-tale-record','Choose the archive’s display and record the testimony',archive,'MN_BEMIDJI_ARCHIVIST','WQN_TALE_DONE',['WQN_TALE_MARK','WQN_TALE_GATE'],{...optional,via:['MnWqnTaleBoth','MnWqnTaleFact']});
    stage(7,'wqn-tale-prize','Claim the archivist’s gift',archive,'MN_BEMIDJI_ARCHIVIST','WQN_TALE_PRIZE',['WQN_TALE_DONE'],{...optional,via:['MnWqnTalePrize']});
    const house='MnInternationalFallsWarmingHouse', weather='MnInternationalFallsWeatherStation', hut='MnRainyRiverWarmingHut';
    stage(8,'wqn-snow-start','Offer to help Marta check the safe winter route',house,'MnInternationalFallsWarmingHouseTalk0','WQN_SNOW_START',[],{...optional,via:['MnWqnSnowAccept']});
    stage(8,'wqn-snow-gauge','Read the weather station thermometer board',weather,'MnInternationalFallsWeatherStationRead0','WQN_SNOW_GAUGE',['WQN_SNOW_START'],{...optional,via:['MnWqnGaugeRead']});
    stage(8,'wqn-snow-chart','Read the ice chart board',weather,'MnInternationalFallsWeatherStationRead1','WQN_SNOW_CHART',['WQN_SNOW_START'],{...optional,via:['MnWqnChartRead']});
    stage(8,'wqn-snow-hut','Help Ina select a safe route from the warming hut',hut,'MN_SMALL_INTERIOR_RAINY_MITTEN_MENDER','WQN_SNOW_HUT',['WQN_SNOW_GAUGE','WQN_SNOW_CHART'],{...optional,via:['MnWqnMenderSafe']});
    stage(8,'wqn-snow-finish','Return to Marta with Ina’s plan',house,'MnInternationalFallsWarmingHouseTalk0','WQN_SNOW_DONE',['WQN_SNOW_HUT'],{...optional,via:['MnWqnSnowFinish']});
    stage(8,'wqn-snow-prize','Claim Marta’s traveler’s gift',house,'MnInternationalFallsWarmingHouseTalk0','WQN_SNOW_PRIZE',['WQN_SNOW_DONE'],{...optional,via:['MnWqnSnowPrize']});
    const splitQ='MnR11SplitRockLighthouseQuarters', split='MnR11SplitRockLighthouse', splitL='MnR11SplitRockLighthouseLantern', marais='MnGrandMaraisLighthouseLantern', artist='MnGrandMaraisArtistHouse';
    stage(6,'wqn-light-start','Accept Leif’s two lighthouse study',splitQ,'MnR11SplitRockLighthouseCaretaker','WQN_LIGHT_START',[],{...optional,via:['MnWqnLightAccept']});
    stage(6,'wqn-light-split','View the open lake from Split Rock’s lantern room',splitL,'MnR11SplitRockLighthouseTelescope','WQN_LIGHT_SPLIT',['WQN_LIGHT_START'],{...optional,via:['MnWqnSplitScope']});
    stage(6,'wqn-light-horn','Test the fog signal model at Split Rock',split,'MnR11SplitRockFogExhibit','WQN_LIGHT_HORN',['WQN_LIGHT_START'],{...optional,via:['MnWqnFogHorn']});
    stage(6,'wqn-light-marais','View the harbor from the Grand Marais beacon',marais,'MnGrandMaraisLighthouseTelescope','WQN_LIGHT_MARAIS',['WQN_LIGHT_START'],{...optional,via:['MnWqnMaraisScope']});
    stage(6,'wqn-light-paint','Help Siv choose the postcard’s composition',artist,'MnGrandMaraisArtistHouseArtist','WQN_LIGHT_DONE',['WQN_LIGHT_SPLIT','WQN_LIGHT_HORN','WQN_LIGHT_MARAIS'],{...optional,via:['MnWqnArtistCliff','MnWqnArtistHarbor']});
    stage(6,'wqn-light-prize','Claim Siv’s beach discovery',artist,'MnGrandMaraisArtistHouseArtist','WQN_LIGHT_PRIZE',['WQN_LIGHT_DONE'],{...optional,via:['MnWqnLightPrize']});
  }
  if(cinematic) {
    scene(5,'fair-welcome','Meet the child and steward at Gate 5',fair,'MnN2OptionalFairEntry',
      'N2_FAIR_WELCOME',[],{...optional,via:['MnN2OptionalFairOffer']});
    stage(5,'fair-chase','Accept the optional runaway Oatlet chase',fair,'MnN2OptionalFairOffer',
      'N2_FAIR_CHASE',[],optional);
    scene(5,'fair-reunion','Follow Oatlet to the actual show ring',fair,'MnN2OptionalFairReunion',
      'N2_FAIR_REUNION',['N2_FAIR_CHASE'],optional);
    scene(7,'mille-welcome','Meet the young angler and learn where to fish','MnMilleLacs','MnN2OptionalMilleEntry',
      'N2_MILLE_WELCOME',[],optional);
    scene(7,'mille-pier','Ask Dot about the optional derby at the pier','MnMilleLacs','MnN2OptionalMillePier',
      'N2_MILLE_PIER',['N2_MILLE_WELCOME'],optional);
    scene(7,'detroit-welcome','Hear the washed-out landing warning','MnDetroitLakes','MnN2OptionalDetroitWest',
      'N2_DETROIT_WELCOME',[],{...optional,choices:['MnN2OptionalDetroitEast','MnN2OptionalDetroitNorth']});
    scene(7,'detroit-patrol','Meet the actual beach warden and opt into the patrol','MnDetroitLakes','MnN2OptionalDetroitPatrol',
      'N2_DETROIT_PATROL',['N2_DETROIT_WELCOME'],optional);
    scene(7,'detroit-dock','Meet the dock angler who teaches Ice Beam','MnDetroitLakes','MnN2OptionalDetroitDock',
      'N2_DETROIT_DOCK',['N2_DETROIT_WELCOME'],optional);
    scene(7,'moorhead-welcome','Meet the co-op delivery worker','MnMoorhead','MnN2OptionalMoorEntry',
      'N2_MOORHEAD_WELCOME',[],optional);
    scene(7,'moorhead-press','Visit the working specialty-ball press','MnMoorhead','MnN2OptionalMoorPress',
      'N2_MOORHEAD_PRESS',['N2_MOORHEAD_WELCOME'],optional);
    scene(8,'falls-welcome','The ranger and worker show the weather station','MnInternationalFalls','MnN2OptionalFallsEntry',
      'N2_FALLS_WELCOME',[],optional);
    stage(8,'falls-weather-register','Opt into the actual Voyageurs circuit at the weather station','MnInternationalFallsWeatherStation',
      'MnInternationalFallsWeatherStationTalk0','BORDER_REPORT',[badgeFlags[6]],{...optional,via:['MnN2OptionalWeatherAccept']});
    scene(8,'manor-arrival','The Aldercrest caretaker explains the haunting','MnDuluthManorHall','MnManorArrival',
      'DULUTH_NELL_INTRO',[],optional);
    stage(8,'manor-organ','Inspect the pipe organ for Iona’s mitten','MnDuluthManorHall','MnManorOrgan',
      'DULUTH_NELL_MITTEN',[],optional);
    scene(8,'manor-gallery','Maren’s apparition draws you to the steamer','MnDuluthManorGallery','MnManorGalleryArrival',
      'DULUTH_NELL_GALLERY',[],optional);
    stage(8,'manor-model','Examine the model steamer for the brass key','MnDuluthManorGallery','MnManorModel',
      'DULUTH_NELL_KEY',[],optional);
    scene(8,'manor-attic','Meet both spirits beside the toy steamer','MnDuluthManorAttic','MnManorAtticArrival',
      'DULUTH_NELL_ATTIC',[],optional);
    stage(8,'manor-reunion','Open the hidden will and resolve both spirits’ story','MnDuluthManorAttic','MnManorToy',
      'DULUTH_NELL_REUNITED',['DULUTH_NELL_MITTEN','DULUTH_NELL_KEY'],optional);
    stage(8,'manor-prize','Claim the Spell Tag with room in the Pack','MnDuluthManorAttic','MnManorClaim',
      'DULUTH_NELL_TAG',['DULUTH_NELL_REUNITED'],{...optional,via:['MnManorToy']});
    scene(10,'stillroot-welcome','Enter the post-League frost grove','MnStillrootGrove','MnN2OptionalStillEntry',
      'N2_STILLROOT_WELCOME',['LEAGUE_CHAMPION'],{category:'postgame'});
    for(const [i,flag,title] of [[0,'TIMBER','Read the fallen log'],[1,'FOOTPRINT','Inspect the tracks'],[2,'MOSS','Inspect the glowing moss']])
      stage(10,'stillroot-clue-'+i,title,'MnStillrootGrove','MnN2OptionalStillClue'+i,'ANCIENT_MIRE_'+flag,
        ['LEAGUE_CHAMPION'],{category:'postgame',via:['MnAncientClue'+i]});
    stage(10,'stillroot-solve','Use the three observed clues to solve the grove mystery','MnStillrootGrove',
      'MnAncientCheckTracks','ANCIENT_MIRE_TRACKS_READ',
      ['LEAGUE_CHAMPION','ANCIENT_MIRE_TIMBER','ANCIENT_MIRE_FOOTPRINT','ANCIENT_MIRE_MOSS'],
      {category:'postgame',via:['MnCupGroveRight']});
    stage(10,'stillroot-capture','Capture Vergloom if desired; leave or retry without closing the mystery','MnStillrootGrove',
      'MN_ANCIENT_MIRE_VERGLOOM','ANCIENT_MIRE_VERGLOOM_CAUGHT',['LEAGUE_CHAMPION','ANCIENT_MIRE_TRACKS_READ'],
      {category:'postgame',via:['MnAncientCaptured']});
    scene(8,'kettle-welcome','A keeper shows where Kettlurk returned','MnDevilsKettle','MnN2OptionalKettleEntry',
      'N2_KETTLE_WELCOME',['SURVEY_RESTORED','KETTLURK_RELEASED'],{...optional,until:[flagId('DEVILS_KETTLE_CAUGHT')]});
    scene(8,'kettle-wake','See Kettlurk’s wake at the pool','MnDevilsKettle','MnN2OptionalKettleWake',
      'N2_KETTLE_WAKE',['SURVEY_RESTORED','KETTLURK_RELEASED'],{...optional,until:[flagId('DEVILS_KETTLE_CAUGHT')]});
    stage(8,'kettle-capture','Capture Kettlurk if desired; retreat leaves a later retry','MnDevilsKettle',
      'MN_DEVILS_KETTLURK','DEVILS_KETTLE_CAUGHT',['SURVEY_RESTORED','KETTLURK_RELEASED'],
      {...optional,via:['MnKettleCaught']});
    late(10,'home-finale','Return home to see the recovered river with Tamarack','MnWinona','Home',
      'N2_HOME_FINALE_SEEN',['LEAGUE_CHAMPION','SURVEY_RESTORED'],{category:'postgame'});
  }
  for (const [chapter, city, photo, previous, badge] of [
    [6, 'Brainerd', 'Lake', 'PRAIRIE', 4],
    [8, 'Duluth', 'Harbor', 'LAKE', 7],
    [9, 'Ely', 'League', 'HARBOR', 8],
    [10, 'Winona', 'Home', 'LEAGUE', null],
  ]) {
    const name = photo.toUpperCase();
    stage(chapter, 'josie-' + photo.toLowerCase(), 'Meet Lena in ' + city, 'Mn' + city,
      'MN_FRIEND_' + (badge ? name : 'WINONA'), 'JOSIE_' + name + '_WON',
      ['JOSIE_' + previous + '_WON', badge ? 'GYM_' + badge + '_DEFEATED' : 'LEAGUE_CHAMPION'],
      {category:badge ? 'optional' : 'postgame', via:['MnJosie' + photo + 'Actors', 'MnJosie' + photo + 'Victory']});
  }
  stage(7, 'observations', 'Report three Route 19 observations', 'MnDetroitLakesRangerCabin', 'MN_DETROIT_LAKE_RANGER',
    'LAKE_OBSERVATIONS_REWARDED', [badgeFlags[5], 'LAKE_OBSERVATION_01', 'LAKE_OBSERVATION_02', 'LAKE_OBSERVATION_03'], optional);
  stage(7, 'levee', 'Report three Route 16 wins in Moorhead', 'MnMoorhead', 'MN_MOORHEAD_LEVEE_HELPER',
    'PRAIRIE_CIRCUIT_REWARDED', ['R16_TRAINER_01', 'R16_TRAINER_04', 'R16_TRAINER_09'], optional);
  stage(7, 'shore', 'Report three sightings on Route 18', 'MnR18C00R00', 'MN_R18_DOCK_RANGER',
    'SHORE_WATCH_REWARDED', [badgeFlags[5], 'SHORE_WATCH_01', 'SHORE_WATCH_02', 'SHORE_WATCH_03'], optional);
  stage(7, 'derby', 'Enter the Mille Lacs derby', 'MnMilleLacs', 'MnLakeJudge', 'LAKE_DERBY', [], optional);
  const falls = 'MnInternationalFallsPokecenter1F';
  stage(8, 'border', 'Register with the International Falls ranger', falls, 'MN_FALLS_RANGER',
    'BORDER_REPORT', [badgeFlags[6]], {...optional, via:['MnFallsRegister']});
  const start = rooms.get('MnR20C00R00').scripts.MnVoyageursStartLane;
  if (start) {
    stage(9, 'crossing', 'Enter Route 20 eastbound from Rainy River', 'MnR20C00R00', 'MnVoyageursStartLane',
      'FALLS_VOYAGEURS_STARTED', ['BORDER_REPORT'], optional);
  }
  stage(9, 'arrival', 'Arrive eastbound at Boundary Waters from Route 20', 'MnBoundaryWaters', 'MnFallsArrivalQualify',
    'FALLS_VOYAGEURS_ARRIVAL', [...badgeFlags, 'BORDER_REPORT', 'LIGHTHOUSE_SIGNAL', ...(start ? ['FALLS_VOYAGEURS_STARTED'] : [])],
    {...optional, via:start ? ['MnVoyageursFinish'] : []});
  stage(9, 'border-return', 'Return to the ranger in International Falls', falls, 'MN_FALLS_RANGER',
    'BORDER_CIRCUIT_REWARDED', [badgeFlags[6], 'BORDER_REPORT', 'FALLS_VOYAGEURS_ARRIVAL'], optional);
  // Optional second act is only emitted when its real native programs are
  // present. Cup, local legendaries and supper remain separate postgame paths.
  if (rooms.get('MnElyPokecenter1F')?.scripts.MnWatchClinicArrival) {
    const watch={category:'postgame'};
    scene(10,'watch-brief','Meet surveyor Anja after the Hall of Fame','MnElyPokecenter1F','MnWatchClinicArrival','WATCH_BRIEF',['LEAGUE_CHAMPION'],watch);
    stage(10,'watch-dock','Visit Anja at the Boundary Waters west dock','MnBoundaryWaters','MnWatchDockAnja','WATCH_DOCK',['LEAGUE_CHAMPION'],{...watch,via:['MnWatchDockAnjaVisibility','MnWatchDockStart']});
    stage(10,'watch-net','Untie the old net anchor','MnBoundaryWaters','MnWatchNet','WATCH_NET',['WATCH_DOCK'],{...watch,via:['MnWatchNetVisibility']});
    stage(10,'watch-fish','Release Barbelisk into the lake','MnBoundaryWaters','MnWatchBarbelisk','WATCH_FISH',['WATCH_NET'],{...watch,via:['MnWatchFishSwimFinish']});
    stage(10,'watch-fen','Meet Anja at Layered Fen','MnLayeredFen','MnWatchFenAnja','WATCH_FEN',['WATCH_FISH'],{...watch,via:['MnWatchFenAnjaVisibility','MnWatchFenStart']});
    stage(10,'watch-north','Remove the north marker cord','MnLayeredFen','MnWatchNorthMarker','WATCH_NORTH',['WATCH_FEN'],{...watch,via:['MnWatchNorthMarkerVisibility']});
    stage(10,'watch-east','Remove the east marker cord','MnLayeredFen','MnWatchEastMarker','WATCH_EAST',['WATCH_FEN'],{...watch,via:['MnWatchEastMarkerVisibility']});
    stage(10,'watch-bird','Watch Loobit return to its nesting lane','MnLayeredFen','MnWatchFenLoobit','WATCH_BIRD',['WATCH_NORTH','WATCH_EAST'],{...watch,via:['MnWatchFenLoobitVisibility','MnWatchFenFlyFinish']});
    stage(10,'watch-grove','Talk to Anja in Stillroot Grove','MnStillrootGrove','MnWatchGroveAnja','WATCH_GROVE',['WATCH_BIRD'],{...watch,via:['MnWatchGroveAnjaVisibility','MnWatchGroveStart']});
    stage(10,'watch-soren','Defeat the collector Soren','MnStillrootGrove','MnWatchSoren','WATCH_SOREN',['WATCH_BIRD'],{...watch,via:['MnWatchSorenVisibility']});
    stage(10,'watch-rescue','Release the trapped grove Loobit','MnStillrootGrove','MnWatchGroveLoobit','WATCH_RESCUED',['WATCH_SOREN'],{...watch,via:['MnWatchGroveFlyFinish']});
    stage(10,'watch-steward','Return to Anja and record the Watershed Steward title','MnStillrootGrove','MnWatchGroveAnja','WATCH_DONE',['WATCH_RESCUED'],{...watch,via:['MnWatchGroveEnd']});
    stage(10,'watch-prize','Claim the Lucky Egg and optional crew ride','MnStillrootGrove','MnWatchGroveAnja','WATCH_GIFT',['WATCH_DONE'],{...watch,via:['MnWatchPrize']});
  }
  stage(10, 'supper', 'Go home for supper', 'MnWinonaHome1F', 'MnWinonaSupper',
    'WINONA_CHAMPION_SUPPER', ['LEAGUE_CHAMPION'], {category:'postgame'});
  stage(10, 'rematch', 'Meet Reed again at St. Cloud Station', 'MnStCloudStation', 'MN_ARC_AFTERMATH_REED',
    'REED_CHAMPION_DEFEATED', ['LEAGUE_CHAMPION'], {category:'postgame'});

  const witness = journeyWitness(rooms, spatial, stages, routes);
  // Neither control at the Crossing should require the other one.
  const west = stages.findIndex(s => s.id === 'basin-west');
  const east = stages.findIndex(s => s.id === 'basin-east');
  const reverse = [...stages];
  [reverse[west],reverse[east]] = [stages[east],stages[west]];
  const alternate = journeyWitness(rooms, spatial, reverse, routes);
  witness.eastFirst = alternate.steps.filter(s => ['basin-east','basin-west','basin-keeper'].includes(s.stage));
  if (witness.complete) assert.ok(alternate.complete, 'Fish ladder cannot be raised first: '+JSON.stringify(alternate.missing));
  for (const road of routes) {
    if (road.category==='optional' && (!witness.complete || witness.visited.includes(road.view)))
      road.category='unclassified';
    for (const gate of road.gates) {
      gate.resolution = stages.find(s=>s.grants.includes(gate.requires[0]))?.id;
      gate.next = gate.toView ?? road.to;
      gate.affectedExits = spatial.exits.get(gate.map).filter(e => !e.dynamic && e.toMap===gate.next)
        .map(e => ({at:[e.x,e.y], to:e.toRoom}));
    }
  }
  const boards = {3:'MN_MP_GYM_SIGN', 5:'MN_ST_CLOUD_GYM', 8:'MnDuluth_GYM_SIGN'};
  for (const [key,script] of Object.entries(boards)) {
    const s = stages.find(s=>s.id==='badge-'+key);
    const city = rooms.get(s.map.slice(0,-3));
    const status = 'MnRescue'+key+'Status';
    const normal = 'MnRescue'+key+'Sign';
    assert.ok(city?.scripts[status] && city.scripts[script] && city.scripts[normal], 'Missing board '+script);
    {
      s.board={map:city.id,script,status,normal,scope:'Leader challenge only. City exits remain open.',
        leads:city.scripts[status].filter(o=>o.predicate?.flag).map(o=>({
          flag:o.predicate.flag, target:o.target, at:o.at,
          resolution:stages.find(stage=>stage.grants.includes(o.predicate.flag))?.id
        }))};
    }
  }
  return {
    kind:'progression', witness,
    scope:{
      chapter:'Recommended order only. Stages 1–8 lead to badges, 9 to Ely and 10 marks postgame activities. Optional menu groups have separate IDs.',
      routes:'Main marks the recommended road. Other approaches and return trips are possible. Exits show local connections. Gates apply only at the listed view tiles in the indicated direction.',
      stages:'Each activity lists local flag prerequisites and effects. Read evidence in the named room for choices, repeated visits and other conditions. Run is the number of completed League battles.',
    },
    routes, stages,
  };
}

// A witness is an ordered walk through installed rooms and authored state
// transitions. It is not a substitute for controller or tile-level evidence.
function journeyWitness(rooms, spatial, stages, routes) {
  const flags = new Set(), steps = [], missing = [];
  const main = new Set(legs.flat());
  const allowed = new Set([...main, 'room-mnirondrillapproach', 'room-mnitascagatehouse', 'room-mngrandmaraisshoregate']);
  // A through route may have optional items but no required interaction.
  for (const transit of ['MnDepotSorting','MnDepotRings'])
    allowed.add(rooms.get(transit).view);
  const objectives = stages.filter(s => s.category === 'required' || s.id === 'door-operations');
  for (const stage of objectives) allowed.add(stage.view);
  const crossings = routes.flatMap(r => r.gates.map(g => ({...g, to:g.toView??r.to})));
  let here = objectives[0].map, wing, wins = 0;
  // Sealed stairs have a passive landing on the reverse trip. Never treat
  // that landing as a trigger, even when the story predicate is satisfied.
  const hatches = new Map([
    ['MnMinneapolisDispatchOffice', ['MnNICEOfficeTiles', 5, 2]],
    ['MnR09Cave1F', ['MnNDrillPublicTiles', 25, 9]],
  ]);
  function unlocked(room) {
    const r = rooms.get(room);
    if (room === 'MnLeagueLobby') {
      const script = 'MnElyRegister';
      const move = r.scripts[script].find(o => o.kind === 'map transition' && !o.dynamic);
      if (!move || !flags.has('EVENT_MN_LEAGUE_RUN_ACTIVE')) return [];
      return [{kind:'registration', script, toRoom:move.destination, toMap:move.toView,
        toX:move.x, toY:move.y, requires:badgeFlags}];
    }
    const league = /^MnLeague(Room[1-4]|Champion)$/.test(room);
    if (!league && !hatches.has(room)) return [];
    const [script,x,y] = hatches.get(room) ?? [room+'RefreshDoor', 4, room==='MnLeagueChampion'?1:2];
    const ops = r.scripts[script] ?? [];
    const gate = ops.find(o => o.condition === 'false / no')?.predicate?.flag;
    const count = ops.find(o => o.predicate?.variable === 'wMnLeagueRun');
    if (!gate || !flags.has(gate) || (league && count?.condition !== 'less than '+wins)) return [];
    let doors;
    if (league) {
      // Arena redesigns move the door pairs. Match the actual next room and
      // its northmost authored exit, never a stale x=4 or passive return pad.
      const n=room==='MnLeagueChampion'?5:Number(room.at(-1));
      const destination=n===5?'MnLeagueHallOfFame':n===4?'MnLeagueChampion':'MnLeagueRoom'+(n+1);
      const forward=r.doors.filter(d=>!d.dynamic&&d.toMap===destination);
      const north=Math.min(...forward.map(d=>d.y));
      assert.ok(r.triggers.some(t=>t.scene==='MAPCALLBACK_TILES'&&t.script===script)&&forward.length,
        'Missing League gate callback or forward warp '+room);
      doors=forward.filter(d=>d.y===north);
    } else doors=r.doors.filter(d=>!d.dynamic&&d.x===x&&d.y===y);
    return doors.map(d => ({
      ...d, kind:'unlocked door', script, requires:[gate], toRoom:d.toMap, toMap:d.toView,
    }));
  }
  // A and B share a sealed sorting annex. The split floors below have
  // separate entrances until the pass or the breaker opens a shortcut.
  const shortcuts = new Map([
    ['MnDepotVault', ['MnRadioVaultDoors', flagId('RADIO_ICE_PASS'), 'MnRadioVaultPass']],
    ['MnDepotExchange', ['MnRadioExchangeDoors', flagId('RADIO_ICE_POWER')]],
  ]);
  function path(target) {
    const key = (id, part) => id + '/' + (part ?? 'main');
    const queue = [{room:here, part:wing, via:[]}], seen = new Set([key(here,wing)]);
    for (const {room,part,via} of queue) {
      if (room === target.map && part === target.wing) return via;
      for (const e of [...spatial.exits.get(room), ...unlocked(room)]) {
        const next = key(e.toRoom,e.toWing);
        if (!e.toRoom || e.dynamic || seen.has(next) || !allowed.has(e.toMap)) continue;
        let shortcut;
        if (part !== e.wing) {
          const [callback,flag,script=callback] = shortcuts.get(room) ?? [];
          if (!flags.has(flag)) continue;
          const r = rooms.get(room);
          const check = r.scripts[script]?.find(s => s.flag === flag && s.action === 'requires/checks');
          assert.ok(check && r.triggers.some(t => t.scene === 'MAPCALLBACK_TILES' && t.script === callback) &&
            (callback === script || r.scripts[callback].some(s=>s.target===script)),
            'Missing shortcut callback ' + script);
          shortcut = {callback, script, flag, at:check.at};
        }
        if (e.requires?.length && ![e.requires].flat().every(f => flags.has(f))) continue;
        if (e.until?.some(f => flags.has(f))) continue;
        if (crossings.some(g => g.map === room && g.to === e.toMap && !g.requires.every(f => flags.has(f)))) continue;
        seen.add(next);
        queue.push({room:e.toRoom,part:e.toWing,via:[...via,{from:room, to:e.toRoom, kind:e.kind,
          requires:e.requires, until:e.until, at:e.x===undefined?undefined:[e.x,e.y],
          landing:[e.toX,e.toY], script:e.script, wing:e.wing, toWing:e.toWing, shortcut}]});
      }
    }
    return null;
  }
  for (const s of objectives) {
    const room = rooms.get(s.map), via = path(s), local = [];
    if (!via) {
      missing.push({from:here,to:s.map,stage:s.id});
      steps.push({stage:s.id,via:null,local,grants:[]});
      continue;
    }
    const missingBefore=missing.length;
    here = s.map;
    wing = s.wing;
    if (s.qualification) {
      const court = s.requires.find(f => f.endsWith('_COURT_OPEN'));
      const checks = branchFlags(room.scripts[s.qualification], 'false / no', s.qualification+'Denied');
      for (const flag of [...checks, court]) {
        const source = Object.entries(room.scripts).find(([,ops]) =>
          ops.some(o => o.action === 'sets' && o.flag === flag));
        const trainer = room.objects.find(o => o.kind === 'OBJECTTYPE_TRAINER' &&
          'EVENT_'+o.script+'_DEFEATED' === flag);
        if (!source && !trainer) { missing.push({stage:s.id,flag}); continue; }
        local.push({flag,script:source?.[0] ?? trainer.script,
          at:source?.[1].find(o => o.flag===flag && o.action==='sets').at,
          trainer:trainer?.id});
        flags.add(flag);
      }
    }
    for (const flag of s.requires) if (!flags.has(flag)) missing.push({stage:s.id,flag});
    for (const flag of s.until ?? []) if (flags.has(flag)) missing.push({stage:s.id,blockedBy:flag});
    if (s.run !== undefined && wins !== s.run) missing.push({stage:s.id,wins});
    if (s.run !== undefined && s.id !== 'champion') {
      const script = s.map+'BattleStart', ops = room.scripts[script] ?? [];
      const battle = ops.find(o => o.kind === 'battle');
      const result = ops.find(o => o.variable === 'wMnLeagueRun' && o.action === 'sets');
      if (!battle || Number(result?.values[0]) !== wins+1 || battle.at >= result.at) missing.push({script});
      else local.push({script, trainer:battle.trainer, at:battle.at, wins:++wins});
    }
    const earned=missing.length===missingBefore?s.grants:[];
    earned.forEach(f => flags.add(f));
    steps.push({stage:s.id, via, local, grants:earned});
  }
  const complete = !missing.length && wins===5 && flags.has('EVENT_MN_LEAGUE_CHAMPION') &&
    badgeFlags.every(f => flags.has(f)) && flags.has('EVENT_MN_SURVEY_RESTORED');
  const visited = new Set(steps.flatMap(s => s.via?.flatMap(e => [rooms.get(e.from).view,rooms.get(e.to).view]) ?? []));
  const skipped = stages.filter(s => !objectives.includes(s)).map(s => s.id);
  return {scope:'Directed rooms, depot wings and script prerequisites, assuming successful interactions and battles. Skipped activities were not needed for this route. No dynamic exits, legacy exemptions or tile-level gameplay simulation.',
    complete, missing, wins, steps, skipped, visited:[...visited], flags:[...flags]};
}
