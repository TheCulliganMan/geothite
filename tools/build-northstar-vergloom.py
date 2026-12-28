"""Original Northstar Vergloom legendary northwoods cryptid sculpture; native 4-ink joint skin.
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
specs={'vergloom':((123,180,82),(41,82,74))}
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
 p=nodes.get('Principled BSDF');links.new(add.outputs[0],p.inputs['Base Color']);p.inputs['Roughness'].default_value=.86;p.inputs['Specular IOR Level'].default_value=.13
 return mat
mats={s:materials(s) for s in specs}
colls={s:bpy.data.collections.new(s+' | original northwoods moss cryptid') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export:
  count=(rows-1)*sides+2
  scale=.81 if count>360 else .87 if count>220 else 1.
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
s='vergloom'
# Vergas hairy-man spirit: enormous shaggy peat-and-moss cryptid.
# Moss and bark surfaces are sculpted folds, fur locks and irregular
# branch-like bones, not a generic green humanoid or repeated leaves.
bark=lambda t,a:pigment(.010,.012,.92)
moss=lambda t,a:pigment(.012,.87,.095)
shadow=lambda t,a:pigment(.003,.011,.33)
white=lambda t,a:pigment(.99,0,0)
def shag(t,a,phase=0):
 stripe=math.cos(5*a+phase+4*math.sin(2*PI*t))
 grain=math.cos(11*a+phase-3*t)
 green=clamp(.53+.27*stripe+.13*grain)
 depth=.15+.81*(1-green)
 return pigment(.012,.90*green,depth*.89)
# Thick asymmetrical shaggy torso, flattened front and hunched shoulders.
def torso(t,a):
 R=math.sin(PI*t)**.44;u=math.cos(a);v=math.sin(a)
 ridge=(.05*math.cos(12*a+2*math.sin(6*t))+.035*math.sin(7*a-8*t))
 width=(24.5+7*t)*(1+ridge);y=10+62*t
 x=width*R*u*(1+.05*math.sin(a*3+6*t));z=(27+5*t)*R*v*(1+ridge)-3*clamp((t-.40)*2)
 green=clamp(.26+.38*math.cos(13*a+2*math.sin(6*t))+.18*math.cos(5*a-5*t))
 return (x,y,z),pigment(.008,.84*green,.88-.66*green)
part(s,'broad ribbed bark-and-moss physique','body',33,34,torso)
# Hunched prominent upper back and creviced dark face under hood.
def shoulder(t,a):
 R=math.sin(PI*t)**.56;u=math.cos(a);v=math.sin(a)
 return (35*R*u,55+21*math.cos(PI*t),-3+22*R*v),shag(t,a,1.8)
part(s,'hunched broad shoulder mantle','body',24,30,shoulder)
def head(t,a):
 R=math.sin(PI*t)**.57;u=math.cos(a);v=math.sin(a)
 y=50+46*t;x=21*R*u;z=20*R*v
 # Concealed almost black face recessed between naturally dark brow
 # and green wood at nape. Eyes remain live actual native at z20.
 face=clamp((v-.28)*3)*clamp((t-.28)*5)*clamp((.85-t)*9)
 stripe=clamp(.27+.15*math.cos(7*a+10*t))
 return (x,y,z),pigment(.004,.18*stripe*(1-face),.89-.84*face)
part(s,'hollow dark facemask under shag hood','head',28,29,head)
# An original sculpted moss lock is a curved tapered, flattened ribbon
# with irregular section lobes and longitudinal ridges. No razor thin
# strips, every lock is an outward closed volume. Stable tangent frame.
def lock(name,joint,points,width,depth,phase,leafiness=1.0,rows=25,sides=18):
 pts=[Vector(p) for p in points]
 axes=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
 ref=min(axes,key=lambda u:max(abs(u.dot((q-p).normalized())) for p,q in zip(pts,pts[1:])))
 def sample(t,a):
  u=t*(len(pts)-1);i=min(len(pts)-2,int(u));b=u-i
  A=pts[max(0,i-1)];B=pts[i];C=pts[i+1];D=pts[min(len(pts)-1,i+2)]
  Q=(-A+3*B-3*C+D);R=(2*A-5*B+4*C-D);S=(-A+C)
  center=.5*(2*B+S*b+R*b*b+Q*b*b*b)
  tangent=(S+2*R*b+3*Q*b*b).normalized();across=tangent.cross(ref).normalized();normal=tangent.cross(across).normalized()
  r=math.sin(PI*t)**.77*(1-.26*clamp((t-.65)*3))
  lobe=1+.19*math.cos(3*a+phase+6*t)+.12*math.sin(5*a+phase-5*t)
  wav=1+.22*math.sin(t*5*PI+phase)
  p=center+r*lobe*(width*wav*math.cos(a)*across+depth*math.sin(a)*normal)
  # Source F048 shows long matted cryptid hair: broad bright moss strands,
  # narrow near-black lengthwise grooves and an irregular torn edge, not
  # deep green smooth balls or leaf-shaped plates.
  hairy=any(k in name for k in ('veil','cloak','lock','shroud','lichen','beard','moss sleeve','crest feather'))
  if hairy:
   strand=math.cos(5*a+phase+.46*math.sin(6*t+phase))
   channel=(.5+.5*strand)**5
   # Actual grooves carry down the hanging fibers. The shallow outer peaks
   # preserve the authored envelope and soft rooted connection under hood.
   p-=r*channel*(width*.15*math.cos(a)*across+depth*.33*math.sin(a)*normal)
   notch=clamp(1-abs((t*5+phase*.19)%1-.62)/.22)
   p+=r*math.cos(a)*across*(width*.08*notch*math.sin(a*3+phase))
   highlight=clamp(.64+.20*math.cos(2*a+phase)+.12*math.sin(5*t+phase)-.79*channel)
   # Keep the dark blue-green undergrowth and real deep shadow in the
   # channels. The exact original hair catches almost white at a few roots.
   green=clamp(highlight+.12*leafiness)
   white_ink=.20*clamp((green-.78)*5)*clamp((.48-t)*3.5)
   return p,pigment(white_ink,.98*green*(1-white_ink),(.92-.85*green)*(1-.76*channel))
  stripe=math.cos(4*a+phase+3*math.sin(8*t))
  edge=math.cos(9*a+phase-4*t)
  green=clamp(.34+.37*stripe+.16*edge+.15*leafiness)
  return p,pigment(.011,.94*green,.88-.80*green)
 part(s,name,joint,rows,sides,sample)
# Crown and long irregular veil: upper face opens a small gap for eyes.
# The source has a moss branch crest reaching to y112 and narrow beard
# tapering almost all the way to the planted feet at irregular heights.
for sign,crest in [(-1,'crest'),(1,'crest_right')]:
 lock('uneven swept temple veil',crest,[(sign*13,92,2),(sign*20,85,14),(sign*24,65,26),(sign*26,36+sign*12,27)],8,5.5,sign*1.5,1.1)
 lock('long front hanging moss cloak',crest,[(sign*18,88,-2),(sign*25,71,15),(sign*34,49,20),(sign*31,22+sign*6,20)],11,7,sign*2.4,1,27,19)
 lock('ragged flank trailing lock',crest,[(sign*22,85,-6),(sign*29,67,-2),(sign*36,44,4),(sign*31,14+sign*3,12)],10.1,7,sign*4.2,1,28,17)
 lock('deep trailing rear lichen veil',crest,[(sign*11,88,-8),(sign*18,68,-27),(sign*26,39,-33),(sign*18,8+sign*3,-32)],11.8,7.7,sign*3.4,1.1,28,19)
 lock('spread rear moss tress',crest,[(sign*20,87,-4),(sign*28,69,-18),(sign*34,43,-25),(sign*33,18-sign*3,-24)],10,6.4,sign*4.5,.9)
 # Actual branch horn with fork, bark-color core under bright moss cap.
 tube(s,'crooked crown branch',crest,[(sign*7,87,1),(sign*12,98,-4),(sign*17,112,-10)],[7,4.5,.5],lambda t,a:shag(t,a,sign*2),rows=21,sides=16)
 tube(s,'forked branch twig',crest,[(sign*12,98,-4),(sign*21,105,-8),(sign*29,108,-11)],[5,3.2,.5],bark,rows=15,sides=12)
# Middle scalp crest and a distinct continuous set of back locks
# covering the torso, creating the original rear veil, not empty back.
for i in (-2,-1,0,1,2):
 x=8*i
 lock('moss-covered crown crest feather','crest',[(x,71,-9),(x*1.1,89,-13),(i*10,106-i*i*3,0)],8,5.6,.7+i*1.4,1.2,22,16)
for i in (-1,0,1):
 lock('heavy central back moss shroud','body',[(i*9,69,-15),(i*12,53,-31),(i*17,26,-35),(i*16,9+i*2,-26)],10.5,6.3,i*2.8,.9,25,17)
for i in (-2,-1,0,1,2):
 # Below the eyes; beard locks taper in silhouette around recessed face.
 lock('matted beard strand','head',[(i*5,63,14),(i*7,49,22),(i*8,35+i*i*1.5,27),(i*9,16+i*i*4,28)],5.6,3.8,i*1.7,.5,22,16)
# Four grounded root feet and hanging long primitive arms: arms swing
# on native shoulder hinge, digit tips on independent native hand pivot.
for sign,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
 lock('tapering bark leg trunk',foot,[(sign*14,32,0),(sign*20,20,2),(sign*25,5,4)],12.0,9,sign*2,.55,24,18)
 def pad(t,a,sign=sign):
  R=math.sin(PI*t)**.55;u=math.cos(a);v=math.sin(a)
  return (sign*25+14*R*u,12*t,9+16*R*v),pigment(.012,.75-.32*clamp(-v),.21+.30*clamp(-v))
 part(s,'broad rooted planted foot',foot,20,23,pad)
 for k in (-1,0,1):
  lock('creeping foot root digit',foot,[(sign*25+k*7,7,14),(sign*25+k*9,6,23),(sign*25+k*11,3.5,29 if k==0 else 25)],3.7,2.8,sign*k,.6,15,12)
 lock('huge hunched upper arm under moss',arm,[(sign*24,56,1),(sign*32,52,2),(sign*42,42,8),(sign*45,37,10)],14,11,sign*2.2,.48,26,22)
 lock('moss sleeve muscular outer flank',arm,[(sign*25,69,0),(sign*32,56,3),(sign*44,37,7),(sign*46,19,8)],10.2,7.4,sign*4.1,.92,27,17)
 for i in (-1,0,1):
  lock('long arm hanging lichen','left' if sign<0 else 'right',[(sign*25,68,9*i),(sign*37,55,10*i),(sign*47,31,9*i),(sign*(46+i*3),16+i*i*6,10*i)],7.8,5.7,i*2+sign,.9,24,16)
 def hand(t,a,sign=sign):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a);y=17+30*t
  groundline=clamp((t-.20)*3)
  return (sign*47+14*R*u,y,12+13*R*v),shag(t,a,sign*3)
 part(s,'massive bark knuckle palm',tip,22,24,hand)
 for k in (-1,0,1):
  lock('long branch-like clawed finger',tip,[(sign*(47+k*5),33,14),(sign*(48+k*6),23,17),(sign*(50+k*8),8+5*k*k,23)],5.2,3.5,k+sign,.25,18,15)
# Narrow irregular fringe shadows the upper face without blocking native gaze.
lock('uneven forehead moss veil','head',[(-6,91,3),(-9,86,13),(-11,68,22),(-11,39,27)],4.2,2.8,1.3,.72,16,12)
lock('slanted brow canopy moss lock','head',[(4,92,2),(8,87,11),(12,70,21),(15,46,25)],4.0,2.6,2.9,.85,16,12)
# Root-shaped branch spurs interrupt the silhouette of the hanging mantle.
for sign,joint in [(-1,'left'),(1,'right')]:
 tube(s,'rough shoulder twig spur',joint,[(sign*32,62,-6),(sign*43,70,-8),(sign*52,80,-10)],[4,3,.4],lambda t,a:shag(t,a,sign),rows=13,sides=10)
 tube(s,'ragged arm moss-root tip',joint,[(sign*43,40,-8),(sign*51,42,-10),(sign*55,45,-15)],[3.5,2.3,.5],lambda t,a:shag(t,a,sign*2),rows=13,sides=10)
# The actual native eyes and severe eyebrows stay animated with head.
for sign in (-1,1):
 ell(s,'preview shadowed native iris rim','head',(sign*4,74,20),(2.8,3.7,2.2),shadow,0,False)
 ell(s,'preview green native crescent iris','head',(sign*4,73.4,21.6),(2.0,2.4,.8),shadow,0,False)
 ell(s,'preview native pupil','head',(sign*4,74.3,22),(1.6,2.3,.9),shadow,0,False)
 ell(s,'preview tiny native pupil catchlight','head',(sign*4-.7,75.2,22.2),(.94,1.12,.55),white,0,False)
 tube(s,'preview native severe bark brow','head',[(sign*2,78,19),(sign*5,79,18),(sign*9,82,17)],[.8,1.3,.7],bark,rows=14,sides=12,export=False)
(out/'vergloom.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'vergloom.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=680;scene.render.resolution_y=680;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.075,.095,.11,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.62
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.15
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2.2,-3.5,4),310,3.5),('fill',(-3,-1,2),145,3),('rim',(1,3,3),310,2.5)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.55))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=1.58
for view,pos in [('front',(1.9,-4.5,1.85)),('back',(-2.5,4.3,1.9))]:
 cam.location=pos;aim(cam,(0,0,.56));scene.render.filepath=str(out/f'vergloom-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
