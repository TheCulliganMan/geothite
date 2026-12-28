"""Original Burrowbill and Bankwing bank swallow courtship/sculpture; native 4-ink joint skin.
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
specs={'burrowbill':((255,123,65),(32,82,180)), 'bankwing':((255,156,32),(24,74,189))}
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
colls={s:bpy.data.collections.new(s+' | original river bank swallow') for s in specs}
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
 part(s,n,j,16,20,sample,level,export)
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
# Distinct young bank burrow chick and adult excavation swallow.
# Continuous body/head sculpt with blue cap, warm ear/chest patches and
# feather channels patterned in native palette.  No carried structures.
for s in specs:
 adult=s=='bankwing'
 blue=lambda t,a:pigment(.02,.015,.95)
 gold=lambda t,a:pigment(.045,.93,.01)
 ink=lambda t,a:pigment(.015,.015,.06)
 def torso(t,a):
  R=math.sin(PI*t)**.72;u=math.cos(a);v=math.sin(a);z=-36+66*t
  x=23*R*u*(1.10 if adult else .93);y=38+20*R*v+(t-.45)*14
  ventral=clamp((-v+.04)*2.0);bib=clamp((t-.45)*4)
  p=clamp(ventral*(.72+.28*bib))
  if not adult:
   # Original juvenile rusty breast rises visibly up to the throat.
   p=max(p,clamp((t-.43)*5)*clamp((.48-v)*3.7))
  return (x,y,z),pigment(.02+.05*ventral,.02+.93*p,.94-.88*p)
 part(s,'streamlined feathered body','body',29,32,torso)
 def skull(t,a):
  R=math.sin(PI*t)**.72;u=math.cos(a);v=math.sin(a);z=1+38*t
  x=22*R*u;y=59+18*R*v
  # Orange ear bars under blue caps; crisp eye-mask channel.
  ear=clamp((.48-v)*4)*clamp((abs(u)-.22)*3.4)*clamp((t-.18)*5)
  nape=clamp((.15-v)*2)*clamp((t-.42)*6)
  p=max(ear,nape)
  if not adult:
   # Smooth round cap and broad contiguous orange cheek; no erroneous
   # bird-horn silhouettes. Keep pale crown fleck in the original cap.
   # The packed original has a broad continuous orange ocular cheek
   # and throat below a narrow blue cap. Wrap it over the frontal side
   # of the actual skull so it still reads at a battle side camera.
   p=clamp((t-.20)*6)*clamp((.60-v)*5)
   white=.24*clamp((v-.56)*3)*clamp((.8-t)*3)
   return (x,y,z),pigment(white,.96*p,.96*(1-p)*(1-white))
  return (x,y,z),pigment(.025+.025*p,.01+.94*p,.93-.89*p)
 part(s,'rounded blue cap and golden ear patches','head',26,30,skull)
 # Swept back swallow crest: two shaped living feathers, each with a
 # pronounced blue center and subtle warm edges visible from above/rear.
 for sign in (-1,1):
  def crown(t,a,sign=sign):
   R=math.sin(PI*t)**.60;u=math.cos(a);v=math.sin(a)
   x=sign*(5+17*t)+7*R*u;y=66+(19 if adult else 13)*t+4.2*R*v;z=29-37*t
   return (x,y,z),pigment(.03,.15*clamp(abs(u)-.40),.93-.15*clamp(abs(u)-.40))
  if adult:part(s,'swept swallow crown feather','head',23,18,crown)
 # Curved golden jaw feather shields; actual beak remains native rig.
 for sign in (-1,1):
  def cheek(t,a,sign=sign):
   R=math.sin(PI*t)**.6;u=math.cos(a);v=math.sin(a)
   return (sign*(10+19*t)+6*R*u,52+3*t+6*R*v,35-15*t),gold(t,a)
  if adult:part(s,'golden swept cheek tuft','head',18,16,cheek)
 # Forked swallow tail with strong aerial swept curves, distinct wide adult.
 for sign in (-1,1):
  def tail(t,a,sign=sign):
   R=math.sin(PI*t)**.74;u=math.cos(a);v=math.sin(a)
   x=sign*(4+(31 if adult else 23)*t)+(12 if adult else 10)*R*u;y=31+(54 if adult else 39)*t+6*R*v;z=-12-(62 if adult else 47)*t
   interior=clamp((.68-abs(u))*5)*clamp((.95-t)*12)
   if not adult:
    # Blue sickle vanes with one narrow rust-colored internal streak,
    # never broad pink horn-like faces.
    interior=clamp((.28-abs(u))*10)*clamp((.86-t)*10)*clamp((t-.12)*7)
   return (x,y,z),pigment(.02,.91*interior,.94-.88*interior)
  part(s,'forked sickle tail feather','body',31,24,tail)
 for sign,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  if adult:
   # Closed swept wing-root shell arches from shoulder out to elbow.
   # Its concave underside is a real open tunnel clearance. A bright
   # excavator's orange rim cradles dark channel without artificial ribs.
   def root(t,a,sign=sign):
    R=math.sin(PI*t)**.54;u=math.cos(a);v=math.sin(a)
    x=sign*(10+71*t);y=38+35*math.sin(PI*t*.83)+11*R*u;z=2-9*t+15*R*v
    underside=clamp((-u+.13)*4);stripe=clamp((abs(v)-.55)*3)
    p=clamp(underside*.35+stripe*.72)
    return (x,y,z),pigment(.02,.03+.90*p,.94-.85*p)
   part(s,'sculpted excavation wing arch',arm,32,30,root)
   # Secondary tubular undercut feather shield sharpens the arched shape,
   # but attaches at both root and elbow and leaves center open.
   tube(s,'dark recessed leading tunnel rim',arm,[(sign*13,40,7),(sign*30,53,9),(sign*45,66,9),(sign*62,69,8),(sign*79,59,1)],[5,6,6,5,2.0],blue,rows=25,sides=16)
   tube(s,'warm trailing tunnel rim',arm,[(sign*13,39,-5),(sign*31,55,-8),(sign*47,68,-11),(sign*65,67,-13),(sign*82,59,-16)],[4.5,5.5,6,5,1.5],gold,rows=24,sides=16)
  else:
   # Chick has gently folded tear-drop wing and no adult tunnel arch.
   def root(t,a,sign=sign):
    R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
    # Whole folded teardrop wing remains on shoulder; broad orange
    # scalloped band on outer/back-facing surface, dark leading edge.
    x=sign*(13+16*t+9*R*math.cos(a))
    y=47-12*t+13*R*math.sin(a);z=9-29*t
    band=clamp((.27-abs(t-.60))*7)*clamp((math.cos(a)+.28)*2.2)
    return (x,y,z),pigment(.08*clamp(v+.2),.92*band,.95*(1-band))
   part(s,'juvenile folded primary shoulder',arm,23,24,root)
  # Overlapping feathers shaped as swept closed blades. Individually
  # articulated distal rig owners with warm marks, not flat boards.
  for i in range(4):
   if adult:
    sx=54-i*5;sy=78-3*i;ex=105-i*8;ey=53-9*i;ez=-23-i*1.8
   else:
    sx=27-i*2;sy=44-i*4;ex=38-i*2;ey=29-i*4;ez=-32-i*3
   def feather(t,a,sign=sign,sx=sx,sy=sy,ex=ex,ey=ey,ez=ez,i=i):
    R=math.sin(PI*t)**.72;u=math.cos(a);v=math.sin(a)
    x=sign*(sx+(ex-sx)*t)+8*R*u
    y=sy+(ey-sy)*t+5.7*R*v+4*math.sin(PI*t)
    z=0+ez*t+10*R*u-5*math.sin(PI*t)
    p=clamp((.58-abs(u))*5)*clamp((t-.32)*4)*clamp((1-t)*12)
    if not adult:
     # Short folded, overlapping actual vanes following the flank
     # rather than four edge-on parallel spikes.
     x=sign*(sx+(ex-sx)*t+2.9*R*v)
     y=sy+(ey-sy)*t+8.2*R*u
     z=3+ez*t+3.0*R*v
     p=clamp((t-.22)*5)*clamp((.90-t)*10)*clamp((v+.6)*2)
    return (x,y,z),pigment(.03,(.92 if adult else .94)*p,.94-(.87 if adult else .90)*p)
   part(s,'layered sickle-shaped primary vane',tip,27,22,feather)
  # Three small overlapping upper coverts that follow the wing as it lifts.
  for i in range(3):
   x0=sign*(15+i*4);x1=sign*((38 if adult else 28)+i*5);y1=(60 if adult else 35)+i*3
   def covert(t,a,x0=x0,x1=x1,y1=y1,i=i):
    R=math.sin(PI*t)**.70;u=math.cos(a);v=math.sin(a)
    return (x0+(x1-x0)*t+5*R*u,48+i*3+(y1-(48+i*3))*t+4*R*v,4+7*t+5*R*u),blue(t,a)
   part(s,'overlapping glossy covert',arm,17,16,covert)
  # Preview-only exact native foot contacts and excavation digit silhouette.
  tube(s,'preview native leg',foot,[(sign*12,31,2),(sign*12,16,3),(sign*12,6,7)],[6,5,4],blue,rows=16,sides=12,export=False)
  ell(s,'preview native foot pad',foot,(sign*12,6,14),(11,5,10),blue,0,False)
  for k in (-1,0,1):
   tube(s,'preview native digging claw',foot,[(sign*12+k*8,5,17),(sign*12+k*9,4,23),(sign*12+k*10,1,33 if adult else 26)],[4,3,.6],gold,rows=14,sides=12,export=False)
 # Native runtime face ownership retained, preview eyes & bill only.
 for sign in (-1,1):
  ell(s,'preview native eye white','head',(sign*11,60,36),(7,7,5),lambda t,a:pigment(.99,0,0),0,False)
  ell(s,'preview native pupil','head',(sign*11,60,40),(3.8,4.2,2.0),ink,0,False)
  ell(s,'preview native glint','head',(sign*11-1,62,41.4),(1.1,1.1,.65),lambda t,a:pigment(.99,0,0),0,False)
  tube(s,'preview stern native brow','head',[(sign*4,65,37),(sign*11,67,38),(sign*18,68 if adult else 66,35)],[2.2,2.5,1.3],blue,rows=15,sides=12,export=False)
 tube(s,'preview reinforced native beak','head',[(0,53,33),(0,53,43),(0,51,62 if adult else 55)],[8,7,.4],blue,rows=18,sides=14,export=False)
(out/'bank-swallow-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'bank-swallow-family.blend'))
if '--mesh-only' in sys.argv: raise SystemExit(0)
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=2.44 if s=='bankwing' else 1.40
 for view,pos in [('front',(2.5,-4.4,2.45)),('back',(-2.5,4.4,2.45))]:
  cam.location=pos;aim(cam,(0,0,.45));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
