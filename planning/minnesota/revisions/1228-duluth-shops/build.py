"""Authored shop-specific tile artwork, exact 2801 collision and raw block preimage."""
import json,pathlib
from PIL import Image,ImageDraw
H=pathlib.Path(__file__).parent
NAMES=['DockSupplies','HillSupplies','LakeOutfitter','PointOutfitter','ToolExchange']
BLOCKS=[0]*7+[0,66,67,68,69,70,0]+[0,43,34,43,43,43,0]+[0,71,41,72,43,73,0]+[0,43,43,43,43,43,0]+[0,0,0,42,0,0,0]
COL={0:'####',66:'##SS',67:'##CS',68:'##SS',69:'##SS',70:'##SS',43:'....',34:'C.C.',71:'##SS',41:'#...',72:'....',73:'.S.S',42:'..EE'}
# Four native shade levels per quadrant, furniture palette separate from floors.
COLORS=[
('D9B894','985F3A','604B3C','201F31','80D2CE','398C91','254A5B','172D3B'),
('E1D8AB','ADBB93','778F64','293D39','E8C18E','BB8141','73543B','2B3434'),
('CBE1DE','8DB6B5','547F89','203645','F0C376','D18D42','A25B34','3F3243'),
('EAD4AD','CFAD7A','9C774F','394252','8AC6D7','3887A5','285268','223843'),
('CABEB0','9B9D96','666F73','2F3840','F5C774','D3833E','855033','30313F')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
def up(c):return tuple(round(v*255/31) for v in c)
tiles={};pals={};plans=[];mesh=[]
preview=Image.new('RGB',(14*16*5,12*16),(26,31,45))
for n,name in enumerate(NAMES):
 palette=[list(sum((rgb(c) for c in COLORS[n][k:k+4]),())) for k in (0,4)]
 palette+=( [palette[0],palette[1]]*3);pals['ds'+str(n)]=palette
 rows=[];draw=[]
 for y in range(12):
  r=''
  for x in range(14):
   b=BLOCKS[y//2*7+x//2];v=COL[b][(y%2)*2+x%2]
   role='.';tile=None
   # preserve all empty outer void and the actual entry/return art
   if v=='.' and not (x in (6,7) and y>=10): role='F'
   elif v=='S': role='S'
   elif v=='C': role='C'
   elif v=='#' and (y in (1,2,10,11) and 1<=x<=12 or x in(1,12) and 2<=y<=9): role='W'
   elif v=='#' and y==6 and x in (2,3,4): role='S' if x<4 else 'C'
   r+=f'{b:02x}'+(role if role not in ('F',) else '.')
   if role in ('.','W'):draw.append(None);continue
   # Native 16px marks. Rooms vary by physically readable stock, not recoloring same icon.
   im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im);ink=0
   if role=='F':
    if n==0: # dock worn long timber
     d.line((0,7,15,7),fill=2);d.line((0,8,15,8),fill=0);d.line(((x*5+y*3)%13,0,(x*5+y*3)%13,7),fill=2)
    elif n==1: # cork/stone checker
     im.paste((1 if (x+y)%2 else 0),(0,0,16,16));d.line((0,0,15,0),fill=2);d.line((0,0,0,15),fill=2)
    elif n==2: # cool square ceramic
     d.rectangle((0,0,15,15),fill=2);d.rectangle((1,1,14,14),fill=1);d.line((2,2,13,2),fill=0)
    elif n==3: # long boardwalk pale ash
     for j in (0,5,10,15):d.line((j,0,j,15),fill=2);d.line((j+1,0,j+1,15),fill=0)
    else: # workshop rubber/steel grid
     d.rectangle((0,0,15,15),outline=2);d.line((1,1,14,1),fill=0)
     for j in (4,12):d.point((j,4),fill=2);d.point((j,12),fill=2)
    # inset entry way-finding runner; entirely walkable and no item icons.
    if y in (8,9) and x in (6,7):
     ink=1;d.rectangle((1,0,14,15),fill=1);d.line((2,0,2,15),fill=0);d.line((13,0,13,15),fill=0)
   elif role=='W':
    if y==1:d.rectangle((0,0,15,15),fill=3);d.rectangle((0,10,15,15),fill=1);d.line((0,10,15,10),fill=0)
    elif y==2 and x not in (1,12):
     ink=1;d.rectangle((0,0,15,15),fill=2);d.rectangle((1,1,14,10),fill=1)
     d.line((0,11,15,11),fill=0)
     if n==0:d.line((2,9,13,2),fill=0)
     elif n==1:d.polygon([(2,9),(6,2),(10,9)],fill=0)
     elif n==2:d.line((1,5,14,5),fill=0)
     elif n==3:d.polygon([(2,8),(7,2),(9,8),(14,10)],fill=0)
     else:d.line((2,2,13,9),fill=0);d.line((2,9,13,2),fill=0)
    else:
     d.rectangle((0,0,15,15),fill=2);d.rectangle((2,2,13,13),fill=1);d.line((2,2,13,2),fill=0)
     if x==1:d.rectangle((0,0,4,15),fill=3)
     if x==12:d.rectangle((11,0,15,15),fill=3)
   elif role=='C':
    ink=1;d.rectangle((0,0,15,15),fill=3);d.rectangle((1,1,14,12),fill=1);d.line((1,1,14,1),fill=0);d.rectangle((3,12,12,14),fill=2)
    if y==5: d.rectangle((4,3,11,8),fill=2);d.rectangle((5,4,10,5),fill=0);d.line((5,7,10,7),fill=3)
   else:
    ink=1;d.rectangle((0,0,15,15),fill=3);d.rectangle((1,1,14,13),fill=2);d.line((1,13,14,13),fill=0)
    if (x+y)%3==0: # drawer case and label in every shop
     d.rectangle((2,2,13,10),fill=1,outline=0);d.line((3,6,12,6),fill=3);d.line((6,4,9,4),fill=3);d.line((6,8,9,8),fill=3)
    elif (x+y)%3==1:
     if n==0:d.ellipse((3,2,12,11),fill=1,outline=0);d.line((4,6,11,6),fill=3)
     elif n==1:d.rectangle((3,2,6,11),fill=1,outline=0);d.rectangle((9,2,12,11),fill=1,outline=0)
     elif n==2:d.ellipse((3,2,12,11),fill=1,outline=0);d.ellipse((6,5,9,8),fill=3)
     elif n==3:d.polygon([(2,9),(5,2),(11,2),(14,9),(11,11),(5,11)],fill=1,outline=0)
     else:d.rectangle((3,4,12,11),fill=1,outline=0);d.line((4,6,11,6),fill=3);d.line((5,3,10,3),fill=0)
    elif n==0: # rope coil and buoy
     d.ellipse((2,2,13,11),fill=1,outline=0);d.ellipse((5,4,10,8),fill=3);d.line((10,8,13,10),fill=0)
    elif n==1: # hiking pack and folded blankets
     d.rectangle((4,3,11,11),fill=1,outline=0);d.arc((5,0,10,6),180,360,fill=0);d.line((3,7,12,7),fill=3)
    elif n==2: # tackle tray with lures
     d.rectangle((2,2,13,11),fill=1);d.line((7,2,7,11),fill=3)
     for xx in (4,10):d.line((xx,3,xx+1,8),fill=0);d.point((xx+2,8),fill=3)
    elif n==3: # life jacket with two flotation panels
     d.polygon([(3,2),(6,2),(7,5),(9,2),(12,2),(13,11),(2,11)],fill=1,outline=0);d.line((7,5,7,11),fill=3)
    else: # vise and wrench on pegboard
     d.line((3,9,11,3),fill=0,width=2);d.rectangle((9,2,12,4),outline=0);d.rectangle((3,9,6,12),fill=1)
   key=f'ds{n}_{x}_{y}';tiles[key]={'inks':str(ink)*4,'rows':[''.join(str(im.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
   draw.append(key+'|ds'+str(n))
   p=palette[ink];px=Image.new('RGB',(16,16));px.putdata([up(p[i*3:i*3+3]) for i in im.getdata()]);preview.paste(px,(n*224+x*16,y*16))
  rows.append(r)
 plans.append({'map':'MnDuluth'+name,'bank':'mn_shop_duluth'+name.lower(),'blocks':BLOCKS,'draw':draw})
 mesh.append({'map':'MnDuluth'+name,'bank':'mn_shop_duluth'+name.lower(),'width':14,'height':12,'style':'duluth-shop','rows':rows})
(H/'art.json').write_text(json.dumps({'palettes':pals,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n')
(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n')
(H/'relief.json').write_text(json.dumps(mesh,separators=(',',':'))+'\n')
preview.save(H/'source-art-review.png')
