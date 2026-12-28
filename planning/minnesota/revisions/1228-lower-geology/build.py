"""Renderer-only cave finish plans generated from installed materialization source.
No changed source blocks; mutable spillway, ladders/cache and rock stops excluded."""
import json,pathlib,re,math,random
from PIL import Image,ImageDraw
H=pathlib.Path(__file__).parent
SOURCE=(H.parents[3]/'crates/crystal-assets/src/late_routes/dungeon_plans.rs').read_text()
DATA=[('MnR17CaveB2F','ice_path','GRANITE_FROST'),('MnR20CaveB1F','ice_path','RAINY_ICE_LENS'),('MnR13CaveB1F','cave','CEDAR_AQUIFER')]
P=[('B9CBD9','9BADC2','859BB5','718BA9','83B4C9','5E8FAF','507F9F','456F91'),('C6C7DF','B2AEC9','9C9ABD','8889B2','9FA9C8','7082AC','65779E','52688E'),('8DA692','70917F','5A7E71','47695E','A9C9B1','719889','42766F','244C50')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
def up(p):return tuple(round(v*255/31) for v in p)
tiles={};palettes={};plans=[]
for n,(name,bank,symbol) in enumerate(DATA):
 text=SOURCE.split('const '+symbol+':',1)[1].split('];',1)[0]
 rows=re.findall(r'"([#.~iugwsr]+)"',text);W=len(rows[0]);Hd=len(rows)
 assert all(len(r)==W for r in rows)
 blocks=[]; roles=[];draw=[]
 flat=[]
 pal=[list(sum((rgb(c) for c in P[n][k:k+4]),())) for k in (0,4)];pal*=4;palettes['lg'+str(n)]=pal
 def near(x,z,kind):
  return any(0<=u<W and 0<=v<Hd and rows[v][u] in kind for u,v in ((x-1,z),(x+1,z),(x,z-1),(x,z+1)))
 for z,row in enumerate(rows):
  for x,c in enumerate(row):
   grain=(x*19+z*7+x*z)%3
   if n<2: b=0x47 if c=='#' and near(x,z,'.iur') else [0x4d,0x4e,0x4f][grain] if c=='#' else {'.':2,'i':31,'u':7,'r':72}[c]
   else:b=0x34 if c=='#' and near(x,z,'.~ugwsr') else [0x6b,0x6c,0x6e][grain] if c=='#' else {'.':[0x6f,0x70,0x71][grain],'~':15,'w':15,'u':7,'g':52,'s':96,'r':80}[c]
   blocks.append(b)
   # For Cedar never repaint moving block/water or its animated source.
   # Ice rock stop is completely enclosed in ice, not a decorative wall.
   sides=sum(0<=u<W and 0<=v<Hd and rows[v][u]!='#' for u,v in ((x-1,z),(x+1,z),(x,z-1),(x,z+1)))
   role='.'
   if n<2 and c=='i':role='I'
   if c=='#' and sides in (1,2,3) and near(x,z,'i.' if n<2 else '.~'):
    role='W'
   if n==2 and c=='.' and near(x,z,'~'):role='S'
   if n<2 and c=='.' and near(x,z,'i'):role='S'
   roles.append(role)
 # Art is drawn in absolute cave source coordinates, avoiding repeated
 # tile cracks. Brightness and texture remain distinct between solid floor
 # and slippery frozen pool. These are flat geology, not false obstacles.
 for z in range(Hd*2):
  for x in range(W*2):
   role=roles[z//2*W+x//2]
   # The upper original edge wall art stays intact inside source collision;
   # only the adjacent marked mineral cap on selected solid walls.
   if role in ('.','W'):draw.append(None);continue
   im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im)
   rn=random.Random(13000+n*90000+x*101+z*733)
   ink=1 if role=='I' else 0
   if role=='I':
    # Smooth slabs and long crossing fissures. No rock silhouette or
    # solid markings inside the existing sliding puzzle.
    for yy in range(16):
     for xx in range(16):
      X=x*16+xx;Y=z*16+yy
      if n==0:
       v=(X+Y*0.61+13*math.sin(Y/42)+6*math.sin(X/67+Y/27))%117
       cross=(Y-X*.29+8*math.sin(X/45)+5*math.sin(Y/30))%91
       shade=2 if (v<1.25 and math.sin(Y/37+X/53)>-0.5) or (cross<1 and math.sin(X/39)>-0.4) else 0 if v<2.5 or cross<2 else 1
       if v>48 and cross>32 and rn.random()<.006:shade=2
      else:
       rad=math.hypot((X-300)*.88,(Y-230)*1.22);ang=math.atan2(Y-230,X-300)
       v=(rad+11*math.sin(ang*3)+7*math.sin(ang*5+rad/110))%81
       shade=2 if v<1.35 and math.sin(ang*5+rad/85)>-0.5 else 0 if v<3 or (30<v<33 and math.sin(ang*4+rad/100)>0.3) else 1
       if 29<v<42 and (X+Y)%41==0:shade=0
      im.putpixel((xx,yy),shade)
   elif role=='S':
    # Natural shore sediment, shallow scalloped/frosted edge. Apply to
    # only dry source cells; actual water or ice remains fully continuous.
    for yy in range(16):
     for xx in range(16):
      dist=[]
      cx,cz=x//2,z//2
      for dx,dz in [(0,-1),(1,0),(0,1),(-1,0)]:
       u,v=cx+dx,cz+dz
       if 0<=u<W and 0<=v<Hd and rows[v][u] in ('~' if n==2 else 'i'):
        dist.append({(0,-1):z%2*16+yy,(1,0):31-(x%2*16+xx),(0,1):31-(z%2*16+yy),(-1,0):x%2*16+xx}[(dx,dz)])
      e=min(dist or [50]);j=(5.0 if n==2 else 2.5)+(3.0 if n==2 else 2.0)*math.sin((x*16+xx+z*16+yy)*0.20)
      val=2 if e<j else 0 if e<j+2 else 1
      if e>6 and rn.random()<.025:val=2
      im.putpixel((xx,yy),val)
   else:
    # Irregular rock forms, explicitly solid, never copied onto a puzzle rock.
    im.paste(3,(0,0,16,16))
    for k in range(3):
     xx=rn.randint(0,12);yy=rn.randint(0,12)
     d.polygon([(xx,yy+4),(xx+2,yy),(xx+6,yy+1),(xx+9,yy+6),(xx+4,yy+8)],fill=2,outline=1)
    if n==0:d.line((1,13,14,2),fill=0,width=1)
    elif n==1:d.line((0,4,15,9),fill=0,width=1)
    else:d.line((1,12,14,8),fill=1,width=1)
   key=f'lg{n}_{x}_{z}'
   tiles[key]={'inks':str(ink)*4,'rows':[''.join(str(im.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
   draw.append(key+'|lg'+str(n))
 plans.append({'map':name,'bank':bank,'width':W,'height':Hd,'blocks':blocks,'roles':''.join(roles),'draw':draw})
(H/'art.json').write_text(json.dumps({'palettes':palettes,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n')
(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n')
