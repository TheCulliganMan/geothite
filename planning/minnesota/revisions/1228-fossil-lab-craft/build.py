from pathlib import Path
import argparse, json
from PIL import Image,ImageDraw
base=Path(__file__).resolve().parent
parser=argparse.ArgumentParser()
parser.add_argument('--before',type=Path,help='Optional actual native room image for an honest source-art comparison')
parser.add_argument('--preview',type=Path,help='Comparison output path; requires --before')
args=parser.parse_args()
p=next(x for x in json.loads((base.parent/'1227-interior-quality/plans.json').read_text()) if x['id']=='MnRochesterFossilLab')
palettes={
 'amber':('f6deb0','cfaa72','8c623c','433741'),
 'teal':('d8f5e8','89babe','3d7783','264450'),
 'metal':('ecf0da','a6b8b3','607b80','344650'),
 'floor':('e0dbc4','c4beaa','8f9e94','647a78'),
 'route':('e1ded0','c9d5c9','90aaa1','607e78'),
 'navy':('e4f9ea','84c6c9','457f9a','293d5a'),
}
art={'palettes':{'fossilCraft'+k.title():[[round(int(v[i:i+2],16)*31/255) for v in c for i in (0,2,4)]]*8 for k,c in palettes.items()},'tiles':{},'rooms':{}}
W=p['width']*2;H=p['height']*2;draw=[None]*(W*H)
preview=Image.open(args.before).convert('RGB') if args.before else None
if preview:
 assert preview.size==(W*16,H*16)
 foriginal=preview.copy()
def image(w,h,bg=1):return Image.new('L',(w,h),bg)
def split(name,im,x,y,pal):
 for j in range(im.height//16):
  for i in range(im.width//16):
   crop=im.crop((i*16,j*16,i*16+16,j*16+16))
   key='fossilCraft_'+name+f'_{i}_{j}';pk='fossilCraft'+pal.title()
   art['tiles'][key]={'inks':'0000','rows':[''.join(str(crop.getpixel((u,v))) for u in range(16)) for v in range(16)]}
   draw[(y+j)*W+x+i]=key+'|'+pk
   rgb=[tuple(int(v[o:o+2],16) for o in (0,2,4)) for v in palettes[pal]]
   # Render actual source RGB555 expansion to match engine.
   rgb=[tuple(round(round(c*31/255)*255/31) for c in color) for color in rgb]
   converted=Image.new('RGB',(16,16));converted.putdata([rgb[v] for v in crop.getdata()])
   if preview:preview.paste(converted,((x+i)*16,(y+j)*16))
# Closed exhibit installations. Actual blocked upper and bookshelf lower
# quadrants unchanged, making recognizably physical fossil cases.
def drawer(name,x,y,paired):
 im=image(32,32,1);d=ImageDraw.Draw(im)
 d.rectangle((0,0,31,31),fill=2,outline=3);d.rectangle((1,1,30,14),fill=0,outline=3)
 d.rectangle((2,2,29,13),fill=1);d.line((3,2,28,2),fill=0)
 if paired:
  # Trilume's visor and Siphlet's stepped, tilted spire.
  fossils=(
   '11111111111111111111113331',
   '11111333111111111111130031',
   '11133000331111111113302031',
   '11303103303111111130033311',
   '13031333110311111300111031',
   '33003322230331113012222131',
   '30333333333031113033333231',
   '33002222200331113300200331',
   '13322333223311113233333231',
   '11333313333111130232132303',
   '13231131132311133133133133',
  )
  for v,row in enumerate(fossils):
   for u,ink in enumerate(row):im.putpixel((3+u,3+v),int(ink))
 else:
  d.line((5,10,12,4,19,8,26,3),fill=3,width=2)
  for px,py in [(7,8),(11,5),(14,7),(18,9),(22,6)]:d.line((px,py,px+2,py+3),fill=2,width=2)
 d.rectangle((0,15,31,17),fill=3);d.line((1,18,30,18),fill=0)
 for j in range(2):
  for i in range(2):
   xx=i*16;yy=19+j*6;d.rectangle((xx+2,yy,xx+14,yy+5),fill=1,outline=3);d.line((xx+5,yy+2,xx+10,yy+2),fill=0)
 d.line((0,31,31,31),fill=3)
 split(name,im,x,y,'amber')
drawer('lens_and_spire',0,6,True);drawer('stratified_sample',8,6,False)
# Authentic eastern blocked bench spans x10..15 y2..3: create a microscope
# with sample-stage, a spectrometer and paired revival chambers, not icons.
im=image(32,32,1);d=ImageDraw.Draw(im)
d.rectangle((0,0,31,31),fill=2,outline=3);d.rectangle((1,1,30,14),fill=1,outline=3)
d.rectangle((2,2,29,13),fill=0);d.polygon([(9,3),(15,3),(16,6),(12,8),(9,7)],fill=3)
d.line((14,6,19,7,21,11,17,13),fill=2,width=3);d.rectangle((8,10,20,12),fill=3)
d.rectangle((23,4,27,10),fill=1,outline=3);d.line((24,7,26,7),fill=2)
d.rectangle((1,15,30,17),fill=0,outline=3)
d.rectangle((2,20,14,28),fill=1,outline=3);d.rectangle((17,20,29,28),fill=1,outline=3);d.line((5,23,11,23),fill=0);d.line((20,23,26,23),fill=0)
split('microscope',im,10,2,'teal')
im=image(32,32,2);d=ImageDraw.Draw(im)
d.rectangle((0,0,31,31),fill=2,outline=3);d.rectangle((1,1,30,15),fill=1,outline=3)
d.rectangle((3,3,28,12),fill=3);d.line((4,9,8,9,10,5,13,10,16,6,19,10,23,7,27,7),fill=0)
d.rectangle((1,15,30,17),fill=0,outline=3);d.rectangle((3,20,17,28),fill=1,outline=3)
for y in (22,25):
 for x in (5,8,11,14):d.point((x,y),fill=3)
d.ellipse((20,20,27,27),fill=1,outline=3);d.point((24,22),fill=0)
split('spectrometer',im,12,2,'navy')
im=image(32,32,2);d=ImageDraw.Draw(im)
d.rectangle((0,0,31,31),fill=2,outline=3)
for x in (2,17):
 d.rounded_rectangle((x,1,x+12,17),radius=4,fill=0,outline=3)
 d.rectangle((x+2,4,x+10,13),fill=1);d.ellipse((x+3,6,x+9,11),fill=2,outline=3);d.point((x+4,7),fill=0)
 d.rectangle((x,15,x+12,18),fill=2,outline=3)
 d.rectangle((x,21,x+12,28),fill=1,outline=3);d.line((x+2,23,x+10,23),fill=0);d.point((x+3,26),fill=3)
d.line((1,19,30,19),fill=0)
split('revival_chambers',im,14,2,'teal')
# Exact existing lower right display on solid wall, now layered quarry/core
# diagram with mineral bands and samples, retaining its 2x2 block.
im=image(32,32,1);d=ImageDraw.Draw(im)
d.rectangle((0,0,31,31),fill=2,outline=3);d.rectangle((2,2,29,20),fill=0,outline=3)
for y in (5,10,15):
 d.line((4,y+3,10,y,16,y+1,22,y+3,27,y+1),fill=2,width=2)
for x,y in [(10,8),(20,13),(14,17)]:d.ellipse((x,y,x+3,y+2),outline=3)
d.rectangle((4,23,27,29),fill=1,outline=3);d.line((7,25,24,25),fill=0)
split('strata_display',im,14,6,'amber')
# Flush wayfinding: a central corridor from exit to scientist and across the
# lab; the thin inlay is a material/route, not a collision or pseudo-object.
def floor_tile(name,x,y,direction):
 im=image(16,16,0);d=ImageDraw.Draw(im);d.line((0,0,15,0),fill=1);d.line((0,15,15,15),fill=1)
 if direction=='vertical':
  if x==4:d.line((0,0,0,15),fill=2);d.line((1,0,1,15),fill=1)
  if x==5 and y>5:d.line((15,0,15,15),fill=2);d.line((14,0,14,15),fill=1)
  if y==4:d.line((0,0,15,0),fill=2)
 elif direction=='horiz':
  if y==4:d.line((0,0,15,0),fill=2);d.line((0,1,15,1),fill=1)
  if y==5:d.line((0,15,15,15),fill=2);d.line((0,14,15,14),fill=1)
  if x==13:d.line((15,0,15,15),fill=2)
 # small inset line breaks on alternate tiles, not clutter
 if (x+y)%2==0:d.line((7,6,8,6),fill=1)
 split(name,im,x,y,'route')
for y in range(4,9):
 for x in (4,5):floor_tile(f'entry_{x}_{y}',x,y,'vertical')
for x in range(6,14):
 for y in (4,5):floor_tile(f'lab_{x}_{y}',x,y,'horiz')
# Keep old source geometry and actual actor/warp locations. The revision uses
# exact original plan blocks and bank as immutable guard.
plan={'map':p['id'],'bank':p['bank'],'width':p['width'],'height':p['height'],'blocks':p['blocks'],'draw':draw}
(base/'art.json').write_text(json.dumps(art,separators=(',',':'))+'\n')
(base/'plans.json').write_text(json.dumps([plan],separators=(',',':'))+'\n')
if preview and args.preview:
 before=foriginal.resize((576,320),Image.Resampling.NEAREST);after=preview.resize((576,320),Image.Resampling.NEAREST)
 pair=Image.new('RGB',(576,668),'#12202c');pair.paste(before,(0,14));pair.paste(after,(0,348));d=ImageDraw.Draw(pair);d.text((4,0),'ACTUAL GUIDE 2801 - BEFORE',fill='white');d.text((4,334),'SOURCE ART PROJECTION - AFTER (NOT NATIVE CAPTURE)',fill='white')
 pair.save(args.preview)
