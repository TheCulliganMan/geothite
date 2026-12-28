"""Original Northstar Tactunnel original star-nosed mole sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-tactunnel.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
scene.render.threads_mode='FIXED';scene.render.threads=3
PI=math.pi
specs={'tactunnel':((255,172,24),(115,65,205))}
parts=[]
def xyz(p):x,y,z=p;return (x/100,-z/100,y/100)
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w=0,l=0,d=0):
 a=[max(0,min(1,x)) for x in (w,l,d)];s=max(1,sum(a));return (*[x/s for x in a],1)
def clamp(x):return max(0,min(1,x))
def materials(species):
 mat=bpy.data.materials.new(species+' native pigment studio');mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links
 a=nodes.new('ShaderNodeVertexColor');a.layer_name='NativePigmentWeights'
 sep=nodes.new('ShaderNodeSeparateColor');links.new(a.outputs['Color'],sep.inputs[0])
 pal=[(1,1,1),*[tuple(v/255 for v in rgb) for rgb in specs[species]]]
 # RGB555 colors are sRGB source. Studio shader converts them to linear.
 linear=lambda v:v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
 cs=[]
 for j,color in enumerate(pal):
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=tuple(linear(x) for x in color)
  links.new(sep.outputs[j],n.inputs['Scale']);cs.append(n.outputs['Vector'])
 ad=nodes.new('ShaderNodeVectorMath');ad.operation='ADD';links.new(cs[0],ad.inputs[0]);links.new(cs[1],ad.inputs[1])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(ad.outputs[0],add.inputs[0]);links.new(cs[2],add.inputs[1])
 p=nodes.get('Principled BSDF');links.new(add.outputs[0],p.inputs['Base Color']);p.inputs['Roughness'].default_value=.57;p.inputs['Specular IOR Level'].default_value=.29
 return mat
mats={s:materials(s) for s in specs}
colls={s:bpy.data.collections.new(s+' | original tactile burrower') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 # Adaptive topology budget: preserve the sculpt sampling functions and all
 # pigment weights, preserve tiny expressive pieces, lower only excessive
 # curved-surface sampling. Native model hard ceiling is 20k total.
 if export:
  if level:
   rows=round(rows*1.10);sides=round(sides*1.10);level=0
  count=(rows-1)*sides+2
  scale=0.60 if count>1000 else 0.69 if count>550 else 0.84 if count>300 else 1.
  rows=max(10,round(rows*scale));sides=max(9,round(sides*scale))
  # Restore perceptually important larger smooth silhouettes with the spare
  # budget taken from six tiny gold knuckle markers.
  sizes={'arched velvet coat with branching golden contour marks':(43,38),
         'powerful digging shoulder':(30,23),'burrowing hind hock':(25,21),
         'flexible curled tail':(31,23),'five-lobed recessed star nose':(38,60)}
  if name in sizes:rows,sides=sizes[name]

 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i+1),ring(1,i)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j,i+1),ring(j+1,i+1),ring(j+1,i)))
  faces.append((ring(rows-1,i),ring(rows-1,i+1),len(verts)-1))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attrs=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attrs.data[i].color=c
 for f in me.polygons:f.use_smooth=True
 ob=bpy.data.objects.new(label,me);colls[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;ob['preview_only']=not export
 me.materials.append(mats[species])
 if level:
  m=ob.modifiers.new('Smooth sculpt','SUBSURF');m.levels=level;m.render_levels=level
 if not export:return
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);mesh=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);mesh.calc_loop_triangles();attr=mesh.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in mesh.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in mesh.vertices],pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(mesh.vertices))],indices=[i for tri in mesh.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
def ell(s,n,j,center,radii,paint,level=0,export=True):
 def sample(t,a):
  R=math.sin(PI*t);x=math.cos(a);z=math.sin(a)
  return (center[0]+radii[0]*R*x,center[1]+radii[1]*math.cos(PI*t),center[2]+radii[2]*R*z),paint(t,a)
 part(s,n,j,18,24,sample,level,export)
def tube(s,n,j,points,radii,paint,rows=22,sides=14,level=0,export=True):
 points=[Vector(v) for v in points]
 # Stable sweep frame selected from the whole curve, not from a switching
 # per-sample up vector (which can twist a vertical steam curl or keel).
 axes=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
 tangents=[(b-a).normalized() for a,b in zip(points,points[1:])]
 ref=min(axes,key=lambda axis:max(abs(axis.dot(t)) for t in tangents))
 def sample(t,a):
  u=t*(len(points)-1);i=min(len(points)-2,int(u));b=u-i
  A=points[max(0,i-1)];B=points[i];C1=points[i+1];D=points[min(len(points)-1,i+2)]
  Q=(-A+3*B-3*C1+D);R=(2*A-5*B+4*C1-D);S=(-A+C1)
  C=.5*((2*B)+S*b+R*b*b+Q*b*b*b)
  tangent=(S+2*R*b+3*Q*b*b).normalized();v=tangent.cross(ref)
  if v.length<.1:v=tangent.cross(Vector((0,0,1)))
  v.normalize();w=tangent.cross(v).normalized()
  R=(radii[i]*(1-b)+radii[i+1]*b)*min(1,math.sin(PI*t)*12)
  q=C+R*(math.cos(a)*v+math.sin(a)*w)
  return q,paint(t,a)
 part(s,n,j,rows,sides,sample,level,export)
s='tactunnel'
violet=lambda t,a:pigment(.025,.025,.91)
gold=lambda t,a:pigment(.035,.94,.02)
ink=lambda t,a:pigment(0,.01,.055)
# Low arched tunneling body: firm shoulders, rounded hips and gold tactile
# contour marks embedded in the native purple coat, exactly distinct from
# a generic rodent. Directional small coat waves are real skin relief.
def body(t,a):
 R=math.sin(PI*t)**.78;u=math.cos(a);v=math.sin(a)
 z=-53+94*t
 x=39*R*u*(.94+.08*math.sin(PI*t))
 y=46+32*R*v-7*clamp((t-.6)*2.5)
 nx=x/39;ny=(y-46)/32;nz=(z+6)/47
 # Two narrow angular branching tactile chevrons wrap both flanks
 # from the original rear design. Sharp dark margins separate the
 # orange channels from the purple coat instead of a smeared ribbon.
 line=.21+.34*clamp((nz+.87)*1.62)
 if nz>.0:line=.52-.16*clamp(nz*2.2)
 stripe=abs(abs(nx)-line)
 if nz<-.34:stripe=min(stripe,abs(abs(nx)-(line+.30*clamp((-.34-nz)/.48))))
 side_mask=clamp(ny*5+.24)
 light=clamp((.092-stripe)*28)*side_mask
 edge=clamp((.15-stripe)*18)*side_mask*(1-light)
 fur=(.5+.5*math.cos(45*t+22*u))**5*clamp(v+.4)*.37
 p=(x*(1+.027*fur),y+.75*R*fur,z)
 # Raised coat contour with a tiny velvet ridge within the color
 # channel. Body outer envelope remains governed by the head/paws.
 p=(p[0],p[1]+.52*light*max(0,v),p[2])
 return p,pigment(.04*fur,.96*light,.94*(1-light)-.06*fur-.34*edge)
part(s,'arched velvet coat with branching golden contour marks','body',56,52,body,0)
tube(s,'flexible curled tail','brush',[(0,46,-34),(0,41,-49),(12,44,-60),(15,51,-64)],[9,8,6,2.8],lambda t,a:pigment(.035,.06*clamp(math.cos(a)),.87),rows=34,sides=24,level=1)
# Broad front face with low dark muzzle and precise golden nasal mark.
def head(t,a):
 R=math.sin(PI*t)**.77;u=math.cos(a);v=math.sin(a)
 cheek=clamp(1-(2*t-.65)**2*2)
 x=32*R*u*(1+.12*cheek*abs(u))
 # Keep the broad head crown but taper the low facial cheek into
 # the actual star-snout, rather than two round stacked bulbs.
 x*=1-.19*clamp((.34-t)*5)
 y=18+62*t-3.2*math.sin(PI*t)
 z=30+29*R*v-2.0*cheek*clamp(-v)
 fur=(.5+.5*math.cos(19*t+3*v))**3*abs(u)**2
 return (x,y+.5*fur,z),pigment(.045*fur,0,.95-.055*fur)
part(s,'low broad tactile mole head','head',34,40,head,0)
# Tiny rounded violet mole ears, tucked behind the wedge rather than
# giant external pinnae. Both remain rigidly owned by the head.
for side in (-1,1):
 ell(s,'small tucked violet mole ear','head',(side*24,58,29),(5.5,7.0,4.5),lambda t,a:pigment(.025,0,.90),0)

def snout(t,a):
 R=math.sin(PI*t)**.82;u=math.cos(a);v=math.sin(a)
 # Narrow triangular muzzle volume near the mandible; the approved
 # five-lobed nose and the exact eye and jaw joints remain separate.
 xx=24*R*u*(.88+.12*clamp(t*2))
 return (xx,18+32*t,48+21*R*v),pigment(.025,0,.78+.15*clamp(-v))
part(s,'soft dark star-snout muzzle','head',28,36,snout,0)
# Approved latest v4: exactly FIVE short blunt fleshy lobes. A single
# closed manifold nose pad with real central recessed black nostril;
# no ten long rays, loose tip beads or paired black blobs.
profile=[(0,63),(.52,65),(.86,67), (1.0,70),(.96,72.5),(.68,73.6),(.33,74.1),(.22,73.1),(0,71.4)]
def nose_pad(t,a):
 q=t*(len(profile)-1);i=min(len(profile)-2,int(q));f=q-i
 r,z=[profile[i][k]*(1-f)+profile[i+1][k]*f for k in (0,1)]
 # Five slightly irregular, broad organic fingers rather than sharp
 # uniform gear teeth. Angle pi/2 centers one upper lobe.
 phase=a-PI/2
 petal=(.5+.5*math.cos(5*phase))**.90
 gain=(1+.070*math.cos(phase*2+.45)+.025*math.sin(phase*3-.3))
 radius=(9.6+6.4*petal*clamp((r-.25)*3))*r*(1+(gain-1)*clamp((r-.25)*3))
 x=radius*math.cos(a);y=32+radius*.91*math.sin(a)
 nostril=clamp((.35-r)*13.5) if t>.73 else 0
 border=clamp((r-.91)*12)*clamp((abs(t-.40)-.05)*8)
 return (x,y,z),pigment(.045*(1-nostril)*(1-border),.96*(1-nostril)*(1-border),.005)
part(s,'five-lobed recessed star nose','head',38,60,nose_pad)
# Huge native spade forepaws and three pale claws per paw, scaly orange
# knuckle contours flowing continuously into shoulder and finger bases.
for sign,front,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
 tube(s,'burrowing hind hock',hind,[(sign*21,43,-20),(sign*24,34,-23),(sign*27,24,-26),(sign*28,12,-28)],[15,14,12,10],violet,rows=28,sides=24,level=1)
 ell(s,'grounded rear pad',hind,(sign*28,9,-25),(11,8,13),violet,0)
 for k in (-1,1):
  # Tiny blunt rear claws; separate and planted under the small purple
  # hind pad, not giant spherical black boots.
  def rear_claw(t,a,sign=sign,k=k):
   r=math.sin(PI*t)**.55;u,v=math.cos(a),math.sin(a)
   return (sign*28+k*4.6+2.7*r*u,8-6*t+2.0*r*v,-16+8*t),pigment(.91,.01,.04)
  part(s,'small pale hind claw',hind,14,16,rear_claw,0)
 tube(s,'powerful digging shoulder',front,[(sign*23,51,5),(sign*32,42,17),(sign*40,30,27),(sign*46,15,33)],[15,18,16,13],violet,rows=32,sides=28,level=1)
 def paddle(t,a,sign=sign):
  R=math.sin(PI*t)**.77;u=math.cos(a);v=math.sin(a)
  # The palm's elliptical cross section flows up into the extended
  # forearm and then broadens to the same approved six digging claws.
  # Upper shoulder/hand overlap is organic, never a detached cuff.
  zz=32+21*R*v-2.2*clamp((t-.55)*3)
  return (sign*46+20*R*u,7+30*t,zz),pigment(.03,0,.92-.05*clamp(v))
 part(s,'broad shovel paw palm',front,30,36,paddle,0)
 for i in (-1,0,1):
  x0=sign*45+i*11;x1=sign*42+i*15;z1=68-i*i*5
  def claw(t,a,x0=x0,x1=x1,z1=z1):
   r=math.sin(PI*t)**.64*(8-5*t);u=math.cos(a);v=math.sin(a)
   return (x0+(x1-x0)*t+r*u,24-23*t+r*.70*v,43+(z1-43)*t),pigment(.92-.24*clamp(-v),.035,.025)
  part(s,'long curved ivory digging claw',front,32,24,claw,0)
# Source uses real native glare and articulated chin; studio stand-ins only.
tube(s,'preview dark native jaw','head',[(-11,27,64),(0,25,68),(11,27,64)],[1.8,2,1.8],ink,rows=18,export=False)
for sign in (-1,1):
 ell(s,'preview native glare eye','head',(sign*16,49,53),(9,7,6),lambda t,a:pigment(.98,.01,0),0,False)
 ell(s,'preview native pupil','head',(sign*15,49,59),(4.3,4.8,2),ink,0,False)
 ell(s,'preview pupil glint','head',(sign*15-1,51,60.5),(1.2,1.1,.6),lambda t,a:pigment(.98,.01,0),0,False)
 tube(s,'preview native stern brow','head',[(sign*6,52,58),(sign*16,56,54),(sign*26,60,50)],[2.4,3.0,2],violet,rows=16,export=False)
(out/'tactunnel.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'tactunnel.blend'))
if '--mesh-only' in sys.argv: raise SystemExit(0)
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.25
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=1.83
for view,pos in [('front',(1.8,-4.5,1.6)),('back',(-1.8,4.5,1.6)),('side',(4.6,-1.0,1.6))]:
 cam.location=pos;aim(cam,(0,0,.42));scene.render.filepath=str(out/f'tactunnel-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
