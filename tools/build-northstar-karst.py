"""Original Minnesota Driftless karst family Driptip, Sinknook and Karstalker; native sculpt surfaces."""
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
 mats={'driptip':(12/31,10/31,12/31,1),'sinknook':(10/31,8/31,12/31,1),'karstalker':(8/31,7/31,11/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'driptip':((27/31,25/31,19/31),(12/31,10/31,12/31)),'sinknook':((25/31,23/31,16/31),(10/31,8/31,12/31)),'karstalker':((28/31,26/31,20/31),(8/31,7/31,11/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def curve(species,name,joint,rows,sides,center,width,depth,colour):
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=Vector(center(t));d=(Vector(center(min(1,t+.001)))-Vector(center(max(0,t-.001)))).normalized()
  if prev is None:
   lateral=d.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=d.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(d)@lateral;lateral=(lateral-d*lateral.dot(d)).normalized()
  normal=lateral.cross(d).normalized()
  frames.append((p,lateral.copy(),normal));prev=d
 def sample(t,a):
  u=math.cos(a);f=math.sin(a);p,lateral,normal=frames[round(t*rows)]
  r=wave(t)**.48
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)



def sq(v,p=.68):
 return math.copysign(abs(v)**p,v)

def ledge(species,name,joint,center,rx,rz,h,slope=0,phase=0,rows=24,sides=40,shade=.0):
 """Closed sculpted limestone ledge: physical eroded bedding grooves,
    angular edges, irregular fracture planes and coherent layered pigment."""
 def p(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.26
  fracture=.5+.5*math.cos(7*a+phase+.7*t)
  flake=(.5+.5*math.cos(4*a-.6*phase))**7
  beds=(.5+.5*math.cos(t*PI*7+u*.6))**8
  radial=r*(1+.105*math.sin(5*a+phase)-.14*flake-.065*beds)
  x=center[0]+rx*radial*sq(u,.48)
  z=center[2]+rz*radial*sq(v,.54)
  y=center[1]+h*(t-.5)+slope*radial*sq(v)+r*(3.2*math.sin(3*a+phase)-3.0*flake+1.9*u)
  shadow=clamp((.38-t)*3.7+(.80 if shade else .72)*beds+.32*fracture+shade)
  gleam=clamp((t-.73)*3.1)*clamp((v+.3)*1.8)*(1-shade)
  if species=='driptip' and name=='broad asymmetric dripstone lip':
   # Individual hard chipped teeth in the front edge of the juvenile's
   # limestone ledge. The exact outer plot silhouette and head width
   # are retained; the irregular brow is cut vertically into real stone.
   chipped=(.5+.5*math.cos(5*a+.55))**5
   notch=(.5+.5*math.cos(7*a-.71))**8
   y-=r*max(0,v)*(1-t)*(8.8*chipped-2.3*notch)
   y+=r*t*1.65*notch*(.3+.7*abs(u))
   shadow=max(shadow,.92*clamp((.52-t)*3.6)*max(0,v)*(.65+.35*chipped))
   gleam=max(gleam,.45*chipped*clamp((t-.56)*3.4))
  if species=='driptip' and name=='compact narrow hinged lower stone lip':
   # Leave a readable dark cave window below the upper stone; the
   # lower shelf remains on the exact jaw rig, not a human-like smile.
   y-=2.8
   shadow=max(shadow,.35*max(0,-v))
  return(x,y,z),pigment(.62*gleam,.97*clamp((1-shadow)*(1-gleam)),(.40 if shade>.9 else .96)*shadow*(1-gleam))
 mesh_part(species,name,joint,rows,sides,p,0)

def tooth(species,name,joint,x,y,z,h,rx,rz,down=True,phase=0):
 def p(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.20*(1-.40*t);fracture=1+.065*math.cos(5*a+phase)
  xx=x+rx*r*sq(u,.38)*fracture+1.6*t
  yy=y+(-1 if down else 1)*h*t
  zz=z+rz*r*sq(v,.39)*fracture+2.3*t
  edge=clamp((v+.05)*2.6);bed=clamp(1-10*abs(t-.34))
  return(xx,yy,zz),pigment(.66*edge,.97*(1-edge)*clamp(1-.52*bed),.83*bed*(1-edge))
 mesh_part(species,name,joint,16,18,p,0)

for stage,species in enumerate(('driptip','sinknook','karstalker')):
 adult=stage==2;small=stage==0
 width=(24,36,44)[stage];length=(29,40,43)[stage]
 # Low fused stone torso, not a living reptile or synthetic joint sphere.
 ledge(species,'irregular fused limestone torso and dark foundation','body',(0,25,-8),width-3,length-3,30 if adult else 25,phase=.23,rows=22,sides=34,shade=.40)
 if small:
  # The pale drip-built cone projects into a real broad uneven lip.
  def crown(t,a):
   u=math.cos(a);v=math.sin(a);r=wave(t)**.35*(1-.72*t)
   fracture=clamp((.5+.5*math.cos(6*a))**6)
   # Sloping eroded bedding planes are cut into the actual dripstone
   # volume. The broad original lip, apex and exact deep rear extent
   # remain stable across the closed irregular conical shape.
   first=clamp(1-20*abs(t-(.27+.075*u-.035*v)))
   second=clamp(1-18*abs(t-(.57-.060*u+.045*v)))
   seam=max(first,.86*second)
   chip=fracture*(.5+.5*math.cos(PI*t*5+.8))**5
   x=(7*t+34*r*sq(u,.39)*(1-.16*fracture))*(1-.115*seam)+1.7*r*chip*u
   z0=-12*t+37*r*sq(v,.49 if v<0 else .33)
   z=z0*(1-.10*seam*clamp((z0+28)*.18))+r*chip*1.2*v
   if z0< -28.:z=z0
   y=34+48*t+4.2*r*v+r*(1-t)*(2.4*chip-1.8*seam)
   # The bright asymmetric mineral face is segmented by real dark
   # incised bands and fractured planes instead of two smooth circles.
   side_shadow=clamp((u+.04-.30*t)*2.7)
   light=clamp(.68+.33*t+.12*max(0,v)-.82*seam-.24*chip-.43*side_shadow)
   glint=clamp((-.12-u+.22*t)*2.5)*clamp((v+.4)*1.6)
   white=.80*clamp(t+.18)*light*glint
   return(x,y,z),pigment(white,.96*light*(1-white),.96*(1-light))
  mesh_part(species,'blunt dripstone crown and overhang','head',28,40,crown,0)
  ledge(species,'broad asymmetric dripstone lip','head',(0,43,6),34,34,14,phase=.7,rows=22,sides=40)
 else:
  # Longer shelf head in stage two; vast sloping mature cave roof.
  # The aperture is genuinely empty in front of the back throat.
  cy=47 if not adult else 76;front=9 if not adult else 18
  ledge(species,'continuous overhanging upper limestone shelf','head',(0,cy,front),width+8,43 if not adult else 53,18 if not adult else 21,4 if not adult else 15,phase=.3,rows=26,sides=36)
  ledge(species,'fractured crown bedding plane','head',(5,cy+10,front-8),width*.88,37 if not adult else 42,13 if not adult else 15,4 if not adult else 12,phase=1.25,rows=24,sides=38)
  ledge(species,'recessed dark underside of the shelf','head',(0,cy-7,front+8),width+1,36 if not adult else 44,8,3 if not adult else 8,phase=1.0,rows=18,sides=34,shade=.72)
  # Rear dark bluff grows away from the mouth, preserving a real open slit.
  if adult:
   ledge(species,'low rear stratified bluff shoulder','body',(0,46,-25),width,34,28,-5,phase=1.67,rows=24,sides=38)
   ledge(species,'raised rear limestone bluff crest','body',(0,58,-24),width-8,26,18,-4,phase=.94,rows=20,sides=34)
  else:
   ledge(species,'low folded limestone shoulder','body',(0,34,-18),width-3,29,14,-2,phase=1.12,rows=18,sides=34)
 # Distinct dark recessed face; mature throat stays far BEHIND upper and
 # lower jaw tips so the large opening is actual negative space.
 face_y=26 if small else (29 if not adult else 43)
 face_z=27 if small else (28 if not adult else 36)
 ledge(species,'deep rear shadowed face cavity','head',(0,face_y,face_z),21 if not adult else 27,15 if not adult else 16,22 if not adult else 39,phase=.65,rows=24,sides=34,shade=.97)
 if adult:
  ledge(species,'massive independent lower limestone slab','jaw',(0,17,43),width-1,35,14,1.5,phase=1.7,rows=26,sides=40)
  ledge(species,'dark inset lower jaw bed','jaw',(0,23,46),width-7,28,5,1.8,phase=.8,rows=18,sides=34,shade=.96)
  for k,x in enumerate((-25,0,25)):
   tooth(species,'upper pendant cave-column tooth','head',x,72,54-4*abs(k-1),30 if k==1 else 24,9,10,True,k*.6)
   tooth(species,'lower rising cave-column tooth','jaw',x,22,60-5*abs(k-1),23 if k==1 else 18,9,9,False,k*.6)
  # Two chunky brace hooks frame the cave but leave its dark aperture open.
  for side,joint in [(-1,'left'),(1,'right')]:
   def brace(t,side=side):
    return(side*(30+19*wave(t)-2*t),30+29*wave(t)+14*t,10+41*t)
   curve(species,'arched hooked front stone brace',joint,22,22,brace,lambda t:15-5*t,lambda t:13-5*t,lambda t,u,v:pigment(.35*clamp(v),.91*clamp(.86-.45*v),.83*clamp(-v)),)
   def hook(t,side=side):
    return(side*(47-13*t),56-13*t,36+18*t)
   curve(species,'hooked limestone brace tip',joint,18,22,hook,lambda t:13-8*t,lambda t:10-6*t,lambda t,u,v:pigment(.64*clamp(t+.1),.96*(1-clamp(t+.1)),.25*clamp(-v)))
 else:
  ledge(species,'compact narrow hinged lower stone lip','jaw',(0,20,face_z+9),20 if small else 29,17 if small else 24,8 if small else 9,phase=1.34,rows=20,sides=30)
  if not small:
   for side in [-1,1]:
    tooth(species,'short overhanging cave-window tooth','head',side*25,42,38,13,7,7,True,side*.3)
 # Two pebble feet become four stone pillars in the mature stages.
 for side in [-1,1]:
  for fore,joint in [(True,'foot_left' if side<0 else 'foot_right'),(False,'hind_left' if side<0 else 'hind_right')]:
   if small and not fore:continue
   x=side*(18 if small else width-7);z=21 if fore else -30;y=11 if small else 14
   def pillar(t,a,x=x,z=z,y=y):
    u=math.cos(a);v=math.sin(a);r=wave(t)**.38*(1-.12*t)
    jag=1+.08*math.cos(5*a+.6*t)
    return(x+r*(11 if small else 13)*sq(u)*jag,2+(24 if small else 34)*t,z+r*(13 if small else 15)*sq(v)*jag),pigment(.30*clamp(v),.96*clamp(.46+.35*v+.22*(1-t)),.89*clamp(.47-.35*v+.15*t))
   mesh_part(species,'stone pillar weight-bearing limb',joint,18,22,pillar,0)
   ledge(species,'stable individual stone foot',joint,(x,6,z+5),12 if small else 15,14 if small else 17,10,phase=.8,rows=16,sides=20)
   if adult:
    ledge(species,'layered lateral shoulder buttress','body',(side*(width-3),36,z-4),13,19,18,phase=side*.4,rows=20,sides=28)
scene['source']='Original Minnesota Driftless karst family: coherent pale rock ledges, true shadowed cave jaw, native articulated limestone anatomy.'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from karstalker_ledge import apply_karstalker_ledge
apply_karstalker_ledge(parts)
# Exported mesh and editable preview share the same exact adult sculpture.
for ob,part in zip(coll.objects,parts):
 assert ob['native_species']==part['species'] and ob['native_part']==part['name']
 if part['species']=='karstalker':
  assert len(ob.data.vertices)==len(part['positions'])
  for i,(v,w) in enumerate(zip(part['positions'],part['pigments'])):
   ob.data.vertices[i].co=xyz(v)
   ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
  ob.data.update()
(out/'karst-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'karst-family.blend').resolve()),compress=True)
print('KARST_PARTS',len(parts),'vertices',sum(len(p['positions'])for p in parts))

