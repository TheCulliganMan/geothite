"""Original Northstar Clickit and Windhopper farm-prairie grasshopper family; native 4-ink joint skin.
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
specs={'clickit':((172,213,82),(57,106,57)), 'windhopper':((246,205,57),(57,98,82))}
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
colls={s:bpy.data.collections.new(s+' | original prairie hopper') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export and species=='windhopper':
  count=(rows-1)*sides+2
  scale=.86 if count>450 else .94 if count>300 else 1.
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
# Grasshopper with folded back wings and bent spring-jump legs evolves into
# the distinctly broad gold wind fan and live thorax generator anatomy.
# Native six-pigment? No: exact native four-ink weights, normal/shiny shared.
for s in specs:
 adult=s=='windhopper'
 shell=lambda t,a:pigment(.013,.94,.02)
 armor=lambda t,a:pigment(.012,.015,.94)
 ink=lambda t,a:pigment(.005,.013,.06)
 cream=lambda t,a:pigment(.96,.025,.01)
 def thorax(t,a):
  R=math.sin(PI*t)**.67;u=math.cos(a);v=math.sin(a);y=36+15*R*v;z=-42+72*t
  x=17*R*u*(1.09 if adult else 1.0)
  # Dark dorsal shield, light lower ecdysial seam.
  seam=clamp((.32-v)*2.0)*clamp((abs(u)-.15)*2.5)
  return (x,y,z),pigment(.012,.04+.87*seam,.93-.86*seam)
 part(s,'streamlined thoracic saddle','body',24,28,thorax)
 def abdomen(t,a):
  R=math.sin(PI*t)**.72;u=math.cos(a);v=math.sin(a)
  narrow=1.22-.53*t;x=16*R*u*narrow
  band=clamp((.36-abs(math.sin(5*PI*t)))*4);edge=clamp((abs(u)-.64)*4)
  p=clamp(max(band,edge)*.97)
  if not adult:
   # Original young hopper has a dark articulated dorsal abdomen with
   # strong chartreuse seams: sharper segmented plates, no pale ball.
   shell=clamp((v+.10)*2.8)
   p=max(p,shell*(1-.78*band))
   x*=1-.035*band
   v*=1-.065*band
  return (x,43-7*t+13*R*v,18-78*t),pigment(.015,.95-.91*p,.02+.92*p)
 part(s,'five-ring tapered abdominal bellows','body',36,28,abdomen)
 def head(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  y=49+21*math.cos(PI*t);x=18*R*u*(.90+.10*math.sin(PI*t))*(1+.09*clamp((.42-t)*4) if adult else 1)
  z=25+19*R*v-(3*clamp((.50-t)*3) if adult else 0)
  face=clamp((v-.10)*3);mask=clamp((abs(u)-.53)*4)*clamp((v+.15)*2)
  stripe=clamp((t-.74)*5)
  p=clamp(mask*.75+stripe*.7)
  if not adult:
   # Original back sprite: distinct diagonal dark green collar plate
   # beneath a lime cap, with no change to this head's silhouette.
   back=clamp((-v-.06)*3.5)
   plate=clamp((.17-abs(t-.37-.12*u))*18)
   p=max(p,back*plate)
  return (x,y,z),pigment(.01,.95-.89*p,.025+.88*p)
 part(s,'rounded hopper head and dark eye-patch collar','head',28,28,head)
 for sign,crest,arm,tip,foot,hind in [(-1,'crest','left','tip_left','foot_left','hind_left'),(1,'crest_right','right','tip_right','foot_right','hind_right')]:
  # Antecedent antenna roots and elegant swept tips on exact native hinges.
  ell(s,'antenna base shell','head',(sign*7,64,24),(6,7,7),shell)
  feeler=armor if adult else lambda t,a:pigment(.03,.04+.88*clamp((t-.73)*12),.91*(1-clamp((t-.73)*12)))
  tube(s,'swept articulated tactile antenna',crest,[(sign*6,51,24),(sign*10,69,23),(sign*12,84,18),(sign*11,90,12),(sign*8,97,2)],[4.2,3.2,2.3,1.8,.4],feeler,rows=24,sides=14)
  def cheek(t,a,sign=sign):
   R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a)
   return (sign*(9+9*t)+4*R*u,59+5*t+5*R*v,41-14*t),shell(t,a)
  part(s,'sharp supraorbital living carapace ridge','head',21,18,cheek)
  # Jointed wing capsule and dark circular generator socket. Concentric
  # rings are a sculpted low-relief part of the chitin, no manufactured prop.
  def socket(t,a,sign=sign):
   R=math.sin(PI*t)**.70;u=math.cos(a);v=math.sin(a);x=sign*(12+14*t)
   ring=clamp((.15-abs(t-.64))*9)
   return (x,41+11*R*u,5+9*R*v),pigment(.025,.92-.88*ring,.03+.86*ring)
  part(s,'wing motor hinge housing','left' if sign<0 else 'right',23,24,socket)
  ell(s,'dark generator spindle hub',arm,(sign*23,41,6),(4.5,5.8,6),armor)
  if adult:
   # Actual fan of four non-planar broad blades starts at exact pivot.
   # Stable cross frame and edge pigment produce a strong living turbine
   # with open slots instead of a decorated flat billboard.
   for i in range(4):
    end=Vector((sign*(29+12*i),96-i*i*4,-17-i*6));base=Vector((sign*16,41,0))
    def fan(t,a,i=i,base=base,end=end,sign=sign):
     R=math.sin(PI*t)**.52;u=math.cos(a);v=math.sin(a)
     center=base+(end-base)*t+Vector((sign*6,2,-2))*math.sin(PI*t)
     tangent=(end-base+Vector((sign*6,2,-2))*PI*math.cos(PI*t)).normalized()
     across=tangent.cross(Vector((0,0,1))).normalized();depth=tangent.cross(across).normalized()
     width=12.3*R*(.86+.18*t)
     p=center+width*u*across+4.2*R*v*depth
     seam=clamp((abs(u)-.73)*6);hub=clamp((.17-abs(u))*8)*clamp((.61-t)*5);rim=clamp((t-.87)*9)
     dark=clamp(max(seam,hub,rim));white=clamp((t-.70)*4)*clamp((.75-abs(u))*3) if i==2 else 0
     return p,pigment(.95*white,.96-.91*dark-.90*white,.02+.92*dark)
    part(s,'raised articulated wind-fan blade',tip,30,25,fan)
  else:
   # Juvenile folded leaf-like elytron runs continuously along abdomen.
   base=Vector((sign*6,42,10));end=Vector((sign*20,31,-58))
   def leaf(t,a,base=base,end=end,sign=sign):
    R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a);center=base+(end-base)*t+Vector((sign*4,7,0))*math.sin(PI*t)
    tangent=(end-base+Vector((sign*4,7,0))*PI*math.cos(PI*t)).normalized()
    across=tangent.cross(Vector((0,1,0))).normalized();depth=tangent.cross(across).normalized()
    # Broad low folded carapace sheets with a physically raised
    # longitudinal spine and sharply defined lime edge, rather than
    # two swollen pale drops. Preserve the shoulder and terminal root.
    u0=math.copysign(abs(u)**.84,u)
    p=center+(11.6*R*u0)*across+(3.5*R*v+1.25*R*max(0,v)*max(0,1-5*abs(u)))*depth
    pale=max(clamp((abs(u)-.67)*8),clamp((.10-abs(u))*10)*clamp((.85-t)*8))
    return p,pigment(.025,.08+.85*pale,.91-.84*pale)
   part(s,'folded leaf-textured dorsal forewing',arm,32,26,leaf)
  # Long planted foreleg, native foot glyphs and genuine tarsal contact.
  tube(s,'articulated folded foreleg',foot,[(sign*6,37,9),(sign*12,24,12),(sign*17,13,19),(sign*22,4,23)],[5.0,4.6,4.3,3.9],armor,rows=22,sides=14)
  def pad(t,a,sign=sign):
   R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a)
   return (sign*22+6*R*u,8*t,24+8*R*v),armor(t,a)
  part(s,'planted forefoot pad',foot,17,18,pad)
  # Distinct mature spring-piston femur, rounded longitudinal metallic
  # bands are living exoskeleton, parent joint identical to native hind.
  def femur(t,a,sign=sign):
   R=math.sin(PI*t)**.64;u=math.cos(a);v=math.sin(a);x=sign*(11+20*t);y=28+23*t;z=-7-21*t
   # robust flattened femoral shield, taper to mechanical hinge knee
   r=(12 if adult else 10)*R
   band=clamp((.13-abs(t-.36))*8)+clamp((.10-abs(t-.68))*8)
   if not adult:
    # The sprite's spring thigh is a broad chitin plate with angled
    # bevels, a crisp black-green outer ring and pale central facet.
    # Joint owner, attachment and endpoint remain unchanged.
    th=math.copysign(abs(u)**.70,u)
    vv=math.copysign(abs(v)**.78,v)
    edge=clamp((abs(v)-.53)*5)
    dark=max(.80*edge,.74*band)
    return (x+4.0*R*th,y+(r+1.8*R)*vv,z+r*.91*th),pigment(.018,.94-.86*dark,.03+.83*dark)
   return (x+4.8*R*u,y+r*v,z+r*.66*u),pigment(.012,.92-.67*band,.05+.63*band)
  part(s,'spring loaded muscular femur',hind,31,24,femur)
  tube(s,'dark articulated femoral piston ridge',hind,[(sign*17,32,-18),(sign*24,43,-25),(sign*33,55,-31)],[4.3,4,3],armor,rows=19,sides=14)
  # Ringed broad knee with real axial spindle geometry rather than spheres
  # on top of one another; compact juvenile, more pronounced adult.
  def knee(t,a,sign=sign):
   R=math.sin(PI*t)**.72;u=math.cos(a);v=math.sin(a)
   r=(8.3 if adult else 7)*R;p=clamp((.12-abs(t-.65))*8)
   if not adult:
    u=math.copysign(abs(u)**.72,u);v=math.copysign(abs(v)**.72,v)
    p=max(p,.70*clamp((abs(u)-.65)*5))
   return (sign*(26+15*t),51+r*u,-28+r*v),pigment(.025,.90-.84*p,.05+.82*p)
  part(s,'concentric spring hinge knee',hind,24,24,knee)
  ell(s,'recessed hinge axle end',hind,(sign*38,52,-30),(3,3,3),armor)
  def shin(t,a,sign=sign):
   R=math.sin(PI*t)**.42;u=math.cos(a);v=math.sin(a)
   sleeve=clamp((.30-abs(t-.32))*5)
   return (sign*(31+6*t)+5.5*R*u,51-47*t,-28-11*t+5.1*R*v),pigment(.012,.06+.9*sleeve,.91-.86*sleeve)
  part(s,'telescoping armored tibia','hind_left' if sign<0 else 'hind_right',28,20,shin)
  for i in range(3):
   tube(s,'curved tibial spring spur',hind,[(sign*34,35-8*i,-32-3*i),(sign*38,38-8*i,-37-3*i),(sign*40,41-8*i,-42-3*i)],[3.2,2.1,.25],armor,rows=14,sides=10)
  def rear_pad(t,a,sign=sign):
   R=math.sin(PI*t)**.68;u=math.cos(a);v=math.sin(a)
   return (sign*37+6*R*u,8*t,-39+9*R*v),armor(t,a)
  part(s,'planted rear foot pad',hind,17,18,rear_pad)
 # Native eyes/jaw/brows restored by live integration; studio stand-ins.
 for sign in (-1,1):
  ell(s,'preview native eye socket','head',(sign*12,50,36),(9,13,7),armor,0,False)
  ell(s,'preview white native eye','head',(sign*12,50,42),(7,9,5.5),cream,0,False)
  ell(s,'preview native pupil','head',(sign*12,50,46),(4,5,2),ink,0,False)
  tube(s,'preview native angular brow','head',[(sign*4,59,40),(sign*11,61,38),(sign*17,64 if adult else 62,34)],[2.5,3,1.8],shell,rows=16,sides=12,export=False)
 ell(s,'preview native upper mandible','head',(0,38,40),(8,4,5),armor,0,False)
 ell(s,'preview live lower mandible','head',(0,35,40),(7,4,5),shell,0,False)
(out/'hopper-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'hopper-family.blend'))
if '--mesh-only' in sys.argv: raise SystemExit(0)
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.11,.13,.16,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.25
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),265,4),('fill',(-3,-1,2),140,3),('rim',(1,3,3),270,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.50))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=1.75 if s=='windhopper' else 1.55
 for view,pos in [('front',(2.3,-4.4,2.2)),('back',(-2.5,4.4,2.2))]:
  cam.location=pos;aim(cam,(0,0,.49));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
