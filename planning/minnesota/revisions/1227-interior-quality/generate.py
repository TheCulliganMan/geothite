#!/usr/bin/env python3
"""Author distinct wings against the immutable native geometry audit.

Floor, wall and furniture drawings use native RGB555, 2-bit 8x8 quadrants,
with deliberately authored object silhouettes. Regenerate with the inspected
runtime geometry JSON (not an arbitrary pack's contents).
"""
import json, sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).parent
TILES={}; PALETTES={}
def rgb(s): return [round(int(s[i:i+2],16)*31/255) for i in (0,2,4)]
def colors(*s): return [v for c in s for v in rgb(c)]
def palette(name, floor, wall, wood, cloth, glass, metal, accent, dark):
    PALETTES[name]=[colors(*x.split()) for x in [floor,wall,wood,cloth,glass,metal,accent,dark]]
# Each room is a material system; oak is only one of eight environments.
palette('qiHarbor','f1e6c9 d2c7ac a59d8b 585d61','c5dbdb 72969e 3d5567 233244','f9cb8c b48250 78503d 302b31','d9f2e5 6babaa 367780 264353','d6e9f5 75b8cc 386c87 253b54','f7e1a4 d5ab66 957447 493b39','f1b9a4 d67b66 994c40 5a333b','667181 475563 303a48 1e2933')
palette('qiCivic','faf0d8 d6c5aa b7a387 847b6c','e7e4d0 c3b898 8c816e 55484a','f5d2a1 b18859 785639 3c2830','dddfbd 91a27e 57684e 343c37','e1f1da 95bfc0 5d8688 38525e','fff0b9 dbbd7a 9f7b46 5a4235','e7b0a6 c37b77 86504c 4e353f','807b75 5a5154 42373f 2c2934')
palette('qiStudy','eddfc8 d6cfb8 b0a99a 6d7776','c4dbd3 839e92 4d7069 34484d','f6c691 ae794b 724b3f 362e39','cee4c8 8fac84 577659 354a4d','d4f1f0 83b5ba 397b83 2b535f','f4eac3 c5ad73 85734a 484746','e8c7ac ca947c 8b6057 4c4349','777f82 525b65 394551 25323e')
palette('qiKitchen','faf0db e3d6c4 b4b3a3 71776d','d8e6df b0c9be 719790 3e5557','f8ddae c89c6f 8b644e 4a4444','edf1d1 b3cda8 7b9b79 4a6359','d7eef3 91bfc5 567f8c 324f59','fef5d4 d5d8c9 909c9f 49595f','fff0b2 ecb273 c57955 7a483c','7c8480 525b5a 36484b 2b373e')
palette('qiLodge','e8d8b6 b8a18a 9e8a74 5e534f','c8d9d8 8ea5ae 557681 304c58','f3d59f bf975f 865f49 4c3841','ccd9df 8fa6bb 536f90 354b6a','d6eaf0 7bb5c6 3f8098 284c62','f9e5a5 dcb76f 9d7847 564745','f1c9aa c88d78 976355 563f4d','757c7f 525e64 394650 29323d')
palette('qiWorks','e0e1d5 bcc5c1 929f9e 596c74','c1d6d5 83a1a5 577b80 324952','f3d5a4 b8996a 8a7358 5a504f','d2e1cc a5bca2 689286 3a6a68','dbf1ef 9bd1d1 4a8f9e 315363','f5e8ae d3af65 97733e 4e4842','efd7b0 e2a769 b97945 6c493a','97aab3 6d858f 4c5d6b 2b3e4c')
palette('qiTheater','f5deb3 d6b890 aa927c 70625f','e9d5c9 b3a0ac 726e88 3f4057','f2c78d b7865c 86534a 4f3745','e6cbe3 be91bb 8e648e 53435e','d9e6e9 88aeba 557b91 33485f','f7e8ba dfba77 9d774f 564b4e','f7c7b7 d88e90 9e626d 633c52','897c8c 655c71 4b435b 302d43')
palette('qiSchool','ecf1e1 cbd9cc a1bdad 6e8d8a','d6ded7 9eb7b3 608c94 365f70','f7dba5 bd9065 8c6450 524b4b','ffe1bc e3b180 c4825e 72534f','dbf1ee 88c5c2 53989b 355f72','f6eac7 d2ba7c 918044 4b544d','ede2a3 b7bc76 839056 505d46','8aa1a5 657d82 465f68 304b56')

def tile(name,im,inks='0000'):
    assert im.size==(16,16); TILES['qi_'+name]={'inks':inks,'rows':[''.join(str(im.getpixel((x,y))) for x in range(16)) for y in range(16)]};return 'qi_'+name

def ground(kind,variant):
    im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im)
    if kind=='stone':
        # 32px ashlar joints alternate along the corridor, not noisy confetti.
        if variant%2: d.line((0,0,0,15),fill=2);d.line((1,0,1,15),fill=0)
        d.line((0,0,15,0),fill=2);d.line((0,1,15,1),fill=0)
        if variant==3:d.point((11,12),fill=2)
    elif kind=='plank':
        for y in [0,7,14]:d.line((0,y,15,y),fill=2);d.line((0,y+1,15,y+1),fill=0)
        d.line(((variant*5+4)%16,1,(variant*5+4)%16,7),fill=2)
        d.line(((variant*7+9)%16,8,(variant*7+9)%16,14),fill=2)
        d.line((3,11,5,11),fill=0)
    elif kind=='checker':
        a,b=(0,1) if variant%2==0 else (1,0)
        d.rectangle((0,0,7,7),fill=a);d.rectangle((8,0,15,7),fill=b);d.rectangle((0,8,7,15),fill=b);d.rectangle((8,8,15,15),fill=a)
        d.line((0,0,15,0),fill=2);d.line((0,0,0,15),fill=2)
    elif kind=='parquet':
        for y in range(0,16,8):
            for x in range(0,16,8):
                horiz=((x//8+y//8+variant)%2==0)
                d.rectangle((x,y,x+7,y+7),fill=1);d.point((x,y),fill=2);d.line((x+1,y+7,x+6,y+7),fill=2)
                if horiz: d.line((x+1,y+3,x+6,y+3),fill=0)
                else: d.line((x+3,y+1,x+3,y+6),fill=0)
    else: # commercial rubber / ceramic
        d.line((0,0,15,0),fill=2);d.line((0,15,15,15),fill=0);d.line((0,0,0,15),fill=2)
        if variant%2==0:d.point((7,6),fill=0)
    return tile(f'{kind}{variant}',im)
for k in ['stone','plank','checker','parquet','rubber']:
 for v in range(4):ground(k,v)

# The back elevation retains continuous crown, wall panels, base and skirting.
def wall_tile(name,role,variant=0):
 im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im)
 if role=='top':
  d.rectangle((0,0,15,2),fill=3);d.line((0,3,15,3),fill=0);d.line((0,4,15,4),fill=2)
  d.rectangle((1,7,14,15),outline=2);d.line((2,8,13,8),fill=0)
 elif role=='base':
  d.rectangle((0,0,15,8),fill=1);d.rectangle((1,0,14,7),outline=2);d.line((0,9,15,9),fill=0);d.rectangle((0,10,15,13),fill=2);d.line((0,15,15,15),fill=3)
 elif role=='left':
  d.rectangle((0,0,15,15),fill=3);d.rectangle((2,0,10,15),fill=2);d.line((3,0,3,15),fill=0);d.line((12,0,12,15),fill=1)
 elif role=='right':
  d.rectangle((0,0,15,15),fill=3);d.rectangle((5,0,13,15),fill=2);d.line((12,0,12,15),fill=0);d.line((3,0,3,15),fill=1)
 elif role=='front':
  d.rectangle((0,0,15,4),fill=1);d.line((0,0,15,0),fill=3);d.line((0,5,15,5),fill=0);d.rectangle((0,6,15,15),fill=3)
 elif role=='window':
  d.rectangle((0,0,15,13),fill=3);d.rectangle((2,2,13,11),fill=1)
  d.polygon([(2,9),(8,3),(8,6),(2,12)],fill=0);d.line((2,7,13,7),fill=2);d.line((7,2,7,13),fill=3);d.line((0,14,15,14),fill=0);d.line((0,15,15,15),fill=2)
 elif role=='vent':
  d.rectangle((0,0,15,15),fill=2,outline=3);d.rectangle((1,1,14,14),outline=0);
  for k in range(4,13,3):d.line((3,k,12,k),fill=3);d.line((3,k+1,12,k+1),fill=1)
 elif role=='fluted':
  d.rectangle((0,0,15,15),fill=2,outline=3);d.line((0,0,15,0),fill=0);
  for k in [3,7,11]:d.line((k,3,k,12),fill=0);d.line((k+1,3,k+1,12),fill=1)
 elif role=='sconce':
  d.rectangle((0,0,15,15),fill=2,outline=3);d.ellipse((4,1,11,8),fill=0,outline=1);d.line((7,8,7,12),fill=3);d.line((5,12,9,12),fill=0)
 elif role=='shadow':
  d.rectangle((0,0,15,15),fill=3)
 elif role=='portal':
  d.rectangle((0,0,15,15),fill=1);d.line((0,0,15,0),fill=0);d.line((0,1,15,1),fill=2);d.line((0,14,15,14),fill=2);d.line((0,15,15,15),fill=0)
 return tile(name,im,'4444' if role=='window' else ('7777' if role=='shadow' else '1111'))
for r in ['top','base','left','right','front','window','portal','shadow','vent','fluted','sconce']:wall_tile(r,r)

# Distinct rugs are structural acoustic/floor zones; not repetitive 3x2 icons.
for part in ['north','south','west','east','middle','nw','ne','sw','se']:
 im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im)
 if part in ['north','nw','ne']:d.rectangle((0,0,15,2),fill=3);d.line((0,3,15,3),fill=0)
 if part in ['south','sw','se']:d.rectangle((0,13,15,15),fill=3);d.line((0,12,15,12),fill=0)
 if part in ['west','nw','sw']:d.rectangle((0,0,2,15),fill=3);d.line((3,0,3,15),fill=0)
 if part in ['east','ne','se']:d.rectangle((13,0,15,15),fill=3);d.line((12,0,12,15),fill=0)
 if part=='middle':d.point((7,7),fill=2);d.point((8,7),fill=0)
 tile('runner_'+part,im,'3333')

# Draw distinct furniture icons across whole two-movement-cell fixtures.
# 32-px canvas -> split without gaps; visible top, dark front/legs and highlights.
def piece(name,typ,wide=2):
 w=wide*16;h=32;im=Image.new('L',(w,h),3);d=ImageDraw.Draw(im); inks=[2]*(w//8*h//8)
 def inkrect(x0,y0,x1,y1,ink):
  for y in range(y0//8,y1//8+1):
   for x in range(x0//8,x1//8+1):inks[y*(w//8)+x]=ink
 def r(box,fill,outline=None):d.rectangle(box,fill=fill,outline=outline)
 def line(points,fill=2,width=1):d.line(points,fill=fill,width=width)
 # These objects are exact solid geometry. Leave no transparent fake floor.
 if typ in ['bookcase','locker','retail','record','pantry','gear','cubby']:
  r((0,0,w-1,31),2,3);r((1,1,w-2,3),0);r((2,4,w-3,27),3)
  for yy in [5,15]:
   r((2,yy+8,w-3,yy+10),1);line((2,yy+8,w-3,yy+8),0)
   for xx in range(3,w-4,6):
    if typ in ['bookcase','record']:
     for k in range(3):r((xx+k,yy+(k%2),xx+k,yy+6),[0,1,2][k]);line((xx+1,yy+3,xx+1,yy+4),0)
    elif typ in ['locker','cubby']:
     r((xx,yy,xx+4,yy+6),1,2);line((xx+2,yy+2,xx+3,yy+2),0)
    else:
     d.ellipse((xx,yy+1,xx+4,yy+6),fill=1,outline=2);d.point((xx+1,yy+2),fill=0)
  r((2,28,w-3,30),1);line((0,31,w-1,31),3)
  if typ=='record':inkrect(0,0,w-1,23,3)
  elif typ in ['locker','gear']:inkrect(0,0,w-1,23,7)
  elif typ in ['retail','pantry']:inkrect(0,8,w-1,23,5)
 elif typ in ['table','cafeteria','draft','counter','class','desk','microscope','workbench','kitchen','checkout']:
  r((0,0,w-1,19),2,3);r((2,1,w-3,15),1);line((2,1,w-3,1),0);line((1,16,w-2,16),0)
  r((1,19,w-2,26),2);line((2,20,w-3,20),0);line((2,25,w-3,25),3)
  for xx in [2,w-5]:r((xx,27,xx+2,31),1)
  if typ in ['table','cafeteria']:
   for x in range(6,w-5,14):
    d.ellipse((x,4,x+7,10),fill=0,outline=3);d.ellipse((x+2,6,x+5,8),fill=2);line((x-2,4,x-2,11),3);line((x+9,4,x+9,10),3)
  elif typ in ['draft','class','desk']:
   for x in range(4,w-8,16):
    r((x,3,x+9,12),0,3);line((x+2,6,x+7,6),2);line((x+2,8,x+6,8),2);line((x+2,10,x+7,10),2);line((x+11,5,x+11,12),3)
   inkrect(0,0,w-1,15,5)
  elif typ=='microscope':
   for x in range(7,w-7,16):
    d.arc((x-3,3,x+6,12),180,360,fill=3,width=2);line((x+1,8,x+1,13),3,2);line((x-4,13,x+6,13),2,2);r((x-5,3,x-2,5),0,3)
   inkrect(0,0,w-1,15,4)
  elif typ=='workbench':
   # Vise at the end, wrench, hammer, drill bits in an orderly tray.
   r((3,3,13,12),2,3);r((4,4,10,8),0,3);line((9,12,9,15),3,2);line((6,13,12,13),0)
   line((19,12,27,4),3,2);d.arc((25,2,31,8),5,260,fill=3,width=2);line((24,4,29,7),0)
   line((35,13,42,5),2,2);r((39,2,47,6),3);line((40,3,46,3),0)
   r((50,3,w-3,14),2,3);line((52,5,w-5,5),0);line((52,8,w-5,8),0);line((52,11,w-5,11),0)
   inkrect(0,0,15,15,7);inkrect(16,0,47,15,5);inkrect(48,0,w-1,15,7)
  elif typ=='kitchen':
   # Sink, worktop, two burners, then warming tray.
   r((3,2,16,13),0,3);r((5,4,14,12),1,2);line((10,3,10,6,13,6),3,1);d.point((9,9),fill=3)
   r((20,3,31,13),0,2);line((22,11,29,4),3,2);d.ellipse((23,5,27,9),fill=1,outline=2)
   r((35,2,49,14),2,3);d.ellipse((37,4,43,11),outline=0);d.ellipse((43,4,48,10),outline=0);d.point((40,7),fill=3)
   r((52,3,w-4,13),0,3);line((54,5,w-5,5),2);line((54,9,w-5,9),2)
   inkrect(0,0,15,15,5);inkrect(16,0,31,15,6);inkrect(32,0,47,15,7);inkrect(48,0,w-1,15,5)
  elif typ=='checkout':
   r((4,3,12,10),0,3);r((5,4,11,7),1);line((6,10,10,10),2);r((w-12,6,w-5,12),0,3);line((w-11,8,w-6,8),1)
   inkrect(0,0,w-1,15,4)
  else:
   line((4,12,w-5,12),0);line((4,4,w-5,4),2)
 elif typ in ['boat','model','map','exhibit','trophy','chart','art','music','engine']:
  r((0,0,w-1,31),2,3);r((1,1,w-2,21),1,0);line((2,2,w-3,2),0);r((1,23,w-2,30),2);line((2,24,w-3,24),0);line((2,29,w-3,29),3)
  if typ in ['boat','model']:
   # Tapered hull in side profile, keel, strakes, ribbed cockpit and mast.
   d.polygon([(3,12),(8,7),(14,6),(w-11,6),(w-3,11),(w-9,19),(10,19)],fill=0,outline=3);line((9,17,w-10,17),2,2);line((8,9,w-10,9),2);line((11,11,w-13,11),3);
   for x in range(13,w-12,8):line((x,11,x,16),2);d.point((x+1,15),fill=0)
   line((w//2,3,w//2,14),3);d.polygon([(w//2+1,3),(w//2+12,10),(w//2+1,10)],fill=0,outline=3);line((w//2-8,3,w//2-2,9),2)
   inkrect(0,0,w-1,23,4)
  elif typ in ['map','chart']:
   d.polygon([(6,4),(12,3),(18,6),(24,3),(w-4,7),(w-8,17),(w//2,15),(12,20),(5,14)],fill=0,outline=2)
   line((8,5,w//2,13,w-9,9,w-7,16),3,1)
   for xx,yy in [(8,5),(w//2,13),(w-7,16)]:d.ellipse((xx-1,yy-1,xx+1,yy+1),fill=3)
   inkrect(0,0,w-1,23,4)
  elif typ in ['trophy','exhibit']:
   for x in range(5,w-8,16):
    r((x+2,3,x+8,10),0,3);d.arc((x-1,4,x+5,12),90,270,fill=3);d.arc((x+5,4,x+11,12),270,90,fill=3);line((x+5,10,x+5,14),2,2);r((x+1,14,x+9,17),2,3)
   inkrect(0,0,w-1,23,5)
  elif typ=='art':
   for x in range(4,w-9,14):
    r((x,4,x+11,17),3);r((x+1,5,x+10,16),0);d.polygon([(x+1,15),(x+4,9),(x+7,13),(x+9,8),(x+10,15)],fill=2);d.point((x+3,7),fill=3)
   inkrect(0,0,w-1,23,6)
  elif typ=='music':
   r((5,6,w-6,17),0,3)
   for x in range(7,w-7,3):line((x,8,x,17),3);r((x+1,8,x+1,12),2)
   inkrect(0,0,w-1,23,7)
  else:
   # Gear drive and a milled pump case with shaft, pressure and bolts.
   for x,y,R in [(17,11,9),(35,12,6)]:
    d.ellipse((x-R,y-R,x+R,y+R),fill=2,outline=3);d.ellipse((x-R+2,y-R+2,x+R-2,y+R-2),fill=1,outline=0);d.ellipse((x-2,y-2,x+2,y+2),fill=3,outline=0)
    for dx,dy in [(R,0),(-R,0),(0,R),(0,-R),(R-3,R-3),(-R+3,-R+3),(-R+3,R-3),(R-3,-R+3)]:r((x+dx-1,y+dy-1,x+dx+1,y+dy+1),3)
   r((43,3,w-4,20),2,3);r((45,5,w-6,17),1,0);d.ellipse((48,6,w-8,15),outline=3);line((53,10,57,8),3);line((46,18,w-7,18),0)
   inkrect(0,0,39,23,7);inkrect(40,0,w-1,23,5)
 elif typ in ['bench','seat','bunk','bed','couch']:
  r((0,0,w-1,31),2,3);r((1,0,w-2,6),1,0);r((2,9,w-3,19),1,3);line((3,10,w-4,10),0)
  if typ in ['bunk','bed']:
   r((4,4,w-5,10),0,3);r((3,12,w-4,25),1,2);line((3,13,w-4,13),0);line((3,24,w-4,24),3)
   for x in range(6,w-5,6):d.point((x,18),fill=2);d.point((x,21),fill=0)
  else:
   for x in range(10,w-8,12):line((x,9,x,19),2)
  r((1,26,w-2,30),1,3);inkrect(0,8,w-1,23,3)
 else: raise ValueError(typ)
 for yy in range(0,h,16):
  for xx in range(0,w,16):
   ink=''.join(str(inks[(yy//8+dy)*(w//8)+xx//8+dx]) for dy in [0,1] for dx in [0,1])
   tile(f'{name}_{xx//16}_{yy//16}',im.crop((xx,yy,xx+16,yy+16)),ink)

for name,typ,width in [
 ('book','bookcase',2),('books_long','bookcase',4),('goods','retail',4),('gear','gear',2),('records','record',4),('locker','locker',2),('pantry','pantry',4),('cubby','cubby',2),
 ('meeting','table',4),('cafeteria','cafeteria',4),('draft','draft',4),('desk','desk',2),('class','class',4),('micro','microscope',4),('work','workbench',4),('kitchen','kitchen',4),('checkout','checkout',2),('bar','counter',4),
 ('boat','boat',4),('model','model',2),('map','map',4),('chart','chart',2),('trophy','trophy',4),('art','art',4),('piano','music',4),('engine','engine',4),('seat','seat',2),('bench','bench',4),('bunk','bunk',2),('couch','couch',2)]:piece(name,typ,width)

# Sharp 5x7 capitals for built-in rear-wall signs. These are functional labels,
# not copied organization marks; every label names an in-world room purpose.
FONT={
'A':['01110','10001','10001','11111','10001','10001','10001'], 'B':['11110','10001','10001','11110','10001','10001','11110'], 'C':['01111','10000','10000','10000','10000','10000','01111'], 'D':['11110','10001','10001','10001','10001','10001','11110'],
'E':['11111','10000','10000','11110','10000','10000','11111'], 'F':['11111','10000','10000','11110','10000','10000','10000'], 'G':['01111','10000','10000','10111','10001','10001','01111'], 'H':['10001','10001','10001','11111','10001','10001','10001'],
'I':['11111','00100','00100','00100','00100','00100','11111'], 'J':['00111','00010','00010','00010','00010','10010','01100'], 'K':['10001','10010','10100','11000','10100','10010','10001'], 'L':['10000','10000','10000','10000','10000','10000','11111'],
'M':['10001','11011','10101','10101','10001','10001','10001'], 'N':['10001','11001','10101','10011','10001','10001','10001'], 'O':['01110','10001','10001','10001','10001','10001','01110'], 'P':['11110','10001','10001','11110','10000','10000','10000'],
'Q':['01110','10001','10001','10001','10101','10010','01101'], 'R':['11110','10001','10001','11110','10100','10010','10001'], 'S':['01111','10000','10000','01110','00001','00001','11110'], 'T':['11111','00100','00100','00100','00100','00100','00100'],
'U':['10001','10001','10001','10001','10001','10001','01110'], 'V':['10001','10001','10001','10001','10001','01010','00100'], 'W':['10001','10001','10001','10101','10101','11011','10001'], 'X':['10001','10001','01010','00100','01010','10001','10001'],
'Y':['10001','10001','01010','00100','00100','00100','00100'], 'Z':['11111','00001','00010','00100','01000','10000','11111'], ' ':['00000']*7}
def plaque(label):
 assert len(label)<=10
 im=Image.new('L',(64,16),3);d=ImageDraw.Draw(im)
 d.rectangle((0,1,63,14),fill=2,outline=3);d.rectangle((1,2,62,13),fill=3,outline=0);d.line((2,3,61,3),fill=2);d.line((2,12,61,12),fill=2)
 x=(64-(len(label)*6-1))//2
 for i,c in enumerate(label):
  for y,r in enumerate(FONT[c]):
   for t,p in enumerate(r):
    if p=='1':d.point((x+i*6+t,y+4),fill=0)
 for i in range(4):tile('sign_'+label.replace(' ','_')+str(i),im.crop((i*16,0,(i+1)*16,16)),'3333')
 return ['qi_sign_'+label.replace(' ','_')+str(i) for i in range(4)]
PROGRAM={'art':'GALLERY','goods':'SUPPLIES','gear':'GEAR','records':'ARCHIVE','map':'FIELD MAP','kitchen':'KITCHEN','chart':'RESEARCH','engine':'WORKSHOP','boat':'SHIP MODEL','book':'READING','books_long':'READING','trophy':'REGATTA','bar':'MESS','desk':'MEETING','checkout':'WELCOME','locker':'LOCKERS','piano':'REHEARSAL'}
# Room-directed plans. The gallery, workshop, retail and lodging have different
# spatial compositions with a new functional wing rather than a stock rectangle.
# Coordinates of fixtures are authored in new wing metatile units; shelves run
# along its north, reading aisles are longitudinal, teaching/assembly transverse.
SPECS={
'MnMinneapolisPatternStudio':('qiTheater','parquet','art','draft','cubby','Pattern library','Weavers keep the','patterns for each','season here.'),
'MnMinneapolisBookbinder':('qiStudy','plank','books_long','work','records','Bindery','The paper presses','join the pages','before stitching.'),
'MnMinneapolisGardenShop':('qiSchool','checker','goods','draft','cubby','Seed library','Samples are kept','dry until planting','time.'),
'MnMinneapolisCourierDesk':('qiWorks','stone','chart','draft','locker','Delivery desk','Couriers mark their','next stops here.','Check the route.'),
'MnMinneapolisSouthMarket':('qiKitchen','checker','goods','cafeteria','checkout','Market counter','Vendors bring food','from neighborhoods','across the city.'),
'MnMinneapolisSupplyCoop':('qiWorks','rubber','goods','work','locker','Supply wing','Trainers can buy','or exchange gear','for their trip.'),
'MnMinneapolisRiverNaturalist':('qiStudy','stone','map','micro','book','Sample room','River specimens','show how the water','changes.'),
'MnStPaulEastWorkshop':('qiWorks','rubber','gear','work','locker','Work benches','Tools are repaired','and shared in the','neighborhood.'),
'MnStPaulWestSeventhBooks':('qiStudy','parquet','books_long','book','desk','Reading nook','Browse old books','and trade local','field notes.'),
'MnStPaulWestSeventhBakery':('qiKitchen','checker','kitchen','cafeteria','pantry','Bakery kitchen','Bakers prepare the','next batch in the','early morning.'),
'MnStPaulLowertownCafe':('qiKitchen','checker','kitchen','cafeteria','pantry','Cafe seating','Patrons stop here','on the way to the','riverfront.'),
'MnStCloudRiverCafe':('qiKitchen','checker','kitchen','cafeteria','pantry','River cafe','The river view','makes a fine place','to eat.'),
'MnStCloudStoneworks':('qiWorks','rubber','engine','work','gear','Stone workshop','Blocks of granite','are cut and tested','at this bench.'),
'MnMankatoPrairieLab':('qiSchool','stone','chart','micro','book','Prairie specimens','Here the students','compare prairie','plants and seeds.'),
'MnMankatoPress':('qiWorks','rubber','records','work','desk','Printing press','Proofs are printed','before the next','edition goes out.'),
'MnMankatoBakery':('qiKitchen','checker','kitchen','cafeteria','pantry','Bread station','The bakers rise','before the sun to','make fresh bread.'),
'MnBrainerdTrailCafe':('qiKitchen','checker','kitchen','cafeteria','pantry','Trail cafe','Early campers can','stop here before','the long trail.'),
'MnBrainerdOutfitter':('qiHarbor','stone','goods','gear','checkout','Outfitting gear','Spare paddles and','camp equipment','wait for hikers.'),
'MnGrandRapidsMillwrightHall':('qiWorks','rubber','engine','work','locker','Millwright bench','The mill workers','learn to repair','the old machinery.'),
'MnGrandRapidsRiverLibrary':('qiStudy','parquet','books_long','book','desk','River reading','These journals','record changing','river levels.'),
'MnInternationalFallsBorderCafe':('qiKitchen','checker','kitchen','cafeteria','pantry','Border cafe','Travelers warm up','here before they','head for the falls'),
'MnInternationalFallsWeatherStation':('qiSchool','stone','chart','micro','desk','Weather station','The gauges record','winds, snow and','river conditions.'),
'MnRochesterFossilLab':('qiSchool','stone','chart','micro','desk','Fossil sorting','Fossil pieces are','cleaned carefully','before cataloging.'),
'MnDuluthHarborWorkshop':('qiWorks','rubber','engine','work','locker','Repair bench','Bollards and tools','take a beating','out on the docks.'),
'MnDuluthBoatBuilder':('qiWorks','plank','boat','work','gear','Hull workshop','The boat builder','checks every joint','for leaks.'),
'MnDuluthOreWarehouse2F':('qiWorks','rubber','gear','work','locker','Ore shipment','The next load is','measured here','before departure.'),
'MnDuluthBoatClub1F':('qiHarbor','stone','boat','gear','chart','Slip launches','Club members keep','paddles and charts','on these racks.'),
'MnDuluthBoatClub2F':('qiHarbor','plank','trophy','draft','model','Club regatta','These model boats','show winning hull','designs.'),
'MnDuluthSailorClub1F':('qiHarbor','parquet','bar','cafeteria','couch','Mess table','Port sailors share','their stories','over a hot meal.'),
'MnDuluthSailorClub2F':('qiHarbor','stone','map','draft','trophy','Signal charts','Flags and lights','guide boats into','the harbor.'),
'MnDuluthUnionHall1F':('qiCivic','stone','desk','bench','records','Meeting desk','Members meet here','to settle the next','harbor shift.'),
'MnDuluthUnionHall2F':('qiStudy','parquet','records','meeting','book','Work records','Old logbooks keep','the names of every','dock crew.'),
'MnDuluthReadingHall1F':('qiStudy','parquet','books_long','book','desk','Lending shelves','Lake charts and','field guides may','be read here.'),
'MnDuluthReadingHall2F':('qiStudy','plank','records','meeting','book','Study room','The club studies','rare field records','upstairs.'),
'MnDuluthHillsideHostel1F':('qiLodge','plank','checkout','couch','desk','Front desk','Travelers check in','before taking the','upper bunks.'),
'MnDuluthHillsideHostel2F':('qiLodge','plank','locker','bunk','bunk','Rest wing','Fresh bedding and','lockers wait for','tired travelers.'),
'MnDuluthLookoutLodge2F':('qiLodge','parquet','map','couch','desk','Lookout lounge','Watch the ships','from here when','the fog lifts.'),
'MnDuluthCommunityKitchen':('qiKitchen','checker','kitchen','cafeteria','pantry','Shared kitchen','Volunteers prepare','meals for the','harbor workers.'),
'MnDuluthHistoryHouse':('qiCivic','stone','boat','trophy','model','Harbor history','The oldest ships','worked through','the winter storms.'),
'MnDuluthMaritimeCoop1F':('qiHarbor','stone','goods','gear','checkout','Gear counter','Members exchange','spare tackle and','boat equipment.'),
'MnDuluthMaritimeCoop2F':('qiWorks','rubber','locker','work','gear','Repair supplies','Pack crates here','for the morning','freight boats.'),
'MnDuluthWeatherStudy1F':('qiSchool','stone','chart','micro','desk','Weather records','The weather crew','compares readings','from lake buoys.'),
'MnDuluthWeatherStudy2F':('qiWorks','rubber','engine','draft','locker','Instrument bench','Technicians check','the wind gauges','before deployment.'),
'MnMinneapolisCommunityKitchen':('qiKitchen','checker','kitchen','cafeteria','pantry','Community meals','This kitchen makes','food for the whole','neighborhood.'),
'MnMinneapolisArtsStudio':('qiTheater','parquet','art','draft','cubby','Open studio','Artists set out','their new works','for the weekend.'),
'MnMinneapolisMusicRoom':('qiTheater','plank','piano','bench','records','Practice room','Players rehearse','for the lakeside','concerts.'),
'MnMinneapolisFieldClub':('qiStudy','stone','map','class','gear','Field school','Members plan hikes','and compare notes','on wild Pokemon.'),
'MnMinneapolisToolWorkshop':('qiWorks','rubber','gear','work','locker','Repair workshop','Borrow a bench','and repair your','trail gear.'),
'MnMinneapolisRiverInn':('qiLodge','parquet','checkout','couch','desk','Guest lounge','Travelers can sit','down and wait for','a room upstairs.'),
'MnMinneapolisPrintShop':('qiWorks','rubber','records','work','desk','Print workshop','Proof sheets dry','before they are','bound and cut.'),
'MnMankatoCampusHall':('qiSchool','stone','chart','class','book','Geology classroom','Students compare','river deposits','in the field.'),
'MnStCloudCampusLibrary':('qiStudy','parquet','books_long','book','desk','Reading annex','The study wing','keeps its own','regional archive.'),
'MnStPaulCommunityHall':('qiCivic','stone','desk','bench','records','Public meeting','Neighbors meet','to plan seasonal','celebrations.'),
'MnStPaulWestsideCommunity':('qiCivic','parquet','trophy','meeting','book','Activity hall','The neighborhood','hosts classes and','clubs here.'),
'MnStPaulSummitExhibitionClub':('qiTheater','stone','art','trophy','model','Exhibition wing','The club displays','local artists and','model builders.'),
'MnStPaulLowertownCrafts':('qiTheater','plank','art','work','cubby','Craft workshop','Visitors learn to','make useful things','by hand.'),
'MnStPaulSouthLandingInn':('qiLodge','parquet','checkout','couch','desk','Inn lounge','Guests rest here','before the next','river crossing.'),
}
# Native project-authored furniture is reused where it supplies more readable
# detail than a new pixel drawing. The large new centerpiece art remains
# specific to the room program, and the collision footprint is authored here.
NATIVE={
 'chart':('duluthPort',[['dlChartA','dlChartB'],['dlChartC','dlChartD']]),
 'gear':('capitalOak',[['capitalCoatsL','capitalCoatsR'],['capitalKitsL','capitalKitsR']]),
 'cubby':('capitalOak',[['capitalTextilesL','capitalTextilesR'],['capitalBoxesL','capitalBoxesR']]),
 'book':('capitolWalnut',[['deskVolumes','deskBoxes'],['deskVolumes','deskBoxes']]),
 'records':('capitalOak',[['capitalFilesL','capitalFilesR','capitalTitlesL','capitalTitlesR'],['capitalManuscriptsL','capitalManuscriptsR','capitalBinders','capitalDrawer']]),
 'pantry':('capitalOak',[['capitalJarsL','capitalJarsR','capitalSoupL','capitalSoupR'],['capitalDrawersL','capitalDrawersR','capitalDishesL','capitalDishesR']]),
  'micro':('medPulse',[['medTesterA','medTesterB','medTesterC','medTesterD'],['medTesterE','medTesterF','medTesterG','medTesterH']]),
}
VISITORS={
'MnDuluthBoatClub1F':('SPRITE_SAILOR',['I keep the gear','dry between trips.']),
'MnDuluthBoatClub2F':('SPRITE_LASS',['I make tiny boats.','They really float!']),
'MnDuluthSailorClub1F':('SPRITE_POKEFAN_M',['The stew is hot.','Come sit with us.']),
'MnDuluthUnionHall1F':('SPRITE_GENTLEMAN',['My crew is meeting','after work today.']),
'MnDuluthReadingHall1F':('SPRITE_LASS',['Those lake guides' ,'are my favorites.']),
'MnDuluthReadingHall2F':('SPRITE_SUPER_NERD',['I found a very old','route notebook.']),
'MnDuluthHillsideHostel1F':('SPRITE_CLERK',['We save the quiet','rooms for hikers.']),
'MnDuluthHillsideHostel2F':('SPRITE_YOUNGSTER',['I got a top bunk!','What a view!']),
'MnDuluthCommunityKitchen':('SPRITE_POKEFAN_F',['I bring soup here','on cold days.']),
'MnDuluthMaritimeCoop1F':('SPRITE_FISHER',['I traded my old','rod for a paddle.']),
'MnDuluthMaritimeCoop2F':('SPRITE_SUPER_NERD',['This gear needs','a new spare bolt.']),
'MnDuluthWeatherStudy1F':('SPRITE_SCIENTIST',['Our lake monitor','needs new cells.']),
'MnDuluthWeatherStudy2F':('SPRITE_SAILOR',['That wind gauge','reads a gale.']),
'MnDuluthBoatBuilder':('SPRITE_GENTLEMAN',['A strong hull is','worth its weight.']),
'MnMinneapolisMusicRoom':('SPRITE_BEAUTY',['Our next concert','is by the river.']),
'MnMinneapolisFieldClub':('SPRITE_YOUNGSTER',['I marked the path','I want to hike.']),
'MnMankatoPrairieLab':('SPRITE_SCIENTIST',['These seeds grow','well in dry soil.']),
'MnMankatoCampusHall':('SPRITE_TEACHER',['Class will visit','the river soon.']),
'MnStCloudCampusLibrary':('SPRITE_LASS',['The quiet corner','has nice light.']),
'MnStPaulCommunityHall':('SPRITE_POKEFAN_F',['We leave space for','everyone to join.']),
'MnStPaulSummitExhibitionClub':('SPRITE_BEAUTY',['That painting is','a river at sunset.']),
'MnStPaulSouthLandingInn':('SPRITE_GENTLEMAN',['My boat leaves','in the morning.']),
}
WIDE={'books_long','goods','records','pantry','meeting','cafeteria','draft','class','micro','work','kitchen','bar','boat','map','trophy','art','piano','engine','bench'}
# Preserve good recent interiors rather than padding room count. The direction
# and depth of each addition follow its own use and existing entrance topology.
# Format: horizontal/vertical, metatiles added, room-specific furniture layout.
# A horizontal layout's x positions are relative to the former east wall;
# vertical layout y positions are relative to the former south wall.
LAYOUT={
 'MnDuluthBoatClub1F':('east',5,[(0,1,'boat'),(3,1,'chart'),(1,3,'gear'),(3,3,'gear')]),
 'MnDuluthBoatClub2F':('south',4,[(1,0,'trophy'),(5,0,'model'),(3,2,'draft')]),
 'MnDuluthSailorClub1F':('east',5,[(0,1,'bar'),(3,1,'couch'),(1,3,'cafeteria'),(3,3,'seat')]),
 'MnDuluthSailorClub2F':('south',4,[(1,0,'map'),(5,0,'chart'),(3,2,'draft')]),
 'MnDuluthUnionHall1F':('east',5,[(0,1,'desk'),(2,1,'records'),(1,3,'meeting'),(3,3,'couch')]),
 'MnDuluthUnionHall2F':('south',4,[(1,0,'records'),(5,0,'book'),(3,2,'meeting')]),
 'MnDuluthReadingHall1F':('east',5,[(0,1,'books_long'),(3,1,'desk'),(0,3,'book'),(2,3,'book'),(3,3,'book')]),
 'MnDuluthReadingHall2F':('south',4,[(1,0,'records'),(5,0,'book'),(3,2,'draft'),(1,2,'couch')]),
 'MnDuluthHillsideHostel1F':('east',4,[(0,1,'checkout'),(2,1,'couch'),(1,3,'desk'),(2,3,'couch')]),
 'MnDuluthHillsideHostel2F':('south',4,[(1,0,'bunk'),(3,0,'bunk'),(5,0,'locker'),(1,2,'bunk'),(5,2,'bunk')]),
 'MnDuluthLookoutLodge2F':('south',4,[(1,0,'map'),(5,0,'desk'),(2,2,'couch'),(4,2,'couch')]),
 'MnDuluthCommunityKitchen':('east',5,[(0,1,'kitchen'),(2,1,'pantry'),(0,3,'cafeteria'),(2,3,'cafeteria')]),
 'MnDuluthHistoryHouse':('east',4,[(0,1,'boat'),(2,1,'model'),(1,2,'trophy')]),
 'MnDuluthMaritimeCoop1F':('east',4,[(0,1,'goods'),(2,1,'checkout'),(1,3,'gear'),(2,3,'gear')]),
 'MnDuluthMaritimeCoop2F':('south',4,[(1,0,'locker'),(3,0,'work'),(5,2,'gear'),(1,2,'gear')]),
 'MnDuluthWeatherStudy1F':('east',4,[(0,1,'chart'),(1,1,'micro'),(1,3,'draft')]),
 'MnDuluthWeatherStudy2F':('south',4,[(1,0,'engine'),(5,0,'locker'),(3,2,'work')]),
 'MnDuluthBoatBuilder':('east',5,[(0,1,'boat'),(2,1,'gear'),(1,3,'work')]),
 'MnDuluthOreWarehouse2F':('south',4,[(1,0,'gear'),(3,0,'work'),(5,2,'locker'),(1,2,'gear')]),
 'MnMinneapolisPatternStudio':('east',4,[(0,1,'loom'),(2,1,'cubby'),(1,3,'draft')]),
 'MnMinneapolisArtsStudio':('east',4,[(0,1,'art'),(2,1,'cubby'),(1,3,'draft')]),
 'MnMinneapolisMusicRoom':('east',4,[(0,1,'piano'),(2,1,'records'),(0,3,'bench'),(1,5,'couch')]),
 'MnMinneapolisFieldClub':('east',4,[(0,1,'map'),(2,1,'gear'),(1,2,'class')]),
 'MnMinneapolisToolWorkshop':('east',4,[(0,1,'work'),(2,1,'gear'),(1,3,'locker')]),
 'MnMinneapolisRiverInn':('east',3,[(0,1,'couch'),(1,1,'desk'),(0,3,'couch'),(1,3,'seat')]),
 'MnMinneapolisCommunityKitchen':('east',4,[(0,1,'kitchen'),(2,1,'pantry_small'),(1,3,'cafeteria')]),
 'MnMankatoPrairieLab':('east',4,[(0,1,'micro'),(2,1,'chart'),(1,3,'draft')]),
 'MnMankatoCampusHall':('east',4,[(0,1,'chart'),(1,1,'book'),(1,3,'class'),(0,3,'seat')]),
 'MnMankatoPress':('east',4,[(0,1,'records'),(2,1,'desk'),(1,3,'work')]),
 'MnMankatoBakery':('east',4,[(0,1,'kitchen'),(2,1,'pantry'),(1,3,'cafeteria')]),
 'MnStPaulCommunityHall':('east',4,[(0,1,'desk'),(1,1,'records'),(1,3,'meeting'),(0,3,'seat')]),
 'MnStPaulWestsideCommunity':('east',4,[(0,1,'book'),(1,1,'trophy'),(1,3,'meeting')]),
 'MnStPaulSummitExhibitionClub':('east',4,[(0,1,'art'),(2,1,'model'),(1,3,'trophy')]),
 'MnStPaulEastWorkshop':('east',4,[(0,1,'gear'),(1,1,'locker'),(1,3,'work')]),
 'MnStPaulSouthLandingInn':('east',4,[(0,1,'checkout'),(2,1,'desk'),(1,3,'couch'),(2,3,'couch')]),
 'MnStCloudCampusLibrary':('east',4,[(0,1,'books_long'),(2,1,'desk'),(1,2,'book')]),
 'MnRochesterFossilLab':('east',4,[(0,1,'fossil'),(1,1,'micro'),(2,2,'chart')]),
}
# Original Northstar-native bed artwork and a proper geological work display.
NATIVE['bunk']=('shorePilot',[['mplsHeadboardLeft','mplsHeadboardRight'],['mplsQuiltLeft','mplsQuiltRight']])
NATIVE['loom']=('lakeQuilt',[['shoreLoomA','shoreLoomB','shoreLoomC','shoreLoomD'],['shoreLoomE','shoreLoomF','shoreLoomG','shoreLoomH']])
NATIVE['pantry_small']=('capitalOak',[['capitalJarsL','capitalJarsR'],['capitalDrawersL','capitalDrawersR']])
WIDE.add('loom')
NATIVE['fossil']=('shoreSlate',[['workFossilA','workFossilB'],['workFossilC','workFossilD']])
# The old renderer supplies all original architectural trim and floor details
# through copy addresses. The fallback art is only for raw stock cells which
# have no authored native Cell. It follows the room materials instead of using
# the same office frame for every extension.

def build(geometry, old_world=None):
 plans=[]
 for mid,(axis,extra,fixtures) in LAYOUT.items():
  p=geometry[mid];ow,oh=p['width'],p['height'];old=p['blocks'];bank=p['bank'];pal,kind,_,_,_,title,*words=SPECS[mid]
  assert not p['scriptBlocks'] and not p['connections'],mid
  coll=p['collision'];wall=next(int(k,16) for k,v in coll.items() if v==['WALL']*4);floor=next(int(k,16) for k,v in coll.items() if v==['FLOOR']*4)
  def oldc(x,y):return coll[f'{old[y//2*ow+x//2]:02x}'][y%2*2+x%2]
  fixed={(a['x'],a['y']) for a in p['objects']+p['warps']+p['bg']+p['coords']}
  if axis=='south' and any(a['y']>=oh*2-2 for a in p['warps']):raise ValueError((mid,'south would enclose an existing exit'))
  east=axis.startswith('east');drop=axis=='east_drop'
  nw,nh=(ow+extra,oh+(2 if drop else 0)) if east else (ow,oh+extra);cols=nw*2;rows=nh*2
  blocks=[wall]*(nw*nh);draw=[None]*(cols*rows)
  def block(x,y,b):blocks[y*nw+x]=b
  for y in range(oh):blocks[y*nw:y*nw+ow]=old[y*ow:(y+1)*ow]
  # Infer actual repeated bare floors from old 16px game art. This makes the
  # width expansion an architectural continuation, including woven floors and
  # handmade timber, instead of repainting over artistic decor.
  image=None
  if old_world:
   old_image=next(Path(old_world).glob('room-'+mid.lower()+'-day-*.png'),None)
   if old_image:image=Image.open(old_image).convert('RGBA')
  fs=[]
  for parity in [0,1]:
   candidates=[(x,y) for y in range(2,oh*2-1) for x in range(1,ow*2-1) if oldc(x,y)=='FLOOR' and (x,y) not in fixed and (x+y)%2==parity]
   assert candidates,mid
   if image:
    masks={}
    for x,y in candidates:masks.setdefault(image.crop((x*16,y*16,x*16+16,y*16+16)).tobytes(),[]).append((x,y))
    fs.append(max(masks.values(),key=len)[0])
   else:fs.append(candidates[len(candidates)//2])
  # Compact cutaways have no universal side-wall palette. Use their actual
  # native floor pixel pattern, tapering into a thin dark wood/stone trim.
  # Quantize each 8px quadrant to native four-colour art; no foreign RGBA.
  edge=None
  if image and not mid.startswith('MnDuluth'):
   name='qiEdge'+mid
   base=image.crop((fs[0][0]*16,fs[0][1]*16,fs[0][0]*16+16,fs[0][1]*16+16)).convert('RGB')
   colors0=base.getcolors(256);main=max(colors0,key=lambda p:p[0])[1]
   shade=tuple(max(0,int(v*.60)) for v in main)
   deep=tuple(max(0,int(v*.34)) for v in main)
   bg=image.getpixel((image.width-1,image.height-1))[:3]
   if sum(bg)>160:bg=(32,30,42)
   for yy in range(16):
    for xx in range(8,16):
     if xx<=9:base.putpixel((xx,yy),shade if xx==9 else main)
     elif xx==10:base.putpixel((xx,yy),tuple(min(255,int(v*1.10)) for v in main))
     elif xx<13:base.putpixel((xx,yy),shade)
     elif xx==13:base.putpixel((xx,yy),deep)
     else:base.putpixel((xx,yy),bg)
   # RGB555 groups: each quadrant gets a distinct 4-colour palette, then the
   # remainder of the standard eight palettes repeats the matching backdrop.
   out=Image.new('L',(16,16),0);pals=[]
   for q in range(4):
    qx,qy=q%2*8,q//2*8;crop=base.crop((qx,qy,qx+8,qy+8))
    qimg=crop.quantize(colors=4,method=Image.Quantize.MEDIANCUT)
    qpal=qimg.getpalette()[:12];qpal.extend([0]*(12-len(qpal)));pals.append([round(i*31/255) for i in qpal])
    out.paste(Image.frombytes('L',(8,8),qimg.tobytes()),(qx,qy))
   bgrgb=[round(v*31/255) for v in bg];pals.extend([bgrgb*4]*4)
   PALETTES[name]=pals
   tile('edge_'+mid,out,'0123');blank=Image.new('L',(16,16),0);tile('edge_blank_'+mid,blank,'4444')
   edge=('qi_edge_'+mid+'|'+name,'qi_edge_blank_'+mid+'|'+name)
  def paint(x,y,tile):draw[y*cols+x]=tile if '|' in tile else tile+'|'+pal
  def copy(x,y,ox,oy,fallback):paint(x,y,f'@{ox},{oy}|{fallback}|{pal}')
  def ground(x,y):
   # Labs, workshops and kitchen stations use a functional material only in
   # their own work zone. Adjacent dining/lounge space keeps the original
   # warm floor. Other rooms carry the old floor pattern seamlessly.
   if pal in ('qiWorks','qiKitchen','qiSchool') and ((x>=ow*2) if east else (y>=oh*2)):
    # The transition itself continues the old floor; work cells deeper inside
    # get washable ceramic or workshop tile. No old rug/art is overwritten.
    if (east and x>=ow*2+2) or (axis=='south' and y>=oh*2+2):
     paint(x,y,'qi_'+kind+str((x+y*2)%4));return
   ox,oy=fs[(x+y)%2];copy(x,y,ox,oy,'qi_'+kind+str((x+y*2)%4))
  def safe_old_block(bx,by):
   return all((oldc(2*bx+dx,2*by+dy)=='FLOOR' or (oldc(2*bx+dx,2*by+dy)=='WALL' and (2*bx+dx,2*by+dy) not in fixed)) for dx,dy in [(0,0),(1,0),(0,1),(1,1)])
  # Recognize the cutaway's original southern trim, distinguishing the full
  # framed public halls from compact open-edge interior sheets.
  solid_bottom=sum(oldc(x,oh*2-1)=='WALL' for x in range(ow*2))>=ow
  bottom_candidates=[x for x in range(2,ow*2-2) if all(oldc(x,y)=='WALL' and (x,y) not in fixed for y in [oh*2-2,oh*2-1])]
  if not bottom_candidates:bottom_candidates=[0]
  bsample=bottom_candidates[0]
  # Complete old exterior wall columns/rows become floor wherever safe to
  # remove. The outer trim is redrawn at the true new perimeter, so no black
  # floating divider or mismatched double frame remains in the center.
  opens=[]
  if east:
   for by in range(1,oh-(1 if solid_bottom else 0)):
    bx=ow-1
    if not safe_old_block(bx,by):continue
    block(bx,by,floor);opens.append((bx,by))
    for dx in range(2):
     for dy in range(2):ground(bx*2+dx,by*2+dy)
   # Restore the old corner trim at the expanded seam; copy from the genuine
   # interior span rather than the end cap. Copy only unchanged solid cells.
   for yy in (0,1):
    for xx in (ow*2-2,ow*2-1):
     if oldc(xx,yy)=='WALL' and (xx,yy) not in fixed:
      copy(xx,yy,2+(xx%2),yy,'qi_top' if yy else 'qi_shadow')
   if solid_bottom:
    for yy in (oh*2-2,oh*2-1):
     for xx in (ow*2-2,ow*2-1):
      if oldc(xx,yy)=='WALL' and (xx,yy) not in fixed:
       copy(xx,yy,bsample+(xx%2),yy,'qi_front' if yy%2==0 else 'qi_shadow')
   if drop:
    for y in range(oh*2,nh*2):
     for x in range(ow*2):paint(x,y,'qi_shadow')
   for by in range(nh):
    for bx in range(ow,nw):
     interior=by>0 and (by<nh-1 or not (solid_bottom or drop)) and bx<nw-1
     block(bx,by,floor if interior else wall)
     for dy in range(2):
      for dx in range(2):
       x,y=2*bx+dx,2*by+dy
       if interior:ground(x,y)
       elif bx==nw-1:
        # Retain the established Duluth timber cutaway, but do not transplant
        # compact rooms' side shelves, lamps or empty floor as fake wall art.
        if mid.startswith('MnDuluth'):
         copy(x,y,ow*2-2+dx,min(y,oh*2-3) if drop and y>=oh*2 else y,'qi_right' if dx==0 else 'qi_shadow')
        else:
         if by==nh-1 and solid_bottom:copy(x,y,ow*2-2+dx,y,'qi_shadow')
         elif by==0 and dx==0:copy(x,y,2+(x%2),y,'qi_top')
         else:paint(x,y,edge[dx] if edge else ('qi_right' if dx==0 else 'qi_shadow'))
       elif by==0:
        # Extend the original cornice/panorama architecture in the same y
        # rows. For a fully detailed compact wall use the native upper band.
        ox=2+((x-ow*2)%max(2,ow*2-4));copy(x,y,ox,y,'qi_top' if y else 'qi_shadow')
       elif by==nh-1:copy(x,y,bsample+((x-ow*2)%2 if bsample+1<ow*2 else 0),oh*2-2+dy,'qi_front' if dy==0 else 'qi_shadow')
   # A single custom Keelwing sign identifies the fictional rowing society;
   # other rooms use visible working furniture, not cloned generic banners.
   if 'BoatClub' in mid:
    for i,t in enumerate(plaque('KEELWING')):paint(ow*2+i,1,t)
  else:
   # Upper floors have only original north stairs. Extending south makes
   # private hostel rooms, archives and work stations distinct layouts while
   # leaving every stair landing and old coordinate untouched.
   for bx in range(1,ow-1):
    by=oh-1
    if not safe_old_block(bx,by):continue
    block(bx,by,floor);opens.append((bx,by))
    for dx in range(2):
     for dy in range(2):ground(bx*2+dx,by*2+dy)
   # Continue vertical wall trim through the old foot instead of retaining
   # horizontal corner moulding halfway down the newly opened room.
   for yy in (oh*2-2,oh*2-1):
    for xx in (0,1,ow*2-2,ow*2-1):
     if oldc(xx,yy)=='WALL' and (xx,yy) not in fixed:
      copy(xx,yy,xx,2+(yy%2),'qi_left' if xx<2 else 'qi_right')
   for by in range(oh,nh):
    for bx in range(nw):
     interior=0<bx<nw-1 and by<nh-1
     block(bx,by,floor if interior else wall)
     for dy in range(2):
      for dx in range(2):
       x,y=2*bx+dx,2*by+dy
       if interior:ground(x,y)
       elif by==nh-1:copy(x,y, x,oh*2-2+dy,'qi_front')
       else:copy(x,y,x, min(oh*2-3,2+dy),'qi_left' if bx==0 else 'qi_right')
  assert opens,(mid,'no safe opening')
  def native_collision(x,y):return coll[f'{blocks[y//2*nw+x//2]:02x}'][y%2*2+x%2]
  def neighbor(t):a,b=t;return [(a+1,b),(a-1,b),(a,b+1),(a,b-1)]
  def extension(x,y):return x>=ow*2 or y>=oh*2
  def connected(occupied=()):
   inside={(x,y) for x in range(cols) for y in range(rows) if native_collision(x,y)=='FLOOR'}-set(occupied)
   seed={t for bx,by in opens for t in [(bx*2,by*2),(bx*2+1,by*2),(bx*2,by*2+1),(bx*2+1,by*2+1)] if t in inside}
   seen=set(seed);queue=list(seed)
   while queue:
    for a in neighbor(queue.pop()):
     if a in inside and a not in seen:seen.add(a);queue.append(a)
   # Need a walkable approach in the previous room, not just an isolated
   # collection of new cells connected among themselves.
   return any(not extension(x,y) and x<ow*2-2 and y<oh*2-2 for x,y in seen) and all(t in seen for t in inside if extension(*t))
  assert connected(),(mid,'isolated wing')
  used=set();placed=[]
  def furnish(bx,by,which):
   span=2 if which in WIDE else 1
   if not (0<=bx and bx+span<=nw and 0<by<nh-1):return False
   if east and bx<ow or axis=='south' and by<oh:return False
   if any(blocks[by*nw+x]!=floor for x in range(bx,bx+span)):return False
   if any((x,by) in used or (x,by-1) in used or (x,by+1) in used for x in range(bx,bx+span)):return False
   # Every exhibit/reception fixture has at least one accessible south tile;
   # no art of a solid counter is layered across a walkable avatar position.
   if not any(native_collision(x,by*2+2)=='FLOOR' for x in range(bx*2,(bx+span)*2)):return False
   for n in range(span):block(bx+n,by,wall)
   if not connected():
    for n in range(span):block(bx+n,by,floor)
    return False
   for n in range(span):used.add((bx+n,by))
   for dx in range(span*2):
    for dy in range(2):
     if which in NATIVE:
      native_pal,arr=NATIVE[which];paint(bx*2+dx,by*2+dy,arr[dy][dx]+'|'+native_pal)
     else:paint(bx*2+dx,by*2+dy,f'qi_{which}_{dx}_{dy}')
   placed.append((bx,by,which,span));return True
  # The arrangement is hand-authored per room. If a compact footprint cannot
  # hold one secondary fixture at its designed coordinate, adapt to the closest
  # valid new spot, never move an existing actor or counterfeit collision.
  for n,(rx,ry,which) in enumerate(fixtures):
   bx,by=(ow+rx,ry) if east else (rx,oh+ry)
   if furnish(bx,by,which):continue
   candidates=[(x,y) for x in range(nw) for y in range(1,nh-1) if (east and x>=ow or axis=='south' and y>=oh)]
   for x,y in sorted(candidates,key=lambda q:(abs(q[0]-bx)+abs(q[1]-by),q[1],q[0])):
    if furnish(x,y,which):break
   else:
    if n==0:raise ValueError((mid,'cannot place primary program fixture',which))
  assert len(placed)>=2,(mid,placed)
  # The program's first exhibit is read from the front. A distinctive central
  # acoustic rug or table nook belongs to lounge/gallery/reading programs, but
  # not every room. Paint only floor, and leave the old rug itself intact.
  if any(k in mid for k in ['ReadingHall2','LookoutLodge','CommunityHall','SummitExhibition','RiverInn','ArtsStudio','MusicRoom']):
   spots=[(x,y) for y in range(2,rows-3) for x in range(1,cols-3) if all(extension(x+dx,y+dy) and native_collision(x+dx,y+dy)=='FLOOR' for dx in range(3) for dy in range(2))]
   if spots:
    x,y=spots[len(spots)//2]
    for dy in range(2):
     for dx in range(3):
      rugpart=('nw' if dx==0 and dy==0 else 'ne' if dx==2 and dy==0 else 'sw' if dx==0 and dy==1 else 'se' if dx==2 and dy==1 else 'north' if dy==0 else 'south')
      paint(x+dx,y+dy,'qi_runner_'+rugpart)
  first=placed[0];fx,fy=first[0]*2,first[1]*2+1
  # Select a front cell with an unobstructed tile south of it.
  fx=next(x for x in range(fx,fx+first[3]*2) if native_collision(x,fy+1)=='FLOOR')
  note=dict(at=[fx,fy],lines=[[title],words[:2],words[2:]])
  visitor=None
  if mid in VISITORS:
   sprite,lines=VISITORS[mid];anchor=placed[1];ax,ay=anchor[0]*2,anchor[1]*2+2
   options=[(x,y) for y in range(2,rows-1) for x in range(1,cols-1) if extension(x,y) and native_collision(x,y)=='FLOOR' and (x,y)!=(fx,fy+1) and sum(0<=a<cols and 0<=b<rows and native_collision(a,b)=='FLOOR' for a,b in neighbor((x,y)))>=2]
   for at in sorted(options,key=lambda t:(abs(t[0]-ax)+abs(t[1]-ay),t[0],t[1])):
    if connected([at]):visitor=dict(at=at,sprite=sprite,lines=[lines]);break
   assert visitor,(mid,'visitor has no safe spot')
  plans.append(dict(id=mid,bank=bank,old_width=ow,old_height=oh,width=nw,height=nh,old=old,blocks=blocks,draw=draw,notes=[note],visitor=visitor))
  print(mid,axis,(ow,oh),'->',(nw,nh),'seam blocks',len(opens),'physical furniture',placed)
 return plans

if __name__=='__main__':
 geometry=json.loads(Path(sys.argv[1]).read_text())
 plans=build(geometry,sys.argv[2] if len(sys.argv)>2 else None)
 for p in plans:
  g=geometry[p['id']];ow,oh,nw,nh=p['old_width'],p['old_height'],p['width'],p['height'];cb=g['collision'];coll=lambda x,y,blocks,w:cb[f'{blocks[y//2*w+x//2]:02x}'][y%2*2+x%2]
  assert len(p['draw'])==nw*nh*4
  for y in range(nh*2):
   for x in range(nw*2):
    if x>=ow*2 or y>=oh*2:assert p['draw'][y*nw*2+x] is not None,(p['id'],x,y)
    else:
     a=coll(x,y,p['old'],ow);b=coll(x,y,p['blocks'],nw)
     assert a==b or (a=='WALL' and b=='FLOOR' and (x//2==ow-1 or y//2==oh-1))
  for note in p['notes']:
   x,y=note['at'];assert coll(x,y,p['blocks'],nw)=='WALL' and coll(x,y+1,p['blocks'],nw)=='FLOOR'
   assert all(0<len(a)<=18 for lines in note['lines'] for a in lines),(p['id'],note)
 (ROOT/'plans.json').write_text('[\n'+',\n'.join(json.dumps(p,separators=(',',':')) for p in plans)+'\n]\n')
 (ROOT/'art.json').write_text(json.dumps(dict(palettes=PALETTES,tiles=TILES,rooms={}),indent=1)+'\n')
 print('Authored plans:',len(plans),'original art cells:',len(TILES))
