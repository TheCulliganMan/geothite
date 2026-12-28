"""Exact four native training room finish plans; 2D source tiles and 3D material geometry."""
import json,pathlib,math
from PIL import Image,ImageDraw
H=pathlib.Path(__file__).parent
DATA=[
('MnDuluthMaritimeCoop3F','facility',[64,65,70,71,72,65,65,64,64,5,1,1,1,1,1,65,65,73,73,73,73,73,73,65,65,73,73,73,73,73,73,64,64,73,73,73,73,73,73,64,64,64,65,65,64,64,65,65],['################','################','##.X############','##............##']+['##............##']*6+['################','################'],[(3,2),(3,3)]),
('MnDuluthQuarryPractice','mn_home_house_duluthquarrypractice',[10,10,10,10,10,10,10,10,10,4,5,65,66,67,29,10,10,15,68,69,70,71,72,10,10,73,74,75,76,77,78,10,10,79,80,81,82,83,84,10,10,10,10,10,11,10,10,10],['################','################','#####X#####X####','##XX..XXXX...X##','##............##','##............##','##............##','##............##','####........####','##XX........XX##','########..######','########XX######'],[(8,10),(8,11),(9,11)]),
('MnDuluthTrainingAnnex','facility',[64,81,82,83,84,81,81,64,64,1,1,1,1,1,1,81,81,85,85,85,85,85,85,81,81,85,85,85,85,85,85,64,64,85,85,85,85,85,85,64,64,64,81,81,12,64,81,81],['################','################','################']+['##............##']*7+['########..######','########XX######'],[(8,9),(8,11),(9,11)]),
('MnStPaulWestsideArena','mn_home_house_stpaulwestsidearena',[4,5,3,65,66,67,68,69,15,70,71,72,73,45,74,39,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,46,97,6,11,98,99,100,101,102,7],['###X###X###X###X','XX..............','..........####.X','...............X','...............X','...............X','....##......##.X','...............X','................','................','#..............#','#.XX...........#'],[(2,11),(3,11),(3,10)])
]
PALETTES=[('D5C6A4','9A7955','605341','2F383B','B6D7D5','588B98','285768','1A3542'),
('D0C4A4','9D8F72','6A6B61','343A3C','E9C77E','A5A28B','6F716C','414A4C'),
('E3CCA4','B28D64','775D41','3E3940','F4D8A2','BC8663','8D4F41','4F3337'),
('E6C497','BC956F','917657','453C35','F3D9A0','CC735E','93464B','4B3542')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
def up(c):return tuple(round(v*255/31) for v in c)
tiles={};pals={};plans=[];relief=[]
preview=Image.new('RGB',(4*256,192),(28,32,46))
for n,(name,bank,blocks,collision,warps) in enumerate(DATA):
 assert len(blocks)==48 and len(collision)==12 and all(len(r)==16 for r in collision)
 pal=[list(sum((rgb(c) for c in PALETTES[n][k:k+4]),())) for k in (0,4)];pal*=4;pals['tc'+str(n)]=pal
 im=Image.new('L',(256,192),1);ink=Image.new('L',(256,192),0);d=ImageDraw.Draw(im);a=ImageDraw.Draw(ink)
 # The full court surface and deck lines are native floor artwork only.
 # Artwork is clipped to source floor cells below; never moves actors.
 if n==0:
  # Shipboard deck: true navigational compass and longitudinal deck courses.
  for y in range(0,192,8):
   d.line((0,y,255,y),fill=2);d.line((0,y+1,255,y+1),fill=0)
  d.rounded_rectangle((64,68,191,143),radius=10,fill=1,outline=3,width=2)
  a.rectangle((64,68,191,143),fill=1)
  d.rounded_rectangle((69,73,186,138),radius=8,outline=0,width=2)
  d.ellipse((105,83,151,129),outline=0,width=2)
  d.polygon([(128,79),(135,104),(155,106),(135,112),(128,136),(121,112),(101,106),(121,100)],fill=0)
  d.polygon([(128,83),(128,106),(134,104)],fill=2)
  d.line((74,106,97,106),fill=0,width=2);d.line((160,106,182,106),fill=0,width=2)
  for x in (73,183):
   d.line((x,83,x,130),fill=0,width=2)
 elif n==1:
  # Quarry: octagonal mineral drill pad, layered masonry, hazard ticks.
  for x in range(0,256,16):d.line((x,0,x,191),fill=2)
  for y in range(0,192,16):d.line((0,y,255,y),fill=2)
  a.rectangle((48,64,207,143),fill=1)
  poly=[(64,64),(191,64),(207,80),(207,127),(191,143),(64,143),(48,127),(48,80)]
  d.polygon(poly,fill=2,outline=0,width=3)
  d.polygon([(68,72),(187,72),(199,84),(199,123),(187,135),(68,135),(56,123),(56,84)],outline=3,width=2)
  for x in (74,181):
   d.rectangle((x-8,89,x+8,118),fill=1,outline=0,width=2)
   for y in range(92,119,7):d.line((x-7,y,x+7,y-5),fill=2,width=2)
  d.ellipse((110,86,146,122),outline=0,width=2)
  d.polygon([(128,90),(139,104),(128,118),(117,104)],fill=1,outline=0,width=2)
 elif n==2:
  # Training annex: two actual practice lanes rather than a single cloned mat.
  for y in range(0,192,8):d.line((0,y,255,y),fill=2)
  for x in (48,136):
   a.rectangle((x,64,x+71,143),fill=1)
   d.rectangle((x,64,x+71,143),fill=2,outline=0,width=2)
   d.rectangle((x+5,69,x+66,138),outline=1,width=1)
   d.line((x+7,79,x+64,79),fill=0,width=2);d.line((x+7,128,x+64,128),fill=0,width=2)
   d.ellipse((x+25,91,x+46,112),outline=0,width=2)
   d.line((x+35,86,x+35,116),fill=0);d.line((x+20,101,x+50,101),fill=0)
 elif n==3:
  # Westside civic arena: full varnished competition ring and red corners.
  for y in range(0,192,8):d.line((0,y,255,y),fill=2)
  a.rectangle((64,48,223,159),fill=1)
  d.rectangle((64,48,223,159),fill=2,outline=0,width=4)
  d.rectangle((71,55,216,152),outline=1,width=2)
  d.rectangle((76,60,211,147),outline=0,width=2)
  d.ellipse((124,82,164,122),outline=0,width=2)
  d.line((80,104,122,104),fill=0,width=2);d.line((166,104,207,104),fill=0,width=2)
  for x in (76,195):
   for y in (60,132):d.rectangle((x,y,x+15,y+15),fill=3,outline=1,width=2)
 # Use each 16-pixel core cell's palette; align principal designs to both
 # core and shader source coordinates. Clip across 8px quadrant boundaries.
 draw=[];rows=[]
 for y in range(12):
  row=''
  for x in range(16):
   b=blocks[y//2*8+x//2];c=collision[y][x];role='.'
   if (x,y) not in warps:
    if c=='.' and 3<=y<=9:role='F'
    elif c=='#' and y==2 and 4<=x<=13:role='M' if n==1 or (n in (0,2) and x in (4,11,12,13)) else '.'
    elif c in ('#','X') and n==1 and y in (8,9) and x in (2,3,12,13):role='M'
    elif c=='#' and (y==1 or y==10 or x in (1,14)) and n!=3:role='W'
    elif c=='#' and n==3 and y==6 and x in (4,5,12,13):role='M'
   row+=f'{b:02x}'+role
   if role not in ('F','M') or (role=='M' and (n==3 or (n==1 and y==2))):draw.append(None);continue
   crop=im.crop((x*16,y*16,x*16+16,y*16+16));pi=ink.crop((x*16,y*16,x*16+16,y*16+16))
   if role=='M':
    crop=Image.new('L',(16,16),3);pi=Image.new('L',(16,16),1);g=ImageDraw.Draw(crop)
    g.rectangle((1,1,14,14),fill=2,outline=0)
    if n==0:
     if x%2:g.ellipse((3,3,12,12),outline=0,width=2);g.ellipse((5,5,10,10),fill=3)
     else:g.line((2,12,13,3),fill=0,width=2);g.line((3,12,13,4),fill=1)
    elif n==1:
     g.polygon([(2,12),(3,5),(7,2),(13,6),(14,11),(9,14)],fill=1,outline=0);g.line((6,3,9,12),fill=3)
    elif n==2:
     g.ellipse((2,2,13,13),fill=1,outline=0);g.ellipse((5,5,10,10),fill=3,outline=0)
    else:g.rectangle((2,4,13,12),fill=1,outline=0);g.line((3,9,12,9),fill=3)
   key=f'tc{n}_{x}_{y}'
   inks=''.join(str(pi.getpixel((xx+4,yy+4))) for yy in (0,8) for xx in (0,8))
   tiles[key]={'inks':inks,'rows':[''.join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
   draw.append(key+'|tc'+str(n))
   px=Image.new('RGB',(16,16))
   px.putdata([up(pal[int(inks[(yy//8)*2+xx//8])][crop.getpixel((xx,yy))*3:crop.getpixel((xx,yy))*3+3]) for yy in range(16) for xx in range(16)])
   preview.paste(px,(n*256+x*16,y*16))
  rows.append(row)
 plans.append({'map':name,'bank':bank,'blocks':blocks,'draw':draw})
 relief.append({'map':name,'bank':bank,'width':16,'height':12,'style':'training-court','rows':rows})
(H/'art.json').write_text(json.dumps({'palettes':pals,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n')
(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n')
(H/'relief.json').write_text(json.dumps(relief,separators=(',',':'))+'\n')
preview.save(H/'source-art-review.png')
