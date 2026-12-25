// First-visit scenarios describe the badge itinerary, not locks on public roads.
const champion = 'EVENT_MN_LEAGUE_CHAMPION';
const league = 'EVENT_MN_JOSIE_LEAGUE_WON';
const badgeFlags=['ENGINE_ZEPHYRBADGE','ENGINE_HIVEBADGE','ENGINE_PLAINBADGE','ENGINE_FOGBADGE',
  'ENGINE_STORMBADGE','ENGINE_MINERALBADGE','ENGINE_GLACIERBADGE','ENGINE_RISINGBADGE'];
const home = 'MN_FRIEND_WINONA';
export function journeyState(badges, postgame=false) {
  const flags = {[champion]:postgame,[league]:postgame,EVENT_MN_JOSIE_MET:badges>0,
    EVENT_MN_JOSIE_BLUFF_WON:badges>0,EVENT_MN_JOSIE_FARM_VISIT:false,EVENT_MN_JOSIE_PRAIRIE_WON:false};
  for(let i=1;i<=8;i++) flags['EVENT_MN_GYM_'+i+'_DEFEATED']=i<=badges;
  badgeFlags.forEach((flag,i)=>flags[flag]=i<badges);
  return {badges,flags,postgame};
}

// Evaluate only exported tests of known values. Neither a choice nor a missing
// script is evidence of an open gate.
function follow(room, start, state, visit) {
  const seen=new Set();
  let label=start;
  while(label && !seen.has(label) && room.scripts[label]) {
    seen.add(label);
    let next;
    for(const step of room.scripts[label]) {
      if(visit(step,label)) return true;
      if(step.kind==='end') return true;
      if(step.kind!=='branch') continue;
      if(step.branch==='transfer') {next=step.target;break;}
      const test=step.predicate;
      let pass;
      if(test?.flag && Object.hasOwn(state.flags,test.flag) && ['true / yes','false / no'].includes(step.condition))
        pass=state.flags[test.flag]===(step.condition==='true / yes');
      else if(test?.variable==='wMnLeagueRun' && Number.isInteger(state.run)) {
        const match=/^(equals|greater than|does not equal) (\d+)$/.exec(step.condition);
        if(!match) return false;
        const n=Number(match[2]);
        pass=match[1]==='equals'?state.run===n:match[1]==='greater than'?state.run>n:state.run!==n;
      } else return false;
      if(pass) {next=step.target;break;}
    }
    if(!next) return true;
    label=next;
  }
  return false;
}

export function actorVisibility(room,actor,state) {
  const flag=actor.visibilityFlag;
  let visible=!flag?true:Object.hasOwn(state.flags,flag)?!state.flags[flag]:null;
  const evidence=[];
  if(flag) evidence.push({flag,set:state.flags[flag]??null});
  for(const trigger of room.triggers.filter(t=>t.scene==='MAPCALLBACK_OBJECTS')) {
    const pending=[trigger.script], seen=new Set();
    let relevant=false;
    while(pending.length) {
      const label=pending.pop();
      if(seen.has(label)) continue;
      seen.add(label);
      for(const s of room.scripts[label]||[]) {
        if(s.kind==='branch') pending.push(s.target);
        if(s.kind==='actor effect' && [actor.script,actor.label].includes(s.object) &&
          ['appear','disappear'].includes(s.action)) relevant=true;
      }
    }
    if(!relevant) continue;
    const resolved=follow(room,trigger.script,state,(s,label)=>{
      if(s.predicate?.flag) evidence.push({script:label,at:s.at,flag:s.predicate.flag,set:state.flags[s.predicate.flag]??null});
      if(s.kind==='actor effect' && [actor.script,actor.label].includes(s.object) &&
        ['appear','disappear'].includes(s.action)) {
        visible=s.action==='appear';
        evidence.push({script:label,at:s.at,action:s.action});
      }
    });
    if(!resolved) visible=null;
  }
  return {visible,evidence};
}

export function availability(post,room,state) {
  const actor=room.objects.find(o=>o.script===post.object);
  const visibility=actorVisibility(room,actor,state);
  const steps=room.scripts[post.object]||[];
  const defeat=steps.find(s=>s.defeatFlag)?.defeatFlag ??
    (post.role==='story'?steps.find(s=>s.action==='sets' && s.flag)?.flag:undefined);
  const defeated=Boolean(defeat && state.flags[defeat]);
  const guards=steps.filter(s=>s.kind==='branch' && s.predicate?.flag)
    .map(s=>({flag:s.predicate.flag,set:state.flags[s.predicate.flag]??null,at:s.at,target:s.target,condition:s.condition}));
  const blockedBy=state.deferred?.get(post.object);
  const locked=blockedBy?.length || (post.id===home && !state.flags[champion]) ||
    guards.some(g=>badgeFlags.includes(g.flag) && g.set===false && g.condition==='false / no');
  const cleared=post.role==='leader' && state.flags['EVENT_'+post.id+'_DEFEATED'];
  const status=defeated||cleared?'defeated':visibility.visible===false?'hidden':locked?'locked':
    visibility.visible===null?'unknown':post.double&&!state.twoReady?'party-dependent':
    post.role==='story'?'story-battle':post.role==='friend'?'story-choice':post.role==='leader'?'gym-challenge':
    ['minneapolis','st-paul'].includes(post.view)?'opt-in':'field';
  return {...visibility,status,defeat,guards,blockedBy};
}

export function leagueFights(room) {
  const match=/^MnLeague(Room([1-4])|Champion)$/.exec(room.id);
  if(!match) return [];
  const entry=room.id+'Challenge',run=match[2]?Number(match[2])-1:4;
  return [false,true].map(rematch=>{
    const flags={EVENT_MN_LEAGUE_RUN_ACTIVE:true,[champion]:rematch,EVENT_MN_HALDEN_GAVE_TIME:false};
    for(const step of room.scripts[entry]||[]) {
      if(step.flag?.startsWith('EVENT_MN_CASEY_')) flags[step.flag]=false;
    }
    const reachable=new Set(), queue=[entry], visited=new Set();
    // Enumerate both answers to a prompt. A win is required to advance;
    // entering a room alone does not start its battle.
    while(queue.length) {
      const start=queue.pop();
      if(visited.has(start)) continue;
      visited.add(start);
      follow(room,start,{flags,run},(s,label)=>{
        if(s.kind==='battle') {reachable.add(label);return true;}
        if(s.branch==='conditional' && s.predicate?.kind==='choice') {
          queue.push(s.target);
          const rest=room.scripts[label].slice(room.scripts[label].indexOf(s)+1);
          const continuation=rest.find(t=>t.branch==='transfer');
          if(continuation) queue.push(continuation.target);
        }
      });
    }
    const battles=[...reachable].flatMap(script=>room.scripts[script].filter(s=>s.kind==='battle')
      .map(s=>({script,at:s.at,trainer:s.trainer,teams:s.teams})));
    return {entry,run,flags,phase:rematch?'rematch':'first',battles};
  });
}

export function levelBand(posts,fights=[]) {
  const levels=posts.flatMap(p=>p.teams.filter(t=>t.kind!=='rematch').flatMap(t=>t.members));
  for(const fight of fights) for(const team of fight.teams||[])
    for(const mon of team.members) levels.push({low:mon.level,high:mon.level});
  return {posts:posts.length,scripted:fights.length,...(levels.length?{
    low:Math.min(...levels.map(m=>m.low)),high:Math.max(...levels.map(m=>m.high)),
    scaled:levels.some(m=>m.low!==m.high),double:posts.filter(p=>p.double).length}:{})};
}

export function compareMilestones(cards) {
  let last;
  const changes=[];
  for(const card of cards.filter(Boolean)) {
    if(!Number.isFinite(card.level.high)) continue;
    if(last) changes.push({from:last.id,to:card.id,deltaMax:card.level.high-last.level.high,
      fromLevel:last.level,toLevel:card.level});
    last=card;
  }
  return changes;
}
