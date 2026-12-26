import json,sys
from pathlib import Path
from collections import deque
geo=json.loads(Path(sys.argv[1] if len(sys.argv)>1 else '../1227-interior-quality/target/interior-geometry.json').read_text())
p=Path('planning/minnesota/revisions/1227-service-interiors')
ps=json.loads((p/'plans.json').read_text());art=json.loads((p/'art.json').read_text())
for fn in (p.parent/'rooms-v01').glob('*.json'):
 d=json.loads(fn.read_text(encoding='utf-8-sig'));art['tiles'].update(d.get('tiles',{}));art['palettes'].update(d.get('palettes',{}))
changed=[];access=0;draw_count=0
for r in ps:
 m=geo[r['id']];ow,nw,h=r['old_width'],r['width'],r['height'];assert m['blocks']==r['old']
 def c(x,y,old=False):
    w=ow if old else nw;b=r['old' if old else 'blocks'];return m['collision'][f'{b[y//2*w+x//2]:02x}'][y%2*2+x%2]
 protected={(o['x'],o['y']) for k in ('objects','warps','bg','coords') for o in m[k]}
 for y in range(2*h):
    for x in range(2*ow):
      if c(x,y,True)!=c(x,y):
         assert c(x,y,True) in ('WALL','MART_SHELF') and c(x,y)=='FLOOR' and x//2==ow-1 and (x,y) not in protected,(r['id'],x,y,c(x,y,True))
         changed.append((r['id'],x,y))
 for i,f in enumerate(r['draw']):
    if f:
     t,pa=f.split('|')[-2:];assert t in art['tiles'] and pa in art['palettes'];draw_count+=1
 if nw==ow:
    assert r['blocks']==r['old'];continue
 assert not m['connections'] and not m['scriptBlocks']
 # Walk from all existing floor positions into every new public walkable tile.
 q=deque((x,y) for y in range(h*2) for x in range(ow*2) if c(x,y)=='FLOOR');seen=set(q)
 while q:
   x,y=q.popleft()
   for xx,yy in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
     if 0<=xx<nw*2 and 0<=yy<h*2 and (xx,yy) not in seen and c(xx,yy)=='FLOOR':
       seen.add((xx,yy));q.append((xx,yy))
 unw=[(x,y) for y in range(h*2) for x in range(ow*2,nw*2) if c(x,y)=='FLOOR' and (x,y) not in seen]
 assert not unw,(r['id'],unw)
 for n in r['notes']:
    x,y=n['at'];assert c(x,y)=='WALL' and (x,y+1) in seen
 access+=1
print('PASS',len(ps),'rooms:',access,'expanded with all new floor reachable; exact original protected addresses;',len(changed),'safe changed quadrants;',draw_count,'illustrations; unchanged script-block strides')
