"""Original Northstar Hatchit and Doublehex haunted timber spirits; native 4-ink joint skin.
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
specs={'hatchit':((189,197,197),(90,74,57)), 'doublehex':((139,189,205),(82,57,148))}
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
colls={s:bpy.data.collections.new(s+' | original haunted timber spirit') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export and species=='doublehex':
  count=(rows-1)*sides+2
  scale=.90 if count>550 else .96 if count>300 else 1.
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
# A living fictional haunted timber spirit. Wooden body / crescent head
# silhouette matches original sprite, the mature spirit grows two spectral
# blades and flowing ghost arms. Decorative game creature only.
for s in specs:
 adult=s=='doublehex'
 dark=lambda t,a:pigment(.009,.012,.95)
 light=lambda t,a:pigment(.013,.93,.035)
 white=lambda t,a:pigment(.98,.015,0)
 ink=lambda t,a:pigment(.003,.007,.045)
 # Long S-curved grip/shadow trunk with fine raised wood grain as
 # native pigment and real longitudinal surface corrugation. Mature
 # core has violet enchanted sapwood; no generic human body.
 def trunk(t,a):
  R=math.sin(PI*t)**.46;u=math.cos(a);v=math.sin(a)
  knot=math.cos(6*a+2.4*math.sin(7*t));bark=(1+.10*knot+.045*math.sin(15*a+7*t))
  r=(10.5-3.4*math.sin(PI*t)**2)*bark*R
  x=r*u+3*math.sin(6*t);y=12+85*t;z=r*v
  line=clamp((knot-.68)*3.6);line2=clamp((math.cos(11*a-5*t)-.81)*5)*.4
  p=max(line,line2)
  return (x,y,z),pigment(.01,.04+.68*p,.94-.67*p)
 part(s,'curved living timber grip with wood grain','body',42,38,trunk)
 # Embedded warped sapwood knots have a raised pale surrounding grain
 # with dark center. Rear knot is visible where rootlets branch.
 for x,y,z,r in [(2,34,-6,6),(-2,58,6,5)]:
  def knot(t,a,x=x,y=y,z=z,r=r):
   R=math.sin(PI*t)**.63;u=math.cos(a);v=math.sin(a)
   ring=clamp((.18-abs(t-.48))*7);p=clamp(ring)
   return (x+r*R*u,y+8*math.cos(PI*t),z+2.7*R*v+(z/abs(z))*1.2),pigment(.015,.11+.77*p,.85-.74*p)
  part(s,'warped sapwood ring knot','body',22,24,knot)
 # Compact actual facial socket beneath metal crescents; native
 # independent lid/gaze and little jaw retained in runtime.
 def face(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  shadow=clamp((v-.15)*3);seam=clamp((abs(u)-.65)*4)
  return (13*R*u,70+14*math.cos(PI*t),1+11*R*v),pigment(.01,.05+.35*seam,.90-.33*seam-.30*shadow)
 part(s,'compact haunted grip face socket','head',24,28,face)
 # One or two crescent-shaped living metal head lobes. Genuine thick
 # closed sculpt, scalloped perimeter and bright native highlights
 # wrapping to rear, no texture billboard / real-world specifications.
 for sign in ([-1,1] if adult else [-1]):
  # Root collar socket broad where crescent merges under central head.
  def collar(t,a,sign=sign):
   R=math.sin(PI*t)**.63;u=math.cos(a);v=math.sin(a)
   return (sign*(6+21*t),77+(8+5*t)*R*u,3.6*R*v),pigment(.025,.91,.04)
  part(s,'flattened living crescent head socket','head',22,22,collar)
  def crescent(t,a,sign=sign):
   R=math.sin(PI*t)**.76;u=math.cos(a);v=math.sin(a)
   # Inner concave neck, broad crescent cutting-edge silhouette,
   # angular pointed tips and thickness falls near external edge.
   center=32+6*R-14*math.sin(PI*t)
   x=sign*(center+17*R*u);y=49+56*t
   thin=clamp((.94-u)*2.3)*.73+.26
   z=6.0*R*v*thin
   # Metallic highlights along outer rim and subtle dark face-side flank.
   pale=clamp((u-.42)*2.4);deep=clamp((-.42-u)*2.8)
   streak=clamp((.15-abs(u+.23+.08*math.sin(7*t)))*6)
   return (x,y,z),pigment(.035+.87*pale,.92-.82*pale-.72*deep-.16*streak,.025+.72*deep+.15*streak)
  part(s,'sculpted living crescent metal face','head',40,36,crescent)
  # A bevel-inner dark face marking around the native blade eye retains
  # original static blade eye highlight patch. Geometry slightly raised
  # to silhouette without moving the actual source gaze position.
  def cheek(t,a,sign=sign):
   R=math.sin(PI*t)**.71;u=math.cos(a);v=math.sin(a)
   return (sign*(16+12*t)+5.5*R*u,77+8*math.cos(PI*t),4.3+2.9*R*v),pigment(.012,.11,.85)
  part(s,'shadowed crescent-eye surround','head',21,20,cheek)
  # Blade eyes are part of the original native static head model; actual
  # native integration retains them, studio shaped preview only.
  ell(s,'preview native crescent eye','head',(sign*22,77,6),(5,8,3),dark,0,False)
  ell(s,'preview native crescent eye glint','head',(sign*23,79,9),(2,3,2),white,0,False)
 # Root arms and spectral curtains use stable sweeping frames. Stage1
 # natural twig-like hands, adult additional pale ghostly contour and
 # sine-wave ghost hand tip. Feet remain actual native root gait.
 def wisp(name,joint,points,width,depth,phase,rows=24,sides=18,bright=False):
  pts=[Vector(p) for p in points]
  axes=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
  ref=min(axes,key=lambda q:max(abs(q.dot((b-a).normalized())) for a,b in zip(pts,pts[1:])))
  def sample(t,a):
   f=t*(len(pts)-1);i=min(len(pts)-2,int(f));b=f-i
   A=pts[max(0,i-1)];B=pts[i];C=pts[i+1];D=pts[min(len(pts)-1,i+2)]
   Q=(-A+3*B-3*C+D);R=(2*A-5*B+4*C-D);S=(-A+C)
   center=.5*(2*B+S*b+R*b*b+Q*b*b*b)
   tangent=(S+2*R*b+3*Q*b*b).normalized();across=tangent.cross(ref).normalized();normal=tangent.cross(across).normalized()
   X=math.cos(a);Z=math.sin(a);R=math.sin(PI*t)**.59
   wave=1+.13*math.sin(5*t+phase+3*a)
   p=center+R*wave*(width*X*across+depth*Z*normal)
   band=clamp((.23-abs(X-.06*math.sin(7*t)))*4)
   if bright:paint=pigment(.55*band,.87-.51*band,.07+.08*band)
   else:paint=pigment(.006,.04+.58*band,.94-.58*band)
   return p,paint
  part(s,name,joint,rows,sides,sample)
 for sign,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  # Broad roots plant as a living fork, not rigid sphere feet.
  wisp('descending living root leg',foot,[(sign*2,45,0),(sign*3,32,2),(sign*6,19,2)],6.0,5,sign,rows=22,sides=18)
  wisp('long planted root toe',foot,[(sign*2,25,0),(sign*12,14,3),(sign*22,7,7),(sign*25,4,11)],6.2,4.5,sign,rows=24,sides=18)
  wisp('rear forked root toe',foot,[(sign*12,14,4),(sign*13,8,-3),(sign*15,3,-12)],4.7,3.4,sign*2,rows=20,sides=15)
  wisp('forward forked root toe',foot,[(sign*16,9,5),(sign*21,5,12),(sign*26,2,16)],3.8,2.8,sign*3,rows=18,sides=14)
  # Source ground contact, low rounded underside that grows into root.
  def contact(t,a,sign=sign):
   R=math.sin(PI*t)**.57;u=math.cos(a);v=math.sin(a)
   return (sign*22+5.5*R*u,7*t,8+10*R*v),dark(t,a)
  part(s,'root heel contact pad',foot,17,17,contact)
  # Irregular curved elbow with deep grain. Native hinge arm near grip.
  wisp('curved bough arm from grip',arm,[(sign*4,44,0),(sign*12,53,3),(sign*21,50,7),(sign*26,45,8)],6.8,4.9,sign,rows=26,sides=20)
  wisp('branch hand and trailing finger',tip,[(sign*21,50,7),(sign*27,45,8),(sign*31,40,12),(sign*37,38,15)],4.7,3.4,sign*2,rows=22,sides=16)
  wisp('forked spectral grip finger',tip,[(sign*18,52,6),(sign*24,44,9),(sign*31,33,14)],5.4,4.1,sign*2.5,rows=22,sides=16)
  if adult:
   # Mature ghost arms split into white-blue spectral wisps that float
   # beyond the dark branch hands. Additional shoulder growth connects
   # visibly to trunk, leaves real openings and dark underlay.
   wisp('spectral shoulder mantle from sapwood','body',[(sign*6,36,0),(sign*14,47,-7),(sign*23,55,-17)],5.4,3.5,sign*.7,rows=24,sides=18,bright=True)
   wisp('outer pale ghost ribbon limb',tip,[(sign*23,44,10),(sign*32,48,12),(sign*40,37,12),(sign*38,29,17)],6,3.8,sign*1.3,rows=28,sides=20,bright=True)
   wisp('split ghost hand filament',tip,[(sign*29,38,12),(sign*37,34,17),(sign*42,25,20)],4,2.4,sign*1.4,rows=24,sides=16,bright=True)
   wisp('dark ghost hand backing',tip,[(sign*20,50,7),(sign*28,45,5),(sign*36,36,6),(sign*40,31,2)],4.7,3.2,sign*2,rows=24,sides=18)
 if adult:
  for sign in (-1,1):
   wisp('angular haunted brow shroud','head',[(sign*2,75,8),(sign*6,77,10),(sign*11,80,8)],3.0,2.1,sign*.7,rows=15,sides=12)
 # Native face preview uses actual source white lids/black iris and little jaw.
 for sign in (-1,1):
  ell(s,'preview native white eye lid','head',(sign*6,71,10),(4,6,3),white,0,False)
  ell(s,'preview actual native iris rim','head',(sign*6,71,13),(3.1,4,2.2),ink,0,False)
  ell(s,'preview native iris crescent','head',(sign*6,70.4,14.5),(2.5,2.7,1.1),lambda t,a:pigment(.09,.63,.16),0,False)
  ell(s,'preview native pupil','head',(sign*6,71.2,14.6),(1.8,2.5,1.1),ink,0,False)
  ell(s,'preview actual eye glint','head',(sign*6-.73,72.3,15.3),(.85,.95,.45),white,0,False)
 tube(s,'preview native hinged mouth','head',[(-6,62,10),(0,63,12),(6,64,10)],[1.7,2,1.5],ink,rows=16,sides=12,export=False)
(out/'haunted-timber-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'haunted-timber-family.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=640;scene.render.resolution_y=640;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.08,.10,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.25
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),280,3.5),('fill',(-3,-1,2),140,3),('rim',(1,3,3),255,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.55))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=1.42 if s=='doublehex' else 1.40
 for view,pos in [('front',(1.80,-4.8,1.65)),('back',(-2.0,4.8,1.65))]:
  cam.location=pos;aim(cam,(0,0,.52));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
