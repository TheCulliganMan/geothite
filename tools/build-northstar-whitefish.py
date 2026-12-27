"""Original Northstar cinderfin and brinebraze native editable whitefish family."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'cinderfin':[32767,11871,8427,0],'brinebraze':[32767,10843,7368,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Cinderfin/Brinebraze front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s

def fin(s,name,joint,path,w,d,normal,kind='fin'):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();u,f=math.cos(a),math.sin(a);r=max(0,math.sin(math.pi*t))**1.02
  ridge=max(0,1-abs(math.sin((u*3.6+t)*math.pi))*4);p+=across*w*r*u*(1.06-.37*t)+n*r*(d*f*(1+.24*ridge)+1.6*u*u)
  rim=max(0,min(1,(abs(u)-.73)*4));light=.28+.56*rim;stripe=max(0,1-abs(t-.58)*8) if "caudal" in name else 0;light=.08+.16*rim if "caudal" in name else light;stripe=max(stripe,.94*max(0,min(1,(t-.48)*5))) if "cheek crest" in name or ("dorsal" in name and s=="brinebraze") else stripe;return tuple(p),mix(.92*stripe,(1-stripe)*light,(1-stripe)*(1-light))
 surface(s,name,joint,28,24,sample)


def skin(s,t,a,head=False):
 adult=s=='brinebraze';u,f=math.sin(a),math.cos(a)
 # Source dark flank bands, orange/amber upper field, silver white chin.
 if head:
  blaze=max(0,min(1,(.17-abs(f-.49+.42*t))*14))
  cheek=max(0,min(1,(.26-abs(t-.44-.17*f))*12))
  white=max(blaze,.92*max(0,min(1,(-f-.26)*3)))
  return mix(white,(1-white)*(1-cheek),(1-white)*cheek)
 band=max(0,min(1,(.52-math.cos((t-.18*f)*math.tau*(2.35 if adult else 1.5)))*2.4))
 white=max(0,min(1,(-f-.59)*5))
 return mix(white,(1-white)*(1-band),(1-white)*band)

def trunk(s,adult):
 rows=[(-55 if adult else -30,8,44,0,0),(-43 if adult else -22,5,44,13,12),(-24,0,44,24,23),(-3,0,44,30,28),(18,0,44,29,26),(32,0,43,19,19),(39,0,43,0,0)]
 if not adult: rows[2]=(-15,0,44,24,23)
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);return(x+w*math.sin(a),y+h*math.cos(a),z),skin(s,t,a)
 surface(s,'deep continuous burning whitefish flank','body',40,40,sample)
 rows=[(14,44,0,0),(23,45,24,25),(37,44,29,25),(48,42,25,18),(58,36,15,11),(65,34,0,0)]
 def head(t,a):
  z,y,w,h=interp(rows,t);return(w*math.sin(a),y+h*math.cos(a),z),skin(s,t,a,True)
 surface(s,'sculpted silver blaze and tapered jaw skull','head',36,36,head)

def gill(s,side,adult):
 # The dark gill crescent visible immediately behind the eye.
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.67
  return (side*(24+3.5*r+1.7*r*f-5*t*t),65-44*t,20+8*t+11*r*u),mix(.18*max(0,-u),.21+.39*max(0,-u),.72-.57*max(0,-u))
 surface(s,'crescent articulated charcoal operculum '+str(side),'foot_left' if side<0 else 'foot_right',28,28,sample)

def caudal(s,adult):
 pp=[(9,45,-34),(18,47,-47),(26,54,-57),(34,54,-65)] if adult else [(8,45,-21),(15,44,-30),(24,46,-39),(26,46,-43)]
 pv=list(map(Vector,pp))
 def peduncle(t,a):
  p=bezier(pv,t);d=(bezier(pv,min(1,t+.005))-bezier(pv,max(0,t-.005))).normalized();across=d.cross(Vector((0,1,0))).normalized();n=across.cross(d).normalized();r=max(0,math.sin(math.pi*t))**.35*(17-5*t)
  p+=across*r*math.sin(a)+n*r*.83*math.cos(a);return tuple(p),mix(0,.08,.92)
 surface(s,'swept caudal peduncle','tail',32,28,peduncle)
 tip=pp[-1];tx,ty,tz=tip;tx-=6;tz+=9
 if adult:
  paths=[[(tx,ty,tz),(48,66,-76),(65,87,-84),(83,99,-87)],[(tx,ty,tz),(51,55,-77),(75,57,-93),(88,63,-99)]]
 else:
  paths=[[(tx,ty,tz),(34,55,-54),(43,72,-65),(48,80,-71)],[(tx,ty,tz),(34,41,-56),(47,32,-65),(50,31,-68)]]
 for i,p in enumerate(paths):fin(s,'split charcoal caudal lobe '+str(i),'tail_tip',p,14 if adult else 11,3.6,(.80,0,.6))

for s,adult in [('cinderfin',False),('brinebraze',True)]:
 trunk(s,adult);caudal(s,adult)
 for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
  gill(s,side,adult)
  fin(s,'strong broad amber pectoral '+str(side),joint,[(side*12,42,9),(side*24,30,4),(side*43,15,-7),(side*51,9,-12)],13 if adult else 11,3.3,(0,.8,.45))
  fin(s,'pelvic ventral '+str(side),'body',[(side*11,25,-4),(side*18,17,-11),(side*28,13,-23),(side*33,10,-31)],9,2.8,(0,.7,.6))
  fin(s,'head swept silver cheek crest '+str(side),'head',[(side*12,54,49),(side*17,59,41),(side*23,65,34),(side*29,69,29)],6.8,2.1,(.8,0,.6))
  if adult: fin(s,'long armored lower cheek flange '+str(side),'head',[(side*19,40,46),(side*26,36,32),(side*30,28,19),(side*31,25,8)],8.5,2.5,(.9,0,.4))
 # Juvenile single expressive dorsal sail, adults three silhouette prongs
 # with silver lips and dark roots; distinct source anatomy, no copied fin.
 n=3 if adult else 1
 for i in range(n):
  z=16-i*17
  fin(s,'burning dorsal ridge '+str(i),'body',[(0,63-i*2,z),(0,78-i*2,z-5),(1,91-i*5 if adult else 88,z-13),(1,61-i*2,z-25)],13 if adult else 16,3.1,(1,0,0))
 fin(s,'rear anal fin','body',[(0,23,-15),(0,14,-20),(5,7,-31),(9,17,-38)],10,2.4,(1,0,0))
scene['source']='Original Cinderfin banded cinder silverfish and Brinebraze armored burning whitefish';scene['native_rebuild']='tools/build-northstar-whitefish.py'
(out/'whitefish-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'whitefish-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.55
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(.12,-.05,.46));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)