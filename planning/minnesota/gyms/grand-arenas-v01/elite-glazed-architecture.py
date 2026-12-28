"""Four actual blocked transom bays per Elite Four court; no gameplay edits."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,hashlib,argparse,copy,math
H=Path(__file__).resolve().parent
ROOMS={f'MnLeagueRoom{i}':t for i,t in enumerate(('Fern','Flint','Veil','Halden'),1)}
RAMPS={
 'Fern':[(30,31,21),(15,23,13),(6,14,11),(3,7,8)],
 'Flint':[(31,28,16),(30,15,7),(15,7,6),(6,4,7)],
 'Veil':[(29,28,31),(16,17,27),(8,9,19),(4,4,10)],
 'Halden':[(28,31,30),(10,25,28),(5,14,22),(4,8,13)]}
def create(theme,variant):
 im=Image.new('L',(32,32),3);d=ImageDraw.Draw(im)
 # Set-back arch and stepped framing, four actual source cells; no floor pillar.
 d.polygon([(2,28),(2,9),(5,5),(10,2),(21,2),(26,5),(29,9),(29,28)],fill=2)
 d.line([(3,27),(3,9),(6,6),(11,3),(20,3),(25,6),(28,9)],fill=0,width=1)
 d.polygon([(5,26),(5,10),(8,7),(12,5),(19,5),(23,7),(26,10),(26,26)],fill=3)
 d.polygon([(6,25),(6,11),(9,8),(13,6),(18,6),(22,8),(25,11),(25,25)],fill=2)
 # The leadwork is an integrated structure; role artwork is made of glass facets.
 def poly(points,v):d.polygon(points,fill=v,outline=3)
 def line(points,v=3,width=1):d.line(points,fill=v,width=width)
 # Four distinct compositions per court. Each pair mirrors its neighbour
 # on the opposite side of the walk-up axis.
 z=variant%2
 if theme=='Fern':
  if z==0:
   line([(15,24),(16,18),(16,9)],0)
   for pts in [[(16,18),(8,17),(7,12),(12,14)],[(16,15),(10,12),(12,8),(16,11)],[(16,19),(24,17),(24,12),(20,14)],[(16,15),(22,11),(20,8),(16,11)]]:
    poly(pts,1)
   for pts in [[(8,13),(12,14),(16,18)],[(23,13),(20,14),(16,19)],[(13,9),(15,12)],[(20,9),(17,13)]]:line(pts,0)
  else:
   line([(15,25),(15,8)],0)
   for y in range(10,23,4):
    poly([(15,y),(8,y-2),(7,y+1),(14,y+2)],1);poly([(16,y),(23,y-2),(24,y+1),(17,y+2)],1)
    line([(9,y),(14,y+1)],0);line([(22,y),(17,y+1)],0)
  for x,y in [(7,23),(24,23),(11,7),(20,7)]:d.point((x,y),0)
 elif theme=='Flint':
  if z==0:
   poly([(8,23),(9,17),(11,13),(13,16),(16,8),(19,13),(20,17),(23,14),(24,21),(21,25),(11,25)],1)
   poly([(13,24),(12,20),(16,14),(20,20),(19,24)],0)
  else:
   poly([(7,23),(10,16),(14,10),(16,15),(21,10),(24,22),(19,25),(11,25)],1)
   line([(11,20),(14,13),(16,15),(18,19),(21,15)],0)
   poly([(10,24),(15,20),(18,20),(22,24)],0)
  for x,y in [(8,10),(23,9),(9,14),(22,13),(12,7),(19,7)]:d.point((x,y),0)
 elif theme=='Veil':
  if z==0:
   d.ellipse((9,8,22,22),fill=1,outline=3)
   d.ellipse((13,7,23,18),fill=2)
   d.arc((9,8,22,22),90,250,fill=0,width=1)
   for x,y in [(7,16),(24,12),(22,24),(9,24)]:
    line([(x-1,y),(x+1,y)],0);line([(x,y-1),(x,y+1)],0)
  else:
   poly([(16,7),(18,13),(24,16),(18,18),(16,25),(13,18),(7,16),(13,13)],1)
   line([(16,10),(16,22)],0);line([(10,16),(22,16)],0)
   for x,y in [(8,9),(23,10),(9,23),(23,23)]:d.point((x,y),0)
 elif theme=='Halden':
  if z==0:
   for y in (13,19,25):
    pts=[(6,y),(9,y-3),(12,y-3),(16,y),(20,y+1),(23,y-2),(25,y-3)]
    line(pts,1,2);line([(x,yy-1)for x,yy in pts],0)
   d.ellipse((13,7,18,12),fill=0)
  else:
   poly([(7,16),(12,12),(19,12),(23,16),(19,19),(12,19)],1)
   poly([(22,16),(25,12),(25,20)],0);d.point((11,15),0)
   line([(7,23),(11,21),(15,23),(20,24),(25,21)],0)
   line([(7,10),(11,8),(15,10),(20,11),(24,8)],1)
 # visible original masonry sill below the glass.
 d.rectangle((2,27,29,28),fill=0);d.rectangle((1,29,30,29),fill=2);d.rectangle((1,30,30,31),fill=3)
 if variant>=2:im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
 return im
def tile(im,x,y):
 return {'inks':'5555','rows':[''.join(str(im.getpixel((xx,yy)))for xx in range(x,x+16)) for yy in range(y,y+16)]}
def run():
 p=argparse.ArgumentParser();p.add_argument('--proof',type=Path,required=True);args=p.parse_args();args.proof.mkdir(exist_ok=True)
 lay=H/'layout.json';art=H/'art.json';plans=json.loads(lay.read_text());a=json.loads(art.read_text());receipt={}
 old=json.loads((H.parent.parent/'revisions/rooms-v01/league-lobby.json').read_text())
 # proof starts from source and historical renderer's own matched exact map.
 for room in plans:
  if room['id'] not in ROOMS:continue
  theme=ROOMS[room['id']];w=room['width'];cols=w*2;used=[]
  pal=copy.deepcopy(a['palettes']['arena'+theme+'Hall']);pal[5]=sum((list(v)for v in RAMPS[theme]),[]);newpal='arenaE4Glazed'+theme
  a['palettes'][newpal]=pal
  starts=[x for x in range(cols-1) if all(room['cells'][cols+xx]==f'arena{theme}002' for xx in (x,x+1))]
  assert len(starts)==4,(theme,starts)
  for i,x in enumerate(starts):
   pane=create(theme,i);pane.save(args.proof/f'{theme}-pane-{i}.png')
   for dy in range(2):
    for dx in range(2):
     tx=x+dx;ty=1+dy;index=ty*cols+tx;before=room['cells'][index]
     assert room['blocks'][ty//2*w+tx//2]==0
     assert before==(f'arena{theme}002' if dy==0 else f'elyHallGlass03|arena{theme}Hall')
     assert str(index) not in room['dynamic']
     key=f'arenaE4Glazed{theme}{i}_{dx}_{dy}';a['tiles'][key]=tile(pane,dx*16,dy*16);room['cells'][index]=key+'|'+newpal;used.append([tx,ty,before,key+'|'+newpal])
  receipt[room['id']]=used
 lay.write_text(json.dumps(plans,indent=2)+'\n');art.write_text(json.dumps(a,indent=2)+'\n')
 (args.proof/'exact-ownership.json').write_text(json.dumps(receipt,indent=2)+'\n')
if __name__=='__main__':run()
