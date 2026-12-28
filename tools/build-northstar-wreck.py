"""Original Northstar Wreckquiem: editable drowned hull spirit."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'wreckquiem':[32767,26389,7436,0]}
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

def surface(s,name,joint,rows,cols,sample,closed_loop=False):
 v=[];c=[];f=[]
 if closed_loop:
  # Real closed genus-one toroidal metal link: two periodic axes, no
  # collapsed cap and no polygon closing its central chain gap.
  for j in range(rows):
   for k in range(cols):
    p,w=sample(j/rows,k*math.tau/cols);v.append(xyz(p));c.append(w)
  for j in range(rows):
   for k in range(cols):
    f.append((j*cols+k,((j+1)%rows)*cols+k,((j+1)%rows)*cols+(k+1)%cols,j*cols+(k+1)%cols))
 else:
  for j in range(rows+1):
   N=1 if j in (0,rows) else cols
   for k in range(N):p,w=sample(j/rows,k*math.tau/cols);v.append(xyz(p));c.append(w)
  def ring(j,k):return 1+(j-1)*cols+k%cols
  for k in range(cols):
   f.append((0,ring(1,k),ring(1,k+1)))
   for j in range(1,rows-1):f.append((ring(j,k),ring(j+1,k),ring(j+1,k+1),ring(j,k+1)))
   f.append((ring(rows-1,k),len(v)-1,ring(rows-1,k+1)))
 me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));
 if bm.calc_volume(signed=True)<0:bmesh.ops.reverse_faces(bm,faces=list(bm.faces))
 bm.to_mesh(me);bm.free()
 a=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');p=me.color_attributes.new(name='ApprovedPalette',type='FLOAT_COLOR',domain='POINT')
 for i,w in enumerate(c):
  a.data[i].color=w;rgb=pigment(s,w);p.data[i].color=tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in rgb)+(1,)
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Wreckquiem front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s



s='wreckquiem'
def pw(x,e):return math.copysign(abs(x)**e,x)
def wood(t,u,f):
 # Uneven painted pale remnants over drowned chestnut planks: broken
 # pale ribs track length with jagged texture and accent shadows.
 stripe=max(0,min(1,(.30-abs(u+.20*math.sin(t*11)-.07))*7))
 fleck=max(0,min(1,(math.sin(t*15+u*9)*math.cos(f*10+t*4)-.54)*3.1))
 plane=max(0,min(1,(.50-abs(abs(u)-.62+.10*math.sin(4*t)))*3.2))*max(.28,min(1,(t+.16)*1.7))
 rust=max(0,min(1,(.31-abs(u-.37*math.cos(t*5)))*3.2))*max(0,min(1,(.72-t)*3))
 pale=max(.80*stripe,.25*fleck,.85*plane)*(1-.65*rust)
 seam=.80*max(0,1-abs(math.sin((t*6+u*.17)*math.pi))*9);return mix(.08*pale*(1-seam),.89*pale*(1-seam),.91*(1-pale)*(1-seam))
def shell(name,joint,rows,paint,rows_n=30,cols=32,rough=.6):
 def sample(t,a):
  x,y,z,wx,wz=interp(rows,t);u,f=pw(math.cos(a),.43),pw(math.sin(a),.54);rip=1+.020*math.sin(a*7+t*9)+.010*math.cos(a*11-t*13);dy=rough*math.sin(a*6+t*14)*math.sin(math.pi*t)
  P=[x+wx*u*rip,y+dy,z+wz*f*rip]
  # The old dark convex shell was a fake cavity. Recess the actual hull
  # and lower cabin around the bell's aperture, leaving its thick shoulder
  # walls intact and the eye clear above it.
  if name in ('jagged broken keel and floating wreck torso','split wheelhouse cabin') and f>0:
   h=(P[1]-40)/18
   lead=max(0,1-h*h)**.5*(18-3*h)
   hole=max(0,min(1,(lead-abs(P[0]))*.35))*max(0,min(1,(P[1]-21)*.24))*max(0,min(1,(58-P[1])*.30))
   P[2]-=21*hole*max(0,min(1,f*3))
  return tuple(P),paint(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
def sweep_piece(name,joint,path,radius,normal,paint,rows=28,cols=24,flatten=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();v=tan.cross(guide).normalized();n=v.cross(tan);u,f=math.cos(a),math.sin(a)
  r=(min(1,t*12)*min(1,(1-t)*11))**.65*radius(t);plank=("plank" in name or "yardarm" in name);u=pw(u,.38) if plank else u;f=pw(f,.38) if plank else f;p+=v*r*u+n*r*f*flatten;return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)

# Deep broken prow/chest, no feet: raw source tapers into a pale spirit.
hull=[(0,20,-2,0,0),(-2,27,-3,12,16),(-3,39,-2,26,25),(0,51,-1,32,29),(5,60,-1,28,26),(0,65,-2,0,0)]
shell('jagged broken keel and floating wreck torso','body',hull,wood,36,36,.65)
# Broken cabin leans unevenly and carries the original native eye bezel,
# with an open blackened lower recess beneath it.
head=[(0,44,10,0,0),(-3,50,10,21,14),(-2,60,9,26,19),(3,69,7,23,20),(7,79,3,18,15),(5,86,0,0,0)]
shell('split wheelhouse cabin','head',head,wood,34,36,.70)
def torn(t,u,f):
 stripe=max(0,min(1,(.31-abs(u+.20*math.sin(t*7)))*5));return mix(.10*stripe,.88*stripe,.81*(1-stripe))
def ink(t,u,f):return mix(0,.04,0)
def cold(t,u,f):return mix(.27+.38*t,.65-.28*t,.05)
# irregular ribs/boards separate visibly from the damaged hull but attach
# at the broad plank roots. Only seven authentic surviving ribs.
for side in (-1,1):
 for i in range(3):
  x=side*(13+i*5);z=-12+12*i
  sweep_piece('fractured side plank '+str(side)+' '+str(i),'body',[(x*.65,28,z-5),(x,43,z-2),(x*1.12,59,z+2),(x+side*9,73+i*3,z+5)],lambda t:(9.5+1.2*i)*(1-.65*t),(0,0,1),torn,22,20,.32)
# Pale damaged roof beams forming the tattered top, not a generic cap.
for i,path in enumerate([
 [(0,65,-4),(-4,76,-2),(-5,89,-5),(-8,103,-4)],
 [(4,72,-7),(15,76,-9),(22,82,-10),(29,92,-13)],
 [(-4,75,-6),(-15,80,-8),(-22,87,-10),(-24,90,-11)],
 [(1,72,-12),(2,82,-17),(10,88,-24),(12,89,-29)]
]):
 sweep_piece('splintered mast and yardarm '+str(i),'crest',path,lambda t:6-3*t,(0,0,1),torn,22,20,.68)
# Ruined spectral canvas runs along mast in tapered, torn lobes.
for i,path in enumerate([
 [(-6,91,-5),(0,89,-7),(6,85,-11),(9,77,-16)],
 [(-2,86,-7),(11,85,-10),(19,81,-12),(17,73,-18)],
 [(-9,87,-4),(-13,83,-8),(-14,77,-15),(-8,73,-17)]
]):
 sweep_piece('tattered pale rigging sail fragment '+str(i),'crest',path,lambda t:7.5*(1-.33*t),(1,0,.1),lambda t,u,f:mix(.12,.72,.12),20,20,.22)
# Genuine bell cup as a single closed solid: outer convex metal skin
# rolls over the bright thick mouth lip, then descends into a deep concave
# inner chamber. A central clapper is separate actual geometry.
profile=[(12,0,0),(15,8,8),(20,13,12),(27,18,16),(33,22,19),
         (34,22,19),(34,18.4,16.2),(31,17.5,15.5),(25,15,13),
         (17,8,7),(15,0,0)]
def bell(t,a):
 z,w,h=interp(profile,t);u,v=pw(math.cos(a),.65),pw(math.sin(a),.78)
 x=w*u*(1-.38*v);y=40+h*v
 lip=max(0,min(1,(.14-abs(t-.52))*11))
 if t>.60:
  # Dark inside volume, visible pale steel only on the rim and upper
  # chamber turn. No fake black flat disc across the aperture.
  col=mix(.015*lip,.045+.37*lip,.20+.46*lip)
 else:
  steel=max(.38,min(1,.71+.19*v+.18*math.cos(a*3)))
  col=mix(.08+.65*lip,.95*steel*(1-.68*lip),.93*(1-steel)*(1-.65*lip))
 return (x,y,z),col
surface(s,'open concave bell chamber and silver rolled lip','body',32,28,bell)
sweep_piece('separate hanging bell clapper stem','body',[(0,52,24),(0,47,25),(0,43,25),(0,38,26)],lambda t:1.7,(0,0,1),lambda t,u,f:mix(.02,.45,.46),15,12,.9)
def clapper(t,a):
 y,z,w,d=interp([(31,26,0,0),(33,27,4.1,3.5),(37,27,5.1,4),(40,26,2.8,2.6),(42,25,0,0)],t)
 return(w*math.cos(a),y,z+d*math.sin(a)),mix(.05+.56*max(0,math.sin(a))*.55,.22,.64-.26*max(0,math.sin(a)))
surface(s,'separate solid bell clapper','body',19,16,clapper)
# A pale broken ghost wisp replaces the former literal boat bottom.
for i,path in enumerate([
 [(0,31,-5),(1,17,-2),(12,11,1),(19,1,8)],
 [(-6,30,-1),(-11,21,5),(-13,13,11),(-20,7,13)],
 [(6,29,-8),(12,17,-7),(22,8,-2),(27,3,6)]
]):
 sweep_piece('tapered water spirit wisp '+str(i),'body',path,lambda t:10*(1-t*.75),(0,0,1),cold,26,24,.65)
# Each piece of chain is a real closed toroidal mesh with a visible
# central hole, alternating link planes along the native arm/tip curve.
def metal_link(name,joint,center,axis,angle,major,minor,gauge):
 center=Vector(center);T=Vector(axis).normalized()
 ref=Vector((0,0,1))
 if abs(T.dot(ref))>.92:ref=Vector((1,0,0))
 B=T.cross(ref).normalized();N=T.cross(B).normalized()
 B,N=B*math.cos(angle)+N*math.sin(angle),N*math.cos(angle)-B*math.sin(angle)
 def sample(t,a):
  theta=t*math.tau;u,v=math.cos(theta),math.sin(theta)
  C=center+T*major*u+B*minor*v
  # Correct elliptical radial normal; small gauge changes, no faceted
  # or filled central disc. Each link is interlocked with its neighbor.
  R=(T*u/major+B*v/minor).normalized()
  P=C+gauge*(R*math.cos(a)+N*math.sin(a))*(1+.06*math.sin(3*theta))
  light=max(0,min(1,.49+.32*math.sin(a)+.17*math.cos(theta)))
  return tuple(P),mix(.09*light,.92*light,.86*(1-light))
 surface(s,name,joint,16,8,sample,True)
def links(side,joint,ctrl,count,start):
 ps=list(map(Vector,ctrl))
 for i in range(count):
  t=(i+.25)/(count-.50)
  t=max(0,min(1,t))
  P=bezier(ps,t)
  T=(bezier(ps,min(1,t+.02))-bezier(ps,max(0,t-.02))).normalized()
  metal_link('cast open chain link '+str(side)+' '+str(start+i),joint,P,T,(start+i)*math.pi*.5,5.9,3.8,1.28)
for side in (-1,1):
 arm='arm_left' if side<0 else 'arm_right';tip='tip_left' if side<0 else 'tip_right'
 metal_link('cast shoulder chain eyelet '+str(side),'body',(side*23,61,16),(0,1,-.10),0,5.2,4.4,1.48)
 links(side,arm,[(side*22,61,14),(side*33,66,17),(side*44,55,14),(side*47,44,13)],4,0)
 links(side,tip,[(side*43,51,13),(side*50,42,16),(side*52,26,15),(side*47,16,13)],4,4)
 sweep_piece('cast anchor shank '+str(side),tip,[(side*47,29,13),(side*47,21,13),(side*46,13,15),(side*45,7,16)],lambda t:6,(0,0,1),wood,20,20,.85)
 for k in (-1,1):
  sweep_piece('forged curved fluke '+str(side)+' '+str(k),tip,[(side*45,7,16),(side*45+k*12,4,16),(side*45+k*19,12,15),(side*45+k*15,23,13)],lambda t:5.6*(1.2-.72*t),(0,0,1),wood,24,24,.77)
scene['source']='Original Wreckquiem original Lake Superior living wreck spirit';scene['native_rebuild']='tools/build-northstar-wreck.py'
(out/'wreck-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'wreck-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 def eye_proxy(label,p,r,rgba):
  bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=12,location=xyz(p))
  ob=bpy.context.object;ob.name='STUDIO ONLY '+label;ob.scale=(r[0]/100,r[2]/100,r[1]/100)
  m=bpy.data.materials.new(label);m.diffuse_color=(*rgba,1);ob.data.materials.append(m)
 eye_proxy('small single dark eye rim',(0,64,29),(3.4,4,2.3),(.02,.02,.023))
 eye_proxy('single pale iris',(0,64,30.9),(2.5,3.0,.85),(.90,.92,.92))
 eye_proxy('single dark pupil',(0,64.2,31.7),(1.3,2.0,.5),(.015,.015,.018))
 eye_proxy('tiny white catchlight',(-.65,65,32.1),(.67,.86,.31),(.98,.98,.98))
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.15
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(0,0,.53));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)