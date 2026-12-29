"""Original Nibbin, Cacheek and Furrowbank source sculpts. Native ink weights, editable closed meshes and existing creature joints."""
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
 # Studio-only materials use exact selected native RGB555 pigments.
 words={'nibbin':(11931,5388),'cacheek':(9782,8423),'furrowbank':(10839,5320)}
 def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
 light,dark=map(rgb,words[species]);mat=bpy.data.materials.new(label);mat.diffuse_color=(*light,1);mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
 channels=[]
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);channels.append(scale.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(channels[0],add.inputs[0]);links.new(channels[1],add.inputs[1])
 add2=nodes.new('ShaderNodeVectorMath');add2.operation='ADD';links.new(add.outputs['Vector'],add2.inputs[0]);links.new(channels[2],add2.inputs[1]);links.new(add2.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)

from mathutils import Vector
def clamp(v):return max(0.,min(1.,v))
def wave(t):return max(0.,math.sin(PI*t))
def smoothstep(v):v=clamp(v);return v*v*(3-2*v)
def curve(species,name,joint,rows,sides,control,width,depth,colour):
 # Piecewise smooth Catmull-Rom path and parallel transported transverse frame.
 control=[Vector(p) for p in control]
 def center(t):
  x=clamp(t)*(len(control)-1);i=min(len(control)-2,int(x));u=x-i
  a,b,c,d=control[max(i-1,0)],control[i],control[i+1],control[min(i+2,len(control)-1)]
  return .5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=center(t);tangent=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
  if prev is None:
   lateral=tangent.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized();frames.append((p,lateral.copy(),normal));prev=tangent
 def sample(t,a):
  p,lateral,normal=frames[round(t*rows)];u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  r*=1+.025*(.5+.5*math.cos(8*a+13*t))**3
  if species=='nibbin' and name=='continuous curled striped brush':
   # Juvenile brush softly scallops into three groups of gathered fur,
   # not a mathematically uniform bent tube.
   r*=1+.075*(.5+.5*math.cos(5*a+4*t))**4
  q=p+r*(width(t)*u*lateral+depth(t)*f*normal)
  if species=='nibbin' and name=='continuous curled striped brush':
   # Preserve source neutral x/z envelope about the actual tail root.
   if q.x>0:q.x*=65.04261/67.05758
   if q.z<-14:q.z=-14+(q.z+14)*36.18303/36.61647
  return tuple(q),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

for stage,species in enumerate(('nibbin','cacheek','furrowbank')):
 gap=(0,20,30)[stage];upright=stage==0;adult=stage==2
 # A single anatomically continuous trunk. Nibbin stands on its rear legs,
 # Cacheek and Furrowbank carry progressively larger shell surfaces on
 # four paws. White belly and ochre seed cheeks remain original four inks.
 if upright:
  def torso(t,a):
   x,f=math.cos(a),math.sin(a);r=wave(t)**.58
   waist=1-.18*math.exp(-((t-.65)/.17)**2);belly=math.exp(-((t-.34)/.27)**2)
   p=(x*r*(23+4*belly)*waist,4+62*t,-1+5*t+f*r*(20+5*belly))
   pale=smoothstep((f-.18)*4)*smoothstep((.78-t)*5)
   # The original juvenile rear is ochre with a narrow dark dorsal
   # stripe, extending from the skull toward its curled brush.
   stripe=smoothstep((.43-abs(x))*8)*smoothstep((-f-.08)*4)*smoothstep((t-.12)*5)
   return p,pigment(.92*pale,.95*(1-pale)*(1-stripe),.72*stripe*(1-pale))
  mesh_part(species,'continuous seed-belly and shoulders','body',32,32,torso,0)
 else:
  def torso(t,a):
   x,f=math.cos(a),math.sin(a);r=wave(t)**.52
   shoulder=math.exp(-((t-.72)/.20)**2)
   p=(x*r*(29+6*adult+4*shoulder),34+8*shoulder+f*r*(22+4*adult),-gap-22+(2*gap+48)*t)
   belly=smoothstep((-f-.18)*3)
   return p,pigment(.88*belly,.42*(1-belly),.55*(1-belly))
  mesh_part(species,'low continuous shoulder-to-haunch torso','body',36,32,torso,0)
 # Skull integrates paired storage cheeks into the same continuous skin,
 # avoiding three stacked balls. Brow is tapered back from the muzzle,
 # ears and native dynamic pupil/lid remain at their established positions.
 cy=67 if upright else 51;cz=11 if upright else gap+10
 def skull(t,a):
  x,f=math.cos(a),math.sin(a);r=wave(t)**.57
  cheek=math.exp(-((t-.34)/.18)**2)*smoothstep((f+.42)*3)
  tuft=(.5+.5*math.cos(8*a+4*t))**5*cheek
  brow=math.exp(-((t-.65)/.24)**2)
  xx=x*r*(25+(7 if upright else 15+3*adult)*cheek+2*adult+1.2*tuft)
  yy=cy-24+48*t
  zz=cz+f*r*(22+(5 if upright else 7)*cheek)-3*brow-1.1*tuft
  pale=smoothstep((f-.20)*3)*smoothstep((.50-t)*5)
  light=smoothstep((abs(x)-.14)*5)*smoothstep((.80-t)*4)
  if upright:
   # Broader cream cheek and authentic dark narrow head stripe,
   # including the visible rear neck. No new markings on evolutions.
   pale=max(pale,.95*smoothstep((f-.03)*5)*smoothstep((.57-t)*5)*smoothstep((abs(x)-.12)*5))
   back=smoothstep((-f-.06)*5)*smoothstep((.48-abs(x))*7)*smoothstep((t-.14)*5)
   top=smoothstep((.29-abs(x))*9)*smoothstep((t-.57)*5)
   stripe=max(back,top)
   return (xx,yy,zz),pigment(.95*pale,.94*(1-pale)*(1-stripe),.74*stripe*(1-pale))
  return (xx,yy,zz),pigment(.85*pale,.93*light*(1-pale),.94*(1-light)*(1-pale))
 mesh_part(species,'sculpted seed cheek skull and brow','head',36,32,skull,0)
 # Short pointed ears, actual stage proportions and inner concave pigment.
 for side in (-1,1):
  def ear(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**.62*(1-.56*t)
   root_y=77 if upright else 66; root_z=5 if upright else gap+4
   bx=side*((18 if upright else 13)+5*t)
   p=(bx+r*8*u,root_y+(24 if upright else 21)*t+r*6*u,root_z+r*6*f-2*t)
   hollow=smoothstep((f-.15)*4)*smoothstep((.8-t)*5)
   return p,pigment(.04*hollow,.92*(1-hollow),.93*hollow)
  mesh_part(species,'pointed folded ear','head',20,22,ear,0)
  if upright:
   def hindleg(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.58
    p=(side*(16+4*t)+r*12*u,24-16*t,-7+12*t+r*15*f)
    return p,pigment(.12*smoothstep(f),.46*smoothstep(f),.90*(1-smoothstep(f)))
   mesh_part(species,'seated hind quarter','foot_left' if side<0 else 'foot_right',22,24,hindleg,0)
   def paw(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.56
    p=(side*19+11*r*u,6+6*r*f,-6+24*t)
    return p,pigment(.92*smoothstep((f+.15)*2),.20, .82*(1-smoothstep((f+.15)*2)))
   mesh_part(species,'ivory seedling toe pad','foot_left' if side<0 else 'foot_right',20,20,paw,0)
   curve(species,'seed grasping forearm','left' if side<0 else 'right',22,22,[(side*12,45,12),(side*18,40,21),(side*9,36,32)],lambda t:9-3*t,lambda t:8-2*t,lambda t,u,f:pigment(.76*smoothstep(t-.36)*2,.72*(1-t),.82*t))
  else:
   for joint,z0,isfront in [('foot_left' if side<0 else 'foot_right',gap,True),('hind_left' if side<0 else 'hind_right',-gap,False)]:
    x0=side*(26+3*adult)
    def leg(t,a):
     u,f=math.cos(a),math.sin(a);r=wave(t)**.50
     muscle=math.exp(-((t-.38)/.25)**2)
     p=(x0+side*4*t+r*(14+4*muscle-6*t)*u,47-36*t,z0+(8 if isfront else -4)*t+r*(13+3*muscle-3*t)*f)
     pale=smoothstep((f-.12)*3)*smoothstep((.65-t)*3)
     return p,pigment(0,.91*pale,.92*(1-pale))
    mesh_part(species,'articulated digging forequarter' if isfront else 'planted hind haunch',joint,26,24,leg,0)
    def paw(t,a):
     u,f=math.cos(a),math.sin(a);r=wave(t)**.56
     p=(x0+side*4+r*(13+adult)*u,8+8*r*f,z0-4+22*t)
     return p,pigment(.09*smoothstep(f),.28*smoothstep(f),.94-.25*smoothstep(f))
    mesh_part(species,'broad grounded digging paw',joint,22,22,paw,0)
    if isfront:
     for claw in (-1,0,1):
      def talon(t,a):
       u,f=math.cos(a),math.sin(a);r=wave(t)**.52
       p=(x0+side*4+claw*8+r*4.2*u,15-13*t+r*3.8*f,z0+14+(21 if adult else 17)*t)
       return p,pigment(.96,.02,.015)
      mesh_part(species,'long ivory digging claw',joint,18,18,talon,0)
 # True long curved striped brush tail. Keep the original open curl on
 # Nibbin and Furrowbank; the middle stage retains its tucked small brush.
 if upright:
  path=[(0,23,-14),(18,30,-26),(40,38,-34),(50,56,-37),(42,75,-39),(26,77,-40),(17,63,-35)]
  width=lambda t:8.5+8.5*wave(t)
  depth=lambda t:7.5+5*wave(t)
 elif adult:
  path=[(0,35,-32),(13,42,-51),(28,63,-67),(22,84,-75),(4,91,-76),(-5,78,-68)]
  width=lambda t:12+5*wave(t)
  depth=lambda t:11+4*wave(t)
 else:
  path=[(0,35,-22),(9,32,-35),(20,38,-48),(23,48,-44)]
  width=lambda t:7+3*wave(t)
  depth=lambda t:7+2*wave(t)
 def tailpaint(t,u,f):
  border=smoothstep((.51-abs(u))*11)
  band=smoothstep((.7*math.cos(5*PI*t)+.15)*4)
  dark=max(border, .44*band)
  if upright:
   # Dark inside of the curled brush and clean ochre outer rim.
   central=smoothstep((.60-abs(u))*9)
   dark=max(central,.20*band)
   return pigment(.02*smoothstep(f),.96*(1-dark),.68*dark)
  return pigment(.02*smoothstep(f),.96*(1-dark),.94*dark)
 curve(species,'continuous curled striped brush','brush',42,28,path,width,depth,tailpaint)
 # Cacheek has one blue-gray cache shell with paired gold disks; Furrowbank
 # replaces it with three broad overlapping golden arch bands and dark rims.
 if stage==1:
  def carapace(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**.40
   xx=37*r*u;yy=49+29*r*f;zz=-39+72*t
   # Side disks follow the actual curved shell surface rather than floating panels.
   disk=smoothstep((.37-math.sqrt(((t-.50)*1.55)**2+((abs(u)-.92)*1.9)**2))*20)
   disk*=smoothstep((f+.55)*5)
   ridge=.10*(.5+.5*math.cos(10*t+5*u))**4
   return (xx,yy,zz),pigment(.025*disk,.98*disk,.95*(1-disk-ridge))
  mesh_part(species,'contoured cache shell with paired gold cheek-disks','body',42,36,carapace,0)
 elif adult:
  for band,z0 in enumerate((-25,-6,13)):
   def armor(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.34
    edge=smoothstep((.31-t)*12)+smoothstep((t-.67)*12);edge=clamp(edge)
    p=(u*r*(36+band*1.4),48+32*r*f, z0-17+34*t-6*r*f)
    honey=smoothstep((.95-abs(u))*4.0)*smoothstep((f+.55)*3.0)
    return p,pigment(.02*(1-edge),.98*(1-edge)*(.43+.57*honey),.97*edge+.47*(1-edge)*(1-honey))
   mesh_part(species,'broad curved overlapping armor band','body',28,32,armor,0)

scene['source']='Original Minnesota seed-cheek family. Runtime bank pigment weights, separate animated native eyes/nostrils/whiskers; no copied commercial sprite or geometry.'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from furrowbank_armor import apply_furrowbank_armor
apply_furrowbank_armor(parts)
# Keep actual exported adult shell and editable Blender preview identical.
for ob,p in zip((o for o in coll.objects if o['native_species']=='furrowbank'),
                (p for p in parts if p['species']=='furrowbank')):
 assert ob['native_part']==p['name'] and ob['native_joint']==p['joint']
 for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
  ob.data.vertices[i].co=xyz(v)
  ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
 ob.data.update()
(out/'seed-cheek-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'seed-cheek-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
