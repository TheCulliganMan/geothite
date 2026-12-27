"""Original Northstar Lutebrisk icy lake cod; native sculpt surface."""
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
 mats={'lutebrisk':(11/31,20/31,25/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'lutebrisk':((29/31,27/31,12/31),(11/31,20/31,25/31))};light,dark=pals[species];sums=[];parts_c=[];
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




species='lutebrisk'
# Continuous full-length cod body broad around gills and narrowing to
# a distinct flexible tail stock. Native torso stripe is longitudinal,
# icy white with gold belly and thin cyan flank/fin borders.
def body(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.52
 x=5*(1-t)+r*(24+9*t)*u
 y=44+r*(23+5*t)*v
 z=-53+91*t
 stripe=clamp((.22-abs(v+.17+.17*math.sin(3*PI*t)))*7)
 gold=clamp((-.03-v)*1.9)*clamp((.8+.2*math.sin(t*15))*1.25)
 speck=clamp((math.cos(a*11+t*25)*math.cos(a*7-t*30)-.66)*2.4)*clamp(v+.4)*.30
 return(x,y,z),pigment(.96*(1-max(stripe,gold,speck)),.97*gold*(1-stripe),.97*max(stripe,speck))
mesh_part(species,'single longitudinal white lake cod body with golden belly','body',54,42,body,0)
# Cod's large blunt head and rounded jaw without a separate ball.
def skull(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.46
 x=r*(28-12*t)*math.copysign(abs(u)**.76,u)
 y=47-4*t+r*(24-15*t)*v
 z=11+47*t
 gill=clamp((.16-abs(t-.30-.08*v))*8)*clamp(abs(u)*1.4)
 gold=clamp((-.3-v)*2.3)*clamp((t-.15)*2)
 return(x,y,z),pigment(.98*(1-max(gill,gold)),.98*gold*(1-gill),.98*gill)
mesh_part(species,'blunt sculpted cod head and cheek gill seam','head',36,34,skull,0)
oval(species,'independently articulated lower golden cod jaw','jaw',(0,36,44),(16,8,16),lambda t,u,v:pigment(.35,.68,.04),20,26)
# Small tactile chin barbel is part of the moving jaw, not a floating
# ornament. Source sprite's subtle curled barb retained.
curve(species,'curled sensory chin barbel','jaw',22,18,lambda t:(10*t*t,34-16*wave(t*.8),54+4*t),lambda t:2.8*(1-.72*t),lambda t:2.4*(1-.69*t),lambda t,u,v:pigment(.07,.25,.95))
# A real gill cover and pectoral fin each side; native pectoral joint
# moves the broad ray fan, and the body retains its fixed gill lamina.
for s in (-1,1):
 curve(species,'swept blue gill cover crease','body',25,18,lambda t,s=s:(s*(21+8*wave(t)),63-37*t,21-7*wave(t)),lambda t:4.5*(1-.30*t),lambda t:3*(1-.23*t),lambda t,u,v:pigment(.31,.20,.86*clamp(-v+.6)))
 joint='foot_left' if s<0 else 'foot_right'
 def pectoral(t,a,s=s):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.57
  x=s*(13+40*t);y=47-34*t+r*(12*(1-.2*t))*u
  z=20-29*t+r*(10*(1-.22*t))*u+r*3*v
  ray=clamp((.16-abs(math.sin(u*10+t*2)))*5)*clamp(v+.5)
  edge=clamp((abs(u)-.63)*2.6)
  return(x,y,z),pigment(.96*(1-max(ray,edge)),.53*ray,.92*max(edge,ray))
 mesh_part(species,'independent pectoral ray fan','foot_left' if s<0 else 'foot_right',34,28,pectoral,0)
 # Pelvic fins lie lower along cod belly, not copies of pectorals.
 curve(species,'narrow golden pelvic stabilizer fin','body',20,20,lambda t,s=s:(s*(10+14*t),29-19*t,6-34*t),lambda t:7.7*(1-.55*t),lambda t:3.5*(1-.60*t),lambda t,u,v:pigment(.35,.88*clamp(v+.3),.82*clamp(-v+.3)))
 # Distinct curved side stripe lamina catches light from rear and front.
 curve(species,'golden lateral curved scale stripe','body',28,18,lambda t,s=s:(s*(26-8*t),44-8*t,16-58*t),lambda t:5.3*(1-.57*t),lambda t:3.0*(1-.48*t),lambda t,u,v:pigment(.13,.93,.07))
# Three separate cod dorsal fins, each closed solid thin fin with
# physically curved ridges and broad rounded leading edge.
for k in range(3):
 z=22-k*24;h=(30,24,19)[k]
 def sail(t,a,z=z,h=h,k=k):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.53
  x=5*k+r*(3.2+.5*math.cos(v*13+t*4))*(1-.35*t)*u
  y=57+h*t
  zz=z-15*t+r*(17-12*t)*v
  fan=clamp((.15-abs(math.sin(v*9+t*2)))*5)
  edge=clamp((t-.50)*3+(.4 if v<-.7 else 0))
  return(x,y,zz),pigment(.96*(1-max(fan*.25,edge)),.07*fan,.96*max(fan*.25,edge))
 mesh_part(species,'individual curved dorsal fin '+str(k+1),'body',26,28,sail,0)
# Tapered curved tail stock anchors both articulated native pivots.
curve(species,'sinuous flexible caudal tail stock','right',38,30,lambda t:(8+32*t,44+1*t,-25-36*t),lambda t:17*(1-.67*t),lambda t:18*(1-.66*t),lambda t,u,v:pigment(.96*(1-.32*clamp(-v)),.62*clamp(-v-.1),.46*clamp(v-.2)))
for s in (-1,1):
 def tailfin(t,a,s=s):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.32
  x=39+8*t+r*(3.1+.8*math.cos(v*14+t*5))*u
  y=45+s*(29*t+r*5.5*v)
  z=-59-28*t+r*(13-6*t)*v
  edge=clamp((t-.42)*2.5+max(0,abs(v)-.6)*1.8)
  fan=clamp((.14-abs(math.sin(v*12+t*3)))*4.5)
  return(x,y,z),pigment(.97*(1-max(edge,fan*.45)),.12*fan,.98*max(edge,fan*.45))
 mesh_part(species,'individual forked caudal fin lobe','right_tip',30,28,tailfin,0)
oval(species,'caudal web root','right_tip',(39,45,-60),(7.5,9,8),lambda t,u,v:pigment(.81,.04,.2),16,22)
scene['source']='Original Northstar Lutebrisk ice cod with approved pale body, golden belly, cyan gills and fins, three dorsal fins, live jaws, pectorals and caudal fork.'
(out/'lutebrisk.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'lutebrisk.blend').resolve()),compress=True)
print(species,sum(len(p['positions'])for p in parts))
