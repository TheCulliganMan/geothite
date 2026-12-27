"""Original Northstar Canalarm editable yellow warning songbird."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'canalarm':[32767,7998,15689,0]}
PAL={s:[tuple(round(((w>>(5*k))&31)*255/31)for k in range(3))for w in ws]for s,ws in WORDS.items()}
for s in PAL:groups[s]=bpy.data.collections.new('Northstar / '+s);scene.collection.children.link(groups[s])
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def mix(w,l,d):
 w,l,d=[max(0,x)for x in (w,l,d)];n=max(1,w+l+d);return(w/n,l/n,d/n,1)
def pigment(s,c):return tuple(sum((c[j] if j<3 else max(0,1-sum(c[:3])))*PAL[s][j][k]/255 for j in range(4))for k in range(3))
def mat(s):
 m=bpy.data.materials.get(s)
 if m:return m
 m=bpy.data.materials.new(s);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name='ApprovedPalette';b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Roughness'].default_value=.67;m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);return m

def surface(s,name,joint,rows,cols,sample):
 v=[];c=[];f=[]
 for j in range(rows+1):
  N=1 if j in (0,rows) else cols
  for k in range(N):p,w=sample(j/rows,k*math.tau/cols);v.append(xyz(p));c.append(w)
 def ring(j,k):return 1+(j-1)*cols+k%cols
 for k in range(cols):
  f.append((0,ring(1,k),ring(1,k+1)))
  for j in range(1,rows-1):f.append((ring(j,k),ring(j+1,k),ring(j+1,k+1),ring(j,k+1)))
  f.append((ring(rows-1,k),len(v)-1,ring(rows-1,k+1)))
 me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 a=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');p=me.color_attributes.new(name='ApprovedPalette',type='FLOAT_COLOR',domain='POINT')
 for i,w in enumerate(c):
  a.data[i].color=w;rgb=pigment(s,w);p.data[i].color=tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in rgb)+(1,)
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Canalarm front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s



s='canalarm'
def pw(x,e):return math.copysign(abs(x)**e,x)
def gold(t,u,f):return mix(.07*max(0,f),.92,.01)
def slate(t,u,f):return mix(.04*max(0,f),.04,.92)
def shell(name,joint,rows,coat,rows_n=30,cols=32,power=.86):
 def sample(t,a):
  x,y,z,wx,wz=interp(rows,t);u,f=pw(math.cos(a),power),pw(math.sin(a),power)
  return(x+wx*u,y,z+wz*f),coat(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
def tube(name,joint,path,radius,paint,normal=(0,0,1),rows=24,cols=24,flat=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.006))-bezier(ps,max(0,t-.006))).normalized();v=tan.cross(guide).normalized();n=v.cross(tan).normalized();r=(min(1,t*13)*min(1,(1-t)*13))**.48*radius(t);u,f=math.cos(a),math.sin(a);p+=v*r*u+n*r*f*flat;p.y=max(.1,p.y) if "toe" in name else p.y
  return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)
# A real small songbird body with tapering neck; front white alarm bib,
# slate lower breast and golden shoulder/plumage, from the source.
def coat(t,u,f):
 dark=max(0,min(1,(.29-t+.08*math.cos(u*8))*4))
 return mix(.03*max(0,f),.97*(1-dark),.97*dark)
shell('continuous golden songbird trunk','body',[(0,10,0,0,0),(0,17,-2,14,13),(0,31,-1,23,20),(0,44,-2,25,22),(0,56,1,17,16),(0,65,5,9,9),(0,68,6,0,0)],coat,30,32,.85)
def headcoat(t,u,f):
 mask=max(0,min(1,(abs(u)-.72)*4))*max(0,min(1,(t-.65)*5))
 return mix(.04*max(0,f),.96-mask*.75,mask*.75)
shell('rounded expressive golden canary head','head',[(0,43,8,0,0),(0,48,9,15,15),(0,61,8,24,22),(0,72,7,23,21),(0,81,5,15,14),(0,85,3,0,0)],headcoat,30,32,.80)
# Actual gold cheek bell feathers, with a small white reflection at outer
# face; they read as plumage rather than floating spherical props.
for side in (-1,1):
 def cheek(t,a):
  r=math.sin(math.pi*t)**.58;u,f=math.cos(a),math.sin(a);x=side*(14+18*t);return(x,59+9*r*u,14-7*t+8*r*f),mix(.37*max(0,f),.95-.37*max(0,f),.05)
 surface(s,'swept golden cheek ruff '+str(side),'head',24,24,cheek)
# Dark upper and lower bill with native moving mandible pivot.
def bill(name,joint,upper):
 def sample(t,a):
  u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.61;return(9*r*u,57+(4 if upper else -4)*r+(3 if upper else 1)*r*f,23+18*t),slate(t,u,f)
 surface(s,name,joint,24,24,sample)
bill('ridged upper songbird bill','head',True);bill('moving lower songbird mandible','jaw',False)
# Two original animated crest feather joints; slate distal tips.
for side,tip in [(-1,'crest_left'),(1,'crest_right')]:
 path=[(side*4,74,1),(side*6,85,-2),(side*11,95,-6),(side*14 if side<0 else side*19,102 if side<0 else 96,-12)]
 def crown(t,u,f):
  dark=max(0,min(1,(t-.43)*3));return mix(.09*max(0,f),.9*(1-dark),.9*dark)
 tube('articulated pointed slate crest '+str(side),tip,path,lambda t:8*(1-t)**.55,crown,normal=(0,0,1),rows=26,cols=26,flat=.72)
# Paired upper wing covers and three tapered flight feathers each.
for side in (-1,1):
 arm='arm_left' if side<0 else 'arm_right';tip='tip_left' if side<0 else 'tip_right';foot='foot_left' if side<0 else 'foot_right'
 def covert(t,a):
  u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.58;paint=max(0,min(1,(t-.56)*3))
  return(side*(16+24*t),47-8*t+17*r*u,4-7*t+16*r*f),mix(.20*max(0,f)*max(0,1-abs(t-.45)*6),.90*(1-paint),.9*paint)
 surface(s,'rounded shoulder wing coverts '+str(side),arm,26,28,covert)
 for i in range(3):
  path=[(side*24,48,0),(side*(34-i*2),43-i*3,-1),(side*(49-i*5),36-i*6,-4-3*i),(side*(60-i*8),31-i*8,-6*i)]
  def feather(t,u,f):
   edge=max(0,min(1,(abs(u)-.70)*4));dark=max(edge,max(0,min(1,(t-.64)*5)))
   if i==0:dark=max(dark,.68)
   return mix(.05*max(0,f),.91*(1-dark),.91*dark)
  tube('long overlapping marked flight feather '+str(side)+' '+str(i),tip,path,lambda t:10*(1-.24*t),feather,normal=(0,0,1),rows=22,cols=20,flat=.42)
 # Real articulated, three front toes and short rear toe. Pale gold upper
 # leg, dark blue digits from source, sole points at exact original y=1.
 tube('slender canary walking leg '+str(side),foot,[(side*10,31,-4),(side*10,21,-3),(side*10,11,1),(side*10,6,1)],lambda t:5.5-1.5*t,slate,rows=20,cols=20)
 for i in (-1,0,1):
  reach=17-4*abs(i)
  tube('curved toe '+str(side)+' '+str(i),foot,[(side*10,6,1),(side*10+i*4,4,6),(side*10+i*8,4,reach),(side*10+i*10,1,reach+8)],lambda t:3.8*(1-.55*t),slate,normal=(0,1,0),rows=14,cols=14)
 tube('short rear opposing toe '+str(side),foot,[(side*10,6,1),(side*10,4,-3),(side*10-side*2,3,-9),(side*10-side*3,1,-13)],lambda t:3.6*(1-.55*t),slate,normal=(0,1,0),rows=14,cols=14)
# Source zigzag lightning tail: two bent continuous sections and a broad
# pointed yellow signal paddle with dark outside rim.
tube('rooted tail signal stem','body',[(0,26,-11),(8,34,-19),(19,43,-28),(29,49,-32)],lambda t:8-3*t,gold,rows=24,cols=22)
tube('zigzag bent feather joint','body',[(26,48,-30),(24,49,-33),(19,51,-37),(15,54,-39)],lambda t:6,slate,rows=20,cols=20)
def signaltail(t,a):
 p=Vector((15+29*t,54+32*t,-39-14*t));u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.47;width=10+8*max(0,1-abs(t-.55)*12)-4*max(0,1-abs(t-.73)*17);p+=Vector((.72,-.69,0))*r*width*u+Vector((0,.18,.98))*r*3.2*f;edge=max(0,min(1,(abs(u)-.71)*4));return tuple(p),mix(.09*max(0,f),.91*(1-edge),.91*edge)
surface(s,'angular warning flash lightning tail paddle','body',30,28,signaltail)
# The original little white enamel instrument dial, with black rim, five
# gauge index marks and angled pointer. Actual distinct mesh details.
def dial(name,z,w,radius,paint):
 def sample(t,a):
  r=math.sin(math.pi*t)**.43*radius;return(r*math.cos(a),32+r*math.sin(a),z+(2*t-1)*w),paint(t,0,0)
 surface(s,name,'body',20,32,sample)
dial('dark plumage framed gauge rim',17,6,17,slate)
dial('raised white enamel alarm chest disc',22,3.4,14,lambda t,u,f:mix(.96,.04,0))
for x,y in [(-9,36),(-5,41),(0,43),(5,41),(9,36)]:
 tube('dark enamel gauge index '+str(x),'body',[(x,y-1,23),(x,y,25),(x,y+1,25),(x,y+2,24)],lambda t:1.2,slate,normal=(1,0,0),rows=10,cols=12)
tube('angled raised dial pointer','body',[(0,30,26),(2,34,26),(4,38,26),(6,40,25)],lambda t:1.8*(1-.25*t),slate,normal=(0,0,1),rows=14,cols=14)
scene['source']='Original Canalarm original golden warning canary with lightning tail';scene['native_rebuild']='tools/build-northstar-canalarm.py'
(out/'canalarm-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'canalarm-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.05
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(0,0,.51));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)