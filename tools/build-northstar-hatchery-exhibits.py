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
# Original static specimens from the actual Northstar packed sprite designs.
# RGB anchor values are the 2603 verified indexed normal.gbcpal colors.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'pikeling'
asset='hatchery_'+kind
P={
 'pikeling':((.645161,.806452,.483871),(.225806,.387097,.290323)),
 'jiglet':((.935484,.677419,.258065),(.225806,.451613,.612903)),
 'keypout':((.580645,.806452,.709677),(.258065,.322581,.483871)),
 'rillbow':((.741935,.838710,.806452),(.193548,.419355,.483871)),
}
def material(n,c,rough=.36):
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*(v/12.92 if v<.04045 else ((v+.055)/1.055)**2.4 for v in c),1);p.inputs['Roughness'].default_value=rough;mats[n]=m
def ball(name,loc,scale,m,N=24):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=N,ring_count=N//2,radius=1,location=loc);o=put(bpy.context.object,name,m);o.scale=scale;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 for f in o.data.polygons:f.use_smooth=True
 return o
def curve_tube(name,pts,r,m):
 cu=bpy.data.curves.new(name,'CURVE');cu.dimensions='3D';cu.resolution_u=12;cu.bevel_depth=r;cu.bevel_resolution=3
 sp=cu.splines.new('BEZIER');sp.bezier_points.add(len(pts)-1)
 for b,p in zip(sp.bezier_points,pts):b.co=p;b.handle_left_type='AUTO';b.handle_right_type='AUTO'
 o=bpy.data.objects.new(name,cu);bpy.context.collection.objects.link(o);o.data.materials.append(mats[m]);bpy.ops.object.select_all(action='DESELECT');o.select_set(True);bpy.context.view_layer.objects.active=o;bpy.ops.object.convert(target='MESH');return o
def solid_fin(name,outline,m):
 if outline[0]==outline[-1]:outline=outline[:-1]
 n=len(outline);center=tuple(sum(p[k] for p in outline)/n for k in range(3))
 verts=[(x,y+side*.025,z) for side in (-1,1) for x,y,z in outline]+[(center[0],center[1]-.025,center[2]),(center[0],center[1]+.025,center[2])]
 fs=[]
 for i in range(n):
  j=(i+1)%n;fs.extend([(2*n,j,i),(2*n+1,i+n,j+n),(i,j,j+n,i+n)])
 me=bpy.data.meshes.new(name);me.from_pydata(verts,[],fs);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[m])
 mod=o.modifiers.new('Soft fin edge','BEVEL');mod.width=.012;mod.segments=2;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
 return o
if kind!='reef':
 light,dark=P[kind]
 def mix(a,b,t):return tuple(x*(1-t)+y*t for x,y in zip(a,b))
 material('native_light',light);material('native_dark',dark);material('native_mid',mix(light,dark,.48))
 material('belly',mix(light,(.94,.98,.95),.65));material('shadow',mix(dark,(.035,.06,.075),.45));material('fin_edge',mix(light,(.9,.94,.98),.25));material('eye_white',(.95,.96,.91),.19);material('eye_iris',mix(light,dark,.40),.20);material('eye_pupil',(.014,.025,.030),.16);material('eye_shine',(.98,.99,.97),.14)
 # Stations along the real head-tail axis: x=-tail, x=+head.
 if kind=='pikeling':
  stations=[(-.94,.035,.04,.0),(-.80,.07,.08,.0),(-.58,.14,.14,.01),(-.31,.21,.18,.025),(-.05,.23,.19,.033),(.22,.20,.17,.02),(.46,.17,.14,.01),(.62,.12,.09,.02),(.76,.070,.065,.01),(.86,.025,.022,.01)]
 elif kind=='jiglet':
  stations=[(-.70,.03,.035,-.04),(-.58,.10,.12,-.03),(-.39,.24,.24,-.01),(-.12,.33,.30,.0),(.13,.36,.34,.015),(.35,.31,.29,.018),(.50,.21,.22,.015),(.62,.10,.14,.015),(.66,.02,.03,.015)]
 elif kind=='keypout':
  stations=[(-1.03,.025,.030,.06),(-.87,.075,.07,.015),(-.60,.11,.10,-.02),(-.30,.15,.13,-.02),(0,.17,.15,.0),(.26,.20,.16,.0),(.48,.20,.15,.01),(.65,.15,.11,.0),(.72,.138,.10,-.012),(.79,.075,.055,-.01)]
 else:
  stations=[(-.89,.03,.04,.28),(-.74,.08,.095,.19),(-.54,.15,.17,.10),(-.30,.23,.25,0),(-.04,.28,.29,.025),(.23,.29,.27,.025),(.43,.23,.20,.025),(.57,.15,.135,.02),(.67,.065,.065,.015),(.72,.02,.018,.015)]
 verts=[];faces=[];mats_ids=[];N=32
 for x,width,height,z in stations:
  for j in range(N):
   a=j*math.tau/N;verts.append((x,width*math.sin(a),z+height*math.cos(a)))
 for i in range(len(stations)-1):
  for j in range(N):
   faces.append((i*N+j,i*N+(j+1)%N,(i+1)*N+(j+1)%N,(i+1)*N+j))
   z=math.cos((j+.5)*math.tau/N)
   if kind=='jiglet':idx=0 if z>.27 or (.05<z<.27 and i%3==1) else 1 if z<.05 else 2
   elif kind=='keypout':idx=1 if z>.22 or (-.12<z<.22 and (i+j)%4==0) else 0 if z>-.42 else 3
   elif kind=='rillbow':idx=1 if z>.54 or (.05<z<.50 and i%3==1) else 3 if z<-.12 else 2
   else:idx=1 if z>.56 or (.0<z<.55 and i%2==0) else 0 if z>-.40 else 3
   mats_ids.append(idx)
 faces.extend([tuple(reversed(range(N))),tuple(range((len(stations)-1)*N,len(stations)*N))]);mats_ids.extend([1,0])
 me=bpy.data.meshes.new('Anatomical longitudinal closed loft');me.from_pydata(verts,[],faces);me.update();o=bpy.data.objects.new('Anatomical sculpted body',me);bpy.context.collection.objects.link(o)
 for n in ('native_light','native_dark','native_mid','belly'):me.materials.append(mats[n])
 for p,m in zip(me.polygons,mats_ids):p.material_index=m;p.use_smooth=True
 mod=o.modifiers.new('Subdivision sculpt finish','SUBSURF');mod.levels=2;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
 # Characteristic fins and fins' real rib curves. All shapes follow
 # species-specific tail/crest silhouettes from the exact packed sprite.
 if kind=='jiglet':
  curve_tube('Hooked blue lure tail',[(-.60,0,-.025),(-.88,0,.10),(-1.05,0,.41),(-1.02,0,.69),(-.84,0,.72),(-.73,0,.58)],.075,'native_dark')
  curve_tube('Ivory segmented tail highlight',[(-.93,-.035,.20),(-1.05,-.035,.40),(-1.02,-.035,.60),(-.86,-.035,.68)],.025,'fin_edge')
  curve_tube('Gold dorsal lure stalk',[(.14,0,.31),(.20,0,.48),(.05,0,.59)],.045,'native_light')
  ball('Golden dorsal lure',(.045,0,.61),(.105,.075,.105),'native_light')
 else:
  tx=-.88 if kind=='pikeling' else -1.02 if kind=='keypout' else -.87
  cz=.28 if kind=='rillbow' else .06 if kind=='keypout' else 0.
  if kind=='keypout':
   outline=[(tx,0,cz),(tx-.12,0,cz+.19),(tx-.28,0,cz+.17),(tx-.34,0,cz+.05),(tx-.29,0,cz-.13),(tx-.13,0,cz-.16),(tx,0,cz)]
   fork=.16
  elif kind=='rillbow':
   outline=[(tx,0,cz),(tx-.20,0,cz+.34),(tx-.32,0,cz+.38),(tx-.26,0,cz+.12),(tx-.40,0,cz-.15),(tx-.32,0,cz-.21),(tx,0,cz)]
   fork=.29
  else:
   fork=.27;outline=[(tx,0,0),(tx-.22,0,fork),(tx-.38,0,fork*.74),(tx-.24,0,.015),(tx-.39,0,-fork*.69),(tx-.23,0,-fork),(tx,0,0)]
  solid_fin('Anatomical species caudal fin',outline,'native_dark')
  for a in (-fork*.72,-fork*.30,0,fork*.30,fork*.72):curve_tube('Raised fin ray',[(tx,0,cz),(tx-.13,0,cz+a*.50),(tx-.24,0,cz+a)],.009,'native_mid')
 if kind=='pikeling':outline=[(-.56,0,.10),(-.49,0,.43),(-.30,0,.47),(-.15,0,.16),(-.01,0,.14)]
 elif kind=='keypout':outline=[(-.52,0,.10),(-.45,0,.24),(-.20,0,.27),(-.03,0,.13),(.18,0,.15)]
 elif kind=='rillbow':outline=[(-.40,0,.18),(-.22,0,.55),(.02,0,.48),(.13,0,.24),(.24,0,.22)]
 else:outline=[(-.40,0,.17),(-.39,0,.36),(-.17,0,.29),(-.04,0,.22)]
 solid_fin('Species dorsal fin',outline,'native_dark')
 for side in (-1,1):
  if kind=='jiglet':p=[(.21,side*.24,-.05),(-.09,side*.54,-.18),(-.31,side*.52,-.23),(-.35,side*.20,-.11)]
  else:p=[(.18,side*.15,-.07),(-.13,side*.31,-.19),(-.30,side*.28,-.16),(-.13,side*.12,-.11)]
  solid_fin('Swept paired pectoral fin',p,'native_dark' if kind!='jiglet' else 'native_light')
  for j in range(3):
   curve_tube('Pectoral fin raised ray',[p[0],(p[1][0]+j*.055,p[1][1],p[1][2]+j*.025),p[2]],.012,'native_mid')
  # Actual embossed eye and iris, black center/white catchlight, mouth
  # and gill sculpt. Position varies to match each species' head profile.
  xx=.52 if kind=='pikeling' else .39 if kind=='jiglet' else .61 if kind=='keypout' else .48
  yy=side*(.12 if kind=='pikeling' else .265 if kind=='jiglet' else .14 if kind=='keypout' else .20)
  zz=.075 if kind!='jiglet' else .115
  er=.078 if kind!='jiglet' else .118
  ball('Raised glossy sclera',(xx,yy,zz),(er,er*.50,er),'eye_white')
  ball('Colored round iris',(xx+.014,yy+side*er*.35,zz),(er*.65,er*.25,er*.68),'eye_iris')
  ball('Defined black pupil',(xx+.021,yy+side*er*.53,zz),(er*.40,er*.21,er*.49),'eye_pupil')
  ball('Eye white glint',(xx+.033,yy+side*er*.71,zz+er*.20),(er*.15,er*.12,er*.15),'eye_shine',12)
  curve_tube('Dark gill crescent',[(xx-.15,yy*.94,zz*.65),(xx-.23,yy*1.03,zz-.016),(xx-.18,yy*.89,zz-.07)],.009,'shadow')
  curve_tube('Mouth groove',[(xx+.09,yy*.50,zz-.065),(xx+.15,yy*.30,zz-.075),(xx+.19,0,zz-.065)],.009,'shadow')
 if kind=='keypout':curve_tube('Signature chin barbel',[(.72,0,-.08),(.66,0,-.20),(.53,0,-.26),(.49,0,-.17)],.027,'native_light')
else:
 # Freshwater nursery bed: layered rounded basalt, fine golden gravel,
 # driftwood and curved ribbon-leaf aquatic plants, not tropical coral.
 for n,c in {'gravel':(.52,.48,.32),'gravel2':(.66,.61,.43),'gravel3':(.34,.36,.29),'rock':(.35,.43,.42),'rock2':(.46,.50,.44),'wood_fresh':(.35,.23,.13),'leaf':(.14,.40,.24),'leaf2':(.30,.60,.29),'leaf3':(.43,.64,.27)}.items():material(n,c,.63)
 import random
 rng=random.Random(1927)
 for i in range(70):
  x=rng.uniform(-1.6,1.6);y=rng.uniform(-.68,.68);r=rng.uniform(.045,.115)
  ball('Small naturally rounded gravel',(x,y,r*.44),(r,r*.72,r*.49),['gravel','gravel2','gravel3'][i%3],10)
 for i,(x,y,r) in enumerate([(-1.14,-.15,.35),(-.72,.23,.27),(.61,.22,.31),(1.15,-.23,.40),(.97,.23,.19)]):
  o=ball('Weathered submerged basalt',(x,y,r*.45),(r,r*.76,r*.61),'rock' if i%2 else 'rock2',18);o.rotation_euler.z=i*.56
 curve_tube('Curved driftwood root',[(-.53,-.17,.12),(-.22,-.13,.28),(.28,-.10,.38),(.68,-.02,.21)],.066,'wood_fresh')
 curve_tube('Driftwood branch',[(.04,-.115,.32),(.12,.18,.46),(.40,.31,.52)],.035,'wood_fresh')
 for i,(x,y) in enumerate([(-1.25,.27),(-.72,-.31),(.62,-.22),(1.31,.29)]):
  for j in range(4):
   bend=(j-1.5)*.13;H=.35+.11*((i+j)%3);sp=[(x,y,.05),(x+bend*.24,y+.06,H*.45),(x+bend*.66,y+.09,H*.72),(x+bend,y+.12,H)]
   verts=[]
   for k,p in enumerate(sp):
    rr=.07*(1-k/4)+.006;verts.extend([(p[0]-rr,p[1],p[2]),(p[0]+rr,p[1],p[2])])
   fs=[(i*2,i*2+1,i*2+3,i*2+2)for i in range(3)];me=bpy.data.meshes.new('Curving ribbon leaf');me.from_pydata(verts,[],fs);o=bpy.data.objects.new('Freshwater aquatic leaf',me);bpy.context.collection.objects.link(o);me.materials.append(mats[['leaf','leaf2','leaf3'][(i+j)%3]]);mod=o.modifiers.new('Leaf thickness','SOLIDIFY');mod.thickness=.012;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name)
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
box('Review stage',(0,0,-.58),(4,3,.15),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-3,-5,6),350,5,(1,.85,.68)),((4,-3,5),300,5,(.66,.83,1)),((1,4,5),400,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.05))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(3,-5,3));o=bpy.context.object;o.rotation_euler=(Vector((0,0,.05))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=3.75 if kind=="reef" else 2.9;scene.camera=o
scene.view_settings.view_transform='Standard';scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=950;scene.render.resolution_y=700;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/f'{asset}.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{asset}.blend'),compress=True)
bpy.ops.render.render(write_still=True)
