// Compare only like-sized interiors. Collision is evidence of a repeated
// floor plan, not proof that two pieces of wall art are identical.
import { createHash } from 'node:crypto';

export function clinicService(room,actor) {
  return /pokecenter|clinic/i.test(room.id) &&
    (actor.sprite==='SPRITE_NURSE'||/(?:_NURSE|_PC|_HEAL)$/i.test(actor.script));
}

export function roomSample(room,geometry,texts) {
  const roles=room.objects.filter(o=>o.kind==='OBJECTTYPE_SCRIPT'&&!clinicService(room,o)).map(o=>{
    const lines=texts.filter(t=>t.context.includes(o.id)).map(t=>t.text.replace(/\s+/g,' ').trim()).sort();
    return {id:o.id,script:o.script,role:o.sprite,x:o.localX,y:o.localY,lines};
  });
  const floor=geometry.rows.join('').match(/.{4}/g).map(cell=>parseInt(cell.slice(2),16)&31);
  const doors=room.doors.map(d=>[d.x,d.y]).sort();
  const fingerprint=createHash('sha256').update(JSON.stringify([geometry.width,geometry.height,floor,doors])).digest('hex');
  return {id:room.id,roles,floor,doors,fingerprint,width:geometry.width,height:geometry.height};
}

export function repeatedRooms(samples) {
  const matches=[];
  for(const [i,a] of samples.entries()) for(const b of samples.slice(i+1)) {
    const comparable=a.width===b.width&&a.height===b.height;
    const similar=comparable?a.floor.reduce((n,v,j)=>n+Number(v===b.floor[j]),0)/a.floor.length:null;
    const sameDoors=comparable&&JSON.stringify(a.doors)===JSON.stringify(b.doors);
    const actors=[];
    for(const x of a.roles) for(const y of b.roles) {
      const samePosition=x.x===y.x&&x.y===y.y;
      const sameRole=x.role===y.role;
      const lines=x.lines.filter(l=>l.length>=12 && y.lines.includes(l));
      if(!lines.length && !(samePosition&&sameRole&&(x.script===y.script||similar>=0.95))) continue;
      actors.push({left:x.id,right:y.id,roles:[x.role,y.role],scripts:[x.script,y.script],
        coordinates:[[x.x,x.y],[y.x,y.y]],samePosition,sameRole,sharedLines:lines.length,example:lines[0]});
    }
    if(actors.length || (sameDoors&&similar>=0.95&&(a.roles.length||b.roles.length))) {
      matches.push({left:a.id,right:b.id,actors,matchingMovementFraction:similar,sameDoors,
        exactLayout:a.fingerprint===b.fingerprint,fingerprints:[a.fingerprint,b.fingerprint]});
    }
  }
  return matches.sort((a,b)=>b.actors.length-a.actors.length||b.matchingMovementFraction-a.matchingMovementFraction);
}
