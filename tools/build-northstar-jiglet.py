"""Original Northstar Jiglet editable gold and blue lure singleton."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'jiglet':[32767,8893,19911,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Jiglet front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s


s='jiglet'
def coat(t,a,head=False):
 u,f=math.sin(a),math.cos(a)
 # Exact orange crown wraps into a blue lower body with a bold diagonal
 # white/amber break and pale belly light; no reused adult crown.
 cut=.47+.28*t+.15*math.sin(t*4)
 gold=max(0,min(1,(f-cut)*8))
 if head:gold=max(gold,max(0,min(1,(f+.38-.11*t)*5)))
 stripe=max(0,1-abs(f-cut-.22)*10)*.72
 if head:stripe=max(stripe,.8*max(0,1-abs(t-.53-.17*u)*9)*max(0,min(1,(u+.55)*3)))
 return mix(stripe,gold*(1-stripe),(1-gold)*(1-stripe))
def trunk(name,joint,rows,head=False):
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);return(x+w*math.sin(a),y+h*math.cos(a),z),coat(t,a,head)
 surface(s,name,joint,36,36,sample)
trunk('compact tapered gold and blue lure trunk','body',[(-30,0,41,0,0),(-23,0,42,13,11),(-8,0,43,23,17),(9,0,43,22,17),(23,0,43,16,13),(29,0,42,0,0)])
trunk('rounded golden jig forehead and snout','head',[(7,0,43,0,0),(15,0,43,20,16),(25,0,43,22,16),(35,0,42,18,14),(43,0,39,12,8),(47,0,39,0,0)],True)
def tube(name,joint,path,radius,paint,normal=(0,1,0),rows=32,cols=26,flatten=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.004))-bezier(ps,max(0,t-.004))).normalized();v=tan.cross(guide).normalized();n=v.cross(tan).normalized();r=(min(1,t*15)*min(1,(1-t)*14))**.48*radius(t);u,f=math.sin(a),math.cos(a);p+=v*r*u+n*r*f*flatten;return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)
def gold(t,u,f):return mix(.12*max(0,f),.84,.04)
def azure(t,u,f):return mix(.05*max(0,f),.08,.85)
def tubular_patch(t,u,f):
 stripe=max(0,min(1,(.30-abs(t-.35))*5));return mix(.12*max(0,f),.80*stripe,.85*(1-stripe))
# A single visibly open gold head eyelet, attached to the forehead.
def eyelet(t,a):
 angle=-math.pi*.84+t*math.pi*1.68;center=Vector((8*math.sin(angle),63+8*math.cos(angle),24-math.cos(angle)));axis=Vector((8*math.cos(angle),-8*math.sin(angle),math.sin(angle))).normalized();n=axis.cross(Vector((0,0,1))).normalized();r=(min(1,t*15)*min(1,(1-t)*15))**.42*2.8;center+=Vector((0,0,1))*r*math.cos(a)+n*r*math.sin(a);return tuple(center),gold(t,0,math.sin(a))
surface(s,'single raised golden open eyelet','head',34,24,eyelet)
# Paired broad spatulate fins with actual gold outer edging and blue center.
for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
 def fin(t,a):
  ps=list(map(Vector,[(side*10,41,7),(side*22,30,3),(side*42,20,-4),(side*48,20,-8)]));p=bezier(ps,t);tan=(bezier(ps,min(1,t+.004))-bezier(ps,max(0,t-.004))).normalized();n=tan.cross(Vector((0,1,0))).normalized();v=n.cross(tan);u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.68;rim=max(0,min(1,(abs(u)-.58)*4));p+=n*13*r*u+v*(3.2*r*f+1.2*r*u*u);return tuple(p),mix(.16*rim,.82*rim,.9*(1-rim))
 surface(s,'spatulate jig pectoral '+str(side),joint,30,28,fin)
 # Actual crescent gill curves, not decorative dots.
 def gill(t,a):
  u,f=math.sin(a),math.cos(a);r=math.sin(math.pi*t)**.6;return (side*(20+2.5*r+1.4*r*f),56-24*t,13+5*t+8*r*u),mix(.15*max(0,-u),.31+.5*max(0,-u),.65-.62*max(0,-u))
 surface(s,'crescent articulated jig gill '+str(side),joint,22,24,gill)
# Narrow tapered blue stem bends toward the original dynamic tail pivots.
tube('curved articulated lure leader','tail',[(0,42,-13),(9,40,-26),(22,43,-47),(35,45,-52)],lambda t:13-8*t,tubular_patch,rows=34,cols=28)
tube('short terminal forged shank','tail_tip',[(29,45,-48),(43,45,-55),(55,46,-62),(66,48,-66)],lambda t:4.5-1.2*t,azure,rows=24,cols=24)
# Rebuild the genuine single hook as one continuous curved tapered forged
# metal shape, with a pale leading reflection and a sharp inward point.
def hook(t,a):
 theta=math.pi*.06+t*math.pi*1.28
 p=Vector((58+16*math.sin(theta),46+14*(1-math.cos(theta)),-63-5*math.sin(theta)));d=Vector((16*math.cos(theta),14*math.sin(theta),-5*math.cos(theta))).normalized();n=d.cross(Vector((0,0,1))).normalized();v=n.cross(d).normalized();r=(min(1,t*14)*min(1,(1-t)*10))**.5*(3.6-1.1*t);u,f=math.cos(a),math.sin(a);p+=n*r*u+v*r*f;shine=.55*max(0,min(1,(f-.25)*2.2));return tuple(p),mix(shine,0,.93*(1-shine))
surface(s,'single curved forged fishing hook','tail_tip',42,28,hook)
tube('forged hook inward barb','tail_tip',[(49,70,-60),(51,69,-60),(54,65,-61),(54,60,-61)],lambda t:3.3*(1-t*.8),azure,normal=(1,0,0),rows=20,cols=20)
scene['source']='Original Jiglet original golden lure with single forged hook';scene['native_rebuild']='tools/build-northstar-jiglet.py'
(out/'jiglet-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'jiglet-family.blend').resolve()),compress=True)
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
   cam.location=pos;point_at(cam,(.12,-.05,.44));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)