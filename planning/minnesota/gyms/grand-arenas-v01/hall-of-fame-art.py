"""Draw the Ely archive at native pixel scale. All existing gameplay cells stay unchanged."""
from PIL import Image, ImageDraw
import json, pathlib, math
P=pathlib.Path(__file__).resolve().parent
OUT=P.parent.parent.parent.parent/'target'/'hall-of-fame-review'
OUT.mkdir(parents=True,exist_ok=True)
inks=[[(30,27,20),(24,18,11),(14,10,7),(6,6,9)],[(29,30,24),(20,23,21),(12,16,18),(5,8,12)],[(31,30,20),(29,22,12),(18,12,6),(7,7,11)],[(28,30,25),(14,22,20),(8,14,15),(4,7,11)],[(31,25,17),(21,13,9),(13,7,6),(5,6,9)],[(29,31,31),(19,25,28),(10,15,22),(5,7,12)],[(31,26,17),(26,14,7),(14,8,9),(6,6,9)],[(28,27,31),(20,18,25),(11,11,16),(5,6,10)]]
C=[[tuple(round(v*255/31) for v in c) for c in p] for p in inks]
W,H=352,224
im=Image.new('RGB',(W,H),C[0][3]);d=ImageDraw.Draw(im)
def r(box,c): d.rectangle(box,fill=c)
def l(points,c,w=1): d.line(points,fill=c,width=w)
def poly(points,c):d.polygon(points,fill=c)
def border(box,p,th=1):d.rectangle(box,outline=p,width=th)
def wood(box,p):
 x0,y0,x1,y1=box;r(box,p[2]);
 for yy in range(y0,y1+1,8):
  l([(x0,yy),(x1,yy)],p[3]);l([(x0,yy+1),(x1,yy+1)],p[1]);
  for xx in range(x0+((yy//8)%2)*16,x1+1,32): l([(xx,yy+1),(xx,min(y1,yy+7))],p[3]);
def stone(box,p):
 x0,y0,x1,y1=box;r(box,p[1]);
 for y in range(y0,y1+1,16):
  l([(x0,y),(x1,y)],p[2]);l([(x0,y+1),(x1,y+1)],p[0]);
  for x in range(x0+((y//16)%2)*16,x1+1,32):
   l([(x,y+1),(x,min(y1,y+15))],p[2]);
   if x+6<x1: l([(x+5,y+6),(x+7,y+6)],p[0]);
# Walkable central archive floor: warm limestone and a subdued teal runner.
stone((96,32,255,191),C[1]);stone((160,192,191,223),C[1]);
wood((128,64,223,191),C[3]);wood((160,192,191,223),C[3]);
for x in (128,223): l([(x,64),(x,191)],C[2][2],2);l([(x+1 if x==128 else x-1,64),(x+1 if x==128 else x-1,191)],C[2][0]);
for x in (160,191):l([(x,192),(x,223)],C[2][1]);
# Central medal inlay recessed into floor, distinct from combat compass.
for y in range(97,160,16):
 for x in range(137,218,16):
  if (x//16+y//16)%2==0:
   poly([(x,y+4),(x+4,y),(x+8,y+4),(x+4,y+8)],C[3][0]);
# Perimeter built into walls, not freestanding bookcases.
for x0,x1 in ((0,95),(256,351)):
 r((x0,0,x1,191),C[0][3]);wood((x0+2,48,x1-2,191),C[0]);
 r((x0,0,x1,47),C[0][2]);r((x0,0,x1,5),C[0][3]);l([(x0,6),(x1,6)],C[2][1],2)
 r((x0+2,8,x1-2,11),C[0][1]);r((x0,44,x1,47),C[2][2]);l([(x0,44),(x1,44)],C[2][0]);
 # One recessed gallery window per side. The scene is warm evening lake/forest.
 a,b=x0+14,x1-14
 r((a,14,b,41),C[0][3]);border((a,14,b,41),C[2][1],2);r((a+3,17,b-3,37),C[5][2]);
 r((a+3,29,b-3,37),C[5][1]);
 for j,xx in enumerate(range(a+6,b-5,6)):
  t=23+(j*7)%8;poly([(xx,t),(xx-3,t+8),(xx+3,t+8)],C[5][3]);l([(xx-2,t+8),(xx+2,t+8)],C[5][2]);
 l([(a+3,33),(b-3,33)],C[5][0]);l([((a+b)//2,16),((a+b)//2,39)],C[0][3],2)
 # Two large glass display cases, four badge silhouettes each; separate profiles.
 for y0 in (57,122):
  r((x0+8,y0,x1-8,y0+47),C[0][3]);r((x0+9,y0+1,x1-9,y0+45),C[0][1]);l([(x0+9,y0+1),(x1-9,y0+1)],C[0][0],2)
  r((x0+13,y0+6,x1-13,y0+34),C[3][3]);border((x0+13,y0+6,x1-13,y0+34),C[2][2]);
  for i in range(4):
   xx=x0+19+i*19; yy=y0+19; k=i+(0 if y0==57 else 4)+(8 if x0>0 else 0)
   if k%4==0:poly([(xx,yy-7),(xx+6,yy),(xx,yy+7),(xx-6,yy)],C[2][1]);poly([(xx,yy-4),(xx+3,yy),(xx,yy+4),(xx-3,yy)],C[2][0]);
   elif k%4==1:d.ellipse((xx-6,yy-6,xx+6,yy+6),fill=C[5][1],outline=C[5][0]);l([(xx-3,yy+2),(xx+3,yy-2)],C[5][3],2)
   elif k%4==2:poly([(xx-6,yy-5),(xx+6,yy-5),(xx+5,yy+3),(xx,yy+7),(xx-5,yy+3)],C[6][1]);l([(xx-3,yy-2),(xx+3,yy-2)],C[6][0],2)
   else:poly([(xx,yy-7),(xx+2,yy-2),(xx+7,yy),(xx+2,yy+2),(xx,yy+7),(xx-2,yy+2),(xx-7,yy),(xx-2,yy-2)],C[7][1]);l([(xx,yy-4),(xx,yy+4)],C[7][0]);
   r((xx-5,y0+29,xx+5,y0+31),C[2][2]);
  r((x0+13,y0+38,x1-13,y0+42),C[0][2]);l([(x0+14,y0+38),(x1-14,y0+38)],C[0][0]);
 # Warm paneled lower shelf and trim.
 for xx in range(x0+6,x1-10,20):
  r((xx,174,xx+15,187),C[0][1]);border((xx+2,176,xx+13,185),C[0][0]);
# Replace uniform left cases with actual differently arranged archival exhibits.
# Trophy case: a tall bronze cup, smaller pennant and medallion.
r((13,63,82,91),C[3][3]);border((13,63,82,91),C[2][2]);
# Plinth, pedestal and cup with handles.
r((20,86,39,89),C[2][2]);r((27,80,32,86),C[2][1]);poly([(23,68),(36,68),(34,77),(29,81),(25,77)],C[2][1]);l([(23,68),(36,68)],C[2][0]);l([(24,69),(21,69),(21,74),(26,76)],C[2][0]);l([(35,69),(38,69),(38,74),(33,76)],C[2][0]);
poly([(48,67),(64,70),(64,83),(48,79)],C[6][1]);l([(47,67),(47,87)],C[2][0]);poly([(51,73),(54,71),(57,73),(54,77)],C[6][0]);d.ellipse((68,74,78,84),fill=C[2][1],outline=C[2][0]);
# Historic handwritten league records: a different bank of uneven bound volumes.
r((13,128,82,156),C[0][3]);border((13,128,82,156),C[2][2]);
for xx,hh,p in ((16,19,C[4]),(22,24,C[6]),(28,16,C[7]),(34,22,C[3]),(41,17,C[2]),(48,23,C[5]),(56,19,C[4]),(63,24,C[3]),(70,16,C[7]),(75,20,C[6])):
 r((xx,153-hh,xx+4,153),p[1]);l([(xx,154-hh),(xx,152)],p[0]);l([(xx+1,150),(xx+3,150)],p[2]);
l([(14,154),(81,154)],C[2][1]);
# Lower right preserves portrait history with three intentionally distinct framed team prints.
r((269,128,338,156),C[3][3]);border((269,128,338,156),C[2][2]);
for i,(xx,p) in enumerate(((272,C[5]),(293,C[3]),(314,C[7]))):
 r((xx,131,xx+18,151),C[2][2]);border((xx,131,xx+18,151),C[2][0]);r((xx+2,133,xx+16,149),p[2]);l([(xx+2,145),(xx+16,145)],p[1]);
 for j in range(2+i%2):
  cx=xx+5+j*5;d.ellipse((cx-2,136-j%2,cx+2,140-j%2),fill=p[0]);r((cx-2,141-j%2,cx+2,145),p[1]);
# A single inlaid champion seal on the aisle: replace repetitive diamonds.
wood((130,78,221,177),C[3]);
for x in (128,223):l([(x,64),(x,191)],C[2][2],2);l([(x+1 if x==128 else x-1,64),(x+1 if x==128 else x-1,191)],C[2][0]);
# Ring and laurel branches, flush with the floor instead of a raised platform.
d.ellipse((150,100,201,151),outline=C[2][2],width=3);d.ellipse((153,103,198,148),outline=C[2][0],width=1);
# Eight-point Northstar and paired laurel sprigs.
poly([(176,108),(180,120),(193,125),(180,130),(176,143),(172,130),(159,125),(172,120)],C[2][1]);poly([(176,115),(178,123),(185,125),(178,127),(176,136),(174,127),(167,125),(174,123)],C[2][0]);
for side in (-1,1):
 for j in range(4):
  x=176+side*(17+j);y=119+j*5;poly([(x,y),(x+side*5,y-4),(x+side*6,y),(x+side*3,y+4)],C[3][0]);
# Family photo read positions x5 and x16, y5: prominent portrait plaques facing central aisle.
for x in (80,256):
 r((x,77,x+15,95),C[2][3]);border((x,77,x+15,95),C[2][1],2);r((x+3,80,x+12,91),C[7][2]);
 for xx in (x+5,x+10):d.ellipse((xx-2,81,xx+2,85),fill=C[4][0]);r((xx-2,86,xx+2,90),C[7][1]);
# Continuous cedar header above central archive stand. Access lanes x6..7 and x14..15 remain stone.
r((96,0,255,31),C[0][3]);r((96,0,255,5),C[0][2]);l([(96,6),(255,6)],C[2][1],2)
r((120,10,231,27),C[3][3]);border((120,10,231,27),C[2][1],1)
font={'H':['101','101','111','101','101'],'A':['010','101','111','101','101'],'L':['100','100','100','100','111'],'O':['111','101','101','101','111'],'F':['111','100','110','100','100'],'M':['101','111','111','101','101'],'E':['111','100','110','100','111'],' ':['000']*5}
text='HALL OF FAME'; xx=(352-len(text)*8)//2
for ch in text:
 for j,row in enumerate(font[ch]):
  for i,v in enumerate(row):
   if v=='1':r((xx+i*2,14+j*2,xx+i*2+1,15+j*2),C[2][0]);
 xx+=8
# Monumental archival console in actual blocked central cells x8..13, y2..3.
r((128,32,223,63),C[0][3]);r((130,34,221,61),C[0][1]);l([(130,34),(221,34)],C[0][0],2)
for x in (134,201): r((x,39,x+16,58),C[0][2]);border((x,39,x+16,58),C[0][0]);
# Open ledger aligns with existing interaction x12,y3 (right page centrally visible).
poly([(151,41),(172,37),(176,41),(181,37),(201,41),(201,55),(177,58),(151,55)],C[2][0]);l([(176,42),(176,56)],C[2][2]);
for y in (44,47,50,53):l([(155,y),(171,y-1)],C[2][2]);l([(181,y-1),(197,y)],C[2][2]);
l([(130,60),(221,60)],C[2][2],2)
# Rear part of the physical side walls at y12/13 remains solid, except centered exit.
for x0,x1 in ((0,159),(192,351)):
 r((x0,192,x1,223),C[0][3]);r((x0,193,x1,198),C[2][2]);l([(x0,193),(x1,193)],C[2][0]);
 for xx in range(x0+5,x1-9,18):r((xx,203,xx+12,218),C[0][1]);border((xx+2,205,xx+10,216),C[0][2]);l([(xx+2,205),(xx+10,205)],C[0][0]);
l([(160,220),(191,220)],C[2][0],2)
# Hardware-like quartet selection, exact 8x8 2bpp indices per 16x16 cell.
def encode(tx,ty):
 rows=[['0']*16 for _ in range(16)];palids=[];quant=Image.new('RGB',(16,16));qp=quant.load();sp=im.load()
 for qy in range(2):
  for qx in range(2):
   ps=[sp[tx*16+qx*8+x,ty*16+qy*8+y] for y in range(8) for x in range(8)]; counts={c:ps.count(c) for c in set(ps)}
   dist=lambda a,b:sum((v-w)**2 for v,w in zip(a,b)); maps=[{c:min(range(4),key=lambda j:dist(c,pal[j])) for c in counts} for pal in C]; j=min(range(8),key=lambda k:sum(n*dist(c,C[k][maps[k][c]]) for c,n in counts.items()));palids.append(str(j))
   for by in range(8):
    for bx in range(8):
     cx=qx*8+bx;cy=qy*8+by;v=maps[j][ps[by*8+bx]];rows[cy][cx]=str(v);qp[cx,cy]=C[j][v]
 return {'inks':''.join(palids),'rows':[''.join(row) for row in rows]},quant
layout=json.loads((P/'layout.json').read_text()); plan=next(v for v in layout if v['id']=='MnLeagueHallOfFame'); art=json.loads((P/'art.json').read_text()); assert plan['width']==11 and plan['height']==7
art['palettes']['Register']=[sum([list(v) for v in pal],[]) for pal in inks]; art['tiles']={k:v for k,v in art['tiles'].items() if not k.startswith('arenaRegister')}; plan['cells']=[];keys={};quant=Image.new('RGB',(W,H))
for y in range(14):
 for x in range(22):
  t,p=encode(x,y);k=(t['inks'],tuple(t['rows']));
  if k not in keys: name=f'arenaRegister{len(keys):03d}';keys[k]=name;art['tiles'][name]=t
  plan['cells'].append(keys[k]);quant.paste(p,(x*16,y*16))
(P/'layout.json').write_text(json.dumps(layout,indent=2)+'\n');(P/'art.json').write_text(json.dumps(art,indent=2)+'\n');quant.save(OUT/'hall-of-fame-authored.png');print('Hall of Fame:',len(keys),'unique indexed 16x16 art cells')
