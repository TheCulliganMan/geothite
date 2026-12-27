"""Original Northstar F045 Kettlurk current guardian, native Blender anatomy."""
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
 mats={'kettlurk':(.224,.224,.647,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'kettlurk':((.388,.808,.937),(.224,.224,.647))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def smooth(lo,hi,x):
 t=clamp((x-lo)/(hi-lo));return t*t*(3-2*t)
def current(name,joint,rows,sides,center,width,depth,rib=.42):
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
  u=math.cos(a);f=math.sin(a)
  p,lateral,normal=frames[round(t*rows)]
  # Sculpt longitudinal current ribs into the supple water ribbon;
  # white highlights are physically part of the flowing surface.
  r=wave(t)**.38;crest=(.5+.5*math.cos(3*a-3.4*t))**6
  point=p+lateral*(r*width(t)*u)+normal*(r*depth(t)*f*(1+.12*crest))
  # Two continuous crest ribbons follow the cross-section's real twist.
  # Keep approved opaque white as foam, the cyan body and broad indigo
  # channel as distinct native pigments, not specular lighting or decals.
  phase=2.2*t+1.7*rib
  ridge=math.cos(2*a-phase)
  foam=smooth(.46,.93,ridge)*(.72+.28*wave(t))
  if 'finger' in name:foam*=.78
  trough=-math.cos(a+.8*phase)
  dark=.98*smooth(-.02,.63,trough)
  return tuple(point),pigment(.97*foam,.98*(1-foam)*(1-dark),.98*(1-foam)*dark)
 mesh_part('kettlurk',name,joint,rows,sides,sample,0)
# Thick crossing current pieces: broad open ring, real three-dimensional
# torsion and lower hooked basin. Each side leaves x > 6 in the opening.
for side in (-1,1):
 def loop(t):
  return(side*(10+28*wave(t)**.72+3*math.sin(2*PI*t)),14+65*t,side*(18*math.sin(2*PI*t)+3))
 current('interwoven current','body',40,32,loop,lambda t:11+6*wave(t),lambda t:11+3*wave(t),side*.45)
# A wider dramatic shoulder surge crosses above the aperture, joining
# shoulder width of seventy units. This is source-defining anatomy.
def shoulder(t):
 return(-39+78*t,73+11*wave(t)+5*math.sin(2*PI*t),3+14*math.sin(PI*t))
current('transverse shoulder surge','body',36,32,shoulder,lambda t:12+8*wave(t),lambda t:9+4*wave(t))
# Narrow faceted beak-like facial mask tapering toward the lower nose.
def mask(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.52
 x=12.5*r*u*(.48+.58*t)
 y=77+29*t+r*2.1*f*u
 z=3+5*t+r*(11+8*wave(t))*f+5*(1-t)**2
 # Broad pale ridges framing the eyes and a dark indigo recess below
 # the angular forehead are in the approved portrait, not new anatomy.
 crease=clamp(1-3.5*abs(abs(u)-.53))*smooth(.02,.52,f)
 depth=smooth(-.08,.65,-f)
 return(x,y,z),pigment(.97*crease,.98*(1-crease)*(1-depth),.98*(1-crease)*depth)
mesh_part('kettlurk','angular water mask','head',36,36,mask,0)
for side,arm,tip,crest,foot in [(-1,'left','tip_left','crest','foot_left'),(1,'right','tip_right','crest_right','foot_right')]:
 # Low swept curved blades, not long straight ears.
 def horn(t):
  return(side*(4+17*t+6*wave(t)),96+12*t+7*wave(t),13-38*t)
 current('swept horn',crest,34,28,horn,lambda t:6+4*wave(t),lambda t:5+3*wave(t),side*.30)
 # Large shouldered flowing arm, broad middle and wrist, swept in space.
 def upper(t):
  return(side*(24+17*t+4*wave(t)),75-21*t,6+12*t+6*wave(t))
 current('upper current arm',arm,30,28,upper,lambda t:11+4*wave(t),lambda t:10+3*wave(t),side*.4)
 def palm(t):
  return(side*(38+12*t+5*wave(t)),58-31*t,14+10*t+5*wave(t))
 current('webbed palm',tip,32,28,palm,lambda t:12+3*wave(t),lambda t:8+3*wave(t),side*.44)
 # Three integrated recurving tapered fingers. Large roots enter palm,
 # actual gaps between claw tips; their owner is the same animated hand.
 for i in (-1,0,1):
  def finger(t,i=i):
   return(side*(50+8*t+4*wave(t))+i*(7+7*t),32-24*t-3*wave(t)+3*abs(i),22+12*wave(t)-7*t+2*i)
  current('curved web finger',tip,22,22,finger,lambda t:7-2*t,lambda t:5.8-2*t,side*.35)
 def lower(t):
  return(side*(15+10*t+6*wave(t)),29-21*t,2+15*t)
 current('lower current leg',foot,30,28,lower,lambda t:11+4*wave(t),lambda t:11+4*wave(t),side*.3)
 # The feet are sculpted foaming flares with multiple low prongs,
 # not suspended oval pads. Entire sole rests on the native floor.
 def foot_mesh(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.55
  x=side*(18+10*t)+r*(12+7*t)*u
  y=9-6*t+r*(5+3*(1-t))*f
  z=1+29*t+3*r*math.cos(3*PI*u)
  crest=clamp(1-3.5*abs(abs(u)-.52))*smooth(.22,.54,t)
  white=smooth(.10,.62,f)*crest
  dark=smooth(-.04,.60,-f)
  return(x,y,z),pigment(.95*white,.97*(1-white)*(1-dark),.97*(1-white)*dark)
 mesh_part('kettlurk','braced water foot',foot,30,32,foot_mesh,0)
 for i in (-1,1):
  def splash(t,i=i):
   return(side*(22+11*t)+i*8*t,6+16*wave(t)-4*t,9+16*t+3*i)
  current('foaming foot spur',foot,20,20,splash,lambda t:4+2*wave(t),lambda t:4,side*.35)
scene['source']='Original Northstar F045 Kettlurk current guardian / approved refined front and back silhouette'
(out/'kettlurk-guardian.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'kettlurk-guardian.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))