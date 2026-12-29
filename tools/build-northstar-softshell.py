"""Original Northstar F? Hissip/Crosspout/Contrakett sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-softshell.py -- OUTPUT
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
specs={'hissip':((255,172,74),(98,57,49)), 'crosspout':((246,123,49),(74,49,65)), 'contrakett':((238,98,57),(65,49,82))}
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
colls={s:bpy.data.collections.new(s+' | original softshell family') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 # Native 20k total rig ceiling: adult-only adaptive sampling. Leave
 # Hissip and Crosspout exactly unchanged. Maintain the shape sampling
 # functions, socket/vent profiles, all pigment weights and joint owners.
 if export and species=='contrakett':
  count=(rows-1)*sides+2
  scale=.83 if count>1000 else .88 if count>500 else .92 if count>300 else 1.
  rows=max(12,round(rows*scale));sides=max(12,round(sides*scale))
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
# Living steam-pressure anatomy, not a manufactured kettle: leathery shells,
# joined flippers, snouted faces and naturally recessed breath/steam vents.
# Native units preserve published body, foot, neck, head, spout and tail limits.
def profile_lathe(species,n,j,points,rows=32,sides=32):
 # Input (x,y,z,radius,w,l,d) along a swept center, including return
 # rings inside the throat ending at a recessed pole. Closed genus-zero,
 # actual hollow-shaped lumen rather than pasted black disc.
 def sample(t,a):
  u=t*(len(points)-1);i=min(len(points)-2,int(u));f=u-i
  p=points[i];q=points[i+1]
  c=[p[k]*(1-f)+q[k]*f for k in range(7)]
  x,y,z,r,w,l,d=c
  if species=='hissip':
   # Original first stage has a broad upturned flattened spout with
   # a faceted lip and real recessed throat, not a low round button.
   u,v=math.cos(a),math.sin(a)
   power=lambda q,e:math.copysign(abs(q)**e,q)
   rise=clamp((z-32)/26)
   y+=10.0*rise*rise
   w*=.6
   return (x+r*(1+.48*rise)*power(u,.65),y+r*(.72+.11*rise)*power(v,.69),z),pigment(w,l*(1-.80*clamp((-v-.28)*2.7)),max(d,.84*clamp((-v-.28)*2.7)))
  if species=='contrakett':
   # The adult original has an elongated flattened pressure snout,
   # not a rounded dog muzzle. Taper the lateral planes into the
   # actual original flared recessed nostril throat at the same z.
   u=math.cos(a);v=math.sin(a)
   power=lambda q,e:math.copysign(abs(q)**e,q)
   width=r*(1.04+.10*clamp((z-76)/24))
   depth=r*(.59+.17*clamp((z-101)/14))
   lip=clamp((-.20-v)*3.5)
   if z<110:
    light=clamp(l*(1-.87*lip))
    shade=max(d,.92*lip)
    w*=1-lip
    return (x+width*power(u,.69),y+depth*power(v,.72),z),pigment(w,light,shade)
   return (x+width*power(u,.80),y+depth*v,z),pigment(w,l,d)
  return (x+r*math.cos(a),y+r*math.sin(a),z),pigment(w,l,d)
 part(species,n,j,rows,sides,sample,0)
def flat_shell(s,center,radii,adult):
 # Soft ridged leather, subtly undulating marginal lip. No segmented metal.
 def sample(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  x=center[0]+radii[0]*R*u
  z=center[2]+radii[2]*R*v*(.60 if s!='contrakett' and v>0 else 1)
  y=center[1]+radii[1]*math.cos(PI*t)
  # continuous angular dorsal ridge and rows of irregular soft-scale highlights
  dorsal=clamp((.55-t)*4)
  nx=u*R;nz=v*R
  pattern=clamp(1-abs(abs(nx)-(.36+.053*math.sin(nz*4.2)))*10)
  margin=clamp(1-abs(t-.53)*13)
  patch=clamp((math.cos(nx*29+nz*15)*math.cos(nz*26-nx*12)-.25)*1.2)*dorsal
  light=clamp((.80 if adult else .68)*pattern*dorsal+.57*margin+.12*patch)
  if s=='hissip':
   # Warm angular crown of chestnut shell, crisp golden edge in the
   # packed rear sprite, not a homogeneous rounded dark oval.
   margin=clamp(1-abs(t-.56-.025*math.cos(5*a))*12)
   crest=clamp(1-abs(abs(nx)-.35)*8)*dorsal
   y+=1.3*crest
   cut=.47+.08*math.cos(2*a+.6)+.055*math.sin(3*a)
   warm=clamp((cut-t)*16)
   light=clamp(.92*warm+.34*margin+.25*crest)
   return (x,y+2*dorsal*pattern,z),pigment(.06*light,.97*light,.95*(1-light))
  if s=='contrakett':
   # Real warm leather carapace with the original orange dorsal shield,
   # asymmetric violet flank patches and irregular growth boundary,
   # rather than a dark generic turtle shell with two pasted orange bars.
   cut=.46+.045*math.cos(3*a+.6)+.028*math.sin(5*a)
   cut-=.17*clamp((-nz-.12)*2.8)*clamp((abs(nx)-.20)*2.0)
   top=clamp((cut-t)*15)
   stripe=clamp(1-abs((nx+ .16*math.sin(4*nz)))/.15)*dorsal
   speck=clamp((math.cos(13*nx+8*nz)*math.cos(10*nz-7*nx)-.65)*3)*dorsal
   light=clamp(.94*top+.3*stripe*(1-top)+.30*margin*(1-top))
   y+=3.25*dorsal*pattern+1.1*speck*top
   return (x,y,z),pigment(.34*speck*top,.99*light,.96*(1-light))
  return (x,y+2.0*dorsal*pattern,z),pigment(.035*light,light,.94*(1-light))
 part(s,'flexible leathery shell','body',36,64,sample,0)
def flipper(s,n,j,root,end,w,h,scar=False):
 def sample(t,a):
  R=math.sin(PI*t)**.62;u=math.cos(a);v=math.sin(a)
  x=root[0]+(end[0]-root[0])*t+R*w*u
  y=root[1]+(end[1]-root[1])*t+R*h*v
  z=root[2]+(end[2]-root[2])*t+R*w*.32*u
  fingers=clamp(1-abs(math.cos(PI*u*2))*6)*clamp((t-.52)*7)
  light=clamp(.9-.54*fingers-.30*clamp(-v))
  if s=='hissip':
   # A planted broad webbed pad with three blunt raised toe lobes.
   # The proximal root seats against the actual leg; the distal
   # margin spreads fore-aft, with the original lowest skin kept.
   seat=clamp((.35-t)/.35);seat=seat*seat*(3-2*seat)
   x-=math.copysign(3.8*seat,root[0]);y+=3.0*seat;z-=1.8*seat
   distal=clamp((t-.38)*3)
   lobe=(.5+.5*math.cos(3*PI*u))**2
   z+=R*distal*(4.7+2.9*lobe)
   if v>0:y-=R*h*v*.35*distal
   shade=clamp(1-abs(math.sin(2.5*PI*u))*6)*distal
   light=.95*(1-.67*shade)*(1-.22*clamp(-v))
   return (x,y,z),pigment(.035*clamp(v)*light,light,.89*(1-light))
  if s=='contrakett':
   # Broad actual flattened web. Distal edge carries three rounded
   # toe lobes, not a detached spherical mitt; original sole stays.
   # Root is seated in the genuine proximal swimming limb. The
   # previous left paddles touched no closed limb vertices at all.
   seating=clamp((.38-t)/.32);seating=seating*seating*(3-2*seating)
   x-=math.copysign(7.8*seating,root[0]);y+=5.8*seating;z-=6.6*seating
   distal=clamp((t-.55)*4.5)
   lobe=(.5+.5*math.cos(3*PI*u))**2
   z+=4.1*R*distal*lobe*clamp((v+.75)/.45)
   if v>0:y-=R*h*v*.28*distal
   dark=clamp((.48-v)*.85)*clamp((t-.06)*2.2)
   crease=clamp(1-5*abs(math.sin(2*PI*u+.4)))*distal
   light=.92*(1-.65*dark)*(1-.52*crease)
   ivory=.24*clamp(v)*distal*lobe
   return (x,y,z),pigment(ivory,.97*light,.94*(1-light))
  return (x,y,z),pigment(.06*clamp(v)*light,light,.88*(1-light))
 part(s,n,j,24,28,sample,0)
def cheek(s,center,radii,front=True):
 if s=='hissip':
  def cheek_plane(t,a):
   r=math.sin(PI*t);u=math.cos(a);v=math.sin(a)
   # The wide frontal cheek rounds into squared lateral planes;
   # keep actual max width and head crown at the original hinges.
   x=center[0]+radii[0]*r*math.copysign(abs(u)**.76,u)
   y=center[1]+radii[1]*math.cos(PI*t)
   z=center[2]+radii[2]*r*math.copysign(abs(v)**.79,v)
   rim=clamp((abs(u)-.42)*3)*clamp((t-.50)*3)
   cheek=clamp((v-.05)*3)*clamp((.76-t)*5)
   return (x,y,z),pigment(.16*cheek,.96*(1-.60*rim),.92*rim)
  return part(s,'flexible facial skin','head',18,24,cheek_plane,0)
 if s=='contrakett':
  def angular_cheek(t,a):
   r=math.sin(PI*t);u=math.cos(a);v=math.sin(a)
   x=center[0]+radii[0]*r*math.copysign(abs(u)**.71,u)
   y=center[1]+radii[1]*math.cos(PI*t)
   z=center[2]+radii[2]*r*v
   # Squared low reptilian face, subtly tapered cheek plane. Dark
   # mouth stripe sits along the true skin, not an extruded toy brow.
   scale=.90+.10*clamp((.65-t)*3)
   x*=scale
   angular=clamp(1-abs(t-.69+.05*v)*13)
   lateral=clamp((abs(u)-.36)*2.0)*clamp((t-.36)*2.7)
   gold=clamp(.94*(1-.84*angular)*(1-.33*lateral))
   shine=clamp((v-.45)*2)*clamp((.41-t)*5)
   return (x,y,z),pigment(.25*shine,.98*gold,.95*(1-gold))
  return part(s,'flexible facial skin','head',18,24,angular_cheek,0)
 return ell(s,'flexible facial skin','head',center,radii,lambda t,a:pigment(.075*clamp(math.sin(a)),.85-.26*clamp(-math.sin(a)),.13+.20*clamp(-math.sin(a))),0)
def preview_eye(s,y,z,spacing,size,adult):
 # preview-only stand-ins: game uses original animated eye tracks.
 for sign in (-1,1):
  ell(s,'preview native sclera','head',(spacing*sign,y,z),(size,size+1,size-1),lambda t,a:pigment(.98,.01,0),0,False)
  ell(s,'preview native pupil','head',(spacing*sign,y,z+size-1.5),(size*.55,size*.76,size*.36),lambda t,a:pigment(0,.02,.10),0,False)
  ell(s,'preview native glint','head',(spacing*sign-1,y+size*.45,z+size+.2),(size*.20,size*.20,size*.10),lambda t,a:pigment(.98,0,0),0,False)
  tube(s,'preview native expressive brow','head',[(sign*(spacing-9),y+(3 if adult else 5),z+size-2),(sign*spacing,y+(7 if adult else 6),z+size-1),(sign*(spacing+9),y+(9 if adult else 7),z+size-5)],[1.7,2.6,1.3],lambda t,a:pigment(0,.04,.87),rows=12,export=False)
for s,adult in [('hissip',False),('crosspout',True)]:
 height=70 if adult else 57;reach=75 if adult else 58
 # Torso/chest follows existing shell, dark cell border under natural plastron.
 ell(s,'warm plastron and pressure chest','body',(0,39,10),(33,31,29),lambda t,a:pigment(.04*clamp(math.sin(a)), .84-.57*clamp(1-abs(t-.72)*22),.13+.47*clamp(1-abs(t-.72)*22)),0)
 flat_shell(s,(0,37,-3),(35 if not adult else 38,32,38 if not adult else 46),adult)
 # Rear raised fleshy keel — not a handle; open indentation and upward arch
 # integrated in matching shell tissue, preserves existing rear native extent.
 lift=24 if adult else 21;rear=44 if adult else 35
 pts=[(0,39+lift*math.cos(PI*i/12),-9-rear*math.sin(PI*i/12)) for i in range(13)]
 tube(s,'raised living dorsal keel','body',pts,[5.6 if adult else 4.9]*13,lambda t,a:pigment(.04,.65-.42*clamp(1-abs(t-.55)*4),.88-.50*(.65-.42*clamp(1-abs(t-.55)*4))),rows=42,sides=20,level=0)
 # broad natural shoulder flaps on middle evolution (source dark/orange back)
 if adult:
  for sign in (-1,1):
   flipper(s,'side shell fold','body',(sign*9,42,-18),(sign*30,36,-38),9,4)
 cheek(s,(0,height,19),(26,25,22))
 # Closed basal pole → flared biological mouth → recessed inner throat:
 # smoothly sampled rounded lip; not a solid painted rod.
 base_y=height-5
 prof=[]
 for t,r,w,l,d in [(0,0,0,.82,.15),(.07,11,0,.88,.1),(.4,8,0,.92,.07),(.70,6,0,.88,.08),(.88,7,.06,.86,.06),(.97,8,.13,.68,.16),(1,7,.24,.71,.05),(1,5,.03,.16,.68),(.96,4,0,.02,.08),(.78,3,0,.01,.02),(.74,0,0,0,.01)]:
  prof.append((0,base_y+6*t*t,29+(reach-29)*t,r,w,l,d))
 profile_lathe(s,'living hollow snorkel snout','head',prof,42,36)
 # Existing arm and leg owners retained, with actual webbed rounded toes.
 for sign,arm,foot in [(-1,'left','foot_left'),(1,'right','foot_right')]:
  if not adult:
   tube(s,'rounded forelimb',arm,[(sign*17,45,11),(sign*29,35,18),(sign*32,27,24),(sign*30,22,28)],[8,10,8,4],lambda t,a:pigment(.03,.94-.45*clamp((t-.54)*3),.72*clamp((t-.54)*3)),rows=28,sides=20)
  else:
   tube(s,'rounded forelimb',arm,[(sign*20,45,11),(sign*28,35,15),(sign*32,27,17),(sign*33,22,18)],[8,10,8,4],lambda t,a:pigment(.04,.8,.14),rows=28,sides=20)
  ell(s,'leg root',foot,(sign*21,16,2),(11,16,13),lambda t,a:pigment(.01,.29,.68),0)
  size=27 if adult else 18
  flipper(s,'opposed broad webbed foot',foot,(sign*20,12,-1),(sign*(29+size*.62),6,28),13,7)
  ell(s,'webbing ridge',foot,(sign*32,12,12),(4,2,max(5,size-9)),lambda t,a:pigment(.03,.15,.78),0)
 if adult:
  # Warm vent steam organ already part of native adult pose; tapered plume
  # retained as authored closed anatomy, no dynamic new actor.
  pts=[(math.sin(i/12*5.7)*3.5,height+6+24*i/12,reach-3) for i in range(13)]
  tube(s,'native curved pale steam curl','head',pts,[2+2.2*i/12 for i in range(13)],lambda t,a:pigment(.86,.13,0),rows=32,sides=14)
  for sign in (-1,1):ell(s,'paired pressure folds','body',(sign*9,39,37),(3,8,3),lambda t,a:pigment(.01,.13,.8),0)
 preview_eye(s,height+7,34,16,7,adult)
 # Native lip/jaw remains in-game. Studio-only thin lip analogue.
 tube(s,'preview native smile' if not adult else 'preview native focused mouth','head',[(-13,height-12+(-4 if adult else 3),37),(0,height-12,42),(13,height-12+(-4 if adult else 3),37)],[1.6,1.8,1.6],lambda t,a:pigment(0,.12,.82),rows=18,export=False)
# Contrakett's lower, broader and more natural turtle form: flattened
# leathery softshell, four paddling limbs, dark ridge, natural paired vents.
s='contrakett'
ell(s,'flat softshell plastron','body',(0,32,-4),(55,19,62),lambda t,a:pigment(.035,.33+.28*clamp(-math.sin(a)),.62-.25*clamp(-math.sin(a))),0)
flat_shell(s,(0,42,-4),(57,17,67),True)
# Marginal rim continuous tapered contour with orange edge band.
def rim(t,a):
 R=math.sin(PI*t)**.37;u=math.cos(a);v=math.sin(a)
 return (57.5*R*u,40+8*math.cos(PI*t)-2.5*R*math.cos(a*2),-3+67*R*v),pigment(.05,.76*clamp(1-abs(t-.48)*5),.85-.65*clamp(1-abs(t-.48)*5))
part(s,'flexible rolling marginal rim','body',26,64,rim,0)
for sign in (-1,1):
 # Paired sculpted shell-edge vents: rounded orange raised tissue with
 # recessed dark cavity, longitudinal organic fold, not metallic machinery.
 # Profile along x-axis: cap, raised outer tissue, curved inward recess.
 def vent(t,a,sign=sign):
  prof=[(41,0,0.8),(44,13,.75),(49,12,.82),(54,10,.73),(57,9,.58),(57,5,.18),(54,4,.05),(50,0,0)]
  u=t*(len(prof)-1);i=min(len(prof)-2,int(u));f=u-i
  x,r,l=[prof[i][k]*(1-f)+prof[i+1][k]*f for k in range(3)]
  # The orange pressure tissue blends into the carapace instead of
  # a separate raised boiler button. The true recessed lumen remains.
  light=.94*l
  return (sign*x,47+math.cos(a)*r*.62,-9+math.sin(a)*r*2.15),pigment(.025*light,light,.96*(1-light))
 part(s,'recessed shell-edge living vent','body',28,36,vent,0)
 # Three natural dark pores along the folded vent; recessed visual in actual mesh.
 for zz in [-14,-5,4]:
  ell(s,'dark pore fold','body',(sign*55,48+(zz+5)/5,zz),(2,3.6,2),lambda t,a:pigment(0,.04,.20),0)
 tube(s,'soft dorsal rib','body',[(sign*11,55,37),(sign*17,58,12),(sign*20,56,-18),(sign*23,55,-40)],[4.0,5.5,5,2],lambda t,a:pigment(.035,.77,.15),rows=26,sides=16)
 for j,z in [('foot_left' if sign<0 else 'foot_right',25),('hind_left' if sign<0 else 'hind_right',-31)]:
  tube(s,'muscular paddling limb',j,[(sign*24,32,z),(sign*38,26,z),(sign*48,20,z),(sign*51,15,z+5)],[14,14,13,10],lambda t,a:pigment(.04,.51,.43),rows=22,sides=20)
  flipper(s,'broad three-web paddle',j,(sign*49,15,z+7),(sign*45,6,z+38),15,7)
 # side highlights on flexible skin are sculpted, not hard boiler plates.
tube(s,'flexible tail','brush',[(0,33,-45),(0,30,-62),(0,25,-81)],[10,7,1.7],lambda t,a:pigment(.04,.85,.1),rows=30,sides=18)
tube(s,'low extended neck','body',[(0,32,24),(0,31,50),(0,31,69)],[19,18,15],lambda t,a:pigment(.05,.82,.12),rows=26,sides=24)
tube(s,'mobile head neck','head',[(0,32,43),(0,34,60),(0,34,70)],[17,16,14],lambda t,a:pigment(.06,.88,.1),rows=24,sides=24)
cheek(s,(0,35,68),(23,16,21))
profile_lathe(s,'long flexible snorkel','head',[(0,35,73,0,0,.86,.12),(0,36,76,11,.04,.9,.06),(0,37,88,9,.04,.89,.06),(0,39,103,6,.09,.79,.08),(0,40,112,7,.12,.8,.05),(0,40,115,5,.12,.76,.09),(0,40,115,3,.02,.09,.69),(0,40,111,2,0,.01,.08),(0,40,109,0,0,0,.02)],32,32)
for sign in (-1,1):
 ell(s,'cheek orbital cushion','head',(sign*15,43,76),(10,6,7.4),lambda t,a:pigment(.025,.50+.38*clamp(math.sin(a)),.46-.32*clamp(math.sin(a))),0)
 ell(s,'snorkel nostril','head',(sign*3,40.6,115),(2,1.55,2),lambda t,a:pigment(0,.02,.12),0)
preview_eye(s,43,82,15,7,True)
tube(s,'preview native jaw','head',[(-15,30,86),(0,28,91),(15,30,86)],[2,2,2],lambda t,a:pigment(0,.12,.82),rows=18,export=False)
(out/'softshell-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'softshell-family.blend'))
if '--mesh-only' in sys.argv:raise SystemExit(0)
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),350,4),('fill',(-3,-1,2),190,3),('rim',(1,3,3),410,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.45))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for species in ('contrakett',):
 for ss,c in colls.items():c.hide_render=ss!=species
 cap=species=='contrakett';camd.ortho_scale=2.18 if cap else 1.48
 for view,pos in [('front',(2.35,-4.3,2.15)),('back',(-2.35,4.3,2.15))]:
  cam.location=pos;aim(cam,(0,-.13 if cap else 0,.35 if cap else .48));scene.render.filepath=str(out/f'{species}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',[(s,sum(p['species']==s for p in parts)) for s in specs])
