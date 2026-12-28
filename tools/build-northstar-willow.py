"""Original Northstar riparian willow: arching branches and pendulous live
lanceolate leaf sprays. Blender mesh export provides exact shared indexed LOD.
Run blender -b --threads 4 --python tools/build-northstar-willow.py -- out."""
import bpy,sys,json,random,hashlib,math
from pathlib import Path
from mathutils import Vector
from math import sin,cos,tau,pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
R=random.Random(492731);Z=Vector((0,0,1));V=Vector
def radial(a):return V((cos(a),sin(a),0))
def tint(c,n):return tuple(min(1.,max(0.,q*n))for q in c)+(1.,)
P=[];C=[];Leaf=[];F=[];tiny_twigs=[]
def vertex(p,c,leaf=False):P.append(tuple(p));C.append(c);Leaf.append(leaf);return len(P)-1
def tri(a,b,c):
 if (V(P[b])-V(P[a])).cross(V(P[c])-V(P[a])).length>1e-9:F.append((a,b,c))
def tube(path,radii,pigment,sides=6):
 rings=[]
 for j,(c,r) in enumerate(zip(path,radii)):
  axis=(path[min(j+1,len(path)-1)]-path[max(j-1,0)]).normalized();side=axis.cross(V((1,0,0)))
  if side.length<.1:side=axis.cross(V((0,1,0)))
  side.normalize();other=axis.cross(side);ring=[]
  for k in range(sides):
   a=k*tau/sides;q=c+(side*cos(a)+other*sin(a))*r*(1+.105*sin(a*3+j*.8));q.z=max(q.z,0.)
   if j==0 and c.z==0.:q.z=0.
   ring.append(vertex(q,tint(pigment,.75+.24*(.5+.5*sin(a*5+1.6))+.07*R.random())))
  if rings:
   old=rings[-1]
   for k in range(sides):l=(k+1)%sides;tri(old[k],old[l],ring[k]);tri(ring[k],old[l],ring[l])
  rings.append(ring)
 for ring,p,flip in [(rings[0],path[0],True),(rings[-1],path[-1],False)]:
  i=vertex(p,tint(pigment,.83));
  for k in range(sides):
   l=(k+1)%sides;tri(ring[l],ring[k],i) if flip else tri(ring[k],ring[l],i)
# A six-vertex shallow, curved leaf, leaf tips pointed rather than cones.
# Both sides are genuine geometry; no alpha card or giant inflated capsule.
def leaf(root,axis,L,W,c,twist):
 axis=axis.normalized();side=axis.cross(Z)
 if side.length<.12:side=axis.cross(V((1,0,0)))
 side.normalize();side=(side*cos(twist)+axis.cross(side)*sin(twist)).normalized();normal=side.cross(axis).normalized()
 mid=root+axis*L*.46-Z*L*.06;tip=root+axis*L-Z*L*.14
 ring=[vertex(root,tint(c,.72),True),vertex(mid+side*W,tint(c,.95),True),vertex(tip,tint(c,1.09),True),vertex(mid-side*W,tint(c,.89),True)]
 upper=vertex(mid+normal*L*.047,tint(c,1.15),True);lower=vertex(mid-normal*L*.023,tint(c,.80),True)
 for i in range(4):j=(i+1)%4;tri(upper,ring[j],ring[i]);tri(lower,ring[i],ring[j])
def curve(a,b,c,t):return a*(1-t)**2+b*(2*t*(1-t))+c*t*t
bark=(.18,.125,.073);young=(.115,.285,.056)
trunk=lambda z:V((.105*sin(z*5.4)*z,.075*sin(z*4.8)*z,z))
tube([trunk(z)for z in [0,.13,.27,.42,.57,.72,.81,.87]],[.125,.102,.077,.056,.037,.021,.010,.0008],bark,10)
# Living, arching canopy branches. Main axes are deliberately asymmetric.
fronds=[];arches=[]
for i in range(9):
 a=0.48+i*2.399963+R.uniform(-.19,.19);rad=radial(a);side=radial(a+pi/2)
 upper=i>=6;reach=R.uniform(.63,.80) if not upper else R.uniform(.36,.54)
 z=R.uniform(.40,.51) if not upper else R.uniform(.58,.70)
 root=trunk(z);elbow=root+rad*reach*.29+Z*R.uniform(.18,.25)
 shoulder=V((0,0,R.uniform(.84,.90) if upper else R.uniform(.73,.85)))+rad*reach*.68+side*R.uniform(-.08,.08)
 tip=rad*reach+side*R.uniform(-.07,.07)+Z*(shoulder.z-R.uniform(.055,.115))
 tube([root,elbow,elbow.lerp(shoulder,.53)+Z*.024,shoulder,tip],[.034 if not upper else .023,.025,.017,.010,.0018],bark,6)
 arches.append((elbow,shoulder,tip,a))
 # Four unequal shoots originate on the same arch, turning into pendulous
 # curtains; the highest central fronds are shorter and growing outward.
 for j in range(4):
  anchor=elbow.lerp(shoulder,.30+.20*j) if j<3 else shoulder.lerp(tip,.76)
  angle=a+(-1 if j%2 else 1)*R.uniform(.32,.76);outward=radial(angle);cross=radial(angle+pi/2)
  mid=anchor+outward*R.uniform(.105,.19)+Z*R.uniform(.015,.09)
  if anchor.z>.85:mid.z=min(mid.z,.96)
  drape=R.uniform(.25,.40) if not upper else R.uniform(.12,.24)
  end=mid+outward*R.uniform(.09,.18)+cross*R.uniform(-.06,.06)-Z*drape
  end.z=max(.30,end.z)
  path=[curve(anchor,mid,end,k/3)for k in range(4)]
  start=len(F);tube(path,[.009,.006,.003,.0012],bark,3);tiny_twigs.append((start,len(F)))
  fronds.append((anchor,mid,end,angle,upper))
# Economical closed pointed lancet: real leaf edges, not thick capsules.
def distant_leaf(root,axis,L,W,c,twist):
    axis=axis.normalized();side=axis.cross(Z)
    if side.length<.12:side=axis.cross(V((1,0,0)))
    side.normalize();side=(side*cos(twist)+axis.cross(side)*sin(twist)).normalized();normal=side.cross(axis).normalized()
    mid=root+axis*L*.42-Z*L*.045;tip=root+axis*L-Z*L*.17
    verts=[root,mid+side*W+normal*L*.046,tip,mid-side*W-normal*L*.021]
    ids=[vertex(q,tint(c,k),True)for q,k in zip(verts,[.77,1.10,.99,.88])]
    a,b,c,d=ids;vol=(V(P[b])-V(P[a])).cross(V(P[c])-V(P[a])).dot(V(P[d])-V(P[a]))
    if vol>0:faces=[(a,c,b),(a,b,d),(a,d,c),(b,c,d)]
    else:faces=[(a,b,c),(a,d,b),(a,c,d),(b,d,c)]
    for face in faces:tri(*face)
for spr,(a,b,c,az,upper) in enumerate(fronds):
    for k in range(10):
        t=.035+k*.099;root=curve(a,b,c,t);delta=(curve(a,b,c,min(t+.034,1.))-curve(a,b,c,max(t-.034,0.))).normalized()
        lr=-1 if k%2 else 1;side=radial(az+lr*R.uniform(.55,1.30));axis=(side*.78+delta*.72-Z*.25).normalized()
        L=R.uniform(.14,.20)*(1.-.25*t);W=L*R.uniform(.18,.24)
        distant_leaf(root,axis,L,W,tint(young,R.uniform(.76,1.32))[:3],R.uniform(-1.20,1.20))
# Dense actual young leaf fans conceal woody junctions and compose the
# broad umbrella. Leaflets root on arches and the main leader.
for a,b,c,az in arches:
    for k in range(6):
        t=.22+k*.14;root=curve(a,b+Z*.06,c,t);side=radial(az+(-1 if k%2 else 1)*R.uniform(.48,1.08))
        axis=(side*.85+radial(az)*.35+Z*R.uniform(-.30,.35)).normalized()
        distant_leaf(root,axis,R.uniform(.18,.23),R.uniform(.036,.047),tint(young,R.uniform(.92,1.28))[:3],R.uniform(-.8,.8))
# Small intersecting sprays at the crown centre keep the upper stem from
# looking dead or bald, still pointed individual willow foliage, not a mass.
for i in range(46):
    az=i*2.399963;ring=i%3;root=trunk(.66+ring*.085)+radial(az)*R.uniform(.07,.27)+Z*R.uniform(.035,.095)
    axis=(radial(az)+Z*R.uniform(-.20,.45)).normalized()
    distant_leaf(root,axis,R.uniform(.16,.23),R.uniform(.032,.042),tint(young,R.uniform(.92,1.19))[:3],.5*sin(az))
farv=len(P);far_original=F.copy()
# At distant projected sizes sub-pixel fine branchlets are hidden by their
# living leaves. Keep the thick real supporting branches and every leafy
# silhouette; omit only the tiny twig surface faces (same vertex pool).
# Radiating main limbs, crown leaves and every actual bound remain shared.
skip={j for a,b in tiny_twigs for j in range(a,b)}
farf=[f for j,f in enumerate(F)if j not in skip]
# Fine willow lanceolate leaves: smaller narrower and softly draped, around
# existing branchlet curtains. Keep all beyond-LOD vertices within far hull.
for spr,(a,b,c,az,upper) in enumerate(fronds):
 for k in range(14):
  t=.055+k*.067;root=curve(a,b,c,t);side=radial(az+(1 if k%2 else -1)*R.uniform(.45,1.47));sweep=(curve(a,b,c,min(t+.03,1.))-curve(a,b,c,max(t-.03,0.))).normalized()
  root+=side*R.uniform(.018,.055)+Z*R.uniform(-.015,.025)
  axis=(side*.76+sweep*.63-Z*.24).normalized();L=R.uniform(.08,.145)*(1.-.26*t);W=L*R.uniform(.125,.20)
  leaf(root,axis,L,W,tint(young,R.uniform(.72,1.34))[:3],R.uniform(-1.14,1.14))
for i in range(78):
    az=i*2.399963;ring=i%4;root=trunk(.64+ring*.075)+radial(az)*R.uniform(.09,.35)+Z*R.uniform(.025,.08)
    leaf(root,(radial(az)+Z*R.uniform(-.34,.39)).normalized(),R.uniform(.10,.16),R.uniform(.019,.029),tint(young,R.uniform(.84,1.25))[:3],R.uniform(-.8,.8))
# Near LOD must never grow over a native path or pop in height. The old native
# willow canopy reached ~.82 of tree.width and ~1.02 of tree.height. Our
# runtime scale is .73 width, so cap this normalized model at radius 1.10.
lo=[min(p[i]for p in P[:farv])for i in range(3)];hi=[max(p[i]for p in P[:farv])for i in range(3)]
scale=min(1.,1.05/max(math.hypot(p[0],p[1])for p in P[:farv]))
height=1.015/hi[2]
for i,p in enumerate(P):
 q=[max(lo[k]+1e-7,min(hi[k]-1e-7,p[k]))if i>=farv else p[k]for k in range(3)];P[i]=(q[0]*scale,q[1]*scale,max(0.,q[2]*height))
# Reject folded/sliver faces after footprint fit before Blender triangulation.
F=[f for f in F if (V(P[f[1]])-V(P[f[0]])).cross(V(P[f[2]])-V(P[f[0]])).length>1e-8]
assert F[:len(far_original)]==far_original and len(P)<9000 and farv<2750 and len(F)<8200 and len(farf)/len(F)<.52,(len(P),farv,len(F),len(farf))
# Native Blender source with exact vertex colors/normals and shared indexed LOD.
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
def mesh_obj(name,vertices,faces,paint):
 m=bpy.data.meshes.new(name);m.from_pydata(vertices,[],faces);m.update();o=bpy.data.objects.new(name,m);bpy.context.collection.objects.link(o)
 for poly in m.polygons:poly.use_smooth=True
 a=m.color_attributes.new(name='Paint',type='FLOAT_COLOR',domain='POINT')
 for i,col in enumerate(paint):a.data[i].color=col
 mat=bpy.data.materials.new(name+' foliage');mat.use_nodes=True;v=mat.node_tree.nodes.new('ShaderNodeVertexColor');v.layer_name='Paint';bsdf=mat.node_tree.nodes.get('Principled BSDF');mat.node_tree.links.new(v.outputs['Color'],bsdf.inputs['Base Color']);bsdf.inputs['Roughness'].default_value=.88;m.materials.append(mat)
 return o
obj=mesh_obj('Riparian willow original',P,F,C);m=obj.data;m.calc_loop_triangles();assert [tuple(t.vertices)for t in m.loop_triangles]==F
verts=[];norm=[];colors=[]
for i,v in enumerate(m.vertices):
 q=v.co;n=v.normal.normalized() if v.normal.length>.001 else Z;verts.append([round(q.x,7),round(q.z,7),round(-q.y,7)]);norm.append([round(n.x,7),round(n.z,7),round(-n.y,7)]);colors.append([round(q,6)for q in C[i]])
asset={'name':'native-weeping-willow','positions':verts,'normals':norm,'colors':colors,'needles':Leaf,'indices':[i for f in F for i in f],'far_vertices':farv,'far_indices':[i for f in farf for i in f]}
assert all(i<farv for i in asset['far_indices']);path=out/'willow.mesh.json';path.write_text(json.dumps(asset,separators=(',',':')));print('source metrics',len(P),len(F),'far',farv,len(farf),hashlib.sha256(path.read_bytes()).hexdigest())
# Real CPU studio preview of exact evaluated native vertex pigment geometry,
# side by side near and shared far geometry from the same authored asset.
obj.scale=(1.46,1.46,4.);obj.location.x=-2.5
far=mesh_obj('Distant shared willow index',P[:farv],farf,C[:farv]);far.scale=obj.scale;far.location.x=2.5
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=20;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4
scene.render.resolution_x=1000;scene.render.resolution_y=620;scene.render.resolution_percentage=100;scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.18,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.68;scene.view_settings.view_transform='AgX'
def look(o,p):o.rotation_euler=(V(p)-o.location).to_track_quat('-Z','Y').to_euler()
for at,power,size in [((2,-6,7),420,5),((-5,1,5),310,5),((6,4,5),260,5)]:
 bpy.ops.object.light_add(type='AREA',location=at);q=bpy.context.object;q.data.energy=power;q.data.shape='DISK';q.data.size=size;look(q,(0,0,2))
bpy.ops.object.camera_add(location=(1,-15,10));cam=bpy.context.object;look(cam,(0,0,2));cam.data.type='ORTHO';cam.data.ortho_scale=10.7;scene.camera=cam;scene.render.filepath=str(out/'willow-near-far.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'native-willow.blend'));bpy.ops.render.render(write_still=True)
