"""Original native F145 Verdigrim, one living float-copper mass sculpt."""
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
 mats={'verdigrim':(.161,.420,.290,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'verdigrim':((.808,.451,.224),(.161,.420,.290))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
SPECIES='verdigrim'
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def smooth(t):t=clamp(t);return t*t*(3-2*t)
def pow_s(v,e):return math.copysign(abs(v)**e,v)
def interp(rows,t):
 # Shape-preserving interpolation of hand-authored silhouette sections.
 # Smooth neighboring tangents without flattening the defined shoulders,
 # hocks and massive knuckles into anonymous ellipsoids.
 u=t*(len(rows)-1);i=min(len(rows)-2,int(u));f=u-i;f2=f*f;f3=f2*f
 out=[]
 for k in range(len(rows[0])):
  a,b=rows[i][k],rows[i+1][k]
  prev=rows[i-1][k] if i else a-(b-a);nxt=rows[i+2][k] if i+2<len(rows) else b+(b-a)
  ab=b-a;pa=a-prev;bn=nxt-b
  m0=2*pa*ab/(pa+ab) if pa*ab>0 else 0
  m1=2*ab*bn/(ab+bn) if ab*bn>0 else 0
  value=(2*f3-3*f2+1)*a+(f3-2*f2+f)*m0+(-2*f3+3*f2)*b+(f3-f2)*m1
  out.append(min(max(value,min(a,b)),max(a,b)))
 return out

def oxide(t,a,exposed,variation=.20,glint=.0,toe=0):
 # The approved float-copper surface has real, unmixed copper high points
 # broken by irregular dark-green corrosion crust. Broad authored regions,
 # crisp but antialiased edges, sparse white highlights; never noisy fur or
 # a blanket gold/green material. Weight roles bind both normal and shiny.
 barrier=.53*math.sin(8.2*t+2.8*a)+.28*math.cos(13*t-3.4*a)+.19*math.sin(22*t+4.3*a)
 val=exposed+variation*barrier-.52
 copper=smooth((val+.085)/.17)*(1-toe*.84)
 white=smooth((copper-.78)/.22)*glint*smooth((math.sin(a)-.47)/.43)*.73
 shadow=toe*.38+.08*(1-copper)*smooth((-.20-math.sin(a))/.70)
 return pigment(white,.98*copper*(1-white),(.97-shadow)*(1-copper)*(1-white))
def ore_patch(t,a,patches,glint=.75):
 # The source sprite's irregular mineral windows are large coherent
 # ellipses wrapping around the actual 3D lobes. Explicit patina base,
 # physically authored high points, no global orange-top/green-bottom
 # gradient and no tiny procedural grit. All four native inks retained.
 copper=shine=0.
 for t0,a0,rt,ra,phase in patches:
  delta=math.atan2(math.sin(a-a0),math.cos(a-a0))
  U=(t-t0)/rt;V=delta/ra
  edge=1+.13*math.sin(9*t+4*a+phase)+.085*math.cos(16*t-6*a+phase)
  d=math.hypot(U,V)
  present=smooth((edge+.075-d)/.15)
  # A large natural corrosion tongue enters from one edge of the
  # exposed nugget. It stays attached to the surrounding green crust,
  # with no freckle texture or uniform orange hemispheres.
  turn=.8*phase
  B=math.cos(turn)*.70;C=math.sin(turn)*.70
  bite=math.hypot((U-B)/.63,(V-C)/.43)
  present*=1-smooth((1-bite)/.32)
  copper=max(copper,present)
  # One selective pale glint on each large exposed high point,
  # elongated along real ore contours rather than scattered dots.
  sd=math.hypot((U-.20)/.38,(V-.10)/.19)
  shine=max(shine,present*smooth((1-sd)/.64))
 white=.90*glint*shine*copper
 return pigment(white,.98*copper*(1-white),.97*(1-copper)*(1-white))



def zloft(name,joint,rows,coat,segments=34,sides=32,power=.82,facets=.035):
 # Rings follow the wolf's actual sagittal profile. Soft angular mineral
 # cross sections create natural rounded ore lobes, no spiky fur or armor.
 def sample(t,a):
  z,x,y,w,h=interp(rows,t);u=pow_s(math.cos(a),power);f=pow_s(math.sin(a),power)
  relief=1+facets*(.55*math.cos(3*a+2*t)+.30*math.cos(5*a-4*t)+.15*math.sin(8*a+3*t))*wave(t)
  col=coat(t,a,u,f)
  if name in ('continuous floated-copper body','single fused nugget tail'):
   # Centimeter-scale worn rounded highs, not new armor or a fur crest.
   relief*=1+wave(t)*(.024*col[1]-.012*col[2])
  return(x+w*u*relief,y+h*f*relief,z),col
 mesh_part(SPECIES,name,joint,segments,sides,sample,0)

def yloft(name,joint,rows,coat,segments=30,sides=28,power=.82,facets=.045):
 def sample(t,a):
  y,x,z,w,d=interp(rows,t);u=pow_s(math.cos(a),power);f=pow_s(math.sin(a),power)
  relief=1+facets*(.56*math.cos(3*a+3*t)+.30*math.cos(5*a-2*t)+.14*math.sin(8*a+4*t))*wave(t)
  col=coat(t,a,u,f)
  if name in ('rounded copper shoulder nugget','deep massive chest and neck'):
   relief*=1+wave(t)*(.024*col[1]-.012*col[2])
  return(x+w*u*relief,y,z+d*f*relief),col
 mesh_part(SPECIES,name,joint,segments,sides,sample,0)

# The accepted guardian is an imposing upright, deep-chested timber wolf.
# The front withers rise well above the rump, the waist tucks in behind the
# ribs, and the central spine is a single coherent mineral mass.
body=[(-47,0,60,0,0),(-43,0,61,18,14),(-32,0,64,29,20),(-17,0,66,31,23),(-3,0,67,27,21),(12,0,70,32,27),(28,0,76,38,29),(42,0,75,34,27),(49,0,72,22,19),(55,0,70,0,0)]
zloft('continuous floated-copper body','body',body,lambda t,a,u,f:ore_patch(t,a,[
 (.25,1.55,.20,.94,.7),(.23,.33,.13,.51,1.5),(.28,2.79,.16,.51,2.2),
 (.64,.88,.16,.60,3.4),(.66,2.25,.18,.53,4.5),(.43,4.62,.12,.62,.5)],.87),34,30,.83,.082)

# Large shoulder ore lobes sleeve onto the deep chest, not spherical side
# balloons. They turn forward and upward, following the scapular anatomy;
# each lower edge flows directly into its load-bearing forequarter.
for side in (-1,1):
 rows=[(42,side*24,29,0,0),(50,side*28,28,12,13),(65,side*29,25,16,19),(80,side*25,23,19,22),(92,side*19,23,16,18),(101,side*12,25,8,9),(104,side*10,28,0,0)]
 outer=0. if side>0 else PI
 yloft('rounded copper shoulder nugget','body',rows,lambda t,a,u,f:ore_patch(t,a,[
  (.70,outer,.29,1.02,.9+side),(.81,1.42,.24,.76,1.9+side),
  (.34,outer+(.68 if side>0 else -.68),.21,.62,3.2+side),
  (.56,4.62,.13,.36,5.3)],.93),32,30,.73,.102)

# The upright throat and chest replace the old low belly/front. The head
# seats in a thick upward neck, and the chest has two broad converging
# mineral folds suggested by its pigment and directional cross section.
chest=[(30,0,40,0,0),(37,0,42,17,11),(49,0,45,28,18),(65,0,42,31,23),(80,0,42,28,21),(95,0,45,22,18),(105,0,48,12,10),(108,0,49,0,0)]
yloft('deep massive chest and neck','body',chest,lambda t,a,u,f:ore_patch(t,a,[
 (.35,.42,.28,.63,.5),(.39,2.72,.29,.70,1.4),(.70,.80,.20,.42,2.0),(.68,2.18,.17,.44,2.8),(.84,4.0,.12,.53,4.2)],.84),32,28,.78,.093)

# Distinct canine head, raised above the forequarters. A triangular strong
# cranium and projecting flattened muzzle yield an unmistakable wolf from
# the front, rear quarter and side, not a bull's round head or short snout.
skull=[(35,0,87,0,0),(42,0,91,17,16),(49,0,93,24,19),(58,0,93,27,19),(67,0,92,24,17),(75,0,89,20,14),(82,0,86,14,10),(88,0,83,0,0)]
zloft('massive mineral wolf skull','head',skull,lambda t,a,u,f:ore_patch(t,a,[
 (.62,1.55,.43,1.08,1.1),(.26,.42,.17,.51,2.8),(.31,2.76,.19,.51,3.1)],.84),36,32,.75,.045)
muzzle=[(65,0,85,0,0),(70,0,85,17,12),(78,0,84,18,9),(87,0,84,16,7.6),(94,0,84,13.5,6.7),(98,0,84,7.5,4.8),(100,0,84,0,0)]
zloft('natural short blunt wolf muzzle','head',muzzle,lambda t,a,u,f:ore_patch(t,a,[
 (.58,1.42,.59,1.28,2.1),(.78,.08,.19,.38,4.1),(.83,3.06,.16,.42,3.6)],.79),30,28,.65,.035)
# A genuine integrated lower canine mandible skins to the original jaw
# hinge rather than the old hanging green sphere. Its upper inner surface
# falls into the explicit native ink while the lower mineral lip stays green.
mandible=[(63,0,78,0,0),(69,0,77,12,7),(78,0,75,14,6),(85,0,74,13,5),(92,0,75,10,3.8),(96,0,77,5,2),(98,0,77,0,0)]
def mandible_coat(t,a,u,f):
 dark=.96*(1-smooth((f-.45)/.55))
 return pigment(0,.25*smooth((-f-.35)/.6)*(1-f*.25),dark)
zloft('articulated living canine mandible','jaw',mandible,mandible_coat,24,24,.72,.025)

for side,front,hind,crest in [(-1,'foot_left','hind_left','crest'),(1,'foot_right','hind_right','crest_right')]:
 # High, genuinely tapered canine ears with broad polygonal outer rims
 # and recessed green-patina inner face. These are the sole tall points.
 def ear(t,a):
  y,x,z,w,d=interp([(96,side*15,51,0,0),(99,side*17,52,10,8),(106,side*19,53,12,8),(115,side*22,51,8,5),(124,side*24,49,2.5,2),(127,side*24,49,0,0)],t)
  u=pow_s(math.cos(a),.70);f=pow_s(math.sin(a),.72)
  hollow=smooth((f-.12)/.82)*smooth((.81-abs(u))/.63)*wave(t)
  p=(x+w*u,y,z+d*f-2.8*hollow)
  return p,oxide(t,a,.78-.63*hollow+.12*abs(u),.09,.19)
 mesh_part(SPECIES,'angular copper wolf ear',crest,28,24,ear,0)

 # Front legs are deliberately tall, aligned bearers rather than elbows
 # folded under a fat torso. The rear has a real digitigrade hock / knee.
 fore=[(8,side*27,37,0,0),(14,side*27,37,9,8),(24,side*27,34,10,9),(40,side*26,38,14,14),(58,side*25,31,17,18),(74,side*25,27,15,16),(84,side*22,28,0,0)]
 hind_rows=[(8,side*24,-22,0,0),(15,side*24,-23,8,8),(24,side*24,-35,9,9),(37,side*23,-18,12,13),(52,side*22,-20,17,21),(67,side*21,-27,18,18),(78,side*17,-29,0,0)]
 for joint,rows,isfront,z0 in [(front,fore,True,37),(hind,hind_rows,False,-23)]:
  outer=0. if side>0 else PI
  yloft('mineral forequarter' if isfront else 'mineral haunch',joint,rows,lambda t,a,u,f:ore_patch(t,a,[
    (.34,1.52,.30,.70,side+.8),(.70,outer+(.50 if side>0 else -.50),.23,.61,side+2.5),
    (.86,2.22 if side<0 else .94,.16,.52,side+4.)],.76),32,26,.75,.065)
  # One closed broad nugget paw, not a foot-pad disc. Three independently
  # readable knuckle volumes are sculpted into the front edge. Actual
  # flat sole sits at y=0 and the upper ankle overlaps the limb's root.
  x0=side*(27 if isfront else 24);w0=18 if isfront else 15;zrad=18 if isfront else 14
  def paw(t,a):
   y,w,d,z=interp([(0,0,0,z0+2),(.7,w0*.84,zrad*.88,z0+2),(3,w0,zrad,z0+2),(8,w0*.99,zrad,z0+2),(12,w0*.80,zrad*.84,z0+1),(17,w0*.47,zrad*.48,z0),(21,0,0,z0)],t)
   u=pow_s(math.cos(a),.55);f=pow_s(math.sin(a),.60)
   grooves=max(math.exp(-((u-.34)/.14)**2),math.exp(-((u+.34)/.14)**2))
   toe=smooth((f-.22)/.72)*grooves*smooth((.90-t)/.55)*smooth(t/.15)
   # Sculpted vertical creases inset only the front of the paw. The sole
   # stays an unbroken closed support and the ankle remains contiguous.
   knuckle=smooth((f-.30)/.70)*(1-grooves)*wave(t)
   p=(x0+w*u,y+2.5*knuckle-2.0*toe*wave(t),z+d*f-6.7*toe)
   return p,oxide(t,a,.40+.57*smooth((f+.10)/.8)*smooth((.96-t)/.58),.14,.55,toe)
  mesh_part(SPECIES,'grounded nugget-knuckle paw',joint,28,32,paw,0)

 # Exactly two upper white canines, integrated into the living muzzle.
 def fang(t,a):
  y,x,z,w,d=interp([(80,side*10,91,0,0),(78,side*10,92,3.9,3.3),(73,side*10,93,3.5,3),(67,side*8.8,92,2.2,2),(63,side*8,91,0,0)],t)
  return (x+w*math.cos(a),y,z+d*math.sin(a)),pigment(.98,.02,0)
 mesh_part(SPECIES,'upper ivory fang','head',22,20,fang,0)

# A heavy channel-sealing ore tail: thick root, two broad connected
# mineral lobes curving downward, deliberate wide rounded flattened tip.
# Its upper root rests inside the rump, the low end remains above y=0.
tail=[(-34,0,64,0,0),(-42,0,62,15,12),(-53,3,51,21,17),(-63,8,39,22,19),(-72,14,28,20,18),(-80,18,19,15,13),(-85,19,14,8,7),(-89,18,13,0,0)]
zloft('single fused nugget tail','brush',tail,lambda t,a,u,f:ore_patch(t,a,[
 (.27,1.40,.23,.79,.8),(.67,.90,.25,.73,2.2),(.71,2.26,.17,.56,3.5),
 (.84,4.46,.14,.56,4.7)],.92),36,32,.72,.12)
scene['source']='Original Northstar F145 guardian Verdigrim / approved float-copper anatomy and pigment roles'
(out/'verdigrim-guardian.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'verdigrim-guardian.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))