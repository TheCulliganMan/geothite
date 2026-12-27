"""Original Minnesota paddlefish fantasy pair, approved native 2603 art.
Dual gold sensory rostrum grows into a three-lobed cyan/violet array.
Actual tapered fish trunk, broad gills and heterocercal fin. Native mesh export
keeps the existing rig, original color coverage and physical length scaling.
Blender -- OUT [PREVIEW].
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'pinglet':[32767,9981,17861,0],'paddarray':[32767,29484,21771,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Pinglet/Paddarray front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s

def coat(s,t,a,head=False):
 adult=s=='paddarray';u,f=math.sin(a),math.cos(a)
 if adult:
  # Dark violet girdle around the shoulder with organic staggered leading
  # edge; cyan head, belly and rear trunk match the actual portrait.
  band=max(0,min(1,(.22-abs(t-.64-.12*f))*8));tail=.42*max(0,1-abs(t-.16+.11*f)*8);dark=max(band,tail);dark=dark*.19 if head else dark;white=.15*max(0,min(1,(-f-.5)*3))
  return mix(white,(1-white)*(1-dark),(1-white)*dark)
 # Golden head and bright lateral/ventral line, teal dorsal field.
 white=.20*max(0,min(1,(-f-.75)*4));gold=max(0,min(1,(-f+.14)*3));gold=max(gold,.88 if head else 0);return mix(white,(1-white)*gold,(1-white)*(1-gold))

def body(s,adult):
 # Slender fusiform paddlefish trunk, a little deeper adult. Not pike, not
 # trout's raised J-shaped tail. Shoulder transitions naturally to rostrum.
 rows=[(-56,3,45,0,0),(-46,1,45,12,11),(-24,0,44,23,20),(-4,0,44,29 if adult else 24,23 if adult else 19),(18,0,43,28 if adult else 23,22),(37,0,43,17,16),(45,0,43,0,0)]
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);return(x+w*u,y+h*f,z),coat(s,t,a)
 surface(s,'continuous paddlefish fusiform trunk','body',44,40,sample)
 rows=[(17,43,0,0),(26,45,19,19),(39,45,26 if adult else 23,21),(50,42,22,16),(58,37,12,9),(62,37,0,0)]
 def skull(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);return(w*u,y+h*f,z),coat(s,t,a,True)
 surface(s,'tapered sensitive paddlefish head','head',36,36,skull)

def stem(s,adult):
 # Flattened living rostrum connects every array lobe directly to the skull.
 rows=[(48,38,0,0),(53,38,10,6),(62,37,13,5),(72,36,12,4),(79,36,0,0)]
 def sample(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);return(w*u,y+h*f,z),mix(0,.98,.02)
 surface(s,'living flattened sensory rostrum','head',24,28,sample)

def lobe(s,name,path,w,d,normal):
 # Each paddle is a genuinely flattened cupped electroreceptor organ. Its
 # contrasting oval sensory patch wraps both faces, not an extra disc prop.
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();u,f=math.cos(a),math.sin(a);r=max(0,math.sin(math.pi*t))**.55
  p+=across*w*r*u*(.76+.28*t)+n*(d*r*f+1.1*r*u*u)
  spot=max(0,min(1,(1-((t-.63)/.27)**2-(u/.64)**2)*3.6));edge=max(0,min(1,(abs(u)-.77)*5))
  return tuple(p),mix(.13*edge*max(0,f),1-.91*spot,.91*spot)
 surface(s,name,'head',36,36,sample)

def fin(s,name,joint,path,w,d,normal,kind='fin'):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();u,f=math.cos(a),math.sin(a);r=max(0,math.sin(math.pi*t))**1.02
  ridge=max(0,1-abs(math.sin((u*3.6+t)*math.pi))*4);p+=across*w*r*u*(1.06-.37*t)+n*r*(d*f*(1+.24*ridge)+1.6*u*u)
  rim=max(0,min(1,(abs(u)-.73)*4));light=.24+.58*rim;return tuple(p),mix(.06*rim,light,1-light-.06*rim)
 surface(s,name,joint,28,24,sample)

def gill(s,side,adult):
 w=27 if adult else 24
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.65;y=63-34*t;z=23+9*t+10*r*u;x=side*(w*.84+1.9*r+1.3*r*f-4*t*t);rim=max(0,min(1,(-u-.62)*5));return(x,y,z),mix(.20*rim,.36+.46*rim,.64-.60*rim)
 surface(s,'articulated operculum '+str(side),'foot_left' if side<0 else 'foot_right',24,24,sample)

def tail(s):
 ps=list(map(Vector,[(8,47,-34),(16,45,-49),(24,48,-56),(28,53,-60)]))
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(Vector((0,1,0))).normalized();n=across.cross(tan).normalized();u,f=math.sin(a),math.cos(a);r=(min(1,t*13)*min(1,(1-t)*11))**.55*(15-8*t);p+=across*r*u+n*r*.9*f;return tuple(p),coat(s,t,a)
 surface(s,'tapered caudal peduncle','tail',32,28,sample)
for s,adult in [('pinglet',False),('paddarray',True)]:
 body(s,adult);stem(s,adult);tail(s)
 if adult:
  # Exact three-lobed adult rostrum; three organically joined sensory paddles
  # remain visible from both original rear and front source poses.
  lobe(s,'central electroreceptor paddle',[(0,36,68),(0,36,83),(0,36,101),(0,36,113)],13.5,4.5,(1,.12,0))
  for side in (-1,1):
   lobe(s,'lateral electroreceptor paddle '+str(side),[(side*3,36,67),(side*7,36+side*8,79),(side*11,36+side*20,90),(side*13,36+side*29,101)],12.5,4.6,(1,.12,.16*side))
 else:
  # Juvenile's two-lobed spoon, exactly two blue sensor patches over gold.
  for side in (-1,1):lobe(s,'paired juvenile sensory paddle '+str(side),[(side*3,37,67),(side*8,36+side*2,78),(side*14,35+side*4,91),(side*15,35+side*5,103)],12.5,4.7,(.30,.94,.1*side))
 for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
  gill(s,side,adult)
  fin(s,'strong broad pectoral fin '+str(side),joint,[(side*9,42,3),(side*25,34,-2),(side*43,22,-8),(side*50,14,-13)],15 if adult else 13,3.5,(0,.8,.45))
  fin(s,'small swept pelvic fin '+str(side),'body',[(side*8,26,-14),(side*19,22,-20),(side*26,15,-29),(side*30,13,-36)],8.5,2.4,(0,.8,.6))
 fin(s,'posterior paddlefish dorsal','body',[(0,59,-9),(0,71,-18),(4,79,-29),(7,63,-42)],13 if adult else 11,2.5,(1,0,0))
 fin(s,'paddlefish anal fin','body',[(6,27,-20),(8,19,-28),(15,14,-39),(19,20,-43)],10,2.3,(1,0,0))
 # A real unequal forked paddlefish caudal fin; upper lobe longer, ventral
 # lobe angles away, as in the approved small fish and adult rear art.
 fin(s,'upper heterocercal tail lobe','tail_tip',[(25,52,-56),(34,62,-67),(44,79,-85),(51,87,-96)],17 if adult else 14,3,(.8,0,.6))
 fin(s,'lower heterocercal tail lobe','tail_tip',[(25,52,-56),(35,45,-65),(43,34,-75),(48,30,-86)],13 if adult else 11,3,(.8,0,.6))
scene['source']='Original Pinglet gold paired sensor and Paddarray cyan triple sensor';scene['native_rebuild']='tools/build-northstar-paddlefish.py'
(out/'paddlefish-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'paddlefish-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.45
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(.12,-.05,.46));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
