"""2D-only projected tournament furniture and court inlay. Derive exact
native preimage layout from the installed Cup bank authoring algorithm."""
from pathlib import Path
import json,hashlib,math
from PIL import Image,ImageDraw
H=Path(__file__).resolve().parent;src=json.loads((H.parent/'champion-cup-v01/architecture.json').read_text())
W,HPIX=448,320
ROOMS={1:'MnChampionTrials',2:'MnChampionFinal'}
def raw(room):
 # Matches Art::new stable insertion order, 4 native glyphs per cell.
 seen={};cells=[]
 for t in room['tiles']:
  ids=[]
  for q in range(4):
   rows=tuple(row[(q%2)*8:(q%2+1)*8] for row in t['rows'][(q//2)*8:(q//2+1)*8]);key=(t['palette'],rows)
   if key not in seen:seen[key]=len(seen)
   ids.append(seen[key])
  cells.append((ids,t['footing']))
 layout=[];blocks=[]
 def block(ids):
  out=[0]*16;roles=[]
  for q,i in enumerate(ids):
   keys,foot=cells[i];off=q//2*8+q%2*2
   for j,p in enumerate((0,1,4,5)):out[off+p]=keys[j]
   roles.append(foot)
  k=(tuple(out),tuple(roles))
  if k not in layout:layout.append(k)
  return layout.index(k)
 assert block([room['border']]*4)==0
 for y in range(0,20,2):
  for x in range(0,28,2):blocks.append(block([room['grid'][y+yy][x+xx] for yy,xx in ((0,0),(0,1),(1,0),(1,1))]))
 return blocks,[n for l,r in layout for n in l],len(seen)
def octagon(cx,cy,r):
 k=round(r*.4142)
 return [(cx-k,cy-r),(cx+k,cy-r),(cx+r,cy-k),(cx+r,cy+k),(cx+k,cy+r),(cx-k,cy+r),(cx-r,cy+k),(cx-r,cy-k)]
def star(d,cx,cy,r):
 p=[(cx,cy-r),(cx+4,cy-5),(cx+r,cy),(cx+4,cy+5),(cx,cy+r),(cx-4,cy+5),(cx-r,cy),(cx-4,cy-5)]
 d.polygon(p,fill=1,outline=3)
 d.line([(cx,cy-r+2),(cx,cy+r-2)],fill=0);d.line([(cx-r+2,cy),(cx+r-2,cy)],fill=0)
 d.ellipse((cx-3,cy-3,cx+3,cy+3),fill=0,outline=3)
def draw_final(im):
 d=ImageDraw.Draw(im)
 # The tournament's brass inlaid north-star seal is lower than the existing
 # trainer. It reads as flush flooring, not an obstacle or another door.
 cx,cy=224,160
 d.line(octagon(cx,cy,42)+[octagon(cx,cy,42)[0]],fill=3,width=2)
 d.line(octagon(cx,cy,40)+[octagon(cx,cy,40)[0]],fill=1,width=2)
 d.line(octagon(cx,cy,36)+[octagon(cx,cy,36)[0]],fill=1)
 d.ellipse((cx-28,cy-28,cx+28,cy+28),outline=1,width=1)
 d.ellipse((cx-24,cy-24,cx+24,cy+24),outline=3,width=1)
 star(d,cx,cy,22)
 for x,y in [(cx-34,cy),(cx+34,cy),(cx,cy-34),(cx,cy+34)]:
  d.polygon([(x,y-3),(x+3,y),(x,y+3),(x-3,y)],outline=1,fill=2)
 # Narrow decorative inset line wings and joined etched corners.
 for x in (128,319):
  d.line((x,120,x,200),fill=1)
  d.line((x-6,128,x-6,192),fill=3)
  for y in (128,192):d.polygon([(x,y-4),(x+4,y),(x,y+4),(x-4,y)],fill=1)
def draw_trials(im):
 d=ImageDraw.Draw(im)
 for i,cx in enumerate((112,224,336)):
  cy=164
  d.line(octagon(cx,cy,25)+[octagon(cx,cy,25)[0]],fill=3,width=2)
  d.line(octagon(cx,cy,23)+[octagon(cx,cy,23)[0]],fill=1,width=1)
  d.ellipse((cx-18,cy-18,cx+18,cy+18),outline=1)
  # I, II, III are inlaid tournament round numerals, not gameplay labels.
  for j in range(i+1):
   xx=cx+int((j-i/2)*6)
   d.rectangle((xx-1,cy-9,xx+1,cy+9),fill=0)
   d.line((xx-2,cy-9,xx+2,cy-9),fill=0);d.line((xx-2,cy+9,xx+2,cy+9),fill=1)
  for x,y in [(cx-20,cy),(cx+20,cy)]:d.point((x,y),0)
def bench(im,x,y):
 d=ImageDraw.Draw(im)
 # Original 48x32 counter footprint: three actual seats with a low bronze
 # rail and lifted upholstered cushion edge, never into the walking lane.
 d.rectangle((x,y,x+47,y+31),fill=3)
 d.rectangle((x+1,y+2,x+46,y+29),fill=1)
 d.line((x+2,y+2,x+45,y+2),fill=0)
 for i in range(3):
  xx=x+i*16
  d.rectangle((xx+2,y+5,xx+13,y+21),fill=3)
  d.rectangle((xx+3,y+6,xx+12,y+13),fill=2)
  d.line((xx+4,y+7,xx+11,y+7),fill=1)
  d.rectangle((xx+2,y+15,xx+13,y+21),fill=2)
  d.line((xx+3,y+15,xx+12,y+15),fill=1)
  d.rectangle((xx+6,y+24,xx+8,y+28),fill=3)
  d.point((xx+2,y+23),0);d.point((xx+13,y+23),0)
 d.rectangle((x+1,y+29,x+46,y+30),fill=2)
def build():
 art={'tiles':{},'palettes':{},'rooms':{}};plans=[]
 # Palette quadruples copied exactly from source native RGB555. Ninth skin
 # palette not permitted; all new drawings use original 8 color slots.
 pal=[[int(c[i:i+2],16)>>3 for c in row.split() for i in (0,2,4)] for row in src['palettes']]
 art['palettes']['cupCourtNative']=pal
 for kind,name in ROOMS.items():
  r=src['rooms'][kind];blocks,layout,glyphs=raw(r);im=Image.new('L',(W,HPIX),2);new=im.copy();selected={}
  for y,row in enumerate(r['grid']):
   for x,n in enumerate(row):
    orig=r['tiles'][n]
    for yy,s in enumerate(orig['rows']):
     for xx,k in enumerate(s):im.putpixel((x*16+xx,y*16+yy),int(k))
    if kind==1 and 6<=y<=12 and 4<=x<=23 and orig['footing']=='FLOOR' and n in (0x34,0x38,0x40,0x42,0x43,0x44,0x45,0x46,0x47):
     selected[x,y]=(n,orig['palette'])
    if kind==2 and 6<=y<=13 and 7<=x<=20 and orig['footing']=='FLOOR' and (n==0x43 or 0x4b<=n<=0x56):
     selected[x,y]=(n,orig['palette'])
  new=im.copy();d=ImageDraw.Draw(new)
  # Remove only the old tiny central art marks from the exact interior pads;
  # preserve existing chamfered perimeter, side fixtures and entrance lane.
  for (x,y),(n,p) in selected.items():
   d.rectangle((16*x,16*y,16*x+15,16*y+15),fill=2)
   for yy in range(16*y,16*y+16):
    for xx in range(16*x,16*x+16):
     if (((xx*73856093)^(yy*19349663)^((xx+yy)*83492791))%151)==0:d.point((xx,yy),1)
  if kind==1:draw_trials(new)
  else:
   draw_final(new)
   for x,y in ((2,5),(23,5),(2,12),(23,12)):
    for yy in range(y,y+2):
     for xx in range(x,x+3):
      n=r['grid'][yy][xx];o=r['tiles'][n];assert o['footing']=='COUNTER' and o['palette']==2
      selected[xx,yy]=(n,2)
    bench(new,x*16,y*16)
  cells=[]
  for (x,y),(n,p) in sorted(selected.items(),key=lambda kv:(kv[0][1],kv[0][0])):
   rows=[''.join(str(new.getpixel((x*16+xx,y*16+yy)))for xx in range(16))for yy in range(16)]
   tile={'inks':str(p)*4,'rows':rows};old=r['tiles'][n]
   if rows==old['rows']:continue
   key='cupCourt'+hashlib.sha256(json.dumps(tile,sort_keys=True).encode()).hexdigest()[:12];art['tiles'][key]=tile
   cells.append({'x':x,'y':y,'tile':key,'source':n,'block':blocks[y//2*14+x//2],'footing':old['footing']})
  plans.append({'map':name,'bank':f'mn_champion_cup_{kind}','blocks':blocks,'layout':layout,'cells':cells})
  print(name,'new cells',len(cells),'native glyphs',glyphs,'native block count',len(layout)//16)
 (H/'art.json').write_text(json.dumps(art,indent=2)+'\n');(H/'plans.json').write_text(json.dumps(plans,indent=2)+'\n')
if __name__=='__main__':build()
