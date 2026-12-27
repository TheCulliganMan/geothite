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
# Real Great Lakes harbor cooperative and Ely canoe portage outfitter.
# Both original native lots are 12x8 source subtiles; entrance x=3/12.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'harbor'
snow='snow' in sys.argv[sys.argv.index('--')+3:]
asset=('grand_marais_harbor_cooperative' if kind=='harbor' else 'ely_portage_workshop')+('_snow' if snow else '')
for n,c in {'white':(.82,.84,.76),'blue':(.19,.39,.49),'navy':(.065,.20,.29),'blue_lite':(.36,.57,.65),'teal':(.12,.36,.34),'red':(.57,.13,.08),'red2':(.66,.22,.12),'cream':(.88,.79,.56),'cedar':(.51,.27,.12),'cedar_lite':(.65,.40,.18),'wood':(.35,.16,.07),'timber':(.18,.09,.048),'granite':(.30,.36,.37),'granite2':(.45,.50,.48),'granite3':(.38,.41,.36),'mortar':(.25,.27,.25),'glass':(.075,.27,.33),'glass_lite':(.26,.54,.59),'roof':(.16,.28,.23),'roof_trim':(.28,.39,.31),'copper':(.26,.43,.35),'steel':(.37,.43,.44),'gold':(.77,.51,.18),'snow':(.88,.94,.96),'snow_seam':(.75,.83,.87)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.52 if n in ('steel','copper','gold','navy') else .0;p.inputs['Roughness'].default_value=.28 if n.startswith('glass') else .64;mats[n]=m
w,d=6.,4.;front=-1.46;back=1.83;cx=-1.5
h=2.55 if kind=='harbor' else 2.36
roof='snow' if snow else ('blue' if kind=='harbor' else 'roof')
trim='snow_seam' if snow else ('navy' if kind=='harbor' else 'roof_trim')
def panel(name,pts,m):
 me=bpy.data.meshes.new(name);me.from_pydata(pts,[],[tuple(range(len(pts)))]);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[m]);mod=o.modifiers.new('Sheathing thickness','SOLIDIFY');mod.thickness=.05;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name);return o
def roof_gable(name,xa,xb,ya,yb,z,rise,axis='x',cover=roof):
 if axis=='y':xa,xb,ya,yb=ya,yb,xa,xb
 mid=(ya+yb)/2
 def tr(p):return (p[1],p[0],p[2]) if axis=='y' else p
 for pts in [[(xa,ya,z),(xb,ya,z),(xb,mid,z+rise),(xa,mid,z+rise)],[(xa,mid,z+rise),(xb,mid,z+rise),(xb,yb,z),(xa,yb,z)]]:
  panel(name,[tr(p) for p in pts],cover)
 for xx in (xa,xb):panel('Closed triangular gable end',[tr((xx,ya,z)),tr((xx,yb,z)),tr((xx,mid,z+rise))],'white' if kind=='harbor' else 'cedar')
 for j in range(int((xb-xa)/.27)+1):
  x=xa+.025+j*.27
  if x>xb-.02:continue
  beam('Standing seam roof rib',tr((x,ya,z+.035)),tr((x,mid,z+rise+.035)),.021,.022,trim)
  beam('Standing seam roof rib',tr((x,mid,z+rise+.035)),tr((x,yb,z+.035)),.021,.022,trim)
 for y in (ya,yb):beam('Timber fascia',tr((xa,y,z)),tr((xb,y,z)),.07,.08,'navy' if kind=='harbor' else 'wood')
 beam('Metal ridge flash',tr((xa,mid,z+rise+.04)),tr((xb,mid,z+rise+.04)),.05,.05,trim)
def sign(label,x,y,z,width):
 box('Raised shop enamel sign',(x,y,z),(width,.065,.25),'navy' if kind=='harbor' else 'timber',.023)
 bpy.ops.object.text_add(location=(x,y-.043,z-.052),rotation=(math.pi/2,0,0))
 o=bpy.context.object;o.data.body=label;o.data.align_x='CENTER';o.data.size=min(.15,width/(len(label)*.60));o.data.extrude=.005;o.data.bevel_depth=.001;o.data.materials.append(mats['cream']);bpy.ops.object.convert(target='MESH')
def window(x,y,z,ww,hh,side=False):
 n=Vector(((-1 if x<0 else 1),0,0)) if side else Vector((0,-1,0));along=Vector((0,1,0)) if side else Vector((1,0,0));origin=Vector((x,y,z));rot=math.pi/2 if side else 0
 def part(name,off,across,zz,dim,m,be=.014):
  o=box(name,origin+n*off+along*across+Vector((0,0,zz)),dim,m,be);o.rotation_euler.z=rot
 part('Window frame',.04,0,0,(ww+.12,.09,hh+.12),'navy' if kind=='harbor' else 'timber')
 part('Recessed glass',.10,0,0,(ww,.042,hh),'glass')
 part('Window sill',.12,0,-hh/2,(ww+.21,.15,.09),'cream')
 for q in (-ww/3,0,ww/3):part('Window vertical sash',.13,q,0,(.038,.033,hh),'white',.005)
 part('Window horizontal sash',.13,0,.13,(ww,.035,.042),'white',.005)
 part('Reflected upper sky',.125,-ww*.23,hh*.32,(ww*.20,.013,.032),'glass_lite',.004)
def entrance():
 box('Entry surround',(cx,front-.10,1.02),(1.18,.15,1.85),'navy' if kind=='harbor' else 'timber',.026)
 box('Inset entry door',(cx,front-.197,1.02),(.91,.05,1.64),'blue' if kind=='harbor' else 'red',.020)
 box('Glazed upper door pane',(cx,front-.232,1.37),(.75,.021,.67),'glass',.013)
 box('Door glazed mullion',(cx,front-.25,1.37),(.05,.023,.66),'cream',.005)
 box('Door lower raised panel',(cx,front-.23,.56),(.68,.022,.45),'white' if kind=='harbor' else 'cedar_lite',.018)
 cylinder('Brass pull',(cx+.31,front-.27,.87),(cx+.31,front-.27,1.18),.029,'gold',10)
 box('Native entry step',(cx,front-.20,.12),(1.24,.47,.22),'cedar_lite',.019)
box('Foundation',(0,(front+back)/2,.20),(5.72,back-front,.40),'granite',.055)
box('Main body',(0,(front+back)/2,(h+.4)/2),(5.62,back-front-.03,h-.4),'white' if kind=='harbor' else 'mortar',.035)
if kind=='harbor':
 # Marine painted lap siding with broad glazed retail windows.
 for i in range(9):
  z=.48+i*.235
  for y in (front,back):box('Painted clapboard lap',(0,y,z),(5.63,.067,.21),'white' if i%5 else 'blue_lite',.013)
  for x in (-2.81,2.81):box('Side painted lap',(x,(front+back)/2,z),(.063,back-front,.21),'white',.012)
 for x in (-2.77,2.77):
  for y in (front,back):box('Navy corner casing',(x,y,1.45),(.18,.16,2.08),'navy',.017)
 roof_gable('Marine shed main roof',-2.95,2.95,front-.28,back+.12,h+.04,1.16)
 # Raised harbor lookout, asymmetric gabled glazed bay facing port.
 lx=1.48;ly=.60
 box('Harbor watch loft core',(lx,ly,3.12),(1.66,1.75,1.42),'blue',.03)
 window(lx,ly-.90,3.30,1.37,.87)
 for x in (lx-.83,lx+.83):window(x,ly,3.30,1.28,.87,True)
 roof_gable('Red harbor lookout roof',lx-.94,lx+.94,ly-1.01,ly+1.01,3.85,.57,'y','snow' if snow else 'red')
 # Nautical front canopy and full-width boardwalk with individual decking.
 box('Harbor boardwalk beam',(0,front-.22,.095),(5.55,.64,.18),'wood',.025)
 for i in range(22):box('Wharf plank',(-2.67+i*.245,front-.21,.20),(.225,.63,.085),'cedar_lite',.012)
 for x in (-2.5,2.5):
  box('Wharf post',(x,front-.48,.55),(.16,.19,.65),'navy',.025)
  box('Wharf post zinc cap',(x,front-.48,.90),(.22,.23,.075),'steel',.012)
 for x in (-.20,.88,2.03):window(x,front-.05,1.46,.78,1.24)
 entrance();sign('HARBOR CO-OP',cx,front-.16,2.25,1.55)
 # Canvas over the retail counter, with rolled metal support.
 for i in range(10):
  x=-.68+i*.34
  panel('Alternating canvas awning',[(x,front-.09,2.23),(x+.34,front-.09,2.23),(x+.34,front-.58,1.97),(x,front-.58,1.97)],'white' if i%2 else 'blue')
 beam('Awning brass support',(-.68,front-.58,1.96),(2.72,front-.58,1.96),.045,.048,'navy')
 # Life-saving ring, genuine toroidal buoy and rope straps.
 bpy.ops.mesh.primitive_torus_add(major_segments=32,minor_segments=10,location=(2.46,front-.13,.67),major_radius=.23,minor_radius=.068,rotation=(math.pi/2,0,0));put(bpy.context.object,'Harbor safety buoy','red')
 for j in range(4):
  a=j*math.tau/4;p=(2.46+.23*math.cos(a),front-.20,.67+.23*math.sin(a));o=box('Buoy cream strap',p,(.10,.09,.13),'white',.020);o.rotation_euler.y=-a
 # Brass harbor bell on an actual roof bracket above native door.
 beam('Harbor bell bracket',(cx-1.02,front-.10,2.49),(cx-1.02,front-.42,2.49),.035,.04,'navy')
 bpy.ops.mesh.primitive_cone_add(vertices=24,radius1=.14,radius2=.068,depth=.15,location=(cx-1.02,front-.42,2.36));put(bpy.context.object,'Fog bell','gold')
else:
 # Textured Ely gray rock courses: separately beveled, staggered local
 # granite blocks. Heavy wood corners and exposed rafters give outfitter
 # a distinct deep-shadow silhouette, rather than a miniature cabin.
 for j in range(5):
  z=.53+j*.31
  for i in range(13):
   x=-2.70+(i+(j%2)*.5)*.43
   if x>2.70:continue
   for y in (front,back):box('Dressed granite course',(x,y,z),(.40,.10,.27),['granite','granite2','granite3'][(i+j)%3],.021)
  for side in (-1,1):
   for i in range(8):
    y=front+.13+(i+(j%2)*.5)*.40
    if y>back-.05:continue
    box('Return rock course',(side*2.81,y,z),(.10,.37,.27),['granite2','granite3','granite'][(i+j)%3],.021)
 box('Continuous heavy oak sill',(0,(front+back)/2,.44),(5.78,back-front+.10,.10),'wood',.016)
 for x in (-2.77,2.77):
  for y in (front,back):box('Squared timber frame post',(x,y,1.42),(.24,.23,2.02),'wood',.027)
 box('Timber upper frieze',(0,front-.07,2.18),(5.62,.18,.34),'cedar',.018)
 roof_gable('Deep timber pitched roof',-2.99,2.99,front-.40,back+.13,h+.03,1.53)
 for x in (-2.65,-1.92,-1.19,-.46,.27,1.00,1.73,2.46):box('Exposed roof rafter ends',(x,front-.25,2.26),(.13,.53,.17),'wood',.018)
 # Tall central entry gable, angled knee-braces, and sheltered gear display.
 for x in (cx-.64,cx+.64):
  box('Timber awning post',(x,front-.31,1.05),(.16,.17,1.90),'wood',.020)
  beam('Knee brace',(x,front-.31,1.77),(cx,front-.31,2.08),.075,.095,'cedar')
 roof_gable('Outfitter entry canopy',cx-.81,cx+.81,front-.51,front+.61,2.11,.72,'y')
 entrance();sign('PORTAGE',cx,front-.51,2.42,1.15)
 # Large retail window offset from actual entry. Smaller return windows and
 # the paddles remain attached to the blocked building, never on approach.
 window(.17,front-.07,1.40,1.31,1.22);window(1.84,front-.07,1.40,1.31,1.22)
 # Original full-depth cedar canoe hung lengthwise above the display bays.
 # Nine stations establish an actual wooden curved hull and raised gunwale.
 stations=[(-1.34,0.03,.15),(-1.08,.20,.07),(-.72,.30,0),(-.34,.35,-.025),(0,.37,-.035),(.34,.35,-.025),(.72,.30,0),(1.08,.20,.07),(1.34,.03,.15)]
 vx=1.02;vy=front-.29;vz=2.37
 verts=[];faces=[]
 for x,half,rocker in stations:
  for j in range(11):
   a=j*math.pi/10;verts.append((vx+x,vy+half*math.cos(a),vz+rocker-.20*math.sin(a)))
 for i in range(len(stations)-1):
  for j in range(10):faces.append((i*11+j,i*11+j+1,(i+1)*11+j+1,(i+1)*11+j))
 me=bpy.data.meshes.new('Curved original cedar canoe hull');me.from_pydata(verts,[],faces);o=bpy.data.objects.new('Real sculpted portage canoe',me);bpy.context.collection.objects.link(o);me.materials.append(mats['red2']);mod=o.modifiers.new('Cedar shell thickness','SOLIDIFY');mod.thickness=.024;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
 for a,b in zip(stations,stations[1:]):
  for side in (-1,1):
   beam('Ash canoe gunwale',(vx+a[0],vy+side*a[1],vz+a[2]),(vx+b[0],vy+side*b[1],vz+b[2]),.025,.025,'cream')
 for x,half,z in stations[1:-1]:
  beam('Canoe thwart',(vx+x,vy-half,vz+z-.025),(vx+x,vy+half,vz+z-.025),.026,.031,'cedar_lite')
 # Paddles are true three-dimensional shapes hung vertically on rear bay.
 for x in (-2.54,2.61):
  cylinder('Ash paddle shaft',(x,front-.26,.70),(x,front-.26,1.74),.033,'cedar_lite',10)
  bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=8,radius=.18,location=(x,front-.267,.55));o=put(bpy.context.object,'Paddle blade','cedar_lite');o.scale=(.58,.16,1.49)
  box('Rounded paddle T grip',(x,front-.26,1.78),(.17,.068,.07),'wood',.023)
 # Low rustic granite chimney and standing metal cap, within rear roof line.
 for j in range(7):box('Granite chimney course',(-2.14,back-.58,2.81+j*.20),(.39,.39,.19),['granite','granite2'][j%2],.021)
 box('Chimney rain cap',(-2.14,back-.58,4.13),(.51,.51,.15),'steel',.019)
for x in (-2.80,2.80):window(x,.53,1.42,1.23,1.11,True)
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
box('Review stage',(0,0,-.16),(12,12,.30),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-5,-8,12),2000,5,(1,.85,.68)),((5,-3,9),1600,5,(.66,.83,1)),((1,5,12),2200,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-13,9));o=bpy.context.object;o.rotation_euler=(Vector((0,0,2.0))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=9.2;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=1150;scene.render.resolution_y=1000;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/f'{asset}.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{asset}.blend'),compress=True)
if not snow:bpy.ops.render.render(write_still=True)
