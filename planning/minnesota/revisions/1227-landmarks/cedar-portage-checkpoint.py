"""Native Cedar Portage checkpoint: exact 10x12 art footprint, no geometry edits."""
from pathlib import Path
import argparse, hashlib, importlib.util, json, math, struct, zlib
HERE=Path(__file__).resolve().parent; PLAN=HERE/'rooms.json'; ART=HERE/'room-art.json'
ROOM='MnGrandMaraisShoreGate'; PAL='lmCedarPortageDeck'; W,H=160,192
spec=importlib.util.spec_from_file_location('deck',HERE/'split-rock-lantern-deck.py')
lib=importlib.util.module_from_spec(spec);spec.loader.exec_module(lib);lib.W=W;lib.H=H
Canvas=lib.Canvas
PALETTES=[
 [29,25,17,22,16,10,13,9,6,6,5,5], # cedar timber
 [31,28,20,25,21,14,19,15,9,11,8,5], # floor
 [29,27,18,19,15,10,10,8,6,4,5,6], # bronze/wood
 [31,31,28,17,25,26,7,15,18,3,6,9], # glazed lake
 [31,29,18,20,15,6,12,8,5,4,5,5], # canoe varnish
 [29,28,19,12,21,18,7,13,12,3,7,8], # woven teal
 [31,30,22,23,22,15,12,19,16,6,9,9], # map
 [30,28,24,17,18,18,9,12,13,4,6,7], # equipment
]
KEEP={(x,0) for x in range(2,8)}|{(0,4),(0,5),(9,4),(9,5)}
def block(r,x,y):return r['blocks'][y//32*5+x//32]
def timber(c,x,y,w,h):
 c.palette(x,y,w,h,0);c.rect(x,y,w,h,1)
 for yy in range(y,y+h):
  for xx in range(x,x+w):
   if yy%12==0:c.px(xx,yy,3)
   elif yy%12==1:c.px(xx,yy,0)
   elif xx%31==((yy//12)*15)%31:c.px(xx,yy,2)
   elif (xx*19+yy*31)%79==0:c.px(xx,yy,2)
def post(c,x,y,h):
 c.palette(x,y,8,h,0);c.rect(x,y,8,h,2);c.rect(x+1,y,1,h,0);c.rect(x+6,y,2,h,3)
 for yy in range(y+5,y+h-2,16):c.rect(x+3,yy,2,2,3);c.px(x+3,yy,0)
def counter(c):
 # Exact original row of visual counter courses; the ranger behind it is
 # untouched. Deep oak fascia with little brass stiles and readable equipment.
 c.palette(32,48,96,16,0);c.rect(32,48,96,16,3)
 c.rect(33,48,94,6,1);c.line(34,48,126,48,0);c.line(33,54,126,54,2)
 c.rect(34,56,92,6,1);c.line(34,56,125,56,0)
 for x in range(36,126,15):c.rect(x,57,2,5,2)
 # Folded portage register, pen, old brass service bell and warm shaded lamp.
 c.palette(48,48,16,8,6);c.rect(48,48,14,6,0);c.line(54,48,54,53,2)
 for y in (50,52):c.line(49,y,52,y,1);c.line(56,y,60,y,1)
 c.palette(96,48,16,8,2);c.ellipse(103,52,5,2,3);c.ellipse(103,50,4,2,0);c.px(103,48,1)
 c.palette(112,48,16,8,4);c.ellipse(120,53,5,1,3);c.rect(119,49,2,4,2);c.ellipse(120,49,5,2,0)
 # Two offset trail map stacks with pages and ink line, on the existing
 # counter, separated from the clerk and the bell.
 c.palette(64,48,16,8,6)
 for yy in (49,51):
  c.rect(65,yy,12,2,0);c.line(66,yy+1,76,yy+1,1)
 c.line(67,49,70,50,3);c.line(70,50,74,49,3)
 c.palette(80,48,16,8,6);c.rect(82,49,11,5,1);c.rect(83,49,9,3,0)
 c.line(85,50,89,50,2);c.line(86,51,91,51,3)
def polygon(c,points,ink):
 # Small authored polygon rasterization gives pointed wood hull and blades.
 for yy in range(min(y for x,y in points),max(y for x,y in points)+1):
  for xx in range(min(x for x,y in points),max(x for x,y in points)+1):
   inside=False
   for (ax,ay),(bx,by) in zip(points,points[1:]+points[:1]):
    if (ay>yy)!=(by>yy) and xx<(bx-ax)*(yy-ay)/(by-ay)+ax:inside=not inside
   if inside:c.px(xx,yy,ink)
def canoe(c,x,y):
 # Existing 32x32 rack: pointed cedar canoe on two real cradle brackets.
 # Diagonal bow and stern, open interior, ribbed crossbars and paddle blades.
 c.palette(x,y,32,32,0);c.rect(x,y,32,32,3);c.rect(x+1,y+1,30,30,2)
 c.palette(x,y,32,16,4)
 for xx in (x+8,x+22):c.rect(xx,y+11,3,4,3);c.px(xx,y+14,0)
 points=[(x+1,y+3),(x+7,y+2),(x+17,y+3),(x+25,y+7),(x+31,y+13),(x+25,y+15),(x+15,y+14),(x+7,y+10)]
 polygon(c,points,3)
 polygon(c,[(x+2,y+4),(x+8,y+3),(x+17,y+4),(x+25,y+8),(x+29,y+13),(x+24,y+14),(x+15,y+13),(x+8,y+9)],0)
 polygon(c,[(x+5,y+5),(x+10,y+4),(x+17,y+5),(x+24,y+8),(x+27,y+12),(x+23,y+13),(x+15,y+12),(x+9,y+8)],1)
 c.line(x+7,y+7,x+25,y+11,2)
 for xx,yy in [(x+10,y+5),(x+16,y+6),(x+22,y+8)]:
  c.line(xx,yy,xx-1,yy+4,2);c.px(xx,yy,0)
 c.palette(x,y+16,32,16,0);c.rect(x+2,y+16,28,3,1);c.line(x+3,y+16,x+28,y+16,0)
 # Distinct wooded canoe paddle, not sticks: tapered blade, shaft and grip.
 for xx,yy in [(x+3,y+22),(x+6,y+27)]:
  polygon(c,[(xx,yy+2),(xx+1,yy),(xx+6,yy-1),(xx+8,yy),(xx+6,yy+2),(xx+2,yy+3)],0)
  c.line(xx+7,yy,xx+19,yy-3,1);c.line(xx+19,yy-3,xx+20,yy-1,0)
 c.ellipse(x+26,y+27,5,4,3);c.ring(x+26,y+27,4,3,0);c.ring(x+26,y+27,2,2,1)
def wall_paddles(c,x,y):
 # Original solid north-west wall, actual long shafts with full blade tips,
 # forged hooks and timber braces. No objects in the ranger's walk lane.
 c.palette(x,y,32,32,0);c.rect(x+1,y+2,30,29,3);c.rect(x+2,y+3,28,27,2)
 c.rect(x+4,y+5,24,3,1);c.line(x+5,y+5,x+27,y+5,0)
 c.rect(x+4,y+26,24,3,1);c.line(x+5,y+26,x+27,y+26,0)
 c.palette(x,y,32,32,4)
 for xx,dy in [(x+8,0),(x+19,2)]:
  c.rect(xx,y+5+dy,2,15,0);c.rect(xx-2,y+3+dy,6,2,0)
  c.rect(xx-1,y+7+dy,4,2,3);c.px(xx-1,y+7+dy,0)
  polygon(c,[(xx,y+16+dy),(xx+2,y+16+dy),(xx+5,y+22+dy),(xx+4,y+26+dy),(xx-3,y+26+dy),(xx-4,y+22+dy)],0)
  c.line(xx+1,y+18+dy,xx+1,y+24+dy,1);c.line(xx-2,y+23+dy,xx-1,y+25+dy,2)
def wall_cubby(c,x,y):
 # North-east blocked cubby: stacked folded charts, glass lantern on a warm
 # shelf and a coat hook. Everything is inside the original 32x32 wall.
 c.palette(x,y,32,32,0);c.rect(x+1,y+2,30,29,3);c.rect(x+2,y+3,28,27,2)
 c.rect(x+3,y+16,26,3,1);c.line(x+3,y+16,x+28,y+16,0)
 c.palette(x,y,16,16,6)
 for yy in (y+5,y+8,y+11):
  c.rect(x+3,yy,12,2,0);c.line(x+3,yy+2,x+14,yy+2,2);c.px(x+12,yy,1)
 c.palette(x+16,y,16,16,4);c.ellipse(x+24,y+13,5,2,3)
 c.rect(x+21,y+6,7,6,0);c.line(x+21,y+6,x+21,y+12,2);c.line(x+27,y+6,x+27,y+12,2)
 c.ellipse(x+24,y+5,4,2,1);c.ring(x+24,y+3,3,2,0);c.px(x+24,y+9,1)
 c.palette(x,y+16,32,16,7);c.rect(x+4,y+20,24,8,3);c.rect(x+5,y+21,22,6,2)
 for xx in (x+8,x+16,x+24):
  c.rect(xx,y+21,2,4,1);c.px(xx+2,y+24,0)
def locker(c,x,y):
 c.palette(x,y,32,32,0);c.rect(x,y,32,32,3);c.rect(x+1,y+1,30,30,2)
 c.palette(x,y,32,16,7);c.rect(x+3,y+2,26,13,3);c.rect(x+4,y+3,24,11,2)
 for xx in (x+5,x+16):
  # Two distinct life vests: rounded shoulders, collar gap and buckled belt.
  c.palette(x+((xx-x)//16)*16,y,16,16,4);c.rect(xx,y+4,8,9,1);c.rect(xx,y+4,1,8,0);c.rect(xx+7,y+4,1,8,2);c.rect(xx+3,y+4,2,4,3);c.line(xx,y+9,xx+7,y+9,3);c.px(xx+3,y+9,0)
 c.palette(x,y+16,32,16,0);c.rect(x+3,y+16,26,4,1)
 c.rect(x+4,y+22,12,7,1);c.rect(x+5,y+21,10,2,0);c.rect(x+13,y+24,2,2,3)
 c.palette(x+16,y+16,16,16,7);c.rect(x+18,y+21,3,5,1);c.rect(x+18,y+26,6,3,2)
 c.rect(x+24,y+22,3,5,1);c.rect(x+24,y+27,6,2,2)
def chart(c,x,y,field):
 c.palette(x,y,32,16,0);c.rect(x,y,32,16,3);c.rect(x+1,y+1,30,14,1)
 c.palette(x,y,32,16,6);c.rect(x+3,y+3,26,10,0)
 for xx in range(x+4,x+29):
  yy=y+7+round(1.3*math.sin((xx-x)/4.0));c.rect(xx,yy,1,4,2)
 if not field:
  c.line(x+6,y+5,x+12,y+9,3);c.line(x+12,y+9,x+20,y+5,3);c.line(x+20,y+5,x+27,y+10,3)
  for xx,yy in [(x+6,y+5),(x+12,y+9),(x+20,y+5),(x+27,y+10)]:c.px(xx,yy,1)
 else:
  c.rect(x+5,y+4,7,7,1);c.rect(x+6,y+5,5,4,0)
  for xx in (x+16,x+22):c.line(xx,y+4,xx+4,y+4,3);c.line(xx,y+6,xx+4,y+6,3)
  c.line(x+16,y+10,x+26,y+10,3)
def lake_window(c,x,y,w):
 # Low divided-light cabin windows have visible glass rather than the
 # tall gallery mullions: silhouettes of headland, lake and reflected sky.
 c.palette(x,y,w,16,3);c.rect(x,y,w,16,3)
 c.rect(x+2,y+2,w-4,11,1)
 for xx in range(x+2,x+w-2):
  yy=y+6+round(math.sin(xx/6)*1.5)
  c.line(xx,yy,xx,y+10,2)
  if xx%5<3:c.px(xx,y+11,0)
  if xx%13<5:c.px(xx,y+4,0)
 for xx in range(x+16,x+w-2,16):
  c.rect(xx,y+1,2,12,3);c.line(xx,y+2,xx,y+12,2)
 c.line(x+1,y+1,x+w-2,y+1,0);c.line(x+1,y+13,x+w-2,y+13,0)
 c.rect(x,y+14,w,2,3)
def design(r):
 c=Canvas();c.palette(0,0,W,H,1);c.rect(0,0,W,H,1)
 # Long cedar floorboards, alternating joints and faint grain. Deliberate
 # cross-aisle runner connects the existing opposed warp carpets.
 for y in range(H):
  for x in range(W):
   if y%8==0:c.px(x,y,2)
   elif y%8==1:c.px(x,y,0)
   elif (x+(y//8%2)*19)%38==0:c.px(x,y,2)
   elif ((x*97)^(y*131)^(x*y*17))%173==0:c.px(x,y,2)
 # Irregular, discontinuous grain in individual warm cedar strips. Use the
 # existing palette's highlights sparingly, from a stable coordinate hash.
 for yy in range(3,H,8):
  for segment in range(0,W,19):
   seed=(segment*41+yy*29)^(segment*yy)
   a=segment+(seed%7);length=3+(seed%8)
   if seed%2==0:c.line(a,yy,min(W-1,a+length),yy,0)
   if seed%7==0:
    c.line(a+2,yy+2,min(W-1,a+length-1),yy+2,2)
    c.px(a+1,yy+1,2)
 c.palette(16,64,128,32,5);c.rect(16,64,128,32,2)
 c.rect(16,65,128,2,0);c.rect(16,93,128,2,0)
 for x in range(20,143,12):
  for y in (70,88):
   c.line(x,y,x+4,y+3,1);c.line(x+4,y+3,x+8,y,1)
 for y in range(71,88):
  for x in range(16,144):
   if ((x*71)^(y*113)^(x*y*13))%59==0:c.px(x,y,1)
 # North timber and windows only where the old art has wall/frames, maintaining
 # the clear ranger work floor and staff counter layout.
 timber(c,0,0,W,16)
 for x in (0,128):timber(c,x,16,32,16)
 post(c,32,16,32);post(c,120,16,32)
 # Long recessed northern lake windows, from real glazed areas in row one.
 lake_window(c,48,16,64)
 # A deep window sill without extending across the existing actor work floor.
 c.rect(48,29,64,1,0);c.rect(48,30,64,2,3)
 for x in (0,128):
  assert all(block(r,xx,yy)==72 for xx in range(x,x+32,8) for yy in range(0,32,8))
 wall_paddles(c,0,0);wall_cubby(c,128,0)
 counter(c)
 # Equipment and signage in the original collision-solid lower footprints.
 for x,y in [(0,128),(128,128)]:
  assert all(block(r,xx,yy)==72 for xx in range(x,x+32,8) for yy in range(y,y+32,8))
 canoe(c,0,128);locker(c,128,128)
 timber(c,0,160,W,32)
 chart(c,32,160,False);chart(c,96,160,True)
 # Middle window-looking geographic panel with tiny diagonal cedar shoreline.
 lake_window(c,64,160,32)
 for x in (0,24,88,152):post(c,x,160,32)
 c.palette(0,184,W,8,0);c.rect(0,184,W,2,0);c.rect(0,186,W,6,2);c.line(0,190,W-1,190,3)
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
   xx,yy=x//2,y//2;tx,ty=xx//16,yy//16;t,p=r['draw'][ty*10+tx].split('|');t=tiles[t];u,v=xx%16,yy%16
   ink=int(t['inks'][(v//8)*2+u//8]);i=int(t['rows'][v][u]);raw.extend((n<<3)|(n>>2) for n in pal[p][ink][i*3:i*3+3])
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W*2,H*2,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))
def main():
 p=argparse.ArgumentParser();p.add_argument('--before',type=Path);p.add_argument('--preview',type=Path);args=p.parse_args()
 a=json.loads(ART.read_text(encoding='utf-8'));m=json.loads(PLAN.read_text(encoding='utf-8'));r=next(o for o in m if o['id']==ROOM)
 assert (r['width'],r['height'],r['bank'])==(5,6,'gate')
 if args.before:render(args.before,r,a)
 c=design(r);a['palettes'][PAL]=PALETTES
 for y in range(12):
  for x in range(10):
   if (x,y) in KEEP:continue
   t=c.tile(x*16,y*16);key='lmCedarPortage'+hashlib.sha256(json.dumps(t,sort_keys=True).encode()).hexdigest()[:12]
   a['tiles'][key]=t;r['draw'][y*10+x]=f'{key}|{PAL}'
 active={d.split('|')[0] for d in r['draw']}
 for key in list(a['tiles']):
  if key.startswith('lmCedarPortage') and key not in active:del a['tiles'][key]
 ART.write_text(json.dumps(a,indent=1)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(m,indent=1)+'\n',encoding='utf-8')
 if args.preview:render(args.preview,r,a)
if __name__=='__main__':main()
