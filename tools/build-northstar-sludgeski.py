"""Original Northstar Sludgeski winter road slush creature; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-tactunnel.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
scene.render.threads_mode='FIXED';scene.render.threads=3
PI=math.pi
specs={'sludgeski':((164,205,222),(90,74,123))}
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
colls={s:bpy.data.collections.new(s+' | original road slush frost beast') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export:
  count=(rows-1)*sides+2
  scale=.77 if count>500 else .82 if count>280 else .90
  rows=max(10,round(rows*scale));sides=max(10,round(sides*scale))
  if name=='elongated articulated upturned ice ski':rows,sides=34,23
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
 part(s,n,j,15,20,sample,level,export)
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
s='sludgeski'
# A living dirty roadside bank and salt-ice brute, not a tractor variant.
# Packed snow crown and shoulder slabs shelter deeper violet slush,
# pointed crystal teeth, ski runners with real upswept tips.
ice=lambda t,a:pigment(.08,.89,.02)
snow=lambda t,a:pigment(.94,.05,.005)
slush=lambda t,a:pigment(.012,.04,.91)
ink=lambda t,a:pigment(.006,.014,.06)
def core(t,a):
 R=math.sin(PI*t)**.45;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t)
 ridge=.08*math.cos(7*a+5*t)
 x=(32+4*clamp(-h))*R*u*(1+ridge);y=39+26*h;z=-10+32*R*v
 vein=clamp(.34+.27*math.cos(8*a+7*t)+.17*math.sin(13*a-4*t))
 return (x,y,z),pigment(.015,.05+.59*vein,.93-.60*vein)
part(s,'hunched packed slush core','body',32,34,core)
def mantle(t,a):
 R=math.sin(PI*t)**.47;u,v=math.cos(a),math.sin(a)
 # Continuous irregular draped mantle: sloping crest and jagged
 # serrated lower fringe of exposed violet road slush.
 lobe=1+.075*math.cos(5*a+2*t)+.045*math.sin(11*a-4*t)
 boundary=.65+.065*math.cos(6*a+.6)+.04*math.sin(11*a-2*t)
 ragged=clamp((t-.42)*3)*clamp((.84-t)*5)
 x=43*R*u*lobe
 tooth=max(0,1-abs((a/(2*PI)*9+.21)%1-.48)/.28)
 y=78-54*t+ragged*(4.8*math.cos(6*a)+2.3*math.sin(11*a)-6.5*tooth)
 z=-11+39*R*v*lobe
 dirty=clamp((t-boundary)*15);iceband=clamp((t-(boundary-.15))*10)
 stain=clamp((.40+.55*math.sin(8*a+11*t))*ragged)*iceband
 streak=clamp((.16-abs(math.sin(3*a+1.4*t)))*9)*clamp((t-.4)*6)*clamp((.9-t)*6)
 stain=max(stain,.72*streak)
 white=.94*(1-iceband)*(1-dirty)*(1-.82*stain)
 cyan=.92*max(iceband,.55*stain)*(1-dirty)*(1-.72*stain)
 purple=.95*max(dirty,stain*.82)
 return(x,y,z),pigment(white,cyan,purple)
part(s,'single draped scalloped road-salt snow mantle','body',54,64,mantle)

def head(t,a):
 R=math.sin(PI*t)**.52;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t)
 x=30*R*u;y=56+19*h;z=13+26*R*v
 shadow=clamp((v-.20)*2.8)*clamp((.55-t)*3);stripe=clamp(.33+.24*math.sin(9*a+6*t))
 return (x,y,z),pigment(.04,.84-.55*shadow-.23*stripe,.12+.52*shadow+.19*stripe)
part(s,'cold chiseled snow creature face','head',30,32,head)
# Crest is sculpted windpacked snow, dark fissures under white surface,
# no repeated spheres. Separate irregular upper mantle and crystal tips.
def cap(t,a):
 R=math.sin(PI*t)**.48;u=math.cos(a);v=math.sin(a)
 lobe=1+.07*math.cos(5*a+2*t)+.045*math.sin(11*a-6*t)
 lower=clamp((t-.45)*3)*clamp((.9-t)*7)
 y=86-32*t+lower*(3.8*math.cos(7*a)+2.1*math.sin(11*a))
 x=32*R*u*lobe;z=13+31*R*v*lobe
 border=.59+.09*math.sin(7*a)+.035*math.cos(11*a)
 frost=clamp((t-border)*8)
 return (x,y,z),pigment(.95*(1-frost),.92*frost*(1-.25*lower),.08*frost*lower)
part(s,'rough compacted snow hood','head',44,48,cap)
# Original jagged ice crystal on temple with white fractured ridge and
# dark slush beneath. Closed crystal surfaces taper to points.
def shard(name,joint,p0,p1,width,depth,paint,rows=20,sides=12):
 p0,p1=Vector(p0),Vector(p1);T=(p1-p0).normalized()
 A=T.cross(Vector((0,0,1))).normalized() if abs(T.z)<.95 else T.cross(Vector((1,0,0))).normalized()
 B=T.cross(A).normalized()
 def sample(t,a):
  R=math.sin(PI*t)**.59*(1-.32*t)
  # five sharply faceted ice ribs, not an artificial spike object.
  facet=1+.17*math.cos(5*a);u=math.cos(a);v=math.sin(a)
  P=p0+(p1-p0)*t+R*facet*(width*u*A+depth*v*B)
  return P,paint(t,a)
 part(s,name,joint,rows,sides,sample)
# Exactly one jagged dark swept horn from the original packed front
# AND rear. A tall asymmetrical frozen-pollution blade with icy edges,
# not two short white horn balls or a multiplied wool crown.
def single_horn(t,a):
 R=math.sin(PI*t)**.53;u,v=math.cos(a),math.sin(a)
 # Deliberately uneven taper of the one source horn.
 serr=max(0,1-abs((t*4.5+.12)%1-.57)/.26)
 width=(10.6-6.8*t)*(1+.26*serr)
 x=-4-10*t+3*math.sin(PI*t)+R*width*u
 y=77+31*t+R*2.3*serr*max(0,u)
 z=-3-14*t+R*(5.7-3.5*t)*v
 edge=clamp((abs(u)-.83)*5.5)
 frost=clamp((.14-abs(u+.53+.18*math.sin(11*t)))*9)
 return(x,y,z),pigment(.76*frost,.79*max(edge,frost)*(1-.76*frost),.70*(1-max(edge,frost)))
part(s,'single swept jagged dark slush horn','crest',44,28,single_horn)
for sign,arm,foot,hind,crest in [(-1,'left','foot_left','hind_left','crest'),(1,'right','foot_right','hind_right','crest_right')]:
 # Long muscular forearm packed in ice, dark slush cuffs and actual
 # crystal claws. Stable tube sweep keeps curved limb surfaces.
 def arm_slush(t,a):
  stain=clamp((.23-abs(math.sin(4*a+7*t)))*5)*clamp((t-.26)*3.8)
  dark=max(stain,.75*clamp((t-.75)*4))
  return pigment(.035,.82*(1-dark),.94*dark+.13*(1-dark))
 tube(s,'slush-root upper arm',arm,[(sign*23,59,1),(sign*31,48,10),(sign*43,35,23),(sign*50,27,30)],[13,15,12,9],arm_slush,rows=26,sides=24)
 def plate(t,a,sign=sign):
  R=math.sin(PI*t)**.52;u=math.cos(a);v=math.sin(a)
  lobe=1+.10*math.cos(5*a+2*t)
  x=sign*(24+28*t)+12*R*u*lobe
  y=74-41*t+13*R*v*lobe+3*R*math.sin(6*a+4*t)
  z=-3+30*t+10*R*u
  border=.64+.12*math.cos(5*a)+.05*math.sin(9*a)
  slush=clamp((t-border)*12)
  icing=clamp((t-(border-.23))*6)
  return(x,y,z),pigment(.94*(1-icing),.91*icing*(1-slush),.95*slush)
 part(s,'sculpted white shoulder ice slab',arm,30,24,plate)
 ell(s,'dirty slush wrist cuff',arm,(sign*50,27,23),(11,9,12),slush)
 for k in (-1,0,1):
  shard('sharp curved icicle claw',arm,(sign*50+k*6,29,30),(sign*50+k*7,15,43-k*k*4),4.2,3.7,ice,rows=18,sides=12)
 # Native slush tooth fangs beside visor, exact source pair and pointed.
 shard('salt-white crystal tooth','head',(sign*10,49,37),(sign*12,32,43),6.0,4.2,lambda t,a:pigment(.92-.23*clamp(-math.cos(a)),.06+.20*clamp(-math.cos(a)),.02),rows=22,sides=14)
 # Distinct sculpted ski feet on actual native foot rig: elongated
 # shallow runner, upturned prow and pale edges. True closed shape.
 def ski(t,a,sign=sign):
  R=min(1,14*min(t,1-t))**.54;u=math.cos(a);v=math.sin(a)
  lift=19*clamp((t-.72)/.28)**2;z=105*t-34
  x=sign*34+13*R*u;y=4+3.8*R*v+lift
  edge=clamp((abs(u)-.63)*3.1)
  return (x,y,z),pigment(.07+.84*edge,.89-.80*edge,.025+.05*clamp(-v))
 part(s,'elongated articulated upturned ice ski',foot,43,28,ski)
 # Dark slush legs contact native feet, with rear joint separate
 # walking/gait ownership as in original branch.
 tube(s,'front slush leg on ski foot',foot,[(sign*20,40,10),(sign*28,25,15),(sign*34,11,19)],[12,10,9],slush,rows=22,sides=18)
 # No additional rear feet: source depicts exactly two grown ski
 # runners and two supporting legs, with dark slush below its mantle.
# Third short central crystal tooth in the original frontal row.
shard('central short salt crystal tooth','head',(0,47,39),(0,33,46),5.2,3.7,snow,rows=21,sides=14)
# Live visor/brows retained in integration. Studio only approximate
# dark inset with exact white almond eyelids and small actual pupils.
ell(s,'preview native dark inset face visor','head',(0,63,39),(20,8.5,4.5),ink,0,False)
for sign in (-1,1):
 ell(s,'preview native white eye','head',(sign*12,63,44),(6.8,3.8,2.8),snow,0,False)
 ell(s,'preview native moving pupil','head',(sign*11,63,46),(2.8,3.3,1.6),ink,0,False)
 ell(s,'preview tiny native glint','head',(sign*11-1,64,47.3),(1.05,1.05,.6),snow,0,False)
 tube(s,'preview white slush brow','head',[(sign*3,67,42),(sign*12,70,40),(sign*22,71,38)],[2.4,3,2],snow,rows=15,sides=12,export=False)
(out/'sludgeski.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'sludgeski.blend'))
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=640;scene.render.resolution_y=640;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.08,.10,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.5
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),245,3.5),('fill',(-3,-1,2),145,3),('rim',(1,3,3),220,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.47))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=1.77
for view,pos in [('front',(2.55,-4.7,2.3)),('back',(-2.6,4.6,2.25))]:
 cam.location=pos;aim(cam,(0,0,.48));scene.render.filepath=str(out/f'sludgeski-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
