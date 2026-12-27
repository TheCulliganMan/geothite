"""Editable architectural heritage family: spoon|wheel <glb> <preview.png> <blend>. Native landmark model source."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('spoon','wheel')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native landmark');scene.collection.children.link(model)
stage=bpy.data.collections.new('Studio | excluded from model');scene.collection.children.link(stage)
def mat(name,c,metal=0,rough=.5,em=0):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.use_nodes=True
 p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1)
 p.inputs['Metallic'].default_value=metal;p.inputs['Roughness'].default_value=rough
 if em:p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=em
 return m
M={}
for k,c,m,r,e in [
 ('limestone ivory',(.73,.70,.59),0,.71,0),('limestone shadow',(.45,.43,.33),0,.77,0),
 ('plinth basalt',(.14,.18,.20),.05,.65,0),('anodized navy',(.03,.095,.15),.65,.27,0),
 ('brushed stainless',(.48,.55,.56),.87,.26,0),('copper enamel',(.045,.30,.25),.48,.34,0),
 ('copper lighter',(.085,.39,.32),.55,.32,0),('glass blue',(.028,.135,.19),.38,.13,0),
 ('glass bright',(.09,.27,.34),.29,.16,0),('glass dark',(.018,.075,.102),.36,.15,0),
 ('rubber gasket',(.018,.024,.026),0,.84,0),('roof mineral',(.12,.15,.16),.02,.86,0),
 ('perforated louver',(.23,.28,.29),.67,.44,0),('letter enamel',(.88,.91,.86),.05,.37,0),
 ('light warm',(.96,.73,.36),.03,.32,2.6),('light cool',(.70,.87,.89),.05,.26,1.5),
 ('brass accent',(.78,.44,.13),.68,.27,0),('cleanroom steel',(.52,.60,.60),.35,.36,0),
 ('cleanroom porcelain',(.78,.81,.77),.1,.52,0),('safety teal',(.024,.43,.36),.08,.48,0),
 ('industrial siding',(.26,.34,.38),.48,.51,0),('circuit blue',(.04,.22,.36),.48,.26,0),
 ('brick terra',(.46,.18,.095),0,.75,0),('brick rose',(.58,.25,.14),0,.78,0),('brick umber',(.34,.13,.085),0,.79,0),
 ('mortar',(.59,.51,.39),0,.9,0),('roof slate',(.12,.20,.22),.1,.62,0),
 ('roof clay',(.34,.105,.052),0,.71,0),('roof copper',(.075,.26,.23),.48,.45,0),
 ('oak warm',(.30,.17,.075),0,.55,0),('woodcream',(.81,.73,.52),0,.62,0),
 ('spruce paint',(.065,.22,.16),0,.58,0),('sandstone',(.65,.48,.29),0,.84,0),
 ('ironwork',(.075,.082,.076),.7,.32,0),('plant leaf',(.11,.29,.09),0,.78,0),
 ('plant second',(.23,.41,.11),0,.74,0),('soil',(.15,.09,.045),0,.92,0),
  ('stainless polished',(.68,.76,.80),.92,.16,0),('stainless underside',(.35,.40,.44),.8,.3,0),
 ('lacquer vermilion',(.75,.018,.034),.21,.13,0),('lacquer shadow',(.45,.011,.029),.10,.17,0),
 ('stem bronze',(.18,.075,.025),.45,.32,0),('wheel red enamel',(.76,.035,.035),.26,.30,0),
 ('wheel blue enamel',(.035,.19,.50),.31,.29,0),('wheel teal enamel',(.04,.41,.32),.31,.31,0),
 ('wheel yellow enamel',(.92,.46,.055),.25,.32,0),('wheel cream enamel',(.91,.83,.64),.16,.34,0),
 ]:
 M[k]=mat(k,c,m,r,e)
def move(o,c=model):
 for old in list(o.users_collection):old.objects.unlink(o)
 c.objects.link(o)
def finish(o,material,r=0):
 o.data.materials.append(M[material])
 if r:
  b=o.modifiers.new('Machined radius','BEVEL');b.width=r;b.segments=2 if r>.022 else 1
  n=o.modifiers.new('Weighted normals','WEIGHTED_NORMAL');n.keep_sharp=True;n.weight=50
  bpy.context.view_layer.objects.active=o
  for mod in list(o.modifiers):bpy.ops.object.modifier_apply(modifier=mod.name)
 move(o);return o
# Shared mesh primitives: repeated glazing sills, mullions and panels
# use linked Blender data and a single glTF mesh, not hundreds of copies.
CACHE={}
def box(name,x0,x1,y0,y1,z0,z1,material,r=.022):
 p=((x0+x1)/2,(y0+y1)/2,(z0+z1)/2)
 dim=tuple(round(v,5) for v in (x1-x0,y1-y0,z1-z0))
 assert min(dim)>0,(name,dim)
 r=round(min(r,min(dim)*.24),5);key=(dim,material,r)
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o);return o
 bpy.ops.mesh.primitive_cube_add(size=1,location=p)
 o=bpy.context.object;o.name=name;o.dimensions=dim
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True);finish(o,material,r);CACHE[key]=o.data
 return o
def cyl(name,r,h,p,material,verts=20,rot=None,rim=.012):
 key=(round(r,5),round(h,5),material,verts,round(rim,5))
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o)
 else:
  bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=h,location=p)
  o=bpy.context.object;o.name=name;finish(o,material,rim);CACHE[key]=o.data
 if rot:o.rotation_euler=rot
 return o
def beam(name,a,b,r,material):
 a,b=Vector(a),Vector(b);v=b-a
 o=cyl(name,r,v.length,(a+b)*.5,material,12,rim=0)
 o.rotation_mode='QUATERNION';o.rotation_quaternion=v.to_track_quat('Z','Y');return o
def surface(name,vertices,faces,material):
 data=bpy.data.meshes.new(name);data.from_pydata(vertices,[],faces);data.update()
 o=bpy.data.objects.new(name,data);model.objects.link(o);o.data.materials.append(M[material]);return o
def text(name,label,x,y,z,size,material):
 bpy.ops.object.select_all(action='DESELECT')
 c=bpy.data.curves.new(name,'FONT');c.body=label;c.align_x='CENTER';c.align_y='CENTER'
 c.size=size;c.extrude=.008;c.bevel_depth=.002;c.resolution_u=4
 o=bpy.data.objects.new(name,c);model.objects.link(o);o.location=(x,y,z);o.rotation_euler=(math.pi/2,0,0);c.materials.append(M[material])
 bpy.context.view_layer.objects.active=o;o.select_set(True);bpy.ops.object.convert(target='MESH');o.select_set(False)
def window(a,b,lo,hi,y,idx,transom=True):
 box('Recessed window frame',a,b,y,y+.16,lo,hi,'anodized navy')
 box('Glazing rubber gasket',a+.045,b-.045,y-.025,y+.02,lo+.045,hi-.045,'rubber gasket',.009)
 mid=(a+b)/2;h=lo+(hi-lo)*.69
 for j,(l,r) in enumerate([(a+.066,mid-.033),(mid+.033,b-.066)]):
  if transom:
   box('Insulated pane',l,r,y-.046,y-.016,lo+.065,h-.034,'glass blue' if (idx+j)%3 else 'glass dark',.006)
   box('Reflective transom',l,r,y-.047,y-.016,h+.034,hi-.065,'glass bright',.006)
  else:box('Cleanroom glazing',l,r,y-.047,y-.016,lo+.065,hi-.065,'glass blue' if (idx+j)%3 else 'glass bright',.006)
  box('Satin mullion',mid-.025,mid+.025,y-.077,y+.015,lo+.035,hi-.035,'brushed stainless',.007)
  box('Narrow reflection',l+.075,l+.095,y-.051,y-.046,lo+.12,(h if transom else hi)-.11,'glass bright',0)
 if transom:box('Transom rail',a+.052,b-.052,y-.081,y+.015,h-.026,h+.026,'brushed stainless',.007)
 box('Recessed sill',a-.035,b+.035,y-.13,y+.08,lo-.07,lo-.012,'cleanroom steel',.018)
def smooth(o):
 for p in o.data.polygons:p.use_smooth=True
 return o
def curved_pipe(name,points,radius,material,segments=18):
 # Continuous tube with outward face winding, closed end caps,
 # angles use analytic transported frame rather than linked spheres.
 verts=[]
 for i,p in enumerate(points):
  p=Vector(p);t=(Vector(points[min(i+1,len(points)-1)])-Vector(points[max(i-1,0)])).normalized()
  a=t.cross(Vector((0,1,0)))
  if a.length<.04:a=t.cross(Vector((0,0,1)))
  a.normalize();b=t.cross(a).normalized()
  for j in range(segments):
   q=j*math.tau/segments;verts.append(tuple(p+radius*(a*math.cos(q)+b*math.sin(q))))
 faces=[]
 for i in range(len(points)-1):
  for j in range(segments):
   k=(j+1)%segments;faces.append((i*segments+j,i*segments+k,(i+1)*segments+k,(i+1)*segments+j))
 faces.extend([tuple(reversed(range(segments))),tuple((len(points)-1)*segments+j for j in range(segments))])
 return smooth(surface(name,verts,faces,material))
def spoon():
 # Original sculptural spoon interpretation with continuous, flattened oval
 # steel handle and double-walled elliptical concave bowl.
 N=48;R=13
 # Taper handle from rounded/wide tip, slender neck integrated with bowl below.
 v=[]
 for i in range(N+1):
  t=i/N;x=.39+7.52*t;z=.24+1.37*math.sin(math.pi*t)+.56*t
  width=.40-.17*t+.12*math.sin(math.pi*t*1.2)
  thick=.16-.045*t
  tgrad=1.37*math.pi*math.cos(math.pi*t)+.56
  radial=Vector((-tgrad/7.52,0,1)).normalized()
  for j in range(20):
   a=j*math.tau/20
   v.append(tuple(Vector((x,4,z)) + Vector((0,width*math.cos(a),0)) + radial*thick*math.sin(a)))
 f=[]
 for i in range(N):
  for j in range(20):f.append((i*20+j,i*20+(j+1)%20,(i+1)*20+(j+1)%20,(i+1)*20+j))
 f += [tuple(reversed(range(20))),tuple(N*20+j for j in range(20))]
 smooth(surface('Continuous forged polished spoon handle',v,f,'stainless polished'))
 # Oblique elliptical bowl; true thickness and elliptical convex underside.
 cx,cy,cz=8.63,4,1.03
 axis=Vector((.94,0,.342));up=Vector((-.342,0,.94))
 center=Vector((cx,cy,cz));ns=64;nr=16
 def bowl_point(r,j,under):
  a=j*math.tau/ns
  off=.46*r*r-(.115+.06*(1-r*r) if under else 0)
  return tuple(center+axis*(1.93*r*math.cos(a))+Vector((0,1.40*r*math.sin(a),0))+up*off)
 # A single watertight thick shell, smooth normals.
 verts=[bowl_point(0,0,False)];faces=[]
 for k in range(1,nr+1):
  for j in range(ns):verts.append(bowl_point(k/nr,j,False))
 for j in range(ns):faces.append((0,1+j,1+(j+1)%ns))
 for k in range(nr-1):
  a=1+k*ns;b=a+ns
  for j in range(ns):faces.append((a+j,b+j,b+(j+1)%ns,a+(j+1)%ns))
 count=len(verts);verts.append(bowl_point(0,0,True))
 for k in range(1,nr+1):
  for j in range(ns):verts.append(bowl_point(k/nr,j,True))
 for j in range(ns):faces.append((count,count+1+(j+1)%ns,count+1+j))
 for k in range(nr-1):
  a=count+1+k*ns;b=a+ns
  for j in range(ns):faces.append((a+j,a+(j+1)%ns,b+(j+1)%ns,b+j))
 for j in range(ns):
  a=1+(nr-1)*ns;b=count+a
  faces.append((a+j,a+(j+1)%ns,b+(j+1)%ns,b+j))
 smooth(surface('Solid concave spoon bowl with plated lip',verts,faces,'stainless polished'))
 # Subtle rolled lip is rounded and coherent with the shell.
 pts=[bowl_point(1,j,False) for j in range(ns+1)]
 curved_pipe('Rounded polished rolled spoon rim',pts,.040,'stainless polished',12)
 # Cherry shape has a recessed stem dimple, shoulder lobes and smaller
 # tapered base; not a low-poly red sphere.
 c=Vector((9.04,4.03,2.45));verts=[tuple(c+Vector((0,0,1.02)))]
 nlat=38;nlon=64;faces=[]
 for i in range(1,nlat):
  a=math.pi*i/nlat
  rad=math.sin(a)*(1.10-.13*math.cos(a)+.055*math.sin(a*2))
  z=1.13*math.cos(a)-.16*math.exp(-(a/.34)**2)
  for j in range(nlon):
   b=j*math.tau/nlon
   lobe=1+.045*math.cos(b*2)*math.exp(-((a-.66)/.55)**2)
   verts.append(tuple(c+Vector((rad*math.cos(b)*lobe,.95*rad*math.sin(b),z))))
 bot=len(verts);verts.append(tuple(c+Vector((0,0,-1.13))))
 for j in range(nlon):faces.append((0,1+j,1+(j+1)%nlon))
 for i in range(nlat-2):
  a=1+i*nlon;b=a+nlon
  for j in range(nlon):faces.append((a+j,b+j,b+(j+1)%nlon,a+(j+1)%nlon))
 for j in range(nlon):faces.append((bot,1+(nlat-2)*nlon+(j+1)%nlon,1+(nlat-2)*nlon+j))
 smooth(surface('Lacquered lobed sculptural cherry with stem recess',verts,faces,'lacquer vermilion'))
 points=[]
 for i in range(29):
  t=i/28;points.append(tuple(c+Vector((-.75*t*t+.29*t,-.31*t,1.00+1.44*t))))
 curved_pipe('Swept bronze cherry stem',points,.075,'stem bronze',20)
def ring(cx,cy,cz,r,tube,material):
 # Closed directional ring comprised of a single smooth native tube.
 points=[(cx+r*math.cos(i*math.tau/64),cy,cz+r*math.sin(i*math.tau/64)) for i in range(65)]
 curved_pipe('Continuous steel rim hoop',points,tube,material,10)
def wheel():
 cx,cy,cz=4.0,5.12,8.45;r=3.10
 # Twin wheel planes, triangulated steel lattice, visible cross bracing.
 for y in [4.71,5.53]:
  ring(cx,y,cz,r,.094,'wheel red enamel');ring(cx,y,cz,2.71,.059,'wheel cream enamel')
  ring(cx,y,cz,1.08,.075,'wheel blue enamel')
  for k in range(16):
   a=k*math.tau/16;b=(k+.5)*math.tau/16
   p=(cx+r*math.cos(a),y,cz+r*math.sin(a));q=(cx+2.71*math.cos(b),y,cz+2.71*math.sin(b))
   beam('Lattice radial steel spokes',(cx,y,cz),p,.037,'wheel cream enamel')
   beam('Triangulated rim lattice',p,q,.032,'brushed stainless')
   beam('Lateral hub truss',(cx+1.08*math.cos(a),y,cz+1.08*math.sin(a)),q,.031,'wheel blue enamel')
   sgn=-1 if y<5 else 1
   cyl('Individually lenticular carnival rim lamp',.10,.06,(p[0],y+sgn*.10,p[2]),'light warm',12,(math.pi/2,0,0),rim=.006)
  # Distinct anchored rear support, stays entirely in existing rear counter.
  for x in [.62,7.38]:
   box('Mechanical base shoes',x-.23,x+.23,y-.17,y+.17,2.76,3.08,'ironwork')
   beam('Triangulated standing steel support',(x,y,3.07),(cx,y,cz),.15,'wheel blue enamel')
  cyl('Axle brass bearing',.52,.20,(cx,y,cz),'brass accent',32,(math.pi/2,0,0))
  cyl('Axle enamel disk',.42,.24,(cx,y,cz),'wheel red enamel',32,(math.pi/2,0,0))
  cyl('Central decorative lamp',.20,.30,(cx,y,cz),'light warm',24,(math.pi/2,0,0))
 beam('Real wheel axle',(cx,4.58,cz),(cx,5.68,cz),.14,'brushed stainless')
 for i in range(16):
  a=i*math.tau/16;x=cx+r*math.cos(a);z=cz+r*math.sin(a)
  color=['wheel teal enamel','wheel red enamel','wheel yellow enamel','wheel blue enamel'][i%4]
  # Genuine suspended gondolas, independent level seat/body and roof
  # centered on the axle pins. Their lowest seat remains above kiosk roof.
  cyl(f'Gondola {i:02d} Gondola axle suspension',.067,.99,(x,cy,z),'brushed stainless',12,(math.pi/2,0,0))
  for q in [-.26,.26]:
   beam(f'Gondola {i:02d} Gondola hanging strut',(x+q,cy,z),(x+q,cy,z-.58),.030,'ironwork')
  box(f'Gondola {i:02d} Seated gondola enamel lower body',x-.31,x+.31,cy-.29,cy+.29,z-.76,z-.49,color,.045)
  box(f'Gondola {i:02d} Gondola upholstered bench',x-.25,x+.25,cy-.20,cy+.20,z-.51,z-.46,'woodcream')
  box(f'Gondola {i:02d} Gondola roof cap',x-.37,x+.37,cy-.33,cy+.33,z-.17,z-.09,color,.045)
  for q in [-.28,.28]:box(f'Gondola {i:02d} Cabin curved sash rail',x+q-.025,x+q+.025,cy-.24,cy+.24,z-.49,z-.17,'brushed stainless',.009)
  box(f'Gondola {i:02d} Gondola safety rail',x-.28,x+.28,cy-.29,cy-.24,z-.40,z-.365,'brushed stainless',.006)
  box(f'Gondola {i:02d} Tiny gondola lamp lens',x-.074,x+.074,cy-.31,cy-.255,z-.62,z-.53,'light cool',.015)
{'spoon':spoon,'wheel':wheel}[kind]()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(6,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(19,-26,15 if kind=='spoon' else 21))
cam=bpy.context.object;move(cam,stage);point_at(cam,(6,4,2.2) if kind=='spoon' else (4,5,7.2));cam.data.type='ORTHO';cam.data.ortho_scale=15.5 if kind=='spoon' else 15.8;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(6,4,2))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_ICON",kind,len(model.objects),len(CACHE),output,preview,blend)
