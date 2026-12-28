"""Northstar F150 cliff bear family original Blender native source."""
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
 mats={'cubluff':(.094,.353,.224,1),'talursa':(.094,.322,.322,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'cubluff':((1,.549,.129),(.094,.353,.224)),'talursa':((.937,.42,.094),(.094,.322,.322))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
for species,adult in [('cubluff',False),('talursa',True)]:
 gap=31 if adult else 21;r=37 if adult else 29
 # A continuous bear body: cub with an approachable high head, mature
 # Talursa has broader chest, pronounced withers and lower rump.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);radius=wave(t)**.58
  shoulder=math.exp(-((t-.69)/.24)**2)
  x=u*radius*(r+3+4*shoulder)
  y=41+10*shoulder+radius*(25+5*shoulder)*f
  z=-gap-22+(2*gap+49)*t
  pale=clamp((f-.23)*2.5)
  # the broad lichen/basalt border follows hide curvature.
  ridge=.16*(.5+.5*math.cos(9*t+4*u))**8*clamp((f+.4)*2)
  return(x,y,z),pigment(.16*ridge,.91*pale+.12*(1-pale),.93*(1-pale))
 mesh_part(species,'continuous shoulder and body','body',36,36,body,0)
 def head(t,a):
  u=math.cos(a);f=math.sin(a);radius=wave(t)**.61
  x=radius*(29 if adult else 27)*u*(1-.16*t)
  y=63-9*t+radius*(22 if adult else 24)*f
  z=gap-7+57*t
  pale=clamp((f+.15)*1.6)*clamp((.73-t)*2.6)
  snout=clamp((t-.68)*8)*clamp((-f+.49)*2.4)
  return(x,y,z),pigment(.90*snout,.94*pale*(1-snout),.94*(1-pale)*(1-snout))
 mesh_part(species,'broad flattened skull','head',36,36,head,0)
 def muzzle(t,a):
  u=math.cos(a);f=math.sin(a);radius=wave(t)**.61
  x=radius*(17 if adult else 16)*u
  y=54-3*t+radius*10*f
  z=gap+25+27*t
  white=clamp((t-.16)*5)*clamp((f+.75)*2.2)
  return(x,y,z),pigment(.96*white,.62*(1-white),.70*(1-white))
 mesh_part(species,'blunt pale muzzle','head',24,28,muzzle,0)
 for side,front,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  def ear(t,a):
   u=math.cos(a);f=math.sin(a);radius=wave(t)**.56
   x=side*(17+9*t+radius*7*u)
   y=70+(21 if adult else 23)*t+radius*7*u
   z=gap+14+radius*6*f
   hollow=clamp((f-.25)*3)*clamp(1-3*abs(t-.54))
   return(x,y,z),pigment(.12*(1-hollow),.93*(1-hollow),.08*(1-hollow))
  mesh_part(species,'round sculpted ear','head',24,26,ear,0)
  for joint,z0,isfront in [(front,gap,True),(hind,-gap,False)]:
   def leg(t,a):
    u=math.cos(a);f=math.sin(a);radius=wave(t)**.40
    x=side*(r-11+4*t)+radius*(r-16-5*t)*u
    y=54-43*t
    z=z0+4*t+(3 if isfront else -8)*math.sin(PI*t)+radius*(r-15-5*t)*f
    upper=clamp((.68-t)*2.3)
    pale=clamp((f-.3)*2.3)*upper
    return(x,y,z),pigment(.09*pale,.84*pale,.96*(1-pale))
   mesh_part(species,'heavy front quarter' if isfront else 'haunch',joint,24,24,leg,0)
   def paw(t,a):
    u=math.cos(a);f=math.sin(a);radius=wave(t)**.55
    x=side*(r-7)+radius*(r-16)*u
    y=8+radius*8*f
    z=z0-10+(r-8)*t+5*t
    return(x,y,z),pigment(.07*clamp(f),.24*clamp(f),.96-.24*clamp(f))
   mesh_part(species,'plantigrade paw',joint,22,24,paw,0)
   for claw in [-1,0,1]:
    def talon(t,a):
     u=math.cos(a);f=math.sin(a);radius=wave(t)**.52
     x=side*(r-7)+claw*(8 if adult else 7)+radius*4*u
     y=11-8*t+radius*3.7*f
     z=z0+r-19+12*t
     return(x,y,z),pigment(.94,.04,.02)
    mesh_part(species,'grounded ivory claw',joint,14,16,talon,0)
 def tail(t,a):
  u=math.cos(a);f=math.sin(a);radius=wave(t)**.59
  return(radius*9*u,48+5*t+radius*7*f,-gap-9-17*t),pigment(.12*clamp(f),.60*clamp(f),.91*(1-clamp(f)))
 mesh_part(species,'short bear tail','brush',20,22,tail,0)
 # Each hewn basalt growth is one closed irregular prism with rounded
 # chipped ridges, angled fracture top and an integral white mineral rim.
 # Cub: three tiny stumps. Adult: a broad ridge crest with shoulder pillars.
 def stone(cx,cy,cz,wide,depth,high,lean,phase):
  def sample(t,a):
   u=math.cos(a);f=math.sin(a)
   if t<.13: rad=t/.13
   elif t>.83:rad=(1-t)/.17
   else:rad=.96-.045*math.cos(2*PI*t+phase)
   rad=max(0,rad)**.24
   fac=(1-.10*math.cos(6*a+phase))*(1+.035*math.sin(3*a+phase))
   x=cx+lean*t+wide*u*rad*fac
   z=cz+depth*f*rad*fac
   y=cy+high*t+rad*(.16*high*u+.06*high*f)
   cap=clamp((t-.75)*9)
   edge=clamp((.87-t)*25)*clamp((t-.73)*20)
   vein=.25*(.5+.5*math.cos(6*a+phase))**8
   return(x,y,z),pigment(.94*edge,.95*cap*(1-edge)+vein*(1-cap),.9*(1-cap)*(1-vein))
  mesh_part(species,'basalt cliff growth','body',20,24,sample,0)
 if adult:
  # F150 adult has five staggered broad rock slabs like the ledges of
  # an escarpment, not a cluster of uniform upright cylindrical stumps.
  # Each is a closed asymmetric faceted mineral growth rooted in the hide.
  def slab(cx,cy,cz,wide,depth,high,lean,phase):
   def sample(t,a):
    u=math.cos(a);v=math.sin(a)
    # Tight bevel around a flattened irregular polygon, sloped cap.
    r=(min(t/.14,(1-t)/.15,1))**.38
    facet=math.cos(PI/5)/math.cos((a+phase+PI/5)%(2*PI/5)-PI/5)*(1+.11*math.sin(3*a+phase))
    sx=u*facet;sz=v*facet
    tilt=.34 if cx<=0 else -.27
    X=wide*sx;Z=depth*sz
    x=cx+lean*t+r*(X*math.cos(tilt)-Z*math.sin(tilt))
    z=cz+r*(X*math.sin(tilt)+Z*math.cos(tilt))+4*t
    y=cy+high*t+r*(8*sx+10.5*sz)
    # Native white stone edge confined to top and exposed broken ridge.
    cap=clamp((t-.72)*6);rim=clamp((t-.77)*25)*clamp((.90-t)*24)
    face=clamp((t-.40)*3)*clamp((sz+.68)*2)
    return(x,y,z),pigment(.42*rim,.97*max(cap,face)*(1-.55*rim),.95*(1-max(cap,face))*(1-.55*rim))
   mesh_part(species,'adult broad angular dorsal basalt slab','body',18,24,sample,0)
  for st in [(0,72,16,22,14,23,-2,.2),(-12,67,-1,22,16,24,-5,.9),(8,64,-18,22,16,22,2,1.6),(-9,58,-35,19,13,18,-2,2.2),(6,51,-47,13,9,16,2,1.0)]:slab(*st)
  # Three exposed broken-column shoulders per flank in a graduated
  # row as in the original front/rear; faceted hexagonal shafts.
  def column(cx,cy,cz,wide,depth,high,phase):
   def sample(t,a):
    u=math.cos(a);v=math.sin(a)
    r=(min(t/.12,(1-t)/.14,1))**.26
    # regular six-sided mineral profile with chipped asymmetric tip
    facet=math.cos(PI/6)/math.cos((a+phase+PI/6)%(PI/3)-PI/6)
    x=cx+wide*r*u*facet;z=cz+depth*r*v*facet
    y=cy+high*t+r*(2.8*u-1.9*v)
    cap=clamp((t-.78)*7);rim=clamp((t-.76)*25)*clamp((.94-t)*17)
    stripe=.30*clamp((math.cos(6*(a+phase))-.65)*5)
    return(x,y,z),pigment(.91*rim,.93*cap*(1-rim)+stripe*(1-cap),.93*(1-cap)*(1-stripe))
   mesh_part(species,'adult exposed broken basalt flank column','body',16,24,sample,0)
  for sign in (-1,1):
   for x,y,z,w,d,h,p in [(27,47,24,10,10,40,.16),(34,40,7,10,11,35,.40),(31,37,-9,8,9,29,.12)]:
    column(sign*x,y,z,w,d,h,p)
 else:
  for st in [(-17,59,5,10,10,23,-2,.5),(0,63,-3,10,11,26,1,1.4),(17,54,2,9,10,22,2,2)]:
   stone(*st)
scene['source']='Original Northstar MN_F150 cliff bear / approved source anatomy and active native pigment roles'
(out/'bear-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'bear-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))