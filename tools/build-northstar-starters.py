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
  veins=(.5+.5*math.cos(25*t-8*abs(u)))**3
  z=25-13*t+r*(14+8*f-10*side*u-4*t+2*veins)
  rib=max(0,1-5*abs(u));glint=.12*rib*r+.045*veins
  return (x,y,z),pigment(glint,.06+.12*rib,.83-.14*rib)
 mesh_part('pouchid','bract',joint,22,24,bract,1)
def hood(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t));width=r**.58*(1.25-.58*t)
 x=29-69*t+5*r*u;y=68+12*t+22*r+14*width*u
 z=-3+27*t+width*(21*f-7*(u-.12)**2+1.7*math.cos(7*u))
 stripe=max(0,1-4.7*abs(u-.28+.31*t))
 return (x,y,z),pigment(.94-.43*stripe,.06+.43*stripe,0)
mesh_part('pouchid','hood','head',30,32,hood,1)

# BIRCHIT / voyageur beaver kit. The approved chunky pale-bark tail is
# one actual folded paddle with dark wood edge and exact three lenticels
# on either face, not overlapping cutout disks or floating marks.
def birch_tail(t,a):
 u=math.cos(a);f=math.sin(a);s=max(0,math.sin(PI*t))**.57
 y=12+63*t;xc=31+17*t-2*math.sin(PI*t)
 x=xc+23.5*s*u;z=-36+10.5*s*f
 # Same physical panel on both sides, near edge becomes bark rim.
 panel=max(0,min(1,(abs(f)-.26)*2.15))*min(1,8*s)
 mark=0.
 for height,skew,length in [(.33,.08,.52),(.50,-.05,.62),(.68,.05,.46)]:
  if abs(u)<length:
   mark=max(mark,max(0,1-26*abs(t-height-skew*u)))
 # Ink markings are material coverage, not a stack of fake cuboids.
 return (x,y,z),pigment(.95*panel*(1-mark),0,.94*(1-panel))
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
  x=i*6+t*(7 if i>=0 else -3)+9*r*u
  y=78+20*t+5*r;z=29-24*t+9*r*f
  return(x,y,z),pigment(.95,.05,0)
 mesh_part('birchit','forehead blaze','head',14,20,tuft,0)

# KINDLIT / low winter-campfire lynx kit. Sculpt the whole spine, tucked
# belly and shoulder volume in one pelt rather than stacked ovals.
# The low chest white patch and deep chocolate limb transition match r8.
def pelt(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.54
 z=-43+75*t;center_y=34+8*t+3*math.sin(PI*t)
 x=29*r*u;y=center_y+24*r*f
 # F follows vertical cross-section: white bib is only the low front.
 bib=max(0,min(1,(t-.70)*4.5))*max(0,-f)*.86
 bottom=max(0,(-f-.17)*1.3)
 blaze=.07*max(0,f)
 return(x,y,z),pigment(bib+blaze,(1-bib)*(0.95-.64*bottom),.05+.38*bottom)
mesh_part('kindlit','sculpted lynx pelt','body',26,32,pelt,1)
def bobtail(t,a):
 u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.50
 z=-31-16*t; y=44+13*t+(8+2*math.cos(3*a))*r*f
 x=11*r*u
 return(x,y,z),pigment(.04, .08*(1-t),.88)
mesh_part('kindlit','short lynx bobtail','brush',18,24,bobtail,0)
for side,joint in [(-1,'crest'),(1,'crest_right')]:
 def ear(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55*(1-.60*t)
  x=side*(15+9*t)+14*r*u
  y=65+27*t;z=27-7*t+7*r*f
  # Native triangular dark socket with pale inner ear facing front.
  white=max(0,min(1,(f-.25)*1.7))*max(0,1-abs(u)*1.5)*.82
  return (x,y,z),pigment(white,.02,.45*(1-white))
 mesh_part('kindlit','sculpted dark ear',joint,18,24,ear,0)
 def flame(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.55*(1-.20*t)
  x=side*(24+8*t+4*math.sin(PI*t))+7*r*u
  y=88+21*t+3*r;z=20-15*t+5*math.sin(PI*t)+7*r*f
  core=max(0,1-4.5*abs(u-.15))*.48
  return(x,y,z),pigment(core,.96-core,0)
 mesh_part('kindlit','swept ember tuft',joint,18,24,flame,0)

scene['source']='Original Northstar starters; approved sprite ancestry, native animation joints and four-ink coverage'
(out/'starter-sculpts.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'starter-sculpts.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
