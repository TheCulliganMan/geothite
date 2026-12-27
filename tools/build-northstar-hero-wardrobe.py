"""Northstar hero and field ranger: original editable Blender wardrobe.
blender -b --threads 2 --python tools/build-northstar-hero-wardrobe.py -- OUTPUT
Source dimensions are native bind space, +Y up/+Z forward. Runtime imports
evaluated closed geometry, semantic colors and the original weighted bones.
"""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
kit=bpy.data.collections.new('Northstar / hero wardrobe sources');scene.collection.children.link(kit)
parts=[]
palette={'cloth':(.025,.10,.29,1),'shade':(.014,.035,.075,1),'edge':(.13,.37,.64,1),
 'stitch':(.54,.74,.92,1),'rubber':(.89,.85,.73,1),'sole':(.04,.037,.055,1),
 'leather':(.50,.12,.075,1),'accent':(.90,.33,.12,1),'hardware':(.82,.55,.20,1),
 'hair':(.14,.075,.036,1),'hair-shadow':(.063,.025,.013,1),'hair-glint':(.27,.14,.064,1)}
materials={}
for n,c in palette.items():
 m=bpy.data.materials.new(n);m.diffuse_color=c;m.use_nodes=True
 b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=c
 b.inputs['Roughness'].default_value=.48 if n=='hardware' else .75
 b.inputs['Metallic'].default_value=.45 if n=='hardware' else 0.
 materials[n]=m
def to_bl(p):x,y,z=p;return(x,-z,y)
def native(p):return[round(p.x,6),round(p.z,6),round(-p.y,6)]
def make(group,name,bone,role,verts,faces,sub=0,bevel=0.0):
 label=group+' / '+name
 me=bpy.data.meshes.new(label);me.from_pydata([to_bl(p)for p in verts],[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 ob=bpy.data.objects.new(label,me);kit.objects.link(ob);me.materials.append(materials[role]);ob['native_bone']=bone;ob['material_role']=role
 for p in me.polygons:p.use_smooth=True
 if sub:
  mod=ob.modifiers.new('Smooth tailored seams','SUBSURF');mod.levels=sub;mod.render_levels=sub
 if bevel:
  mod=ob.modifiers.new('Round sewn edge','BEVEL');mod.width=bevel;mod.segments=2
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get()
 ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles()
 pos=[native(v.co)for v in m.vertices];norm=[native(v.normal)for v in m.vertices]
 parts.append(dict(group=group,name=name,bone=bone,role=role,positions=pos,normals=norm,indices=[i for t in m.loop_triangles for i in t.vertices]))
 ev.to_mesh_clear();return ob
def rings(group,name,bone,role,profile,cols=24,sub=1,shape=.68):
 verts=[];faces=[]
 for y,rx,rz,z0,x0 in profile:
  for k in range(cols):
   a=2*math.pi*k/cols; x=math.sin(a);z=math.cos(a)
   # Flatten curved center and heel while retaining explicit convex silhouette.
   verts.append((x0+rx*math.copysign(abs(x)**shape,x),y,z0+rz*math.copysign(abs(z)**shape,z)))
 for j in range(len(profile)-1):
  for k in range(cols):
   a=j*cols+k;b=j*cols+(k+1)%cols;faces.append((a,b,b+cols,a+cols))
 faces += [tuple(range(cols-1,-1,-1)),tuple(range((len(profile)-1)*cols,len(profile)*cols))]
 return make(group,name,bone,role,verts,faces,sub)
def tube(group,name,bone,role,pts,r,cols=8,sub=0):
 verts=[];faces=[]
 for j,p in enumerate(pts):
  p=Vector(p);d=(Vector(pts[min(j+1,len(pts)-1)])-Vector(pts[max(j-1,0)])).normalized()
  guide=Vector((0,1,0)) if abs(d.y)<.85 else Vector((0,0,1))
  a=d.cross(guide).normalized();b=d.cross(a).normalized()
  for k in range(cols):
   f=k/cols*math.tau;verts.append(tuple(p+r*(math.cos(f)*a+math.sin(f)*b)))
 for j in range(len(pts)-1):
  for k in range(cols):
   i=j*cols+k;n=j*cols+(k+1)%cols;faces.append((i,n,n+cols,i+cols))
 faces += [tuple(range(cols-1,-1,-1)),tuple(range((len(pts)-1)*cols,len(pts)*cols))]
 return make(group,name,bone,role,verts,faces,sub)
# Hero cap: tailored deeper front panels and a fully recognizable curved bill.
profile=[(3.345,.602,.568,-.035,0),(3.385,.638,.608,-.042,0),
 (3.49,.641,.602,-.048,0),(3.63,.586,.544,-.055,0),
 (3.75,.448,.408,-.07,0),(3.825,.248,.22,-.075,0),(3.844,.071,.07,-.071,0)]
rings('cap','six panel dome','Head','cloth',profile,36,1,.91)
# raised crown seam groups, curved profile follows the six panel joins.
for a in [math.pi/6+i*math.pi/3 for i in range(6)]:
 pts=[(rx*math.sin(a),y+.004,z0+rz*math.cos(a)) for y,rx,rz,z0,_ in profile[1:]]
 tube('cap','topstitched panel seam','Head','edge',pts,.010,7,1)
rings('cap','top button','Head','shade',[(3.838,.061,.06,-.07,0),(3.872,.055,.054,-.07,0)],16,1)
# A bill with independent top and bottom skins, upturned center and stitched
# lip. Unlike the old helmet-like frontal profile, it extends forward far
# enough to read from a steep field camera; no change to skull proportions.
def cap_bill(group,widen=1.,length=1.):
 verts=[];faces=[];nx=24;nr=6
 def p(i,j,top):
  a=(i/nx-.5)*math.pi;s=math.sin(a);c=math.cos(a);t=j/nr
  x=s*(.44+.11*t)*widen;z=.30+.23*c+t*length*(.10+.29*c)
  y=3.378+.020*c+.045*t*c*c-.016*t*s*s
  return(x,y+(.021 if top else -.017),z)
 for side in [True,False]:
  for j in range(nr+1):
   for i in range(nx+1):verts.append(p(i,j,side))
 n=(nx+1)*(nr+1)
 for side in range(2):
  for j in range(nr):
   for i in range(nx):
    a=side*n+j*(nx+1)+i;faces.append((a,a+1,a+nx+2,a+nx+1))
 for j in [0,nr]:
  for i in range(nx):
   a=j*(nx+1)+i;faces.append((a,a+1,a+1+n,a+n))
 for i in [0,nx]:
  for j in range(nr):
   a=j*(nx+1)+i;faces.append((a,a+nx+1,a+nx+1+n,a+n))
 make(group,'sculpted curve bill','Head','shade',verts,faces,0,.006)
 for j in [nr-1,nr]:
  pts=[p(i,j,True) for i in range(1,nx)]
  pts=[(x,y+.005,z) for x,y,z in pts]
  tube(group,'stitched curved bill lip','Head','stitch' if j==nr else 'edge',pts,.009 if j==nr else .006,7,1)
cap_bill('cap')
# Ranger field cap is its own style: broad sun visor and crown patch. It
# inherits ranger greens, gold rank hardware and the actual model's face.
cap_bill('ranger',1.085,1.12)
# Anime sweep fringe beneath the hero cap: four asymmetric tapered hair
# volumes, attached to the native skull. Curves deliberately frame rather
# than cover both eye whites. Hair color is selected by the existing editor.
def lock_mesh(name,role,control,radii):
 cols=12;rows=16;verts=[];faces=[]
 points=[Vector(p) for p in control]
 for j in range(rows+1):
  t=j/rows; u=1-t
  p=u**3*points[0]+3*u*u*t*points[1]+3*u*t*t*points[2]+t**3*points[3]
  d=(3*u*u*(points[1]-points[0])+6*u*t*(points[2]-points[1])+3*t*t*(points[3]-points[2])).normalized()
  x=d.cross(Vector((0,0,1))).normalized();z=x.cross(d).normalized()
  # Broad elliptical outer lock, tapering to a pointed swept tip.
  r=math.sin(math.pi*t)**.54
  width=r*(radii[0]*(1-t)+radii[1]*t)
  n=1 if j in (0,rows) else cols
  for k in range(n):
   a=2*math.pi*k/cols
   verts.append(tuple(p+width*(math.cos(a)*x+.7*math.sin(a)*z)))
 def idx(j,k):return 1+(j-1)*cols+k%cols
 for k in range(cols):
  faces.append((0,idx(1,k),idx(1,k+1)))
  for j in range(1,rows-1):faces.append((idx(j,k),idx(j+1,k),idx(j+1,k+1),idx(j,k+1)))
  faces.append((idx(rows-1,k),len(verts)-1,idx(rows-1,k+1)))
 make('sweep',name,'Head',role,verts,faces,1)
lock_mesh('left swept fringe','hair',[(-.13,3.48,.37),(-.21,3.36,.55),(-.30,3.28,.53),(-.45,3.126,.31)],(.115,.09))
lock_mesh('left narrow companion','hair-glint',[(-.31,3.45,.38),(-.38,3.35,.47),(-.44,3.25,.42),(-.49,3.15,.28)],(.060,.045))
lock_mesh('right temple lock','hair-shadow',[(.24,3.46,.34),(.33,3.34,.46),(.41,3.22,.37),(.438,3.077,.27)],(.09,.065))
lock_mesh('short side swept point','hair',[(.15,3.43,.42),(.21,3.33,.54),(.30,3.28,.49),(.33,3.18,.37)],(.082,.06))

# Original adventure pack outer shell: rounded bottom roll, fuller
# independent front pocket, raised flap and zipper path instead of flat box.
rings('pack','shaped canvas bag','Chest','cloth',
 [(1.435,.278,.166,-.405,0),(1.483,.378,.224,-.42,0),(1.64,.399,.244,-.427,0),
  (1.99,.388,.241,-.426,0),(2.23,.351,.219,-.414,0),(2.36,.266,.16,-.386,0)],24,1,.50)
rings('pack','base leather bumper','Chest','shade',
 [(1.427,.294,.191,-.412,0),(1.464,.379,.232,-.421,0),(1.53,.391,.234,-.423,0)],24,1,.53)
rings('pack','deep bellows front pocket','Chest','edge',
 [(1.550,.281,.069,-.637,0),(1.598,.34,.116,-.637,0),(1.82,.336,.114,-.643,0),(1.915,.303,.081,-.645,0)],24,1,.53)
rings('pack','rain flap','Chest','cloth',
 [(1.892,.31,.103,-.641,0),(1.952,.354,.119,-.636,0),(2.076,.36,.107,-.612,0),
  (2.12,.337,.081,-.588,0)],24,1,.53)
rings('pack','roll-top lid','Chest','edge',
 [(2.078,.365,.236,-.446,0),(2.13,.399,.25,-.443,0),(2.34,.35,.207,-.416,0),(2.398,.278,.164,-.391,0)],24,1,.54)
# A sewn zipper seam follows the bellowed front pouch rather than sitting
# as a horizontal line across an unrelated flat surface.
tube('pack','pocket zipper teeth','Chest','shade',
 [(-.292,1.86,-.71),(-.19,1.893,-.755),(0,1.90,-.767),(.19,1.89,-.755),(.292,1.86,-.71)],.016,8,1)
tube('pack','zipper pull','Chest','hardware',[(.285,1.86,-.731),(.28,1.81,-.766),(.28,1.78,-.771)],.023,8,1)
# Adventure sneakers: custom stitch/fabric groups, distinct toe rubber,
# broad shaped outsole with a flat ground contact. Both feet are weighted
# to their original foot joints; apparel color remains user-selectable.
for s,bone in [(1,'LeftFoot'),(-1,'RightFoot')]:
 x=.317*s
 group='shoe_left' if s>0 else 'shoe_right'
 rings(group,'beveled rubber outsole',bone,'sole',
 [(0.,.164,.307,.025,x),(.010,.192,.326,.025,x),(.031,.204,.334,.025,x),(.053,.199,.33,.025,x)],28,0,.52)
 rings(group,'contrast padded midsole',bone,'rubber',
 [(.042,.192,.329,.025,x),(.06,.201,.336,.025,x),(.086,.193,.325,.026,x),(.104,.177,.312,.026,x)],28,1,.60)
 rings(group,'tailored sneaker upper',bone,'leather',
 [(.087,.176,.298,.023,x),(.125,.19,.314,.017,x),(.179,.175,.29,.006,x),
  (.225,.16,.202,-.058,x),(.286,.14,.14,-.115,x)],24,1,.75)
 rings(group,'padded ankle collar',bone,'shade',
 [(.185,.136,.115,-.139,x),(.22,.147,.125,-.139,x),(.27,.137,.113,-.148,x),(.292,.124,.098,-.15,x)],24,1,.83)
 # Sculpted toe bumper wraps continuously around the front of the shoe.
 rings(group,'ivory toe cap',bone,'rubber',[(.091,.169,.10,.246,x),(.123,.172,.105,.246,x),(.168,.148,.071,.257,x)],20,1,.65)
 for j in range(3):
  y=.206+j*.027;z=.235-.058*j
  tube(group,'crossed lace',bone,'stitch',[(x-.089,y,z),(x,y+.018,z-.025),(x+.089,y+.031,z-.05)],.012,7,1)
 for side in [-1,1]:
  tube(group,'quarter stitching',bone,'accent',[(x+side*.15,.139,.128),(x+side*.169,.158,.049),(x+side*.15,.20,-.061)],.016,8,1)

# Studio proof on actual editable source geometry. Keep native source scene
# components and add separate instances arranged for inspection.
scene['source']='Native weighted wardrobe / original Blender geometry'
(out/'hero-wardrobe.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
# Save source in bind pose first; the studio gallery is a separate file.
bpy.ops.wm.save_as_mainfile(filepath=str((out/'hero-wardrobe.blend').resolve()),compress=True)
groups={'cap':(-2.0,0,-3.345),'ranger':(-.48,0,-3.345),'pack':(.95,0,-1.426),
 'shoe_left':(2.1,.1,0),'shoe_right':(2.1,.1,0),'sweep':(-2.0,0,-3.345)}
# The field ranger shares the tailored crown shape but has its own longer
# visor, native forest-green cloth, and gold-toned stitch material.
for ob in list(kit.objects):
 if ob.name.startswith('cap / ') and 'bill' not in ob.name:
  duplicate=ob.copy();duplicate.data=ob.data.copy();kit.objects.link(duplicate)
  duplicate.name=ob.name.replace('cap / ','ranger / ',1)
for ob in kit.objects:
 g=ob.name.split(' / ')[0]
 ob.location=groups[g]
 if g=='sweep': ob.hide_render=True
 if g=='ranger':
  role=ob.get('material_role','cloth')
  if role in ('cloth','shade','edge','stitch'):
   m=bpy.data.materials.new('Ranger '+role);m.diffuse_color={
    'cloth':(.16,.34,.13,1),'shade':(.085,.17,.067,1),
    'edge':(.31,.50,.23,1),'stitch':(.75,.58,.28,1)}[role]
   m.use_nodes=True;b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=m.diffuse_color;b.inputs['Roughness'].default_value=.72
   ob.data=ob.data.copy();ob.data.materials.clear();ob.data.materials.append(m)
 if g=='pack':
  ob.rotation_euler.z=math.pi
# Add walls/floor, flattering diffuse studio lights, view at source-sized form.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.03));floor=bpy.context.object
mat=bpy.data.materials.new('Studio');mat.diffuse_color=(.075,.11,.17,1);floor.data.materials.append(mat)
scene.world.color=(.17,.19,.22)
for name,pos,power,size in [('Key',(-3,-4,6),750,4),('Fill',(3,-3,3),500,4),('Rim',(0,3,5),850,3)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.name=name;l.data.energy=power;l.data.size=size;l.rotation_euler=(Vector((0,0,.75))-l.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(4.6,-7.9,4.4));cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=6.7;cam.rotation_euler=(Vector((0,0,.52))-cam.location).to_track_quat('-Z','Y').to_euler();scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.samples=16;scene.cycles.use_denoising=True;scene.render.resolution_x=1200;scene.render.resolution_y=760;scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG';scene.render.filepath=str((out/'hero-wardrobe-studio.png').resolve())
bpy.ops.render.render(write_still=True)
print('parts:',len(parts),'vertices:',sum(len(p['positions'])for p in parts),'triangles:',sum(len(p['indices'])//3 for p in parts))
