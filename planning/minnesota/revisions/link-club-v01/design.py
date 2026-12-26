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
[[31,29,23],[26,25,21],[19,20,19],[8,11,16]],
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
  t=Tile(label.replace(' ','')+str(n),pal)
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
lobby += [[W]+[F]*12+[W],
 [W,F,5,5,F,F,F,5,5,F,F,5,F,W],
 [W]+[F]*12+[W],[W]*14]
# Pods' old exit is a recessed south door on the west console bay.
# A right-hand gallery extends beyond it. No former cell is removed or moved.
def pod(colosseum=False):
 old=[row[:] for row in POD_OLD]
 if colosseum:old[1][2]=0x19;old[2][2]=0x1d
 F=0x17;W=0x03
 return [row+ext for row,ext in zip(old,[
 [W,W,W,W,W,W],[F,W,W,W,W,W],[F,F,F,F,F,W],[F,F,F,F,F,W]])]+[
 [W]*5+[F,F,F,F,F,W],
 [W]*5+[F,0x10,F,0x10,F,W],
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
  self.c=[];self.tiles={}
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
  return [[x,y,f'{self.blocks[y//2][x//2]:02x}',self.tiles[x,y]] for y in range(self.h) for x in range(self.w)]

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

art={'palettes':{'linkClub':[[c for rgb in pal for c in rgb] for pal in PAL]},'tiles':T,
'rooms':{R.name:{'source':R.bank,'legacy':None,'palette':'linkClub','details':R.details()} for R in rooms}}
layout={'rooms':{R.name:{'bank':R.bank,'width':R.w//2,'height':R.h//2,'blocks':sum(R.blocks,[])} for R in rooms}}
(P/'artwork.json').write_text(json.dumps(art,separators=(',',':'))+'\n',encoding='utf-8')
(P/'layout.json').write_text(json.dumps(layout,separators=(',',':'))+'\n',encoding='utf-8')
def render(R):
 w=R.w*16;h=R.h*16
 buf=bytearray()
 for y in range(h):
  buf.append(0)
  for x in range(w):
   tile=T[R.tiles[x//16,y//16]];u=x%16;v=y%16;ink=int(tile['inks'][v//8*2+u//8]);rgb=PAL[ink][int(tile['rows'][v][u])]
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
