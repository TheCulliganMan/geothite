import json,math
from pathlib import Path
root=Path('planning/minnesota/revisions/champion-cup-v01')
old=json.loads((root/'art.json').read_text())
# Exact native four-color banks. Architecture, wood face, velvet/woven turf,
# frosted glass and antique brass share a coherent warm/cool value design.
palettes=[
 'fcf0ca c7ad8f 827265 423d43',
 'f2f3db 9fd6c3 50988b 264d56',
 'fff1ad f0a95b a13b4b 493044',
 'f8df9c b89054 615466 2c3043',
 'fff9bb e8b75c 986743 4a3744',
 'f7e3a8 ca9253 85563b 382f3c',
 'f5ecb0 b0cb81 5b9275 36564e',
 'f6ead4 c3cbd2 8394a5 414959'
]
W,H=28,20
def mat(w,h,v):return [[v]*w for _ in range(h)]
def fill(a,x,y,w,h,v):
 for yy in range(max(0,y),min(len(a),y+h)):
  for xx in range(max(0,x),min(len(a[0]),x+w)):a[yy][xx]=v
def dot(a,x,y,v):
 if 0<=y<len(a) and 0<=x<len(a[0]):a[y][x]=v
def line(a,x0,y0,x1,y1,v):
 n=max(abs(x1-x0),abs(y1-y0),1)
 for i in range(n+1):dot(a,round(x0+i*(x1-x0)/n),round(y0+i*(y1-y0)/n),v)
def ellipse(a,cx,cy,rx,ry,v,outline=False):
 for y in range(max(0,cy-ry),min(len(a),cy+ry+1)):
  for x in range(max(0,cx-rx),min(len(a[0]),cx+rx+1)):
   d=((x-cx)/rx)**2+((y-cy)/ry)**2
   if d<=1 and (not outline or d>=.78):a[y][x]=v
def shape(w,h,painter,base=3):
 a=mat(w*16,h*16,base);painter(a);return a
def cell(p,foot,a):return {'palette':p,'footing':foot,'rows':[''.join(map(str,r))for r in a]}
def from_old(ch):
 t=old['tiles'][ch];return dict(t)
def oldpixels(ch):return [list(map(int,row))for row in old['tiles'][ch]['rows']]
class Room:
 def __init__(self,base):
  self.grid=[[from_old(base[(x+y)%len(base)])for x in range(W)]for y in range(H)]
 def tile(self,x,y,ch):self.grid[y][x]=from_old(ch)
 def art(self,x,y,w,h,p,foot,paint,base=3):
  a=shape(w,h,paint,base)
  for yy in range(h):
   for xx in range(w):
    self.grid[y+yy][x+xx]=cell(p,foot,[row[xx*16:(xx+1)*16]for row in a[yy*16:(yy+1)*16]])
 def rect(self,x,y,w,h,ch):
  for yy in range(y,y+h):
   for xx in range(x,x+w):self.tile(xx,yy,ch)
 def finish(self):
  tiles=[];index={};grid=[]
  for row in self.grid:
   rr=[]
   for t in row:
    k=(t['palette'],t['footing'],tuple(t['rows']))
    if k not in index:index[k]=len(tiles);tiles.append(t)
    rr.append(index[k])
   grid.append(rr)
  # Border must be a genuine tile outside the authored map.
  t=from_old('a');k=(t['palette'],t['footing'],tuple(t['rows']))
  if k not in index:index[k]=len(tiles);tiles.append(t)
  return {'tiles':tiles,'grid':grid,'border':index[k]}
def stone(a):
 h,w=len(a),len(a[0])
 fill(a,0,0,w,h,2)
 for yy in range(0,h,9):
  fill(a,0,yy,w,1,3);fill(a,0,yy+1,w,1,1)
  for x in range((yy//9)%2*8,w,16):fill(a,x,yy+1,1,8,3)
 fill(a,0,h-4,w,4,3);fill(a,0,h-6,w,2,1);fill(a,0,h-7,w,1,0)
def pillar(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,2,2,w-4,4,1);fill(a,3,1,w-6,1,0)
 fill(a,5,7,w-10,h-15,1);fill(a,6,8,2,h-17,0);fill(a,w-7,8,2,h-17,2)
 fill(a,2,h-7,w-4,3,1);fill(a,1,h-3,w-2,2,2);fill(a,0,h-1,w,1,3)
def arch(a,door=False):
 h,w=len(a),len(a[0]);cx=w//2
 if door:
  # A dark recess within a carved double archivolt. Gold columns and
  # deep wood door panels remain legible at true 16px player scale.
  stone(a);r=min(43,w//2-7);cy=32;ry=30
  for y in range(h-4):
   for x in range(w):
    d=((x-cx)/r)**2+((y-cy)/ry)**2
    if (y>=cy and abs(x-cx)<=r) or d<=1:
     edge=abs(x-cx)/r if y>=cy else d**.5
     a[y][x]=3 if edge<.74 else (2 if edge<.83 else (0 if edge<.91 else 1))
  for side in (-1,1):
   px=cx+side*(r-4);fill(a,px-3,18,7,h-24,1);fill(a,px-2,20,2,h-27,0);fill(a,px+2,20,1,h-27,2);fill(a,px-5,h-8,11,4,1)
   dx=cx+side*15;fill(a,dx-12,23,24,h-31,2);fill(a,dx-10,25,20,h-35,3)
   fill(a,dx-8,27,16,8,2);fill(a,dx-8,27,16,1,1);fill(a,dx-8,37,16,1,0)
  fill(a,cx-1,22,2,h-28,1);fill(a,cx-8,32,2,2,0);fill(a,cx+4,32,2,2,0)
  # Keystone and engraved star above the doors.
  fill(a,cx-4,8,8,8,2);line(a,cx-3,11,cx+3,11,0);line(a,cx,9,cx,14,0)
  fill(a,cx-r-4,h-6,2*r+8,2,0);fill(a,cx-r-4,h-4,2*r+8,4,3)
  return
 r=w//2-3;fill(a,0,0,w,h,3)
 for y in range(1,h-5):
  for x in range(1,w-1):
   z=((x-cx)/r)**2+((y-20)/19)**2
   inside=(y>=20 and abs(x-cx)<=r) or z<=1
   if inside:a[y][x]=2
   edge=(y>=20 and abs(x-cx)>=r-2 and abs(x-cx)<=r) or (.79<=z<=1 and y<20)
   if edge:a[y][x]=0
 fill(a,cx-1,16,3,h-22,3)
 for y in (23,37):fill(a,4,y,w-8,2,3)
 for x in (cx//2,cx+cx//2):fill(a,x,24,2,h-30,3)
 for x in (cx//2+3,cx+4):line(a,x,28,x+5,23,1)
 fill(a,1,h-7,w-2,2,1);fill(a,0,h-5,w,2,0);fill(a,0,h-3,w,3,3)
def mural(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,2,2,w-4,h-4,1);fill(a,4,4,w-8,h-8,0)
 fill(a,7,7,w-14,h-14,2)
 # Silhouette of the inland lake and woodlines, original field map.
 for y in range(9,h-9):
  for x in range(9,w-9):
   if ((x-w*.57)/(w*.29))**2+((y-h*.55)/(h*.36))**2<1+0.09*math.sin(x*.42):a[y][x]=1
 for x in range(14,w-16,4):
  y=11+round(3*math.sin(x*.13));line(a,x,y,x+3,y+3,0)
 for x,y in [(20,24),(34,17),(w-29,26),(w//2,30)]:
  fill(a,x,y,2,2,3);line(a,x-3,y+1,x+5,y+1,0)
 fill(a,2,h-5,w-4,2,1)
def banner(a,icon):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,3,1,w-6,2,1);fill(a,5,4,w-10,h-12,2)
 for x in range(5,w-5):
  tail=h-9+min(x-5,w-6-x)//3
  fill(a,x,6,1,tail-6,2)
 fill(a,5,5,2,h-14,1);fill(a,w-7,5,2,h-14,1)
 cx=w//2;cy=h//2-2
 if icon=='star':
  for y in range(cy-8,cy+9):
   for x in range(cx-8,cx+9):
    if abs(x-cx)+abs(y-cy)<9:dot(a,x,y,0)
 elif icon=='frost':
  for ang in (0,math.pi/3,2*math.pi/3):
   line(a,cx-int(9*math.cos(ang)),cy-int(9*math.sin(ang)),cx+int(9*math.cos(ang)),cy+int(9*math.sin(ang)),0)
 else:
  ellipse(a,cx,cy,7,7,0,True);line(a,cx-5,cy+3,cx,cy-5,0);line(a,cx,cy-5,cx+6,cy+3,0)
def backwall(r,kind):
 # Continuous 48px backdrop, articulated masonry & real windows.
 for x in range(0,28,4):r.art(x,0,4,3,3,'WALL',stone)
 # Central mountain-arched focal point or open door. Clear north arrivals.
 if kind in (0,1):
  r.art(10,0,3,3,3,'WALL',pillar)
  r.art(15,0,3,3,3,'WALL',pillar)
  r.rect(13,0,2,3,'j')
 elif kind==2:r.art(10,0,8,3,3,'WALL',lambda a:arch(a,True))
 else:r.art(10,0,8,3,6,'WALL',mural)
 for x in (2,7,19,24):r.art(x,0,2,3,7,'WALL',arch)
 for x in (0,5,9,18,22,26):r.art(x,0,1,3,3,'WALL',pillar)
 if kind==2:
  for x,ic in ((6,'star'),(20,'star')):r.art(x,0,3,3,2,'WALL',lambda a,ic=ic:banner(a,ic))
 for y in range(3,20):
  r.tile(0,y,'S');r.tile(27,y,'Z')
 for x in range(28):r.tile(x,19,'a')
 r.rect(13,18,2,2,'j')
def desk(a,kind='register'):
 h,w=len(a),len(a[0])
 # Real silhouette: raised front with visible legs and shaded slab;
 # upper part contains papers, terminal and books rather than one repeated sprite.
 fill(a,0,2,w,h-3,3);fill(a,2,1,w-4,h-7,2)
 fill(a,4,2,w-8,8,1);fill(a,2,10,w-4,8,1);fill(a,2,10,w-4,1,0)
 fill(a,1,18,w-2,2,3);fill(a,2,20,w-4,h-23,2)
 for x in range(7,w-10,16):
  fill(a,x,21,12,h-26,1);fill(a,x,21,12,1,0)
  fill(a,x+4,h-10,4,1,3)
 fill(a,1,h-3,w-2,2,3)
 # ledger and a slanted screen on the desktop
 for xx in (w//4,w*3//4):
  fill(a,xx-8,3,13,6,0);line(a,xx-2,3,xx-2,8,2);line(a,xx-6,5,xx-4,5,2);line(a,xx+1,6,xx+4,6,2)
 cx=w//2;fill(a,cx-7,1,14,8,3);fill(a,cx-5,2,10,5,0);fill(a,cx-4,3,8,3,2)
def couch(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,2,2,w-4,12,2);fill(a,3,3,w-6,2,1);fill(a,5,5,w-10,9,2)
 fill(a,3,14,w-6,10,1);fill(a,3,14,w-6,2,0);fill(a,2,25,w-4,3,2)
 for x in range(7,w-5,16):fill(a,x,15,1,8,2)
 fill(a,3,h-3,5,2,2);fill(a,w-8,h-3,5,2,2)
def grand_seat(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 for y in (3,17):
  fill(a,1,y,w-2,1,0);fill(a,1,y+1,w-2,11,2)
  for x in range(4,w-4,11):
   fill(a,x,y+3,8,5,1);fill(a,x,y+3,8,1,0);fill(a,x,y+8,8,2,3)
  fill(a,0,y+12,w,2,3)
def shelf(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,2,1,w-4,2,0);fill(a,1,3,w-2,h-5,2)
 for y in (4,15,26):
  if y+9>=h:break
  fill(a,3,y,w-6,9,3)
  for x in range(4,w-4,4):
   bh=5+(x//4)%3;fill(a,x,y+8-bh,3,bh,1 if (x//4)%3 else 0);dot(a,x+1,y+7,2)
  fill(a,2,y+9,w-4,2,1);fill(a,2,y+9,w-4,1,0)
 fill(a,1,h-6,w-2,3,2);fill(a,0,h-2,w,2,3)
def map_table(a):
 h,w=len(a),len(a[0]);fill(a,0,0,w,h,3)
 fill(a,2,3,w-4,h-10,2);fill(a,3,2,w-6,h-15,1)
 fill(a,7,5,w-14,h-23,0)
 # large chart: inland waters, coast line, compass, topographic contours
 c=w//2
 for x in range(12,w-12):
  y=12+round(4*math.sin(x*.16))+round(2*math.cos(x*.35))
  line(a,x,y,x,y+2,2)
  if x%7==0:dot(a,x,y+5,3)
 for cx,cy,rx,ry in [(w//3,10,8,4),(w*2//3,18,13,5),(w//2,10,5,3)]:
  ellipse(a,cx,cy,rx,ry,2,True);ellipse(a,cx,cy,max(2,rx-3),max(2,ry-2),1)
 for f in (0,1,2):
  line(a,11,8+3*f,22,8+3*f,3);line(a,w-23,7+3*f,w-12,7+3*f,3)
 fill(a,c-1,10,2,11,3);fill(a,c-5,15,10,1,3);dot(a,c,10,0)
 fill(a,3,h-16,w-6,2,0);fill(a,2,h-14,w-4,11,2)
 for x in range(7,w-8,16):
  fill(a,x,h-12,11,7,1);fill(a,x+4,h-9,3,1,3)
 fill(a,0,h-3,w,2,3)
def carpet_poly(r,x,y,w,h,p,pattern):
 # One shaped coherent rug, not repeating borders: partial edge cells are
 # cropped into individual texture motifs. Floor collision stays uniform.
 a=mat(w*16,h*16,2);ww=w*16;hh=h*16;cx=ww/2-.5;cy=hh/2-.5
 for yy in range(hh):
  for xx in range(ww):
   dx=abs((xx//2*2 if pattern=='crown' else xx)-cx);dy=abs((yy//2*2 if pattern=='crown' else yy)-cy)
   # beveled octagon shape; exact edge also guides player's eye.
   cut=max(dx/(cx-2),dy/(cy-2),(dx+dy)/(cx+cy-min(cx,cy)*.43))
   if cut>1:a[yy][xx]=3
   elif cut>.93:a[yy][xx]=1
   elif cut>.90:a[yy][xx]=0
   elif cut>.84:a[yy][xx]=1
   elif cut>.81:a[yy][xx]=3
   elif pattern!='crown' and (xx%16==4 and yy%16==4):a[yy][xx]=1
   if pattern=='procession' and .72<cut<.77 and ((xx+yy)%8<3):a[yy][xx]=1
 # emblem in the center, restrained ornamental diamonds at the corners
 if pattern=='procession':
  for center in (int(cy)-hh//4,int(cy),int(cy)+hh//4):
   for yy in range(center-12,center+13):
    for xx in range(int(cx)-12,int(cx)+13):
     d=abs(xx-int(cx))+abs(yy-center)
     if 9<=d<=12:dot(a,xx,yy,0)
   line(a,int(cx)-5,center,int(cx)+5,center,1);line(a,int(cx),center-5,int(cx),center+5,1)
 elif pattern=='crown':
  icx=int(cx);icy=int(cy)
  for yy in range(icy-18,icy+19):
   for xx in range(icx-18,icx+19):
    d=abs(xx-icx)+abs(yy-icy)
    if 16<=d<=19:dot(a,xx,yy,0)
  fill(a,icx-11,icy-3,23,10,1)
  for xx,dy in [(icx-10,0),(icx,-5),(icx+10,0)]:
   line(a,xx,icy-10+dy,xx,icy+3,0);ellipse(a,xx,icy-10+dy,2,2,0)
  fill(a,icx-14,icy+7,29,3,0)
 elif pattern=='leaf':
  ellipse(a,int(cx),int(cy),9,5,0,True);line(a,int(cx)-7,int(cy)+5,int(cx)+7,int(cy)-6,0)
 elif pattern=='river':
  for yy in range(int(cy)-8,int(cy)+9):dot(a,int(cx)+round(5*math.sin((yy-cy)/4)),yy,0)
 else:
  for yy in range(int(cy)-8,int(cy)+9):
   for xx in range(int(cx)-8,int(cx)+9):
    if 6<abs(xx-cx)+abs(yy-cy)<9:dot(a,xx,yy,0)
 for yy in range(h):
  for xx in range(w):
   r.grid[y+yy][x+xx]=cell(p,'FLOOR',[row[xx*16:(xx+1)*16]for row in a[yy*16:(yy+1)*16]])
def floor_variants(r,ch):
 # retain original floor pixels, varying layout for each room
 for yy in range(3,19):
  for xx in range(1,27):
   if (xx+yy)%7==0:r.tile(xx,yy,ch)
def build(k):
 r=Room([('W','U'),('h','H'),('W',),('m','n')][k]);backwall(r,k)
 if k==0:
  # Real central processional avenue, at the entrance it broadens into foyer.
  carpet_poly(r,11,3,6,15,1,'procession')
  r.art(2,3,8,2,5,'COUNTER',desk);r.art(18,3,8,2,5,'COUNTER',desk)
  r.art(18,10,7,2,5,'COUNTER',desk)
  r.art(2,11,6,2,2,'COUNTER',couch)
  r.art(3,15,4,2,2,'COUNTER',couch);r.tile(2,14,'l');r.tile(8,14,'l')
  for x in (2,25):r.tile(x,7,'l');r.tile(x,16,'l')
 elif k==1:
  # Separate curved turf stages; stone aisles extend the building width.
  for x,p,mark in [(3,6,'leaf'),(10,1,'river'),(17,6,'star')]:carpet_poly(r,x,5,8,9,p,mark)
  for x in (2,19):r.art(x,3,7,2,3,'COUNTER',grand_seat);r.art(x,15,7,2,3,'COUNTER',grand_seat)
  r.rect(12,3,4,2,'i');r.rect(12,16,4,1,'i')
  for x in (2,25):r.tile(x,14,'l')
 elif k==2:
  # One imposing gold-and-crimson court with an angular octagonal outline,
  # backed by a stone arch and real gilded podium, flanked by spectator nooks.
  carpet_poly(r,5,4,18,12,2,'crown')
  r.art(11,3,6,1,4,'FLOOR',lambda a: (fill(a,0,0,len(a[0]),3,0),fill(a,0,3,len(a[0]),3,1),fill(a,0,6,len(a[0]),5,2),fill(a,0,11,len(a[0]),2,0),fill(a,0,13,len(a[0]),3,3)),3)
  for x in (2,23):
   r.art(x,5,3,2,2,'COUNTER',grand_seat);r.art(x,12,3,2,2,'COUNTER',grand_seat);r.tile(x,16,'l')
  r.tile(8,3,'M');r.tile(19,3,'M')
  r.rect(13,16,2,2,'i')
 else:
  # Instead of a copied gym rug, a literal chart on a dimensional table.
  r.art(2,3,8,2,5,'COUNTER',shelf);r.art(18,3,8,2,5,'COUNTER',shelf)
  r.art(3,7,7,2,5,'COUNTER',desk);r.art(18,7,7,2,5,'COUNTER',desk)
  r.rect(8,9,12,7,'i'); r.rect(7,10,14,5,'i'); r.rect(9,10,10,5,'u');r.rect(8,11,12,3,'u')
  r.art(9,10,10,3,6,'COUNTER',map_table)
  r.art(2,11,4,2,5,'COUNTER',shelf);r.art(22,11,4,2,5,'COUNTER',shelf)
  r.art(3,15,4,2,2,'COUNTER',couch);r.art(21,15,4,2,2,'COUNTER',couch)
  for x in(2,25):r.tile(x,14,'l')
  # Original board interaction (6,4) remains readable as shelf end;
  # a bookcase can be read by approaching from its south.
 return r.finish()
out={'palettes':palettes,'rooms':[build(k)for k in range(4)]}
# Exact native art budgets: palette-aware, 8x8 glyph dedup.
for k,room in enumerate(out['rooms']):
 glyphs=set()
 for t in room['tiles']:
  for q in range(4):glyphs.add((t['palette'],tuple(row[(q%2)*8:(q%2)*8+8]for row in t['rows'][(q//2)*8:(q//2)*8+8])))
 print(k,'unique glyphs',len(glyphs),'cells',len(room['tiles']))
(root/'architecture.json').write_text(json.dumps(out,separators=(',',':'))+'\n')
