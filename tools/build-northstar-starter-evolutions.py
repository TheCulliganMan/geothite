"""Original Northstar first-partner sculptures, native Blender kit.
Blender 4.5:
 blender -b --threads 2 --python tools/build-northstar-starter-evolutions.py -- OUTPUT

Approved art: F001 starter-orchid-r8, F004 starter-beaver-r8, F125
starter-lynx-r8. The evaluated closed meshes carry original native joint
names and pigment weights, not a duplicate fixed-color material bank.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original evolved first partners');scene.collection.children.link(coll)
parts=[]
def xyz(p): x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w,l,d):
 w=max(0,w);l=max(0,l);d=max(0,d);s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def mesh_part(species,name,joint,rows,sides,sampler,level=1):
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attr.data[i].color=c
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);coll.objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species
 mod=ob.modifiers.new('Sculpt surface','SUBSURF');mod.levels=level;mod.render_levels=level
 bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get()
 ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],
   pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],
   indices=[i for tri in m.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
 # Conserve coverage separately from actual palette; studio material color
 # is for editing only, runtime recolors all vertex pigments.
 mats={'pouchid':(.18,.58,.14,1),'birchit':(.82,.55,.20,1),'kindlit':(.89,.28,.045,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats.get(species,(.35,.45,.60,1));me.materials.append(mat)
 if species=='borealynx':
  # The editable studio model uses exactly the live r8 four-ink
  # bank, not the generic blue placeholder used before this art pass.
  # It remains a view of the same pigment attributes exported above.
  def lin(x):
   v=x/255
   return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
  anchors=((255,255,255),(247,123,49),(140,214,231))
  mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links
  attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights'
  sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
  pieces=[]
  for k,a in enumerate(anchors):
   n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE'
   n.inputs[0].default_value=tuple(lin(x) for x in a);links.new(sep.outputs[k],n.inputs['Scale'])
   pieces.append(n.outputs['Vector'])
  first=nodes.new('ShaderNodeVectorMath');first.operation='ADD';links.new(pieces[0],first.inputs[0]);links.new(pieces[1],first.inputs[1])
  total=nodes.new('ShaderNodeVectorMath');total.operation='ADD';links.new(first.outputs['Vector'],total.inputs[0]);links.new(pieces[2],total.inputs[1])
  bsdf=nodes.get('Principled BSDF');links.new(total.outputs['Vector'],bsdf.inputs['Base Color']);bsdf.inputs['Roughness'].default_value=.63


# SLIPPERINA / lavender dancing orchid. The hood is not a helmet:
# soft asymmetric flower tissue curls around the face, with a physically
# folded edge, fluting, and purple-to-white pigment coverage.
def orchid_hood(t,a):
 u=math.cos(a);f=math.sin(a);arch=max(0,math.sin(PI*t));r=arch**.64
 x=-29+61*t+3*r*u
 # The original lavender orchid curls back from its expressive face.
 # Raise only the frontal lower lip and thin the actual hood tissue
 # so it reads as an orchid petal, not an oversized opaque helmet.
 lift=8.5*r*max(0,f)*max(0,u)
 y=81-18*t+16*arch+r*(-15*u-3*f*f)+lift
 z=4+7*t+r*(12.5*f+5*u+2*math.cos(7*u+t)+1.3*max(0,f)*max(0,1-4*abs(u)))
 stripe=max(0,1-4.7*abs(u+.24));vein=(.5+.5*math.cos(10*u-4*t))**3
 crown_glint=max(0,min(1,(.18-abs(t-.54))*12))*max(0,min(1,(.19-abs(u+.74))*12))
 white=max(.58*stripe+.045*vein,.88*crown_glint)
 return(x,y,z),pigment(white,.96-white,0)
mesh_part('slipperina','hood','crest',28,28,orchid_hood,1)
def fold(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.68
 return(16-27*t+r*17*u,63+36*t+7*r*u,-9+10*t+r*(7*f-7+5*abs(u))),pigment(.27*max(0,1-4*abs(u)),.83,0)
mesh_part('slipperina','hood-fold','crest',20,24,fold,0)
for side,joint in [(-1,'tip_left'),(1,'tip_right')]:
 def petal(t,a):
  u=math.cos(a);f=math.sin(a);arch=max(0,math.sin(PI*t));r=arch**.64*(.68+.74*t)
  y=58-4*side
  # Lighter and finer lateral petals with a physical raised central
  # fold and thin tapered tips. Keep the exact motion wrist and lateral
  # dimensions, only the local petal thickness and visible veins change.
  rib=max(0,1-4.1*abs(u))
  p=(side*(15+27*t+6*arch)-10*r*u,y+2-(36-3*side)*t-side*7*r*u,
     6+7*t*t+r*(3.2*f+5*u*u-1.4*math.cos(7*u)+1.2*rib*max(0,f)))
  branch=max(max(0,1-13*abs(t-c-.22*abs(u))) for c in (.30,.50,.70))*max(0,1-abs(u)**3)
  stripe=.77*rib+.22*branch*(1-rib)
  return p,pigment(.98-stripe,stripe,0)
 mesh_part('slipperina','petal',joint,22,24,petal,1)

# CYPRIELLE / three large dramatic crown lobes, deep pink recurved orchid
# skirt, two folded rear lobes. Individual petals remain articulated,
# not one rigid umbrella; stems and dancing curls stay native.
def ribs(t,u):
 center=max(0,1-4.0*abs(u));inner=max(0,1-5.4*abs(abs(u)-t*.8))
 outer=max(0,1-6.0*abs(abs(u)-t*1.3))
 return max(center,.90*inner,.69*outer)*(1-t**4)
def standard(t,a):
 u=math.cos(a);f=math.sin(a);arch=max(0,math.sin(PI*t));r=arch**.61*(1.3-.57*t)
 rise=math.sin(1.63*t);lateral=math.cos(1.63*t)
 p=(3+15*arch-36*t*t+17*r*u*lateral,75+30*t+14*arch-7*t**9+17*r*u*rise,
    -2+11*t*t+r*(4.9*f+6*u*u-1.2*math.cos(8*u)+1.15*max(0,f)*max(0,1-5*abs(u))))
 stripe=ribs(t,u)
 return p,pigment(.99-.94*stripe,.94*stripe,0)
mesh_part('cyprielle','standard','crest',28,28,standard,1)
for side,joint in [(-1,'crest'),(1,'crest_right')]:
 def crown_side(t,a):
  u=math.cos(a);f=math.sin(a);arch=max(0,math.sin(PI*t));r=arch**.70*(.8+.52*t)
  p=(side*(4+38*t+4*arch)-4*u*r,79-15*t+8*arch-side*13*u*r,
     -2+8*t*t+r*(3.4*f+6*u*u-1.15*math.cos(10*u)+.95*max(0,f)*max(0,1-5*abs(u))))
  stripe=ribs(t,u)
  return p,pigment(.99-.92*stripe,.92*stripe,0)
 mesh_part('cyprielle','petal',joint,22,24,crown_side,0)
 def lower(t,a):
  u=math.cos(a);f=math.sin(a);arch=max(0,math.sin(PI*t));r=arch**.57*(.52+1.02*t)
  p=(side*(1+45*t)-8.8*u*r,49-(26+4*side)*t-3*arch-side*13*u*r,
    -3+9*t*t+r*(4.8*f+4*u*u-1.1*math.cos(8*u+.65*t)+1.05*max(0,f)*max(0,1-4.5*abs(u))))
  vein=max(0,1-3.2*abs(side*u+.30));fold=(.5+.5*math.cos(8*u+t))**3
  return p,pigment(.57*vein+.12*fold,.96-.57*vein-.12*fold,0)
 mesh_part('cyprielle','lip','body',24,24,lower,1)
 def rear(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.61*(.68+.68*t)
  p=(side*(2+14*t)-12*r*u,48-29*t-side*6*r*u,-3-24*t+r*(7*f+4*abs(u)-3))
  vein=max(0,1-4*abs(u))
  return p,pigment(.40*vein,.93-.40*vein,.04)
 mesh_part('cyprielle','rear-petal','body',20,20,rear,0)

# PORTABEAU and VOYAGEAR share round beaver anatomy, but not the same
# body volume: the porter is compact and the adult heavy-hipped with
# wider chest. Both retained genuine low paddle tails and proper paws.
for species,width,adult in [('portabeau',29,False),('voyagear',34,True)]:
 def torso(t,a,width=width,adult=adult):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.49
  y=3+66*t;center=2+3*t
  x=width*r*u*(1.12-.14*t)
  z=center+(29 if adult else 26)*r*f
  shadow=.1+.43*max(0,-f)*(1-.53*t)
  if adult:
   # A sturdy upright paddler rather than the adolescent's round
   # barrel. Waist pulls in below the broad upper chest and haunch.
   waist=math.exp(-((t-.46)/.22)**2)
   chest=math.exp(-((t-.73)/.17)**2)
   x*=1-.19*waist+.12*chest
   z=center+(z-center)*(1-.20*waist+.09*chest)
   shadow+=.17*max(0,abs(u)-.45)
  return(x,y,z),pigment(.07*max(0,f),.96-shadow-.07*max(0,f),shadow)
 mesh_part(species,'voyageur barrel torso','body',24,28,torso,0)
 def tail(t,a,width=width):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.57
  x=6+24*t+22*r*u
  y=15+3*t+9*r*f
  z=-14-60*t
  grain=(.5+.5*math.cos(18*t+4*u))**4
  return(x,y,z),pigment(.05*grain,0,.83-.06*grain)
 mesh_part(species,'low attached paddle tail','brush',24,24,tail,0)
 # Genuine curved sash ring lying on the barrel (closed toroidal sweep
 # with caps joining inside the body). Painted directional chevrons.
 def sash(t,a,width=width):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.33
  y=23+22*t;rx=(width+3)*r;rz=29*r
  x=rx*u;z=rz*f
  angle=math.atan2(x,z)
  if adult:
   # Tailored white woven belt sits above the actual waist with
   # readable indigo voyageur chevrons on both camera sides.
   band=math.sin(PI*t)**.19
   y=27+16*t
   x=30.5*band*u;z=3+28.5*band*f
   zig=abs((angle*6.0/(2*PI)+.27)%1-.5)
   pattern=max(0,min(1,1.8-7*abs(zig-(.11+.42*abs(t-.5)))))
   edge=max(0,min(1,(abs(t-.5)-.31)*15))
   blue=max(.96*pattern,.94*edge)
   return(x,y,z),pigment(.96-blue,0,blue)
  # Porter wears the younger narrow pale sash (a simple paired
  # blue stitched motif versus the adult's wider repeated chevrons).
  band=math.sin(PI*t)**.17
  y=28+15*t;x=32.0*band*u;z=3+30.0*band*f
  angle=math.atan2(x,z-3)
  zig=abs((angle*4/(2*PI)+.25)%1-.5)
  stitch=max(0,min(1,1.6-9*abs(zig-(.08+.24*abs(t-.5)))))
  edge=max(0,min(1,(abs(t-.5)-.32)*14))
  blue=max(.90*stitch,.91*edge)
  return(x,y,z),pigment(.96-blue,0,blue)
 mesh_part(species,'woven curved voyageur sash','body',20,36,sash,0)

# Rounded canoe pack for the adolescent. The rolled canvas itself is
# modeled as one closed thick volume with two blue compressing cinches.
def porter_pack(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.42
 # A real squared soft canvas pack with rounded corners and a
 # broad flap across its back, not a spherical extra body lobe.
 r=max(0,math.sin(PI*t))**.23
 px=27*r*math.copysign(abs(u)**.66,u)
 pz=-27+16*r*math.copysign(abs(f)**.62,f)
 p=(px,25+48*t,pz)
 edge=max(0,min(1,(abs(u)-.70)*3))
 flap=max(0,min(1,(1-abs(t-.76)*8)))*max(0,-f)**.55
 seam=max(0,1-18*abs(t-(.59+.025*u)))*max(0,-f)**.4
 blue=max(.84*edge,.76*seam)
 pale=.20*flap*(1-blue)
 return p,pigment(pale,.96-blue-pale,blue)
mesh_part('portabeau','rounded canoe pack','body',22,24,porter_pack,1)
def canvas_roll(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.36
 x=-33+66*t;y=67+13*r*u;z=-31+14*r*f
 band=max(0,1-11*abs(t-.24));band=max(band,max(0,1-11*abs(t-.76)))
 # The original folded roll carries one broad pale canvas lip
 # between the actual two indigo cinches, readable from the rear.
 lip=max(0,1-5*abs(u-.30))*max(0,-f)**.45
 pale=(.10+.76*lip)*(1-band)
 return(x,y,z),pigment(pale,.95*(1-band)-pale,.94*band)
mesh_part('portabeau','canvas bedroll with cinches','body',28,24,canvas_roll,1)

# Adult wool tuque and straight solid canoe paddle. Hat band is deep blue
# and soft round rust knit crown folds backward above the native brow.
def tuque(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.42
 ribs=.025*math.cos(15*a)
 # Folded knit crown: slightly offset and tapered rather than a
 # perfectly round smooth beret, still the original hat silhouette.
 ribs=.045*math.cos(15*a+2*t)
 x=29*r*u*(1+ribs)+4*t*t;y=77+29*t;z=3-10*t+26*r*f
 band=max(0,min(1,1-(t-.34)*11)) if t<.45 else 0.
 shade=.18*(.5+.5*math.cos(15*a+2*t))**2
 return(x,y,z),pigment(.035*max(0,f),(.94-shade)*(1-band),.92*band+shade*(1-band))
mesh_part('voyagear','soft knitted voyageur tuque','head',24,32,tuque,0)
def paddle(t,a):
 u=math.cos(a);f=math.sin(a)
 x=-61+150*t;z=-14-.207*(x+61);y=70
 cap=min(1,8*max(0,math.sin(PI*t)))
 # Broad blade grows out of a straight narrow shaft. It remains entirely
 # on LEFT, so native grip never detaches or bends through another bone.
 blade=max(0,min(1,(t-.67)*8))
 width=(3+9*blade)*cap;depth=(3+2*blade)*cap
 white=.94*(1-blade)+.32*blade*max(0,1-5*abs(u))
 return(x,y+width*u,z+depth*f),pigment(white,.96-white,0)
mesh_part('voyagear','straight single canoe paddle','left',32,20,paddle,1)

# RIMEPELT/Borealynx. Mature quadrupeds retain their real stance, now
# contiguous muscular pelt geometry instead of stacked generic ovals.
for species,adult in [('rimepelt',False),('borealynx',True)]:
 def pelt(t,a,adult=adult):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.50
  z=(-56 if adult else -53)+(108 if adult else 96)*t
  center=41+7*t+3*math.sin(PI*t)
  x=(36 if adult else 29)*r*u;y=center+(30 if adult else 25)*r*f
  orange=max(0,min(1,(t-.32)*2.3))*(.82+.14*max(0,f))
  black=(1-orange)*(.78 if adult else .10)
  return(x,y,z),pigment(0,orange, max(0,1-orange-black)*.92)
 mesh_part(species,'coherent mature lynx pelt','body',26,28,pelt,0)
 def bobtail(t,a,adult=adult):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.48
  z=-40-(22 if adult else 20)*t
  y=47+12*t+11*r*f;x=12*r*u
  white=max(0, min(1,(f-.05)*1.5))
  return(x,y,z),pigment(.89*white,0,.72*(1-white))
 mesh_part(species,'mature lynx bobtail','brush',16,20,bobtail,0)
 for side,joint in [(-1,'crest'),(1,'crest_right')]:
  def ear(t,a,side=side,adult=adult):
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.52*(1-.57*t)
   x=side*(15+9*t)+15*r*u;y=(71 if adult else 68)+26*t
   z=(40 if adult else 38)-7*t+8*r*f
   white=max(0,min(1,(f-.25)*1.7))*max(0,1-abs(u)*1.5)*.80
   if adult:white*=.62
   return(x,y,z),pigment(white,0,(.20 if adult else .32)*(1-white))
  mesh_part(species,'mature dark ear',joint,18,24,ear,0)
  def flame(t,a,side=side,adult=adult):
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55*(1-.16*t)
   x=side*(24+8*t+5*math.sin(PI*t))+8*r*u;y=(95 if adult else 92)+24*t+3*r
   z=(33 if adult else 31)-16*t+5*math.sin(PI*t)+7*r*f
   core=max(0,1-4.5*abs(u-.15))*.43
   if not adult:
    # Actual juvenile flame grows into the dark ear at its rim, with an
    # elongated raked tip instead of a detached orange balloon.
    # The broad lower wedge tapers into a genuinely pointed raked crest.
    # Preserve the exact outermost x/height of the original envelope.
    notch=1-.32*math.exp(-((t-.55)/.10)**2)
    width=11*max(0,math.sin(PI*t))**.60*(1-t)**.90*notch
    x=side*(24+16.59626*t)+width*math.copysign(abs(u)**.72,u)
    y=86+30*t+2*r*f-1.5*r*max(0,math.cos(3*PI*t+.45))*abs(u)
    z=34-26*t+2.6*math.sin(PI*t)+r*(4.3+1.1*math.sin(3*PI*t))*f
    core=.56*max(0,1-3.9*abs(u-.13))*max(0,1-1.4*t)
    # A narrow dark base integrates the actual tuft into the black ear;
    # shaped orange feather ridges take over above the attachment.
    dark=max(0,1-6*t)*.90
    return(x,y,z),pigment(core*(1-dark),(.97-core)*(1-dark),.94*dark)
   # Adult flame is a long raked crest integrated in its pointed ear,
   # not an orange balloon floating on a tiny cyan cone. Its maximum
   # reach and original 119-unit height remain intact.
   notch=1-.38*math.exp(-((t-.51)/.095)**2)
   width=12.7*max(0,math.sin(PI*t))**.60*(1-t)**.82*notch
   x=side*(24+16.59626*t)+width*math.copysign(abs(u)**.72,u)
   y=89+30.00001*t+2.0*r*f-1.55*r*max(0,math.cos(3*PI*t+.35))*abs(u)
   z=36-24*t+3.5*math.sin(PI*t)+r*(4.65+1.0*math.sin(3*PI*t))*f
   core=.61*max(0,1-3.55*abs(u-.12))*max(0,1-1.15*t)
   dark=max(0,1-5.7*t)*.93
   return(x,y,z),pigment(core*(1-dark),(.97-core)*(1-dark),.97*dark)
  mesh_part(species,'plumed ember tuft',joint,18,24,flame,0)
for side in [-1,1]:
 def flame_shoulder(t,a,side=side):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.48
  # The orange blaze is a fitted flame-ruff over the actual living pelt,
  # following its spine and sloped flank; it is no longer two separate
  # orange blobs on a grey capsule. Each of the original two BODY lofts
  # gives the same high dorsal join and a low, scalloped outer hem.
  hem=(.5+.5*math.cos(6*PI*t+.7))**2
  theta=.74*r*(1+u)+.25*r*max(0,u)*hem
  z=32-64*t-9*r*hem*max(0,u)
  qt=(z+53)/96
  skin=max(0,math.sin(PI*qt))**.5
  center=41+7*qt+3*math.sin(PI*qt)
  thickness=.7+2.4*r*(.5+.5*f)+3.2*r*hem*max(0,u)
  x=side*(29*skin+thickness)*math.sin(theta)
  y=center+(25*skin+thickness)*math.cos(theta)
  # Thin orange ridges and dark undercoat follow the directional hem
  # where the ruff meets the real dark pelt, not arbitrary chest bands.
  pale=.17*max(0,f)*(.35+.65*hem)
  dark=.27*max(0,u)*max(0,-f)*hem
  return(x,y,z),pigment(pale,.97-pale-dark,.92*dark)
 mesh_part('rimepelt','flowing ember shoulder mantle','body',22,24,flame_shoulder,1)
# Borealynx's native white and cyan frost mantle is a fitted cape over
# the actual pelt. The earlier loft's maximum y=71.9 fell *inside* the
# pelt (y=77.6), exposing a dark capsule in the native rear gallery.
# Three broad sculpted hem scallops give the white/cyan source's
# coarse zig-zag silhouette; no new crystal spikes or armor.
def frost(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.44
 z=-52+82*t
 # The top clears the actual living haunch even at its tallest center.
 # Lower outer edges extend down the flank with distinct uneven tips.
 ridge=max(0,math.cos(3*math.tau*t+.55))**1.6
 hem=abs(u)**2.5*max(0,1-2.0*abs(f+.32))
 x=r*u*(42+4.4*ridge*hem)
 y=57+r*(24*f-13.0*ridge*hem)
 # Cyan ice fingers extend below the white crest instead of
 # becoming a pale flat oval. Vary the actual pigment rim with
 # the same three sculpted folds so the silhouette and ink agree.
 snow=max(0,min(1,(f+.20-.14*ridge*hem)*3.5))
 snow=snow*snow*(3-2*snow)
 return(x,y,z),pigment(.96*snow,0,.92*(1-snow))
mesh_part('borealynx','contiguous frost mantle','body',28,32,frost,1)

# A single broad true ember collar wraps the upper neck and shoulders.
# The source back has a sweep of orange from the crown toward the side
# of the white cape. It is not the two old round chest-only orange lobes.
def dorsal_ruff(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.56
 # Scalloped low rear edge, steeper shoulder root. Section wraps the
 # shoulders, with the underside buried in the existing body.
 sweep=max(0,math.cos(5*a+.65))**1.4
 z=-7+50*t-10.0*r*sweep*(1-t)
 x=r*u*(35.0+2.4*sweep)
 y=62+2*t+r*(21.5*f+3.1*sweep*max(0,f))
 orange=.96-.07*max(0,f)
 return(x,y,z),pigment(.08*max(0,f),orange,0.)
mesh_part('borealynx','continuous dorsal ember neck ruff','body',26,28,dorsal_ruff,0)
for side in [-1,1]:
 def snow_shoulder(t,a,side=side):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.58
  x=side*(12+31*t)+13*r*u;y=67-20*t+12*r*f;z=10-32*t-5*r
  white=max(0,min(1,(f+.08)*2.1))
  return(x,y,z),pigment(.95*white,0,.92*(1-white))
 mesh_part('borealynx','frost shoulder flare','body',20,24,snow_shoulder,0)
 def chest_flare(t,a,side=side):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.58
  x=side*(12+31*t)+13*r*u
  y=59-18*t+12*r*f;z=36-18*t-6*r
  glint=.07*max(0,f)
  return(x,y,z),pigment(glint,.95-glint,0)
 mesh_part('borealynx','flaming chest ruff','body',24,24,chest_flare,0)

scene['source']='Original Northstar starter evolutions from approved r8 family art, native joints and four-ink coverage'
(out/'starter-evolutions.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'starter-evolutions.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
