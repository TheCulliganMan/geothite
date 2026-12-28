"""Grand Marais modern harbor operating deck, exact native 14x14 floor plan.

The lighthouse is a smaller steel harbor beacon, not Split Rock's historic
Fresnel tower. This projection changes pixels only, never block/collision data.
"""
from pathlib import Path
import argparse, hashlib, importlib.util, json, math, struct, zlib
HERE=Path(__file__).resolve().parent
PLAN=HERE/'rooms.json'; ART=HERE/'room-art.json'; ROOM='MnGrandMaraisLighthouseLantern'
PAL='lmMaraisHarborDeck'
W=H=224
spec=importlib.util.spec_from_file_location('deck',HERE/'split-rock-lantern-deck.py')
lib=importlib.util.module_from_spec(spec);spec.loader.exec_module(lib);lib.W=W;lib.H=H
Canvas=lib.Canvas
PALETTES=[
 [29,30,28,17,21,23,8,13,16,3,6,9], # steel rib
 [30,30,27,23,25,22,17,21,20,8,12,14], # enamel
 [24,27,27,20,23,23,16,19,20,11,14,16], # deck
 [31,31,29,16,25,29,7,17,22,3,7,10], # harbor glazing
 [31,27,14,22,17,8,12,10,6,4,6,8], # beacon brass
 [24,27,26,21,24,24,17,20,21,11,15,17], # deck silver
 [30,30,27,13,22,19,7,13,12,3,7,10], # machine
 [31,31,27,25,30,31,10,20,23,4,8,12], # lamp glass
]
KEEP={(x,y) for y in (2,) for x in (2,3)}|{(x,y) for y in (8,9) for x in (10,11)}|{(x,y) for y in (4,5) for x in (6,7)}
def at(r,x,y):return r['blocks'][y//32*7+x//32]
def floor(r,x,y):return 0<=x<W and 0<=y<H and (at(r,x,y)==39 or (32<=x<64 and 48<=y<64))
def design(r):
 c=Canvas()
 # Preserve the silhouette of the real narrow lantern tower. Outside its tapered
 # lower walls is cutaway void, not a new oversized rectangular platform.
 c.palette(0,0,W,H,0);c.rect(0,0,W,H,3)
 for y in range(H):
  for x in range(W):
   if not floor(r,x,y):continue
   c.ink[y//8][x//8]=5
   c.px(x,y,2 if (x*19+y*37)%101==0 else 1)
   # Steel plates offset at every 24px join; tiny bolts, not thick checker lines.
   if y%24==0:c.px(x,y,2)
   if y%24==1:c.px(x,y,0)
   if (x+(y//24%2)*24)%48==0:c.px(x,y,2)
   if y%24==3 and (x+24*(y//24%2))%48 in (3,44):c.px(x,y,3)
   if y%24==4 and (x+24*(y//24%2))%48 in (3,44):c.px(x,y,0)
 # A flush octagonal service race around the original modern beacon, with
 # individual splice plates. No giant circle on the walking lane.
 for y in range(36,146):
  for x in range(48,177):
   if not floor(r,x,y):continue
   u,v=abs(x-111),abs(y-82)
   d=max(u/48,v/45,(u+v)/69)
   if .95<d<1.015:c.px(x,y,3)
   elif 1.015<=d<1.055:c.px(x,y,0)
   elif .88<d<.935:c.px(x,y,2)
 for x,y in [(65,82),(111,39),(157,82),(111,125),(78,52),(144,52),(78,112),(144,112)]:
  for yy in range(y-2,y+3):
   for xx in range(x-2,x+3):
    if floor(r,xx,yy):c.px(xx,yy,0 if yy==y-2 else 2 if yy<y+2 else 3)
 # Contrast and true contact edges on the floor, never chunky painted rails.
 for y in range(2,H-2):
  for x in range(2,W-2):
   if floor(r,x,y) and any(at(r,xx,yy)==62 for xx,yy in [(x-2,y),(x+2,y),(x,y-2)]):c.px(x,y,2)
 # Original blocked tower perimeter and taper.
 for x,y,w,h in [(8,0,208,32),(8,32,24,96),(192,32,24,96),(16,128,48,16),(160,128,48,16),(48,144,16,48),(160,144,16,48),(48,192,128,16)]:
  c.palette(x,y,w,h,1);c.rect(x,y,w,h,1)
  for yy in range(y,y+h):
   for xx in range(x,x+w):
    if yy%16==0:c.px(xx,yy,3)
    elif yy%16==1:c.px(xx,yy,0)
    elif (xx*11+yy*23)%173==0:c.px(xx,yy,2)
 # Panoramic Superior harbor glass with narrow dark mullions, warm sky ragged
 # horizon, breakwaters and a single mast. Deliberately unlike Split Rock's
 # historic high-sided gallery glazing.
 for x,y,w,h in [(64,0,128,32),(16,48,16,64),(192,48,16,64)]:
  lib.glazing(c,x,y,w,h)
 for x in (8,24,192,208):lib.beam(c,x,32,8,96)
 lib.beam(c,32,0,8,32);lib.beam(c,184,0,8,32)
 # Window horizon at the top of the operating floor: recognizable paired
 # breakwaters framing the harbor entrance, not just blue wallpaper.
 c.palette(64,8,128,16,3)
 for x in range(68,189):
  yy=16+round(1.5*math.sin(x/9.0));c.px(x,yy,2)
 for x in range(76,111):c.rect(x,19+(x//9)%2,1,2,3)
 for x in range(146,182):c.rect(x,21-(x//11)%2,1,2,3)
 c.line(125,13,125,22,0);c.line(125,14,131,20,0);c.line(122,23,132,23,3)
 for x in (88,112,136,160,184):
  c.rect(x,7,2,16,3);c.line(x,8,x,22,2)
 # Existing north wall service label at (9,1) gets a real compact monitor.
 # This is the native harbor signal panel, retaining its actual event.
 lib.local_panel(c,144,16)
 # Small wall gear cabinet below the right glass, and left electrical cabinet
 # are both wholly in old blocked wall. The telescope's four cells stay exact.
 for x,y in [(48,160),(160,160)]:
  assert all(at(r,xx,yy)==62 for xx in range(x,x+16,8) for yy in range(y,y+24,8))
 lib.wall_drive(c,48,160,'pressure')
 lib.wall_drive(c,160,160,'winding')
 # Closed foreground sill framing the actual narrow southern operating deck.
 for x in (56,88,120,152):
  c.palette(x,192,8,8,0);c.rect(x,192,8,8,2);c.px(x+2,194,0);c.px(x+5,194,0)
 c.palette(48,200,128,8,0);c.rect(48,200,128,2,0);c.rect(48,202,128,6,2)
 return c
def render(path,r,a):
 def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
 tiles={};pal={}
 for source in (HERE.parent/'rooms-v01').glob('*.json'):
  o=json.loads(source.read_text(encoding='utf-8'))
  if isinstance(o,dict):tiles.update(o.get('tiles',{}));pal.update(o.get('palettes',{}))
 tiles.update(a['tiles']);pal.update(a['palettes']);raw=bytearray()
 for y in range(H*2):
  raw.append(0)
  for x in range(W*2):
   xx,yy=x//2,y//2;tx,ty=xx//16,yy//16;t,p=r['draw'][ty*14+tx].split('|');t=tiles[t];u,v=xx%16,yy%16
   ink=int(t['inks'][(v//8)*2+u//8]);i=int(t['rows'][v][u]);raw.extend((n<<3)|(n>>2) for n in pal[p][ink][i*3:i*3+3])
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W*2,H*2,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))
def main():
 p=argparse.ArgumentParser();p.add_argument('--before',type=Path);p.add_argument('--preview',type=Path);args=p.parse_args()
 a=json.loads(ART.read_text(encoding='utf-8'));m=json.loads(PLAN.read_text(encoding='utf-8'));r=next(o for o in m if o['id']==ROOM)
 assert (r['width'],r['height'],r['bank'])==(7,7,'lighthouse')
 if args.before:render(args.before,r,a)
 c=design(r);a['palettes'][PAL]=PALETTES
 for y in range(14):
  for x in range(14):
   if (x,y) in KEEP:continue
   t=c.tile(x*16,y*16);key='lmMaraisDeck'+hashlib.sha256(json.dumps(t,sort_keys=True).encode()).hexdigest()[:12]
   a['tiles'][key]=t;r['draw'][y*14+x]=f'{key}|{PAL}'
 active={d.split('|')[0] for d in r['draw']}
 for key in list(a['tiles']):
  if key.startswith('lmMaraisDeck') and key not in active:del a['tiles'][key]
 ART.write_text(json.dumps(a,indent=1)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(m,indent=1)+'\n',encoding='utf-8')
 if args.preview:render(args.preview,r,a)
if __name__=='__main__':main()


