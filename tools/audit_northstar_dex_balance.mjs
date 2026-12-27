// Read the effective 2603 native/web parity export and apply already-landed
// 6075a9b5 first-form/lesson delta. Never source changes from official game data.
// The pret Crystal/Emerald ROM-data references inform roles and tier spacing,
// not copied stats/learnsets. Output exact preimage-guarded original species.
import fs from 'node:fs';
import crypto from 'node:crypto';
import path from 'node:path';
const [input, output = 'planning/minnesota/pokemon/dex-balance-20261227.json'] = process.argv.slice(2);
if(!input)throw Error('Usage: node tools/audit_northstar_dex_balance.mjs <verified 2603 pokedex.json> [output]');
const raw=fs.readFileSync(input);const doc=JSON.parse(raw);const prior=JSON.parse(fs.readFileSync('planning/minnesota/pokemon/quality-progression-20261227.json'));
const rows=doc.species; if(rows.length!==225)throw Error('expected 225 active original species');
const byName=new Map(rows.map(s=>[s.identity.name.toUpperCase(),s]));
const fields=['hp','attack','defense','speed','special_attack','special_defense'];
const sum=s=>fields.reduce((n,k)=>n+s[k],0);const copy=o=>JSON.parse(JSON.stringify(o));
for(let p of prior.stats){let s=byName.get(p.species);if(!s)throw Error(p.species);if(!fields.every(k=>s.profile.base_stats[k]===p.before[k]||s.profile.base_stats[k]===p.after[k]))throw Error('stale stat '+p.species);s.profile.base_stats=copy(p.after);}
for(let p of prior.lessons){let s=byName.get(p.species), l=s.profile.level_moves;if(l.some(x=>x[0]===p.after&&x[1]===p.move_id))continue;if(p.before!=null){let x=l.find(x=>x[0]===p.before&&x[1]===p.move_id);if(!x)throw Error('stale lesson '+p.species);x[0]=p.after;}else l.push([p.after,p.move_id]);l.sort((a,b)=>a[0]-b[0]);}
const baseline=copy(rows);
const byId=new Map(rows.map(s=>[s.identity.id,s]));const families=Map.groupBy(rows,s=>s.family);
// Tier decisions per family, not a one-size total or an alteration of rarity.
// Common specialists have attainable lower ceilings, while fossils, starters,
// elite dragons, reserved pseudos and legendaries retain their own tiers.
const targets={
  NIBBIN:[250,350,445], TAPDUCK:[265,365,460], TUSSNIP:[230,310,420], RUSTLEBEE:[255,350,465],
  CRISPIP:[265,460], BRISTUB:[285,455], MAYQUIP:[290,445], TESSLARV:[310,465], CLICKIT:[265,460],
  PIPBOOM:[255,350,460], PODLET:[245,340,450], DEWDANT:[260,450], OATLET:[250,340,455],
  FLAPIP:[245,430], BERRYBOO:[255,445], TOTLIT:[255,450], CURDLET:[250,440], DOUGHLIN:[270,365,475],
  PIPCORN:[265,365,475], LEECHIMP:[299,465], MIDGEBIT:[300,470], VANECHICK:[260,465],
  RONDIVE:[440], CROWSCARE:[490], BITTERRY:[455], CANALARM:[470], SLUDGESKI:[460], LUTEBRISK:[470],
  TACTUNNEL:[475], PENDULOP:[485],
};
const statReason=new Map();const lessonReason=new Map();
function explicit(name,values,reason){let s=byName.get(name);if(!s)throw Error(name);s.profile.base_stats=Object.fromEntries(fields.map((k,i)=>[k,values[i]]));statReason.set(name,reason);}
function scale(s,total){let b=s.profile.base_stats, old=sum(b);if(old===total)return;let exact=fields.map(k=>b[k]*total/old);let vals=exact.map(x=>Math.floor(x));let order=exact.map((x,i)=>[x-vals[i],i]).sort((a,b)=>b[0]-a[0]||a[1]-b[1]);// allocate rounding residual below
 let remain=total-vals.reduce((a,b)=>a+b,0);for(let i=0;i<remain;i++)vals[order[i][1]]++;s.profile.base_stats=Object.fromEntries(fields.map((k,i)=>[k,vals[i]]));}
for(const [famId,fam] of families){let root=fam.find(s=>s.identity.stage===1);let t=targets[root.identity.name.toUpperCase()];if(!t)continue;let stages=[...fam].sort((a,b)=>a.identity.stage-b.identity.stage);if(stages.length!==t.length)throw Error('family size mismatch '+root.identity.name);stages.forEach((s,i)=>{if(sum(s.profile.base_stats)!==t[i]){scale(s,t[i]);statReason.set(s.identity.name.toUpperCase(),'Common or standalone specialist tier; preserve original stat proportions and keep a real role ceiling.');}});}
// Individually designed role shifts. Order = HP, Attack, Defense, Speed, SpA, SpD.
explicit('PORTABEAU',[69,80,69,72,45,70],'Agile porter, 405 BST; quicker than its heavy final form.');
explicit('VOYAGEAR',[95,125,105,60,60,85],'Heavy canoe hauler and Water/Fighting physical breaker, 530 BST; trades 12 Speed for 45 Attack and 36 Defense from Portabeau.');
explicit('GREYTAG',[80,105,70,100,35,70],'Physical fighting duck; high Attack and mobility, modest special offense, not a second starter-tier all-rounder.');
explicit('CROOKVEIL',[80,108,65,110,55,77],'Quick ambush marten; makes physical Dark and Normal attacks matter instead of splitting offensive points equally.');
explicit('SKEETEREX',[65,95,55,115,75,65],'Fast mosquito specialist; attack/speed remain useful while durability and special coverage are restrained.');
explicit('CLOISTERRA',[75,50,145,25,75,120],'Living shelter tank; distinctive shell defense, low Speed and moderate offense rather than equal all-rounder.');
function change(name,id,level,newId,newLevel,reason){let s=byName.get(name),l=s?.profile.level_moves;if(!l)throw Error(name);let i=l.findIndex(x=>x[0]===level&&x[1]===id);if(i<0)throw Error(`stale ${name} ${id} ${level}`);if(newId===null)l.splice(i,1);else l[i]=[newLevel??level,newId];let a=lessonReason.get(name)??[];a.push(reason);lessonReason.set(name,a);}
function add(name,id,level,reason){let s=byName.get(name);if(s.profile.level_moves.some(x=>x[1]===id))throw Error(`already knows ${name} ${id}`);s.profile.level_moves.push([level,id]);let a=lessonReason.get(name)??[];a.push(reason);lessonReason.set(name,a);}
// Give actual learned attacks a readable biological or mechanical rationale.
change('RIMEPELT','EMBER',5,null,null,'Remove repeated Ember; level-one Ember remains.');
change('VOYAGEAR','ROCK_SMASH',36,null,null,'Rock Smash already learned as Portabeau; retain meaningful evolution signature and Vital Throw.');
change('TORROUT','ENDURE',24,'ENDURE',22,'Avoid three simultaneous lessons.');change('TORROUT','LOW_KICK',24,'LOW_KICK',25,'Separate defensive and STAB lessons.');
change('LATCHUSK','NIGHT_SHADE',24,'NIGHT_SHADE',20,'Separate four simultaneous lessons.');change('LATCHUSK','WATER_PULSE',24,'WATER_PULSE',26,'Give water moves distinct level slots.');change('LATCHUSK','BUBBLEBEAM',24,'BUBBLEBEAM',22,'Separate four simultaneous lessons.');
change('SLIPPERINA','ENERGY_BALL',38,'ENERGY_BALL',40,'Keep Petal Dance at 38 and upgrade later.');
change('PATCHEBEE','FURY_CUTTER',28,'FURY_CUTTER',22,'Learn weaker accumulating attack before X-Scissor.');
change('MOTHOSAIC','FURY_CUTTER',24,'FURY_CUTTER',20,'Give early bug attack before stronger Signal Beam.');
change('RIVETQUEEN','IRON_HEAD',40,'IRON_HEAD',39,'Avoid two Steel STAB attacks at the same level.');change('RIVETQUEEN','IRON_TAIL',40,'IRON_TAIL',43,'Higher-risk Steel strike follows the reliable one.');
change('REEDRAFT','GIGA_DRAIN',38,'GIGA_DRAIN',34,'Drain utility precedes stronger Energy Ball.');
change('MUSKETUNGE','HYDRO_PUMP',48,'HYDRO_PUMP',51,'Pike Drill gets its own signature level.');
change('MESABLAST','IRON_TAIL',36,'IRON_TAIL',41,'Iron Head is the dedicated evolution-level Steel lesson; Iron Tail comes later.');
change('HUSHISS','SONICBOOM',22,'ACID',8,'Early Poison attack reinforces actual typing; no generic fixed-damage sound beam.');
change('CASTANAKE','SONICBOOM',24,'ACID',11,'Retain low-tier poison attack and avoid fixed-damage sound beam.');change('CASTANAKE','WRECK_BELL',34,null,null,'Ghost ship bell belongs to wreck-themed species, not the poisonous snake.');
change('POUCHID','PSYBEAM',30,'GIGA_DRAIN',30,'Grass sustain instead of repeated Psychic attacks; retains early Confusion as dance coverage.');change('POUCHID','PSYCHIC_M',46,'CHARM',46,'Develop the future Fairy dance motif, not a second Psychic STAB line.');
change('SLIPPERINA','PSYBEAM',31,'LEECH_SEED',31,'Plant support suits the Grass/Fairy blossom.');change('SLIPPERINA','PSYCHIC_M',47,'GIGA_DRAIN',47,'Keep one Psychic coverage attack, replace late unrelated nuke with grass sustain.');
change('CYPRIELLE','PSYBEAM',33,'LEECH_SEED',33,'Orchid dancer supports her team, not another Psychic attack.');change('CYPRIELLE','PSYCHIC_M',48,'GIGA_DRAIN',48,'Give living blossom genuine grass recovery.');
for (let [n,mag,quake] of [['PIPBOOM',27,46],['BOOMRUFF',28,47],['PRAIRONDO',29,48]]){change(n,'MAGNITUDE',mag,'AGILITY',mag,'Normal/Flying corn bird lost old Ground type; replace generic quake with wind mobility.');change(n,'EARTHQUAKE',quake,'DOUBLE_EDGE',quake,'Strong Normal attack instead of residual Ground-type endgame move.');}
change('PRAIRONDO','DIG',38,'ENCORE',38,'Remove residual Ground move from Normal/Flying bird.');
change('SIPHLET','HYDRO_PUMP',46,'ROCK_SLIDE',46,'Rock/Dark siphon retains water flavor without a powerful third-type nuke.');change('OBELURK','HYDRO_PUMP',47,'ROCK_SLIDE',47,'Give the agate siphon proper late Rock STAB.');
change('STACKAJACK','SUGAR_SURGE',39,'SNACK_STACK',29,'Pancake stack uses its regional food recovery instead of electric draining lightning.');
change('ZAPSAP','BUOY_BEAM',16,'VINE_WHIP',16,'Beet root Grass/Electric identity, not a lake buoy.');change('BEETYNAMO','BUOY_BEAM',42,'SUGAR_SURGE',29,'Retain the beet family’s electric sugar attack from Tapacitor.');
change('SKEETEREX','SUGAR_SURGE',33,'NEEDLE_SIP',33,'Mosquito vampire retains the family needle siphon rather than generic electric sugar.');
add('CROSSPOUT','WATER_GUN',1,'Keep its acquired Water typing usable on evolution and caught partners.');add('CROSSPOUT','WATER_PULSE',25,'Steam/water turtle gets a proper midgame Water upgrade.');add('CONTRAKETT','WATER_GUN',1,'Dual Fire/Water adult retains elementary Water attack on caught forms.');add('CONTRAKETT','WATER_PULSE',25,'No late-game delay of second-type STAB.');change('CONTRAKETT','FAINT_ATTACK',33,'MIST',33,'Steam turtle uses mist deception rather than two redundant Dark attacks.');
change('SHAWLTER','SKY_ATTACK',47,'HEAL_BELL',47,'Ghost/Fairy scarf retains wind flavor but removes old Flying-type finisher.');change('SHAWLTER','WING_ATTACK',48,'PAIN_SPLIT',48,'Scarf spirit uses spectral support instead of repeated bird attacks.');
change('PIKEMAN','REVERSAL',28,'AGILITY',28,'Water/Steel spearfish uses acceleration rather than residual Fighting STAB.');change('PIKEMAN','TAG_TEAM',36,'SCREECH',36,'Remove Fighting team-flavored attack from Water/Steel type correction.');change('MUSKETUNGE','REVERSAL',29,'AGILITY',29,'Spearfish accelerates, rather than retaining former Fighting role.');
change('CARTICK','SLUDGE_BOMB',37,'IRON_HEAD',37,'Steel cart keeps smoke/poison flavor, but the endgame STAB is Steel.');change('HAULGEIST','SLUDGE_BOMB',38,'IRON_HEAD',38,'Steel/Ghost hauling spirit gains reliable Steel STAB instead of a discarded Poison finisher.');
for(let [n,lv]of [['PASQUIB',50],['THAWBONNET',51],['VERNACAPE',53]])change(n,'SOLARBEAM',lv,'BLIZZARD',lv,'Ice/Psychic winter bonnet develops a powerful Ice finisher instead of a Grass solar nuke.');
change('PIPULSE','STORM_HOOF',20,'THUNDERPUNCH',20,'Pulse monitor Pokémon delivers a physical electrical jolt; herd-themed hoof animation is off-concept.');
// Second targeted receipt: the native caught-move constructor takes the last
// four eligible lessons, not all learned moves. On actual 2603 wild table
// levels these eight species had 183 slots whose generated four were entirely
// off-type/status, plus Deepulse's three Lv39 cave slots without Flying STAB.
// Preserve the encounter tables and all previous plan decisions.
change('TESSLARV','LEECH_LIFE',7,'LEECH_LIFE',1,'The Lv2-6 cave/route larva needs a modest natural Bug move from capture, not only Tackle.');
add('TESSLARV','HATCH_CLOUD',33,'Late caught larvae restore Bug identity among their stone and Psychic lessons; a 45-power hatch cloud is not a raw damage escalation.');
change('CRISPIP','MEGA_DRAIN',27,'MEGA_DRAIN',18,'Fair-orchard Lv21-25 fruit otherwise forgets its only Grass attack, retaining only Bite, Acid and status.');
add('POTHOLLOW','WATER_PULSE',32,'Lv34-36 filter-pool catches keep a modest Water attack among the defensive treatment lessons.');
add('PIKELING','WATER_PULSE',36,'Late Lv37-45 pike catches need a Water attack before Hydro Pump at 46; pulse suits its nearly even offenses.');
add('LOOBIT','WATER_PULSE',39,'Late lake-call catches otherwise carry four spectral/status lessons and no Water attack.');
change('CLINKLAW','FURY_CUTTER',30,'FURY_CUTTER',1,'Lv3-6 metal claw catches can use weak accumulating Bug STAB; it now precedes stronger X-Scissor rather than following it.');
change('KNOTLET','TWISTER',9,'TWISTER',7,'The actual Lv8 twine drake catch gains modest Dragon identity two levels earlier.');
change('HUSHBAT','GUST',9,'GUST',1,'Lv2-4 cave bats learn a basic Flying stroke instead of only off-type Leech Life and Growl.');
change('DEEPULSE','RAZOR_WIND',41,'GALE_ARC',31,'The special-oriented psychic flyer gets reliable special Flying STAB by its actual Lv39 cave catch, not physical two-turn Normal Razor Wind.');
// Preserve exact authored learnset ordering at a shared level; only stable-sort
// by level after edits. Already-known moves on saves are not rewritten.
for(let s of rows)s.profile.level_moves.sort((a,b)=>a[0]-b[0]);
const beforeBy=new Map(baseline.map(s=>[s.identity.id,s]));
const plan={schema:1,source_pack:doc.game_data?.pack_sha256,source_export_sha256:crypto.createHash('sha256').update(raw).digest('hex'),source_effective_commit:'6075a9b5278a349e7496777bf80577dd7ae77d9e',records:[]};
for(let s of rows){let b=beforeBy.get(s.identity.id),name=s.identity.name.toUpperCase(),before=b.profile.base_stats,after=s.profile.base_stats,bl=b.profile.level_moves,al=s.profile.level_moves;if(new Set(al.map(x=>x[1])).size!==al.length)throw Error('duplicate lesson '+name);let groups=Object.groupBy(al,x=>x[0]);for(let [level,g]of Object.entries(groups))if(+level>1&&g.length>2)throw Error('overloaded lesson '+name+' '+level);if(fields.some(k=>after[k]<1||after[k]>180))throw Error('implausible stat '+name);let target=byId.get(s.identity.evolves_to);if(target&&(!s.identity.types.every(t=>target.identity.types.includes(t))||sum(target.profile.base_stats)<=sum(after)))throw Error('family type or BST regression '+name);let changed=JSON.stringify(bl)!==JSON.stringify(al);plan.records.push({species:name,int_id:251+Number(s.identity.id.slice(3)),family:s.family,stage:s.identity.stage,types:s.identity.types,successor:target?.identity.name.toUpperCase()??null,before,after,stat_reason:statReason.get(name)??'Reviewed; preserve existing role and tier.',learn_before:changed?bl:null,learn_after:changed?al:null,lesson_reason:lessonReason.get(name)??[]});}
fs.writeFileSync(output,JSON.stringify(plan,null,2)+'\n');
const countStats=plan.records.filter(r=>fields.some(k=>r.before[k]!==r.after[k])).length,countLessons=plan.records.filter(r=>r.learn_after).length;const finals=rows.filter(s=>!s.identity.evolves_to),oldFinals=baseline.filter(s=>!s.identity.evolves_to);const bins=xs=>Object.groupBy(xs,s=>`${Math.floor(sum(s.profile.base_stats)/25)*25}-${Math.floor(sum(s.profile.base_stats)/25)*25+24}`);const hist=xs=>Object.fromEntries(Object.entries(bins(xs)).map(([k,v])=>[k,v.length]));console.log(JSON.stringify({species:rows.length,families:families.size,stats_changed:countStats,learnsets_changed:countLessons,final_bst_before:hist(oldFinals),final_bst_after:hist(finals),ordinary_final_below_450_before:oldFinals.filter(s=>sum(s.profile.base_stats)<450).length,ordinary_final_below_450_after:finals.filter(s=>sum(s.profile.base_stats)<450).length},null,2));
