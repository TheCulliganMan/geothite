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
# Two different original Great Lakes navigation forms. White riveted
# breakwater steel versus octagonal cream brick and black iron lantern.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'split_rock'
light='grand_marais_light' if kind=='marais' else 'split_rock_light'
for n,c in {'white':(.84,.88,.86),'ivory':(.81,.73,.53),'mortar':(.63,.58,.45),'sandstone':(.66,.57,.43),'granite':(.37,.42,.44),'black':(.09,.14,.15),'oxide':(.55,.095,.065),'copper':(.23,.40,.38),'glass':(.15,.42,.48),'lens':(.95,.63,.29),'wood':(.32,.12,.066),'reflect':(.75,.88,.86)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.55 if n in ('black','oxide','reflect','copper') else .0;p.inputs['Roughness'].default_value=.22 if n=='glass' else .69
 mats[n]=m
N=32 if kind=='marais' else 8
r=1.25 if kind=='marais' else 1.15
top=5.3 if kind=='marais' else 6.55
upper=.83 if kind=='marais' else .96
wall='white' if kind=='marais' else 'ivory'
trim='oxide' if kind=='marais' else 'black'
def lathe(name,profile,m,N=N,smooth=False):
 vs=[];faces=[];start=math.pi/N
 for rad,z in profile:
  for j in range(N):
   a=start+math.tau*j/N;vs.append((rad*math.cos(a),rad*math.sin(a),z))
 for k in range(len(profile)-1):
  for j in range(N):faces.append((k*N+j,k*N+(j+1)%N,(k+1)*N+(j+1)%N,(k+1)*N+j))
 faces.append(tuple(reversed(range(N))));faces.append(tuple(range((len(profile)-1)*N,len(profile)*N)))
 me=bpy.data.meshes.new(name);me.from_pydata(vs,[],faces);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[m])
 if smooth:
  for f in me.polygons:f.use_smooth=len(f.vertices)==4
 return o
# Chamfered granite foot plinth and separately tapered wall.
lathe('Granite plinth',[(1.43,0),(1.43,.14),(1.35,.20),(1.35,.34)],'granite')
lathe('Tower body',[(r,.34),(r,.52),(upper,top-.18),(upper,top)],wall,smooth=kind=='marais')
if kind=='marais':
 for z in (1.22,2.35,3.55,4.70):
  rr=r+(upper-r)*(z-.34)/(top-.34)
  lathe('Rolled steel horizontal seam',[(rr+.016,z-.025),(rr+.016,z+.025)],'reflect')
else:
 # Painted ochre masonry arrises: subtle course rings and staggered
 # joints on every face, offset individually with the actual taper.
 for i in range(20):
  z=.43+i*.294;rr=r+(upper-r)*(z-.34)/(top-.34);lathe('Recessed lime mortar course',[(rr+.009,z),(rr+.009,z+.021)],'mortar')
  for j in range(8):
   a=math.tau*j/8;side=Vector((math.cos(a),math.sin(a),0));tan=Vector((-math.sin(a),math.cos(a),0))
   for off in ((-.27,.27) if i%2 else (0.,)):
    p=side*(rr*math.cos(math.pi/8)+.018)+tan*off
    o=box('Staggered masonry joint',(p.x,p.y,z+.16),(.022,.018,.26),'mortar',.002);o.rotation_euler.z=a+math.pi/2
# Front red/dark heritage door with stone reveal, lintel, panels, brass knob.
front=-r*math.cos(math.pi/N)
box('Door jamb cut-stone surround',(0,front-.008,1.02),(.76,.16,1.57),'sandstone' if kind!='marais' else 'reflect',.04)
box('Door inset shadow',(0,front-.104,1.02),(.62,.035,1.41),'black',.009)
box('Recessed painted door',(0,front-.13,1.02),(.54,.035,1.34),trim,.015)
for z in (.71,1.27):box('Door raised panel',(0,front-.157,z),(.43,.020,.42),wall if kind=='marais' else 'wood',.021)
cylinder('Brass door knob',(.19,front-.16,1.0),(.19,front-.23,1.0),.042,'gold',12)
box('Granite doorstep',(0,front-.12,.20),(.83,.38,.12),'granite',.025)
# Narrow triangular-arched or marine sash windows; real depth and frames.
for z,a in [(2.36,-math.pi/2),(3.48,0),(4.47,math.pi)]:
 rr=r+(upper-r)*(z-.34)/(top-.34)
 p=Vector((math.cos(a),math.sin(a),0))*(rr*math.cos(math.pi/N)+.018)
 for name,dim,shift,m in [('Stone window surround',(.40,.085,.73),0,'sandstone' if kind!='marais' else 'reflect'),('Recessed frame',(.31,.052,.60),.058,'black'),('Marine pane',(.24,.027,.51),.085,'glass')]:
  loc=p+Vector((math.cos(a),math.sin(a),0))*shift;o=box(name,(loc.x,loc.y,z),dim,m,.014);o.rotation_euler.z=a+math.pi/2
 for dz in (-.08,.12):
  loc=p+Vector((math.cos(a),math.sin(a),0))*.11;o=box('Window metal sash',(loc.x,loc.y,z+dz),(.27,.028,.035),trim,.003);o.rotation_euler.z=a+math.pi/2
# Octagonal/circular ornamental gallery corbels and balustrade.
lathe('Gallery corbel band',[(upper,top-.24),(upper+.23,top),(upper+.31,top+.17)],trim)
lathe('Gallery floor',[(1.36,top+.15),(1.36,top+.25)],trim,32)
for i in range(16):
 a=i*math.tau/16;p=(1.25*math.cos(a),1.25*math.sin(a))
 cylinder('Gallery railing upright',(p[0],p[1],top+.25),(p[0],p[1],top+.75),.028,trim,10)
for z in (top+.48,top+.75):
 bpy.ops.mesh.primitive_torus_add(major_segments=48,minor_segments=8,location=(0,0,z),major_radius=1.25,minor_radius=.035);put(bpy.context.object,'Continuous iron gallery rail',trim)
# Real glazed lantern, mullions and circular Fresnel-ring optic. Blue panes
# are opaque stylized glass in native material format, not a pasted sprite.
lantern=.76;low=top+.25;high=top+1.42
lathe('Lantern base',[(.9,low),(.9,low+.17),(.78,low+.25)],trim,16)
for j in range(12):
 a=j*math.tau/12;b=(j+1)*math.tau/12
 p=(lantern*math.cos(a),lantern*math.sin(a));q=(lantern*math.cos(b),lantern*math.sin(b))
 cylinder('Lantern vertical mullion',(p[0],p[1],low+.25),(p[0],p[1],high),.043,trim,10)
 # leave alternating gaps so that original Fresnel lens can be seen
 if j%2==0:
  beam('Faceted marine glazing',(p[0],p[1],low+.57),(q[0],q[1],low+.57),.010,.010,'reflect')
  verts=[(p[0]*.98,p[1]*.98,low+.27),(q[0]*.98,q[1]*.98,low+.27),(q[0]*.98,q[1]*.98,high-.06),(p[0]*.98,p[1]*.98,high-.06)]
  me=bpy.data.meshes.new('Glazed pane');me.from_pydata(verts,[],[(0,1,2,3)]);o=bpy.data.objects.new('Marine glazing facet',me);bpy.context.collection.objects.link(o);o.data.materials.append(mats['glass'])
lathe('Lens drum',[(.31,low+.39),(.43,low+.53),(.46,low+.68),(.43,low+.81),(.31,low+.95)],'lens',32,True)
for z,rr in [(low+.45,.37),(low+.55,.435),(low+.67,.465),(low+.79,.44),(low+.91,.35)]:
 bpy.ops.mesh.primitive_torus_add(major_segments=40,minor_segments=8,location=(0,0,z),major_radius=rr,minor_radius=.025);put(bpy.context.object,'Fresnel prismatic ring','reflect')
# Directional polished backing and clear prismatic aperture give the
# rotating optical assembly a visible facing instead of a symmetric
# drum that appears stationary when spun. Remains entirely inside lantern.
box('Lens rotating reflector backing',(0,.37,low+.66),(.62,.10,.49),'black',.035)
box('Lens polished reflector inner',(0,.307,low+.66),(.52,.035,.40),'reflect',.024)
box('Lens brass focal aperture',(0,-.43,low+.65),(.29,.045,.32),'lens',.025)
for x in (-.11,0,.11):box('Lens aperture prismatic ribs',(x,-.462,low+.65),(.035,.027,.28),'reflect',.005)
lathe('Lantern roof gutter',[(.95,high),(.95,high+.12)],trim,32)
lathe('Stepped metal dome',[(.95,high+.12),(.87,high+.28),(.64,high+.56),(.38,high+.78),(.09,high+.91)],trim,32,True)
cylinder('Roof finial',(0,0,high+.85),(0,0,high+1.17),.075,'gold',16)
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

optics=[o for o in objs if o.name.startswith(('Lens drum','Fresnel prismatic ring','Lens rotating reflector','Lens polished reflector','Lens brass focal aperture','Lens aperture prismatic ribs'))]
stationary=[o for o in objs if o not in optics]
export_model(light,stationary)
if kind!='marais':
 export_model('coastal_lighthouse_optics',optics,(0,0,low+.66))
 bpy.ops.object.select_all(action='DESELECT')
 for o in optics:o.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/'coastal_lighthouse_optics.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out/f'{light}.glb'),export_format='GLB',use_selection=True,export_apply=True)
# Studio render uses same evaluated objects, with a neutral pedestal for scale.
box('Review stage',(0,0,-.16),(8,8,.30),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-5,-8,12),2000,5,(1,.85,.68)),((5,-3,9),1600,5,(.66,.83,1)),((1,5,12),2200,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-12,12));o=bpy.context.object;o.rotation_euler=(Vector((0,0,4.2))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=10.7;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=900;scene.render.resolution_y=1200;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/f'{light}.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{light}.blend'),compress=True)
bpy.ops.render.render(write_still=True)
