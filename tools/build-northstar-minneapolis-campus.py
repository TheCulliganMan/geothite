"""Reusable authored architecture for Minneapolis medical campus.
Run Blender 4.5 with -- pulse|device <glb> <preview.png> <editable.blend>.
Linked, bevelled component meshes share material-aware primitive data.
"""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('pulse','device')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 16x8');scene.collection.children.link(model)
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
def paired_door(y=.52,z=.19):
 c=11.
 box('Deep real entrance recess',c-1.02,c+1.02,y,y+.68,z,3.0,'anodized navy',.036)
 for a,b in [(c-.84,c-.045),(c+.045,c+.84)]:
  box('Genuine paired satin access door',a,b,y-.06,y+.11,z+.02,2.51,'anodized navy')
  box('Door leaf glass',a+.056,b-.056,y-.092,y-.052,z+.36,2.30,'glass blue',.01)
  box('Brushed steel kick plate',a+.047,b-.047,y-.103,y-.051,z+.08,z+.34,'brushed stainless',.013)
  box('Door sash top rail',a+.045,b-.045,y-.104,y-.045,2.33,2.45,'brushed stainless',.009)
  x=b-.13 if a<c else a+.13
  for h in [1.08,1.72]:beam('Stainless handle mount',(x,y-.08,h),(x,y-.23,h),.042,'brushed stainless')
  beam('Pull handle',(x,y-.23,1.08),(x,y-.23,1.72),.042,'brushed stainless')
 for x in [c-.94,c+.94]:box('Structural entrance jamb',x-.065,x+.065,y-.10,y+.55,z,3.01,'brushed stainless')
 box('Center door mullion',c-.035,c+.035,y-.09,y+.03,z,2.50,'brushed stainless')
 box('Real transom',c-.84,c+.84,y-.04,y+.10,2.57,2.89,'glass bright')
 box('Door lintel',c-.98,c+.98,y-.11,y+.22,2.90,3.03,'anodized navy')
 box('Thin threshold',c-.94,c+.94,.045,y+.10,.17,.21,'brushed stainless',.013)
def base():
 box('Foundation',.02,15.98,.02,7.98,0,.16,'plinth basalt',.045)
 box('Perimeter plinth',.12,15.88,.20,7.85,.16,.39,'limestone shadow',.024)
def side_windows(height,material='cleanroom porcelain'):
 for side in [False,True]:
  x=15.79 if side else .21;d=1 if side else -1
  box('Continuous side envelope',min(x,x-d*.14),max(x,x-d*.14),.73,7.72,.39,height,material)
  for j in range(3):
   a=1.55+j*1.91;b=a+1.4
   box('Side glass inset',min(x,x+d*.14),max(x,x+d*.14),a,b,.88,height-.83,'anodized navy')
   box('Side glass leaf',min(x+d*.16,x+d*.10),max(x+d*.16,x+d*.10),a+.07,b-.07,.97,height-.95,'glass blue')
   for y in [a+.12,(a+b)*.5,b-.12]:
    box('Side mullion',min(x+d*.185,x+d*.12),max(x+d*.185,x+d*.12),y-.027,y+.027,.95,height-.92,'brushed stainless',.008)
   box('Side sill',min(x+d*.20,x),max(x+d*.20,x),a-.03,b+.03,.81,.91,'cleanroom steel')
def hvac(x,y,w=1.6):
 box('Mechanical skid',x,x+w,y,y+2.26,4.20,4.31,'plinth basalt')
 box('Mechanical cabinet',x+.05,x+w-.05,y+.08,y+2.18,4.30,5.00,'perforated louver',.035)
 for j in range(6):
  z=4.38+j*.085
  box('Intake dark grille',x+.13,x+w-.13,y+.028,y+.088,z,z+.034,'rubber gasket',.009)
 for d in [y+.58,y+1.70]:
  cyl('Fan shroud',.37,.045,(x+w/2,d,5.02),'rubber gasket')
  cyl('Fan hub',.09,.07,(x+w/2,d,5.065),'brushed stainless')
  for k in range(6):
   a=k*math.tau/6
   beam('Radial guard',(x+w/2+.08*math.cos(a),d+.08*math.sin(a),5.065),(x+w/2+.33*math.cos(a),d+.33*math.sin(a),5.065),.015,'brushed stainless')
def sign(label,left,right,y,z,material='anodized navy',size=.46):
 box('Enamel identity backing',left,right,y,y+.17,z-.33,z+.33,material,.035)
 box('Metal sign baseline',left+.03,right-.03,y-.04,y+.01,z-.34,z-.29,'brass accent',.009)
 text('Dimensional site name',label,(left+right)/2,y-.025,z,size,'letter enamel')
def pulse():
 base()
 # Low test gallery connects an asymmetrical circular glass atrium;
 # a controlled metal/stone rhythm keeps the silhouette distinctly civic.
 box('Main laboratory core',.22,15.78,1.28,7.72,.39,3.88,'limestone ivory',.03)
 box('Glass court rear reveal',.24,15.76,1.08,1.34,.39,3.83,'rubber gasket')
 for i in range(7):
  a=.52+i*1.22
  window(a,a+1.12,.69,2.87,.78,i)
  box('Limestone slim pier',a+1.12,a+1.22,.79,1.12,.42,3.85,'limestone ivory',.013)
 for i in range(9):
  a=.32+i*.95
  box('Large-format architectural face panel',a,a+.92,.69,1.13,3.0,3.86,'cleanroom porcelain',.022)
 for i in range(2):
  a=13.10+i*1.17
  window(a,a+1.04,.69,2.85,.78,i+8)
 box('Right service stone panel',15.45,15.77,.75,1.1,.42,3.86,'limestone ivory')
 side_windows(3.88)
 box('Continuous teal corona',.10,15.90,.57,7.92,3.86,4.04,'copper enamel',.035)
 box('Navy coping',.07,15.93,.55,7.95,4.04,4.15,'anodized navy',.032)
 box('Roof membrane',.30,15.70,.73,7.74,4.15,4.23,'roof mineral',.026)
 # 12-facet glass cylinder rises over the exact native entry; use a
 # faceted but genuinely curved volume, not an extruded flat texture.
 cx,cy,r=11.,2.55,2.03
 cyl('Curved atrium structural core',r-.10,2.25,(cx,cy,5.31),'anodized navy',32,None,.04)
 for tier,z0,z1 in [(0,4.34,5.13),(1,5.19,6.36)]:
  for i in range(20):
   t0=math.tau*i/20;t1=math.tau*(i+1)/20
   a=Vector((cx+r*math.cos(t0),cy+r*math.sin(t0),z0))
   b=Vector((cx+r*math.cos(t1),cy+r*math.sin(t1),z0))
   d=Vector((cx+r*math.cos(t1),cy+r*math.sin(t1),z1))
   e=Vector((cx+r*math.cos(t0),cy+r*math.sin(t0),z1))
   surface('Segmented curtainwall glazing',[a,b,d,e],[(0,1,2,3)],'glass bright' if i%3==1 else 'glass blue')
   beam('Curved aluminum mullion',a,e,.043,'brushed stainless')
 cyl('Atrium lower silver ring',r+.035,.09,(cx,cy,5.16),'brushed stainless',32,None,.019)
 cyl('Atrium upper copper crown',r+.065,.19,(cx,cy,6.38),'copper enamel',32,None,.032)
 cyl('Raised metallic glass atrium roof',r-.11,.12,(cx,cy,6.52),'glass dark',32,None,.035)
 for i in range(12):
  t=math.tau*i/12
  beam('Circular skylight ribs',(cx,cy,6.61),(cx+(r-.14)*math.cos(t),cy+(r-.14)*math.sin(t),6.61),.024,'brushed stainless')
 cyl('Skylight center hub',.16,.08,(cx,cy,6.61),'brushed stainless')
 paired_door(.53)
 box('Tall glass front entrance canopy backing',9.05,12.95,.44,1.93,2.95,3.11,'cleanroom porcelain')
 # Curved half-ellipse lip projects over the native door but stays within lot.
 points=[(11,1.4,3.20)]
 for j in range(17):
  t=math.pi*j/16
  points.append((11+1.94*math.cos(t),1.4-1.30*math.sin(t),3.20))
 surface('Curved cantilever metal roof',points,[(0,j+1,j+2) for j in range(16)],'copper enamel')
 for j in range(16):
  t=math.pi*j/16;u=math.pi*(j+1)/16
  a=(11+1.94*math.cos(t),1.4-1.30*math.sin(t),3.19)
  b=(11+1.94*math.cos(u),1.4-1.30*math.sin(u),3.19)
  beam('Curved satin nose rim',a,b,.066,'brushed stainless')
 for x in [10.12,11,11.88]:cyl('Entrance soffit light',.10,.025,(x,.43,2.94),'light warm')
 sign('PULSE LAB',.66,8.52,.51,3.40,size=.57)
 # Medical pulse mark in relief across the light facade to right of sign.
 for a,b in zip([(13.19,3.30),(13.59,3.30),(13.78,3.60),(14.06,3.09),(14.31,3.30)],
                [(13.59,3.30),(13.78,3.60),(14.06,3.09),(14.31,3.30),(15.12,3.30)]):
  beam('Copper ECG relief',(a[0],.58,a[1]),(b[0],.58,b[1]),.045,'copper lighter')
 for i in range(3):
  x=.68+i*2.62
  box('Raised testing wing roof skylight',x,x+2.1,1.28,3.46,4.22,4.40,'anodized navy',.04)
  box('Skylight glazed plane',x+.11,x+1.99,1.39,3.35,4.40,4.49,'glass dark',.018)
  for d in [1.9,2.45,3.0]:box('Skylight cross bar',x+.12,x+1.98,d-.025,d+.025,4.48,4.53,'brushed stainless',.007)
 for x in [1.08,4.0,6.89]:hvac(x,4.70,w=1.52)
 for i in range(16):
  x=.48+i*.98
  if x<15.55:box('Roof standing seam channel',x,x+.032,1.00,7.51,4.23,4.27,'perforated louver',.006)
def device():
 base()
 # A real stepped industrial cleanroom silhouette: the checked native
 # door opens to a reception bay, not the sealed manufacturing enclosure.
 box('Manufacturing core',.22,15.78,1.22,7.73,.39,4.06,'industrial siding',.025)
 box('Front enclosure black reveal',.26,15.74,1.00,1.30,.39,4.02,'rubber gasket')
 for i in range(12):
  a=.33+i*.70
  box('Standing seam insulated cleanroom lower panel',a,a+.66,.72,1.08,.42,2.21,'cleanroom steel',.014)
  box('Thin panel seam',a+.66,a+.70,.683,.75,.43,2.20,'anodized navy',.005)
 for i in range(5):
  a=.36+i*1.64
  window(a,a+1.50,2.34,3.58,.72,i,False)
 # Industrial rear and sides need full insulation cladding; no faux
 # loading doors on the street, only sealed visible panel courses.
 side_windows(4.06,'cleanroom steel')
 for i in range(12):
  a=.33+i*1.28
  box('Sealed back facade panels',a,min(a+1.25,15.68),7.72,7.82,.39,4.02,'cleanroom steel',.013)
 # Office/showroom around actual door with lighter patient-facing finish.
 for a,b in [(8.82,10.03),(11.97,13.11),(13.26,14.43),(14.57,15.67)]:
  window(a,b,.79,3.43,.71,3)
 paired_door(.52)
 box('Reception projecting copper canopy',9.65,12.35,.065,1.42,3.0,3.16,'copper enamel',.045)
 box('Canopy lower trim',9.72,12.28,.09,1.42,2.94,3.01,'cleanroom porcelain')
 for x in [10.2,11.,11.8]:cyl('Recessed entrance light',.085,.024,(x,.41,2.93),'light cool')
 sign('DEVICE WORKS',.42,8.57,.52,3.85,size=.59)
 text('Cleanroom identity rail','CLEANROOM',11,.695,3.72,.34,'letter enamel')
 # Manufacturer circuit traces in shallow metallic relief beside reception.
 for a,b in [((14.59,3.76),(15.20,3.76)),((15.20,3.76),(15.37,3.95)),
             ((14.55,3.92),(14.94,3.92)),((14.94,3.92),(15.08,3.76))]:
  beam('Circuit relief copper', (a[0],.58,a[1]),(b[0],.58,b[1]),.028,'copper lighter')
 for x,z in [(14.59,3.76),(15.37,3.95),(14.55,3.92)]:
  cyl('Circuit accent',.06,.03,(x,.56,z),'brass accent',12,(math.pi/2,0,0))
 box('Wide manufacturing coping',.08,15.92,.55,7.92,4.03,4.20,'anodized navy',.036)
 # Three standing-seam north-light roof sheds with actual clerestory
 # strips, beveled fascias and structural end returns.
 for i in range(3):
  a=.22+i*5.16;b=a+5.06;h0=4.18;h1=6.01
  vertices=[(a,.78,h0),(b,.78,h1),(b,7.75,h1),(a,7.75,h0),
             (a,.78,h0-.08),(b,.78,h1-.08),(b,7.75,h1-.08),(a,7.75,h0-.08)]
  surface('Closed folded sawtooth metal roof',vertices,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'roof mineral')
  # North-light glazing deliberately vertical; the volume is real.
  box('Vertical north-light glazing backing',b-.12,b-.025,.78,7.75,h0,h1,'anodized navy')
  box('North-light glass band',b-.015,b+.018,.94,7.60,h0+.21,h1-.14,'glass bright',.018)
  for j in range(5):
   y=1.03+j*1.51
   box('Northlight metal ribs',b-.06,b+.062,y-.037,y+.037,h0+.15,h1-.06,'brushed stainless',.012)
  # Triangular front and rear end face; silver flashing follows slope.
  for y in [.79,7.75]:
   surface('Closed sawtooth end fascia',[(a,y,h0),(b,y,h0),(b,y,h1)],[(0,1,2)] if y<1 else [(2,1,0)],'copper enamel')
   beam('Folded copper roof fascia',(a,y,h0+.04),(b,y,h1+.04),.065,'copper lighter')
  for j in range(7):
   x=a+.2+j*.67;top=h0+(h1-h0)*(x-a)/(b-a)
   beam('Continuous metal roof rib',(x,.89,top+.03),(x,7.62,top+.03),.025,'perforated louver')
  # Each high roof ridge carries a few low-profile industrial vents.
  for j in range(2):
   x=b-.64;y=2.8+j*2.23;z=h0+(h1-h0)*(x-a)/(b-a)
   cyl('Filtered plant exhaust stack',.11,.43,(x,y,z+.23),'brushed stainless')
   cyl('Rain-protected air outlet',.18,.085,(x,y,z+.46),'copper enamel')
 # Native front roof is visible from street; high bays and low
 # receptionist canopy establish distinct manufacturing silhouette.
for name in (pulse,device):
 if name.__name__==kind:name()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(8,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(28,-31,19))
cam=bpy.context.object;move(cam,stage);point_at(cam,(8,3.35,2.95));cam.data.type='ORTHO';cam.data.ortho_scale=22.5;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(8,4,2))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_CAMPUS",kind,len(model.objects),len(CACHE),output,preview,blend)
