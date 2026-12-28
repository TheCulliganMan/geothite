"""Original historic Split Rock lantern deck on its exact existing 16x14 plan.
Native 16px art, eight 4-ink palettes split in 8px quadrants, no new metatile
or interaction. Whole-room preview is the same checked-in pixels only.
"""
from pathlib import Path
import argparse, hashlib, importlib.util, json, math, struct, zlib
HERE=Path(__file__).resolve().parent
PLAN=HERE/'rooms.json'; ART=HERE/'room-art.json'; ROOM='MnR11SplitRockLighthouseLantern'; PAL='lmSplitRockLanternDeck'
W,H=256,224
# Cast iron, pale ashlar, polished steel deck, Superior glass, brass, shaded
# iron deck, copper mullions, prismatic glass. Ordered light to dark.
PALETTES=[
 [27,27,23, 17,19,19, 9,12,14, 3,5,8],
 [30,28,23, 24,23,19, 18,18,15, 10,12,12],
 [23,25,24, 20,22,21, 16,18,18, 11,14,15],
 [31,31,28, 16,25,28, 6,16,22, 3,7,11],
 [31,27,15, 24,17,8, 15,10,5, 5,5,6],
 [22,24,22, 19,21,20, 16,18,18, 11,14,15],
 [31,29,22, 15,19,12, 8,11,8, 5,5,6],
 [31,31,25, 25,30,28, 10,18,18, 4,7,10],
]
# The historical lens was already a location-specific original. Preserve the
# existing curved prism/blue face artwork; refine its mounting and nearby deck.
sp=importlib.util.spec_from_file_location('fresnel',HERE/'split-rock-fresnel.py');fr=importlib.util.module_from_spec(sp);sp.loader.exec_module(fr)

class Canvas:
 def __init__(self):
  self.p=[[1]*W for _ in range(H)];self.ink=[[5]*(W//8) for _ in range(H//8)]
 def px(self,x,y,v):
  if 0<=x<W and 0<=y<H:self.p[y][x]=v
 def palette(self,x,y,w,h,c):
  assert not (x%8 or y%8 or w%8 or h%8)
  for yy in range(y//8,(y+h)//8):
   for xx in range(x//8,(x+w)//8):self.ink[yy][xx]=c
 def rect(self,x,y,w,h,v):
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
 def ellipse(self,cx,cy,rx,ry,v):
  for y in range(cy-ry,cy+ry+1):
   for x in range(cx-rx,cx+rx+1):
    if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1:self.px(x,y,v)
 def ring(self,cx,cy,rx,ry,v,t=1):
  for y in range(cy-ry,cy+ry+1):
   for x in range(cx-rx,cx+rx+1):
    if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1 and ((x-cx)/max(1,rx-t))**2+((y-cy)/max(1,ry-t))**2>=1:self.px(x,y,v)
 def tile(self,x,y):
  return {'inks':''.join(str(self.ink[y//8+i][x//8+j]) for i in range(2) for j in range(2)), 'rows':[''.join(map(str,row[x:x+16])) for row in self.p[y:y+16]]}
 def old(self,a,draw,x,y):
  tile,pal=draw.split('|');t=a['tiles'][tile]
  for j,row in enumerate(t['rows']):
   for i,v in enumerate(row):self.px(x+i,y+j,int(v))
  for j in range(2):
   for i in range(2):self.ink[y//8+j][x//8+i]=int(t['inks'][j*2+i])

# Exact block ownership; 0x27 is plain deck FLOOR, old stairs are 0x09.
# All added visible equipment must fit inside 0x3e's existing wall/blocked
# footprint. Window face art remains in the original upper wall row 0x29.
def at(room,x,y):return room['blocks'][(y//32)*8+x//32]
def floor(room,x,y):return at(room,x,y)==0x27

def ashlar(c,x,y,w,h):
 c.palette(x,y,w,h,1);c.rect(x,y,w,h,1)
 for yy in range(y,y+h):
  if yy%12==0:c.rect(x,yy,w,1,3)
  elif yy%12==1:c.rect(x,yy,w,1,0)
  else:
   for xx in range(x,x+w):
    if (xx+((yy//12)%2)*12)%24==0:c.px(xx,yy,2)
    elif (xx*29+yy*17)%137==0:c.px(xx,yy,0)

def glazing(c,x,y,w,h):
 assert not any(q%8 for q in (x,y,w,h))
 c.palette(x,y,w,h,3);c.rect(x,y,w,h,3)
 # Deep riveted cap and sill leave the original window footprint unchanged.
 c.palette(x,y,w,8,0);c.palette(x,y+h-8,w,8,0)
 c.rect(x+1,y+1,w-2,5,2);c.line(x+2,y+1,x+w-3,y+1,0);c.line(x+1,y+5,x+w-2,y+5,3)
 c.rect(x+3,y+7,w-6,h-15,1)
 horizon=y+h//2+1
 c.rect(x+3,horizon,w-6,y+h-8-horizon,2)
 # Uneven far shoreline and water horizon, not a flat blue office window.
 for xx in range(x+3,x+w-3):
  q=(xx-x)//5;land=horizon-1+round(1.6*math.sin(q*1.37)+0.8*math.sin(q*.67))
  c.px(xx,land,2)
  if (xx-x)%7<4:c.px(xx,horizon+1,0)
 for i in range(max(2,w//14)):
  xx=x+4+(i*17)%(max(1,w-9));yy=horizon+3+(i*3)%(max(1,y+h-11-horizon))
  c.line(xx,yy,min(x+w-5,xx+3+i%4),yy,1)
 # Tall panes read as real faceted lantern glass. Deep steel rib, narrow
 # glint, a diagonal reflection in each bay, and little join/bearing plates.
 cols=list(range(x+4,x+w-3,24))
 for i,xx in enumerate(cols):
  if i:
   c.rect(xx,y+6,3,h-12,3);c.line(xx+1,y+7,xx+1,y+h-8,2)
  bend=min(x+w-5,xx+11)
  if bend>xx+3:
   c.line(xx+3,y+9+i%3,bend,min(y+h-10,y+13+(i%3)*2),0)
   if h>32:c.line(xx+2,y+25,bend,y+36,2)
 # Side glazing is subdivided by structural horizontal mullions, while the
 # long upper gallery facade retains the actual panoramic horizon.
 if h>=56:
  for yy in [y+22,y+42]:
   c.rect(x+2,yy,w-4,3,3);c.line(x+3,yy+1,x+w-4,yy+1,2)
   c.px(x+3,yy+1,0);c.px(x+w-4,yy+1,0)
 c.rect(x,y+6,3,h-12,3);c.rect(x+w-3,y+6,3,h-12,3)
 c.rect(x+2,y+h-8,w-4,3,2);c.line(x+2,y+h-8,x+w-3,y+h-8,0)
 c.rect(x+1,y+h-5,w-2,2,3);c.rect(x+2,y+h-3,w-4,1,1)
 for xx in range(x+5,x+w-3,12):
  c.rect(xx,y+3,2,2,3);c.px(xx,y+3,0)
  c.rect(xx,y+h-5,2,2,3);c.px(xx,y+h-5,0)

def beam(c,x,y,w,h):
 c.palette(x,y,w,h,0);c.rect(x,y,w,h,2)
 c.rect(x,y,2,h,3);c.rect(x+w-2,y,2,h,3);c.rect(x+2,y,1,h,0)
 for yy in range(y+5,y+h-1,13):
  c.rect(x+w//2,yy,2,2,3);c.px(x+w//2,yy,0)
 # Bolted splices/angle brackets are visibly distinct from the long upright.
 for yy in range(y+16,y+h-3,32):
  c.rect(x,yy,w,3,3);c.line(x+1,yy,x+w-2,yy,1)
  c.px(x+2,yy+1,0);c.px(x+w-3,yy+1,0)


def cabinet(c,x,y,kind):
 # All three working areas retain their exact 32x32 blocked courses. The
 # front is a shadowed joinery face with actual handles, not a yellow slab.
 c.palette(x,y,32,32,4);c.rect(x,y,32,32,3)
 c.rect(x+1,y+2,30,26,2);c.rect(x+2,y+2,28,8,1)
 c.line(x+2,y+2,x+29,y+2,0);c.rect(x+2,y+11,28,2,3)
 c.rect(x+3,y+14,26,1,0);c.rect(x+3,y+15,26,13,2)
 for xx in [x+4,x+17]:
  c.rect(xx,y+16,11,10,1);c.line(xx,y+16,xx+10,y+16,0);c.line(xx+10,y+16,xx+10,y+25,3)
  c.line(xx+1,y+19,xx+8,y+19,2);c.line(xx+1,y+23,xx+8,y+23,2)
  c.rect(xx+3,y+21,5,2,3);c.line(xx+4,y+21,xx+6,y+21,0)
 c.rect(x+2,y+28,28,2,3);c.rect(x+3,y+30,5,1,2);c.rect(x+24,y+30,5,1,2)
 if kind=='chart':
  # Real folded cream chart, ink shoreline/soundings, brass dividers and
  # polished keeper's lamp on the warm teak top; the chart is not a sign.
  c.palette(x,y,16,16,1);c.rect(x+2,y+2,14,10,0);c.line(x+2,y+11,x+15,y+11,2)
  c.line(x+4,y+3,x+4,y+10,1);c.line(x+9,y+3,x+9,y+10,1)
  c.line(x+4,y+8,x+7,y+6,3);c.line(x+7,y+6,x+10,y+8,3);c.line(x+10,y+8,x+14,y+5,3)
  for xx,yy in [(6,5),(8,9),(12,7),(13,4),(5,10)]:c.px(x+xx,y+yy,2)
  c.line(x+11,y+9,x+14,y+10,3)
  c.palette(x+16,y,16,16,4);c.ellipse(x+24,y+9,5,3,3);c.ellipse(x+24,y+8,4,2,1)
  c.rect(x+23,y+4,3,5,2);c.ellipse(x+24,y+3,4,3,0);c.px(x+24,y+3,1)
  c.line(x+21,y+4,x+22,y+7,3);c.line(x+27,y+4,x+26,y+7,3)
 elif kind=='oil':
  c.palette(x,y,32,16,0);c.rect(x+2,y+2,28,11,2);c.line(x+2,y+2,x+29,y+2,0)
  # Three distinct bottles/cans in a recessed rack with brass retaining bar.
  c.rect(x+4,y+5,6,7,3);c.rect(x+5,y+6,4,4,1);c.rect(x+6,y+3,2,2,0);c.line(x+6,y+7,x+6,y+9,0)
  c.rect(x+13,y+4,7,8,3);c.rect(x+14,y+5,5,5,1);c.rect(x+15,y+2,3,2,0);c.px(x+18,y+3,1)
  c.rect(x+23,y+6,5,6,3);c.rect(x+24,y+7,3,3,0);c.px(x+25,y+5,0)
  c.line(x+2,y+11,x+29,y+11,3);c.line(x+3,y+12,x+28,y+12,1)
 else:
  c.palette(x,y,32,16,0);c.rect(x+2,y+2,28,11,2);c.line(x+2,y+2,x+29,y+2,0)
  c.palette(x,y,16,16,4);c.ellipse(x+8,y+7,6,5,3);c.ellipse(x+8,y+7,4,3,0)
  for xx,yy in [(8,4),(8,10),(5,7),(11,7)]:c.px(x+xx,y+yy,2)
  c.px(x+8,y+6,3);c.line(x+8,y+7,x+11,y+5,3)
  c.palette(x+16,y,16,16,0);c.rect(x+18,y+4,10,7,3);c.rect(x+19,y+5,8,5,1)
  for yy in [y+6,y+8]:c.line(x+20,yy,x+24,yy,2)
  c.px(x+26,y+6,0);c.px(x+26,y+8,3)


def wall_drive(c,x,y,kind):
 # Original wall-course iron housing with a brass winding dial and three
 # secured tools. This depicts maintenance equipment without a new event.
 c.palette(x,y,16,24,0);c.rect(x,y,16,24,3);c.rect(x+1,y+1,14,22,2)
 c.palette(x,y,16,16,4);c.ellipse(x+8,y+7,6,6,3);c.ellipse(x+8,y+7,4,4,1)
 c.ring(x+8,y+7,4,4,0,1);c.line(x+8,y+7,x+11,y+5,3);c.px(x+8,y+7,0)
 c.palette(x,y+16,16,8,0);c.rect(x+2,y+17,12,5,3)
 if kind=='winding':
  # Separately keyed winding wheel with brass spokes and three tool hooks.
  for i in range(6):
   a=i*math.pi/3;xx=round(x+8+5*math.cos(a));yy=round(y+7+5*math.sin(a));c.px(xx,yy,0)
  for xx in [x+4,x+8,x+11]:c.line(xx,y+18,xx,y+21,0);c.px(xx+1,y+19,1)
 else:
  # Pressure/temperature panel, two separate glass readings and retaining
  # screws. It is not another identical handwheel.
  c.palette(x,y,16,16,3);c.ellipse(x+8,y+7,6,6,3);c.ellipse(x+8,y+7,4,4,1)
  c.ring(x+8,y+7,4,4,0,1);c.line(x+8,y+7,x+6,y+4,3);c.px(x+8,y+7,3)
  c.rect(x+4,y+18,3,3,1);c.rect(x+9,y+18,3,3,1);c.px(x+5,y+18,0);c.px(x+10,y+20,0)
def local_panel(c,x,y):
 c.palette(x,y,16,16,0);c.rect(x,y,16,16,2);c.rect(x+2,y+2,12,11,3);c.rect(x+3,y+3,10,9,1)
 c.palette(x,y,8,8,4);c.ellipse(x+6,y+5,3,3,3);c.ellipse(x+6,y+5,2,2,0);c.px(x+6,y+5,3)
 c.rect(x+9,y+4,3,1,0);c.rect(x+9,y+7,3,1,0);c.rect(x+4,y+10,8,1,3)

def optic(c):
 o=fr.draw()
 # Restrained broad base; bronze upper collar, exposed iron stepped plinth,
 # semi-recessed winding shaft and gearbox. Preserve prismatic face above.
 o.palette(0,40,64,24,5);o.rect(0,48,64,16,1)
 # Give the plinth a dark octagonal bed and a functional brass slewing ring.
 o.palette(8,40,48,8,4);o.palette(8,48,48,8,4);o.palette(8,56,48,8,0)
 o.ellipse(32,54,28,8,3);o.ellipse(32,52,25,6,2);o.ring(32,51,25,6,0,1)
 o.rect(14,46,36,6,2);o.line(14,47,49,47,0);o.line(14,51,49,51,3)
 for x in range(15,50,3):o.rect(x,52,1,2,3)
 # Iron pedestal/anchor bolts in the lower shadow, not a floating optic.
 o.rect(19,54,26,5,3);o.rect(21,54,22,4,2);o.line(22,54,41,54,0)
 for x,y in [(11,56),(22,59),(41,59),(53,56)]:o.rect(x,y,2,1,0)
 # The governor/hand-winding housing is mechanically attached to the ring.
 o.palette(40,48,16,8,4);o.rect(44,48,10,7,3);o.rect(45,49,8,5,1);o.ring(49,51,3,2,0,1)
 o.rect(54,50,2,2,3);o.rect(55,48,3,4,2);o.rect(57,48,3,1,0)
 # A separate narrow brass shaft/clockwork register on the front face.
 o.palette(24,48,16,8,4);o.rect(27,50,10,8,3);o.rect(29,51,6,6,1);o.ring(32,54,2,2,0,1)
 for yy in range(64):
  for xx in range(64):c.px(96+xx,64+yy,o.p[yy][xx])
 for y in range(8):
  for x in range(8):c.ink[8+y][12+x]=o.ink[y][x]

def design(room):
 c=Canvas()
 # Broad, irregular cast metal plate courses. Paint shadowed joints and
 # restrained scrape/wear where the keeper actually walks, rather than a
 # repetitive grid. No decoration crosses the authoritative raw dry course.
 courses=[(32,54,[48,98,146,205]),(54,85,[34,78,140,188,222]),(85,123,[42,92,163,217]),(123,156,[62,109,150,195]),(156,192,[35,88,132,178,222])]
 for y in range(H):
  for x in range(W):
   if not floor(room,x,y):continue
   c.px(x,y,1)
   for y0,y1,joints in courses:
    if not y0<=y<y1:continue
    if y==y0 or x in joints:c.px(x,y,2)
    elif y==y0+1 or x-1 in joints:c.px(x,y,0 if (x*3+y*5)%43<6 else 1)
    break
   # Fine worn scratches, each a short cluster; greatest wear around the
   # service path, very sparse elsewhere. Stay below contrast of joints.
   r=math.hypot(x-128,(y-96)*1.1)
   v=(x*37+y*47+(x//11)*19)%263
   if 43<r<82 and v<2:c.px(x,y,0)
   elif v==19:c.px(x,y,2)
 # Inner faceted steel race: warmer reflection beside the optic and darker
 # outside course. Palette decisions are at true 8px native quadrant scale.
 for qy in range(4,20):
  for qx in range(6,26):
   x,y=qx*8+4,qy*8+4
   if not floor(room,x,y):continue
   dx,dy=abs(x-128),abs(y-96)*1.1
   if max(dx,dy,(dx+dy)*0.72)<70:c.palette(qx*8,qy*8,8,8,2)
 for y in range(34,164):
  for x in range(48,209):
   if not floor(room,x,y):continue
   dx,dy=x-128,(y-96)*1.1;radius=math.hypot(dx,dy)
   if 44<radius<71:
    # The cast service sector is made of one steel surface and restrained
    # narrow seams, rather than poster-like bright spokes.
    angle=math.atan2(dy,dx);phase=(angle+math.pi*2)%(math.pi/6)
    dist=min(phase, math.pi/6-phase)*radius
    if dist<0.66:c.px(x,y,2)
    elif dist<1.20 and (x*3+y*5)%29<4:c.px(x,y,0)
   if 69<max(abs(dx),abs(dy),(abs(dx)+abs(dy))*0.72)<70.2:c.px(x,y,2)
 # Actual close-set race and eight flush joining plates. Every plate and
 # bolt is clipped to FLOOR; the graphic does not imply an obstacle.
 for y in range(34,164):
  for x in range(56,201):
   if not floor(room,x,y):continue
   d=((x-128)/43)**2+((y-96)/39)**2
   if 0.96<d<1.04:c.px(x,y,3)
   elif 1.04<=d<1.075:c.px(x,y,2)
   elif 0.89<d<0.94 and (x+y)%6<4:c.px(x,y,0)
 for i in range(8):
  a=i*math.pi/4;cx=round(128+43*math.cos(a));cy=round(96+39*math.sin(a))
  for yy in range(cy-3,cy+4):
   for xx in range(cx-3,cx+4):
    if not floor(room,xx,yy):continue
    u=(xx-cx)*math.cos(a)+(yy-cy)*math.sin(a)
    v=-(xx-cx)*math.sin(a)+(yy-cy)*math.cos(a)
    if abs(u)<=2.4 and abs(v)<=2.1:c.px(xx,yy,2 if abs(u)<1.6 else 3)
  for side in [-1,1]:
   xx=round(cx-side*1.7*math.sin(a));yy=round(cy+side*1.7*math.cos(a))
   if floor(room,xx,yy):c.px(xx,yy,3);c.px(xx-1,yy-1,0)
 # Soft edge contact shadow from actual solid north/side walls and blocked
 # old service fittings. Stair tile 09 is deliberately not a shadow source.
 for y in range(3,H-2):
  for x in range(2,W-2):
   if not floor(room,x,y):continue
   if at(room,x,y-2) in (0x3e,0x29):c.px(x,y,2)
   elif at(room,x-2,y) == 0x3e or at(room,x+2,y)==0x3e:c.px(x,y,2)
   if at(room,x,y-1) in (0x3e,0x29):c.px(x,y,3)
 # Native blocked perimeter, including the foreground cutaway. No equipment
 # may cross from these exact blocks onto the existing walk course.
 for y in range(0,H,16):
  for x in range(0,W,16):
   if at(room,x,y) in (0x3e,0x29):ashlar(c,x,y,16,16)
 # Full lantern-deck glazing and steel frame. Side windows fit old wall bays.
 glazing(c,48,0,128,32)
 beam(c,32,0,8,32);beam(c,176,0,8,16)
 glazing(c,8,48,24,64);glazing(c,224,48,24,64)
 beam(c,0,32,8,112);beam(c,248,32,8,112)
 # Riveted angled knee braces join the outer iron upright to the glazed
 # corner. They lie entirely within the old blocked wall seam, not stairs.
 for x,mirror in [(8,False),(232,True)]:
  c.palette(x,32,16,16,0);c.rect(x,32,16,16,2)
  for row in range(12):
   shift=11-row if mirror else row
   c.rect(x+shift,34+row,3,1,3);c.px(x+shift+1,34+row,0)
  c.rect(x+2,33,4,3,3);c.px(x+3,34,0);c.rect(x+10,44,4,3,3);c.px(x+11,45,0)

 for x in (40,88,136,184,232):
  # Bronze anchor plates along the foreground wall, above the visible cutaway.
  c.palette(x,192,8,16,0);c.rect(x,192,8,16,2);c.px(x+2,194,0);c.px(x+5,194,0)
 c.palette(0,208,256,16,1);c.rect(0,208,256,1,3);c.rect(0,209,256,2,0)
 c.line(0,223,255,223,3)
 # Controls/fixtures are exact pre-existing wall cells, never the FLOOR.
 for x,y in [(32,160),(192,160),(192,32)]:
  assert all(at(room,xx,yy)==0x3e for xx in range(x,x+32,16) for yy in range(y,y+32,16))
 cabinet(c,32,160,'chart');cabinet(c,192,160,'oil');cabinet(c,192,32,'clock')
 assert all(at(room,x,y)==0x3e for x,y in [(16,128),(16,144),(224,112),(224,128)])
 wall_drive(c,16,128,"winding")
 wall_drive(c,224,112,"pressure")
 local_panel(c,176,16)
 # Actual optic's original sixteen blocked tiles.
 assert all(at(room,x,y)==0x3e for x in range(96,160,16) for y in range(64,128,16))
 optic(c)
 return c

def render(path,room,a,scale=2):
 def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
 tiles={};palettes={}
 for source in (HERE.parent/"rooms-v01").glob("*.json"):
  collection=json.loads(source.read_text(encoding="utf-8"))
  if isinstance(collection,dict):tiles.update(collection.get("tiles",{}));palettes.update(collection.get("palettes",{}))
 tiles.update(a["tiles"]);palettes.update(a["palettes"]);raw=bytearray()
 for y in range(H*scale):
  raw.append(0)
  for x in range(W*scale):
   xx,yy=x//scale,y//scale;tx,ty=xx//16,yy//16
   tile,pal=room['draw'][ty*16+tx].split('|');t=tiles[tile];u,v=xx%16,yy%16
   ink=int(t['inks'][(v//8)*2+u//8]);pixel=int(t['rows'][v][u]);rgb=palettes[pal][ink][pixel*3:pixel*3+3]
   raw.extend((n<<3)|(n>>2) for n in rgb)
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W*scale,H*scale,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--before',type=Path);p.add_argument('--preview',type=Path);args=p.parse_args()
 a=json.loads(ART.read_text(encoding='utf-8'));m=json.loads(PLAN.read_text(encoding='utf-8'));room=next(x for x in m if x['id']==ROOM)
 assert (room['width'],room['height'],room['bank'])==(8,7,'lighthouse')
 if args.before:render(args.before,room,a)
 c=design(room);a['palettes'][PAL]=PALETTES
 # Exact original stair pair and telescope/shore windows in the interaction
 # footprint are intentionally untouched. This guarantees their familiar
 # visual approach and keeps the actual read marker attached to the telescope.
 keep={(x,y) for y in (2,3) for x in (2,3)}|{(x,y) for y in (8,9) for x in (12,13)}
 for y in range(14):
  for x in range(16):
   if (x,y) in keep:continue
   t=c.tile(x*16,y*16);key='lmSplitRockDeck'+hashlib.sha256(json.dumps(t,sort_keys=True).encode()).hexdigest()[:12]
   a['tiles'][key]=t;room['draw'][y*16+x]=f'{key}|{PAL}'
 active={d.split('|')[0] for d in room['draw']}
 for key in list(a['tiles']):
  if key.startswith('lmSplitRockDeck') and key not in active:del a['tiles'][key]
 ART.write_text(json.dumps(a,indent=1)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(m,indent=1)+'\n',encoding='utf-8')
 if args.preview:render(args.preview,room,a)