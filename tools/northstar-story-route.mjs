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
  1: 'Meet Josie, visit the farm and return for the field test.',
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

  const routes = Array.from({length:20}, (_, i) => {
    const number = i + 1, view = 'route-' + number;
    const [chapter, from, to, category] = routeOrder(number, view);
    const maps = world.maps.filter(room => room.view === view).map(room => room.id);
    assert.ok(maps.length, 'Missing road ' + view);
    const gates = maps.flatMap(map => crossing(rooms.get(map), number));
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
      return {number, view, maps, chapter, category, from, to, via:gate, exits:[...exits].sort(), gates, note:notes[number]};
    }
    for (const end of [from, to]) assert.ok(exits.has(end), 'No exit from ' + view + ' to ' + end);
    return {number, view, maps, chapter, category, from, to, exits:[...exits].sort(), gates, note:notes[number]};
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
    stages.push({id, chapter, category, title, map, view:room.view, script, requires, grants, evidence, ...extra});
  }

  function badge(n, town) {
    const map = 'Mn' + town + 'Gym', script = map + 'Leader';
    const scripts = rooms.get(map).scripts;
    const court = 'GYM_' + n + '_COURT_OPEN';
    const prior = n === 1 ? ['DELIVERED_ROCHESTER_PARCEL', 'JOSIE_BLUFF_WON'] : [badgeFlags[n-2]];
    const prefix = 'MnRescue' + n, ready = prefix + 'Ready';
    const via = n === 4 ? ['MnCapitolWon'] : [];
    let legacy, current = [];
    if (scripts[script].some(s => s.branch === 'call' && s.target === ready)) {
      via.push(ready, prefix + 'Court');
      current = branchFlags(scripts[ready], 'false / no', prefix + 'Hold');
      const anyOf = branchFlags(scripts[ready], 'true / yes', prefix + 'Court');
      assert.ok(current.length, 'Missing rescue guard ' + ready);
      if (anyOf.length) legacy = {anyOf, replaces:current};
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
  stage(1, 'trail', 'Meet Josie on Route 1', 'MnR01C00R00', 'MN_FRIEND_TRAIL', 'JOSIE_MET', [],
    {via:['MnJosieTrailPlan']});
  stage(1, 'farm', 'Find Nelson in the farmhouse', 'MnR01Farmhouse', 'MN_FRIEND_NELSON',
    'JOSIE_FARM_VISIT', ['JOSIE_MET'], {via:['MnJosieNelsonActors']});
  stage(1, 'field-test', 'Win two practice battles and challenge Josie', 'MnR01C00R00', 'MN_FRIEND_BLUFF',
    'JOSIE_BLUFF_WON', ['JOSIE_FARM_VISIT'], {via:['MnJosieFarmActors', 'MnJosieFarmVictory'],
      practice:practice && {any:practice.any, of:practice.of}});
  stage(1, 'parcel', 'Deliver the parcel to Ivy', 'MnRochesterPokecenter1F', 'MN_ROCHESTER_RECIPIENT',
    'DELIVERED_ROCHESTER_PARCEL', ['STARTER_RECEIVED', 'R01_PARCEL_RECEIVED'], {via:['MnLifeCut']});
  stage(1, 'clinic-reed', 'Accept Reed’s challenge at the Rochester clinic',
    'MnRochesterPokecenter1F', 'MN_ARC_RC_REED', 'REED_ROCHESTER_DEFEATED',
    ['DELIVERED_ROCHESTER_PARCEL'], {category:'optional', via:['MnArcRCBattle']});
  badge(1, 'Rochester');
  stage(2, 'prairie', 'Challenge Josie on Route 2', 'MnR02C00R00', 'MN_FRIEND_PRAIRIE',
    'JOSIE_PRAIRIE_WON', ['JOSIE_BLUFF_WON', 'GYM_1_DEFEATED'],
    {category:'optional', via:['MnJosiePrairieActors', 'MnJosiePrairieVictory']});
  stage(2, 'notebook', 'Collect a sample for the ink comparison', 'MnMankato', 'MN_MANKATO_NOTEBOOK',
    'PRAIRIE_NOTEBOOK', [], {category:'optional'});
  badge(2, 'Mankato');

  stage(3, 'recruitment', 'See Reed join Team Ice at Rail Dispatch', 'MnMinneapolisDispatchOffice',
    'MnNICEJoin', 'REED_JOINED_ICE', [], {automatic:true, via:['MnNICEJoinRight']});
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
  stage(3, 'rescue', 'Free Ellis and take the sketch', office, 'MnMPCellLatch',
    ['ICE_CAPTIVE_RESCUED', 'DISPATCH_NOTE'], ['ICE_HOLDING_POWER_OFF', 'ICE_ENFORCER_DEFEATED']);
  badge(3, 'Minneapolis');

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
  stage(5, 'sera', 'Meet Sera outside the station', 'MnStCloud', 'MN_ARC_SC_SERA',
    'REED_WORKER_RELEASED', ['REED_STPAUL_DEFEATED'], {via:['MnArcSCScene']});
  badge(5, 'StCloud');
  badge(6, 'Brainerd');

  stage(7, 'ranger', 'Ask the Brainerd ranger for the lake date', 'MnBrainerd', 'MN_BRAINERD_RANGER',
    'BRAINERD_REPORT', [badgeFlags[5]], {category:'optional'});
  stage(7, 'itasca', 'Read the bridge gauge or ask a witness at Lake Itasca', 'MnLakeItasca', 'MN_ITASCA_MARKER',
    'HEADWATERS_READING', [], {via:['MnFlowItascaCopy'],
      choices:['MN_ITASCA_MARKER', 'MN_ITASCA_OBSERVER', 'MN_ITASCA_TRAIL_WALKER']});
  stage(7, 'proof', 'Compare reports with the Bemidji field officer', 'MnBemidji', 'MN_BEMIDJI_OFFICER',
    'SURVEY_PROVEN', ['HEADWATERS_READING'], {via:['MnSurveyProof']});
  const witnesses = ['ICE_CAPTIVE_RESCUED', 'DISPATCH_NOTE', 'COURIER_DEFEATED', 'REED_STPAUL_DEFEATED',
    'DEEP_BORE_MANIFEST_READ', 'REED_WORKER_RELEASED'];
  stage(7, 'report', 'Get the signed headwaters report', 'MnBemidji', 'MnSurveyWitnesses',
    'HEADWATERS_REPORT', ['SURVEY_PROVEN', ...witnesses], {via:['MN_BEMIDJI_OFFICER']});
  for (const [id, map, script] of [['mina', station, 'MnSurveyMinaSigns'], ['sera', 'MnStCloud', 'MnSurveySeraSigns']]) {
    stage(7, 'report-' + id, 'Finish a pending report with the last witness', map, script,
      'HEADWATERS_REPORT', ['SURVEY_PROVEN', ...witnesses], {category:'alternate'});
  }
  badge(7, 'Bemidji');
  assert.deepEqual(stages.at(-1).requires, [badgeFlags[5], flagId('GYM_7_COURT_OPEN')], 'Unexpected Orlis check');

  stage(8, 'foreman', 'Challenge the foreman inside the Route 9 cave', 'MnR09Cave1F', 'MN_R09_DEPOT_FOREMAN',
    'DEPOT_FOREMAN_DEFEATED', [badgeFlags[6], 'HEADWATERS_REPORT']);
  stage(8, 'mine', 'Enter the mine from the cave', 'MnR09Cave1F', 'MnNDrillPublicTiles',
    [], ['DEPOT_FOREMAN_DEFEATED']);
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
  stage(8, 'depot', 'Bring the meter to the Grand Rapids survey depot', 'MnGrandRapidsSurveyDepot',
    'MN_DEPOT_RECIPIENT', 'DEPOT_CLEARED', ['DEPOT_FOREMAN_DEFEATED', 'MINE_INSTRUMENT_RECOVERED']);
  stage(8, 'signal', 'Send the lighthouse signal from Duluth', 'MnDuluthHarborWorkshop', 'MN_HARBOR_RECEIVER',
    'LIGHTHOUSE_SIGNAL', ['DEPOT_CLEARED']);

  const alert = flagId('RADIO_ICE_ALERT'), clear = flagId('RADIO_ICE_CLEAR');
  const marais = 'MnGrandMarais';
  const briefing = [badgeFlags[6], flagId('LIGHTHOUSE_SIGNAL')];
  const hatch = spatial.exits.get(station).find(e => e.script === 'MnRadioHatch');
  assert.ok(hatch && [...briefing, alert].every(f => hatch.requires.includes(f)), 'Missing west stair guard');
  const until = branchFlags(rooms.get(marais).scripts.MnRadioAlert, 'true / yes', 'MnRadioEnd');
  assert.ok(rooms.get(marais).scripts.MN_RADIO_JOSIE.some(s => s.target === 'MnRadioAlert'));
  stage(8, 'radio-alert', 'Hear the false warning in Grand Marais', marais, 'MnRadioAlert',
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
  flight('south', 'Fly to St. Paul with Josie at the Grand Marais clinic', marais,
    'MN_RADIO_JOSIE', 'MnRadioFlightSouth');
  stage(8, 'radio-hatch', 'Take the west stairs in Union Depot', station, hatch.script,
    [], hatch.requires, {automatic:true, until:hatch.until});
  const vault = 'MnDepotVault', exchange = 'MnDepotExchange';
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
  stage(8, 'radio-token', 'Reach the east uplink through the rings and defeat Moss', 'MnDepotUplink',
    'MN_RADIO_MOSS', 'RADIO_ICE_TOKEN', ['RADIO_ICE_FEED'], {wing:'east'});
  stage(8, 'radio-train', 'Return to the yard and use the token to move the train', 'MnDepotYard',
    'MnRadioShunt', 'RADIO_ICE_TRAIN', ['RADIO_ICE_TOKEN']);
  stage(8, 'radio-bell', 'Defeat Bell at the transmitter', tower, 'MN_RADIO_BELL',
    'RADIO_ICE_BELL', ['RADIO_ICE_FEED','RADIO_ICE_TRAIN']);
  stage(8, 'radio-clear', 'Broadcast the all clear at the microphone', tower, 'MnRadioMic',
    'RADIO_ICE_CLEAR', ['RADIO_ICE_BELL', 'RADIO_ICE_FEED']);
  flight('north', 'Ask the pilot outside Union Depot to fly back to Grand Marais', 'MnStPaul',
    'MN_ST_PAUL_DEPOT_PASSENGER', 'MnRadioFlightNorth');

  const shelter = 'MnBoundaryWatersSurveyShelter';
  stage(8, 'radio-shelter', 'Ask the assistant or check the radio at Cedar Tackle for a missed alert', shelter,
    'MnRadioAlert', alert, briefing, {category:'alternate', until,
      choices:['MN_SURVEY_CHIEF','MN_BOUNDARY_SURVEY_RECEIVER','MN_BOUNDARY_SURVEY_ASSISTANT']});
  const clearance = {anyOf:hatch.until, replaces:[clear]};
  stage(8, 'chief', 'Challenge Hale at Cedar Tackle after the all clear', shelter, 'MN_SURVEY_CHIEF',
    'SURVEY_CHIEF_DEFEATED', ['LIGHTHOUSE_SIGNAL', clear], {legacy:clearance});
  stage(8, 'cedar-latch', 'Hear the rescue call after Hale. Use the receiver if the call is still pending.',
    shelter, 'MnShelterBoat', 'BASIN_LATCH', ['SURVEY_CHIEF_DEFEATED', clear],
    {legacy:clearance, via:['MN_SURVEY_CHIEF', 'MnBoundarySurveyChiefAfter', 'MN_BOUNDARY_SURVEY_RECEIVER']});
  stage(8, 'link', 'Inspect the rack at Cedar Tackle and pull the short paddle', shelter,
    'MnCedarPaddles', 'ARC_LINK_SENT', ['BASIN_LATCH', clear],
    {legacy:clearance, via:['MnCedarLatch','MnCedarSlide']});
  stage(8, 'hatch', 'Take the stairs revealed when the paddle rack moves', shelter, 'MnArcShelterHatch',
    [], ['ARC_LINK_SENT',clear], {legacy:clearance});
  const landing = 'MnBoundaryLanding', reservoir = 'MnBoundaryReservoir', maze = 'MnBoundaryCrossing';
  const basin = {until:hatch.until};
  stage(8, 'basin-guard', 'Defeat Grit on the Landing', landing, 'MN_BASIN_GUARD', 'BASIN_GUARD', [], basin);
  stage(8, 'basin-worker', 'Speak to the worker to open the west gate', landing, 'MN_BASIN_WORKER',
    'BASIN_WORKER', ['BASIN_GUARD'], basin);
  stage(8, 'basin-valve', 'Divert the water at the sluice valve', landing, 'MnBasinValve',
    'BASIN_DIVERTED', ['BASIN_WORKER'], basin);
  stage(8, 'basin-rescue', 'Free the trapped Barbelisk', landing, 'MN_BASIN_FISH',
    'BASIN_RESCUE', ['BASIN_DIVERTED'], basin);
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
  stage(8, 'landing', 'Take the stairs past Rusk to the Intake', intake, 'MnArcIntakeEntry',
    'VERDIGRIM_COUNTER_CURRENT', [], {via:['MnVerdigrimExposure']});
  stage(8, 'intake-reed', 'Challenge Reed at the intake', intake, 'MN_ARC_INTAKE_REED',
    'REED_BOUNDARY_DEFEATED', ['ARC_LINK_SENT'], {via:['MnArcFinalBattle']});
  const controls = ['VERDIGRIM_COUNTER_CURRENT', 'REED_BOUNDARY_DEFEATED'];
  stage(8, 'drive', 'Stop the intake drill', intake, 'MnArcIntakeStop',
    'VERDIGRIM_DRILL_STOPPED', [...controls, 'ARC_LINK_SENT']);
  stage(8, 'outlet', 'Close the outlet', intake, 'MnVerdigrimOutlet',
    'VERDIGRIM_OUTLET_CLOSED', [...controls, 'VERDIGRIM_DRILL_STOPPED']);
  stage(8, 'intake', 'Open the clean bypass', intake, 'MnVerdigrimBypass',
    'SURVEY_RESTORED', [...controls, 'VERDIGRIM_DRILL_STOPPED', 'VERDIGRIM_OUTLET_CLOSED']);
  badge(8, 'Duluth');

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
  for (const [chapter, city, photo, previous, badge] of [
    [6, 'Brainerd', 'Lake', 'PRAIRIE', 4],
    [8, 'Duluth', 'Harbor', 'LAKE', 7],
    [9, 'Ely', 'League', 'HARBOR', 8],
    [10, 'Winona', 'Home', 'LEAGUE', null],
  ]) {
    const name = photo.toUpperCase();
    stage(chapter, 'josie-' + photo.toLowerCase(), 'Meet Josie in ' + city, 'Mn' + city,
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
      gate.next = road.to;
      gate.affectedExits = spatial.exits.get(gate.map).filter(e => !e.dynamic && e.toMap===road.to)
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
  const crossings = routes.flatMap(r => r.gates.map(g => ({...g, to:r.to})));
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
    return r.doors.filter(d => !d.dynamic && d.x===x && d.y===y).map(d => ({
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
    if (!via) missing.push({from:here,to:s.map,stage:s.id});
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
    s.grants.forEach(f => flags.add(f));
    steps.push({stage:s.id, via, local, grants:s.grants});
  }
  const complete = !missing.length && wins===5 && flags.has('EVENT_MN_LEAGUE_CHAMPION') &&
    badgeFlags.every(f => flags.has(f)) && flags.has('EVENT_MN_SURVEY_RESTORED');
  const visited = new Set(steps.flatMap(s => s.via?.flatMap(e => [rooms.get(e.from).view,rooms.get(e.to).view]) ?? []));
  const skipped = stages.filter(s => !objectives.includes(s)).map(s => s.id);
  return {scope:'Directed rooms, depot wings and script prerequisites, assuming successful interactions and battles. Skipped activities were not needed for this route. No dynamic exits, legacy exemptions or tile-level gameplay simulation.',
    complete, missing, wins, steps, skipped, visited:[...visited], flags:[...flags]};
}
