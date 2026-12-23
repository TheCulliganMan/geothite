// A label is a tile and the set of victories already paid for on this walk.
// A second visit with a different set may make the remaining walk cheaper.
// At equal cost prefer fewer inputs. Never charge twice for one defeat flag.
export function minimumBattles(graph,width,defeats=new Map(),won=new Set()) {
  const {cells,forbidden,entry,exit,warps,sight,events}=graph;
  const bits=new Map(),labels=new Map(),heap=[];
  function less(a,b) {return a.cost<b.cost || (a.cost===b.cost && a.steps<b.steps);}
  function offer(tile,parent) {
    if(forbidden.has(tile)||!cells.has(tile)) return;
    let mask=parent?.mask??0n, cost=parent?.cost??0;
    let fight;
    // Arrival alone isn't a movement input. At a shared sight tile the
    // session scans objects in map order and dispatches one trainer.
    for(const id of parent?sight.get(tile)||[]:[]) {
      const flag=defeats.get(id)||id;
      if(won.has(flag)) continue;
      if(!bits.has(flag)) bits.set(flag,1n<<BigInt(bits.size));
      const bit=bits.get(flag);
      if(!(bit&mask)) {mask|=bit;cost++;fight=id;break;}
    }
    const steps=parent?parent.steps+1:0;
    const prior=labels.get(tile)||[];
    if(prior.some(p=>(p.mask&mask)===p.mask && p.steps<=steps)) return;
    const item={tile,parent,mask,cost,steps,fight};
    labels.set(tile,[...prior.filter(p=>(mask&p.mask)!==mask || steps>p.steps),item]);
    let i=heap.length;
    while(i && less(item,heap[(i-1)>>1])) {heap[i]=heap[(i-1)>>1];i=(i-1)>>1;}
    heap[i]=item;
  }
  for(const tile of entry) offer(tile,null);
  while(heap.length) {
    const p=heap[0], last=heap.pop();
    if(heap.length) {
      let i=0;
      while(i*2+1<heap.length) {
        let child=i*2+1;
        if(child+1<heap.length && less(heap[child+1],heap[child])) child++;
        if(!less(heap[child],last)) break;
        heap[i]=heap[child];i=child;
      }
      heap[i]=last;
    }
    if(!labels.get(p.tile).includes(p)) continue;
    if(exit.has(p.tile)) {
      const chain=[],turns=[],battles=[],triggers=[],jumps=[];
      for(let q=p;q;q=q.parent) chain.push(q);
      chain.reverse();
      for(const [j,q] of chain.entries()) {
        const x=q.tile%width,y=Math.floor(q.tile/width);
        const delta=q.tile-chain[j-1]?.tile;
        if(!j||j===p.steps||delta!==chain[j+1].tile-q.tile) turns.push([x,y]);
        if(j && [2,width*2].includes(Math.abs(delta))) jumps.push({step:j,x,y});
        if(q.fight) battles.push({id:q.fight,defeatFlag:defeats.get(q.fight),step:j,x,y});
        for(const id of events.get(q.tile)||[]) triggers.push({id,step:j});
      }
      return {count:p.cost,steps:p.steps,battles,turns,jumps,triggers};
    }
    if(warps.has(p.tile)&&p.parent) continue;
    for(const tile of cells.get(p.tile)) offer(tile,p);
  }
  return null;
}
