"""Modern Grand Marais keeper quarters. Native steel harbor building, not
Split Rock's historical domestic station. Preserve all staircase owners."""
from pathlib import Path
import json,hashlib,importlib.util,argparse,math
H=Path(__file__).resolve().parent; W=256; HEIGHT=192; PAL='lmMaraisQuartersRefined';MAP='MnGrandMaraisLighthouseQuarters'
spec=importlib.util.spec_from_file_location('deck',H/'split-rock-lantern-deck.py')
lib=importlib.util.module_from_spec(spec);spec.loader.exec_module(lib);lib.W=W;lib.H=HEIGHT
Canvas=lib.Canvas
PALETTES=[
 [30,30,29,20,23,25,10,14,18,4,7,10], # steel
 [27,19,14,22,13,10,14,7,6,4,7,10], # timber
 [31,30,27,20,26,26,10,17,18,4,8,11], # marine furnishings
 [31,30,28,20,26,30,10,18,23,4,8,12], # Superior glazing
 [31,29,21,22,15,10,14,9,7,6,5,7], # brass and wood
 [30,30,23,15,23,20,8,15,15,4,8,9], # linen / teal rug
 [31,30,20,22,24,16,11,17,16,4,7,9], # charts
 [31,27,15,25,18,8,15,11,7,4,7,10], # safety
]
def block(r,x,y):return r['blocks'][y//32*8+x//32]
def box(c,x,y,w,h,p):
 c.palette(x,y,w,h,p);c.rect(x,y,w,h,3);c.rect(x+1,y+1,w-2,h-2,2);c.line(x+1,y+1,x+w-2,y+1,0)
def floor(r,c,x,y):
 c.palette(x,y,16,16,1)
 for yy in range(y,y+16):
  for xx in range(x,x+16):
   if yy%8==0:c.px(xx,yy,2)
   elif yy%8==1:c.px(xx,yy,0)
   elif (xx+(yy//8%3)*13)%40==0:c.px(xx,yy,2)
   else:c.px(xx,yy,2 if (xx*23+yy*17)%97==0 else 1)
def window(c):
 x,y,w,h=64,0,112,32
 box(c,x,y,w,h,0);lib.glazing(c,x,y,w,h)
 # Grand Marais harbor: long natural breakwater, mast against blue Superior.
 c.palette(x+8,8,96,16,3)
 c.rect(x+8,9,96,13,1)
 for xx in range(x+8,x+104):
  yy=16+round(math.sin(xx/13))
  c.px(xx,yy,2);c.px(xx,yy+1,2)
 for xx in range(x+8,x+44):c.rect(xx,21+(xx//9)%2,1,2,3)
 for xx in range(x+75,x+103):c.rect(xx,22-(xx//8)%2,1,2,3)
 c.line(x+62,11,x+62,22,0);c.line(x+62,13,x+69,19,0);c.line(x+56,23,x+70,23,3)
 for xx in (x+12,x+36,x+60,x+84,x+100):
  c.rect(xx,5,2,21,3);c.line(xx,5,xx,25,2)
 c.rect(x+2,27,w-4,3,2);c.line(x+4,27,x+w-5,27,0)
def berth(c,x,y):
 box(c,x,y,32,32,2)
 c.rect(x+3,y+3,26,25,3);c.rect(x+4,y+4,24,23,1)
 c.palette(x,y,32,8,2);c.rect(x+5,y+4,22,3,0)
 c.palette(x,y+8,32,16,5)
 c.rect(x+5,y+9,22,15,1);c.rect(x+5,y+9,22,6,0)
 c.line(x+6,y+14,x+26,y+14,2)
 for yy in range(y+17,y+24,3):
  c.line(x+6,yy,x+26,yy,2)
 for xx in range(x+8,x+26,5):c.line(xx,y+16,xx,y+24,2)
 c.palette(x,y+24,32,8,2);c.rect(x+4,y+25,24,3,2);c.line(x+5,y+25,x+27,y+25,0)
 c.rect(x+2,y+27,3,4,3);c.rect(x+27,y+27,3,4,3)
def galley(c,x,y):
 box(c,x,y,32,32,0)
 c.rect(x+2,y+3,28,10,1);c.line(x+2,y+4,x+29,y+4,0)
 # two recessed burners, a kettle and hot plate, physically coherent cabinet doors
 c.palette(x,y,16,16,2);c.ellipse(x+7,y+8,4,2,3);c.ellipse(x+7,y+8,2,1,0)
 c.palette(x+16,y,16,16,4);c.ellipse(x+23,y+9,5,3,3);c.ellipse(x+23,y+7,4,3,0);c.px(x+23,y+3,2);c.line(x+27,y+7,x+30,y+4,0)
 c.palette(x,y+16,32,16,0);c.rect(x+2,y+14,28,3,3)
 for xx in (x+3,x+17):
  c.rect(xx,y+18,12,11,1);c.line(xx,y+18,xx+11,y+18,0);c.rect(xx+8,y+21,2,2,3);c.line(xx+1,y+19,xx+1,y+27,2);c.line(xx+10,y+20,xx+10,y+27,2);c.px(xx+1,y+27,0)
def locker(c,x,y):
 box(c,x,y,32,32,0)
 c.rect(x+2,y+3,28,26,1);c.line(x+15,y+3,x+15,y+28,3)
 for xx in (x+3,x+17):
  c.rect(xx,y+4,12,10,2)
  for yy in (y+5,y+7,y+9,y+11):c.line(xx+1,yy,xx+10,yy,3)
  c.rect(xx+1,y+16,10,10,1);c.line(xx+1,y+16,xx+10,y+16,0);c.rect(xx+8,y+20,2,3,3)
 # Safety gear clipped inside left locker display niche (not a new item).
 c.palette(x,y+16,16,16,7);c.rect(x+4,y+18,10,10,3)
 c.rect(x+6,y+20,6,7,1);c.rect(x+4,y+21,3,4,1);c.rect(x+11,y+21,3,4,1);c.line(x+6,y+22,x+11,y+22,0)
def desk(c,x,y):
 box(c,x,y,32,32,0)
 c.palette(x,y,32,16,4);c.rect(x+2,y+4,28,11,1);c.line(x+2,y+4,x+29,y+4,0)
 c.palette(x,y,16,16,6)
 c.rect(x+3,y+5,13,8,0);c.line(x+8,y+5,x+8,y+12,2)
 c.line(x+3,y+7,x+7,y+8,2);c.line(x+9,y+9,x+15,y+6,3)
 c.px(x+13,y+6,1);c.line(x+3,y+11,x+6,y+11,1)
 c.palette(x+16,y,16,16,2);c.rect(x+18,y+5,12,8,3);c.rect(x+19,y+6,10,5,1)
 c.line(x+20,y+8,x+22,y+7,0);c.line(x+22,y+7,x+27,y+9,0);c.px(x+23,y+12,0)
 c.palette(x,y+16,32,16,0)
 c.rect(x+2,y+15,28,3,3);c.rect(x+3,y+19,26,11,1);c.line(x+3,y+19,x+28,y+19,0)
 for yy in (y+23,y+27):c.line(x+5,yy,x+26,yy,2);c.rect(x+14,yy-1,4,1,3)
def vent(c,x,y):
 box(c,x,y,32,32,0);c.rect(x+3,y+3,26,25,1)
 for yy in range(y+6,y+23,3):c.line(x+5,yy,x+26,yy,3);c.line(x+5,yy+1,x+26,yy+1,0)
 c.rect(x+21,y+24,5,2,2);c.px(x+24,y+24,0)
def mat(c):
 x,y,w,h=96,128,64,32
 c.palette(x,y,w,h,5);c.rect(x,y,w,h,2);c.rect(x+2,y+2,w-4,h-4,1)
 c.line(x+3,y+3,x+w-4,y+3,0);c.line(x+3,y+h-4,x+w-4,y+h-4,0)
 for xx in range(x+4,x+w-3,4):c.px(xx,y+1,0);c.px(xx,y+h-2,0)
 for xx in range(x+7,x+w-6,8):c.line(xx,y+5,xx,y+h-6,2)
 c.line(x+32,y+8,x+32,y+23,0);c.line(x+25,y+16,x+39,y+16,0)
 c.line(x+32,y+6,x+29,y+11,0);c.line(x+32,y+6,x+35,y+11,0)
def main():
 p=argparse.ArgumentParser();p.add_argument('--proof',type=Path,required=True);a=p.parse_args();a.proof.mkdir(exist_ok=True)
 plan=H/'rooms.json';art=H/'room-art.json';r=json.loads(plan.read_text());assets=json.loads(art.read_text());room=next(v for v in r if v['id']==MAP)
 assert (room['width'],room['height'],room['bank'])==(8,6,'lighthouse')
 c=Canvas();cells={}
 def own(x,y,w,h,expected,fn):
  for yy in range(y//16,(y+h)//16):
   for xx in range(x//16,(x+w)//16):
    old=room['draw'][yy*16+xx]
    assert block(room,xx*16,yy*16) in expected and not old.startswith('lmMaraisQuarters'),(xx,yy,old)
    assert (xx,yy) not in cells
    cells[xx,yy]=old
  fn()
 for y in range(12):
  for x in range(16):
   if block(room,x*16,y*16)==39 and not(6<=x<=9 and y in (8,9)):
    own(x*16,y*16,16,16,{39},lambda x=x,y=y:floor(room,c,x*16,y*16))
 own(64,0,112,32,{41,62},lambda:window(c))
 for x,y,fn in [(48,64,berth),(160,64,galley),(192,64,locker),(160,128,desk),(64,128,vent)]:
  own(x,y,32,32,{62},lambda x=x,y=y,fn=fn:fn(c,x,y))
 own(96,128,64,32,{39},lambda:mat(c))
 assets['palettes'][PAL]=PALETTES
 out=[]
 for (x,y),before in cells.items():
  assert not(y in (2,3) and x in (2,3,12,13))
  tile=c.tile(x*16,y*16);key='lmMaraisQuarters'+hashlib.sha256(json.dumps(tile,sort_keys=True).encode()).hexdigest()[:12]
  assets['tiles'][key]=tile;new=key+'|'+PAL;room['draw'][y*16+x]=new;out.append([x,y,before,new])
 # The original visible steel shell remains exactly where the authored wall
 # exists. Give the large enamel plates recessed corner screws and split
 # joints. Never replace the void, the dark rim, signs, stairs or floor.
 for y in range(12):
  for x in range(16):
   if (x,y) in cells or (y in (2,3) and x in (2,3,12,13)) or block(room,x*16,y*16)!=62:continue
   before=room['draw'][y*16+x]
   key,p=before.split('|')
   if p!='lmMaraisKeepersDesign':continue
   old=assets['tiles'][key];rows=[list(v) for v in old['rows']]
   if sum(old['inks'][yy//8*2+xx//8] in '12' and rows[yy][xx]=='1' for yy in range(16) for xx in range(16))<70:continue
   for yy in range(2,14):
    for xx in range(2,14):
     ink=old['inks'][yy//8*2+xx//8]
     if ink not in '12' or rows[yy][xx]!='1':continue
     # Clean panels, three pixels of recessed metallic seam and screw, not
     # across silhouette edges. The original material color is untouched.
     if (xx,yy) in ((3,3),(12,3),(3,12),(12,12)):rows[yy][xx]='2'
     elif (xx,yy) in ((3,4),(12,4),(3,13),(12,13)):rows[yy][xx]='0'
     elif yy==10 and (x+y)%3==0:rows[yy][xx]='2'
   tile={'inks':old['inks'],'rows':[''.join(v) for v in rows]}
   if tile==old:continue
   key='lmMaraisQuartersWall'+hashlib.sha256(json.dumps(tile,sort_keys=True).encode()).hexdigest()[:12]
   assets['tiles'][key]=tile;new=key+'|'+p;room['draw'][y*16+x]=new;out.append([x,y,before,new])
 art.write_text(json.dumps(assets,indent=1)+'\n');plan.write_text(json.dumps(r,indent=1)+'\n')
 (a.proof/'exact-ownership.json').write_text(json.dumps(out,indent=2))
if __name__=='__main__':main()
