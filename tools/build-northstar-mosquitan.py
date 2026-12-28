"""Original Northstar Mosquitan, adult marsh pressure family sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-mosquitan.py -- OUTPUT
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
specs={'mosquitan':((205,222,65),(106,32,82))}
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
colls={s:bpy.data.collections.new(s+' | original marsh-pressure adult') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 # Adaptive topology budget: preserve the sculpt sampling functions and all
 # pigment weights, preserve tiny expressive pieces, lower only excessive
 # curved-surface sampling. Native model hard ceiling is 20k total.
 if export:
  if level:
   rows=round(rows*1.10);sides=round(sides*1.10);level=0
  count=(rows-1)*sides+2
  scale=0.71 if count>1000 else 0.76 if count>550 else 0.90 if count>300 else 1.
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
  if n=='reinforced knee':
   # Chitin knee is a broad angular joint inset, not a round bead.
   x=math.copysign(abs(x)**.60,x);z=math.copysign(abs(z)**.72,z)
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
  pigment_at=paint(t,a)
  if n=='long angular pressure-hunter leg':
   # Angular chitin shank and broad knee plane with true proximal
   # root extended into the front breast. Preserve all native
   # owner identities, distal foot and existing knee/leg anchors.
   U=math.copysign(abs(math.cos(a))**.60,math.cos(a))
   F=math.copysign(abs(math.sin(a))**.67,math.sin(a))
   taper=1-.14*clamp((t-.40)*3)*clamp((.95-t)*5)
   q=C+R*taper*(U*v+F*w)
   if points[0].z>0:
    seat=clamp(1-t/.36)**1.5
    q+=Vector((-math.copysign(1,C.x)*1.5*seat,9*seat,-5*seat))
   stripe=max(0,min(1,(.12-abs(t-.35))*12))
   stripe=max(stripe,.9*max(0,min(1,(.09-abs(t-.75))*14)))
   stripe*=max(0,min(1,(math.cos(a)+.35)*1.7))
   pigment_at=pigment(.02,.90*stripe,.93*(1-stripe))
  if n=='hooked toe':
   # The old neutral minimum was the sagging abdomen, 0.61914,
   # not the six actual hooked toes at 0.88966. Put the existing
   # toe bearing surfaces at that exact previous lower envelope.
   q.y-=.27052*clamp((2.5-q.y)/(2.5-.88966))
  return q,pigment_at
 part(s,n,j,rows,sides,sample,level,export)
# Mosquitan is the large marsh pressure pseudo-legendary. This is NOT a
# Skeeterex cloak/duplicate: four membrane surfaces, tank abdomen with
# four pressure folds, broad hump, exposed lime bladder, elongated
# forward lance and long splayed native tripod legs.
s='mosquitan'
dark=lambda t,a:pigment(.014,.038,.92)
acid=lambda t,a:pigment(.038,.9,.06)
def abdomen(t,a):
 u=math.cos(a);v=math.sin(a);R=math.sin(PI*t)**.57
 pleat=.5+.5*math.cos(2*PI*(4*t+.125*v))
 radial=29*R*(.91+.27*t+.07*pleat)
 x=u*radial;y=47-25*t+radial*v+4*t*(1-t)+6.5*R*max(0,-v)**2.6;z=9-72*t
 # deep alternating violet folds with acid-green swelling at their centers
 # Original bright acid sac has long broad lime plates across
 # dark purple ventral/diagonal seams, rather than equal striped
 # little cylinders. Four real shallow pressure folds remain.
 groove=clamp((.21-pleat)*5)*clamp(-v+.9)
 stripe=clamp((.092-abs(t-.54-.16*abs(u)))*14)*clamp((.72-v)*2.3)
 lower=clamp((-v-.16)*3.3)
 slash1=clamp((.075-abs(abs(u)-(.24+.42*t)))*18)*clamp((t-.25)*5)*clamp((.96-t)*6)
 slash2=clamp((.055-abs(abs(u)-(.57+.23*t)))*22)*clamp((t-.32)*6)*clamp((.94-t)*8)
 dark=max(groove*.56,stripe*.88,lower*.96,.95*slash1,.86*slash2)
 glint=clamp(1-abs(abs(u)-.45)*8)*clamp(v-.08)*clamp(1-abs(t-.64)*9)
 return (x,y,z),pigment(.62*glint*(1-dark),.96*(1-dark),.94*dark)
part(s,'expanded four-pleat reservoir abdomen','body',56,44,abdomen,0)
def chest(t,a):
 R=math.sin(PI*t)**.80;u=math.cos(a);v=math.sin(a)
 # tall hunched broad pump chest, naturally tapering lower breast
 x=R*(23+3*clamp(t-.45))*u;y=25+56*t;z=-1+R*25*v-7*t
 front=clamp((v-.10)*2.9);ridge=clamp(1-abs(abs(u)-.48)*8)*clamp((t-.3)*4)
 return (x,y,z),pigment(.045*front,.80*front*(1-ridge),.91-.60*front*(1-ridge))
part(s,'hunched pressurized thorax','body',38,40,chest,0)
def bladder(t,a):
 R=math.sin(PI*t)**.69;u=math.cos(a);v=math.sin(a)
 return (R*10*u,68+13*t+R*1.8*v,-6+R*17*v),pigment(.12*clamp(v),.90-.12*clamp(v),.08)
part(s,'exposed dorsal living acid bladder','body',26,32,bladder,0)
# Layered violet shoulder folds arc around the lime chest; not cape wings.
for sign in (-1,1):
 def shoulder(t,a,sign=sign):
  R=math.sin(PI*t)**.63;u=math.cos(a);v=math.sin(a)
  return (sign*(11+13*t+R*8*u),70+13*t+R*5*u,2-24*t+R*6*v),pigment(.03,.15*clamp(v),.88)
 part(s,'raised dorsal protective bellows','body',24,24,shoulder,0)
 def breast(t,a,sign=sign):
  R=math.sin(PI*t)**.68;u=math.cos(a);v=math.sin(a)
  return (sign*(12+12*t+R*6*u),64-30*t+R*6*u,9+3*t+R*7*v),pigment(.045*clamp(v),.83-.25*clamp(-v),.14+.18*clamp(-v))
 part(s,'sculpted acid side chest plate','body',26,28,breast,0)
# Distinct sharp dark face, yellow cheek cushions and long lance.
def head(t,a):
 R=math.sin(PI*t)**.81;u=math.cos(a);v=math.sin(a)
 return (17*R*u,46+34*t,23+16*R*v+1.5*math.sin(PI*t)),pigment(.025,.12*clamp(v),.91-.10*clamp(v))
part(s,'armored adult head','head',30,32,head,0)
ell(s,'native jaw cuff','jaw',(0,55,36),(7,6,6),dark,0)
tube(s,'long pressure lance proboscis','jaw',[(0,57,31),(0,54,45),(0,48,64),(0,40,83),(0,32,98)],[5.2,4.2,2.9,1.8,.12],lambda t,a:pigment(.025,.90*clamp((.15-abs((t*5)%1-.5))*12)*clamp((math.cos(a)+.25)*2),.90*(1-clamp((.15-abs((t*5)%1-.5))*12)*clamp((math.cos(a)+.25)*2))),rows=40,sides=20)
for sign,ear in [(-1,'crest'),(1,'crest_right')]:
 # Two original bent annulated feelers, without the incorrect three
 # branching comb prongs and duplicate dorsal antenna bars.
 def annulated(t,a):
  band=clamp((.17-abs((t*7)%1-.5))*9)
  return pigment(.08*band,.92*band,.94*(1-band))
 tube(s,'long bent segmented antenna',ear,[(sign*5,71,21),(sign*10,82,25),(sign*16,91,29),(sign*21,92,34)],[3,2.3,1.9,.45],annulated,rows=36,sides=14)
 tube(s,'short needle palp','jaw',[(sign*4,55,34),(sign*6,51,42),(sign*7,47,48)],[2.8,1.8,.3],dark,rows=18)
 tube(s,'pale adult fang','head',[(sign*7,53,35),(sign*7,49,38),(sign*6,45,41)],[2.7,1.7,.12],lambda t,a:pigment(.94,.04,0),rows=16)
 ell(s,'cheek lime ridge','head',(sign*15,57,28),(5,3,7),acid,0)
 # long transparent-looking wing membranes carry sculpted vein relief and
 # exact 4-ink weights; bright bone edge and violet major veins.
for sign,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
 # The packed front and revised rear art explicitly show a single
 # large wing per side, not a dragonfly's four separate membranes.
 # Both native wing joints share the span-weighted skin, including
 # small root cuffs that close the wing hinge without a second blade.
 root=(sign*7,47,-3);end=(sign*76,83,-42);w=21
 def wing(t,a,root=root,end=end,w=w):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  dx=end[0]-root[0];dy=end[1]-root[1];L=math.hypot(dx,dy)
  x=root[0]+dx*t-R*w*u*dy/L
  y=root[1]+dy*t+R*w*u*dx/L+R*5
  z=root[2]+(end[2]-root[2])*t+R*5*u+R*(1.50*v+1.5*clamp(1-abs(u)*5))
  edge=clamp((abs(u)-.91)*9)
  spine=clamp((.24-abs(u))*8)
  front=clamp((v+.08)*5)
  branch=max(clamp(1-20*abs(t-(.30+.20*abs(u)))),clamp(1-20*abs(t-(.58+.18*abs(u)))))
  vein=max(edge,spine,.82*branch*front)
  return (x,y,z),pigment(.98*(1-vein),0,.95*vein)
 part(s,'broad venated primary flight membrane',arm,42,40,wing,0)
 def root_cuff(t,a,sign=sign):
  R=math.sin(PI*t)**.65;u=math.cos(a);v=math.sin(a)
  return (sign*(7+17*t)+5.0*R*u,47+10*t+6*R*v,-3-9*t+4*R*u),pigment(.04,.05,.90)
 part(s,'articulated compact flight hinge cuff',tip,24,24,root_cuff,0)
 # taller original giant legs, alternating native tripod bindings preserved.
for sign,fore,middle,rear in [(-1,'foot_left','foot_right','hind_left'),(1,'foot_right','foot_left','hind_right')]:
 for i,j in [(-1,rear),(0,middle),(1,fore)]:
  knee=(sign*31,37,i*21);toe=(sign*39,4,i*28)
  tube(s,'long angular pressure-hunter leg',j,[(sign*7,34,i*12),(sign*22,40,i*18),knee,(sign*35,21,i*26),toe],[5,4.8,4.1,3.1,1.8],lambda t,a:pigment(.025,.34*clamp(math.cos(a)),.87),rows=32,sides=18)
  ell(s,'reinforced knee',j,knee,(5,5,5),dark,0)
  tube(s,'hooked toe',j,[(sign*38,7,i*28-1),toe,(sign*39,3,i*28+5),(sign*41,1,i*28+9)],[2.4,2,1.4,.2],dark,rows=16)
# Studio eye/brow stand-ins excluded from evaluated JSON; native articulated
# eyes and brows preserved by exact integration wrapper.
for sign in (-1,1):
 ell(s,'preview native sclera','head',(sign*10,63,34),(7,7.5,5),lambda t,a:pigment(.97,.02,0),0,False)
 ell(s,'preview native pupil','head',(sign*10,63,38.3),(4.1,5.5,1.8),lambda t,a:pigment(0,.01,.10),0,False)
 ell(s,'preview eye glint','head',(sign*10-1.1,66,39.8),(1.2,1.2,.5),lambda t,a:pigment(.97,.01,0),0,False)
 tube(s,'preview native severe brow','head',[(sign*4,66,38),(sign*8,69,38),(sign*15,72,35)],[2.3,3,2],dark,rows=14,export=False)
(out/'mosquitan-guardian.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'mosquitan-guardian.blend'))
if '--mesh-only' in sys.argv: raise SystemExit(0)
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=2.0
for view,pos in [('front',(2.75,-4.3,2.0)),('back',(-2.75,4.3,2.0))]:
 cam.location=pos;aim(cam,(0,-.1,.48));scene.render.filepath=str(out/f'mosquitan-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
