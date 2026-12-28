"""Original ceremonial Champion wall lighting, only six existing blocked alcoves.
No arena resizing, player path, dynamic gate, Hall of Fame or battle changes.
Original 48x32 native fixtures, four-ink cells and exact Champion palette.
"""
from pathlib import Path
import argparse,hashlib,json,struct,zlib,math
HERE=Path(__file__).resolve().parent; LAYOUT=HERE/'layout.json';ART=HERE/'art.json'
ROOM='MnLeagueChampion';W,H=26,24

class Niche:
 def __init__(self):
  self.p=[[1]*48 for _ in range(32)];self.ink=[[3]*6 for _ in range(4)]
 def px(self,x,y,v):
  if 0<=x<48 and 0<=y<32:self.p[y][x]=v
 def rect(self,x,y,w,h,v):
  for yy in range(y,y+h):
   for xx in range(x,x+w):self.px(xx,yy,v)
 def palette(self,x,y,w,h,c):
  assert not any(v%8 for v in (x,y,w,h))
  for yy in range(y//8,(y+h)//8):
   for xx in range(x//8,(x+w)//8):self.ink[yy][xx]=c
 def line(self,x,y,xx,yy,v):
  dx=abs(xx-x);sx=1 if x<xx else -1;dy=-abs(yy-y);sy=1 if y<yy else -1;err=dx+dy
  while True:
   self.px(x,y,v)
   if (x,y)==(xx,yy):break
   e=2*err
   if e>=dy:err+=dy;x+=sx
   if e<=dx:err+=dx;y+=sy
 def ellipse(self,cx,cy,rx,ry,v):
  for y in range(cy-ry,cy+ry+1):
   for x in range(cx-rx,cx+rx+1):
    if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1:self.px(x,y,v)
 def poly(self,pts,v):
  for y in range(max(0,min(y for x,y in pts)),min(32,max(y for x,y in pts)+1)):
   crossings=[]
   for (x0,y0),(x1,y1) in zip(pts,pts[1:]+pts[:1]):
    if (y0<=y<y1) or (y1<=y<y0):crossings.append(x0+(y-y0)*(x1-x0)/(y1-y0))
   crossings.sort()
   for lo,hi in zip(crossings[::2],crossings[1::2]):
    for x in range(math.ceil(lo),math.floor(hi)+1):self.px(x,y,v)
  for a,b in zip(pts,pts[1:]+pts[:1]):self.line(*a,*b,v)
 def tile(self,x,y):
  return {'inks':''.join(str(self.ink[y//8+i][x//8+j])for i in range(2)for j in range(2)),'rows':[''.join(map(str,row[x:x+16]))for row in self.p[y:y+16]]}

def make(kind,mirror):
 c=Niche()
 # Chamfered slate jambs rooted to the adjoining wall, with deep recess,
 # tapered stone lintel and real underside shadow. No freestanding pillar.
 c.rect(0,0,48,2,3);c.rect(1,2,46,28,2);c.line(1,2,46,2,0)
 c.rect(1,3,2,26,3);c.rect(45,3,2,26,3);c.line(3,4,3,27,0);c.line(44,4,44,27,1)
 c.palette(8,0,32,8,2);c.rect(8,0,32,8,3)
 # Narrow faceted bronze arch, not a horizontal display bezel. The two
 # outward shoulders are true bevels in the existing stone wall surround.
 c.line(8,8,13,4,1);c.line(13,4,20,1,0);c.line(20,1,28,1,0);c.line(28,1,35,4,0);c.line(35,4,40,8,1)
 c.line(10,8,15,5,2);c.line(15,5,21,3,1);c.line(21,3,27,3,1);c.line(27,3,33,5,1);c.line(33,5,38,8,2)
 for x in [12,36]:c.px(x,6,0)
 c.palette(8,8,32,16,1);c.rect(8,8,32,16,3)
 c.poly([(9,10),(12,8),(35,8),(38,10),(38,23),(9,23)],2)
 c.rect(11,10,25,12,3);c.line(11,11,11,22,2);c.line(36,11,36,22,2)
 # Inner jamb highlights and darker cast underside have a definite stepped depth.
 c.line(10,9,10,22,1);c.line(37,9,37,22,2);c.line(12,23,35,23,2)
 # Stone side returns are carved in small joints. Subtle brass pins and
 # stepped edge glaze give the depth visible at native game scale.
 for x in [5,41]:
  c.rect(x,9,2,14,3);c.line(x,10,x,21,1);c.px(x,13,0);c.px(x,20,0)
 c.palette(8,24,32,8,2);c.rect(7,24,34,4,3);c.line(9,24,38,24,0);c.line(8,25,39,25,1)
 c.rect(9,27,30,2,2);c.line(11,29,37,29,3)
 # Brass suspension and steel support. Keep the side bays decorative, not
 # another official badge or new interaction prompt.
 c.rect(22,6,4,4,2);c.line(23,6,25,6,0);c.rect(23,8,2,5,1);c.px(24,9,0)
 # Paired alcove motifs echo the former cyan crystal, flame, and northern star.
 c.palette(16,8,16,16,[5,7,2][kind])
 if kind==0:
  c.poly([(24,9),(31,14),(30,20),(24,23),(18,20),(17,14)],3)
  c.poly([(24,10),(29,14),(28,19),(24,21),(20,19),(19,14)],1)
  c.line(24,12,24,20,0);c.line(21,15,24,12,0);c.line(27,15,24,20,2)
  c.line(20,20,28,20,3);c.px(23,11,0);c.line(18,15,18,19,2);c.line(30,15,30,19,2)
 elif kind==1:
  c.poly([(19,11),(29,11),(31,14),(30,21),(28,23),(20,23),(18,21),(17,14)],3)
  c.poly([(20,13),(28,13),(29,15),(28,20),(20,20),(19,15)],1)
  c.poly([(24,13),(26,16),(25,20),(22,20),(21,17)],0);c.line(23,15,24,19,0)
  c.line(19,15,19,20,3);c.line(29,15,29,20,3);c.line(24,13,24,20,2);c.line(20,21,28,21,2)
  c.rect(21,11,6,1,0);c.line(19,12,24,9,2);c.line(24,9,29,12,2);c.rect(20,22,8,1,1)
 else:
  c.ellipse(24,17,7,7,3);c.ellipse(24,17,6,6,1);c.ellipse(24,17,5,5,2)
  c.line(24,11,24,23,0);c.line(18,17,30,17,0)
  c.line(20,13,28,21,1);c.line(28,13,20,21,1);c.ellipse(24,17,1,1,0);c.px(24,11,0);c.px(24,23,0);c.px(18,17,0);c.px(30,17,0)
 # Thin bracket and lower shadow keep the housing joined to its recess.
 c.rect(20,23,8,1,3);c.px(20,23,0);c.px(27,23,0)
 # Two carved geometric insets, with subtle directional reflection variation.
 for x in [11,34]:
  if kind==0:
   c.line(x,14,x+3,11,1);c.line(x,18,x+3,15,2)
  elif kind==1:
   c.line(x,12,x+3,15,1);c.line(x+3,15,x,18,2)
  else:
   c.px(x+1,13,1);c.px(x+1,20,1);c.line(x,16,x+3,16,2)
 c.px(12 if mirror else 35,23,1)
 if mirror:
  c.p=[row[::-1]for row in c.p];c.ink=[row[::-1]for row in c.ink]
 return c

def image(path,room,art,scale=2):
 def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
 raw=bytearray()
 for y in range(H*16*scale):
  raw.append(0)
  for x in range(W*16*scale):
   xx,yy=x//scale,y//scale;tx,ty=xx//16,yy//16;name=room['cells'][ty*W+tx];tile,sep,pal=name.partition('|');pal=pal if sep else room['theme'];t=art['tiles'][tile];u,v=xx%16,yy%16
   ink=int(t['inks'][(v//8)*2+u//8]);px=int(t['rows'][v][u]);rgb=art['palettes'][pal][ink][px*3:px*3+3];raw.extend((n<<3)|(n>>2)for n in rgb)
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W*16*scale,H*16*scale,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--before',type=Path);p.add_argument('--preview',type=Path);args=p.parse_args();layouts=json.loads(LAYOUT.read_text(encoding='utf-8'));a=json.loads(ART.read_text(encoding='utf-8'));m=next(x for x in layouts if x['id']==ROOM)
 assert (m['width'],m['height'],m['bank'])==(13,12,'mn_echo_champion');assert m['axis']==12
 if args.before:image(args.before,m,a)
 for kind,y in enumerate((4,10,16)):
  for side,x in enumerate((1,22)):
   c=make(kind,side==1)
   for dy in range(2):
    for dx in range(3):
     at=(x+dx,y+dy);block=m['blocks'][at[1]//2*13+at[0]//2]
     assert block==0,('sconce must be genuine wall',at,block)
     t=c.tile(dx*16,dy*16);key='arenaChampionSconce'+hashlib.sha256(json.dumps(t,sort_keys=True).encode()).hexdigest()[:12]
     a['tiles'][key]=t;m['cells'][at[1]*W+at[0]]=key
 active={n for n in m['cells']}
 for key in list(a['tiles']):
  if key.startswith('arenaChampionSconce') and key not in active:del a['tiles'][key]
 ART.write_text(json.dumps(a,indent=2)+'\n',encoding='utf-8');LAYOUT.write_text(json.dumps(layouts,indent=2)+'\n',encoding='utf-8')
 if args.preview:image(args.preview,m,a)