"""Original 16px role-specific household furnishings and quiet material grain.

Keep existing native palette assignments, 16px extent and source edge pixels.
The resolver applies only to exact prior owner drawings in explicit map roles.
"""
from pathlib import Path
import json
HERE=Path(__file__).resolve().parent; ROOT=HERE.parent/'rooms-v01'
PROFILES=('domestic','water','civic','craft','hospitality','garden')
FLOORS=('oakBoard','oakShade','oakJoin','oakShadeJoin','pine','pineLight','ash','ashLight')
WALLS=('dlCrown','dlFront','dlFoot')
SOURCES={}
for f in ROOT.glob('*.json'):SOURCES.update(json.loads(f.read_text()).get('tiles',{}))
class Draw:
 def __init__(self,base):
  t=SOURCES[base];self.p=[list(map(int,s)) for s in t['rows']];self.inks=t['inks']
 def px(self,x,y,v):
  if 0<=x<16 and 0<=y<16:self.p[y][x]=v
 def r(self,x,y,w,h,v):
  for yy in range(y,y+h):
   for xx in range(x,x+w):self.px(xx,yy,v)
 def line(self,x,y,xx,yy,v):
  dx=abs(xx-x);sx=1 if x<xx else -1;dy=-abs(yy-y);sy=1 if y<yy else -1;err=dx+dy
  while True:
   self.px(x,y,v)
   if (x,y)==(xx,yy):break
   e=2*err
   if e>=dy:err+=dy;x+=sx
   if e<=dx:err+=dx;y+=sy
 def oval(self,cx,cy,rx,ry,v):
  for y in range(cy-ry,cy+ry+1):
   for x in range(cx-rx,cx+rx+1):
    if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1:self.px(x,y,v)
 def tile(self):return {'inks':self.inks,'rows':[''.join(map(str,r)) for r in self.p]}
 def handle(self,x,y):self.r(x,y,4,2,3);self.line(x+1,y,x+2,y,0)
 def drawer(self,x,y,w,h):
  self.r(x,y,w,h,1);self.line(x,y,x+w-1,y,0);self.line(x+w-1,y,x+w-1,y+h-1,3);self.handle(x+w//2-2,y+h//2)
 def book(self,x,y,w,h,c):
  self.r(x,y,w,h,c);self.line(x,y,x,y+h-1,3);self.line(x+1,y,x+w-1,y,0)
  if h>4:self.px(x+w-1,y+h-2,2)
 def bowl(self,x,y):
  self.oval(x,y,4,3,3);self.oval(x,y-1,3,2,0);self.r(x-2,y+1,5,1,1)

def chest(profile):
 c=Draw('travelChest')
 # Original blocked chest silhouette remains: old corner/background and
 # foot shadow are retained. Distinct actual lid, fittings and drawer faces.
 c.r(2,2,12,10,1);c.line(2,2,13,2,0);c.line(2,6,13,6,0);c.line(2,7,13,7,3)
 if profile=='domestic':
  c.r(2,1,2,1,2);c.r(12,1,2,1,2);c.r(4,1,8,1,0)
  # Folded quilt atop low linen chest, brass double drawer handles.
  c.r(3,3,10,3,0);c.line(3,4,12,4,2);c.line(5,3,5,5,2);c.line(10,3,10,5,2)
  c.drawer(2,8,6,4);c.drawer(8,8,6,4)
 elif profile=='water':
  # Waterproof portage trunk: reinforced lid ribs, metal corner rivets and
  # two vertical webbing straps fixed to the deep single storage body.
  for x in (4,10):c.r(x,2,2,10,2);c.line(x,2,x,11,3);c.px(x+1,8,0)
  for x,y in ((2,3),(13,3),(2,10),(13,10)):c.px(x,y,0)
  c.handle(6,9)
 elif profile=='civic':
  c.line(2,1,13,1,0);c.line(2,3,13,3,2)
  # Archival index cabinet, with labeled narrow card drawers and flat top.
  c.r(3,3,10,2,0);c.line(4,4,7,4,2);c.line(9,4,11,4,2)
  for y in (8,10):
   c.r(2,y,12,2,2);c.r(3,y,10,1,1)
   for x in (4,9):c.r(x,y,3,1,0)
 elif profile=='craft':
  c.r(5,0,6,2,3);c.r(6,0,4,1,0);c.line(2,2,13,2,2)
  # Workshop toolbox with two sturdy side catches and a real loop handle.
  c.r(5,3,6,2,3);c.r(6,3,4,1,0)
  c.r(2,5,12,2,2);c.line(3,5,12,5,0)
  c.r(3,8,2,3,3);c.px(4,8,0);c.r(11,8,2,3,3);c.px(11,8,0)
  c.r(6,9,4,2,3);c.line(7,9,8,9,0)
 elif profile=='hospitality':
  c.r(2,1,2,2,2);c.r(12,1,2,2,2);c.r(6,0,4,2,3);c.line(7,0,8,0,0)
  # Old travel trunk with luggage bands and an attached baggage label.
  c.r(4,2,2,10,3);c.line(5,2,5,11,0);c.r(10,2,2,10,3);c.line(10,2,10,11,0)
  c.r(6,4,4,2,3);c.line(7,4,8,4,0)
  c.r(7,9,4,2,0);c.px(7,9,3)
 else:
  c.r(2,2,12,2,2);c.line(2,2,13,2,3);c.line(3,3,12,3,0)
  # Slatted seed chest, paper packet labels on its lid and visible corner
  # joints. A simple distinct storage object rather than another trunk.
  for x in (3,6,9):c.r(x,3,3,3,0);c.px(x+1,4,2)
  for y in (8,10):c.line(2,y,13,y,2);c.line(3,y+1,12,y+1,0)
  c.r(2,7,1,5,3);c.r(13,7,1,5,3)
 return c.tile()

def books(profile):
 c=Draw('mixedBooks')
 # Recessed upper shelf and lower face retain their exact full-cell outline.
 c.r(2,4,12,4,3);c.r(2,11,12,3,3);c.line(2,8,13,8,0);c.line(2,14,13,14,2)
 if profile=='domestic':
  c.book(3,4,3,4,1);c.book(7,5,2,3,0);c.book(10,4,3,4,2);c.r(3,11,7,2,1);c.line(4,11,8,11,0);c.r(11,11,2,3,0)
 elif profile=='water':
  # Rolled maps with a brass edge and a tide chronometer.
  c.r(3,4,8,3,0);c.line(4,5,10,5,2);c.oval(11,6,2,2,1);c.px(11,6,0)
  c.book(3,11,3,3,1);c.r(7,12,6,2,0);c.line(8,12,12,12,2)
 elif profile=='civic':
  # Tall sorted monographs and index labels instead of the loose mixed shelf.
  for x,k in [(3,1),(6,0),(9,2),(12,1)]:c.book(x,4,2,4,k)
  c.r(3,11,10,2,1)
  for x in (4,7,10):c.px(x,11,0);c.px(x+1,12,2)
 elif profile=='craft':
  c.r(3,4,5,2,0);c.line(4,5,6,5,2);c.book(9,4,4,4,2)
  c.r(3,11,4,3,1);c.px(5,11,0);c.line(9,13,13,11,0);c.px(12,11,1)
 elif profile=='hospitality':
  # Guest register and upright pamphlets on an open shelf.
  c.r(3,5,7,2,0);c.line(6,5,6,6,2);c.book(11,4,2,4,1)
  c.oval(5,12,2,1,0);c.oval(10,12,2,1,0);c.px(6,12,1);c.px(11,12,1)
 else:
  c.book(3,4,4,4,1);c.book(8,4,4,4,2);c.line(9,5,11,7,0)
  for x in (3,7,11):c.r(x,11,3,3,1);c.px(x+1,11,0);c.px(x+1,12,2)
 return c.tile()

def sideboard(profile):
 c=Draw('sideboard');c.r(2,2,12,5,1);c.line(2,6,13,6,0)
 c.r(2,8,12,6,1);c.line(2,8,13,8,0);c.line(2,13,13,13,3)
 if profile=='domestic':
  c.bowl(6,4);c.r(10,2,3,3,0);c.px(12,3,2);c.drawer(2,8,6,5);c.drawer(8,8,6,5)
 elif profile=='water':
  c.oval(5,4,3,2,3);c.oval(5,4,2,1,0);c.px(5,4,2)
  c.r(10,2,3,4,0);c.r(11,1,1,1,0);c.line(10,5,12,5,3)
  c.r(3,9,10,3,2);c.handle(6,10);c.line(8,8,8,12,3)
 elif profile=='civic':
  c.r(3,2,7,3,0);c.line(4,3,8,3,2);c.r(11,2,3,3,2);c.px(12,2,0)
  for y in (8,11):
   c.r(2,y,12,2,2)
   for x in (3,7,11):c.r(x,y,2,1,0)
 elif profile=='craft':
  c.r(3,2,4,4,2);c.px(4,2,0);c.line(9,5,13,2,0);c.px(12,2,2)
  c.drawer(2,8,12,2);c.r(3,11,10,2,3);c.r(4,11,8,1,1);c.px(8,11,0)
 elif profile=='hospitality':
  for x in (3,8,12):
   c.r(x,3,3,3,0);c.px(x+2,4,1);c.px(x+1,5,3)
  c.r(2,9,6,4,2);c.line(3,9,6,9,0);c.r(9,9,4,4,1);c.handle(9,10)
 else:
  for x in (4,10):
   c.oval(x,3,2,2,3);c.px(x,1,0);c.r(x-1,4,3,2,1)
  for x in (3,7,11):c.r(x,9,3,3,2);c.px(x+1,9,0)
 return c.tile()
def receiver(profile):
 c=Draw('receiver')
 # Existing receiver top, backing, outline and footprint are retained.
 # The lower front panel now reads as different physical receiver designs.
 c.r(2,8,12,5,1);c.line(2,8,13,8,0);c.line(2,12,13,12,2)
 if profile=='domestic':
  c.oval(5,10,2,2,3);c.oval(5,10,1,1,2);c.r(9,9,4,2,0);c.px(10,10,3);c.px(12,11,3)
 elif profile=='water':
  c.r(3,9,6,3,3);c.r(4,9,4,2,0);c.line(5,10,7,10,2)
  c.r(10,8,3,4,2);c.px(11,8,0);c.px(11,11,3);c.px(13,12,0)
 elif profile=='civic':
  c.r(3,9,6,3,2);c.line(4,9,7,9,0)
  for x in (10,12):c.px(x,9,3);c.px(x,11,0)
 elif profile=='craft':
  for x in (3,6,9):c.line(x,9,x,12,3);c.r(x-1,10,3,1,0)
  c.px(12,9,0);c.px(12,12,3)
 elif profile=='hospitality':
  c.r(3,9,7,3,3);c.r(4,9,2,2,0);c.r(7,9,2,2,0);c.px(6,10,1);c.oval(12,10,1,1,2)
 else:
  c.r(3,9,5,3,3);c.r(4,9,3,2,0);c.line(9,11,12,8,0);c.px(12,12,3)
 return c.tile()
def lantern(profile):
 c=Draw('lantern')
 # Leave all neighboring posts, ceiling and lower shadow untouched; only
 # its actual 6×8 hanging-light housing is varied.
 c.r(5,3,6,8,1);c.line(7,3,8,3,3)
 if profile=='domestic':
  c.r(7,4,2,2,3);c.r(6,5,4,2,0);c.r(5,7,6,2,0);c.line(5,9,10,9,3);c.px(7,10,0)
 elif profile=='water':
  c.r(7,4,2,1,3);c.r(6,5,4,4,0);c.line(5,5,5,9,3);c.line(10,5,10,9,3);c.line(6,7,9,7,2);c.line(6,10,9,10,3)
 elif profile=='civic':
  c.r(6,4,4,2,3);c.r(5,6,6,2,0);c.r(6,8,4,2,0);c.px(7,7,2);c.px(8,7,2);c.line(7,10,8,10,3)
 elif profile=='craft':
  c.r(7,4,2,1,3);c.r(6,5,4,1,2);c.r(5,6,6,2,3);c.line(6,8,9,8,0);c.r(7,9,2,1,0)
 elif profile=='hospitality':
  c.r(7,4,2,2,3);c.oval(8,7,3,2,0);c.line(6,9,10,9,2);c.px(8,10,3)
 else:
  c.r(6,4,4,1,3);c.r(5,5,6,4,0);c.line(5,5,10,9,2);c.line(10,5,5,9,2);c.line(6,10,9,10,3)
 return c.tile()
def finish(base,style,phase):
 c=Draw(base)
 # Quiet native material details in the old board interiors only. Keep
 # full edge/board-joint continuity. Each changed tile gets one small mark,
 # not a field of bright speckles.
 if base in FLOORS:
  yy=3+8*(phase%2)
  xx=2+(phase*4+yy//8)%7
  if style=='water':
   # A slightly dark curved grain scar, occasional pale worn end.
   for dx in range(4):
    y=yy+(1 if dx==0 or dx==3 else 0)
    if c.p[y][xx+dx]==1:c.px(xx+dx,y,2)
   if phase==2 and c.p[yy+2][xx+2]==1:c.px(xx+2,yy+2,0)
  elif style=='civic':
   # Refined diagonal joint of a fitted board. Lower contrast in the
   # grain; the beautiful local palette and actual plank seams survive.
   for dx in range(3):
    y=yy+(dx//2)
    if c.p[y][xx+dx]==1:c.px(xx+dx,y,2)
  else:
   for dx in range(3):
    if c.p[yy][xx+dx]==1:c.px(xx+dx,yy,2)
   if phase==2 and c.p[yy+1][xx+1]==1:c.px(xx+1,yy+1,0)
 else:
  # Existing dark trim gets a short warm moulding inset in civic rooms,
  # or weathered wood joint in shore/workshop rooms. No new geometry.
  yy=4 if phase%2==0 else 11;xx=3+phase*3
  for dx in range(4):
   if c.p[yy][xx+dx]==1:c.px(xx+dx,yy,0 if style=='civic' else 2)
  if style=='civic' and c.p[yy+1][xx+1]==1:c.px(xx+1,yy+1,2)
  if style=='water' and c.p[yy+1][xx+1]==1:c.px(xx+1,yy+1,0)
 return c.tile()
def main():
 out={}
 for p in PROFILES:
  for family,fun in [('travelChest',chest),('mixedBooks',books),('sideboard',sideboard),('receiver',receiver),('lantern',lantern)]:
   out[f'hv_{family}_{p}']=fun(p)
 for base in FLOORS+WALLS:
  for style in ('domestic','water','civic'):
   for phase in range(3):out[f'hv_{base}_{style}_{phase}']=finish(base,style,phase)
 (HERE/'art.json').write_text(json.dumps({'palettes':{},'tiles':out,'rooms':{}},indent=1)+'\n')
 print('authored tile patterns',len(out))
if __name__=='__main__':main()
