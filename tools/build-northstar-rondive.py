"""Original Northstar Rondive editable whirligig beetle singleton."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'rondive':[32767,26381,13605,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Rondive front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s


s='rondive'
def dark(t,u,f):return mix(.035*max(0,f),.09,.875)
def blue(t,u,f):return mix(.035*max(0,f),.88,.085)
# Streamlined flattened continuous abdomen underneath paired beetle elytra.
def segment(name,joint,rows,coat,rows_n=34,cols=36):
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);z-=3.7*max(0,1-abs(f)*4)*max(0,min(1,(t-.48)*4)) if "four-eyed" in name else 0;return(x+w*u,y+h*f,z),coat(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
segment('low oval streamlined whirligig abdomen','body',[(-67,0,42,0,0),(-55,0,44,15,10),(-34,0,46,33,22),(-8,0,47,41,29),(18,0,46,34,24),(39,0,44,17,14),(44,0,43,0,0)],dark)
# Paired closed elytra are real longitudinal raised plates: central suture,
# a dark dorsal blue core and broad cyan shoulder markings from source art.
for side in (-1,1):
 def elytron(t,a):
  z,x,y,w,h=interp([(-68,side*3,50,0,0),(-48,side*12,54,13,9),(-18,side*17,56,19,18),(5,side*19,57,22,21),(23,side*15,53,17,14),(32,side*4,48,0,0)],t)
  u,f=math.sin(a),math.cos(a)
  # Smooth oblique arc of blue-green over each curved shell side.
  line=abs(side*u-.44-.27*(t-.45));band=max(0,min(1,(.27-line)*14))*max(0,min(1,(f+.33)*5.0))
  # Sharper coherent cyan shoulders and fine dorsal seam from the
  # original two blue-edged wing covers. Preserve physical silhouette.
  inner=abs(side*u+.60-.15*t)
  seam=max(0,min(1,(.12-inner)*17))*max(0,min(1,(f-.12)*5))
  band=max(band,.82*seam)
  rim=max(0,min(1,(-f-.25)*5));glint=.14*max(0,1-abs(line-.08)*12)*max(0,f)
  # Real longitudinal gap between the two closed plates. The inner
  # edge used to cross the body midline; wings now meet on their own
  # sides like the paired original beetle elytra.
  xx=x+w*u
  q=side*xx-1.25
  if q<4:xx=side*(1.25+math.log1p(math.exp(3*q))/3)
  soft_rib=.92*math.exp(-(line/.16)**2)*math.sin(math.pi*t)*max(0,f)
  return(xx,y+h*f+soft_rib,z),mix(glint,band*(1-rim)*(1-glint),max(0,1-glint-band*(1-rim)))
 surface(s,'long raised striped elytron '+str(side),'body',44,40,elytron)
# Single broad head with four eye sockets vertically separated by a
# narrow transverse cyan waterline (the actual two native eye tracks).
def head(t,u,f):
 band=max(0,min(1,(.15-abs(f+.03))*8))*max(0,min(1,(t-.29)*3.3))
 sideband=max(0,min(1,(abs(u)-.72)*4))*max(0,min(1,(.78-t)*5))
 return mix(0,max(band,sideband)*.9,.96-max(band,sideband)*.9)
segment('broad fused four-eyed beetle head','head',[(15,0,44,0,0),(23,0,44,24,24),(35,0,45,33,30),(46,0,45,30,28),(53,0,45,20,22),(57,0,45,0,0)],head,34,36)
# Warped transverse separator attaches to head, not an extra eye.
def seam(t,a):
 q=math.sin(math.pi*t)**.46;u,f=math.cos(a),math.sin(a)
 # Thin actual divider between air and water eyes, not a thick lip.
 # Bright cyan upper edge, dark lower edge, same physical depth.
 tone=.82+.14*max(0,u)-.58*max(0,-u)
 return(-33+66*t,45+1.5*q*u,47+11*q*f),mix(0,tone,.96-tone)
surface(s,'continuous cyan waterline between lower and upper eyes','head',30,20,seam)
def tube(name,joint,path,radius,paint,normal=(0,1,0),rows=26,cols=24,flat=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.006))-bezier(ps,max(0,t-.006))).normalized();v=tan.cross(guide).normalized();n=v.cross(tan).normalized();r=(min(1,t*15)*min(1,(1-t)*14))**.55*radius(t);u,f=math.sin(a),math.cos(a);p+=v*r*u+n*r*f*flat;return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)
# Rounded lower jaw and paired short mandibles remain native JAW skin.
segment('lower curved mouth plate','jaw',[(30,0,23,0,0),(35,0,23,14,6),(43,0,23,16,7),(52,0,23,11,5),(55,0,23,0,0)],dark,22,28)
for side in (-1,1):
 crest='crest_left' if side<0 else 'crest_right';arm='arm_left' if side<0 else 'arm_right';foot='foot_left' if side<0 else 'foot_right';hind='hind_left' if side<0 else 'hind_right'
 # Antennae have a bent short swollen cyan tip, matching raw silhouette.
 tube('curved clubbed sensory antenna '+str(side),crest,[(side*10,64,29),(side*15,76,24),(side*24,88,17),(side*30,87,17)],lambda t:3.7+3.0*max(0,1-abs(t-.78)*5),blue,normal=(0,0,1),rows=30,cols=24)
 tube('short curved mandibular paddle '+str(side),'jaw',[(side*13,26,41),(side*11,25,48),(side*8,22,54),(side*6,21,57)],lambda t:5-2*t,blue,normal=(0,1,0),rows=20,cols=22,flat=.75)
 # Actual broad paddle blades with shallow concavity and rim. Three pairs
 # of independently skinned rowing legs preserve native movement.
 for label,joint,path,width in [
 ('middle powerful paddle',arm,[(side*26,45,7),(side*39,38,-1),(side*57,26,-10),(side*70,20,-25)],12),
 ('fore rowing paddle',foot,[(side*15,30,30),(side*21,23,37),(side*29,14,44),(side*39,9,47)],10),
 ('hind rowing paddle',hind,[(side*19,29,-5),(side*30,26,-19),(side*48,18,-31),(side*54,14,-43)],11)
 ]:
  ps=list(map(Vector,path))
  def paddle(t,a):
   p=bezier(ps,t);tan=(bezier(ps,min(1,t+.006))-bezier(ps,max(0,t-.006))).normalized();v=tan.cross(Vector((0,1,0))).normalized();n=v.cross(tan).normalized();u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.63;tip=max(0,min(1,(t-.22)*4));p+=v*r*width*u+n*r*(3.2*f+1.0*u*u)
   border=max(0,min(1,(abs(u)-.70)*5));gold=max(.12,.88*tip*(1-.85*border));return tuple(p),mix(.06*max(0,f)*border,gold,.94-gold)
  surface(s,label+' '+str(side),joint,30,28,paddle)
scene['source']='Original Rondive original four-eyed lake whirligig beetle';scene['native_rebuild']='tools/build-northstar-rondive.py'
(out/'rondive-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'rondive-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.1
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(0,.08,.48));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)