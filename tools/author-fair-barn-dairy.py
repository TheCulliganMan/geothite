#!/usr/bin/env python3
"""Author the original native 16px art and exact expansion plans for the Fair.
Uses the authenticated source receipt, retaining every original block and draw.
No images or music fetched. New colors are native BGR555 palettes.
"""
import json,pathlib
R=pathlib.Path(__file__).resolve().parents[1]; D=R/'planning/minnesota/revisions/1228-fair-barn-dairy'
src=json.load(open(D/'source-receipt.json'))
def bgr(colors):return [v for c in colors for v in c]
palettes={
 'fairBarnWing': [
  [(28,21,12),(24,16,8),(18,10,5),(8,5,4)],
  [(26,20,13),(21,14,8),(15,8,5),(7,4,4)],
  [(26,22,11),(22,16,5),(15,10,3),(8,5,3)],
  [(26,24,18),(16,9,8),(12,5,4),(6,4,4)],
  [(24,25,20),(15,18,13),(9,12,9),(5,6,5)],
  [(23,25,28),(14,19,23),(8,11,15),(4,5,8)],
  [(28,24,16),(20,14,8),(10,6,4),(4,3,3)],
  [(21,13,7),(16,8,5),(10,5,4),(5,3,3)],
 ],
 'fairDairyWing': [
  [(27,28,24),(23,25,21),(18,22,20),(9,14,15)],
  [(26,26,22),(22,23,20),(17,19,18),(9,14,15)],
  [(28,25,15),(23,20,8),(16,12,4),(8,7,5)],
  [(26,28,25),(16,22,22),(8,15,17),(4,7,10)],
  [(27,25,21),(23,19,16),(18,11,8),(9,5,4)],
  [(28,29,28),(20,23,25),(12,16,19),(5,8,11)],
  [(26,28,25),(18,23,20),(9,16,15),(5,8,9)],
  [(24,27,25),(15,19,19),(7,11,13),(4,6,7)],
 ]}
art={'palettes':{k:[bgr(a)for a in arr]for k,arr in palettes.items()},'tiles':{},'rooms':{}}
def blank(v=0):return [[v]*16 for _ in range(16)]
def rect(a,x0,y0,x1,y1,c):
 for y in range(max(0,y0),min(16,y1)):
  for x in range(max(0,x0),min(16,x1)):a[y][x]=c
def line(a,x0,y0,x1,y1,c):
 steps=max(abs(x1-x0),abs(y1-y0),1)
 for q in range(steps+1):
  x=round(x0+(x1-x0)*q/steps);y=round(y0+(y1-y0)*q/steps)
  if 0<=x<16 and 0<=y<16:a[y][x]=c
def circle(a,x,y,r,c):
 for yy in range(max(0,y-r),min(16,y+r+1)):
  for xx in range(max(0,x-r),min(16,x+r+1)):
   if (xx-x)**2+(yy-y)**2<=r*r:a[yy][xx]=c
def tile(name,a,ink):
 art['tiles'][name]={'inks':str(ink)*4 if isinstance(ink,int) else ink,'rows':[''.join(map(str,row))for row in a]};return name
def floor(prefix,dairy,n,aisle):
 a=blank()
 if dairy:
  for y in [0,8]:rect(a,0,y,16,y+1,2)
  for x in [0,8]:rect(a,x,0,x+1,16,2)
  if aisle:rect(a,2,1,3,8,1);rect(a,10,9,11,16,1)
  else:rect(a,1,1,8,2,1);rect(a,9,9,16,10,1)
 else:
  for y in [0,5,10,15]:rect(a,0,y,16,y+1,2)
  for y in [1,6,11]:rect(a,(n*3+y)%14,y,(n*3+y)%14+1,y+4,2)
  for y in [3,8,13]:rect(a,(n*5+y)%11,y,(n*5+y)%11+4,y+1,1)
  if aisle:rect(a,0,0,16,1,1);rect(a,0,15,16,16,1)
 return tile(f'{prefix}Floor{n}{int(aisle)}',a,1 if aisle else 0)
def wall(prefix,dairy,n,back):
 a=blank(2)
 rect(a,0,1,16,4,1);rect(a,0,4,16,5,3)
 if back:
  if dairy:
   rect(a,1,6,15,13,0);rect(a,2,7,14,12,1);rect(a,3,8,13,9,0)
   rect(a,7,6,9,13,2)
  else:
   for x in range(1,16,4):rect(a,x,5,x+2,14,1)
   rect(a,0,13,16,15,3)
 else:rect(a,0,8,16,11,1)
 rect(a,0,15,16,16,3)
 return tile(f'{prefix}Wall{n}{int(back)}',a,7)
def group_prop(prefix,dairy,role,width,lx,ly):
 W=width*16;H=32;a=[[3]*W for _ in range(H)]
 def rr(x0,y0,x1,y1,c):
  for y in range(max(0,y0),min(H,y1)):
   for x in range(max(0,x0),min(W,x1)):a[y][x]=c
 def ll(x0,y0,x1,y1,c):
  steps=max(abs(x1-x0),abs(y1-y0),1)
  for q in range(steps+1):
   x=round(x0+(x1-x0)*q/steps);y=round(y0+(y1-y0)*q/steps)
   if 0<=x<W and 0<=y<H:a[y][x]=c
 def ellipse(cx,cy,rx,ry,c):
  for y in range(max(0,cy-ry),min(H,cy+ry+1)):
   for x in range(max(0,cx-rx),min(W,cx+rx+1)):
    if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1:a[y][x]=c
 rr(1,3,W-1,29,2);rr(2,4,W-2,6,0);rr(2,6,W-2,23,1)
 rr(2,23,W-2,28,2);rr(3,24,W-3,25,0)
 for x in [4,W//2,W-5]:rr(x,26,x+2,28,3)
 if not dairy:
  if role==1:
   rr(5,7,W-20,22,3);rr(6,7,W-20,9,0);rr(8,10,W-23,20,2)
   for x in range(10,W-25,6):rr(x,13,x+3,16,0)
   rr(W-17,8,W-5,21,0);rr(W-15,10,W-8,15,2);rr(W-11,15,W-8,20,3)
   for x in range(W-16,W-7,2):rr(x,10,x+1,13,1)
   ink=1
  elif role==2:
   rr(4,4,W-4,23,2);rr(5,5,W-5,7,0)
   for x in [W//4,W//2,3*W//4]:
    ellipse(x,12,4,4,0);ellipse(x,12,2,2,1)
    ll(x-2,15,x-5,20,0);ll(x+2,15,x+5,20,0)
   rr(4,21,W-4,23,0);ink=3
  elif role==3:
   rr(5,7,W-5,22,0);rr(7,9,W//2-2,20,1)
   rr(9,12,15,15,2);rr(17,11,23,13,2);rr(17,17,25,19,2)
   for x,y in [(W//2+4,11),(W//2+12,8),(W//2+20,13)]:
    rr(x,y,x+5,20,2);rr(x+1,y-2,x+4,y,3)
   ink=4
  elif role==4:
   for x0,y0,x1,y1 in [(4,9,W//2+2,23),(W//2-2,6,W-5,23),(W//2-10,3,W//2+13,13)]:
    rr(x0,y0,x1,y1,0);rr(x0,y1-2,x1,y1,2)
    for y in range(y0+3,y1-1,3):rr(x0+1,y,x1-1,y+1,1)
    for x in [x0+5,x1-6]:rr(x,y0,x+2,y1,2)
   ink=2
  elif role==5:
   rr(4,4,W//2,23,2);rr(7,6,W//2-2,8,0)
   for x in [10,21]:
    ll(x-3,9,x-3,17,0);ll(x-3,17,x+3,21,0);ll(x+3,21,x+5,9,0);rr(x,14,x+3,16,1)
   rr(W//2+2,8,W-4,22,0)
   for x in [W//2+6,W-15]:ellipse(x,14,5,7,1);rr(x-2,8,x+2,10,2)
   ink=6
  elif role==6:
   rr(4,4,W-5,23,2);rr(6,6,W-7,21,0)
   rr(8,8,W//2,19,1);ll(10,15,W//2-4,11,2);ll(12,10,W//2-6,17,2)
   for y in [9,12,15,18]:rr(W//2+4,y,W-10,y+1,2)
   ink=5
  else:
   for x0,x1 in [(3,W//2-1),(W//2+1,W-3)]:
    rr(x0,7,x1,22,0);rr(x0,11,x1,13,1)
    rr(x0+4,7,x0+6,22,2);rr(x1-6,7,x1-4,22,2)
   ink=2
 else:
  if role==1:
   rr(4,7,W//2+3,23,1);ellipse(W//4,8,12,6,0);ellipse(W//4,9,9,4,2)
   rr(7,10,W//2-3,22,1);rr(9,12,12,21,0)
   rr(W//2+6,6,W-5,17,3);rr(W//2+8,8,W-7,13,1)
   for x in range(W//2+9,W-7,5):rr(x,14,x+2,16,0)
   ll(W//2,16,W//2+8,20,2);rr(W//2+7,19,W-8,22,2);ink=5
  elif role==2:
   rr(3,20,W-3,24,2);rr(5,18,W-5,21,0)
   ellipse(W//2,14,8,6,0);ellipse(W//2,8,5,5,0)
   ellipse(W//2-5,6,3,4,1);ellipse(W//2+5,6,3,4,1)
   rr(W//2-3,12,W//2+3,15,1);rr(W//2+1,7,W//2+2,8,3);ink=2
  elif role==3:
   ellipse(W//4,8,10,5,0);ellipse(W//4,9,7,3,2)
   rr(W//4-3,13,W//4+3,22,2);rr(W//4-9,21,W//4+9,23,0)
   rr(W//2+4,8,W-7,22,0);rr(W//2+6,10,W-9,13,2)
   rr(W//2+6,16,W-9,18,2);rr(W//2+9,6,W//2+11,9,2);ink=3
  elif role==4:
   rr(4,7,W-4,22,0);rr(6,9,W-6,20,2)
   for i,x in enumerate(range(8,W-8,6)):
    rr(x,11+(i%2),x+4,16+(i%2),0);rr(x,16+(i%2),x+4,17+(i%2),1)
   ink=2
  elif role==5:
   rr(4,9,W-5,22,2)
   for i,x in enumerate(range(6,W-9,9)):
    rr(x,9+(i%2)*3,x+6,21,0);rr(x+1,7+(i%2)*3,x+5,9+(i%2)*3,0)
    rr(x,14+(i%2),x+6,17+(i%2),2)
   ink=3
  elif role==6:
   rr(4,7,W-4,22,0);rr(6,9,W-6,20,2);rr(8,11,W-8,18,1)
   rr(W//2-2,3,W//2+2,11,0);rr(W//2-2,3,W//2+8,6,0)
   rr(W//2+6,5,W//2+8,9,0);ellipse(W//2,15,3,2,2);ink=5
  else:
   rr(4,4,W-4,23,0);rr(5,6,W-5,21,1)
   for x in range(9,W-5,12):rr(x,6,x+1,21,2);rr(x+2,11,x+4,15,3)
   ink=6
 q=[row[lx*16:(lx+1)*16] for row in a[ly*16:(ly+1)*16]]
 return tile(f'{prefix}Bank{role}w{width}x{lx}y{ly}',q,ink)

plans=[];relief=[]
texts=[
 [['GROOMING TOOLS','The soft brush','is for its neck.'],['BLUE RIBBON','Clean coats and','calm partners.'],['HERD CHECK','Watch their gait','and appetite.'],['BEDDING','Dry straw keeps','the pens warm.'],['HARNESS RACK','Fit the straps','before work.'],['FARM RECORDS','Every calf has','its own entry.']],
 [['COOLING VAT','Fresh milk goes','into the cold vat.'],['BUTTER CARVING','The chilled butter','holds its shape.'],['CREAM SEPARATOR','The cream rises','from the milk.'],['TRAY DISPLAY','Chill the tray','before carving.'],['MILK TO TABLE','Keep each carton','cool and clean.'],['WASH STATION','Rinse each tool','after the exhibit.']]
]
for di,s in enumerate(src['plans']):
 dairy=bool(di);prefix='fairDairyWing' if dairy else 'fairBarnWing';nw,nh=s['new_dimensions_metatiles'];ow,oh=s['old_dimensions_metatiles'];blocks=[int(b,16)for b in s['new_blocks_hex']];old=[int(b,16)for b in s['old_blocks_hex']];w=int(s['wall_block_hex'],16);f=int(s['floor_block_hex'],16)
 notes=s['notes_or_exhibit_south_approach'];draw=[];rows=[]
 for y in range(nh*2):
  row=''
  for x in range(nw*2):
   b=blocks[(y//2)*nw+x//2];role='.';finish=None
   if x>=ow*2:
    if b==f:
     role='g';finish=floor(prefix,dairy,(x+y)%4, (18<=x<=21 if dairy else 16<=x<=19))
    elif b==w:
     exhibit=next(((i+1,xx,yy-1,2 if dairy and xx>=22 else 4) for i,(xx,yy) in enumerate(notes) if yy-1<=y<=yy and xx<=x<xx+(2 if dairy and xx>=22 else 4)),None)
     if exhibit is None and y in [14,15] and x not in [ow*2,ow*2+1,nw*2-2,nw*2-1]:
      start=(12 if x<20 else 20) if not dairy else (14 if x<22 else 22); exhibit=(7,start,14,2 if dairy and start>=22 else 4)
     if exhibit:
      r,xx,yy,width=exhibit;role=str(r);finish=group_prop(prefix,dairy,r,width,x-xx,y-yy)
     else:role='W';finish=wall(prefix,dairy,x%2,y<2)
   draw.append(f'{finish}|{prefix}' if finish else None);row+=f'{b:02x}{role}'
  rows.append(row)
 plans.append({'id':s['map'],'bank':s['bank'],'old_width':ow,'old_height':oh,'width':nw,'height':nh,'old':old,'blocks':blocks,'draw':draw,'notes':[{'at':at,'lines':[[v[0]],v[1:]]}for at,v in zip(notes,texts[di])],'visitor':None})
 relief.append({'map':s['map'],'bank':s['bank'],'width':nw*2,'height':nh*2,'style':'fairDairyWing' if dairy else 'fairBarnWing','rows':rows})
(D/'plans.json').write_text(json.dumps(plans,indent=2)+'\n')
(D/'art.json').write_text(json.dumps(art,indent=2)+'\n')
(R/'crates/crystal-voxel-view/src/mesh/northstar_room_relief/fair_exhibits.json').write_text(json.dumps(relief,indent=2)+'\n')
print(len(art['tiles']),'original native tiles; plans',len(plans))
