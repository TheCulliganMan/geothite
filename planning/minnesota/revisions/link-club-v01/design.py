"""Author the Link Club's original tile pixels, native layouts and review render.
No external art or libraries. Every 16px cell uses four native 8px 4-ink tiles.
Run with Python 3; JSON files are the actual authored source, PNG optional.
"""
import argparse, json, pathlib, struct, zlib
P=pathlib.Path(__file__).resolve().parent
PAL=[
[[29,30,31],[24,26,28],[16,20,24],[5,8,14]],
[[29,31,31],[12,23,29],[8,13,22],[4,7,13]],
[[31,28,15],[30,19,7],[15,10,6],[5,5,12]],
[[31,24,18],[29,9,8],[17,5,10],[5,5,12]],
[[31,29,23],[28,26,21],[22,20,16],[8,11,16]],
[[26,31,26],[10,23,20],[5,13,14],[3,7,11]],
[[20,25,28],[12,17,23],[6,10,17],[2,4,8]],
[[31,28,31],[17,15,27],[10,8,19],[4,5,12]],
]
T={}
class Tile:
 def __init__(self,name,ink,fill=0):
  self.name='lc'+name;self.inks=str(ink)*4 if isinstance(ink,int) else str(ink); self.a=[[fill]*16 for _ in range(16)]
 def r(self,x,y,w,h,n):
  for yy in range(y,y+h):
   for xx in range(x,x+w):self.a[yy][xx]=n
 def p(self,x,y,n):self.a[y][x]=n
 def finish(self):
  T[self.name]={'inks':self.inks,'rows':[''.join(map(str,row)) for row in self.a]};return self.name

def floor(n,ink):
 t=Tile(n,ink)
 t.r(0,0,16,1,1);t.r(0,0,1,16,1);t.r(1,1,14,1,0);t.r(1,1,1,14,0)
 t.r(15,1,1,15,0); t.r(1,15,15,1,0)
 for x,y in [(5,7),(12,12)]:t.p(x,y,1)
 return t.finish()
floor('floor',0);floor('cream',4)
for i,n in [(3,'red'),(1,'blue'),(2,'gold'),(7,'violet'),(5,'teal')]:
 t=Tile(n+'Mat',i,2)
 t.r(0,0,16,1,3);t.r(0,15,16,1,3);t.r(1,1,14,1,1);t.r(1,14,14,1,1)
 for x,y in [(3,3),(12,3),(3,12),(12,12)]:t.p(x,y,0)
 t.finish()
 t=Tile(n+'Exit',i,2)
 t.r(0,0,16,2,3);t.r(0,13,16,3,3);t.r(1,2,14,1,1);t.r(1,12,14,1,1)
 for y in range(5,10):
  t.r(7-(y-5)//2,y,2+(y-5),1,0)
 t.finish()
 t=Tile(n+'Door','66'+str(i)*2,3)
 t.r(1,1,14,15,2);t.r(2,2,12,14,1);t.r(4,4,8,12,3)
 t.r(5,5,6,11,2);t.r(6,14,4,1,0);t.r(1,0,14,1,0)
 t.finish()
 t=Tile(n+'Column','66'+str(i)*2,3)
 t.r(3,0,10,16,2);t.r(4,0,8,16,1);t.r(5,1,1,14,0);t.r(12,0,1,16,3)
 t.r(2,13,12,2,2);t.r(2,15,12,1,0)
 t.finish()

t=Tile('wall',6,2);t.r(0,0,16,2,3);t.r(0,2,16,1,0);t.r(0,4,16,8,1);t.r(0,12,16,2,2);t.r(0,14,16,1,3);t.r(0,15,16,1,0);t.finish()
t=Tile('rim',6,2);t.r(0,0,16,2,0);t.r(0,3,16,10,1);t.r(0,13,16,1,3);t.r(0,14,16,2,2);t.finish()
t=Tile('void',6,3);t.finish()
for side in ['west','east']:
 t=Tile(side,6,3)
 x=0 if side=='west' else 9
 t.r(x,0,7,16,2);t.r(x+1,0,3,16,1);t.r(x+1,1,1,14,0);t.finish()
t=Tile('rail',6,2);t.r(0,0,16,2,0);t.r(0,2,16,11,1)
t.r(0,13,16,3,3);t.r(1,4,14,1,0);t.finish()
t=Tile('stair',4,2);t.r(2,0,12,16,3)
for y in range(0,16,4):t.r(3,y,10,2,0);t.r(3,y+2,10,1,1)
t.r(1,0,2,16,2);t.r(13,0,2,16,2);t.finish()
for ink,n in [(3,'red'),(1,'blue'),(2,'gold'),(5,'teal'),(7,'violet')]:
 # Reception desks: glazed upper lip, three stacked structural faces,
 # restrained accent strip with one appliance/indicator.
 t=Tile(n+'Desk','00'+str(ink)*2,3)
 t.r(0,0,16,2,0);t.r(0,2,16,6,1);t.r(0,7,16,2,3)
 t.r(1,9,14,6,2);t.r(1,9,14,1,1);t.r(4,11,8,2,0);t.finish()
 t=Tile(n+'Bench','66'+str(ink)*2,3)
 t.r(1,0,14,9,1);t.r(2,1,12,2,0);t.r(1,7,14,8,3)
 t.r(2,8,12,5,1);t.r(2,8,12,1,0);t.r(3,13,2,2,2);t.r(11,13,2,2,2);t.finish()
 t=Tile(n+'Screen','66'+str(ink)*2,3)
 t.r(1,0,14,16,2);t.r(2,1,12,14,1);t.r(3,2,10,11,3)
 t.r(4,3,8,9,2);t.r(5,4,6,1,0);t.r(5,6,3,1,1);t.r(5,8,6,1,0);t.r(4,10,8,2,1)
 t.finish()
 for side in ['L','R']:
  t=Tile(n+'Console'+side,'11'+str(ink)*2,3)
  t.r(1,0,14,1,0);t.r(1,1,14,10,2);t.r(2,2,12,7,1);t.r(3,3,10,5,3)
  t.r(4,4,8,1,0);t.r(5,6,6,1,0);t.r(0,10,16,2,3);t.r(1,12,14,3,2);t.r(2,12,12,1,1)
  t.r(3 if side=='L' else 10,13,4,1,0);t.finish()
 # Translucent cylinders, solid metal base with light vents; two tile columns
 # make a coherent 32px object rather than isolated icon clutter.
 for side in ['L','R']:
  t=Tile(n+'PodTop'+side,'11'+str(ink)*2,3)
  t.r(2,0,12,2,0);t.r(1,2,14,12,2);t.r(3,3,10,10,1)
  t.r(4,4,2,8,0);t.r(9,6,4,5,2);t.r(2,14,12,2,3);t.finish()
  t=Tile(n+'PodBase'+side,'66'+str(ink)*2,3)
  t.r(1,0,14,2,0);t.r(2,2,12,6,1);t.r(2,8,12,7,2);t.r(3,9,10,1,1)
  for x in [4,7,10]:t.r(x,11,2,2,0)
  t.r(2,15,12,1,3);t.finish()
t=Tile('pc','11'+'66',3)
t.r(1,0,14,2,0);t.r(1,2,14,8,2);t.r(2,3,12,6,1);t.r(3,4,10,4,0)
t.r(4,5,7,1,1);t.r(0,10,16,2,3);t.r(2,12,12,2,1);t.r(3,13,10,1,0);t.r(5,15,6,1,2);t.finish()
t=Tile('record','66'+'11',3)
t.r(1,0,14,16,2);t.r(2,1,12,14,1);t.r(3,3,10,10,3)
for y in [4,7,10]:t.r(4,y,8,1,0)
t.finish()
# Integrated two-cell storage/crate, archive reel and stadium service units.
for color,ink in [('red',3),('gold',2),('blue',1)]:
 for edge in range(2):
  t=Tile(color+'Cabinet'+str(edge),'66'+str(ink)*2,3)
  t.r(0,0,16,2,0);t.r(0,2,16,8,2);t.r(1,3,14,6,3)
  t.r(3,4,10,4,1);t.r(0,10,16,1,0);t.r(1,11,14,4,2)
  t.r(2,12,12,1,1)
  for x in [3,7,11]:t.p(x,13,0)
  t.finish()
t=Tile('plant','55'+'44',3)
for x,y,w,h in [(6,0,4,8),(2,3,12,5),(4,8,8,3)]:t.r(x,y,w,h,1)
t.r(3,4,3,2,0);t.r(10,3,3,2,0);t.r(5,11,6,4,2);t.r(6,12,4,3,1);t.finish()
# 5x7 letter shapes, composed in exact native pixels across contiguous title tiles.
FONT={
'A':['01110','10001','10001','11111','10001','10001','10001'],
'B':['11110','10001','10001','11110','10001','10001','11110'],
'C':['01111','10000','10000','10000','10000','10000','01111'],
'D':['11110','10001','10001','10001','10001','10001','11110'],
'E':['11111','10000','10000','11110','10000','10000','11111'],
'F':['11111','10000','10000','11110','10000','10000','10000'],
'G':['01111','10000','10000','10111','10001','10001','01111'],
'H':['10001','10001','10001','11111','10001','10001','10001'],
'I':['11111','00100','00100','00100','00100','00100','11111'],
'K':['10001','10010','10100','11000','10100','10010','10001'],
'L':['10000','10000','10000','10000','10000','10000','11111'],
'M':['10001','11011','10101','10101','10001','10001','10001'],
'N':['10001','11001','10101','10011','10001','10001','10001'],
'O':['01110','10001','10001','10001','10001','10001','01110'],
'P':['11110','10001','10001','11110','10000','10000','10000'],
'R':['11110','10001','10001','11110','10100','10010','10001'],
'S':['01111','10000','10000','01110','00001','00001','11110'],
'T':['11111','00100','00100','00100','00100','00100','00100'],
'U':['10001','10001','10001','10001','10001','10001','01110'],
'V':['10001','10001','10001','10001','10001','01010','00100'],
'W':['10001','10001','10001','10101','10101','11011','10001'],
'X':['10001','10001','01010','00100','01010','10001','10001'],
'Y':['10001','10001','01010','00100','00100','00100','00100'],
' ':['00000']*7,
}
def sign(label,count,pal):
 total=count*16; canvas=[[3]*total for _ in range(16)]
 for y in [1,13]:
  for x in range(1,total-1):canvas[y][x]=1
 for y in range(2,13):canvas[y][1]=canvas[y][total-2]=1
 start=(total-(len(label)*6-1))//2
 for index,letter in enumerate(label):
  for y,row in enumerate(FONT[letter]):
   for x,bit in enumerate(row):
    if bit=='1':canvas[y+4][start+index*6+x]=0
 names=[]
 for n in range(count):
  t=Tile(label.replace(' ','')+'_'+str(count)+'_'+str(pal)+'_'+str(n),pal)
  t.a=[row[n*16:n*16+16] for row in canvas];names.append(t.finish())
 return names

# Existing native block identities are kept in the original upper-left region.
# No original FLOOR, PC, COUNTER, DOOR, ladder or warp changes permission.
LOBBY_OLD=[
[0x13,0x31,0x2b,0x0b,0x0a,0x0b,0x18,0x19],
[0x05,0x32,0x38,0x28,0x38,0x0f,0x15,0x16],
[0x04]*8,[0x10,0x04,0x04,0x2d,0x29,0x2d,0x29,0x04]]
POD_OLD=[
[0x16]*5,[0x17,0x18,0x22,0x1a,0x17],
[0x17,0x1c,0x21,0x1e,0x17],[0x17,0x1f,0x1b,0x20,0x17]]
F=0x04;W=0x00
lobby=[row+ext for row,ext in zip(LOBBY_OLD,[
 [W,W,W,W,W,W],[F,5,5,8,5,W],[F,F,F,F,F,W],[F,F,F,F,F,W]])]
lobby += [[W,F,W,W,F,F,F,F,F,W,W,F,F,W],
 [W,F,F,F,F,F,F,F,5,F,F,5,F,W],
 [W,5,W,F,5,F,F,F,F,F,5,F,F,W],[W]*14]
# Pods' old exit is a recessed south door on the west console bay.
# A right-hand gallery extends beyond it. No former cell is removed or moved.
def pod(colosseum=False):
 old=[row[:] for row in POD_OLD]
 if colosseum:old[1][2]=0x19;old[2][2]=0x1d
 F=0x17;W=0x03
 return [row+ext for row,ext in zip(old,[
 [W,W,W,W,W,W],[F,W,W,W,W,W],([F,F,F,F,F,W] if colosseum else [F,W,W,W,W,W]),[F,F,F,F,F,W]])]+[
 [W]*5+[F,F,F,F,F,W],
 [W]*5+([F,0x10,0x10,0x10,F,W] if colosseum else [F,W,W,W,F,W]),
 [W]*5+[W]*6]
# Collision dictionaries from the original named native banks, only addresses used.
POKE={0x00:'WWWW',0x04:'FFFF',0x05:'CCFF',0x08:'WWFP',0x0a:'WDFF',0x0b:'WWWW',
      0x0f:'WWFW',0x10:'FFLF',0x13:'WWFF',0x15:'WDFF',0x16:'WWFW',0x18:'WWWW',0x19:'WWWW',
      0x29:'WFFF',0x2b:'WDFF',0x2d:'WWFF',0x31:'WWFW',0x32:'PWFW',0x38:'WFFF',0x28:'WWFW'}
GATE={0x03:'WWWW',0x10:'CCFF',0x16:'WWFF',0x17:'FFFF',0x18:'FFFF',0x19:'FFWW',0x1a:'FFFF',
      0x1b:'FFLL',0x1c:'FFFF',0x1d:'WWFF',0x1e:'FFFF',0x1f:'FFFF',0x20:'FFFF',0x21:'CCFF',0x22:'FFFF'}

class Room:
 def __init__(self,name,bank,blocks,coll,accent):
  self.name=name;self.bank=bank;self.blocks=blocks;self.w=len(blocks[0])*2;self.h=len(blocks)*2
  self.c=[];self.tiles={};self.palette_details={}
  for y in range(self.h):
   row=[]
   for x in range(self.w):
    v=coll[blocks[y//2][x//2]][(y%2)*2+x%2];row.append(v)
    tile={'F':'cream' if name=='Pokecenter2F' else 'floor','W':'wall','C':accent+'Desk','P':'pc','D':accent+'Door','L':'stair' if name=='Pokecenter2F' else accent+'Exit'}[v]
    self.tiles[x,y]='lc'+tile
   self.c.append(row)
 def at(self,x,y,t):
  self.tiles[x,y]=t if t.startswith('lc') else 'lc'+t
 def band(self,x,y,tiles):
  for i,t in enumerate(tiles):self.at(x+i,y,t)
 def paint(self,x,y,w,h,t,sem=None):
  for yy in range(y,y+h):
   for xx in range(x,x+w):
    if sem is None or self.c[yy][xx] in sem:self.at(xx,yy,t)
 def label(self,x,y,s,count,pal):
  self.band(x,y,sign(s,count,pal))
 def zone(self,x,y,w,h,ink,kind):
  # A single continuous inlaid floor rather than a repeating tile carpet.
  W,H=w*16,h*16
  a=[[2]*W for _ in range(H)]
  for yy in range(H):
   for xx in range(W):
    if min(xx,yy,W-1-xx,H-1-yy)<2:a[yy][xx]=3
    elif min(xx,yy,W-1-xx,H-1-yy)==3:a[yy][xx]=1
    elif min(xx,yy,W-1-xx,H-1-yy)==5:a[yy][xx]=0
    else:
     u=xx-W//2;v=yy-H//2
     if kind=='court' and (abs(u)==1 or abs(v*v+u*u-20*20)<18):a[yy][xx]=0
     elif kind=='trade' and (abs(abs(u)-abs(v))==0 and abs(u)<18):a[yy][xx]=1
     elif kind=='time' and abs(abs(u)+abs(v)-21)<2:a[yy][xx]=1
     elif kind=='hall' and (yy in (9,H-10) and (xx//8)%2==0):a[yy][xx]=1
  for j in range(h):
   for i in range(w):
    if self.c[y+j][x+i]!='F':continue
    t=Tile(self.name+kind+str(x)+'_'+str(y)+'_'+str(i)+'_'+str(j),ink)
    t.a=[row[i*16:i*16+16] for row in a[j*16:j*16+16]]
    self.at(x+i,y+j,t.finish())
 def details(self):
  assert len(self.tiles)==self.w*self.h
  return [[x,y,f'{self.blocks[y//2][x//2]:02x}',self.tiles[x,y]] for y in range(self.h) for x in range(self.w) if (x,y) not in self.palette_details]

L=Room('Pokecenter2F','pokecenter',lobby,POKE,'teal')
# Wayfinding is on the actual wall, not a floating ring of fake furniture.
L.label(0,0,'LINK CLUB',4,1)
# Preserve the real paired trade and mobile doors at x5/6, battle x9/10.
for x,color in [(5,'red'),(6,'red'),(9,'blue'),(10,'blue')]: L.at(x,0,color+'Door')
for x,color in [(4,'red'),(7,'red'),(8,'blue'),(11,'blue'),(12,'gold'),(14,'gold'),(15,'gold')]:
 L.at(x,0,color+'Column')
L.at(13,0,'goldScreen');L.at(13,2,'goldDoor')
L.label(16,0,'NETWORK DESK',5,5);L.label(21,0,'PC',3,1)
for x,color in [(4,'red'),(6,'red'),(8,'blue'),(10,'blue'),(12,'gold'),(14,'gold')]:
 if L.c[2][x]=='W':L.at(x,2,color+'Desk')
L.at(7,3,'record');L.at(2,2,'pc')
# Three color-coded waiting lanes stop before the walking concourse.
for x,color in [(4,'red'),(8,'blue'),(12,'gold')]:
 L.paint(x,4,2,2,color+'Mat','F')
# Right wing has a genuine PC and information desk, lounge seats at the south.
L.paint(18,2,4,1,'tealDesk','C');L.at(23,3,'pc')
L.at(18,2,'tealDesk');L.at(20,2,'record');L.at(22,2,'blueScreen');L.at(23,2,'blueScreen')
L.paint(0,7,1,1,'stair');L.paint(0,8,2,6,'west');L.paint(26,0,2,14,'east')
L.paint(0,14,28,2,'rim')
for x,color in [(4,'red'),(14,'blue'),(22,'gold')]:L.paint(x,10,4,1,color+'Bench','C')
L.zone(4,8,20,2,5,'hall')
# Same actual 2x7 west-pod layout, distinct galleries beyond its preserved
# recessed lower exit. Every floor and machine stays a native collision.
rooms=[L]
for name,accent,ink,header in [('TradeCenter','red',3,'TRADE EXCHANGE'),('Colosseum','blue',1,'BATTLE GALLERY'),('TimeCapsule','gold',2,'TIME ARCHIVE')]:
 R=Room(name,'gate',pod(name=='Colosseum'),GATE,accent)
 R.label(0,0,{'TradeCenter':'TRADE','Colosseum':'BATTLE','TimeCapsule':'TIME'}[name],5,ink)
 R.label(10,0,header,6,ink)
 R.paint(20,0,2,12,'east');R.paint(0,8,10,6,'void');R.paint(10,12,12,2,'rim')
 R.zone(2,2,6,5,ink,'hall');R.band(4,4,[accent+'ConsoleL',accent+'ConsoleR'])
 R.at(4,7,accent+'Exit');R.at(5,7,accent+'Exit')
 # Doors stay at the old coordinates, with a solid cutoff below.
 R.paint(0,8,10,1,'rim')
 if name=='TradeCenter':
  R.at(12,2,'redScreen');R.at(13,2,'redScreen')
  R.band(14,3,['redPodBaseL','redPodBaseR','bluePodBaseL','bluePodBaseR'])
  R.band(14,2,['redPodTopL','redPodTopR','bluePodTopL','bluePodTopR'])
  R.at(18,3,'record')
  R.zone(12,4,8,4,3,'trade')
  R.paint(12,10,4,1,'redBench','C');R.band(16,10,['redCabinet0','redCabinet1'])
 elif name=='Colosseum':
  R.label(12,2,'LINK RECORD',6,1)
  R.at(15,3,'record')
  R.zone(12,4,8,6,1,'court')
  # Actual spectator walkways and rail-backed benches around the court.
  R.paint(12,10,4,1,'blueBench','C');R.paint(16,10,4,1,'blueBench','C')
 else:
  R.at(12,2,'goldScreen');R.at(13,2,'goldScreen')
  R.band(14,3,['violetPodBaseL','violetPodBaseR','goldPodBaseL','goldPodBaseR'])
  R.band(14,2,['violetPodTopL','violetPodTopR','goldPodTopL','goldPodTopR'])
  R.at(18,3,'record')
  R.zone(12,4,8,4,2,'time');R.paint(12,10,4,1,'goldBench','C');R.band(16,10,['goldCabinet0','goldCabinet1'])
 rooms.append(R)

# Second-pass native art: draw coherent fixtures as complete pixel compositions
# and then fit each 8px quadrant to its nearest genuine four-ink palette.
# No rescaled stock images or arbitrary colors are allowed in final cells.
from math import sqrt
class Canvas:
 def __init__(self,room,x,y,w,h):
  self.room=room;self.x=x;self.y=y;self.w=w*16;self.h=h*16
  self.a=[]
  for v in range(self.h):
   row=[]
   for u in range(self.w):
    t=T[room.tiles[x+u//16,y+v//16]]
    row.append(tuple(PAL[int(t['inks'][(v%16)//8*2+(u%16)//8])][int(t['rows'][v%16][u%16])]))
   self.a.append(row)
 def pix(self,x,y,c):
  if 0<=x<self.w and 0<=y<self.h:self.a[y][x]=tuple(c)
 def box(self,x,y,w,h,c):
  for yy in range(y,y+h):
   for xx in range(x,x+w):self.pix(xx,yy,c)
 def oval(self,x,y,w,h,c):
  for yy in range(y,y+h):
   for xx in range(x,x+w):
    if ((xx-x-(w-1)/2)/(w/2))**2+((yy-y-(h-1)/2)/(h/2))**2<=1:self.pix(xx,yy,c)
 def line(self,x,y,x2,y2,c,n=1):
  d=max(abs(x-x2),abs(y-y2),1)
  for i in range(d+1):self.box(round(x+(x2-x)*i/d),round(y+(y2-y)*i/d),n,n,c)
 def bevel(self,x,y,w,h,ink,depth=3):
  hi,mid,lo,edge=PAL[ink]
  self.box(x+1,y+2,w,h,INK);self.box(x,y,w,h,edge)
  self.box(x+1,y+1,w-2,h-2,lo);self.box(x+2,y+2,w-4,h-depth-3,mid)
  self.box(x+2,y+2,w-4,1,hi);self.box(x+2,y+3,1,h-depth-5,hi)
  self.box(x+2,y+h-depth-1,w-4,1,edge)
 def seal(self,name):
  for ty in range(self.h//16):
   for tx in range(self.w//16):
    inks=[];tile=Tile(name+str(tx)+'_'+str(ty),0)
    for qy in range(2):
     for qx in range(2):
      pixels=[self.a[ty*16+qy*8+v][tx*16+qx*8+u] for v in range(8) for u in range(8)]
      counts={}
      for p in pixels:counts[p]=counts.get(p,0)+1
      def err(p,k):return sum((a-b)**2 for a,b in zip(p,k))
      def fit(ink):return sum(n*min(err(p,k) for k in PAL[ink]) for p,n in counts.items())
      ink=min(range(8),key=fit);inks.append(str(ink))
      for i,p in enumerate(pixels):tile.a[qy*8+i//8][qx*8+i%8]=min(range(4),key=lambda k:err(p,PAL[ink][k]))
    tile.inks=''.join(inks)
    self.room.at(self.x+tx,self.y+ty,tile.finish())

INK=PAL[6][3];STEEL=PAL[6][1];SHADOW=PAL[6][2];SILVER=PAL[6][0]
LIGHT=PAL[0][0];WHITE=PAL[1][0];CYAN=PAL[1][1];NAVY=PAL[1][2]
GOLD=PAL[2][1];SUN=PAL[2][0];DARKGOLD=PAL[2][2]
RED=PAL[3][1];RUBY=PAL[3][2];PEACH=PAL[3][0]
TEAL=PAL[5][1];MINT=PAL[5][0];DARKTEAL=PAL[5][2]
LILAC=PAL[7][0];VIOLET=PAL[7][1];DARKVIOLET=PAL[7][2]

def panel(c,x,y,w,h,ink=6):
 c.bevel(x,y,w,h,ink);c.box(x+3,y+4,w-6,h-9,INK)
 # Dark recessed hatch, brass hinge and highlights.
 c.box(x+4,y+5,w-8,1,STEEL);c.box(x+w-5,y+6,1,h-12,STEEL)
 for i in (x+2,x+w-3):
  c.pix(i,y+2,SILVER);c.pix(i,y+h-3,SILVER)
def screen(c,x,y,w,h,ink=1,mode=0):
 panel(c,x,y,w,h,6)
 hi,mid,lo,_=PAL[ink]
 c.box(x+4,y+5,w-8,h-10,lo)
 c.box(x+5,y+6,w-10,1,mid)
 if mode==0:
  for i in range(3):
   c.box(x+6,y+9+i*4,max(2,w-14-i*3),1,hi)
 elif mode==1:
  for i in range(4):
   bx=x+6+i*4;c.box(bx,y+h-7-(i%3+1)*3,2,(i%3+1)*3,mid)
  c.box(x+5,y+h-7,w-10,1,hi)
 else:
  for i in range(3):
   c.line(x+6,y+8+i*4,x+w-7,y+10+i*4,mid)
  c.oval(x+w//2-3,y+h//2-3,6,6,hi)
 c.box(x+w//2-2,y+h-4,4,1,mid)
def planter(c,x,y,w=16):
 # Large original potted broadleaf plant, mounted on a blocked tile.
 c.oval(x+2,y+18,w-2,5,SHADOW)
 c.box(x+4,y+13,w-8,8,INK);c.box(x+5,y+14,w-10,5,DARKGOLD);c.box(x+5,y+14,w-10,1,GOLD)
 for px,py,pw,ph in [(x+3,y+2,w-7,12),(x+1,y+6,w-3,8),(x+7,y+1,w-9,10)]:
  c.oval(px,py,pw,ph,DARKTEAL);c.oval(px+1,py+1,max(3,pw-2),max(3,ph-3),TEAL)
 c.line(x+7,y+11,x+3,y+5,MINT);c.line(x+7,y+11,x+10,y+3,MINT)
def bench(c,x,y,w,ink):
 c.bevel(x,y,w,15,6,4);c.box(x+3,y+3,w-6,7,PAL[ink][2]);c.box(x+4,y+3,w-8,2,PAL[ink][1])
 for k in range(3):
  xx=x+4+k*(w-8)//3
  c.box(xx,y+8,(w-10)//3,4,PAL[ink][1]);c.box(xx,y+8,(w-10)//3,1,PAL[ink][0])
 c.box(x+2,y+12,3,2,INK);c.box(x+w-5,y+12,3,2,INK)
def conduit(c,x,y,x2,y2,color):
 # dual rim-lit transmission conduits and discrete emitted-light highlights
 c.line(x,y,x2,y2,INK,7);c.line(x+1,y+1,x2+1,y2+1,STEEL,5);c.line(x+2,y+2,x2+2,y2+2,color,3)
 c.line(x+3,y+2,x2+3,y2+2,WHITE,1)
def tube(c,x,y,ink):
 hi,mid,lo,edge=PAL[ink]
 # Transparent pod, ribbed metallic framing, suspended internal transfer ring.
 c.oval(x+1,y+43,35,7,INK);c.box(x+2,y+6,32,34,edge);c.oval(x+2,y,32,13,edge)
 c.oval(x+4,y+2,28,11,STEEL);c.box(x+4,y+7,28,26,STEEL)
 c.box(x+6,y+9,24,22,lo);c.box(x+8,y+11,20,18,mid)
 c.box(x+9,y+11,3,18,hi);c.box(x+25,y+12,2,16,edge)
 c.oval(x+9,y+17,17,8,edge);c.oval(x+11,y+18,13,6,hi);c.oval(x+14,y+19,7,4,mid)
 c.oval(x+3,y+30,30,10,edge);c.oval(x+5,y+31,26,7,SILVER);c.box(x+4,y+35,28,9,SHADOW)
 for px in range(x+8,x+28,5):c.box(px,y+38,3,3,hi)
 c.box(x+4,y+44,28,2,INK)
def stellar(c,cx,cy,col):
 c.oval(cx-11,cy-11,23,23,INK);c.oval(cx-9,cy-9,19,19,col)
 c.oval(cx-6,cy-6,13,13,SHADOW)
 c.line(cx-6,cy,cx+6,cy,LIGHT);c.line(cx,cy-6,cx,cy+6,LIGHT)
 c.oval(cx-2,cy-2,5,5,LIGHT)
def arc(c,cx,cy,rx,ry,ink):
 hi,mid,lo,edge=PAL[ink]
 for yy in range(cy-ry,cy+ry+1):
  for xx in range(cx-rx,cx+rx+1):
   s=((xx-cx)/rx)**2+((yy-cy)/ry)**2
   if 0.70<=s<=1.06:c.pix(xx,yy,edge)
   if 0.79<=s<=0.98:c.pix(xx,yy,mid if yy>cy else hi)
   if 0.84<=s<=0.89:c.pix(xx,yy,hi)
def duct_wall(c,x,y,w,h,ink=6):
 c.box(x,y,w,h,INK);c.box(x+1,y+1,w-2,h-2,SHADOW);c.box(x+2,y+2,w-4,2,SILVER)
 c.box(x+2,y+h-5,w-4,3,STEEL)
 for xx in range(x+5,x+w-4,8):
  c.box(xx,y+6,2,h-12,STEEL);c.pix(xx,y+6,SILVER)
# Lobby: linked alcoves rather than flat open carpet. New wood-warm floor is
# crossed by continuous teal wayfinding; machines / benches are solid geometry.
c=Canvas(L,0,0,28,4)
# service wall panels; individual labeled reception door banks remain the actual
# native portal tiles. Window clusters behind staff provide visible depth.
for x,ink in [(4,3),(8,1),(12,2)]:
 # panel in north wall row 0; portal door art retained from first-pass
 xx=x*16
 c.box(xx,1,16,13,INK); c.box(xx+1,2,14,11,PAL[ink][2]);c.box(xx+2,3,12,2,PAL[ink][1]);c.box(xx+2,6,12,1,PAL[ink][0])
c.seal('LobbyWall')
c=Canvas(L,16,0,10,4)
# This extends only wall/counter art; software PC remains precisely x23,3.
c.box(0,16,c.w,16,INK);c.box(0,17,c.w,2,SILVER)
for i,x in enumerate([4,36,68,100]):screen(c,x,19,28,13,5 if i<2 else 1,i%3)
# Actual network desk's counter lip remains in row 2, with separate keyboard and
# two lit status displays on solid counter squares.
panel(c,31,33,29,14,5);screen(c,63,32,22,14,5,1)
c.seal('LobbyNetwork')
# Waiting bench islands (existing solid counter collisions) are now distinctive
# actual upholstered furniture.
for x,ink in [(4,3),(14,1),(22,2)]:
 w=2 if x==22 else 4
 c=Canvas(L,x,10,w,1);bench(c,0,0,w*16,ink);c.seal('LobbySeat'+str(x))
# Trade: paired mechanized transport cylinders physically built into the
# eastern wall; 3D-stepped base and conduits meet the distribution terminal.
trade=next(r for r in rooms if r.name=='TradeCenter')
c=Canvas(trade,12,2,8,4)
duct_wall(c,0,0,128,24,6)
# two raised portal frames with an integrated exchange control in between
conduit(c,22,7,100,7,CYAN)
tube(c,8,8,3);tube(c,79,8,1)
screen(c,46,10,31,25,5,2)
c.bevel(42,35,42,18,6,4)
for q in range(4):c.box(47+q*8,39,5,4,[RED,PEACH,CYAN,MINT][q])
# narrow fluorescent floor strip in front of the fixture as wayfinding
c.box(31,54,65,3,INK);c.box(32,55,63,1,CYAN)
c.seal('TradeMachine')
# Battle center: broad full court plus stepped bank of individual spectator
# seating and real score display, no cloned transfer pods.
arena=next(r for r in rooms if r.name=='Colosseum')
c=Canvas(arena,12,2,8,2)
duct_wall(c,0,0,128,32,6)
screen(c,5,3,30,23,1,1);screen(c,42,1,45,30,1,2);screen(c,94,3,29,23,3,1)
c.box(43,25,43,2,SUN);c.seal('ArenaScore')
c=Canvas(arena,12,4,8,6)
# Inlaid competition turf, rounded corners and center seal. Court is walkable.
c.box(0,0,128,96,INK);c.box(2,2,124,92,NAVY);c.box(5,5,118,86,DARKTEAL);c.box(8,8,112,80,TEAL)
for p in range(10,110,8):c.box(p,10,3,1,MINT);c.box(p,85,3,1,MINT)
c.box(13,13,102,1,WHITE);c.box(13,82,102,1,WHITE);c.box(13,13,1,70,WHITE);c.box(114,13,1,70,WHITE)
c.box(64,14,1,68,WHITE);arc(c,64,48,20,20,5)
# Two mirrored goal boxes, and an outlined central compass medallion
for xx in [14,94]:
 c.box(xx,27,20,2,WHITE);c.box(xx,69,20,2,WHITE);c.box(xx+(18 if xx==14 else 0),27,2,44,WHITE)
stellar(c,64,48,SUN);c.seal('ArenaTurf')
for x in [12,16]:
 c=Canvas(arena,x,10,2,1);bench(c,0,0,32,1);c.seal('ArenaSpectators'+str(x))
# Time Capsule: a magnificent round clock-gate, suspended star core, brass and
# violet ribs, grounded machinery and radial floor inlay. Unlike trade pods.
time=next(r for r in rooms if r.name=='TimeCapsule')
c=Canvas(time,12,2,8,4)
duct_wall(c,0,0,128,28,6)
screen(c,0,3,22,24,2,2);screen(c,108,3,20,24,7,0)
# Big circular aperture, phosphor ring and physically layered base.
c.oval(18,0,92,58,INK);c.oval(23,2,82,52,DARKGOLD);c.oval(27,5,74,46,GOLD)
c.oval(31,8,66,40,DARKVIOLET);c.oval(36,11,56,34,INK);c.oval(39,13,50,30,DARKVIOLET)
arc(c,64,27,27,16,7);arc(c,64,27,35,20,2)
# radial notches and a central chrono core
for xx,yy in [(62,5),(62,47),(32,25),(94,25),(43,10),(83,10),(43,42),(83,42)]:c.box(xx,yy,4,3,SUN)
stellar(c,64,27,LILAC)
c.bevel(35,47,58,14,2,4);c.box(40,51,48,3,INK)
for i in range(8):c.box(42+i*6,52,3,2,SUN if i%2 else VIOLET)
c.seal('TimeGate')
# Time archive floor radial sight line, small inlaid star steps instead of rug.
c=Canvas(time,12,6,8,4)
c.box(0,0,128,64,PAL[7][3]);c.box(1,1,126,62,DARKVIOLET)
arc(c,64,31,55,28,7);arc(c,64,31,44,22,2);arc(c,64,31,29,15,7)
stellar(c,64,31,SUN)
for x,y in [(13,31),(112,31),(62,5),(62,57),(26,13),(102,13),(26,48),(102,48)]:c.box(x,y,3,3,LILAC)
c.seal('TimeInlay')


# The second-pass rooms must also have purpose at the actual original link
# station. These floor strips are low, inlaid in the tile, and unobstructed.
# The native console footprint stays fixed between actual partner positions.
for R,ink in [(trade,3),(arena,1),(time,2)]:
 c=Canvas(R,2,2,6,5)
 hi,mid,lo,dark=PAL[ink]
 # Tile-lined left station approach. Each partner has a distinct docking mark.
 c.box(0,0,96,80,dark);c.box(2,2,92,76,lo);c.box(4,4,88,72,STEEL)
 c.box(7,7,82,66,lo)
 for x in (13,67):
  c.oval(x-7,36,26,25,dark);c.oval(x-5,38,22,21,mid);c.oval(x-3,40,18,17,lo)
  c.box(x+3,44,4,8,hi);c.box(x,47,10,2,hi)
 # The central 32×16 console is physically solid in the old native room.
 # A single crisp silhouette gives the player an unmistakable interaction post.
 c.bevel(32,32,32,16,6,4)
 c.box(35,35,26,7,dark)
 if R.name=='TradeCenter':
  c.box(37,36,9,5,RUBY);c.box(50,36,9,5,NAVY)
  c.line(39,38,57,38,LIGHT)
 elif R.name=='Colosseum':
  c.box(36,36,11,5,NAVY);c.box(49,36,11,5,RUBY)
  c.box(46,37,4,2,WHITE)
 else:
  c.box(35,36,26,5,DARKGOLD);c.oval(44,35,9,7,SUN);c.box(48,37,1,3,INK)
 c.box(34,44,28,1,mid)
 # Actual walkway approach: twin arrows connect visually to console positions.
 for x in (14,76):
  c.box(x,60,3,9,hi);c.line(x-4,63,x+1,58,hi);c.line(x+6,63,x+1,58,hi)
 c.seal('OriginalStation'+R.name)

# Three lobby alcoves: sign panels, polished service floor/front mats and
# solid furniture instead of a giant blank empty foreground. Original
# reception paths remain empty. The furniture uses new counter cells only.
for x,ink in [(4,3),(8,1),(12,2)]:
 c=Canvas(L,x,4,2,2)
 hi,mid,lo,dark=PAL[ink]
 c.box(0,0,32,32,dark);c.box(1,1,30,30,lo);c.box(3,3,26,26,mid)
 c.box(5,5,22,22,lo);c.box(9,17,14,2,hi);c.box(9,20,14,1,mid)
 if ink==3:
  c.line(9,13,20,13,hi,2);c.line(19,10,23,13,hi);c.line(19,16,23,13,hi)
 elif ink==1:
  c.line(8,8,23,18,hi,2);c.line(23,8,8,18,hi,2)
 else:
  c.oval(10,7,12,12,hi);c.oval(12,9,8,8,lo);c.line(16,10,16,14,hi)
 c.seal('ReceptionMat'+str(x))
# Real low coffee/data tables: these occupy newly introduced solid counters.
for x,ink in [(4,3),(14,1),(22,2)]:
 w=2 if x==22 else 4
 c=Canvas(L,x,12,w,1)
 c.bevel(1,1,w*16-2,14,6,4)
 c.box(5,3,w*16-10,7,PAL[ink][2]);c.box(6,4,w*16-12,1,PAL[ink][1])
 # Laptop and small cup or botanical desk ornament on the solid tabletop.
 screen(c,w*8-8,2,15,12,5,0)
 c.oval(8,5,5,5,SUN);c.oval(9,6,3,3,DARKGOLD)
 c.oval(w*16-14,4,7,6,DARKTEAL);c.oval(w*16-13,5,5,4,TEAL)
 c.seal('LobbyTables'+str(x))
# Physically identifiable info terminals at front edge of the two east machines.
for R,ink in [(trade,3),(time,2)]:
 c=Canvas(R,18,5,2,1)
 screen(c,0,0,27,16,ink,0);c.seal('EastInfo'+R.name)


# Finish wayfinding and preserve actual collision silhouettes. The old Battle
# room has an extra solid screen above its console; visibly show that obstacle.
c=Canvas(arena,4,3,2,1)
screen(c,0,0,32,16,1,2);c.seal('ArenaOldConsoleWall')
# Service labels on solid original north-wall cells; the doors stay unchanged.
L.label(6,1,'TRADE',2,3)
L.label(10,1,'BATTLE',3,1)
L.label(13,1,'TIME',3,2)
# Art-deco central wayfinding in the open concourse: path-integrated compass,
# radial gold highlights, small arrow markers toward each real reception alcove.
c=Canvas(L,4,8,20,2)
c.box(0,0,320,32,INK);c.box(2,2,316,28,DARKTEAL);c.box(4,4,312,24,TEAL)
c.box(6,6,308,1,MINT);c.box(6,25,308,1,MINT)
for x in [16,48,82,114,206,238,272,304]:
 c.box(x,14,5,4,MINT)
 c.line(x-3,14,x+2,10,MINT);c.line(x+7,14,x+2,10,MINT)
c.oval(140,1,40,30,INK);c.oval(142,3,36,26,DARKGOLD);c.oval(145,5,30,22,GOLD);stellar(c,160,16,SUN)
c.seal('LobbyCentralCompass')
# Architectural decorative pilasters on the actual solid side edges, alternating
# ribbed uplights and dark wall sections rather than blank bands.
for x in [0,26]:
 c=Canvas(L,x,8,2,6)
 for y in [1,38,75]:
  c.bevel(3,y,26,18,6,5);c.box(7,y+4,18,7,DARKTEAL);c.box(8,y+5,16,2,TEAL);c.box(8,y+5,16,1,MINT)
  c.box(10,y+14,12,2,SILVER)
 c.seal('LobbySideLight'+str(x))


# Third art pass: the native 16px view is an actual building rather than a
# diagram. Patterned limestone/ceramic, deep millwork, small floor inlays,
# architectural copper trim and purposeful furniture unify the complex.
def finish_floor(room,ink,variant):
 t=Tile('FinishFloor'+room.name+str(variant),ink,0)
 # Staggered 32px slab joints; bevel on north/west, restrained mottled pixels.
 if variant%2==0:t.r(0,0,1,16,1)
 if variant<2:t.r(0,0,16,1,1)
 else:t.r(0,15,16,1,1)
 for x,y in [(3,4),(8,11),(13,7),(5,13)]:
  if (x+y+variant)%3==0:t.r(x,y,2,1,1)
 if variant==0:t.p(15,15,2)
 return t.finish()
for R,ink in [(L,4),(trade,0),(arena,0),(time,4)]:
 names=[finish_floor(R,ink,i) for i in range(4)]
 for y in range(R.h):
  for x in range(R.w):
   if R.tiles[x,y] in ('lcfloor','lccream'):
    R.at(x,y,names[(x+2*(y%2))%4])
def wallpier(c,x,y,w,h,accent):
 # Brass-capped pilasters, fluted lower panels and ceramic sill. Depth comes
 # from a solid base shadow, specular bevel, and several staggered highlights.
 hi,mid,lo,edge=PAL[accent]
 c.box(x,y,w,h,INK);c.box(x+1,y+1,w-2,h-2,SHADOW)
 c.box(x+1,y+1,w-2,2,hi);c.box(x+3,y+3,w-6,2,mid)
 c.box(x+4,y+5,w-8,h-10,edge)
 for u in range(x+5,x+w-5,3):
  c.box(u,y+6,1,h-12,mid)
 c.box(x+2,y+h-5,w-4,2,lo);c.box(x+1,y+h-3,w-2,2,hi)
def walltile(room,x,y,ink):
 c=Canvas(room,x,y,1,1);wallpier(c,0,0,16,16,ink);c.seal(room.name+'Pier'+str(x)+'_'+str(y))
# Reception architecture follows native solid cells only. Bright colored frames
# and metallic service fronts enclose each distinct actual receptionist path.
for x,ink in [(3,3),(7,1),(11,2),(15,2)]:
 if L.c[3][x]=='W':walltile(L,x,3,ink)
for x,ink in [(4,3),(6,3),(8,1),(10,1),(12,2),(14,2)]:
 if L.c[2][x] != 'W':continue
 c=Canvas(L,x,2,1,1)
 c.bevel(0,1,16,15,6,4);c.box(1,1,14,4,PAL[ink][1]);c.box(1,1,14,1,PAL[ink][0])
 if x%4==0:
  c.box(3,4,10,6,INK);c.box(4,5,8,3,TEAL);c.box(4,5,8,1,MINT)
 else:
  c.box(3,7,10,3,INK);c.box(4,8,8,1,PAL[ink][0]);c.box(5,12,6,2,GOLD)
 c.seal('FrontDesk'+str(x))
# A proper entrance stair bay: original ladder at (0,7), open one-tile landing,
# the decorative brass identification plaque on the adjacent solid side wall.
c=Canvas(L,0,6,1,2)
c.box(0,16,16,16,INK)
for y in range(16,31,4):
 c.box(2,y,12,3,DARKGOLD);c.box(3,y,10,1,SUN);c.box(2,y+2,12,1,SHADOW)
c.box(0,16,2,16,STEEL);c.box(14,16,2,16,STEEL)
c.seal('LobbyEntranceStep')
# Distinct lounge carpet under each island: color, little woven corners and
# central inlaid diamonds, with authentic walk space around every piece.
for x,ink,w in [(3,3,6),(13,1,6),(21,2,4)]:
 # Preserve all actual furnishings. Only floor receives the carpet layer.
 c=Canvas(L,x,10,w,4)
 original={(xx,yy):L.tiles[xx,yy] for yy in range(10,14) for xx in range(x,x+w) if L.c[yy][xx]!='F'}
 hi,mid,lo,edge=PAL[ink];W,H=c.w,c.h
 c.box(0,0,W,H,edge);c.box(1,1,W-2,H-2,lo)
 c.box(2,2,W-4,H-4,mid);c.box(4,4,W-8,H-8,lo)
 for yy in (5,H-6):
  for xx in range(6,W-6,5):c.pix(xx,yy,hi)
 for yy in range(11,H-8,9):
  for xx in (5,W-6):c.box(xx,yy,2,2,hi)
 for xx in range(20,W-12,16):
  for yy in (24,40):
   c.line(xx-2,yy,xx,yy-2,mid);c.line(xx,yy-2,xx+2,yy,mid);c.line(xx+2,yy,xx,yy+2,mid);c.line(xx,yy+2,xx-2,yy,mid)
 c.seal('LobbyLounge'+str(x))
 for (xx,yy),name in original.items():L.at(xx,yy,name)
# Replace the one-tile summary bench with upholstered, articulated seats:
# armrests, rolled cushions, welt seams, thick apron, polished bronze feet.
for x,ink,w in [(4,3,4),(14,1,4),(22,2,2)]:
 c=Canvas(L,x,10,w,1);W=c.w
 hi,mid,lo,edge=PAL[ink]
 c.box(0,2,W,13,INK);c.box(2,1,W-4,11,edge)
 c.box(3,2,W-6,8,lo);c.box(3,2,W-6,1,mid)
 for q in range(w):
  xx=q*16;c.box(xx+3,4,11,4,mid);c.box(xx+4,4,9,1,hi)
  c.box(xx+3,9,11,4,mid);c.box(xx+4,9,9,1,hi)
  c.box(xx+2,7,1,6,edge);c.box(xx+14,7,1,6,edge)
  c.box(xx+4,14,2,1,GOLD);c.box(xx+11,14,2,1,GOLD)
 c.box(0,6,3,7,STEEL);c.box(W-3,6,3,7,STEEL)
 c.seal('LoungeSofa'+str(x))
# Original warmer wooden/metal low cabinets under actual counter tops:
# stepped overhang, meaningful appliances instead of repetitive tech lines.
for x,ink,w in [(4,3,4),(14,1,4),(22,2,2)]:
 c=Canvas(L,x,12,w,1);W=c.w
 c.box(1,1,W-2,14,INK);c.box(1,1,W-2,3,DARKGOLD);c.box(2,1,W-4,1,SUN)
 c.box(2,4,W-4,4,GOLD);c.box(1,8,W-2,2,DARKGOLD)
 c.box(3,10,W-6,4,SHADOW)
 for q in range(w):c.box(q*16+5,11,7,2,STEEL);c.box(q*16+7,11,3,1,SILVER)
 screen(c,W//2-9,0,18,11,5,2)
 if w==4:
  c.oval(8,3,9,6,DARKTEAL);c.oval(9,2,7,4,TEAL);c.oval(W-19,2,7,6,PEACH);c.box(W-13,4,2,3,RED)
 c.seal('LobbySideboard'+str(x))
# Walls on the pods: framed building systems faithfully placed on blocked tiles.
for R,ink in [(trade,3),(arena,1),(time,2)]:
 for x in [8,9,16,17,18,19]:
  # Keep the title block x10..15 and real north artwork intact.
  if R.c[0][x]=='W':walltile(R,x,0,ink)
 for y in range(1,12):
  if y%3==1:
   walltile(R,20,y,ink);walltile(R,21,y,6)
 # Richer baseboards enclosing the cutaway, not fake blocked walkable walls.
 c=Canvas(R,10,12,12,2)
 c.box(0,0,c.w,c.h,INK);c.box(1,1,c.w-2,2,PAL[ink][0])
 c.box(1,3,c.w-2,8,SHADOW);c.box(1,11,c.w-2,1,PAL[ink][1])
 for xx in range(5,c.w-6,16):
  c.box(xx,13,10,13,STEEL);c.box(xx+1,14,8,10,SHADOW);c.box(xx+1,14,8,1,SILVER)
  c.box(xx+4,16,2,5,PAL[ink][1])
 c.box(1,c.h-4,c.w-2,1,SILVER);c.seal('RoomBaseboard'+R.name)
# Real visual continuity across west link stations to the new certified eastern
# purpose-built apparatus: flush, luminous floor trenches rather than barriers.
for R,ink in [(trade,3),(time,2)]:
 c=Canvas(R,7,5,7,3)
 hi,mid,lo,edge=PAL[ink]
 old={(xx,yy):R.tiles[xx,yy] for yy in range(5,8) for xx in range(7,14) if R.c[yy][xx]!='F'}
 # Endpoint under the east portal, bends down to the access aisle.
 for cy,light in [(9,CYAN),(15,SUN if ink==2 else RED)]:
  c.line(0,cy,56,cy,INK,4);c.line(1,cy+1,55,cy+1,light,2)
  c.line(56,cy,56,25,INK,4);c.line(57,cy+1,57,26,light,2)
  c.line(56,25,108,25,INK,4);c.line(57,26,107,26,light,2)
  for xx in range(5,55,9):c.pix(xx,cy+1,LIGHT)
 # Flat service hatch where the two embedded lines enter the main apparatus.
 c.box(104,22,8,10,SHADOW);c.box(105,23,6,8,STEEL)
 c.box(107,24,2,5,hi)
 c.seal('NativeFloorConduit'+R.name)
 for (xx,yy),name in old.items():R.at(xx,yy,name)


# Fourth pass — architectural fit-out from the project's own high-detail native
# Northstar furnishings. These are actual original room-art assets, preserving
# their exact 4-ink palettes and adding bespoke architectural composition.
SOURCE_TILES={};SOURCE_PALS={}
for filename in ['league-lobby.json','public-woodwork.json','medical-device-district.json','northern-districts.json','urban.json']:
 doc=json.loads((P.parent/'rooms-v01'/filename).read_text())
 SOURCE_TILES.update(doc['tiles'])
 for key,pal in doc['palettes'].items():SOURCE_PALS[key]=[[row[i:i+3] for i in range(0,12,3)] for row in pal]
def borrow(R,x,y,key,palette,allow='WCPLD'):
 assert key in SOURCE_TILES and palette in SOURCE_PALS,(key,palette)
 assert R.c[y][x] in allow,(R.name,x,y,key,R.c[y][x])
 R.palette_details[x,y]=(key,palette)
def ely(R,x,y,key,allow='WCPLD'):borrow(R,x,y,'elyHall'+key,'elyGrandHall',allow)
def clinic(R,x,y,key,allow='WCPLD'):borrow(R,x,y,key,'clinicDesk',allow)
def med(R,x,y,key,allow='WCPLD'):borrow(R,x,y,key,'medPulse',allow)
def reset_cell(R,x,y):
 R.palette_details.pop((x,y),None)
 if R.c[y][x]=='F':R.at(x,y,'cream' if R.name in ('Pokecenter2F','TimeCapsule') else 'floor')
 elif R.c[y][x]=='W':R.at(x,y,'wall')
 elif R.c[y][x]=='C':R.at(x,y,'tealDesk')
def original_stone(R,x,y,w,h,warm=False):
 # A continuous staggered stone surface, with broad blocks, fine seams,
 # deliberate corner highlights and soft grain. No rows of little icons.
 for yy in range(y,y+h):
  for xx in range(x,x+w):
   if R.c[yy][xx]=='F':
    t=Tile(R.name+'Stone'+str(xx)+'_'+str(yy),4 if warm else 0)
    hi,mid,lo,dark=PAL[4 if warm else 0]
    # 32×32 broad tile joints; no severe black grid on every walkable cell.
    if yy%2==0:t.r(0,0,16,1,1)
    if (xx+yy//2)%2==0:t.r(0,0,1,16,1)
    if (xx+2*yy)%5==0:t.r(3,10,2,1,1)
    if (3*xx+yy)%7==0:t.p(12,5,1)
    R.at(xx,yy,t.finish())
# LOBBY: rebuild the whole ground-floor field and furniture instead of making
# three clone carpets. North reception remains exactly where scripts expect.
for y in range(4,L.h):
 for x in range(L.w):reset_cell(L,x,y)
original_stone(L,0,4,L.w,L.h-4,True)
# The gold cornice and glass framing visually enclose the genuine portal bays.
# Service doors at (5,0),(6,0),(9,0),(10,0),(13,2) stay visibly open or marked.
for x in [0,1,2,3,4,7,8,11,12,14,15,24,25,26,27]:
 if L.c[0][x]=='W':
  ely(L,x,0,'Cornice01' if x in [0,27] else 'Cornice02' if x in [4,8,12,15,24,26] else 'Cornice03')
# Adjacent recessed doors and staff placement remain unchanged. Header is placed
# on 2–3 existing solid native cells at y=1, not on open walking passages.
for x,name,p in [(6,'TRADE',3),(10,'BATTLE',1),(13,'TIME',2)]:L.label(x,1,name,2 if name=='TRADE' else 3,p)
for x in [3,7,11,15]:
 if L.c[3][x]=='W':ely(L,x,3,'Lectern01')
for x in [4,6,8,10,12,14]:
 if L.c[2][x]=='W':
  ely(L,x,2,'Lectern02' if x in [6,10,14] else 'Lectern01')
# Well-defined actual counter on a native wall/counter slot. Add distinct
# work trays, consultation displays, and the actual PC with unmistakable
# authentic Northstar cabinets/keyboard artwork. Keep staff front paths free.
clinic(L,0,2,'deskBell');clinic(L,1,2,'deskRegister');clinic(L,2,2,'clinicConsole')
for x,key in [(18,'deskLeft'),(19,'deskTray'),(20,'deskRegister'),(21,'deskEnd'),(24,'deskPlanter'),(25,'deskBell')]:clinic(L,x,2,key)
clinic(L,22,2,'clinicMonitor');clinic(L,23,2,'clinicKeyboard');clinic(L,23,3,'clinicConsole')
# Stately north-right back counter, four original glass/console panels
# supported by substantial cornice. The old little box strips are removed.
for x,key in [(16,'Glass01'),(17,'Glass02'),(18,'Glass03'),(19,'Glass04'),(20,'Glass05'),(21,'Glass06'),(22,'Glass01'),(23,'Glass02'),(24,'Glass03'),(25,'Glass04')]:
 if L.c[1][x]=='W':ely(L,x,1,key)
L.label(16,0,'NETWORK DESK',5,5);L.label(21,0,'PC',3,1)
# Correct inset right/left side wall parts; no wall painted on old open floor.
for y in range(4,14):
 for x in (0,1,26,27):
  if L.c[y][x]=='W':
   ely(L,x,y,'Lectern01' if (x%2==0) else 'Lectern02')
# Brass-and-navy cutaway front baseboard; real border has different corner
# caps and panel halves, not uniformly repeated wall light boxes.
for x in range(28):
 ely(L,x,14,'Landing01' if x==0 else 'Landing02' if x==27 else 'Landing03')
 ely(L,x,15,'Nave12' if x%6==0 else 'Nave13' if x%6==5 else 'Nave24')
# The actual descending ladder must be clearly presented as a stair opening.
if L.c[7][0]=='L':ely(L,0,7,'Stair01')
# An inlaid reception plaza (open floor): broad path and genuine geometric
# crest in stone, not a giant green rectangle. Patternd corners ornament
# circulation without introducing extra obstacles.
c=Canvas(L,2,4,24,4)
keep={(xx,yy):L.tiles[xx,yy] for yy in range(4,8) for xx in range(2,26) if L.c[yy][xx]!='F'}
# Three service thresholds and a central terrazzo band. The surface remains
# warm marble with elegant warm brass accent by quadrant.
stone=PAL[4][0];faint=PAL[4][1];line=PAL[4][2]
c.box(0,0,c.w,c.h,stone)
for yy in range(0,c.h,16):
 c.box(0,yy,c.w,1,faint)
 for xx in range((yy//16%2)*16,c.w,32):c.box(xx,yy,1,16,faint)
for xx in range(0,c.w,16):
 c.box(xx,29,13,1,line);c.box(xx,34,13,1,faint)
# refined directional tile medallions, alternating panels across the broad hall
for x,ink in [(48,3),(112,1),(176,2),(304,5)]:
 c.oval(x-12,8,25,25,line)
 c.oval(x-11,9,23,23,stone);c.oval(x-9,11,19,19,PAL[ink][2]);c.oval(x-7,13,15,15,PAL[ink][1])
 c.box(x-2,17,5,5,PAL[ink][0]);c.line(x-5,21,x,16,PAL[ink][0]);c.line(x+5,21,x,16,PAL[ink][0])
c.seal('ArchitecturalPlaza')
for (x,y),key in keep.items():L.at(x,y,key)
# Original blocking wall strips in y6 are rendered as actual recessed partitions.
for x in [6,7,8,10,11,12]:
 if L.c[6][x]=='W':ely(L,x,6,'Lectern12' if x in (7,11) else 'Lectern15')
# SOUTH LOUNGES: one waiting set on the west, different PC study/bar east,
# and no furniture in the central traffic axis. Floor pads have trapezoidal
# organic geometric edges and thin brass borders.
def zone_shape(R,x,y,w,h,ink,shape):
 c=Canvas(R,x,y,w,h);old={(xx,yy):R.tiles[xx,yy] for yy in range(y,y+h) for xx in range(x,x+w) if R.c[yy][xx]!='F'}
 hi,mid,lo,dark=PAL[ink];W,H=c.w,c.h
 # octagonal carpet/stone inlay. Furniture overlays use exact real arts below.
 for yy in range(H):
  for xx in range(W):
   edge=min(xx,yy,W-1-xx,H-1-yy)
   cut=min(xx+yy,xx+H-1-yy,W-1-xx+yy,W-1-xx+H-1-yy)
   if cut<10 or edge<2:continue
   color=dark if cut<12 or edge<4 else mid if cut<15 or edge<6 else lo
   c.pix(xx,yy,color)
   if edge==8 and cut>18:c.pix(xx,yy,hi)
   if edge>=10 and cut>22 and (xx+yy)%16==0 and (xx-yy)%8==0:c.pix(xx,yy,mid)
 c.seal(R.name+shape)
 for (xx,yy),key in old.items():R.at(xx,yy,key)
zone_shape(L,2,8,8,6,5,'WaitingArea')
zone_shape(L,16,8,8,6,1,'ReadingCorner')
# Western lounge: authentic teal sofa, side planters, central cafe coffee desk
# and writing cabinet. Different individual compositions, not bank of consoles.
for x,k in [(4,'Display05'),(5,'Display06'),(6,'Display05'),(7,'Display06')]:ely(L,x,8,k)

clinic(L,2,12,'mplsPlanterLeft');clinic(L,3,12,'mplsPlanterRight')
clinic(L,8,12,'deskVolumes');clinic(L,9,12,'studyShelfTea')
# Eastern area: workbar/table, bench, lamp/reading nook and storage patches.
for x,k in [(18,'Display17'),(19,'Display18'),(20,'Display21'),(21,'Display22')]:ely(L,x,8,k)
clinic(L,16,10,'deskLeft');clinic(L,17,10,'deskRegister')
clinic(L,22,10,'deskBoxes');clinic(L,23,10,'deskVolumes')
clinic(L,20,12,'chairTowel');clinic(L,21,12,'chairCushion')
# Central north–south promenade has a finely sculpted Northstar gold emblem and
# subtly patterned marble tiles. Leave the entire aisle traversable.
c=Canvas(L,10,8,6,6)
c.box(0,0,c.w,c.h,PAL[4][0])
for yy in range(0,c.h,16):
 c.box(0,yy,c.w,1,PAL[4][1])
 for xx in range((yy//16%2)*16,c.w,32):c.box(xx,yy,1,16,PAL[4][1])
for cx,cy in [(48,48)]:
 c.oval(cx-30,cy-22,60,44,PAL[4][2]);c.oval(cx-28,cy-20,56,40,PAL[4][1])
 c.oval(cx-25,cy-18,50,36,INK);c.oval(cx-23,cy-16,46,32,DARKGOLD)
 c.oval(cx-21,cy-14,42,28,SUN);c.oval(cx-19,cy-12,38,24,NAVY)
 for x1,y1,x2,y2 in [(cx-14,cy,cx+14,cy),(cx,cy-10,cx,cy+10),(cx-8,cy-6,cx+8,cy+6),(cx+8,cy-6,cx-8,cy+6)]:c.line(x1,y1,x2,y2,SUN,2)
 c.oval(cx-5,cy-4,10,8,LIGHT)
c.seal('MarblePromenade')
# Three link rooms: actual left console anchors adopt beautiful native machine
# artwork and genuinely shaped octagonal docking stations. Clear circulation
# outside the pad; partners stand on visible floor, never atop wall art.
for R,ink in [(trade,3),(arena,1),(time,2)]:
 original_stone(R,0,1,10,7,R.name=='TimeCapsule')
 c=Canvas(R,1,1,8,7)
 keep={(x,y):R.tiles[x,y] for y in range(1,8) for x in range(1,9) if R.c[y][x]!='F'}
 hi,mid,lo,dark=PAL[ink];W,H=c.w,c.h
 for yy in range(H):
  for xx in range(W):
   # Spatially shaped inlaid link docking platform, rather than a box.
   u=abs(xx-W/2);v=abs(yy-H/2)
   shape=max(u/54,v/40,(u+v)/75)
   if shape<=1.04:
    color=dark if shape>.99 else mid if shape>.94 else lo if shape>.84 else PAL[4][1] if R.name=='TimeCapsule' else PAL[0][1]
    c.pix(xx,yy,color)
 # actual cushions/inlaid landing circles for two real partner positions.
 for xx in (40,88):
  c.oval(xx-10,48,20,17,lo);c.oval(xx-8,50,16,13,mid);c.oval(xx-6,52,12,9,PAL[0][0])
  c.oval(xx-3,54,6,5,PAL[ink][0])
 c.seal('TrueDockingPlatform'+R.name)
 for (x,y),key in keep.items():R.at(x,y,key)
 if R.c[4][4]!='F' and R.c[4][5]!='F':
  clinic(R,4,4,'clinicConsole');clinic(R,5,4,'clinicKeyboard')
 if R.name=='Colosseum':
  med(R,4,3,'medEcgA');med(R,5,3,'medEcgB')
 R.at(4,7,ink==3 and 'redExit' or ink==1 and 'blueExit' or 'goldExit')
 R.at(5,7,ink==3 and 'redExit' or ink==1 and 'blueExit' or 'goldExit')
 # North/west frame and supported end-wall panels. Existing roof edge remains
 # solid, and the east gallery's base shows substantial cabinets, not trim dots.
 for x in range(5,10):ely(R,x,0,'Cornice03' if x%3 else 'Cornice02')
 for x in range(16,22):ely(R,x,0,'Cornice03' if x%3 else 'Cornice02')
 for y in range(1,12):
  ely(R,20,y,'Lectern01');ely(R,21,y,'Lectern02')
 for x in range(10,22):
  ely(R,x,12,'Landing03')
  ely(R,x,13,'Nave24' if x%3 else 'Nave12')
# TRADE: the true paired machine remains the centerpiece, now supported by a
# detailed original native electronics bank and a small material cabinet.
med(trade,12,2,'medEcgA');med(trade,13,2,'medEcgB')
med(trade,12,3,'medEcgE');med(trade,13,3,'medEcgF')
med(trade,18,2,'medTesterA');med(trade,19,2,'medTesterB')
med(trade,18,3,'medTesterE');med(trade,19,3,'medTesterF')
# lower approach has a visible floor conduit and a beveled docking hatch,
# original high-detail floor with asymmetric actual benches and archive storage.
original_stone(trade,10,6,10,6,False)
c=Canvas(trade,8,5,5,3)
for yy in [11,15]:
 c.line(0,yy,45,yy,INK,3);c.line(0,yy+1,44,yy+1,RED if yy==11 else CYAN)
 c.line(45,yy,45,31,INK,3);c.line(46,yy+1,46,32,RED if yy==11 else CYAN)
 c.line(45,31,79,31,INK,3);c.line(46,32,79,32,RED if yy==11 else CYAN)
c.seal('TradeConduitReal')
for x,k in [(12,'Display05'),(13,'Display06')]:ely(trade,x,10,k)
med(trade,16,10,'medStorageC');med(trade,17,10,'medStorageD')
# ARENA: beautiful scoreboard mounts from high-detail original lab electronics,
# a deep set of stadium benches, and court with authentic rich green/turf.
med(arena,12,2,'medEcgA');med(arena,13,2,'medEcgB')
med(arena,12,3,'medEcgE');med(arena,13,3,'medEcgF')
med(arena,18,2,'medTesterA');med(arena,19,2,'medTesterB')
med(arena,18,3,'medTesterE');med(arena,19,3,'medTesterF')
# The arena floor is a walkable polygon with centered team medallion and
# staggered field markings; broader siding in navy/gold and spectators inset.
original_stone(arena,10,4,10,8,False)
c=Canvas(arena,12,4,8,6);W,H=c.w,c.h
for yy in range(H):
 for xx in range(W):
  cut=min(xx+yy,xx+H-1-yy,W-1-xx+yy,W-1-xx+H-1-yy)
  e=min(xx,yy,W-1-xx,H-1-yy)
  if cut<10 or e<2:continue
  color=INK if e<4 or cut<13 else GOLD if e<6 or cut<16 else NAVY if e<10 else DARKTEAL if (yy//12)%2==0 else TEAL
  c.pix(xx,yy,color)
for yy in range(13,H-13,12):c.box(10,yy,W-20,1,MINT)
c.box(W//2,10,1,H-20,LIGHT);arc(c,W//2,H//2,24,22,5)
stellar(c,W//2,H//2,SUN)
c.box(14,25,20,1,LIGHT);c.box(14,H-26,20,1,LIGHT);c.box(33,25,1,H-50,LIGHT)
c.box(W-34,25,20,1,LIGHT);c.box(W-34,H-26,20,1,LIGHT);c.box(W-34,25,1,H-50,LIGHT)
c.seal('ArenaInlaidCourt')
for x,k in [(12,'Display05'),(13,'Display06'),(16,'Display05'),(17,'Display06')]:ely(arena,x,10,k)
# TIME ARCHIVE: genuine warm archive feel. Scientific dials, bronze circular
# time gate with cabinetry, marble floor rather than a giant purple rectangle.
med(time,12,2,'medTesterA');med(time,13,2,'medTesterB')
med(time,12,3,'medTesterE');med(time,13,3,'medTesterF')
med(time,18,2,'medScopeA');med(time,19,2,'medScopeB')
med(time,18,3,'medScopeC');med(time,19,3,'medScopeD')
original_stone(time,10,6,10,6,True)
c=Canvas(time,12,6,8,4)
cx,cy=64,31
# Elliptical marble mosaic, only the narrow radiant bands are colored.
c.oval(10,5,108,52,PAL[4][2]);c.oval(12,7,104,48,PAL[4][1]);c.oval(15,10,98,42,DARKVIOLET)
c.oval(17,12,94,38,SUN);c.oval(20,14,88,34,PAL[4][0])
arc(c,cx,cy,34,14,7);arc(c,cx,cy,20,10,2);stellar(c,cx,cy,SUN)
for x in [22,106]:c.box(x-2,cy-1,5,3,VIOLET)
c.seal('TimeMosaic')
# Authentic native books/terminal cabinets instead of color-swapped benches.
clinic(time,12,10,'deskVolumes');clinic(time,13,10,'readingLamp')
med(time,16,10,'medStorageC');med(time,17,10,'medStorageD')


# Final dimensional fit-out. Remove any collision-incompatible trim inherited
# from previous artwork and make the two lounge areas genuinely different.
# Lower lobby: the west is an upholstered lounge; east is a reading/work area.
def sofa_large(R,x,y,w,ink):
 c=Canvas(R,x,y,w,2);W,H=c.w,c.h
 hi,mid,lo,dark=PAL[ink]
 # Wall-facing tall backrest, cast shadow and thick upholstered geometry.
 c.box(1,2,W-2,28,INK);c.box(2,1,W-4,17,dark)
 c.box(4,2,W-8,13,lo);c.box(4,2,W-8,2,mid)
 for q in range(w):
  xx=q*16;c.box(xx+4,5,9,8,mid);c.box(xx+4,5,9,2,hi)
  c.box(xx+4,19,9,7,mid);c.box(xx+4,19,9,2,hi)
  c.box(xx+3,17,11,2,lo);c.box(xx+3,26,11,2,dark)
  c.box(xx+5,28,2,2,DARKGOLD);c.box(xx+11,28,2,2,DARKGOLD)
 c.box(1,12,5,14,lo);c.box(2,12,3,3,mid);c.box(W-6,12,5,14,lo);c.box(W-5,12,3,3,mid)
 c.seal('DimensionSofa'+R.name+str(x))
def furniture_borrow(R,x,y,key,palette):
 borrow(R,x,y,key,palette)
# Correct original wall blocks in reception passage: actual thick low navy
# partitions, not horizontal pieces of a burgundy door.
for x in [6,7,8,10,11,12]:
 if L.c[6][x]=='W':ely(L,x,6,'Doors03' if x in [6,10] else 'Doors04' if x in (7,11) else 'Doors06')
# Baseboards: reuse real gold cap and dark blue paneled faces, not rug fragments.
for R,start in [(L,0),(trade,10),(arena,10),(time,10)]:
 y=R.h-2
 for x in range(start,R.w):
  ely(R,x,y,'Cornice02' if x in (start,R.w-1) else 'Cornice03')
  ely(R,x,y+1,'Doors03' if (x-start)%4==0 else 'Doors04' if (x-start)%4 in (1,2) else 'Doors06')
# Redraw the west/east lounge zones with richer actual furnishings on solid
# collision, leaving legroom between the two distinct seating arrangements.
# Sofa backs, top surfaces and cupboard faces occupy true newly solid blocks.
for xx in range(4,8):
 for yy in range(8,10):L.palette_details.pop((xx,yy),None)
sofa_large(L,4,8,4,5)
# West low table: one framed hardwood tabletop with a tray and lamp, not
# two adjacent cash registers, and white shadow that communicates height.
c=Canvas(L,4,12,2,2)
c.box(1,3,30,27,INK);c.bevel(1,1,30,29,2,5);c.box(4,4,24,16,DARKGOLD)
c.box(5,5,22,2,SUN);c.box(6,7,20,10,GOLD)
c.box(8,9,10,6,PAL[4][0]);c.box(9,10,8,1,DARKGOLD)
c.oval(22,8,5,7,LIGHT);c.oval(23,10,3,3,DARKGOLD)
c.box(6,24,20,3,DARKGOLD);c.box(4,27,3,3,INK);c.box(25,27,3,3,INK)
c.seal('LoungeCoffeeTable')
# Taller eastern research desk, cabinets and bookcase are real source art;
# put the actual PC service and workbench in the west-facing reading nook.
for x in [18,19,20,21]:
 for y in [8,9]:L.palette_details.pop((x,y),None)
for x,key in [(18,'deskVolumes'),(19,'studyShelfTea'),(20,'deskPlanter'),(21,'readingLamp')]:
 clinic(L,x,8,key)
for x,key in [(18,'deskFront'),(19,'deskEnd'),(20,'deskFront'),(21,'deskEnd')]:
 clinic(L,x,9,key)
# Remove the now unneeded counter-adjacent fragment from the west floor.
for x,y in [(6,10),(7,10)]:
 L.palette_details.pop((x,y),None)
# Dark-marble lounge accents use subtle border only and more warm stone
# inside the work nook; the left upholstered zone retains cool teal.
# Transfer apparatus: keep both complete paired cylinders, rather than
# obscuring them with imported panels. Native beautiful cabinets frame them.
for x in (12,13,18,19):
 for y in (2,3):trade.palette_details.pop((x,y),None)
# Restore the earlier authored paired cylinder artwork beneath imported panels.
# It was never destroyed in R.tiles because palette_details are independent.
# Larger transfer control hatch in the east approach; the flush floor conduit
# meets this actual machine at its front plate, avoiding giant loose cables.
c=Canvas(trade,12,6,8,2)
c.box(2,2,124,1,SHADOW);c.box(3,3,122,1,SILVER)
for x in [20,100]:
 c.box(x-5,4,10,6,SHADOW);c.box(x-4,5,8,1,STEEL);c.box(x-2,6,4,2,CYAN)
c.seal('TransferApron')
# Time glass cabinet fronts and arena bleachers use real references already;
# replace the fictitious isolated bench-with-console silhouette at the trade
# lower edge with a coherent long strip of fitted storage and window panels.
for x in [12,13,16,17]:
 med(trade,x,10,'medStorageC' if x in [12,16] else 'medStorageD')
# Put the official name back within the solid north cornice.
for x in range(4):L.palette_details.pop((x,0),None)
L.label(0,0,'LINK CLUB',4,1)
# Actual inset transfer conduit connects the left station directly to its right
# machine through unobstructed floor, with gold/silver collar at the base.
for R,ink in [(trade,3),(time,2)]:
 c=Canvas(R,7,5,7,3)
 keep={(xx,yy):R.tiles[xx,yy] for yy in range(5,8) for xx in range(7,14) if R.c[yy][xx]!='F'}
 for cy,color in [(11,CYAN),(15,RED if ink==3 else GOLD)]:
  c.line(0,cy,43,cy,INK,3);c.line(0,cy+1,42,cy+1,color)
  c.line(43,cy,43,26,INK,3);c.line(44,cy+1,44,27,color)
  c.line(43,26,96,26,INK,3);c.line(44,27,95,27,color)
 c.box(93,23,11,8,SHADOW);c.box(94,24,9,6,STEEL);c.box(96,26,5,2,SILVER)
 c.seal('VerifiedCablePath'+R.name)
 for (xx,yy),key in keep.items():R.at(xx,yy,key)
# Deliberate foreground service banks, occupying the new continuous set of
# native counter blocks at y10. Distinct furniture and structural depth.
# Trade: a fitted, shared data/storage wall adjacent to the transfer assembly.
for x,key in [(12,'medStorageC'),(13,'medStorageD'),(14,'medPackA'),(15,'medPackB'),(16,'medStorageC'),(17,'medStorageD')]:
 med(trade,x,10,key)
# Arena: a real six-seat spectator tier with a walkway immediately below.
for x in range(12,18):
 ely(arena,x,10,'Display05' if x%2==0 else 'Display06')
# Time: a genuine archive of manuals, rare-object exhibits and reading lamps,
# separated from the circular walkable viewing gallery.
for x,key in [(12,'deskVolumes'),(13,'studyShelfTea'),(14,'readingLamp'),(15,'deskBoxes'),(16,'deskVolumes'),(17,'deskPlanter')]:
 clinic(time,x,10,key)

# Detailed rear architecture above each right-hand facility: stained steel
# window bays with visible mullions and a top cap; this is a genuine wall row.
for R in [trade,arena,time]:
 for x in range(12,20):
  if R.c[1][x]=='W':
   if R.name=='TradeCenter':
    med(R,x,1,'medFactoryGlass'+chr(ord('A')+(x-12)%4))
   elif R.name=='Colosseum':
    ely(R,x,1,['Glass02','Glass03','Glass04','Glass05'][(x-12)%4])
   else:
    ely(R,x,1,['Glass09','Glass10','Glass11','Glass12'][(x-12)%4])

used={R.tiles[x,y] for R in rooms for y in range(R.h) for x in range(R.w) if (x,y) not in R.palette_details}
# Make the transfer storage and archive display actual two-cell-high cabinets
# on their own solid metatiles rather than orphaned cupboard fronts.
for x,upper,lower in [(12,'medStorageA','medStorageE'),(13,'medStorageB','medStorageF'),(14,'medPackA','medPackE'),(15,'medPackB','medPackF'),(16,'medStorageC','medStorageG'),(17,'medStorageD','medStorageH')]:
 med(trade,x,10,upper);med(trade,x,11,lower)
for x,upper,lower in [(12,'deskVolumes','deskFront'),(13,'studyShelfTea','deskEnd'),(14,'readingLamp','deskFront'),(15,'deskBoxes','deskEnd'),(16,'deskVolumes','deskFront'),(17,'deskPlanter','deskEnd')]:
 clinic(time,x,10,upper);clinic(time,x,11,lower)

art={'palettes':{'linkClub':[[c for rgb in pal for c in rgb] for pal in PAL]},'tiles':{k:v for k,v in T.items() if k in used},
'rooms':{R.name:{'source':R.bank,'legacy':None,'palette':'linkClub','details':R.details(),'palette_details':[[x,y,f'{R.blocks[y//2][x//2]:02x}',name,palette] for (x,y),(name,palette) in sorted(R.palette_details.items())]} for R in rooms}}
layout={'rooms':{R.name:{'bank':R.bank,'width':R.w//2,'height':R.h//2,'blocks':sum(R.blocks,[])} for R in rooms}}
(P/'artwork.json').write_text(json.dumps(art,separators=(',',':'))+'\n',encoding='utf-8')
(P/'layout.json').write_text(json.dumps(layout,separators=(',',':'))+'\n',encoding='utf-8')
def render(R):
 w=R.w*16;h=R.h*16
 buf=bytearray()
 for y in range(h):
  buf.append(0)
  for x in range(w):
   u=x%16;v=y%16
   if (x//16,y//16) in R.palette_details:
    name,palette=R.palette_details[x//16,y//16];tile=SOURCE_TILES[name];pal=SOURCE_PALS[palette]
   else:tile=T[R.tiles[x//16,y//16]];pal=PAL
   ink=int(tile['inks'][v//8*2+u//8]);rgb=pal[ink][int(tile['rows'][v][u])]
   buf.extend(c*255//31 for c in rgb)
 def chunk(n,d):return struct.pack('>I',len(d))+n+d+struct.pack('>I',zlib.crc32(n+d)&0xffffffff)
 return bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(buf))+chunk(b'IEND',b''))
if __name__=='__main__':
 parser=argparse.ArgumentParser();parser.add_argument('--preview',type=pathlib.Path);args=parser.parse_args()
 if args.preview:
  args.preview.mkdir(parents=True,exist_ok=True)
  for R in rooms:(args.preview/f'{R.name}.png').write_bytes(render(R))


# Hand-built field silhouettes: tailored jackets, three hair silhouettes, a
# pinned braid, short-cropped curls and swept bob. Native directions/stride.
def staff_pose(kind,direction,step):
 a=[['.']*16 for _ in range(16)]
 def r(x,y,w,h,n):
  for yy in range(y,y+h):
   for xx in range(x,x+w):a[yy][xx]=str(n)
 def p(x,y,n):a[y][x]=str(n)
 # neutral head outline and skin, with individual hair profile
 r(5,1,6,1,3);r(3,2,10,5,3);r(4,3,8,4,1);r(4,7,8,1,3)
 if kind==0:
  r(4,2,8,2,3);p(4,4,3);p(11,4,3);r(11,5,2,3,3)
 elif kind==1:
  r(4,2,8,1,3);r(5,3,6,1,3);p(3,3,3);p(12,3,3)
 else:
  r(4,2,8,2,3);r(3,4,2,4,3);r(11,4,2,4,3);r(4,8,2,1,3)
 if direction=='down':
  p(6,5,3);p(9,5,3);p(7,7,1);p(8,7,1)
 elif direction=='up':
  r(4,3,8,5,3);r(6,4,4,2,2)
 else:
  r(8,3,4,5,3);p(5,5,3);r(3,6,3,2,1);p(2,6,3);p(3,7,3)
 # smart uniform with neck detail and side-specific body mass
 r(4,9,8,5,3);r(5,9,6,4,2);r(3,10,2,3,3);r(11,10,2,3,3)
 p(3,12,1);p(12,12,1)
 if direction=='down':
  p(7,9,1);p(8,9,1);p(9,10,1);r(7,11,2,2,3)
 elif direction=='up':
  r(5,9,6,1,3);r(6,10,4,1,2)
 else:
  r(5,10,2,3,3);p(4,11,1);r(7,10,3,3,2)
 if not step:r(4,14,3,1,3);r(9,14,3,1,3);r(4,15,3,1,3);r(9,15,3,1,3)
 else:r(5,14,3,2,3);r(9,13,3,1,3);p(11,14,3)
 return [''.join(row) for row in a]
def rgb(r,g,b):return r+(g<<5)+(b<<10)
staff=[('Trade',0,[32767,rgb(31,24,19),rgb(27,6,9),0]),('Battle',1,[32767,rgb(25,18,17),rgb(5,9,16),0]),('Time',2,[32767,rgb(29,23,17),rgb(25,15,4),0])]
crew={}
for title,k,pal in staff:
 crew[title]={'palette':pal,'poses':[{'pose':direction+'_'+('step' if step else 'idle'),'rows':staff_pose(k,direction,step)} for step in (False,True) for direction in ('down','up','left')]}
(P/'staff.json').write_text(json.dumps(crew,separators=(',',':'))+'\n',encoding='utf-8')
