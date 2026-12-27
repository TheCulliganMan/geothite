"""Original Northstar Lake Superior lift tower. Blender 4.5 source.
blender -b --threads 4 --python tools/build-northstar-lift-tower.py -- target/northstar-lift
The GLB/BLEND are export/studio products; the game's static mesh encoding
preserves evaluated bevel geometry and actual material groups.
"""
import bpy, math, json, sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
runtime=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_landmarks'
runtime.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
colors={'galvanized_frame':(.24,.35,.39),'flange':(.43,.52,.54),'gusset':(.19,.25,.28),'bolt':(.48,.49,.45),'rust':(.36,.20,.12),'wire':(.13,.16,.17),'bearing':(.16,.19,.20),'sheave':(.38,.46,.47),'concrete':(.47,.48,.44),'gold':(.81,.48,.10),'beacon':(.78,.10,.045),'navy':(.065,.14,.18)}
mats={}
for n,c in colors.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.65 if n not in ('concrete','beacon') else .0;p.inputs['Roughness'].default_value=.34 if n in ('bolt','sheave','flange') else .62
 if n=='beacon':p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=.5
 mats[n]=m
def put(o,name,m):
 o.name=name;o.data.materials.append(mats[m]);return o
def box(name,loc,dim,m,bev=.014):
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=put(bpy.context.object,name,m);o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if bev:
  mod=o.modifiers.new('Edge radius','BEVEL');mod.width=min(bev,min(dim)*.28);mod.segments=2;bpy.ops.object.modifier_apply(modifier=mod.name)
 return o
def beam(name,a,b,w,d,m):
 p,q=Vector(a),Vector(b);o=box(name,(p+q)*.5,(w,d,(q-p).length),m,.010);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler();return o
def cylinder(name,a,b,r,m,verts=12):
 p,q=Vector(a),Vector(b);bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=(q-p).length,location=(p+q)*.5);o=put(bpy.context.object,name,m);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler()
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o
# Native 24x16 two-door Boundary Waters center versus 16x12 one-door
# timber museum. Native proportions and entrance locations are explicit.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'visitor'
snow='snow' in sys.argv[sys.argv.index('--')+3:]
asset=('boundary_visitor_center' if kind=='visitor' else 'grand_rapids_logging_museum')+('_snow' if snow else '')
for n,c in {'cedar':(.50,.29,.13),'cedar_lite':(.66,.43,.23),'cedar_dark':(.32,.17,.073),'timber':(.23,.103,.048),'deck':(.50,.37,.22),'cream':(.83,.75,.55),'stone':(.40,.43,.40),'stone_lite':(.56,.55,.46),'mortar':(.30,.31,.29),'green':(.12,.26,.21),'green_seam':(.24,.38,.29),'red':(.51,.15,.085),'red_dark':(.33,.086,.046),'slate':(.15,.21,.24),'slate_seam':(.29,.35,.36),'glass':(.105,.30,.36),'glass_lite':(.27,.50,.53),'snow':(.86,.93,.95),'snow_seam':(.72,.83,.88),'brass':(.70,.48,.18),'steel':(.47,.51,.49),'rust':(.39,.17,.07)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.55 if n in ('steel','gold','brass','green_seam','slate_seam') else .0;p.inputs['Roughness'].default_value=.28 if n in ('glass','glass_lite') else .65;mats[n]=m
w,d=(12,8) if kind=='visitor' else (8,6)
h=2.50 if kind=='visitor' else 2.62
cx=0 if kind=='visitor' else -.50
body='cedar' if kind=='visitor' else 'red'
side='cedar_dark' if kind=='visitor' else 'red_dark'
roof='snow' if snow else ('green' if kind=='visitor' else 'slate')
seam='snow_seam' if snow else ('green_seam' if kind=='visitor' else 'slate_seam')
front=-d/2+1.0;back=d/2-.4
# Rough fieldstone foundation and substantial dressed cedar sill.
box('Masonry foundation core',(0,(front+back)/2,.23),(w-.45,back-front,.46),'mortar',.06)
for j in range(2):
 z=.13+j*.20
 for i in range(int((w-.6)/.50)):
  x=-w/2+.48+(i+(j*.5))*.50
  if x>w/2-.24:continue
  box('Individual fieldstone ashlar',(x,front-.027,z),(.45,.095,.165),'stone_lite' if (i+j)%3==0 else 'stone',.021)
box('Sill and drip rail',(0,(front+back)/2,.49),(w-.31,back-front+.10,.13),'timber',.025)
# Real walls have individually separated siding courses and end battens.
box('Wall enclosure',(0,(front+back)/2,(h+.51)/2),(w-.60,back-front-.04,h-.51),body,.035)
if kind=='visitor':
 for i in range(9):
  z=.59+i*.21
  for y in (front-.025,back+.025):box('Lapped cedar siding',(0,y,z),(w-.58,.075,.20),'cedar_lite' if i%4==0 else body,.012)
  for x in (-w/2+.275,w/2-.275):box('Return siding course',(x,(front+back)/2,z),(.075,back-front,.20),body,.012)
else:
 for i in range(25):
  x=-w/2+.34+i*(w-.68)/24
  box('Board and batten vertical',(x,front-.035,(h+.52)/2),(.065,.074,h-.52),side,.013)
  box('Rear board batten',(x,back+.035,(h+.52)/2),(.065,.075,h-.52),side,.013)
 for x in (-w/2+.275,w/2-.275):
  for i in range(16):
   y=front+i*(back-front)/15;box('Return batten',(x,y,(h+.52)/2),(.065,.072,h-.52),side,.013)
for x in (-w/2+.36,w/2-.36):
 for y in (front,back):box('Solid corner timber',(x,y,(h+.5)/2),(.20,.22,h-.5),'timber',.018)
# Three-dimensional pitched roof with actual eave thickness, closed
# triangular gables and individually modelled standing-seam ribs.
def gable(name,xa,xb,ya,yb,eave,rise,axis='x'):
 # main ridge parallel x; porch ridge parallel y
 if axis=='y':xa,xb,ya,yb=ya,yb,xa,xb
 mid=(ya+yb)/2
 def tr(v):return (v[1],v[0],v[2]) if axis=='y' else v
 verts=[tr(p) for p in [(xa,ya,eave),(xb,ya,eave),(xa,mid,eave+rise),(xb,mid,eave+rise),(xa,yb,eave),(xb,yb,eave)]]
 faces=[(0,1,3,2),(2,3,5,4),(0,2,4),(1,5,3)]
 me=bpy.data.meshes.new(name);me.from_pydata(verts,[],faces);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[roof]);me.materials.append(mats[body]);me.polygons[2].material_index=1;me.polygons[3].material_index=1
 mod=o.modifiers.new('Roof deck thickness','SOLIDIFY');mod.thickness=.075;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
 for q in range(int((xb-xa)/.38)+1):
  x=xa+.04+q*.38
  if x>xb-.04:continue
  for a,b in [((x,ya,eave+.045),(x,mid,eave+rise+.045)),((x,mid,eave+rise+.045),(x,yb,eave+.045))]:beam('Seamed roof rib',tr(a),tr(b),.026,.026,seam)
 for y in (ya,yb):beam('Fascia beam',tr((xa,y,eave)),tr((xb,y,eave)),.095,.12,'timber')
 beam('Rounded ridge flashing',tr((xa,mid,eave+rise+.055)),tr((xb,mid,eave+rise+.055)),.085,.085,seam)
gable('Main roof',-w/2+.12,w/2-.12,front-.30,back+.22,h+.08,1.19 if kind=='visitor' else 1.40)
if kind=='museum':
 # Dedicated logging heritage silhouette: raised timber mill
 # monitor/cupola with louvered windows, red brick stack and weathercap.
 cy=(front+back)/2
 box('Mill monitor raised timber core',(1.15,cy,3.95),(2.42,1.75,.74),'red_dark',.045)
 for side in (-1,1):
  yy=cy+side*.90
  for xx in (.52,1.15,1.78):
   box('Ventilation monitor frame',(xx,yy,3.99),(.45,.10,.44),'timber',.012)
   for j in range(4):box('Angled monitor louver',(xx,yy+side*.055,3.84+j*.095),(.39,.14,.039),'cedar_lite',.007)
 gable('Mill monitor cap',-.18,2.48,cy-1.02,cy+1.02,4.28,.46)
 for i in range(8):
  zz=3.75+i*.205;box('Brick chimney course',(-2.0,cy+.62,zz),(.46,.46,.197),'red' if i%2==0 else 'rust',.014)
 box('Chimney flashing',(-2.0,cy+.62,4.05),(.65,.65,.07),'steel',.008)
 box('Chimney concrete cap',(-2.0,cy+.62,5.19),(.61,.61,.14),'stone_lite',.025)
 # Display log section, with concentric timber rings on separate meshes.
 for rr,mat in [(.41,'cedar_dark'),(.35,'cedar_lite'),(.26,'cedar'),(.15,'cedar_lite'),(.065,'timber')]:
  cylinder('Historic log cross-section',(-3.25,front-.25,2.31),(-3.25,front-.28-(.42-rr)*.12,2.31),rr,mat,24)
# Panoramic and divided-light window bays with actual frames/sills.
def window(x,y,z,ww,hh,sidewall=False):
 normal=Vector(((-1 if x<0 else 1),0,0)) if sidewall else Vector((0,-1,0))
 along=Vector((0,1,0)) if sidewall else Vector((1,0,0))
 origin=Vector((x,y,z));rot=math.pi/2 if sidewall else 0
 def part(name,off,across,zz,dim,m,bev=.012):
  o=box(name,origin+normal*off+along*across+Vector((0,0,zz)),dim,m,bev);o.rotation_euler.z=rot
 part('Outer wood frame',.035,0,0,(ww+.12,.105,hh+.12),'timber')
 part('Inset glass frame',.100,0,0,(ww,.045,hh),'glass')
 part('Raised stone sill',.13,0,-hh/2,(ww+.18,.17,.10),'cream')
 for off in (-ww/3,0,ww/3):part('Vertical window mullion',.135,off,0,(.048,.045,hh),'cream',.006)
 part('Window transom',.135,0,.16,(ww,.048,.055),'cream',.007)
 for j in (-1,1):part('Glazing highlight',.128,j*ww*.32,hh*.26,(ww*.13,.012,.036),'glass_lite',.003)
for x in ((-4.5,-2.7,2.7,4.5) if kind=='visitor' else (-2.65,1.65,2.90)):
 window(x,front-.095,1.62,1.42 if kind=='visitor' else .96,1.30)
for x in (-w/2+.23,w/2-.23):window(x,(front+back)/2,1.64,1.34,1.25,True)
# Native entrance at center 12/24 or 7/16, with real two-door or
# single-door reveal below the timber portal: no decorative post in lane.
doorwidth=2.05 if kind=='visitor' else .95
box('Portal jamb',(cx,front-.11,1.45),(doorwidth+.24,.18,1.94),'timber',.025)
for x in ((cx-.51,cx+.51) if kind=='visitor' else (cx,)):
 ww=.94 if kind=='visitor' else .85
 box('Set-back glazed door',(x,front-.23,1.4),(ww,.09,1.77),'glass',.018)
 box('Door lower panel',(x,front-.283,.79),(ww-.08,.025,.44),body,.010)
 box('Door transom',(x,front-.285,1.62),(ww,.035,.075),'cream',.006)
 box('Vertical door stile',(x,front-.287,1.52),(.07,.045,1.54),'cream',.008)
 cylinder('Brass pull',(x+.27,front-.30,1.10),(x+.27,front-.30,1.37),.037,'brass',10)
# Full-width covered porch for visitor, compact industrial entrance
# for logging hall, both with open approach void and authentic trusses.
pw=3.80 if kind=='visitor' else 2.48
yf=-d/2+.22
box('Raised open porch deck',(cx,(yf+front)/2,.19),(pw+.22,front-yf+.13,.34),'deck',.035)
for x in (cx-pw/2+.18,cx+pw/2-.18):
 box('Fieldstone porch pier',(x,yf+.13,.52),(.42,.43,.48),'stone_lite',.034)
 box('Heavy timber post',(x,yf+.13,1.65),(.21,.22,1.80),'timber',.025)
 for dx in (-.34,.34):beam('Timber knee brace',(x,yf+.13,1.97),(x+dx,yf+.13,2.37),.10,.14,'cedar_dark')
beam('Massive porch lintel',(cx-pw/2,yf+.12,2.41),(cx+pw/2,yf+.12,2.41),.21,.20,'timber')
gable('Entry cross gable',cx-pw/2-.12,cx+pw/2+.12,yf-.13,front+.74,2.50,1.40 if kind=='visitor' else 1.17,'y')
# Actual face truss with collar tie and exposed joinery. Keep its fascia in
# front of the gable itself so the doorway reads across the approach.
for x in (cx-pw/2+.13,cx+pw/2-.13):
 beam('Gable timber rafter',(x,yf-.10,2.50),(cx,yf-.10,3.76 if kind=='visitor' else 3.55),.13,.12,'timber')
beam('Gable collar tie',(cx-pw/2+.43,yf-.15,2.78),(cx+pw/2-.43,yf-.15,2.78),.12,.11,'timber')
beam('King post',(cx,yf-.15,2.78),(cx,yf-.15,3.64 if kind=='visitor' else 3.45),.12,.12,'timber')
# Distinct carved region emblems: pine/water disc vs crosscut saw blades.
if kind=='visitor':
 cylinder('Bronze trail crest',(cx,yf-.17,3.10),(cx,yf-.24,3.10),.28,'brass',32)
 cylinder('Enamel trail crest',(cx,yf-.24,3.10),(cx,yf-.27,3.10),.24,'green',32)
 for xx,zz in [(cx-.10,3.12),(cx+.10,3.12),(cx,3.19)]:
  bpy.ops.mesh.primitive_cone_add(vertices=3,radius1=.10,depth=.20,location=(xx,yf-.29,zz));o=put(bpy.context.object,'Carved pine emblem','cream');o.scale.y=.12
else:
 # Hand-set saw teeth and wooden handles form a real logging exhibit.
 for side in (-1,1):
  a=(cx-side*.60,yf-.22,3.02);b=(cx+side*.60,yf-.22,3.40)
  beam('Crosscut saw blade',a,b,.09,.034,'steel')
  for j in range(12):
   t=j/11;p=Vector(a).lerp(Vector(b),t)
   bpy.ops.mesh.primitive_cone_add(vertices=3,radius1=.055,depth=.082,location=(p.x,p.y-.018,p.z-.065));o=put(bpy.context.object,'Individual saw tooth','steel');o.scale.y=.30
  for p in (a,b):box('Ash saw handle',p,(.16,.115,.16),'cedar_dark',.038)
# Exterior benches and discreet restrained wall lanterns.
for side in (-1,1):
 x=cx+side*(pw/2+.55)
 if abs(x)<w/2-.55:
  box('Cedar bench seat',(x,front-.28,.65),(.65,.50,.13),'deck',.025)
  for xx in (x-.22,x+.22):box('Bench legs',(xx,front-.28,.39),(.13,.30,.40),'timber',.015)
  box('Metal lantern housing',(x,front-.24,2.14),(.20,.22,.36),'timber',.025)
  box('Lantern inset glass',(x,front-.365,2.14),(.14,.035,.25),'gold',.012)
objs=list(bpy.context.scene.objects);bpy.context.view_layer.update()
# Export native model format from evaluated Blender geometry using same
# right-handed coordinate convention as the repository's furniture kit.
groups={}
for obj in objs:
 if obj.type!='MESH':continue
 me=obj.data;me.calc_loop_triangles();nm=obj.matrix_world.to_3x3().inverted().transposed()
 for tri in me.loop_triangles:
  if tri.area<1e-9:continue
  mat=me.materials[tri.material_index];d=groups.setdefault(mat.name,{'positions':[],'normals':[],'indices':[],'base_color':[round(v,6) for v in mat.diffuse_color],'material':mat.name,'lookup':{}})
  for vi,li in zip(tri.vertices,tri.loops):
   v=obj.matrix_world@me.vertices[vi].co;n=(nm@me.corner_normals[li].vector).normalized();p=(round(v.x,6),round(v.z,6),round(-v.y,6));q=(round(n.x,6),round(n.z,6),round(-n.y,6));key=p+q
   if key not in d['lookup']:d['lookup'][key]=len(d['positions'])//3;d['positions'].extend(p);d['normals'].extend(q)
   d['indices'].append(d['lookup'][key])
primitives=[]
for _,d in sorted(groups.items()):del d['lookup'];primitives.append(d)
points=[tuple(g['positions'][i:i+3]) for g in primitives for i in range(0,len(g['positions']),3)]
bounds={'min':[min(v[i] for v in points) for i in range(3)],'max':[max(v[i] for v in points) for i in range(3)]}
data={'name':asset,'coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
(runtime/f'{asset}.mesh.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
print('NATIVE TOWER',data['triangle_count'],bounds,flush=True)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out/f'{asset}.glb'),export_format='GLB',use_selection=True,export_apply=True)
# Studio render uses same evaluated objects, with a neutral pedestal for scale.
box('Review stage',(0,0,-.16),(18,14,.30),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-5,-8,12),2000,5,(1,.85,.68)),((5,-3,9),1600,5,(.66,.83,1)),((1,5,12),2200,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(10,-16,10));o=bpy.context.object;o.rotation_euler=(Vector((0,0,2.4))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=15 if kind=="visitor" else 11;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=1400;scene.render.resolution_y=900;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/f'{asset}.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{asset}.blend'),compress=True)
if not snow:bpy.ops.render.render(write_still=True)
