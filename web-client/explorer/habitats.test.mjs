import test from 'node:test';
import assert from 'node:assert/strict';
import {habitatAt,habitatSamples} from './habitats.js';

test('habitat clicks resolve exact local grid, not the visual section or a whole route',()=>{
  const grass={label:'Grass',methods:[{method:'Grass'}]};
  const water={label:'Water',methods:[{method:'Surf'},{method:'Old Rod'}]};
  const index={rooms:{A:{width:3,height:2,rows:['000101','000000'],groups:[{label:'None',methods:[]},grass]},
    B:{width:2,height:2,rows:['0001','0101'],groups:[{label:'None',methods:[]},water]}}};
  const map={sections:[{map:'A',x:0,y:1,width:3,height:2},{map:'B',x:4,y:0,width:2,height:2}]};
  assert.equal(habitatAt(index,map,1,1).group,grass);
  assert.equal(habitatAt(index,map,0,2).group.methods.length,0);
  assert.equal(habitatAt(index,map,5,0).group,water);
  assert.equal(habitatAt(index,map,5,0).localX,1);
  assert.equal(habitatAt(index,map,3,1),null);
  assert.equal(habitatAt(index,map,1.5,1),null);
  assert.deepEqual(habitatSamples(index,map),[{x:1,y:1,label:'Grass'},{x:5,y:0,label:'Water'}]);
});

test('frozen surface does not expose summer Surf encounters, holes expose only rods',()=>{
  const ice={label:'Ice fishing hole',methods:[{method:'Old Rod'}]};
  const water={label:'Water',methods:[{method:'Surf'},{method:'Old Rod'}]};
  const index={rooms:{LAKE:{width:2,height:2,rows:['0101','0101'],snowRows:['0000','0200'],groups:[{label:'None',methods:[]},water,ice]}}};
  const map={sections:[{map:'LAKE',x:0,y:0,width:2,height:2}]};
  assert.equal(habitatAt(index,map,0,0,'green').group,water);
  assert.equal(habitatAt(index,map,0,0,'snow').group.methods.length,0);
  assert.equal(habitatAt(index,map,0,1,'snow').group,ice);
  assert.deepEqual(habitatSamples(index,map,'snow'),[{x:0,y:1,label:'Ice fishing hole'}]);
});
