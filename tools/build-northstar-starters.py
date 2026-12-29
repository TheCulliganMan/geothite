"""Original Northstar first-partner sculptures, native Blender kit.
Blender 4.5:
 blender -b --threads 2 --python tools/build-northstar-starters.py -- OUTPUT

Approved art: F001 starter-orchid-r8, F004 starter-beaver-r8, F125
starter-lynx-r8. The evaluated closed meshes carry original native joint
names and pigment weights, not a duplicate fixed-color material bank.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original first partners');scene.collection.children.link(coll)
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
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];me.materials.append(mat)

# POUCHID / lady's slipper: broad clasping folded leaves with a curved
# raised midrib and secondary grooves. The native golden cup/head and
# animated petal hinges remain integrated inside these two leaves.
for side,joint in [(-1,'left'),(1,'right')]:
 def bract(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.63
  center=5+25*t+16*r
  x=side*center+18*r*u
  y=10+(61+4*side)*t-8*side*u*r
  # Curved thick blade wraps forward around golden face rather than
  # upright flat wings. Its inside bends sharply at the darker edge.
  # Thinner clasping organic blades, not bulky mitten-shaped pieces.
  # The long central midrib is a genuine raised fold; fine forked
  # lateral veins alternate with subtle shallow troughs on both faces.
  rib=max(0,1-3.7*abs(u))
  # Three actual forks connect to the single central dark rib.
  vein=max(max(0,1-13*abs(t-c-.25*abs(u))) for c in (.24,.42,.60))*max(0,1-abs(u)**3)
  crest=rib*2.3+vein*.65
  z=25-13*t+r*(14+3.8*f-10*side*u-4*t+crest*max(0,f)-.65*vein*max(0,-f))
  dark_rim=max(0,(abs(u)-.78)*4.5)
  vein_ink=max(.43*rib,.32*vein,.29*dark_rim)
  shine=max(0,1-6*abs(abs(u)-.30))*r*max(0,f)
  glint=.025*max(0,f)+.11*shine
  return (x,y,z),pigment(glint,.035,.95-vein_ink-.08*shine)
 mesh_part('pouchid','bract',joint,22,24,bract,1)
def hood(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t));width=r**.58*(1.25-.58*t)
 x=29-69*t+5*r*u;y=68+12*t+22*r+14*width*u
 z=-3+27*t+width*(21*f-7*(u-.12)**2+1.7*math.cos(7*u))
 # The original white curled hood has a narrow gold arcing seam.
 # Strong inner gold core rather than an almost-white yellow mist.
 across=.57+.13*math.sin(PI*t)
 stripe=max(0,min(1,(.16-abs(u-across))*14))*max(0,min(1,(t-.12)*16))*max(0,min(1,(.88-t)*16))
 return (x,y,z),pigment(.97-.82*stripe,.03+.82*stripe,0)
mesh_part('pouchid','hood','head',30,32,hood,1)

# BIRCHIT / voyageur beaver kit. The approved chunky pale-bark tail is
# one actual folded paddle with dark wood edge and exact three lenticels
# on either face, not overlapping cutout disks or floating marks.
def birch_tail(t,a):
 u=math.cos(a);f=math.sin(a);s=max(0,math.sin(PI*t))**.57
 y=12+63*t;xc=31+17*t-2*math.sin(PI*t)
 x=xc+23.5*s*u;z=-36+10.5*s*f
 # Same physical panel on both sides, near edge becomes bark rim.
 panel=max(0,min(1,(abs(f)-.40)*2.22))*min(1,8*s)
 mark=0.;groove=0.
 for index,(height,skew,length) in enumerate([(.33,.08,.52),(.50,-.05,.62),(.68,.05,.46)]):
  # Broader, crisp ink lenticel with a short feathered lateral end.
  end=max(0,min(1,(length-abs(u))*15))
  ink=max(0,min(1,(.032-abs(t-height-skew*u))*80))*end
  mark=max(mark,ink)
  if index!=1:groove=max(groove,ink)
 # Two physical recessed outer lenticel grooves; the middle mark
 # retains the original maximum tail envelope. Same bark on both sides.
 z-=math.copysign(.82*groove*abs(f)**2,f)
 return (x,y,z),pigment(.97*panel*(1-mark),0,.94*(1-panel))
mesh_part('birchit','birch paddle','brush',36,32,birch_tail,1)
def beaver(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55
 y=3+62*t;w=34*r*(1.05-.13*t);z=-3+4*t+29*r*f
 underside=(1-t)*.22*(1-max(0,f));bright=.07*max(0,f)*r
 return(w*u,y,z),pigment(bright,.93-underside-bright,.06+underside)
mesh_part('birchit','rounded kit torso','body',22,28,beaver,1)
# White native forehead blaze is a set of organically tapered tufts,
# still head-bound, not a separate helmet. Distinct small asymmetry.
for i in [-1,0,1]:
 def tuft(t,a,i=i):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.66
  # Three separated swept bark-white forelock points rather than
  # overlapping broad helmet lobes. Same highest original tuft.
  x=i*6+t*(9 if i>=0 else -6)+7.4*r*u
  y=78+20*t+5*r;z=29-24*t+7.4*r*f
  return(x,y,z),pigment(.95,.05,0)
 mesh_part('birchit','forehead blaze','head',14,20,tuft,0)

# KINDLIT / low winter-campfire lynx kit. Sculpt the whole spine, tucked
# belly and shoulder volume in one pelt rather than stacked ovals.
# The low chest white patch and deep chocolate limb transition match r8.
def clamp(x): return max(0,min(1,x))
def soft(x):
 t=clamp(x);return t*t*(3-2*t)
def pelt(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.54
 z=-43+75*t;center_y=34+8*t+3*math.sin(PI*t)
 # Broad pelvis sweeps into the back; a tucked waist is visible in profile.
 waist=1-.075*math.exp(-((t-.53)/.16)**2)+.12*math.exp(-((t-.25)/.17)**2)
 x=29*r*u*waist;y=center_y+24*r*f*(1+.025*math.cos(7*a+4*t))
 # Three broad ash markings run down the rear/flanks, following the real
 # fur surface. They are not separate seed-shaped disks on the thighs.
 stripe=0
 for center,skew,width in [(.25,.12,.085),(.46,-.10,.060),(.61,.055,.043)]:
  d=abs(t-center-skew*f);# Deliberately tight pigment boundary, sampled on the full evaluated
  # high-resolution pelt. No blurred low-resolution subdivided color
  # mask: native Crystal ash marks are broad cohesive black clusters.
  stripe=max(stripe,soft((width-d)*115)*soft((abs(u)-.32)*14)*soft((.82-f)*16))
 ruff=soft((t-.70)*6)*soft((-f-.05)*3)*.91
 # Pale flecks concentrated between shoulder blades, not a uniformly
 # overlit yellow blob. White belongs to the lower chest and dorsal ruff.
 fleck=.15*soft((f-.46)*4)*math.exp(-((t-.60)/.18)**2)*(0.38+.62*math.cos(24*t+16*u)**4)
 # The packed rear sprite carries a contiguous charcoal saddle from
 # the rump to the shoulder, with a gold nape preserved. Join the
 # existing flank bars across the dorsal arc, not disconnected bands.
 saddle_edge=.46+.065*abs(u)+.045*math.sin(4*u)
 saddle=soft((saddle_edge-t)*32)*soft((t-.12)*34)*soft((f-.24)*9)
 ash=max(.995*stripe,.995*saddle,.58*soft((-f-.22)*6.5))
 fleck*=1-saddle
 return(x,y,z),pigment(ruff+fleck,(1-ruff-fleck)*(1-ash)*.96,(1-ruff-fleck)*ash)
mesh_part('kindlit','sculpted lynx pelt','body',68,56,pelt,0)

# Four sealed sculpted limbs, not stacked discs. Paw, hock and shoulder
# share one surface and retain the original independent foot owners.
for side in [-1,1]:
 for rear in [False,True]:
  key=('hind_' if rear else 'foot_')+('left' if side<0 else 'right')
  # (height, lateral center, depth center, width, depth) in native artist units.
  rings=([(0,24,-16,0,0),(1,24,-15,8,12),(4,24,-14,12.5,16),(8,24,-15,12.5,16),
          (15,23,-19,9.5,10.5),(24,21,-24,12,14),(33,20,-24,16,17),(44,17,-22,12.5,13),(50,15,-20,0,0)] if rear else
         [(0,24,32,0,0),(1,24,32,9,12),(4,24,32,14,17),(8,24,30,13.5,16),
          (15,23,25,9,10),(24,21,20,10.5,11),(34,19,16,12.5,12),(44,17,14,10,11),(51,14,12,0,0)])
  def limb(t,a,rings=rings,side=side,rear=rear):
   pos=t*(len(rings)-1);i=min(len(rings)-2,int(pos));u=pos-i
   # C1 continuous interpolation prevents ring-shoulders/flat boot steps.
   a0=rings[max(0,i-1)];a1=rings[i];a2=rings[i+1];a3=rings[min(len(rings)-1,i+2)]
   def cubic(k):
    A,B,C,D=a0[k],a1[k],a2[k],a3[k]
    return .5*((2*B)+(-A+C)*u+(2*A-5*B+4*C-D)*u*u+(-A+3*B-3*C+D)*u*u*u)
   y=a1[0]*(1-u)+a2[0]*u;xc,zc,rx,rz=[cubic(k) for k in range(1,5)];rx=max(0,rx);rz=max(0,rz)
   ux,f=math.cos(a),math.sin(a)
   # Subtle paired toe notches in the front rim of a single pad, not
   # isolated spheres. Floor stays level and all three toes still read.
   notch=math.exp(-((abs(ux)-.36)/.105)**2)*soft((f-.44)*4)*soft((12-y)/7)
   # Rounded digit lobes are integral to the pad instead of attached balls.
   lobe=(.5+.5*math.cos(ux*8.8))*soft((f-.32)*3)*soft((11-y)/6)
   z=zc+rz*f+1.8*lobe-2.2*notch;x=side*xc+rx*ux
   sock=soft((16.8-y+3.2*side*ux+1.7*f)/1.25)
   # Dark boot edge sits under the gold thigh and connects to the flank
   # markings, with tapered black ash along the outer calf.
   slash=soft((side*ux-.17)*13.5)*soft((8.6-abs(y-(32 if rear else 22)-6*f))*1.1)
   # Rear outer thigh continues the saddle's broader diagonal root.
   # The front leg is unchanged; keep warm gold at its shoulder.
   flank=soft((side*ux-.08)*7)*soft((y-23)/3)*soft((45-y)/4) if rear else 0.
   ash=max(sock,.995*slash,.94*flank);white=.67*soft((-side*ux-.22)*3)*soft((y-25)/10) if not rear else 0.
   dark=(1-white)*ash
   return (x,y,z),pigment(white,(1-white-dark)*.98,dark*(1-.63*notch))
  mesh_part('kindlit','continuous snowshoe '+key,key,40,36,limb,0)

# Closed anime lynx skull: face/ear planes share one cheek surface. The
# muzzle and white eye mask are fur pigment coverage (no floating cheek balls).
def cub_head(t,a):
 u,f=math.cos(a),math.sin(a);r=max(0,math.sin(PI*t))**.62;y=32+46*t
 jowl=math.exp(-((t-.36)/.21)**2);temple=math.exp(-((t-.68)/.16)**2)
 tuft=abs(u)**5*jowl*(.5+.5*math.cos(25*t+2.8*f))**3
 x=31*r*u*(1+.10*jowl+.055*temple+.19*tuft)
 z=29+25*r*f+3.6*jowl*max(0,f)**3-4.8*tuft
 # The brow plane and cheek socket wrap the original moving iris;
 # preserve its pupil and lid track instead of placing eyeballs on a ball.
 # Wrap the iris at its original coordinate instead of letting its
 # socket float in front of the cheek. The thin moving eye relief stays
 # visible over this fitted facial plane, which never changes the AABB.
 z+=6.8*math.exp(-((abs(u)-.42)/.30)**2-((t-.55)/.19)**2)*max(0,f)**3
 z=min(z,59.9)
 y-=3.6*tuft
 # The white mask curves under both animated eyes and runs into the cheek.
 # An orange forehead stripe remains between the actual dark ears.
 mask=soft((f+.05)*3.7)*soft((.66-t+abs(u)*.14)*10)
 cheek=soft((abs(u)-.48)*3.5)*soft((.57-t)*9)*soft((f+.25)*3)
 white=max(.995*mask,.99*cheek)
 forehead=.82*math.exp(-((t-.79)/.10)**2)*math.exp(-((u+.12)/.19)**2)*soft((f-.50)*4)
 ash=.73*soft((abs(u)-.64)*4)*math.exp(-((t-.52)/.07)**2)*soft((f-.25)*4)
 white=max(white,forehead)*(1-ash)
 return(x,y,z),pigment(white,.98*(1-white)*(1-ash),ash*(1-white))
mesh_part('kindlit','continuous masked lynx skull','head',38,40,cub_head,0)
def bobtail(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.50
 z=-31-16*t; y=44+13*t+(8+2*math.cos(3*a))*r*f
 x=11*r*u
 return(x,y,z),pigment(.04, .08*(1-t),.88)
mesh_part('kindlit','short lynx bobtail','brush',18,24,bobtail,0)
for side,joint in [(-1,'crest'),(1,'crest_right')]:
 def ear(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55*(1-.60*t)
  # Broad dark triangular ear base in the original side/rear profile.
  # Middle blade flares toward the interior, preserving the original
  # outer extreme and height. Native owner and hinge are untouched.
  flare=soft((t-.13)*5)*soft((.93-t)*6)
  x=side*(15+9*t)+14*r*u-side*2.4*flare*(1-.5*side*u)
  y=65+27*t;z=27-7*t+7*r*f*(1+.31*flare)
  # Native triangular dark socket with pale inner ear facing front.
  white=max(0,min(1,(f-.25)*1.7))*max(0,1-abs(u)*1.5)*.82
  return (x,y,z),pigment(white,.02,.45*(1-white))
 mesh_part('kindlit','sculpted dark ear',joint,18,24,ear,0)
 def flame(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55*(1-.20*t)
  # Ember tuft is a genuine broad flattened flame lock, not a wire.
  # Keep the actual outer silhouette and tip; expand inward and
  # thicken the swept rear/front profile of the middle lock.
  flare=soft((t-.07)*5)*soft((.77-t)*5)
  x=side*(24+8*t+4*math.sin(PI*t))+7*r*u-side*2.8*flare*(1-side*u)
  root=soft((.32-t)*4)
  y=88+21*t+3*r-4.5*root;z=20-15*t+5*math.sin(PI*t)+7*r*f*(1+.5*flare)+2.4*root
  core=max(0,1-4.5*abs(u-.15))*.48
  return(x,y,z),pigment(core,.96-core,0)
 mesh_part('kindlit','swept ember tuft',joint,18,24,flame,0)

scene['source']='Original Northstar starters; approved sprite ancestry, native animation joints and four-ink coverage'
(out/'starter-sculpts.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'starter-sculpts.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
