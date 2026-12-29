"""Original Northstar shield-armored trilobites; native sculpt surfaces."""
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
 mats={'trilume':(7/31,12/31,13/31,1),'panoplite':(6/31,11/31,15/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'trilume':((27/31,22/31,12/31),(7/31,12/31,13/31)),'panoplite':((22/31,17/31,10/31),(6/31,11/31,15/31))};light,dark=pals[species];sums=[];parts_c=[];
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




for adult,species in enumerate(('trilume','panoplite')):
 oval(species,'living arthropod body below fused shell','body',(0,31,-4),(35+3*adult,21,49),lambda t,u,v:pigment(.03,.08,.99),22,28)
 # Pleura are each a real solid overlapping curved transverse plate,
 # with raised central axial lobe, lateral swept blade and dark seams.
 for k,(z,y,w) in enumerate([(18,48,46),(2,47,46),(-14,45,43),(-30,40,37),(-44,34,29)]):
  def pleuron(t,a,z=z,y=y,w=w,k=k):
   side=-math.cos(PI*t);r=wave(t)**.69;u=math.cos(a);v=math.sin(a)
   keel=math.exp(-(side/.24)**2)
   x=side*(w+adult*3)
   py=y-16*side*side+r*(12+8*keel+adult*2-2.6*math.exp(-((abs(side)-.3)/.10)**2))*v
   pz=z-16*side*side+r*(10+2*keel)*u+4*r*v
   seam=clamp(((-u-.57)*3.1))*clamp((v+.45)*2)
   furrow=clamp((.15-abs(abs(side)-.30))*11)*clamp((v+.1)*3)
   if adult:
    # Adult original wears distinct layered bronze plates with a
    # recessed axial seam and dark edges, not a smooth juvenile dome.
    rim=clamp((abs(u)-.73)*5.2)*clamp((v+.27)*3)
    channels=clamp((.12-abs(abs(side)-.34))*18)*clamp((v+.2)*4)
    swept=clamp((abs(side)-.30)*1.9)*clamp((v+.12)*2.3)
    # Taller crisp plate steps terminate into existing shell; no
    # overall extent change, and each of the five has own dark seam.
    pz-=2.2*r*clamp(v)*swept
    py-=2.4*r*channels+1.5*r*rim
    dark=max(.78*seam,.87*furrow,.98*rim,.96*channels,.40*swept*clamp(-u+.12))
    return(x,py,pz),pigment(.055*clamp(v)*(1-dark),.97*(1-dark),.96*dark)
   return(x,py,pz),pigment(.055*clamp(v),.96*(1-max(seam,furrow)),.96*max(seam,furrow))
  mesh_part(species,'overlapping three-lobed fossil shell pleuron','body',24,26,pleuron,0)
 # Head has a single dome with angular brow and real recessed mask.
 oval(species,'deep cephalon face mask','head',(0,43,36),(38+3*adult,19,23),lambda t,u,v:pigment(.02,.05,.97),22,26)
 def helmet(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.56
  w=(37+adult*5)*(1-.16*t)
  x=w*r*math.copysign(abs(u)**.68,u)
  crest=(1-abs(u))**3
  y=57-8*t+r*(12+10*crest+4*adult-2.8*math.exp(-((abs(u)-.49)/.12)**2))*math.copysign(abs(v)**.71,v)
  z=2+61*t
  seam=clamp((.16-abs(abs(u)-.49))*10)*clamp((v+.25)*2)
  lip=clamp((t-.78)*3)*clamp(-v+.35)
  if adult:
   # Angular stepped lateral helmet planes and deep recessed dark
   # front brow, same high central keel and exact face envelope.
   bevel=clamp((.48-abs(abs(u)-.52))*2.7)*clamp(v)*wave(t)*clamp((abs(u)-.20)*5)
   y-=2.1*bevel
   ridge=clamp((.12-abs(abs(u)-.50))*16)*clamp((v+.15)*4)
   front=clamp((t-.62)*3.8)*clamp((-v+.20)*3)
   dark=max(seam,lip,.94*ridge,.96*front)
   return(x,y,z),pigment(.08*clamp(v)*(1-dark),.97*(1-dark),.96*dark)
  return(x,y,z),pigment(.08*clamp(v),.97*(1-max(seam,lip)),.95*max(seam,lip))
 mesh_part(species,'single broad arched cephalon helmet with axial keel','head',32,38,helmet,0)
 for s in (-1,1):
  curve(species,'swept genal armor spine','head',24,22,lambda t,s=s:(s*(24+23*wave(t*.8)),58-20*t,40-89*t),lambda t:(11+3*adult)*(1-.71*t),lambda t:8*(1-.68*t),lambda t,u,v:pigment(.03,.94*clamp(v+.7),.96*clamp(-v+.3)))
  curve(species,'dorsal pygidial outer blade','body',22,20,lambda t,s=s:(s*(28-8*t),43-19*t,-9-(54+14*adult)*t),lambda t:10*(1-.78*t),lambda t:8*(1-.72*t),lambda t,u,v:pigment(.02,.95*clamp(v+.7),.92*clamp(-v+.32)))
  # The jaws have real under-head paired curved palps; adult's much
  # heavier articulation becomes its armored forward digging clamp.
  joint='left' if s<0 else 'right'
  if adult:
   curve(species,'muscular independent digging forearm',joint,22,24,lambda t,s=s:(s*(26+20*t),36-11*t,20+32*t),lambda t:14*(1-.3*t),lambda t:13*(1-.22*t),lambda t,u,v:pigment(.03,.88*clamp(v+.25),.96*clamp(.75-v)))
   for k in (-1,1):
    curve(species,'adult sculpted digging claw finger',joint,22,20,lambda t,s=s,k=k:(s*(41+k*9*wave(t)+3*t),25-11*t,44+28*t),lambda t:9*(1-.86*t),lambda t:6*(1-.72*t),lambda t,u,v:pigment(.03,.97*clamp(v+.8),.92*clamp(-v+.2)))
   curve(species,'mature brow crown spur','head',20,18,lambda t,s=s:(s*(19+15*t),64+10*t,35+12*t),lambda t:9*(1-.76*t),lambda t:6*(1-.68*t),lambda t,u,v:pigment(.04,.96*clamp(v+.6),.83*clamp(-v+.3)))
  else:
   curve(species,'juvenile tapered front digging palpal fin',joint,20,22,lambda t,s=s:(s*(20+26*t),36-26*t,29+17*t),lambda t:9*(1-.7*t),lambda t:8*(1-.64*t),lambda t,u,v:pigment(.04,.97*clamp(v+.7),.96*clamp(-v+.2)))
  for k,z in enumerate((14,-12,-32)):
   joint=('foot_' if k==0 else 'hind_')+('left' if s<0 else 'right')
   curve(species,'articulated segmented crawling limb',joint,19,18,lambda t,s=s,z=z:(s*(23+19*t),32-29*t,z+7*t),lambda t:9*(1-.43*t)*(1-.14*math.cos(4*PI*t)),lambda t:7*(1-.35*t),lambda t,u,v:pigment(.02,.94*clamp(v+.64),.96*clamp(-v+.2)))
  curve(species,'curved feeding mandible','jaw',20,20,lambda t,s=s:(s*(10+13*wave(t*.86)),33-12*t,45+18*t),lambda t:5.5*(1-.64*t),lambda t:4*(1-.6*t),lambda t,u,v:pigment(.05,.95*clamp(v+.7),.92*clamp(-v+.3)))
 oval(species,'independent ventral jaw hinge plate','jaw',(0,31,47),(21,7,12),lambda t,u,v:pigment(.04,.19,.95),16,22)
 curve(species,'tapered central pygidium tail fan','body',22,26,lambda t:(0,40-16*t,-26-44*t),lambda t:18*(1-.76*t),lambda t:9*(1-.61*t),lambda t,u,v:pigment(.05,.96*clamp(v+.7),.92*clamp(-v+.26)))
scene['source']='Original Minnesota Trilume and Panoplite fossil arthropods; exact approved gold stone and green/blue underside pigments, segmented armor and digging claws.'
(out/'trilobite-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'trilobite-family.blend').resolve()),compress=True)
for s in ('trilume','panoplite'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))
