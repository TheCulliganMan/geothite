"""Original Northstar Keypout/Latchusk editable burbot family."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'keypout':[32767,23346,15688,0],'latchusk':[32767,28309,11654,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Keypout/Latchusk front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s


def coat(s,t,a,head=False):
 adult=s=='latchusk';u,f=math.sin(a),math.cos(a)
 # The source's organic pale patches wrap a dark back with a glowing chin.
 contour=.38*math.sin(t*math.tau*2.3+u*3.6)+.36*math.cos(t*math.tau*3.6+f*5.4)+.29*math.sin(u*7+f*3-t*17)
 pale=max(0,min(1,(contour-.12)*8));pale=max(pale,max(0,min(1,(-f-.2)*2.1)))
 if head:pale=max(.22,pale,max(0,min(1,(-f+.04)*3)))
 if adult:
  # The original mature burbot is not an evenly mottled lavender
  # cylinder: an angular dark dorsal cape crowns the large lilac
  # flank, with smaller broken markings at its physical boundary.
  boundary=.48+.19*math.sin(4*math.tau*t+u*1.8)+.095*math.cos(8*math.tau*t-u*4)
  flank=max(0,min(1,(boundary-f)*13))
  islands=max(0,min(1,(contour-.45)*12))*max(0,min(1,(f+.22)*3))*max(0,min(1,(.7-f)*4))
  pale=flank*(1-.75*islands)
  if head:pale=max(pale,.94*max(0,min(1,(.43-f)*6)),.90*max(0,min(1,(t-.35)*4))*max(0,min(1,(.93-f)*5)))*(1-.42*islands)
  return mix(.04*max(0,min(1,(-f-.73)*5)),.98*pale,.98*(1-pale))
 return mix(.04*max(0,min(1,(-f-.73)*5)),pale*.96,(1-pale)*.96)

def section(s,name,joint,rows,head=False):
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);size=1 if head or s=="latchusk" else .79;return(x+w*size*math.sin(a),y+h*size*math.cos(a),z),coat(s,t,a,head)
 surface(s,name,joint,40,40,sample)

def swept(s,name,joint,path,width,height):
 ps=list(map(Vector,path))
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(Vector((0,1,0))).normalized();n=across.cross(tan).normalized();u,f=math.sin(a),math.cos(a);r=(min(1,t*8)*min(1,(1-t)*8))**.40;size=1 if s=="latchusk" else .75;p+=across*r*width(t)*u*size+n*r*height(t)*f*size
  return tuple(p),coat(s,t,a)
 surface(s,name,joint,40,36,sample)

def ribbon(s,name,joint,p0,p1,p2,p3,width,normal,adult,upper=True):
 ps=list(map(Vector,(p0,p1,p2,p3)));guide=Vector(normal).normalized()
 # Each continuous ribbon fin is a real folded membrane with multiple rays
 # and a scalloped fringe; no row of attached ellipsoids or spikes.
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();u,f=math.cos(a),math.sin(a);r=max(0,math.sin(math.pi*t))**.58
  ray=(.5+.5*math.cos(t*math.tau*(8 if adult else 5)))**3
  p+=across*r*width*u*(.82+.18*ray)+n*r*(2.9*f*(1+.33*ray)+1.0*u*u)
  rim=max(0,min(1,(abs(u)-.76)*5));return tuple(p),mix(.04*rim,.13+.34*rim+.24*ray,1-.04*rim-.13-.34*rim-.24*ray)
 surface(s,name,joint,32,22,sample)

def operculum(s,side):
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.67;y=64-33*t;z=26+7*t+10*r*u;x=side*(27+2.8*r+1.5*r*f-3*t*t)
  return(x,y,z),mix(0,.22+.65*max(0,-u),.78-.65*max(0,-u))
 surface(s,'hinged curved burbot operculum '+str(side),'foot_left' if side<0 else 'foot_right',24,24,sample)
def barbel(s,adult):
 # A single curled key-shaped living barbel attached to the moving jaw.
 # Closed tube with thicker terminal hook, not a floating rigid prop.
 points=[(0,41,71),(0,34,74),(2,26,78),(6,17,82),(10,12,86),(14,13,86),(19,18,82),(19,25,78)] if adult else [(0,41,71),(0,34,74),(2,26,78),(5,19,82),(9,15,85),(11,16,86),(13,21,82)]
 def place(t):
  return Vector(interp(points,t))
 def sample(t,a):
  p=place(t);d=(place(min(1,t+.008))-place(max(0,t-.008))).normalized();side=d.cross(Vector((1,0,.2))).normalized();n=d.cross(side).normalized();r=(min(1,t*11)*min(1,(1-t)*10))**.52*(4.7+ (1.8 if adult else .5)*max(0,1-abs(t-.72)*4));p+=side*r*math.cos(a)+n*r*math.sin(a);band=.32*max(0,math.cos(t*math.tau*2))
  if adult:
   # Flatten the living key's terminal hook into a curved ward
   # rather than a round dangling blob. Keep source y and the
   # low contact envelope exactly; the root remains in the jaw.
   center=place(t)
   p.x=center.x+(p.x-center.x)*(1-.48*max(0,min(1,(t-.28)*4))*max(0,min(1,(p.y-7)*.4)))
   p.z-=6.5*max(0,min(1,(t-.84)*6.25))**1.4
   band=max(band,.72*max(0,min(1,(math.cos(a)-.28)*3))*max(0,min(1,(t-.10)*5)))
  return tuple(p),mix(.04,1-.04-band,band)
 surface(s,'living curled key barbel','jaw',34,24,sample)
for s,adult in [('keypout',False),('latchusk',True)]:
 barbel(s,adult)
 section(s,'continuous tapering eel trunk','body',[(-44,14,44,0,0),(-35,8,47,15,13),(-17,1,50,23,19), (7,0,51,27,21),(29,0,51,25,18),(41,0,50,0,0)])
 section(s,'wide depressed burbot skull','head',[(20,0,50,0,0),(28,0,51,26,18),(45,0,51,36,18),(61,0,51,32,13),(73,0,45,17,9),(78,0,43,0,0)],True)
 # The two original bend pivots remain; sculpt overlapping necks so rotations
 # never expose a floating tail at rest.
 swept(s,'first living eel caudal curve','tail',[(4,51,-15),(13,49,-33),(33,39,-53),(48,38,-54)],lambda t:22-7*t,lambda t:16-4*t)
 swept(s,'second living eel caudal curve','tail_tip',[(37,38,-53),(51,35,-60),(73,42,-54),(79,56,-42)],lambda t:15-4*t,lambda t:13-3*t)
 ribbon(s,'rounded upward caudal membrane','tail_tip',(66,42,-53),(78,51,-46),(88,69,-37),(91,77,-31),19 if adult else 15,(.6,0,-.8),adult)
 # Separate first dorsal lobe, long second dorsal ribbon wrapping native
 # body, and continuation on the bending tail.
 ribbon(s,'first dorsal crown','body',(0,62,25),(0,72,18),(0,79,5),(0,66,-5),11 if adult else 7,(1,0,0),adult)
 ribbon(s,'long scalloped dorsal ribbon','body',(0,65,1),(0,71,-14),(6,66,-30),(15,58,-42),15 if adult else 9,(1,0,0),adult)
 if adult:
  ribbon(s,'dorsal ribbon bend continuation','tail',(12,56,-30),(21,58,-42),(32,54,-51),(45,47,-54),12,(.8,0,.6),adult)
  ribbon(s,'long ventral anal ribbon','body',(0,35,11),(0,18,-5),(3,20,-22),(12,29,-37),14,(1,0,0),adult,False)
  ribbon(s,'ventral ribbon bend continuation','tail',(8,30,-29),(20,24,-42),(32,26,-51),(45,30,-54),10,(.8,0,.6),adult,False)
 for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
  operculum(s,side)
  ribbon(s,'rounded broad side fin '+str(side),joint,(side*13,44,28),(side*27,36,20),(side*41,26,10),(side*48,24,3),13 if adult else 9,(.2,.9,.25),adult)
  ribbon(s,'small throat pelvic fin '+str(side),'body',(side*8,36,29),(side*13,30,20),(side*18,23,7),(side*20,22,2),5.5,(0,.8,.6),adult)
scene['source']='Original Keypout and Latchusk bent freshwater burbot spirit';scene['native_rebuild']='tools/build-northstar-burbot.py'
(out/'burbot-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'burbot-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.52
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(.12,-.05,.46));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)