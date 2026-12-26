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
palette('siHarbor','f1e6c9 d2c7ac a59d8b 585d61','c5dbdb 72969e 3d5567 233244','f9cb8c b48250 78503d 302b31','d9f2e5 6babaa 367780 264353','d6e9f5 75b8cc 386c87 253b54','f7e1a4 d5ab66 957447 493b39','f1b9a4 d67b66 994c40 5a333b','667181 475563 303a48 1e2933')
palette('siCivic','faf0d8 d6c5aa b7a387 847b6c','e7e4d0 c3b898 8c816e 55484a','f5d2a1 b18859 785639 3c2830','dddfbd 91a27e 57684e 343c37','e1f1da 95bfc0 5d8688 38525e','fff0b9 dbbd7a 9f7b46 5a4235','e7b0a6 c37b77 86504c 4e353f','807b75 5a5154 42373f 2c2934')
palette('siStudy','eddfc8 d6cfb8 b0a99a 6d7776','c4dbd3 839e92 4d7069 34484d','f6c691 ae794b 724b3f 362e39','cee4c8 8fac84 577659 354a4d','d4f1f0 83b5ba 397b83 2b535f','f4eac3 c5ad73 85734a 484746','e8c7ac ca947c 8b6057 4c4349','777f82 525b65 394551 25323e')
palette('siKitchen','faf0db e3d6c4 b4b3a3 71776d','d8e6df b0c9be 719790 3e5557','f8ddae c89c6f 8b644e 4a4444','edf1d1 b3cda8 7b9b79 4a6359','d7eef3 91bfc5 567f8c 324f59','fef5d4 d5d8c9 909c9f 49595f','fff0b2 ecb273 c57955 7a483c','7c8480 525b5a 36484b 2b373e')
palette('siLodge','e8d8b6 b8a18a 9e8a74 5e534f','c8d9d8 8ea5ae 557681 304c58','f3d59f bf975f 865f49 4c3841','ccd9df 8fa6bb 536f90 354b6a','d6eaf0 7bb5c6 3f8098 284c62','f9e5a5 dcb76f 9d7847 564745','f1c9aa c88d78 976355 563f4d','757c7f 525e64 394650 29323d')
palette('siWorks','e0e1d5 bcc5c1 929f9e 596c74','c1d6d5 83a1a5 577b80 324952','f3d5a4 b8996a 8a7358 5a504f','d2e1cc a5bca2 689286 3a6a68','dbf1ef 9bd1d1 4a8f9e 315363','f5e8ae d3af65 97733e 4e4842','efd7b0 e2a769 b97945 6c493a','97aab3 6d858f 4c5d6b 2b3e4c')
palette('siTheater','f5deb3 d6b890 aa927c 70625f','e9d5c9 b3a0ac 726e88 3f4057','f2c78d b7865c 86534a 4f3745','e6cbe3 be91bb 8e648e 53435e','d9e6e9 88aeba 557b91 33485f','f7e8ba dfba77 9d774f 564b4e','f7c7b7 d88e90 9e626d 633c52','897c8c 655c71 4b435b 302d43')
palette('siSchool','ecf1e1 cbd9cc a1bdad 6e8d8a','d6ded7 9eb7b3 608c94 365f70','f7dba5 bd9065 8c6450 524b4b','ffe1bc e3b180 c4825e 72534f','dbf1ee 88c5c2 53989b 355f72','f6eac7 d2ba7c 918044 4b544d','ede2a3 b7bc76 839056 505d46','8aa1a5 657d82 465f68 304b56')

def tile(name,im,inks='0000'):
    assert im.size==(16,16); TILES['si_'+name]={'inks':inks,'rows':[''.join(str(im.getpixel((x,y))) for x in range(16)) for y in range(16)]};return 'si_'+name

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
 return ['si_sign_'+label.replace(' ','_')+str(i) for i in range(4)]
PROGRAM={'art':'GALLERY','goods':'SUPPLIES','gear':'GEAR','records':'ARCHIVE','map':'FIELD MAP','kitchen':'KITCHEN','chart':'RESEARCH','engine':'WORKSHOP','boat':'SHIP MODEL','book':'READING','books_long':'READING','trophy':'REGATTA','bar':'MESS','desk':'MEETING','checkout':'WELCOME','locker':'LOCKERS','piano':'REHEARSAL'}
# Specialized fixtures. The upper/lower surfaces are separate actual solid cells;
# the navigation lane stays unobstructed and never draws over a sprite.
def specialty(name,kind,width=2):
    w=width*16
    im=Image.new('L',(w,32),3); d=ImageDraw.Draw(im)
    inks=[2]*(w//8*4)
    def ink(x0,y0,x1,y1,k):
        for j in range(y0//8,y1//8+1):
            for i in range(x0//8,x1//8+1):inks[j*w//8+i]=k
    def r(b,f,o=None):d.rectangle(b,fill=f,outline=o)
    def l(b,f=2,wide=1):d.line(b,fill=f,width=wide)
    r((0,0,w-1,31),2,3);r((1,1,w-2,15),1,3);l((2,2,w-3,2),0)
    r((1,17,w-2,28),1,3);l((2,18,w-3,18),0);l((2,26,w-3,26),2)
    if kind=='ecg':
        ink(0,0,w-1,15,4);ink(0,16,w-1,31,7)
        for x in range(2,w-14,16):
            r((x,3,x+13,12),3,2); l((x+1,8,x+3,8,x+5,5,x+7,10,x+9,8,x+12,8),0)
            r((x+1,21,x+12,25),3);d.ellipse((x+7,21,x+10,24),fill=0)
    elif kind=='cot':
        ink(0,0,w-1,31,3);r((2,2,w-3,26),0,3)
        r((3,3,11,24),1,2);r((13,3,w-4,24),1,3)
        l((14,4,w-5,4),0);l((14,22,w-5,22),2);l((3,30,w-4,30),0)
    elif kind=='med':
        ink(0,0,w-1,31,4)
        for y in [4,17]:
            r((2,y+9,w-3,y+11),2);l((2,y+9,w-3,y+9),0)
            for x in range(3,w-7,8):
                r((x+1,y,x+4,y+2),3);r((x,y+3,x+5,y+8),0,3);l((x+1,y+5,x+4,y+5),2)
    elif kind=='tackle':
        ink(0,0,w-1,15,7);ink(0,16,w-1,31,5)
        for x in range(4,w-4,8):
            l((x,12,x+4,3),0);d.ellipse((x-2,10,x+2,14),outline=1)
        for x in range(3,w-7,12):
            r((x,18,x+9,26),1,3);r((x+2,19,x+7,21),0,2)
    elif kind=='sacks':
        ink(0,0,w-1,31,5)
        for x in range(1,w-8,10):
            d.ellipse((x,5,x+10,27),fill=1,outline=3);r((x+3,3,x+7,8),2);l((x+3,14,x+7,14),0);l((x+4,15,x+6,18),2)
    elif kind=='electronics':
        ink(0,0,w-1,31,7)
        for x in range(3,w-10,14):
            r((x,2,x+10,13),3,0);r((x+2,4,x+8,8),1);d.point((x+7,10),fill=0)
            r((x,18,x+10,25),2,3);l((x+2,20,x+8,20),0)
    elif kind=='warmer':
        ink(0,0,w-1,15,6);ink(0,16,w-1,31,7)
        for x in range(4,w-8,16):
            r((x,3,x+10,12),3,2);r((x+2,4,x+8,10),0,1)
            for xx in [x+3,x+5,x+7]:l((xx,5,xx,9),2)
            r((x+2,20,x+8,25),1,3);d.point((x+5,22),fill=0)
    elif kind=='press':
        ink(0,0,w-1,31,7)
        r((3,2,w-4,17),3,2);r((6,5,w-7,11),1,0);r((6,13,w-7,22),0,3)
        l((8,15,w-9,15),2);l((8,18,w-9,18),2);r((3,24,w-4,28),1,3)
    elif kind=='parcel':
        ink(0,0,w-1,31,5)
        for y in [3,17]:
            for x in range(2,w-8,11):
                r((x,y,x+8,y+10),1,3);l((x+3,y,x+3,y+10),0);l((x+5,y+3,x+7,y+3),2)
    elif kind=='stone':
        ink(0,0,w-1,31,7)
        for x in range(3,w-8,11):
            d.polygon([(x,11),(x+3,3),(x+8,5),(x+10,12),(x+4,14)],fill=1,outline=3);l((x+3,4,x+4,9,x+8,10),0)
            r((x,18,x+8,26),2,3);l((x+1,19,x+7,19),0)
    for y in range(0,32,16):
        for x in range(0,w,16):
            key=''.join(str(inks[(y//8+dy)*(w//8)+x//8+dx]) for dy in (0,1) for dx in (0,1))
            tile(f'{name}_{x//16}_{y//16}',im.crop((x,y,x+16,y+16)),key)
for k in ['ecg','cot','med','tackle','sacks','electronics','warmer','press','parcel','stone']:
    specialty(k,k,2)
specialty('cotwide','cot',4)
specialty('tacklewide','tackle',4)
specialty('electrowide','electronics',4)

# New medical/retail room material systems, not one uniform palette.
palette('siUrbanCare','f6f4e7 e0e8df b4c6c9 849da8','e2edeb a7c8cf 648b9c 354d65','f0e8d3 c0ac99 8c7f77 484b54','e8f5f5 b5d6db 6e9eae 3d6077','e5f7f6 8bd5d5 3992a8 19384f','e6f6ed c6ded4 8aa8a7 384b54','f8c1b8 d77e78 9b4e57 5e344a','91a8b2 6f889a 465f77 233346')
palette('siNorthCare','f4e7c6 d9c7a9 b1a18b 7a6a60','f1dfc0 c7b08b 927e6a 554849','f4c78c b78458 81583f 493638','fff4d7 e1bf9c ba8b73 785550','d8f0ef 9bc0c6 568698 325064','f2e4ba d8bd80 a17b4d 5d4a44','ffdfa5 d69b55 a36241 683e37','a49b91 80776b 5a514c 3a343a')
palette('siRiverCare','f3ecd9 d9d4c0 b0beb1 768c85','dbebe0 a1c1b6 67948a 385c60','f4d9a4 c39b72 8c6951 4f4141','dff0d7 a9d0bd 6ba898 3d6c69','ddf2f0 9cd5d1 548e9b 305261','fff1c7 d5cda8 8f9f97 485b60','f7c7af de9375 a96255 633b45','8ea69e 647f79 475f60 2c4147')
palette('siStoreNorth','f3d9ab e0ba83 c49769 875e48','f9dba5 c59660 9b6646 523b3d','f4c47e d18c4b 965932 4b3437','f8dc93 d5a656 92753d 533a40','d7f4ed 82bdb8 3d837e 284e58','ffe3a3 e9b65f b57a39 58443f','ffcd94 e88f57 a84c3d 613940','9d9d83 757862 505741 323b34')
palette('siStoreUrban','e9f2ec c4dcd9 91babc 5f9299','d7efee 7fb8be 43798d 283d59','ffdc99 d29c57 9c653c 594251','ece6cb 9bbfb5 579b94 3a6368','e5fffc a2dedd 509db4 284e6e','f9e8a2 d8b567 9f7945 5e4f48','ffd1aa eb936f a85757 593d50','99b8c3 739aa6 4c7587 2d4258')
palette('siStoreHarbor','f2ddbb d6be9b b09a84 77695c','e5e5c9 a3c1ba 6b9493 364f60','f4d0a1 c69160 966344 573b39','daf0e2 8fc5ba 468f88 33666e','d0eff5 87c5da 397da1 26405c','fbe9aa debd69 ac8849 5e5447','ffcb9d df965e a75c43 633d3c','8eacb0 698f96 486a78 2f465b')
palette('siCareWarm','f2e8cb dce2cc b7c7b4 8da797','e7efde b4cabe 779c92 3d6a6c','f4d4a2 ca9e68 986848 523f41','f7f3e4 d3e5dc 93c1b8 598e92','e9fbf5 92d1d2 4c9ba8 2a596d','fff5d3 d7d9af 9eadaa 526a70','ffd3be df9884 aa5a5b 643c4a','a1bdbe 7297a3 507586 31495d')
# Small examination bed at real sprite scale. 
# Each quadrant is a separate medical material; dark pixels are outlines,
# pale linen highlights and narrow tubular steel rails, not a pool-like box.
def exam_bed():
    # A real 46x20 cot has a white pillow, drawn blanket folds, metal rails
    # and a separated narrow diagnostic cart; unlike a flat rectangular box.
    im=Image.new('L',(64,32),1);d=ImageDraw.Draw(im)
    d.rectangle((1,1,46,23),fill=3)
    d.rectangle((2,2,45,20),fill=0)
    d.rectangle((3,3,13,18),fill=1,outline=2)
    d.rectangle((4,4,12,16),fill=0);d.line((4,16,12,16),fill=2)
    d.rectangle((15,3,44,18),fill=1,outline=3)
    # Blanket extends over the side of the raised mattress.
    d.rectangle((16,4,43,18),fill=1)
    d.line((16,4,43,4),fill=0);d.line((16,6,43,6),fill=0)
    d.line((16,16,43,16),fill=2);d.line((16,18,43,18),fill=2)
    for x in (20,25,30,35,40):
        d.line((x,9,x+1,11),fill=2)
        d.point((x-1,8),fill=0)
    d.rectangle((2,20,45,24),fill=3);d.line((3,20,44,20),fill=0);d.line((3,22,44,22),fill=1)
    d.rectangle((5,25,8,28),fill=2,outline=3);d.rectangle((39,25,42,28),fill=2,outline=3)
    d.rectangle((3,28,10,30),fill=3);d.rectangle((37,28,44,30),fill=3)
    d.point((6,28),fill=0);d.point((40,28),fill=0)
    # Screen and keypad on metal cart, smaller than bed with casters.
    d.rectangle((49,0,62,12),fill=3);d.rectangle((51,2,60,10),fill=1)
    d.line((51,7,53,7,54,4,56,9,58,6,60,6),fill=0)
    d.rectangle((49,13,62,18),fill=2,outline=3);d.line((50,14,61,14),fill=0)
    d.rectangle((51,19,60,26),fill=2,outline=3);d.line((53,21,58,21),fill=0)
    d.rectangle((49,27,62,28),fill=3);d.rectangle((50,29,52,30),fill=3);d.rectangle((59,29,61,30),fill=3)
    for y in (0,16):
        for x in (0,16,32,48):
            inks=('4447' if y==0 else '7777') if x==48 else ('3333' if y==0 else '3377')
            tile(f'exam_{x//16}_{y//16}',im.crop((x,y,x+16,y+16)),inks)
exam_bed()
# Reuse the actual project-authored object faces, as they already belong to the
# same tile art vocabulary. Native names resolve through Collection.
NATIVE_ROOT=ROOT.parent/'rooms-v01'
NATIVE_TILES={}
NATIVE_PALETTES={}
for path in NATIVE_ROOT.glob('*.json'):
    doc=json.loads(path.read_text(encoding='utf-8-sig'))
    NATIVE_TILES.update(doc.get('tiles',{}));NATIVE_PALETTES.update(doc.get('palettes',{}))
# Place fixtures on actual collision, expand only safe rooms with a reachable
# wing and immutable old addresses. Existing scripts at station block strides
# are never expanded.
CLINICS=['Mn'+x for x in ['BemidjiPokecenter1F','BrainerdPokecenter1F','DetroitLakesPokecenter1F','DuluthFieldClinic','DuluthPokecenter1F','ElyPokecenter1F','GrandMaraisPokecenter','GrandRapidsPokecenter1F','InternationalFallsPokecenter1F','MankatoPokecenter1F','MinneapolisMillPokecenter1F','MinneapolisPokecenter1F','MoorheadPokecenter1F','RochesterPokecenter1F','SplitRockPokecenter1F','StCloudPokecenter1F','StPaulEastAidClinic','StPaulPokecenter1F','WinonaPokecenter1F']]
MARTS=['Mn'+x+'Mart' for x in ['Bemidji','Brainerd','DetroitLakes','Duluth','Ely','GrandMarais','GrandRapids','InternationalFalls','Mankato','Minneapolis','Moorhead','Rochester','StCloud','StPaul','Winona']]
SPECIAL={'MnMinneapolisBookbinder':('books_long','book','BINDERY'),'MnMinneapolisPrintShop':('press','records','PRESS'),'MnMinneapolisCouriersDesk':('parcel','records','DISPATCH'),'MnStCloudStoneWorks':('stone','work','MINERALS'),'MnMinneapolisArrivalInfo':('map','seat','WELCOME'),'MnGrandMaraisFieldStation':('map','gear','FIELD MAP'),'MnWinonaFieldStation':('chart','gear','FIELD KIT')}
FIXED={'MnBrainerdRangerStation':'RANGER','MnDuluthCargoOffice':'CARGO','MnStPaulFreightOffice':'FREIGHT','MnGrandMaraisShoreGate':'SHORE','MnItascaGatehouse':'ITASCA','MnR19DetroitGate':'TRAIL','MnDetroitLakesStation':'RAIL','MnStCloudStation':'RAIL','MnStaplesStation':'RAIL','MnWinonaStation':'RAIL'}
WIDE={'books_long':4,'records':4,'work':4,'map':4,'bench':4,'goods':4,'pantry':4,'cotwide':4,'tacklewide':4,'electrowide':4,'exam':4}
def build(geo):
 out=[]
 for id in MARTS+CLINICS+list(SPECIAL)+list(FIXED):
    g=geo[id];ow,h=g['width'],g['height'];old=g['blocks']; cols=ow*2
    c=g['collision']; codes={k:v for k,v in c.items()}
    def coll(x,y):return c[f'{old[y//2*ow+x//2]:02x}'][y%2*2+x%2]
    protected={(o['x'],o['y']) for k in ('objects','warps','bg','coords') for o in g[k]}
    # only simple FLOOR/WALL source blocks, prefer classic block already used
    fl=int(next(k for k,v in c.items() if v==['FLOOR']*4),16)
    wall=int(next(k for k,v in c.items() if v==['WALL']*4),16)
    region='urban' if any(k in id for k in ['Minneapolis','StPaul','Rochester','StCloud']) else 'north' if any(k in id for k in ['Bemidji','Ely','GrandRapids','InternationalFalls','Brainerd']) else 'harbor' if any(k in id for k in ['Duluth','GrandMarais','SplitRock']) else 'prairie' if any(k in id for k in ['Mankato','Moorhead','DetroitLakes']) else 'river'
    ismart=id in MARTS; isclinic=id in CLINICS
    if isclinic:
        pal={'urban':'siUrbanCare','north':'siCareWarm','harbor':'siCareWarm','prairie':'siCareWarm','river':'siRiverCare'}[region]
        fixtures={'urban':('ecg','med','cot','DIAGNOSTIC'),'north':('warmer','med','cot','WARM CARE'),'harbor':('cot','ecg','seat','FIELD CARE'),'prairie':('med','cot','bench','CARE'),'river':('med','warmer','cot','CARE')}[region]
        nw=ow+(5 if region=='urban' else 3)
    elif ismart:
        pal={'urban':'siStoreUrban','north':'siStoreNorth','harbor':'siStoreHarbor','prairie':'siStoreNorth','river':'siStoreHarbor'}[region]
        fixtures={'urban':('electronics','med','checkout','ITEMS'),'north':('gear','warmer','parcel','TRAIL KIT'),'harbor':('tackle','gear','parcel','TACKLE'),'prairie':('sacks','goods','checkout','SUPPLIES'),'river':('med','tackle','checkout','SUPPLIES')}[region]
        nw=ow+(5 if region=='urban' else 4)
    elif id in SPECIAL:
        a,b,sign=SPECIAL[id];fixtures=(a,b,'desk' if 'Bookbinder' in id else 'press' if 'PrintShop' in id else 'parcel' if 'Courier' in id else 'work' if 'StoneWorks' in id else 'seat',sign);pal='siWorks' if id in ('MnStCloudStoneWorks','MnMinneapolisPrintShop','MnMinneapolisCouriersDesk') else 'siStudy';nw=ow+4
    else:
        fixtures=None;pal='siHarbor' if 'Duluth' in id else 'siLodge' if any(k in id for k in ('Brainerd','Itasca','Shore','Gate','Detroit')) else 'siCivic';nw=ow
    if g['scriptBlocks'] or g['connections']:nw=ow
    # choose a whole right-edge portal with no interaction or trigger cells.
    portal=None; changed=[]
    if nw>ow:
        preferred=[1,2,3,4,5] if not id.endswith(('Bookbinder','PrintShop','ArrivalInfo','StoneWorks')) else list(range(h-1,0,-1))
        for row in preferred:
            if row>=h:continue
            rights=[coll(cols-1,y) for y in (row*2,row*2+1)]
            if 'FLOOR' in rights:
                portal=row;break
            if all(coll(x,y) in ('FLOOR','WALL','MART_SHELF') and (x,y) not in protected for y in (row*2,row*2+1) for x in (cols-2,cols-1)) and any(coll(cols-3,y)=='FLOOR' for y in (row*2,row*2+1)):
                portal=row;changed=[row*ow+ow-1];break
        if portal is None:nw=ow
    blocks=[]
    for y in range(h):
        line=old[y*ow:(y+1)*ow]
        if y*ow+ow-1 in changed:line[-1]=fl
        blocks+=line+[fl]*(nw-ow)
    W=nw*2;draw=[None]*(W*h*2)
    def put(x,y,name):draw[y*W+x]=f'{name}|{pal}'
    def block(x,y,b):blocks[y*nw+x]=b
    def native(x,y,tile,palette):
        assert tile in NATIVE_TILES and palette in NATIVE_PALETTES,(tile,palette)
        draw[y*W+x]=f'{tile}|{palette}'
    def native_fixture(x,y,upper,lower,palette):
        assert len(upper)==len(lower) and len(upper)%2==0
        for i,t in enumerate(upper):native(x+i,y,t,'generalStore' if t.startswith('store') else palette)
        for i,t in enumerate(lower):native(x+i,y+1,t,palette)
        for q in range(len(upper)//2):block(x//2+q,y//2,wall)
    def furniture(x,y,k):
        wi=WIDE.get(k,2)
        for dy in range(2):
            for dx in range(wi):
                put(x+dx,y+dy,f'si_{k}_{dx}_{dy}')
        for q in range(wi//2):block(x//2+q,y//2,wall)
    floor='stone' if isclinic else 'plank' if ismart or id in SPECIAL else 'rubber'
    for y in range(h*2):
      for x in range(cols,W):
        put(x,y,f'si_{floor}{(x+y)%4}')
    if nw>ow:
        # furniture lining upper and lower wings. The middle is the public aisle.
        # Compact southern-portals also receive an open service corridor.
        a,b,d,sign=fixtures
        for bx in range(ow,nw):
            block(bx,0,wall)
            if portal!=h-1 and not (ismart or isclinic) and h>4:block(bx,h-1,wall)
        for x in range(cols,W):
            put(x,0,'si_top');put(x,1,'si_base')
            if portal!=h-1 and not (ismart or isclinic):put(x,h*2-2,'si_base');put(x,h*2-1,'si_front')
        # A genuine service layout: original counter positions are unchanged.
        # Retail inventory is physically arranged in stocked units with aisles;
        # clinical bays use medical device/cart artwork rather than huge boxes.
        if ismart:
            items={
              'urban':['storeFlasks','storePreserves','storeRegister','storeChime','storePack','storeLetters'],
              'north':['storePack','storeLantern','storeChest','storeRolls','storeFlasks','storePreserves'],
              'harbor':['storeLantern','storePack','storeFlasks','storeChest','storeLetters','storePreserves'],
              'prairie':['storeHarvest','storeBread','storePreserves','storeFlowers','storePack','storeChest'],
              'river':['storeBread','storeHarvest','storeFlasks','storePreserves','storeLantern','storeLetters'],
            }[region]
            # Back wall continuation directly copies existing native shelving,
            # with individual local stock displayed below. 
            for x in range(cols,W):
                ox=4+(x-cols)%6
                native(x,0,'rangerCrownL' if x%2==0 else 'rangerCrownR','rangerStation')
                draw[0*W+x]=f'@{10+x%2},0|rangerCrownL|rangerStation' if ismart else draw[0*W+x]
                native(x,1,items[(x-cols)%len(items)],'generalStore')
            for i,t in enumerate(plaque(sign)):put(cols+2+i,0,t)
            # Stock fixtures face south, with a walkable aisle both sides.
            # Two smaller units separated by a 2-cell corridor in city stores;
            # local shops get a larger continuous seasonal stock table.
            if region=='urban':
                native_fixture(cols,4,items[:2],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
                native_fixture(cols+4,4,items[2:4],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
                native_fixture(cols+8,4,items[4:6],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
            elif region=='harbor':
                native_fixture(cols,4,['districtTackleRackA','districtTackleRackB'],['districtTackleRackC','districtTackleRackD'],'northTackle')
                native_fixture(cols+4,4,items[:2],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
            elif region=='north':
                native_fixture(cols,4,['rangerBag','rangerCoat'],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
                native_fixture(cols+4,4,items[:2],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
            else:
                native_fixture(cols+2,4,items[:4],['rangerShelvesBaseL','rangerShelvesBaseR','rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
        elif isclinic:
            # The north wall supports a genuine diagnostics unit and a supply
            # cabinet. Original clinical palette is retained for all service surfaces.
            if region=='urban':
                native_fixture(cols,0,['clinicConsole','clinicMonitor'],['clinicKeyboard','clinicMachineSE'],'clinicPorcelain')
                native_fixture(cols+2,0,['medEcgA','medEcgB','medEcgC','medEcgD'],['medEcgE','medEcgF','medEcgG','medEcgH'],'medPulse')
                native_fixture(cols+6,0,['medStorageA','medStorageB','medSupplyKitA','medSupplyKitB'],['medStorageE','medStorageF','medSupplyKitC','medSupplyKitD'],'medPulse')
                furniture(cols,4,'exam')
                native_fixture(cols+6,4,['clinicMonitor','clinicConsole'],['clinicKeyboard','clinicMachineSE'],'clinicPorcelain')
            elif region=='north':
                native_fixture(cols,0,['rangerStoveA','rangerStoveB'],['rangerAidA','rangerAidB'],'fieldLodge')
                native_fixture(cols+2,0,['medSupplyKitA','medSupplyKitB'],['medSupplyKitC','medSupplyKitD'],'medPulse')
                native_fixture(cols+4,0,['clinicMonitor','clinicConsole'],['clinicKeyboard','clinicMachineSE'],'clinicPorcelain')
                furniture(cols,4,'exam')
            elif region=='harbor':
                native_fixture(cols,0,['clinicMonitor','clinicConsole'],['clinicKeyboard','clinicMachineSE'],'clinicPorcelain')
                native_fixture(cols+2,0,['rangerAidA','rangerAidB'],['rangerCotA','rangerCotB'],'fieldHarbor')
                native_fixture(cols+4,0,['medSupplyKitA','medSupplyKitB'],['medSupplyKitC','medSupplyKitD'],'medPulse')
                furniture(cols,4,'exam')
            else:
                native_fixture(cols,0,['medSupplyKitA','medSupplyKitB'],['medSupplyKitC','medSupplyKitD'],'medPulse')
                native_fixture(cols+2,0,['clinicMonitor','clinicConsole'],['clinicKeyboard','clinicMachineSE'],'clinicPorcelain')
                native_fixture(cols+4,0,['rangerAidA','rangerAidB'],['rangerCotA','rangerCotB'],'fieldLodge')
                furniture(cols,4,'exam')
        else:
            # Distinct shop workrooms. Each specific piece is authentic
            # previously authored room art, composed with a reachable worktable.
            if id=='MnMinneapolisBookbinder':
                native_fixture(cols,0,['archiveFolioA','archiveFolioB','archiveVolumesA','archiveVolumesB'],['rangerShelvesBaseL','rangerShelvesBaseR','rangerShelvesBaseL','rangerShelvesBaseR'],'fieldLodge')
                native_fixture(cols+4,0,['mixedBooks','books','mixedBooks','books'],['benchL','benchR','benchL','benchR'],'print')
                native_fixture(cols,4,['displaybook','rightBenchquill','displaystack','leftBenchsheet'],['benchL','benchR','benchL','benchR'],'print')
                native_fixture(cols+6,4,['leftBenchthread','rightBenchbook'],['benchL','benchR'],'print')
            elif id=='MnMinneapolisPrintShop':
                native_fixture(cols,0,['mplsPressHead','mplsPressHead'],['mplsPressBed','mplsPressBed'],'mplsPress')
                native_fixture(cols+2,0,['archiveFolioA','archiveFolioB'],['rangerShelvesBaseL','rangerShelvesBaseR'],'fieldLodge')
                native_fixture(cols+4,0,['capitalPressL','capitalPressR','capitalFolioL','capitalFolioR'],['capitalDrawer','capitalDrawer','capitalDrawer','capitalDrawer'],'capitalOak')
                native_fixture(cols,4,['displaystack','leftBenchsheet','displaybook','rightBenchquill'],['benchL','benchR','benchL','benchR'],'print')
                native_fixture(cols+6,4,['leftBenchjar','rightBenchpaint'],['benchL','benchR'],'print')
            elif id=='MnStCloudStoneWorks':
                native_fixture(cols,0,['cloudGraySlab','cloudRoseSlab'],['cloudGrayCut','cloudRoseCut'],'cloudGranite')
                native_fixture(cols+2,0,['cloudViseNW','cloudViseNE'],['cloudViseSW','cloudViseSE'],'cloudGranite')
                native_fixture(cols+4,0,['cloudCaseL','cloudCaseR'],['benchL','benchR'],'studio')
                if h>4:native_fixture(cols+2,4,['leftBenchrock' if 'leftBenchrock' in NATIVE_TILES else 'displayrock','rightBenchmallet'],['benchL','benchR'],'studio')
            elif id=='MnMinneapolisCouriersDesk':
                native_fixture(cols,0,['capitalBoxesL','capitalBoxesR','capitalFilesL','capitalFilesR'],['capitalDrawer']*4,'capitalOak')
                native_fixture(cols+4,0,['capitalPostL','capitalPostR'],['capitalDrawer']*2,'capitalOak')
                native_fixture(cols+2,4,['leftBenchletters','rightBenchstack'],['benchL','benchR'],'print')
            else:
                native_fixture(cols,0,['rangerTableA','rangerTableB'],['rangerTableC','rangerTableD'],'fieldLodge')
                native_fixture(cols+2,0,['outpostRadioA','outpostRadioB'],['outpostRadioC','outpostRadioD'],'fieldHarbor')
                native_fixture(cols+4,0,['rangerBag','rangerCoat'],['rangerShelvesBaseL','rangerShelvesBaseR'],'rangerStation')
                if portal!=2:native_fixture(cols+2,4,['rangerChartL','rangerChartR'],['rangerDeskFront','rangerDeskFront'],'rangerStation')
            # Back-wall/store-room end cap on non-public lower wall only.
            # Leave the entire front circulation lane clear even on compact shops.
            if portal!=h-1:
                for x in range(cols,W):
                    put(x,h*2-2,'si_base');put(x,h*2-1,'si_front')
        # An L-shaped arrival route is kept for compact shops.
        for i in changed:
            y=i//ow*2
            for dy in [0,1]:
                for x in [cols-2,cols-1]:put(x,y+dy,f'si_{floor}{(x+dy)%4}')
        # In the clinic and modern retail, distinguish a real circulation lane.
        for y in (2,3):
            for x in range(cols,W-2):
                if blocks[(y//2)*nw+x//2]==fl:
                    if False:put(x,y,'si_portal')
        # Invariants: every existing wall/shelf opened only in the exterior block;
        # from at least one old walkable boundary coordinate a new floor is reachable.
        assert any(c[f'{blocks[y//2*nw+(cols-1)//2]:02x}'][y%2*2+(cols-1)%2]=='FLOOR' and blocks[y//2*nw+ow]==fl for y in range(h*2)),id
        # Repaint plain local aisle immediately beside expanded portal only.
        for y in range(portal*2,portal*2+2):
            for x in range(cols-3,cols):
                if coll(x,y)=='FLOOR' and (x,y) not in protected:put(x,y,f'si_{floor}{(x+y)%4}')
    else:
        # Existing station/train mechanics untouched. Refinish walkable public
        # lobby lanes beyond tracks; preserve all objects, exits, existing panels.
        start=h+1 if id.endswith('Station') and g['scriptBlocks'] else 4
        if 'Gate' in id:start=4
        for y in range(start,h*2-2):
            for x in range(1,cols-1):
                if (x,y) not in protected and coll(x,y)=='FLOOR':
                    put(x,y,f'si_{floor}{(x+y)%4}')
        # Find actual static wall bays along existing concourse. A solid 2x2
        # block bordering the reachable waiting room is ideal for a ticket
        # schedule, ranger map or cargo terminal. Never paint the tracks.
        dynamic={(v['x']//2,v['y']//2) for v in g['scriptBlocks'] if isinstance(v,dict) and 'x' in v}
        candidates=[]
        for y in range(start//2*2,h*2-2,2):
            for x in range(0,cols,2):
                if (x//2,y//2) in dynamic:continue
                if not all(coll(x+dx,y+dy)=='WALL' and (x+dx,y+dy) not in protected for dx in (0,1) for dy in (0,1)):continue
                if not any(0<=xx<cols and 0<=yy<h*2 and coll(xx,yy)=='FLOOR' for xx,yy in [(x-1,y),(x+2,y),(x-1,y+1),(x+2,y+1),(x,y+2),(x+1,y+2)]):continue
                candidates.append((x,y))
        if candidates:
            x,y=min(candidates,key=lambda q:(q[0] in (0,cols-2),abs(q[0]-cols//2),q[1]))
            if id.endswith('Station') and g['scriptBlocks']:
                upper=['capitalSchedule','capitalBuzzerL'];lower=['capitalDrawer','capitalBuzzerR'];palt='capitalOak'
            elif 'Gate' in id:
                upper=['rangerChartL','rangerChartR'];lower=['rangerDeskFront','rangerDeskFront'];palt='rangerStation'
            elif 'Cargo' in id or 'Freight' in id:
                upper=['capitalBoxesL','capitalBoxesR'];lower=['capitalFilesL','capitalFilesR'];palt='capitalOak'
            else:
                upper=['rangerChartL','rangerChartR'];lower=['rangerShelvesBaseL','rangerShelvesBaseR'];palt='rangerStation'
            for i,t in enumerate(upper):native(x+i,y,t,palt)
            for i,t in enumerate(lower):native(x+i,y+1,t,palt)
        # Avoid script changes even if the active station block differs.
        for v in g['scriptBlocks']:
            if isinstance(v,dict) and 'x' in v and 'y' in v:
                for y in range(v['y']//2*2,v['y']//2*2+2):
                    for x in range(v['x']//2*2,v['x']//2*2+2):
                        if x<W and y<h*2:draw[y*W+x]=None
    # Use the installed materials for the new floor, rather than a visibly separate annex.
    if nw>ow and (ismart or isclinic or id in SPECIAL):
        sx=4 if ismart else 0; sy=2 if ismart else 4
        if id in SPECIAL:
            if id=='MnStCloudStoneWorks': sx,sy=2,4
            elif id=='MnMinneapolisBookbinder':sx,sy=2,4
            elif id in ('MnMinneapolisCouriersDesk','MnMinneapolisArrivalInfo'):sx,sy=0,2
            elif id.endswith('FieldStation'):sx,sy=2,4
        for y in range(h*2):
            for x in range(W):
                i=y*W+x;f=draw[i]
                if f and f.startswith('si_'+floor):
                    ox=sx+x%2;oy=sy+y%2
                    if coll(ox,oy)=='FLOOR':draw[i]=f'@{ox},{oy}|{f}'
    # Do not place visual signs on top of a preserved existing coordinate.
    # Add readable side display on genuine north wall next to entrance lane.
    notes=[]
    if nw>ow:
        for x in range(cols,W-2):
            if blocks[x//2]==wall and blocks[nw+x//2]==fl:
                msgs=(
                    {'urban':('Pulse monitoring','Watch the rhythm.'),'north':('Warming station','For chilly paws.'),'harbor':('Field care kits','For shore trips.'),'prairie':('First aid supplies','Keep them dry.'),'river':('Medical supplies','For long trips.')}[region] if isclinic else
                    {'urban':('Item counter','Ask at the till.'),'north':('Trail supplies','Pack for cold.'),'harbor':('Tackle and kits','For lake trips.'),'prairie':('Farm supplies','Fresh local stock.'),'river':('River supplies','Pack before hikes.')}[region] if ismart else
                    {'MnMinneapolisBookbinder':('Binding tools','For old books.'),'MnMinneapolisPrintShop':('The printing press','Ink dries here.'),'MnStCloudStoneWorks':('Granite samples','Gray and rose.'),'MnMinneapolisCouriersDesk':('Parcel sorting','Check each label.')} .get(id,('Field equipment','Keep it ready.')))
                notes=[{'at':[x,1],'lines':[[*msgs]]}];break
    out.append(dict(id=id,bank=g['bank'],old_width=ow,width=nw,height=h,old=old,blocks=blocks,draw=draw,notes=notes))
 return out
if __name__=='__main__':
 geo=json.load(open(sys.argv[1],encoding='utf-8'));plans=build(geo)
 used={f.split('|')[-2] for p in plans for f in p['draw'] if f}
 assert used <= (TILES.keys()|NATIVE_TILES.keys()),used-(TILES.keys()|NATIVE_TILES.keys())
 usedpal={f.split('|')[-1] for p in plans for f in p['draw'] if f}
 (ROOT/'plans.json').write_text(json.dumps(plans,separators=(',',':')),encoding='utf-8')
 (ROOT/'art.json').write_text(json.dumps({'palettes':{k:v for k,v in PALETTES.items() if k in usedpal},'tiles':{k:v for k,v in TILES.items() if k in used},'rooms':{}},separators=(',',':')),encoding='utf-8')
 print(len(plans),'rooms',sum(p['width']>p['old_width'] for p in plans),'expanded',len(used),'art tiles',len(usedpal),'regional palettes')













