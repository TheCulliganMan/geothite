"""Original Northstar Vanechick and Silohawk prairie guardian raptor; native 4-ink joint skin.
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
specs={'vanechick':((189,156,82),(65,57,74)), 'silohawk':((213,164,74),(49,41,74))}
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
colls={s:bpy.data.collections.new(s+' | original prairie raptor') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export:
  count=(rows-1)*sides+2
  scale=(.84 if count>400 else .92 if count>250 else 1.) if species=='silohawk' else (.92 if count>400 else .96 if count>250 else 1.)
  rows=max(10,round(rows*scale));sides=max(9,round(sides*scale))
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
# Prairie wind-vane sentinel and imposing golden cloaked grain guardian.
# Source near-black/purple ink on flight feathers, rich amber undercoat.
for s in specs:
 adult=s=='silohawk'
 dark=lambda t,a:pigment(.005,.012,.94)
 gold=lambda t,a:pigment(.02,.95,.015)
 ink=lambda t,a:pigment(.005,.005,.045)
 def trunk(t,a):
  R=math.sin(PI*t)**.68;u=math.cos(a);v=math.sin(a)
  # Upright bird, full feathered lower chest. Palette seam on the flanks.
  y=11+61*t;x=24*R*u*(1.04 if adult else .92);z=4+25*R*v+(t-.5)*17
  belly=clamp((v-.15)*3.8);golden=clamp((belly+.15)*1.2)
  stripe=clamp((math.cos(u*17+t*9)-.64)*5)*belly*(.7 if adult else .35)
  return (x,y,z),pigment(.012,.02+.93*golden-.55*stripe,.93-.90*golden+.45*stripe)
 part(s,'rich golden streaked breast and dark mantle','body',35,32,trunk)
 def head(t,a):
  R=math.sin(PI*t)**.70;u=math.cos(a);v=math.sin(a);y=49+39*t
  x=23*R*u;z=14+20*R*v
  crown=clamp((t-.55)*4)
  cheek=clamp((.57-t)*5)*clamp((v-.03)*3)
  p=clamp(cheek*.95+crown*.1)
  return (x,y,z),pigment(.012,.025+.91*p,.93-.87*p)
 part(s,'raptor hood and golden lower jaw feathering','head',28,32,head)
 for sign,crest in [(-1,'crest'),(1,'crest_right')]:
  # Same native tall swept ear/crest hinges, stronger blade-like golden
  # eyebrows and forehead in silhouette. Wide root hides the attachment.
  def crestfeather(t,a,sign=sign):
   R=math.sin(PI*t)**.74;u=math.cos(a);v=math.sin(a)
   return (sign*(3+27*t)+6*R*u,73+21*t+4*R*v,32-37*t),pigment(.012,.89-.55*clamp(abs(u)-.48),.05+.54*clamp(abs(u)-.48))
  part(s,'articulated gold crest slash',crest,25,20,crestfeather)
  def cheek(t,a,sign=sign):
   R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a)
   goldrim=clamp((v+.18)*2.5)
   return (sign*(7+20*t)+7*R*u,63-8*t+6*R*v,28-23*t),pigment(.015,.06+.87*goldrim,.89-.83*goldrim)
  part(s,'angular living cheek ruff','head',22,20,cheek)
 if adult:
  # Five swept husk feathers, true sculpted slotted mane. Golden narrow
  # central ridge echoes grain, but black/purple mantle is dominant.
  for i in range(-2,3):
   def mane(t,a,i=i):
    R=math.sin(PI*t)**.73;u=math.cos(a);v=math.sin(a);ridge=clamp((.38-abs(u))*4)
    return (4*i+8*i*t+8.6*R*u,76+(27-9*abs(i))*t+5*R*v,16-40*t),pigment(.014,.05+.63*ridge,.92-.63*ridge)
   part(s,'swept grain-husk crown plume','head',24,20,mane)
  for i in range(-2,3):
   def chest(t,a,i=i):
    R=math.sin(PI*t)**.7;u=math.cos(a);v=math.sin(a)
    return (6*i+2*i*t+4*R*u,52-32*t,20+4*t+3*R*v),dark(t,a)
   part(s,'raptor black breast guard plume','body',16,14,chest)
 for sign,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
  # Broad rounded scapula under both articulated wing pivots.
  def shoulder(t,a,sign=sign):
   R=math.sin(PI*t)**.66;u=math.cos(a);v=math.sin(a)
   if adult:x=sign*(15+49*t);y=57-10*t+9*math.sin(PI*t)
   else:x=sign*(14+19*t);y=58-26*t
   p=clamp((v-.35)*3)*.45
   return (x+12*R*u,y+11*R*v,2+18*R*u),pigment(.012,.02+.78*p,.93-.72*p)
  part(s,'sculpted raptor wing root mantle',arm,27,24,shoulder)
  # Shingled covert armor gives shape without generic spheres.
  for i in range(3):
   def covert(t,a,i=i,sign=sign):
    R=math.sin(PI*t)**.66;u=math.cos(a);v=math.sin(a)
    reach=(36+10*i if adult else 27+5*i);p=clamp((t-.65)*5)
    return (sign*(16+4*i+(reach-16-4*i)*t)+7*R*u,60+i+(33+(12 if adult else 0)+3*i-60-i)*t+6*R*v,7+t*(7-3*i)+6*R*u),pigment(.015,.025+.92*p,.94-.88*p)
   part(s,'overlapping dark-to-gold wing covert',arm,19,18,covert)
  # Adult cloaked wings spread into broad fans, their tip feathers sweep
  # down and out around the belly. Chick's wing hugs the body.
  for i in range(4):
   reach=(98-i*12 if adult else 38-i*5);end_y=(58-i*14 if adult else 13+i*6);end_z=-8*i
   def flight(t,a,sign=sign,i=i,reach=reach,end_y=end_y,end_z=end_z):
    R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a);root=13+5*i
    center=Vector((sign*(root+(reach-root)*t),64-i*4+(end_y-64+i*4)*t+9*math.sin(PI*t),5+(end_z-5)*t-7*math.sin(PI*t)))
    tangent=Vector((sign*(reach-root),end_y-64+i*4+9*PI*math.cos(PI*t),end_z-5-7*PI*math.cos(PI*t))).normalized()
    across=tangent.cross(Vector((0,1,0))).normalized()
    depth=tangent.cross(across).normalized()
    x,y,z=center+10*R*u*across+5.8*R*v*depth
    band=clamp((.88-abs(t-.76)*9))*clamp((1-abs(u))*.9)
    shaft=clamp((.20-abs(u))*5)*clamp((t-.28)*3)
    p=max(band,shaft)
    return (x,y,z),pigment(.014,.02+.93*p,.94-.89*p)
   # Long full blade on arm; distal naturally overlaps narrower gold vane,
   # whose tip pivot produces layered flight movement.
   part(s,'sweeping curtain primary flight feather',arm,29,22,flight)
   def tipvane(t,a,sign=sign,i=i,reach=reach,end_y=end_y,end_z=end_z):
    R=math.sin(PI*t)**.68;u=math.cos(a);v=math.sin(a)
    root=(13+reach)/2
    return (sign*(root+(reach-root)*t)+5.8*R*u,(64-i*4+end_y)/2+(7 if adult else 3)+(end_y-(64-i*4+end_y)/2-(7 if adult else 3))*t+4*R*v,6-i*4+(end_z-6+i*4)*t+4.5*R*u),gold(t,a)
   part(s,'independent gilt distal quill',tip,20,16,tipvane)
  def tail(t,a,sign=sign):
   R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a);p=max(clamp((.20-abs(u))*5),clamp((.12-abs(t-.67))*7))
   return (sign*(5+16*t)+13*R*u,41+((9 if adult else 15)-41)*t+7*R*v,-4-42*t),pigment(.014,.04+.9*p,.90-.87*p)
  part(s,'low forked vane-bearing tail fan','body',24,22,tail)
 # Actual original asymmetrical compass vane rises from rump, with
 # arrowhead and forked fletching. Modelled in source as original gold
 # living vane appendage, not an external prop.
 tube(s,'bent rump vane stem','body',[(0,30,-10),(12,44,-50),(25,63,-52),(32,76,-52)],[8,5.2,4.2,3.0],gold,rows=23,sides=14)
 tube(s,'horizontal vane shaft','body',[(12,76,-52),(32,76,-52),(57,76,-52)],[3.2,3.2,2.8],gold,rows=17,sides=12)
 for sy in (-1,1):
  tube(s,'forked wind-vane fletching','body',[(21,76,-52),(15,76+sy*5,-52),(10,76+sy*9,-52)],[4,3,1.8],gold,rows=14,sides=12)
 def arrow(t,a):
  R=min(1,math.sin(PI*t)*13)*(1-t)**.82;u=math.cos(a);v=math.sin(a)
  x=50+21*t;return (x,76+11*R*u,-52+3.9*R*v),gold(t,a)
 part(s,'sculpted directional vane arrowhead','body',22,18,arrow)
 ell(s,'round compass vane crown','body',(32,82,-52),(6,6,6),gold)
 # Native live brow, eyes, bill, feet preview only. Native feet supply
 # true canonical ground contact and animation, unchanged.
 for sign in (-1,1):
  ell(s,'preview native eye white','head',(sign*12,69,28),(7,7,5),lambda t,a:pigment(.99,0,0),0,False)
  ell(s,'preview native pupil','head',(sign*12,69,33),(3.5,4.0,2),ink,0,False)
  tube(s,'preview native gold brow','head',[(sign*2,72,31),(sign*11,75,30),(sign*20,79 if adult else 76,28)],[2.5,3.2,2],gold,rows=15,sides=12,export=False)
  tube(s,'preview native grasping leg','foot_left' if sign<0 else 'foot_right',[(sign*13,31,-1),(sign*13,17,3),(sign*13,6,4)],[6,5,4],gold,rows=15,sides=12,export=False)
  for k in (-1,0,1):
   tube(s,'preview native grasping talon','foot_left' if sign<0 else 'foot_right',[(sign*13+k*3,6,4),(sign*13+k*8,4,17),(sign*13+k*10,1,24)],[3.5,3,.5],gold,rows=13,sides=10,export=False)
 tube(s,'preview native heavily hooked gold bill','head',[(0,61,27),(0,61,39),(0,58,46),(0,50,52 if adult else 48)],[8,8,5,.5],gold,rows=20,sides=16,export=False)
(out/'prairie-hawk-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'prairie-hawk-family.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.11,.13,.16,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
# Standard display transform retains the approved RGB555 swatch chroma.
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.25
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),265,4),('fill',(-3,-1,2),140,3),('rim',(1,3,3),270,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.50))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=2.23 if s=='silohawk' else 1.80
 for view,pos in [('front',(2.35,-4.4,2.05)),('back',(-2.5,4.4,2.05))]:
  cam.location=pos;aim(cam,(.03,0,.49));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
