"""Original Northstar F? Wrigglet/Pupump sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-wrigglet.py -- OUTPUT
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
specs={'wrigglet':((164,213,65),(65,98,41)), 'pupump':((115,222,172),(74,41,115))}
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
colls={s:bpy.data.collections.new(s+' | original marsh pressure family') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 # Adult-only native budget optimisation; leave juvenile source geometry
 # exactly unchanged. Maintain original continuous sampled sculpt functions.
 if export and species=='pupump':
  count=(rows-1)*sides+2
  scale=.90 if count>600 else .95 if count>400 else 1.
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
# Wrigglet: living, genuinely curved J-shaped aquatic larva. The segmented
# body has a continuous watertight skin with individual muscular folds; no
# disconnected spheres. Pupump: closed pressure reservoir, curled tail,
# sloped purple wing cases and two recessed mint breathing trumpets.
def hollow_siphon(s,n,j,profile,rows=46,sides=32):
 # Closed outer to inner wall and a recessed pole. Axis predominantly Y.
 # (x,y,z,radius,white,light,dark). This is real concave lumen, not a decal.
 def sample(t,a):
  u=t*(len(profile)-1);i=min(len(profile)-2,int(u));f=u-i
  p=profile[i];q=profile[i+1];x,y,z,r,w,l,d=[p[k]*(1-f)+q[k]*f for k in range(7)]
  return (x+r*math.cos(a),y,z+r*math.sin(a)),pigment(w,l,d)
 part(s,n,j,rows,sides,sample,0)
def preview_eyes(s,y,z,spacing,size,pupa):
 for sign in (-1,1):
  ell(s,'preview native sclera','head',(spacing*sign,y,z),(size,size+2,size-2),lambda t,a:pigment(.98,.01,0),0,False)
  ell(s,'preview native pupil','head',(spacing*sign,y,z+size-2),(size*.60,size*.76,size*.34),lambda t,a:pigment(0,.02,.10),0,False)
  ell(s,'preview native glint','head',(spacing*sign-1.2,y+size*.43,z+size-1),(size*.21,size*.21,size*.12),lambda t,a:pigment(.98,0,0),0,False)
  if not pupa:
   tube(s,'preview native raised brow','head',[(sign*(spacing-6),y+7,z-1),(sign*spacing,y+9,z-1),(sign*(spacing+6),y+7,z-2)],[1.0,1.5,1.0],lambda t,a:pigment(.02,.88,.07),rows=14,export=False)
s='wrigglet'
# Authored curved centerline approximates the exact previous five segment
# centers but with flexible saddle constrictions, not self-disconnected bulbs.
pts=[Vector(p)for p in [(0,24,32),(0,23,13),(0,19,-2),(0,25,-18),(0,38,-31),(0,54,-33),(0,60,-29)]]
rads=[8,21,19,17,15,13,5]
def larva(t,a):
 u=t*(len(pts)-1);i=min(len(pts)-2,int(u));b=u-i
 A=pts[max(0,i-1)];B=pts[i];C=pts[i+1];D=pts[min(len(pts)-1,i+2)]
 Q=-A+3*B-3*C+D;R=2*A-5*B+4*C-D;S=-A+C
 center=.5*(2*B+S*b+R*b*b+Q*b*b*b)
 tangent=(S+2*R*b+3*Q*b*b).normalized()
 across=Vector((1,0,0));up=tangent.cross(across).normalized()
 # rounded overlap-like muscular rings with dark cuticle bands
 ring=(.5+.5*math.cos(2*PI*(t*5.2-.1)))
 radial=(rads[i]*(1-b)+rads[i+1]*b)*min(1,math.sin(PI*t)*9)*(.90+.13*ring)
 ca=math.cos(a);sa=math.sin(a)
 pos=center+radial*(ca*across+.88*sa*up)
 band=clamp((.46-ring)*4);ventral=clamp(-sa+.15)
 spot=clamp(1-abs(ca-.55)*6)*clamp(sa)*clamp(1-abs(math.sin(PI*t*5.1))*3)
 shine=clamp(1-abs(ca+.55)*8)*clamp(sa)*.44*ring
 return pos,pigment(shine,.93*(1-band)*(.78+.22*ventral)*(1-spot),.90*band+.75*spot+.10*(1-ventral))
part(s,'continuous five-ring J-shaped larval abdomen','body',70,42,larva,0)
# Distinct dark green cap, light ventral lip and cheek gills.
def head(t,a):
 R=math.sin(PI*t)**.80;u=math.cos(a);v=math.sin(a)
 x=20*R*u;y=14+38*t;z=27+20*R*v
 cheek=clamp((.5-t)*4)*clamp(v+.2)
 return (x,y,z),pigment(.05*cheek,.62*cheek+.13*clamp(v),.94-.63*cheek)
part(s,'rounded larval head capsule','head',26,36,head,0)
# Rear siphon follows source [0,54,-33] → [0,81,-24]. Inner cap lower than
# the flared rim. A dark apical hole reads at any angle.
hollow_siphon(s,'single hollow breathing siphon','body',[
 (0,53,-33,0,0,.12,.87),(0,57,-32,6,0,.15,.8),(0,67,-30,4.2,.01,.22,.74),
 (0,73,-29,4.5,.04,.74,.2),(0,80,-25,7.5,.07,.79,.13),(0,83,-24,7,.10,.67,.19),
 (0,83,-24,4.3,.02,.10,.62),(0,80,-25,3,0,.02,.15),(0,77,-26,0,0,0,.03)],42,32)
# Native jaw is actuated by the original hinge. Real four pieces mirror source.
ell(s,'small dark mouth cavity','jaw',(0,24,42),(7,5,4),lambda t,a:pigment(0,.01,.06),0)
ell(s,'soft oral plate','jaw',(0,20,39),(9,4,6),lambda t,a:pigment(.03,.76,.15),0)
for sign,ear in [(-1,'crest'),(1,'crest_right')]:
 tube(s,'tiny feeding feeler','jaw',[(sign*8,22,37),(sign*10,19,43),(sign*11,15,49)],[3.8,2.4,.75],lambda t,a:pigment(.02,.14,.78),rows=18)
 tube(s,'soft cheek gill','head',[(sign*4,22,44),(sign*10,21,39),(sign*15,19,35)],[3.4,3.8,.9],lambda t,a:pigment(.03,.83,.10),rows=18)
 tube(s,'small sensitive antenna',ear,[(sign*8,44,29),(sign*12,51,34),(sign*17,55,39)],[3,2.2,.8],lambda t,a:pigment(.02,.15,.78),rows=18)
preview_eyes(s,33,42,11,6,False)
s='pupump'
# Reservoir hull is pear-shaped with flattened flanks under live wing-casing,
# actuated body y9..85. Dark violet shell leaves mint chest reservoir exposed.
def pressure(t,a):
 R=math.sin(PI*t)**.70;u=math.cos(a);v=math.sin(a)
 x=26*R*u*(.88+.25*t);y=9+76*t;z=-4+28*R*v-12*(t-.43)
 anterior=clamp((v-.16)*2.8);band=clamp(1-abs(math.sin(PI*(t*3.7+.05)))*5)*clamp((.60-t)*7)
 light=anterior*(.65+.28*(1-band))
 return (x,y,z),pigment(.04*anterior,.87*light,.95*(1-light))
part(s,'single organic pressurized reservoir hull','body',42,48,pressure,0)
def curled_pupa(t,a):
 R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a)
 x=19*R*u*(1.10-.35*t);y=16+14*t+14*R*v;z=9-43*t
 pleat=clamp(1-abs(math.sin(PI*3*t))*3)
 return (x,y,z),pigment(.05*clamp(v),.83*(1-pleat),.91*pleat)
part(s,'curled retention of the wriggler tail','body',36,32,curled_pupa,0)
# Expressive hood-only face, not generic oval. Raised bridge/cheeks keep eyes
# embedded in hood. Front mint collar matches approved pupa portrait.
def pupa_head(t,a):
 R=math.sin(PI*t)**.79;u=math.cos(a);v=math.sin(a)
 x=22*R*u;y=40+44*t;z=15+19*R*v
 mint=clamp((.35-t)*4)*clamp(v+.3)
 return (x,y,z),pigment(.04*mint,.81*mint,.94-.67*mint)
part(s,'submerged face capsule','head',30,36,pupa_head,0)
ell(s,'mint throat marking','head',(0,52,30),(12,4,4),lambda t,a:pigment(.06,.87,.04),0)
ell(s,'dark breathing mouth crease','head',(0,55,31),(8,2,3),lambda t,a:pigment(0,.02,.12),0)
# Segmented chambers integrated towards front and rear; sculpted low-relief
# webs of dark bands make them recognizable as a living pump, not metal tank.
for i in range(3):
 ell(s,'front abdominal reservoir fold '+str(i+1),'body',(0,24+10*i,15),(15+2*i,9,10),lambda t,a:pigment(.03,.82-.15*clamp(-math.sin(a)),.12+.16*clamp(-math.sin(a))),0)
 ell(s,'rear curled reservoir fold '+str(i+1),'body',(0,21+9*i,-19),(15+2*i,6,8),lambda t,a:pigment(.03,.68,.25),0)
for sign,ear,arm in [(-1,'crest','left'),(1,'crest_right','right')]:
 tube(s,'hood seam','head',[(sign*6,70,25),(sign*15,66,20),(sign*23,64,14)],[5.5,4.4,1.6],lambda t,a:pigment(.01,.18,.78),rows=22)
 tube(s,'mint cheek gill','head',[(sign*5,52,28),(sign*15,54,20),(sign*23,57,12)],[4.3,3.8,.9],lambda t,a:pigment(.05,.85,.08),rows=20)
 # Long separate paired live breathing trumpets: actual hollow top and dark
 # throat, original source ear hinges preserved; no wing flapping added.
 hollow_siphon(s,'hollow paired air trumpet',ear,[
 (sign*8,73,2,0,0,.88,.05),(sign*9,77,3,4,0,.89,.05),(sign*12,88,5,5,0,.83,.12),
 (sign*16,97,7,8,.04,.81,.12),(sign*18,102,9,8,.10,.72,.15),
 (sign*18,104,9,6,.15,.68,.15),(sign*18,104,9,3.8,.02,.05,.55),
 (sign*17,101,8,2.8,0,.03,.13),(sign*16,99,8,0,0,0,.04)],44,34)
 # Two overlapping closed wing cases with curved braced margins, not
 # active expanded insect wings. Their original arm joints remain.
 def case(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  x=sign*(7+17*t+13*math.sin(PI*t)+R*10*u)
  y=79-73*t+R*4*u;z=11+R*(11*v)-8*t
  border=clamp((abs(u)-.72)*5);line=clamp(1-abs(u+.24)*8)*clamp((.8-t)*5)*clamp((t-.13)*5)
  return (x,y,z),pigment(.04*line,.73*line+.10*clamp(v),.91-.66*line-.26*border)
 part(s,'closed front wing case',arm,40,38,case,0)
 def rear_case(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  x=sign*(6+6*t+15*R+16*R*u)
  y=81-69*t+R*5*u;z=-5-9*t+R*(10*v-8)
  edge=clamp((abs(u)-.67)*4);mint=clamp((.33-t)*4)*clamp(1-abs(u)*2.8)
  return (x,y,z),pigment(.035*mint,.85*mint,.94-.82*mint-.2*edge)
 part(s,'cupped rear wing case',arm,40,36,rear_case,0)
 tube(s,'white dorsal respiratory seam','body',[(sign*7,77,-19),(sign*11,67,-24),(sign*15,59,-25)],[2.7,3.5,1.4],lambda t,a:pigment(.83,.12,.04),rows=20)
 ell(s,'folded resting pupa base','foot_left',(sign*10,11,5),(10,10,14),lambda t,a:pigment(.015,.12,.87),0)
preview_eyes(s,62,29,11,7,True)
(out/'wrigglet-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'wrigglet-family.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for species in specs:
 for ss,c in colls.items():c.hide_render=ss!=species
 camd.ortho_scale=1.27 if species=='wrigglet' else 1.52
 for view,pos in [('front',(3.1,-4.2,1.85)),('back',(-3.1,4.2,1.85))]:
  cam.location=pos;aim(cam,(0,0,.42 if species=='wrigglet' else .52));scene.render.filepath=str(out/f'{species}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',[(s,sum(p['species']==s for p in parts)) for s in specs])
