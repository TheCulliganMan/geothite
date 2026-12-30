"""Northstar's weather station and lockworks, in the native lot coordinate system.

Blender 4.5 --background --python tools/build-northstar-northern-institutions.py
    -- target/northstar-institutions weather [snow]
Use lock for the Brainerd works. The playable mesh uses the evaluated surfaces.
"""
import bpy, math, json, sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
runtime=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_landmarks'
runtime.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
colors={'cedar':(.272,.122,.057),'tamarack':(.416,.214,.084),'sun':(1.,.495,.054),
        'sky':(.22,.545,.63),'pale':(.58,.792,.86),'lamp':(1.,.684,.259),
        'vermilion':(.632,.096,.043),'galvanized_frame':(.24,.35,.39),'flange':(.43,.52,.54),'gusset':(.19,.25,.28),'bolt':(.48,.49,.45),'rust':(.36,.20,.12),'wire':(.13,.16,.17),'bearing':(.16,.19,.20),'sheave':(.38,.46,.47),'concrete':(.47,.48,.44),'gold':(.81,.48,.10),'beacon':(.78,.10,.045),'navy':(.065,.14,.18)}
mats={}
for n,c in colors.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.65 if n not in ('concrete','beacon') else .0;p.inputs['Roughness'].default_value=.34 if n in ('bolt','sheave','flange') else .62
 if n=='beacon':p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=.5
 mats[n]=m
def put(o,name,m):
 o.name=name;o.data.materials.append(mats[m]);return o
brick_groups={}
def box(name,loc,dim,m,bev=.014):
 if 'brick' in name.lower():
  # Build thousands of individual chamfered masonry solids in material
  # batches, instead of duplicated fully beveled cube objects.
  vs,fs=brick_groups.setdefault(m,([],[]));base=len(vs);axis=min(range(3),key=lambda i:dim[i]);a,b=[i for i in range(3) if i!=axis];A,B=dim[a]/2,dim[b]/2;ch=min(.012,A*.22,B*.22)
  prof=[(-A+ch,-B),(A-ch,-B),(A,-B+ch),(A,B-ch),(A-ch,B),(-A+ch,B),(-A,B-ch),(-A,-B+ch)]
  for t in (-dim[axis]/2,dim[axis]/2):
   for x,y in prof:
    q=list(loc);q[axis]+=t;q[a]+=x;q[b]+=y;vs.append(q)
  face=[tuple(base+i for i in reversed(range(8))),tuple(base+8+i for i in range(8))]
  face.extend((base+i,base+(i+1)%8,base+8+(i+1)%8,base+8+i) for i in range(8))
  # (axis,a,b) has opposite winding only for axis=1.
  if axis==1:face=[tuple(reversed(f)) for f in face]
  fs.extend(face);return None
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=put(bpy.context.object,name,m);o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if bev:
  mod=o.modifiers.new('Edge radius','BEVEL');mod.width=min(bev,min(dim)*.28);mod.segments=2;bpy.ops.object.modifier_apply(modifier=mod.name)
 return o
def flush_bricks():
 for mat,(vs,fs) in brick_groups.items():
  me=bpy.data.meshes.new('Individual chamfered masonry courses '+mat);me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new('Grouped individual clay brick geometry '+mat,me);bpy.context.collection.objects.link(o);me.materials.append(mats[mat])
def beam(name,a,b,w,d,m):
 p,q=Vector(a),Vector(b);o=box(name,(p+q)*.5,(w,d,(q-p).length),m,.010);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler();return o
def cylinder(name,a,b,r,m,verts=12):
 p,q=Vector(a),Vector(b);bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=(q-p).length,location=(p+q)*.5);o=put(bpy.context.object,name,m);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler()
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o
# Two distinct northern institutions: modern meteorology station and
# historic red-brick industrial lockworks. Native 12x12 / 12x8 lots.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'weather'
snow='snow' in sys.argv[sys.argv.index('--')+3:]
asset=('international_falls_weather_station' if kind=='weather' else 'brainerd_lockworks')+('_snow' if snow else '')
for n,c in {'ivory':(.73,.79,.79),'concrete':(.54,.60,.59),'teal':(.11,.39,.40),'glass':(.075,.26,.33),'glass_lite':(.25,.52,.58),'aluminum':(.59,.68,.69),'steel':(.31,.40,.42),'dark':(.075,.13,.17),'snow':(.87,.94,.97),'snow_seam':(.75,.85,.90),'brick':(.47,.17,.12),'brick2':(.60,.23,.15),'brick3':(.37,.117,.09),'mortar':(.43,.37,.31),'sandstone':(.68,.60,.44),'roof':(.20,.26,.28),'red':(.70,.14,.07),'orange':(.86,.37,.08),'gold':(.78,.55,.17)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.58 if n in ('steel','aluminum','gold','dark') else .0;p.inputs['Roughness'].default_value=.23 if n.startswith('glass') else .64;mats[n]=m
R='snow' if snow else ('navy' if kind=='weather' else 'roof')
w=6.;d=6. if kind=='weather' else 4.
front=-d/2+.42;back=d/2-.16
cx=.5 if kind=='weather' else -1.5
h=2.36 if kind=='weather' else 2.60
def panel(name,pts,m):
 me=bpy.data.meshes.new(name);me.from_pydata(pts,[],[tuple(range(len(pts)))]);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[m]);mod=o.modifiers.new('Panel thickness','SOLIDIFY');mod.thickness=.055;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name);return o
def window(x,y,z,ww,hh,m='teal'):
 box('Window frame',(x,y,z),(ww+.15,.10,hh+.13),m,.022)
 box('Recessed pane',(x,y-.06,z),(ww,.044,hh),'glass',.017)
 box('Window sill',(x,y-.085,z-hh/2),(ww+.19,.16,.075),'sandstone' if kind=='lock' else 'aluminum',.012)
 for off in (-ww/3,0,ww/3):box('Vertical sash',(x+off,y-.09,z),(.035,.035,hh),'aluminum',.005)
 box('Cross sash',(x,y-.09,z+hh*.15),(ww,.04,.04),'aluminum',.006)
 box('Glazing reflected sky',(x-ww*.25,y-.09,z+hh*.34),(ww*.23,.016,.032),'glass_lite',.003)
def door(x):
 box('Entry jamb',(x,front-.08,1.03),(1.03,.16,1.74),'teal' if kind=='weather' else 'sandstone',.024)
 box('Entry recessed metal door',(x,front-.178,1.03),(.81,.062,1.55),'glass' if kind=='weather' else 'dark',.015)
 box('Door lower panel',(x,front-.216,.62),(.73,.018,.51),'teal' if kind=='weather' else 'brick',.012)
 box('Door sash',(x,front-.22,1.30),(.73,.03,.06),'aluminum',.006)
 cylinder('Brass entry pull',(x+.26,front-.25,.86),(x+.26,front-.25,1.19),.028,'gold',10)
 box('Native threshold',(x,front-.21,.10),(1.18,.43,.20),'concrete',.014)
# Exact municipal building shell, modern limestone vs brick.
box('Stone foundation',(0,(front+back)/2,.19),(w-.28,back-front,.38),'concrete',.045)
box('Building shell',(0,(front+back)/2,(h+.38)/2),(w-.4,back-front-.03,h-.38),'ivory' if kind=='weather' else 'mortar',.025)
if kind=='weather':
 for i in range(5):
  z=.48+i*.37
  for y in (front,back):box('Modern limestone course',(0,y,z),(w-.39,.075,.33),'ivory',.012)
 for x in (-w/2+.2,w/2-.2):
  for i in range(5):box('Return limestone course',(x,(front+back)/2,.48+i*.37),(.075,back-front,.33),'ivory',.012)
 # Clear wraparound front glazing and three distinct station instrument bays.
 for x,ww in [(-2.05,1.24),(-.65,.86),(1.93,1.28)]:window(x,front-.07,1.42,ww,1.10)
 door(cx)
 box('Cyan parapet',(0,(front+back)/2,2.38),(w-.16,back-front+.18,.19),'teal',.035)
 box('Raised roof membrane',(0,(front+back)/2,2.51),(w-.34,back-front-.08,.11),R,.015)
 # Observational turret: octagonal tall glazed drum with individual panes
 # and structural mullions, polygonal crown and walkable-looking catwalk.
 tx,ty=-.84,.75
 def ring(name,rr,z0,z1,m,N=8):
  vs=[(tx+rr*math.cos(i*math.tau/N+math.pi/N),ty+rr*math.sin(i*math.tau/N+math.pi/N),z) for z in (z0,z1) for i in range(N)]
  fs=[(i,(i+1)%N,N+(i+1)%N,N+i) for i in range(N)]+[tuple(range(N,2*N))]
  me=bpy.data.meshes.new(name);me.from_pydata(vs,[],fs);o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);o.data.materials.append(mats[m]);return o
 ring('Octagonal observation base',1.28,2.55,2.76,'teal')
 ring('Observation core',.93,2.76,3.70,'glass')
 for i in range(8):
  a=i*math.tau/8+math.pi/8;x=tx+.94*math.cos(a);y=ty+.94*math.sin(a)
  cylinder('Observation corner mullion',(x,y,2.76),(x,y,3.76),.045,'aluminum',10)
  b=a+math.tau/8;q=(tx+.94*math.cos(b),ty+.94*math.sin(b))
  beam('Observation transom',(x,y,3.28),(q[0],q[1],3.28),.04,.04,'aluminum')
  cylinder('Catwalk railing upright',(tx+1.23*math.cos(a),ty+1.23*math.sin(a),2.74),(tx+1.23*math.cos(a),ty+1.23*math.sin(a),3.02),.027,'aluminum',8)
  beam('Catwalk safety rail',(tx+1.23*math.cos(a),ty+1.23*math.sin(a),3.02),(tx+1.23*math.cos(b),ty+1.23*math.sin(b),3.02),.03,.03,'aluminum')
 ring('Observation roof',1.07,3.71,3.86,R)
 # A real parabolic radar dish mesh, directional feed receiver and mount.
 dx,dy=1.72,1.06
 cylinder('Radar pedestal',(dx,dy,2.56),(dx,dy,3.19),.12,'steel',16)
 box('Radar swivel base',(dx,dy,3.21),(.44,.42,.17),'teal',.027)
 center=Vector((dx,dy,3.38));normal=Vector((.30,-.81,.50)).normalized();u=normal.cross(Vector((0,0,1))).normalized();v=normal.cross(u).normalized()
 verts=[];faces=[]
 for ir in range(7):
  rr=ir*.15+.02
  for j in range(32):
   a=j*math.tau/32;p=center+(u*math.cos(a)+v*math.sin(a))*rr+normal*(rr*rr*.42);verts.append(p)
 for ir in range(6):
  for j in range(32):faces.append((ir*32+j,ir*32+(j+1)%32,(ir+1)*32+(j+1)%32,(ir+1)*32+j))
 me=bpy.data.meshes.new('Weather radar parabola');me.from_pydata(verts,[],faces);o=bpy.data.objects.new('Curved weather radar receiver',me);bpy.context.collection.objects.link(o);me.materials.append(mats['aluminum']);mod=o.modifiers.new('Dish thickness','SOLIDIFY');mod.thickness=.035;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
 feed=center+normal*.70
 for a in (0,2*math.pi/3,4*math.pi/3):
  p=center+(u*math.cos(a)+v*math.sin(a))*.86+normal*.31;cylinder('Radar feed support',p,feed,.025,'steel',8)
 cylinder('Receiver horn',feed,feed-normal*.17,.095,'teal',16)
 # Meteorological mast with wire braces and authentic hemispherical cups.
 mx,my=tx,ty
 cylinder('Weather mast',(mx,my,3.86),(mx,my,5.02),.038,'aluminum',12)
 for a in (0,2*math.pi/3,4*math.pi/3):
  p=(mx+.42*math.cos(a),my+.42*math.sin(a),4.98);cylinder('Anemometer arm',(mx,my,4.98),p,.022,'steel',8)
  bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=8,radius=.115,location=p);o=put(bpy.context.object,'Vane cup','teal');o.scale=(1,.65,.65)
 beam('Wind direction vane',(mx-.35,my,4.65),(mx+.35,my,4.65),.028,.035,'steel')
 panel('Red wind vane tail',[(mx-.38,my,4.65),(mx-.16,my,4.65),(mx-.38,my,4.85)],'red')
 # Standing seams and copper coping frame a raised observer's walk.
 # Leave a clear swept disc around the radar at (1.72, 1.06).
 ridge='snow_seam' if snow else 'flange'
 for i in range(15):
  x=(i-7)*.381
  box('Standing seam',(x,.12,2.58),(.029,5.23,.038),ridge,.005)
 for x in (-2.804,2.804):
  box('Parapet return',(x,.13,2.616),(.104,5.47,.174),'navy')
  box('Coping lip',(x,.13,2.722),(.149,5.47,.05),'snow' if snow else 'gold')
 for y in (-2.55,2.82):
  box('Parapet',(0,y,2.617),(5.70,.109,.175),'navy')
  box('Parapet cap',(0,y,2.72),(5.75,.139,.05),'snow' if snow else 'gold')
 for i in range(17):
  x=(i-8)*.285
  box('Catwalk grate',(x,-1.42,2.637),(.266,1.14,.076),'snow' if snow else ('cedar','tamarack','cedar')[i%3],.009)
 for i in range(3):
  box('Steps to tower',(-.83,-.74+.138*i,2.662+.04*i),(1.0,.157,.08),'snow' if snow else 'cedar')
 # A ventilated thermometer screen under a double insulated lid,
 # raised above the deck on four feet. Opposite it, a rain collector.
 sx,sy=-1.94,-1.36
 for x in (sx-.31,sx+.31):
  for y in (sy-.234,sy+.234):
   box('Screen stanchion',(x,y,2.99),(.063,.063,.74),'ivory',.006)
 box('Sheltered bulb case',(sx,sy,3.226),(.651,.48,.439),'galvanized_frame')
 for i in range(6):
  box('Shelter louvers',(sx,sy,3.01+i*.077),(.753,.567,.041),'ivory',.008)
 box('Air gap lid',(sx,sy,3.456),(.8,.63,.041),'aluminum',.007)
 box('Weather hood',(sx,sy,3.539),(.91,.735,.071),'snow' if snow else 'ivory')
 for z0,z1,r,m in [(2.65,2.78,.305,'navy'),(2.77,2.96,.112,'steel'),
                   (2.95,3.36,.215,'teal'),(3.19,3.246,.224,'gold'),
                   (3.36,3.421,.254,'aluminum'),(3.422,3.429,.185,'dark')]:
  cylinder('Pluviometer',(1.92,-1.34,z0),(1.92,-1.34,z1),r,m,20)
 for side in (-1,1):
  for j in range(3):
   x=side*(1.21+j*.65)
   cylinder('Safety rail standard',(x,-2.096,2.568),(x,-2.096,2.987),.029,'steel',8)
  for z in (2.815,2.987):
   cylinder('Safety rail grip',(1.21*side,-2.096,z),(2.51*side,-2.096,z),.025,'gold' if z>2.9 else 'steel',10)
 ring('Observation drum lower copper band',.969,2.801,2.894,'gold')
 ring('Observation drum upper copper band',1.051,3.646,3.717,'gold')
 ring('Observation cornice',1.122,3.785,3.865,'snow' if snow else 'navy')
 ring('Observation crown',.818,3.858,3.933,'snow' if snow else 'teal')
 for i in range(8):
  angle=(i+.5)*math.tau/8
  a=Vector((tx+1.06*math.cos(angle),ty+1.06*math.sin(angle),3.874))
  cylinder('Copper crown rib',a,(tx,ty,4.042),.019,'gold',8)
 cylinder('Instrument plinth',(tx,ty,3.90),(tx,ty,4.055),.204,'navy',16)
 for z in (4.14,4.28,4.42):
  cylinder('Mast paint',(tx,ty,z),(tx,ty,z+.07),.043,'red',10)
 # The blue enamel fascia carries a raised sun peeking over a cloud.
 def medallion(x,z,y,r,depth,paint):
  cylinder('Enamel relief',(x,y,z),(x,y-depth,z),r,paint,32)
 for side in (-1,1):
  for x in (2.72*side, cx+.599*side):
   box('Porch pier',(x,front-.226,1.239),(.147,.202,2.241),'teal',.019)
   box('Cornice block',(x,front-.226,2.117),(.198,.23,.126),'gold')
   box('Pier foot',(x,front-.226,.249),(.224,.267,.389),'navy',.021)
  x=cx+.632*side
  box('Lantern backplate',(x,front-.342,1.585),(.161,.06,.494),'navy',.011)
  box('Lantern glass',(x,front-.382,1.592),(.118,.116,.31),'lamp',.018)
  for z in (1.402,1.776):
   box('Brass end',(x,front-.403,z),(.184,.142,.064),'gold')
 for x,span in ((-2.05,1.24),(-.65,.86),(1.93,1.28)):
  for i in (-1,0,1):
   xx=x+span*i/3
   box('Transom light',(xx,front-.174,1.787),(span*.296,.023,.256),'sky' if i!=0 else 'pale')
  box('Apron trim',(x,front-.121,.685),(span,.117,.215),'teal')
  box('Inlaid brass apron',(x,front-.194,.705),(span*.81,.042,.032),'gold',.006)
 box('Storm door',(cx,front-.244,1.029),(.75,.068,1.597),'vermilion')
 box('Vestibule',(cx,front-.281,1.27),(.594,.027,.853),'navy')
 for i in (-1,1):
  box('Entry light',(cx+.137*i,front-.301,1.287),(.225,.027,.687),'lamp')
 for z in (.595,1.571):
  box('Door stripe',(cx,front-.328,z),(.729,.022,.055),'gold',.007)
 cylinder('Handgrip',(cx+.278,front-.345,.827),(cx+.278,front-.345,1.226),.027,'gold',10)
 box('Projecting entrance eave',(cx,front-.229,2.094),(1.716,.55,.134),'navy',.023)
 box('Copper drip trim',(cx,front-.499,2.102),(1.71,.042,.056),'gold',.011)
 box('Sign surround',(cx,front-.252,2.547),(2.113,.216,.64),'gold',.059)
 box('Sign face',(cx,front-.343,2.547),(2.015,.113,.558),'navy',.045)
 for x in (cx-.896,cx+.896):
  for z in (2.378,2.723):medallion(x,z,front-.399,.023,.02,'gold')
 medallion(cx,3.074,front-.197,.518,.115,'gold')
 medallion(cx,3.074,front-.306,.474,.043,'navy')
 for i in range(7):
  a=i*math.pi/6
  def ray(r):return (cx+math.cos(a)*r,front-.371,3.081+math.sin(a)*r)
  cylinder('Sun ray',ray(.285),ray(.39),.021,'gold',8)
 medallion(cx,3.081,front-.353,.218,.051,'sun')
 for x,z,r in [(-.207,2.999,.123),(-.055,3.041,.161),(.113,3.002,.119),(.24,2.979,.093)]:
  medallion(cx+x,z,front-.419,r,.021,'ivory')
 box('Cloud base',(cx,front-.424,2.952),(.458,.055,.148),'ivory',.029)
 if snow:
  box('Snow lip on entry eave',(cx,front-.438,2.19),(1.674,.161,.061),'snow')
else:
 # Independently laid staggered red brick facades and thick stone lintels.
 for j in range(11):
  z=.39+j*.195
  for i in range(18):
   x=-2.71+(i+(j%2)*.5)*.305
   if x>2.72:continue
   for y in (front,back):box('Individual clay brick',(x,y,z),(.287,.075,.18),['brick','brick2','brick3'][(i+2*j)%3],.009)
 for side in (-1,1):
  for j in range(11):
   for i in range(11):
    y=front+.09+(i+(j%2)*.5)*(back-front-.18)/10
    if y>back-.03:continue
    box('Return masonry brick',(side*2.80,y,.39+j*.195),(.075,.29,.18),['brick2','brick','brick3'][(i+j)%3],.009)
 # Heavy brick pillars, large industrial clerestory and mechanical garage.
 for x in (-2.64,-.68,1.07,2.64):box('Masonry pilaster',(x,front-.07,1.44),(.22,.17,2.21),'brick3',.018)
 door(cx)
 window(-2.22,front-.13,1.44,.62,1.2,'sandstone')
 window(.22,front-.13,1.54,1.0,1.29,'sandstone')
 box('Lock machinery shutter surround',(1.92,front-.10,1.18),(1.25,.17,2.02),'sandstone',.024)
 box('Recessed steel service shutter',(1.92,front-.208,1.18),(1.09,.05,1.83),'steel',.013)
 for j in range(10):box('Rolling shutter slat',(1.92,front-.243,.29+j*.18),(1.07,.035,.048),'aluminum',.006)
 # Three alternating sawtooth roof bays with glazed north-light faces.
 for q in range(3):
  xa=-2.91+q*1.94;xb=xa+1.94
  panel('Sloping standing seam industrial roof',[(xa,front-.14,h),(xb,front-.14,h+.80),(xb,back+.11,h+.80),(xa,back+.11,h)],R)
  # Close both roof-end triangles with a masonry-facing metal gable.
  # Without this the camera sees a black hollow attic at the approach.
  panel('Front industrial roof closure',[(xa,front-.012,h),(xb,front-.012,h),(xb,front-.012,h+.80)],'steel')
  panel('Rear industrial roof closure',[(xb,back+.012,h),(xa,back+.012,h),(xb,back+.012,h+.80)],'steel')
  panel('Vertical clerestory glazing',[(xb,front,h),(xb,back,h),(xb,back,h+.79),(xb,front,h+.79)],'glass')
  for j in range(7):
   y=front+j*(back-front)/6;beam('Clerestory vertical sash',(xb+.03,y,h),(xb+.03,y,h+.79),.04,.04,'aluminum')
  beam('Raised roof ridge flashing',(xb,front-.14,h+.82),(xb,back+.11,h+.82),.045,.045,'snow_seam' if snow else 'steel')
  for j in range(4):
   y=front+j*(back-front)/3;beam('Roof standing seam',(xa,y,h+.035),(xb,y,h+.835),.024,.024,'snow_seam' if snow else 'aluminum')
 # Authentic compact travelling hoist under an external steel gantry
 # within the original blocked lot, above the service shutter.
 for x in (1.18,2.63):
  beam('Gantry rolled steel leg',(x,front-.25,.35),(x,front-.25,2.64),.09,.12,'steel')
  beam('Gantry knee brace',(x,front-.25,2.18),(x-.32 if x>2 else x+.32,front-.25,2.59),.06,.08,'steel')
 box('Overhead crane runway',(1.91,front-.25,2.64),(1.65,.20,.19),'steel',.016)
 box('Yellow hoist trolley',(1.92,front-.25,2.53),(.32,.25,.24),'orange',.027)
 cylinder('Hoist cable',(1.92,front-.25,2.42),(1.92,front-.25,1.91),.014,'dark',8)
 bpy.ops.mesh.primitive_torus_add(major_segments=24,minor_segments=8,location=(1.92,front-.25,1.86),major_radius=.10,minor_radius=.026,rotation=(math.pi/2,0,0));put(bpy.context.object,'Overhead hoist hook','gold')
 # A brick exhaust stack and mechanical waterwheel relief flank the roof.
 for j in range(9):box('Industrial exhaust brick course',(-2.31,back-.56,2.68+j*.19),(.51,.48,.178),'brick2' if j%2 else 'brick3',.018)
 box('Chimney cap',(-2.31,back-.56,4.29),(.62,.59,.14),'sandstone',.022)
 for j in range(12):
  a=j*math.tau/12;x=.20+.25*math.cos(a);z=2.19+.25*math.sin(a)
  beam('Lockworks gear emblem spoke',(.20,front-.22,2.19),(x,front-.22,z),.027,.027,'gold')
 bpy.ops.mesh.primitive_torus_add(major_segments=32,minor_segments=8,location=(.20,front-.22,2.19),major_radius=.25,minor_radius=.041,rotation=(math.pi/2,0,0));put(bpy.context.object,'Lockworks bronze gear emblem','gold')
# Original raised enamel sign letters are real converted text meshes.
# Clearly distinguish the facility, no real organization/brand names.
label='WEATHER' if kind=='weather' else 'LOCKWORKS'
sign_x=cx if kind=='weather' else -1.49
sign_z=2.548 if kind=='weather' else 2.43
sign_y=front-.383 if kind=='weather' else front-.16
if kind=='lock':box('Facility enamel sign',(sign_x,sign_y,sign_z),(1.41,.06,.23),'dark',.018)
bpy.ops.object.text_add(location=(sign_x,sign_y-.044,sign_z-(.097 if kind=='weather' else .046)),rotation=(math.pi/2,0,0))
o=bpy.context.object;o.data.body=label;o.data.align_x='CENTER';o.data.size=.273 if kind=='weather' else .137;o.data.extrude=.005;o.data.bevel_depth=.001;o.data.materials.append(mats['ivory']);bpy.ops.object.convert(target='MESH')
# Facing side windows are oriented out from the masonry/limestone, no
# clipped black rectangles on the exposed front-quarter camera angle.
for side in (-1,1):
 x=side*(w/2-.15)
 for y in ((-.8,.75) if kind=='weather' else (.11,)):
  for name,off,zz,dim,m in [('Side frame',.025,1.43,(1.0,.10,1.23),'teal' if kind=='weather' else 'sandstone'),('Recessed side pane',.09,1.43,(.86,.04,1.1),'glass'),('Side sill',.12,.89,(1.04,.15,.08),'aluminum')]:
   ob=box(name,(x+side*off,y,zz),dim,m,.014);ob.rotation_euler.z=math.pi/2
  for off in (-.28,0,.28):
   ob=box('Side glazing mullion',(x+side*.13,y+off,1.43),(.04,.04,1.1),'aluminum',.005);ob.rotation_euler.z=math.pi/2
flush_bricks()
objs=list(bpy.context.scene.objects);bpy.context.view_layer.update()
# Export native model format from evaluated Blender geometry using same
# right-handed coordinate convention as the repository's furniture kit.
def export_model(asset,objs,pivot=(0,0,0)):
 groups={}
 for obj in objs:
  if obj.type!='MESH':continue
  me=obj.data;me.calc_loop_triangles();nm=obj.matrix_world.to_3x3().inverted().transposed()
  for tri in me.loop_triangles:
   if tri.area<1e-9:continue
   mat=me.materials[tri.material_index];d=groups.setdefault(mat.name,{'positions':[],'normals':[],'indices':[],'base_color':[round(v,6) for v in mat.diffuse_color],'material':mat.name,'lookup':{}})
   for vi,li in zip(tri.vertices,tri.loops):
    v=obj.matrix_world@me.vertices[vi].co-Vector(pivot);n=(nm@me.corner_normals[li].vector).normalized();p=(round(v.x,6),round(v.z,6),round(-v.y,6));q=(round(n.x,6),round(n.z,6),round(-n.y,6));key=p+q
    if key not in d['lookup']:d['lookup'][key]=len(d['positions'])//3;d['positions'].extend(p);d['normals'].extend(q)
    d['indices'].append(d['lookup'][key])
 primitives=[]
 for _,d in sorted(groups.items()):del d['lookup'];primitives.append(d)
 points=[tuple(g['positions'][i:i+3]) for g in primitives for i in range(0,len(g['positions']),3)]
 bounds={'min':[min(v[i] for v in points) for i in range(3)],'max':[max(v[i] for v in points) for i in range(3)]}
 data={'name':asset,'coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
 (runtime/f'{asset}.mesh.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
 print('NATIVE TOWER',data['triangle_count'],bounds,flush=True)

if kind=='weather':
 radar=[o for o in objs if o.name.startswith(('Radar swivel base','Curved weather radar receiver','Radar feed support','Receiver horn'))]
 cups=[o for o in objs if o.name.startswith(('Anemometer arm','Vane cup'))]
 stationary=[o for o in objs if o not in radar and o not in cups]
 export_model(asset,stationary)
 if not snow:
  export_model('international_falls_weather_radar',radar,(dx,dy,3.21))
  export_model('international_falls_weather_cups',cups,(mx,my,4.98))
  for name,part in [('international_falls_weather_radar',radar),('international_falls_weather_cups',cups)]:
   bpy.ops.object.select_all(action='DESELECT')
   for o in part:o.select_set(True)
   bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
else:export_model(asset,objs)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out/f'{asset}.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{asset}.blend'),compress=True)
