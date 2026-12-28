"""Original fifth-floor MOVE MACHINES showroom cabinetry on exact blocked cells.

No change to native machines, counters, stair/warp, actors, or displayed item
events. Only source-authenticated blocked merchandise bays and flat runners.
"""
from pathlib import Path
import argparse, hashlib, importlib.util, json, math, struct, zlib
HERE=Path(__file__).resolve().parent;PLAN=HERE/'rooms.json';ART=HERE/'room-art.json'
ROOM='MnMinneapolisDepartmentStore5F';PAL='lmTmShowroom';W,H=448,192
spec=importlib.util.spec_from_file_location('deck',HERE/'split-rock-lantern-deck.py')
lib=importlib.util.module_from_spec(spec);spec.loader.exec_module(lib);lib.W=W;lib.H=H
Canvas=lib.Canvas
PALETTES=[
 [29,30,28,17,20,22,9,13,16,4,6,8], # gunmetal
 [31,30,25,24,21,17,16,13,11,8,7,7], # cabinet wood
 [30,31,29,17,24,26,7,15,20,3,7,11], # glass and monitor
 [31,28,15,25,17,7,14,9,5,5,5,6], # brass and warm type
 [31,31,27,20,22,20,10,15,15,4,7,8], # console
 [25,30,30,13,21,24,8,15,19,4,8,12], # low contrast runner
 [30,30,28,17,23,16,8,14,12,4,8,8], # green type demo
 [31,26,23,23,12,18,11,8,16,4,6,9], # warm purple TM
]
def raw(r,x,y):return r['blocks'][y//2*14+x//2]
# Every cabinet area is in the original blocked block 00. Foreground and wall
# panel also remain only in existing blocked perimeter, no new prop in floor.
CABINETS=[(18,4,4,2,'discs'),(20,6,4,2,'weather'),(22,8,2,2,'punch'),(2,8,4,2,'listen'),(10,8,2,2,'shield')]
FLOOR={(x,y) for x in range(16,18) for y in range(2,8)}|{(x,y) for x in range(4) for y in (2,3)}
WALL={(x,y) for x in (26,27) for y in range(2,10)}|{(x,y) for x in range(28) for y in (10,11)}
COUNTER={(x,y) for x in range(6,10) for y in (4,6)}|{(6,5),(9,5)}
CELLS=FLOOR|WALL|COUNTER|{(x,y) for xx,yy,w,h,k in CABINETS for x in range(xx,xx+w) for y in range(yy,yy+h)}
def cabinet(c,x,y,w):
 c.palette(x,y,w,32,0);c.rect(x,y,w,32,3)
 # Recessed smooth counter display, real bright edge and beveled side rails.
 c.rect(x+1,y+1,w-2,25,2);c.rect(x+2,y+2,w-4,12,1)
 c.line(x+2,y+2,x+w-3,y+2,0);c.line(x+2,y+15,x+w-3,y+15,0)
 c.palette(x,y+16,w,16,1);c.rect(x+2,y+17,w-4,11,2)
 for xx in range(x+3,x+w-8,16):
  c.rect(xx,y+18,12,9,1);c.line(xx,y+18,xx+11,y+18,0);c.line(xx+11,y+19,xx+11,y+26,3)
  c.rect(xx+4,y+21,5,2,3);c.line(xx+5,y+21,xx+7,y+21,0)
 c.rect(x+2,y+29,w-4,2,3);c.rect(x+3,y+31,6,1,2);c.rect(x+w-9,y+31,6,1,2)
def disc(c,x,y,kind):
 # Full 16px retail jewel case: separate cover and embossed optical disc,
 # beveled glass corner, hinge and sleeve label. Not tiny icon repetitions.
 c.palette(x,y,16,16,kind);c.rect(x+1,y+1,14,14,3)
 c.rect(x+2,y+2,12,12,2);c.line(x+2,y+2,x+13,y+2,0)
 c.ellipse(x+8,y+7,5,5,0);c.ring(x+8,y+7,4,4,1)
 c.line(x+5,y+4,x+10,y+4,0);c.px(x+8,y+7,3)
 c.line(x+4,y+12,x+11,y+12,1);c.px(x+3,y+13,0)
def screen(c,x,y,w,kind):
 c.palette(x,y,w,16,2);c.rect(x,y,w,16,3);c.rect(x+1,y+2,w-2,10,2)
 c.line(x+2,y+2,x+w-3,y+2,1)
 if kind=='listen':
  for xx in range(x+2,x+w-2):
   dy=round(2.3*math.sin((xx-x)*.66)+math.sin((xx-x)*1.7))
   c.px(xx,y+7+dy,0)
 elif kind=='weather':
  c.ellipse(x+5,y+6,3,3,0);c.line(x+9,y+3,x+9,y+5,1)
  for xx in range(x+12,x+w-2,4):c.line(xx,y+8,xx-1,y+11,0)
 else:
  # Protect demonstration: beveled shield outline with central highlight.
  c.line(x+4,y+4,x+w-5,y+4,0)
  c.line(x+4,y+4,x+5,y+9,0);c.line(x+5,y+9,x+w//2,y+12,0)
  c.line(x+w-5,y+4,x+w-6,y+9,0);c.line(x+w-6,y+9,x+w//2,y+12,0)
  c.line(x+w//2,y+5,x+w//2,y+9,1)
 c.rect(x+2,y+13,w-4,2,1)
def machine(c,x,y,kind):
 # A dedicated headphone listening console or live move-preview terminal.
 # No interactivity is invented; actual background script remains unchanged.
 c.palette(x,y,32,16,0);c.rect(x+1,y+1,30,14,3)
 screen(c,x+8,y,16,kind)
 c.palette(x,y,8,16,4);c.rect(x+1,y+3,6,10,2);c.ellipse(x+4,y+7,2,2,3);c.px(x+4,y+7,0)
 c.palette(x+24,y,8,16,3);c.rect(x+25,y+2,6,11,2)
 for yy in (y+4,y+8,y+11):c.rect(x+26,yy,3,1,0)
def headphones(c,x,y):
 c.palette(x,y,16,16,4);c.rect(x+1,y+1,14,14,3);c.rect(x+2,y+2,12,12,2)
 c.ring(x+8,y+6,5,5,0);c.rect(x+3,y+6,3,5,0);c.rect(x+10,y+6,3,5,0)
 c.rect(x+4,y+7,2,3,1);c.rect(x+10,y+7,2,3,1);c.line(x+12,y+10,x+13,y+13,1)
def bay(c,x,y,w,kind):
 cabinet(c,x,y,w)
 if kind=='listen':
  machine(c,x,y,'listen');headphones(c,x+32,y);disc(c,x+48,y,6)
 elif kind in ('weather','shield'):
  machine(c,x,y,kind)
  for dx,k in [(32,2),(48,3)]:
   if dx<w:disc(c,x+dx,y,k)
 elif kind=='punch':
  disc(c,x,y,3);disc(c,x+16,y,2)
 else:
  # Different TM types on visibly separate sealed display cases; optical
  # marks on actual discs and perspective cabinet depth.
  for i,k in enumerate((2,3,6,7)):disc(c,x+i*16,y,k)
 # Metal trim and shallow compartment side reflections.
 c.palette(x,y+16,w,8,0);c.rect(x+1,y+16,w-2,2,2);c.line(x+2,y+16,x+w-3,y+16,0)
 for xx in range(x+8,x+w-1,16):c.px(xx,y+18,0);c.px(xx+1,y+18,2)
def service_counter(c,r):
 # Exact existing public-woodwork U counter, whose ten source stock
 # coordinates are documented in rooms-v01/public-woodwork.json. Preserve
 # the two unclaimed inner floor cells, clerk, counter and native stock events.
 for x,y in COUNTER:
  assert raw(r,x,y)==({4:0x1a,5:0x1a,6:0x40}[y]+(1 if x>=8 else 0))
  xx,yy=x*16,y*16;c.palette(xx,yy,16,16,1);c.rect(xx,yy,16,16,3)
  c.rect(xx+1,yy+1,14,13,2);c.rect(xx+2,yy+2,12,7,1)
  c.line(xx+2,yy+2,xx+13,yy+2,0)
  c.rect(xx+2,yy+10,12,4,1);c.line(xx+2,yy+10,xx+13,yy+10,0)
  c.px(xx+11,yy+12,3);c.px(xx+12,yy+12,0)
 # Continuous upper/lower join and long dark facing trim, not tile seam after
 # tile seam. Keep the physical counter shape unchanged.
 for yy in (64,96):
  c.rect(97,yy+1,62,2,0);c.rect(97,yy+9,62,2,3)
 for xx in (96,144):
  c.rect(xx+1,81,2,14,0);c.rect(xx+13,81,2,14,3)
 # Existing register, disc stacks and chime as original console furniture.
 c.palette(112,64,16,8,2);c.rect(114,66,12,5,3);c.line(115,66,125,66,0)
 c.line(116,68,124,68,1);c.px(120,69,0)
 c.palette(128,64,16,8,4);c.rect(130,65,12,6,3);c.rect(131,66,9,4,0)
 for xx in (133,136,139):c.px(xx,69,2)
 c.palette(144,64,16,8,3);c.ellipse(152,70,5,1,3);c.ellipse(152,67,4,2,0);c.px(152,65,1)
 c.palette(112,96,16,8,4);c.rect(113,98,13,5,0);c.line(119,98,119,102,2)
 c.line(114,100,117,100,2);c.line(120,100,124,100,2)
 c.palette(128,96,16,8,2);c.rect(130,98,12,4,3);c.line(131,98,141,98,0);c.line(132,100,139,100,1)
 c.palette(144,96,16,8,6);c.rect(150,101,6,2,1);c.ellipse(153,98,4,3,2);c.px(153,96,0)
def design(r):
 c=Canvas();service_counter(c,r)
 for x,y,w,h,k in CABINETS:
  assert all(raw(r,xx,yy)==0 for xx in range(x,x+w) for yy in range(y,y+h))
  bay(c,x*16,y*16,w*16,k)
 for x,y in WALL:
  assert raw(r,x,y)==0
  xx,yy=x*16,y*16
  c.palette(xx,yy,16,16,0);c.rect(xx,yy,16,16,2)
  # Continuous architectural steel-and-oak plinth, not rows of fake drawers.
  # Large connected panel courses and intermittent anchor mouldings are
  # consistent with the warm original stair register and upper timber wall.
  if y>=10:
   c.palette(xx,yy,16,16,1);c.rect(xx,yy,16,16,2)
   if y==10:
    c.rect(xx,yy,16,2,0);c.rect(xx,yy+2,16,2,3)
    c.rect(xx,yy+5,16,9,1);c.line(xx,yy+5,xx+15,yy+5,0)
   else:
    c.rect(xx,yy,16,13,1);c.line(xx,yy+13,xx+15,yy+13,3)
    c.line(xx,yy+14,xx+15,yy+14,0)
   if x%3==0:
    c.rect(xx,yy+5,3,11,2);c.line(xx,yy+5,xx,yy+14,0)
    c.px(xx+1,yy+7,0)
   elif y==11 and x%3==1:c.line(xx+3,yy+6,xx+12,yy+6,0)
  else:
   c.palette(xx,yy,16,16,1);c.rect(xx,yy,16,16,2)
   c.rect(xx+1,yy,14,16,1);c.line(xx+1,yy,xx+1,yy+15,0)
   c.line(xx+14,yy,xx+14,yy+15,3)
   if y%2==0:
    c.rect(xx+2,yy,12,2,2);c.line(xx+2,yy,xx+13,yy,0)
   if y in (4,8) and x==26:
    c.palette(xx,yy,16,16,0);c.rect(xx+2,yy+2,12,11,3)
    c.rect(xx+3,yy+3,10,9,1);c.line(xx+4,yy+5,xx+11,yy+5,2)
    c.rect(xx+4,yy+8,2,2,0);c.rect(xx+10,yy+8,2,2,2)
 # Flush woven aisle at the existing two floor art zones, no furniture or
 # apparent obstacle added. TM blue/grey replaces unrelated tan diamonds.
 for x,y in FLOOR:
  xx,yy=x*16,y*16;c.palette(xx,yy,16,16,5);c.rect(xx,yy,16,16,1)
  for v in range(16):
   for u in range(16):
    if ((u+xx)*59^(v+yy)*17)%79==0:c.px(xx+u,yy+v,2)
  # preserve visible continuous mat rim, tiny angular machine motif.
  if x in (0,16):c.rect(xx,yy,2,16,2);c.rect(xx+2,yy,1,16,0)
  if x in (3,17):c.rect(xx+14,yy,2,16,2);c.rect(xx+13,yy,1,16,0)
  if y==2:c.rect(xx,yy,16,2,2)
  if y==3 and x<4 or y==7 and x>=16:c.rect(xx,yy+14,16,2,2)
 return c
def render(path,r,a):
 # Actual source preview composites all art claims onto the authenticated
 # existing native map PNG; null draw cells retain the original pixels.
 from PIL import Image
 base=Image.open(path.parent/'target-tm-floor-native-base.png').convert('RGB')
 assert base.size==(W,H),base.size
 tiles={};pal={}
 for source in (HERE.parent/'rooms-v01').glob('*.json'):
  o=json.loads(source.read_text(encoding='utf-8'))
  if isinstance(o,dict):tiles.update(o.get('tiles',{}));pal.update(o.get('palettes',{}))
 tiles.update(a['tiles']);pal.update(a['palettes'])
 for i,entry in enumerate(r['draw']):
  if entry is None:continue
  x,y=i%28*16,i//28*16;t,p=entry.split('|');t=tiles[t]
  for v in range(16):
   for u in range(16):
    ink=int(t['inks'][(v//8)*2+u//8]);k=int(t['rows'][v][u])
    base.putpixel((x+u,y+v),tuple((n<<3)|(n>>2) for n in pal[p][ink][k*3:k*3+3]))
 base.resize((W*2,H*2),Image.Resampling.NEAREST).save(path)
def main():
 p=argparse.ArgumentParser();p.add_argument('--before',type=Path);p.add_argument('--preview',type=Path);args=p.parse_args()
 a=json.loads(ART.read_text(encoding='utf-8'));m=json.loads(PLAN.read_text(encoding='utf-8'));r=next(o for o in m if o['id']==ROOM)
 assert (r['width'],r['height'],r['bank'])==(14,6,'mn_shop_minneapolisdepartmentstore5f')
 if args.before:render(args.before,r,a)
 c=design(r);a['palettes'][PAL]=PALETTES
 for x,y in sorted(CELLS,key=lambda pos:(pos[1],pos[0])):
  t=c.tile(x*16,y*16);key='lmTmShowroom'+hashlib.sha256(json.dumps(t,sort_keys=True).encode()).hexdigest()[:12]
  a['tiles'][key]=t;r['draw'][y*28+x]=f'{key}|{PAL}'
 active={d.split('|')[0] for d in r['draw'] if d}
 for key in list(a['tiles']):
  if key.startswith('lmTmShowroom') and key not in active:del a['tiles'][key]
 ART.write_text(json.dumps(a,indent=1)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(m,indent=1)+'\n',encoding='utf-8')
 if args.preview:render(args.preview,r,a)
if __name__=='__main__':main()
