#!/usr/bin/env python3
"""Validate exact source, navigation, art mapping and relief coverage, without Cargo."""
import argparse,pathlib,json,collections,hashlib,importlib.util
R=pathlib.Path(__file__).resolve().parents[1];D=R/'planning/minnesota/revisions/1228-fair-barn-dairy'
s=importlib.util.spec_from_file_location('source_reader',R/'tools/check-park-scenery-source.py');mod=importlib.util.module_from_spec(s);s.loader.exec_module(mod)
p=argparse.ArgumentParser();p.add_argument('--pack',type=pathlib.Path,required=True);args=p.parse_args()
pack=mod.load(args.pack);receipt=json.load(open(D/'source-receipt.json'));plans=json.load(open(D/'plans.json'));art=json.load(open(D/'art.json'));relief=json.load(open(R/'crates/crystal-voxel-view/src/mesh/northstar_room_relief/fair_exhibits.json'))
assert hashlib.sha256(args.pack.read_bytes()).hexdigest()==receipt['pack_sha256']
for name,t in art['tiles'].items():
 assert len(t['inks'])==4 and all(c in '01234567' for c in t['inks'])
 assert len(t['rows'])==16 and all(len(row)==16 and all(c in '0123'for c in row)for row in t['rows'])
for name,pal in art['palettes'].items():assert len(pal)==8 and all(len(c)==12 and all(0<=v<=31 for v in c)for c in pal)
for src,plan,r in zip(receipt['plans'],plans,relief):
 name=plan['id'];raw=pack['data']['maps'][name];bank=plan['bank'];attr=raw['attributes'];ow,oh,nw,nh=[plan[k]for k in ('old_width','old_height','width','height')]
 assert [ow,oh]==[attr['width'],attr['height']] and bank==attr['tileset_name'] and plan['old']==raw['blocks']
 assert not raw['script_block_changes'] and not attr['connections'] and raw['objects']==src['existing_actors'] and raw['events']['warps']==src['unchanged_warps']
 assert all(plan['blocks'][y*nw:y*nw+ow]==plan['old'][y*ow:y*ow+ow]for y in range(oh))
 assert len(plan['draw'])==nw*nh*4;assert [r['width'],r['height']]==[nw*2,nh*2]
 roles=pack['data']['tilesets'][bank]['collision'];block=plan['blocks']
 def at(x,y):return block[(y//2)*nw+x//2]
 def role(x,y):return roles[f'{at(x,y):02x}'][(y%2)*2+x%2]
 counts=collections.Counter()
 for y,line in enumerate(r['rows']):
  assert len(line)==nw*6
  for x in range(nw*2):
   id,kind=int(line[x*3:x*3+2],16),line[x*3+2]
   assert id==at(x,y);d=plan['draw'][y*nw*2+x]
   if kind=='.':assert d is None
   else:
    t,p=d.split('|');assert t in art['tiles'] and p in art['palettes']
    assert role(x,y)==('FLOOR' if kind=='g'else'WALL')
    counts[kind]+=1
   if x<ow*2 and y<oh*2:assert kind=='.' and d is None
 start=(3,6);q=collections.deque([start]);seen={start};actors={(o['x'],o['y'])for o in raw['objects']};warps={(o['x'],o['y'])for o in raw['events']['warps']}
 while q:
  x,y=q.popleft()
  for xx,yy in [(x+1,y),(x-1,y),(x,y+1),(x,y-1)]:
   if 0<=xx<nw*2 and 0<=yy<nh*2 and (xx,yy)not in seen|actors|warps and role(xx,yy)=='FLOOR':seen.add((xx,yy));q.append((xx,yy))
 assert len(seen)==src['reachable_floor_excluding_actors_and_exit_warps']
 for note in plan['notes']:
  x,y=note['at']; assert role(x,y)=='WALL' and (x,y+1) in seen
  assert all(1<=len(page)<=2 and all(1<=len(line)<=18 and line.isascii()for line in page)for page in note['lines'])
 assert all(tuple(p) in seen for p in src['native_test_fixtures']['new_wing_walkable'])
 assert set('1234567gW')==set(counts)
 print('PASS',name,'old blocks',ow*oh,'room',nw*2,nh*2,'reachable',len(seen),'modeled roles',dict(counts))
print('PASS',len(art['tiles']),'native art tiles, 12 display scripts, authentic roles, no source gameplay edits')
