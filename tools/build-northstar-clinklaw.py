"""Original Northstar Clinklaw and Trapnack crayfish sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-clinklaw.py -- OUTPUT [--mesh-only]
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
specs={'clinklaw':((197,156,115),(82,106,123)), 'trapnack':((164,189,180),(74,82,106))}
parts=[]
def xyz(p):x,y,z=p;return (x/100,-z/100,y/100)
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w=0,l=0,d=0):
 a=[max(0,min(1,x)) for x in (w,l,d)];s=max(1,sum(a));return (*[x/s for x in a],1)
def clamp(x):return max(0,min(1,x))
def soften(x):
 x=clamp(x);return x*x*(3-2*x)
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
colls={s:bpy.data.collections.new(s+' | original armored crawler') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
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
 part(s,n,j,14,18,sample,level,export)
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
# Crayfish anatomy: articulated abdomen, hinged claw fingers and swimming fan.
# Juvenile's copper exoskeleton is broad and soft; adult's distinctive trap
# is formed from overlapping armored plates and ribbed cage arches.
for s in specs:
 adult=s=='trapnack'
 shell=lambda t,a:pigment(.04,.77 if not adult else .64,.16 if not adult else .32)
 armor=lambda t,a:pigment(.03,.07,.88)
 edge=lambda t,a:pigment(.22,.70,.07)
 ink=lambda t,a:pigment(.01,.015,.07)
 def core(t,a):
  R=math.sin(PI*t)**.63;u=math.cos(a);v=math.sin(a);z=-53+100*t
  flank=(.92+.08*math.cos(PI*2*t))
  x=36*R*u*flank;y=40+29*R*v
  rim=clamp((abs(v)-.44)*3)*.6
  if not adult:
   # Broad copper mantle with crisp slate underside; the rear band joins
   # original segmented tail, not a dull all-grey generic shell.
   copper=soften((v+.13)*5)
   stripe=soften((.12-abs(t-.27))*10)*.78
   steel=max(1-copper,stripe)
   gleam=.12*soften((v-.78)*6)*(1-steel)
   return (x,y,z),pigment(gleam,.96*(1-steel)*(1-gleam),.93*steel)
  return (x,y,z),pigment(.012,.08+.18*rim,.89-.18*rim)
 part(s,'continuous cephalothorax','body',26,28,core)
 for i in range(5 if adult else 3):
  # Shingled dorsal segments, not balls: narrow overlapping beveled edges
  # extend onto the flanks like the approved rear illustration.
  z=16-i*14;wid=39-i*2;h=29-i
  def plate(t,a,z=z,wid=wid,h=h,i=i):
   R=math.sin(PI*t)**.38;u=math.cos(a);v=math.sin(a)
   rib=.9+.1*math.cos(2*PI*t);zz=z+10*math.cos(PI*t)
   b=clamp((.18-abs(t-.20))*9)+clamp((t-.83)*10)
   if not adult:
    steel=soften((b-.16)*2.1)
    glare=.22*soften((v-.87)*8)*soften((.18-abs(t-.29))*8)*(1-steel)
    return (wid*R*u*rib,40-i*1.7+h*R*v+5*R*max(0,v)**2,zz),pigment(glare,.93*(1-steel)*(1-glare),.96*steel)
   return (wid*R*u*rib,40-i*1.7+h*R*v,zz),pigment(.035*b,.80-.73*b,.17+.70*b)
  part(s,'overlapping abdominal carapace plate','body',15,26,plate)
 # helmet with broad tapered rostrum, separate jaw remains native animated
 def helmet(t,a):
  R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a);z=5+56*t
  flare=1.0-.39*clamp((t-.60)*2.5)
  cheek=clamp((abs(u)-.40)*2)
  ridge=clamp((v-.65)*3)
  return (30*R*u*flare,43+21*R*v,z),pigment(.025+.18*ridge,.72-.60*cheek,.22+.58*cheek)
 part(s,'facial shield and rostrum','head',23,28,helmet)
 for sign,joint,tip,feeler,foot,hind in [(-1,'left','tip_left','crest','foot_left','hind_left'),(1,'right','tip_right','crest_right','foot_right','hind_right')]:
  # Tall lively eyestalks, canonical native gaze sits at [±20,78,47].
  tube(s,'organic jointed eyestalk','head',[(sign*12,49,37),(sign*16,59,38),(sign*19,72,40),(sign*20,78,41)],[6,5.5,4.6,5],shell,rows=17,sides=14)
  if adult:
   ell(s,'eyestalk terminal shield','head',(sign*20,78,41),(11,11,11),shell)
  else:
   # The approved large white eye caps continue into the copper stalk.
   # Actual moving pupil/lid remain assembled by Rust at the same hinge.
   def eye_cap(t,a):
    front=math.sin(a)
    white=soften((front-.10)*5)*soften((.87-t)*5)
    rim=soften((.19-abs(front-.14))*8)*.33
    return pigment(.97*white,.91*(1-white)*(1-rim),rim*(1-white))
   ell(s,'eyestalk terminal shield','head',(sign*20,78,41),(11,11,11),eye_cap)
  tube(s,'segmented curved sensory antenna',feeler,[(sign*7,45,51),(sign*15,58,58),(sign*(33 if adult else 24),66,68),(sign*(51 if adult else 35),66,78)],[3.5,3,2.2,1.2],edge,rows=22,sides=10)
  # Three separate walking limbs on real gait owners, with triangular armored
  # tarsal feet and a visible light cuticle edge.
  for k,(owner,z) in enumerate([(foot,21),(foot,0),(hind,-23)]):
   tube(s,'armored articulated walking leg',owner,[(sign*15,38,z),(sign*30,37,z),(sign*39,27,z),(sign*43,13,z+8),(sign*45,0,z+14)],[8,7,6,4.5,1],lambda t,a:pigment(.025,.25+.47*clamp((t-.45)*2),.70-.45*clamp((t-.45)*2)),rows=22,sides=12)
  tube(s,'claw forearm exoskeletal lever',joint,[(sign*12,48,19),(sign*28,45,28),(sign*39,43,39),(sign*47,42,51)],[12,11,10,8],shell,rows=20,sides=16)
  r=21 if adult else 16
  def palm(t,a):
   R=math.sin(PI*t)**.67;u=math.cos(a);v=math.sin(a);z=36+32*t
   w=r*(.75+.25*math.sin(PI*t));y=43+r*.78*R*v
   if not adult:
    # Vertical shield-like palm, not a little horizontal ball. Keep x/z
    # support extent and the exact original native claw-owner pivot.
    y=43+r*1.19*R*math.copysign(abs(v)**.76,v)
   stripe=clamp((v-.23)*2);bevel=clamp((abs(u)-.55)*3)
   if not adult:
    outer=soften((sign*u+.13)*5)
    steel=1-outer
    ridge=max(.38*soften((.20-abs(sign*u+.10))*7)*soften((v-.30)*3),.57*soften((v-.62)*5)*soften((.19-abs(t-.32))*8))
    return (sign*49+w*R*u,y,z),pigment(ridge,.95*(1-steel)*(1-ridge),.93*steel*(1-ridge))
   return (sign*49+w*R*u,y,z),pigment(.025+.10*bevel,.19+.48*stripe,.76-.47*stripe)
  part(s,'flattened claw palm',tip,24,24,palm)
  for finger in (-1,1):
   # Real curved open pincer forms. Adult has hoop-like interlocking hook
   # and a distinct white serration continuing the trap-shell motif.
   def digit(t,a,sign=sign,finger=finger):
    R=math.sin(PI*t)**.59;u=math.cos(a);v=math.sin(a)
    x=49+finger*7+11*math.sin(PI*t)-((16 if adult else 12)*t)
    y=47+finger*(6+(13 if adult else 10)*math.sin(2.57*t))
    z=53+37*t
    thickness=(r-5)*(1-t)+2
    ridge=clamp((t-.48)*2.2)*.80
    if not adult:
     # Claws have large opposing, tapered metallic blades. Broaden the
     # vertical section into a plate while keeping x/z and hinge invariant.
     y=47+(y-47)*1.10
     yy=y+thickness*1.28*R*math.copysign(abs(v)**.62,v)
     outside=soften((sign*u+.16)*4.8)
     steel=max(1-outside,soften((t-.61)*7)*.85)
     edge=max(.63*soften((.16-abs(sign*u+.12))*8)*soften((v+.02)*2.6)*soften((.91-t)*5),.73*soften((v-.66)*5)*soften((.22-abs(t-.43))*8))
     return (sign*x+thickness*R*u,yy,z),pigment(edge,.93*(1-steel)*(1-edge),.95*steel*(1-edge))
    return (sign*x+thickness*R*u,y+thickness*.76*R*v,z),pigment(.20*ridge,.12+.62*ridge,.82-.61*ridge)
   part(s,'interlocking trap pincer' if adult else 'curved opposing claw finger',tip,25,20,digit)
   if adult:
    for i in range(3):
     y=47+finger*(6+13*math.sin(2.57*(.44+i*.13)))
     x=sign*(51-i*3)
     tube(s,'inward serrated trap tooth',tip,[(x,y,68+i*6),(x-sign*2,y-finger*5,71+i*6),(x-sign*3,y-finger*8,72+i*6)],[3.7,2.8,.5],edge,rows=12,sides=10)
 # Telescoping tail - attached at source brush pivot (0,33,-35).
 for i in range(4):
  sc=27-i*4;z=-30-i*11
  def tplate(t,a,sc=sc,z=z):
   R=math.sin(PI*t)**.48;u=math.cos(a);v=math.sin(a);band=clamp((t-.7)*4)
   return (sc*R*u,35+(sc-4)*R*v,z+9*math.cos(PI*t)),pigment(.025,.73-.58*band,.22+.56*band)
  part(s,'telescoping tail plate','brush',13,20,tplate)
 for k in (-2,-1,0,1,2):
  def fan(t,a,k=k):
   R=math.sin(PI*t)**.60;u=math.cos(a);v=math.sin(a);x=k*17*t
   return (x+10*R*u,32+15*t+4*R*v,-56-31*t),pigment(.025,.31+.38*clamp(v),.62-.34*clamp(v))
  part(s,'fan-shaped swimming uropod','brush',18,16,fan)
 if adult:
  # Three longitudinal chitin rails, arched cross braces form a cage above
  # naturally segmented body. Distinct adult dorsal silhouette with relief
  # and open spaces rather than a solid repeated generic metallic ball.
  for x in (-22,0,22):
   tube(s,'raised longitudinal bait-cage rail','body',[(x,53,30),(x,65,15),(x,72,-8),(x,66,-30),(x*.8,48,-46)],[4,5,5,5,3],armor,rows=24,sides=14)
  for z in (12,-13,-35):
   tube(s,'arched lateral trap cage rib','body',[(-30,49,z),(-22,65,z),(0,72,z),(22,65,z),(30,49,z)],[3.3,3.8,4,3.8,3.3],edge,rows=20,sides=12)
 # Native gazes and mouth previews only; export actual live runtime eye/jaw.
 for sign in (-1,1):
  ell(s,'preview white native eye','head',(sign*20,78,48),(7,7,5),lambda t,a:pigment(.99,0,0),0,False)
  ell(s,'preview black pupil','head',(sign*20,77,52),(3.5,4,2),ink,0,False)
 tube(s,'preview tucked oral seam','head',[(-12,36,58),(0,33,63),(12,36,58)],[2,2,2],ink,rows=15,sides=12,export=False)
(out/'crayfish-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'crayfish-family.blend'),compress=True)
if '--mesh-only' in sys.argv: sys.exit(0)
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=2.12
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 for view,pos in [('front',(2.5,-4.4,2.9)),('back',(-2.5,4.4,2.9))]:
  cam.location=pos;aim(cam,(0,0,.42));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
