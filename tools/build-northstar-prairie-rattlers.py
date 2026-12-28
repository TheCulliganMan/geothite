"""Original Northstar prairie rattlesnakes; native sculpt surfaces."""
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
 mats={'hushiss':(11/31,8/31,10/31,1),'castanake':(10/31,7/31,8/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'hushiss':((23/31,23/31,21/31),(11/31,8/31,10/31)),'castanake':((28/31,19/31,9/31),(10/31,7/31,8/31))};light,dark=pals[species];sums=[];parts_c=[];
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




def path(points,t):
 n=len(points)-1;i=min(n-1,int(t*n));u=t*n-i
 a,b,c,d=[Vector(points[max(0,min(n,k))]) for k in (i-1,i,i+1,i+2)]
 return tuple(.5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u))
for adult,species in enumerate(('hushiss','castanake')):
 r=10+adult*3
 # Genuine winding body, not independent balls; broad rear belly lying
 # low to ground and a raised S-shaped neck, as in the approved sprite.
 line=[(21,r,-25),(5,r,-34),(-23,r+1,-26),(-35,r+2,-3),(-24,r+1,18),(-6,r,14),(2,17,11),(-3,34,14),(0,56,22)]
 def trunk(t):return path(line,t)
 def skin(t,u,v):
  # The alternating dorsal saddle pattern follows the sinuous anatomy,
  # with pale ventral shield and dark-edged lozenges.
  saddle=clamp((math.cos(2*PI*(5.2*t+0.27*abs(u)))-.18)*2.5)
  scale=.025*(.5+.5*math.cos(2*PI*(44*t+2.8*u)))
  saddle=clamp(saddle+scale)
  belly=clamp((-v-.31)*2.5)*clamp((t-.38)*2.4)
  return pigment(.96*belly,.98*(1-belly)*(1-saddle),.95*(1-belly)*saddle)
 curve(species,'continuous sinuous prairie serpent body','body',128,38,trunk,lambda t:(r+3)*(1-.16*t)/max(.44,wave(t)**.48),lambda t:r*(1-.12*t)/max(.44,wave(t)**.48),skin)
 for k in range(5):
  t=.71+k*.047
  x,y,z=trunk(t)
  # Thin convex plates sit embedded into pale underside of upright neck.
  oval(species,'overlapping ventral throat shield','body',(x,y,z+r*.74),(r*.76,2.3,3.7),lambda q,u,v:pigment(.81,.17,.06),10,18)
 # Flattened arrowhead skull and live independently moving mouth.
 def skull(t,a):
  u=math.cos(a);v=math.sin(a);w=wave(t)**.46
  x=w*(r+9+adult*6)*(1-.38*t)*u
  y=57-4*t+w*(12+adult*2.5)*(1-.18*t)*math.copysign(abs(v)**.76,v)
  z=10+43*t
  mask=clamp((.3-abs(abs(u)-.6+.4*t))*4)*clamp((v+.3)*2)
  return(x,y,z),pigment(.08*clamp(-v),.97*(1-mask),.94*mask)
 mesh_part(species,'continuous wedge-shaped viper skull','head',32,28,skull,0)
 oval(species,'broad articulated lower jaw','jaw',(0,48,35),(r+5,5.5,17),lambda t,u,v:pigment(.68*clamp(-v+.5),.85*clamp(v+.4),.13),22,26)
 if not adult:
  curve(species,'forked sensory tongue base','jaw',14,12,lambda t:(0,48-3*t,45+13*t),lambda t:2.2,lambda t:1.4,lambda t,u,v:pigment(0,0,.99))
  for s in (-1,1):
   curve(species,'forked sensory tongue tip','jaw',13,12,lambda t,s=s:(s*5*t,45-t,55+8*t),lambda t:1.65,lambda t:1.2,lambda t,u,v:pigment(0,0,.98))
 else:
  # Body's adult skull carries two distinct lateral backward sagittal
  # flares; these are continuous sculpted anatomical wedges.
  for s in (-1,1):
   curve(species,'mature temple scale ridge','head',24,22,lambda t,s=s:(s*(10+15*t),64-5*t,31-15*t),lambda t:8*(1-.67*t),lambda t:4*(1-.48*t),lambda t,u,v:pigment(.06,.25,.95))
   curve(species,'mature hinged ivory fang','head',16,16,lambda t,s=s:(s*(11-2*t),52-10*t,45+1*t),lambda t:3*(1-.82*t),lambda t:3*(1-.82*t),lambda t,u,v:pigment(.98,.04,0))
 # Actual tail and hollow-looking but closed chambered rattle ends, with
 # native RIGHT and RIGHT_TIP pivots preserved. Adult's enlarged dark
 # annular chestnut rattle echoes the original segmented silhouette.
 def tail(t):return path([(16,r,-27),(38,r+1,-21),(55,r+4,-16),(62,22,-18),(61,48,-18)],t)
 curve(species,'tapered ascending rattlesnake tail','right',86,30,tail,lambda t:(r+1-4*t)/max(.44,wave(t)**.48),lambda t:(r-4*t)/max(.44,wave(t)**.48),skin)
 if not adult:
  def rattle(t,a):
   u=math.cos(a);v=math.sin(a);w=wave(t)**.25
   lobe=(.5+.5*math.cos(3*2*PI*t))
   radius=9*(1-.32*t)*w*(.82+.18*lobe)
   return(61-7*t+radius*u,42+30*t,-18+radius*v),pigment(.12*clamp(2*lobe-1),.97*clamp(2*lobe-.3),.98*clamp(1.5-2*lobe))
  mesh_part(species,'segmented interlocking raised rattle','right_tip',50,28,rattle,0)
 else:
  # MN258 approved 20261026 tail-v3 is explicitly NOT a conventional
  # stacked rattle. Two opposing, unequal hollow grown keratin cups
  # share one tail stalk. All anatomy remains on the original live
  # RIGHT_TIP articulation; interiors are physically recessed, not
  # painted discs or detached instruments.
  for name,points in [
    ('lower grown resonator stem',[(61,43,-18),(55,46,-23),(50.7,49,-29),(52.3,51.4,-31)]),
    ('upper grown resonator stem',[(61,43,-18),(54.0,48,-17),(50.4,59,-10),(52.7,70,-5)])]:
   curve(species,name,'right_tip',22,20,lambda t,points=points:path(points,t),lambda t:5.3-3.5*t,lambda t:4.6-3.2*t,lambda t,u,v:pigment(.10*clamp(v),.68,.29))
  # A ring sequence turns back inside each cup. The inner bottom pole
  # is raised above the outer back pole, making one closed solid shell.
  rings=[(-11,0),(-10.6,.28),(-9.4,.52),(-7,.76),(-4,.91),(-1,1.0),
         (1.1,1.0),(2.0,.91),(1.4,.76),(-.9,.73),(-3.2,.62),(-6.3,.44),(-8,.20),(-8.4,0)]
  for label,center,normal,ry,rz,depth in [
    ('paired broad lower cupped resonator',(63,54,-28),(.88,.22,.25),11.0,11.5,1.0),
    ('paired upper oval cupped resonator',(62,68.29289,-7),(.90,-.27,-.22),7.5,8.0,.86)]:
   n=Vector(normal).normalized();v=(Vector((0,1,0))-n*n.y).normalized();u=n.cross(v).normalized();center=Vector(center)
   def cup(t,a,n=n,v=v,u=u,center=center,ry=ry,rz=rz,depth=depth):
    j=round((len(rings)-1)*t);ax,rad=rings[j];f=math.cos(a);s=math.sin(a)
    # Thick ochre lip, slightly irregular living keratin edge.
    curl=1+.035*math.cos(3*a+.4)*rad
    p=center+n*(ax*depth)+rad*curl*(v*(ry*f)+u*(rz*s))
    if j>=8:
     color=pigment(.025*clamp(f),.055,.92 if j<11 else .79)
    elif j in (6,7):
     pale=.77*clamp((f-.2)*1.4)
     color=pigment(pale,.97-pale,.02)
    else:
     color=pigment(.11*clamp(f)*rad,.95-.12*clamp(f),.10*(1-rad))
    return tuple(p),color
   mesh_part(species,label,'right_tip',len(rings)-1,40,cup,0)
scene['source']='Original Minnesota prairie rattlesnake; approved cool ash Hushiss and warm chestnut Castanake, articulated native jaws; Hushiss rattle; approved Castanake paired hollow castanet tail.'
(out/'prairie-rattlers.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'prairie-rattlers.blend').resolve()),compress=True)
for s in ('hushiss','castanake'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))
