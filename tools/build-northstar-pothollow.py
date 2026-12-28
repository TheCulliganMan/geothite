"""Original Northstar Pothollow living rock pool; native sculpt surface."""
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
 mats={'pothollow':(12/31,8/31,17/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'pothollow':((13/31,24/31,23/31),(12/31,8/31,17/31))};light,dark=pals[species];sums=[];parts_c=[];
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
  if name in ('sculpted layered lake-bank gill fold','thick rooted amphibian weight-bearing leg'):
   # Broken stone ridges and broad mineral facets, not a round gill tube.
   u=math.copysign(abs(u)**.74,u);f=math.copysign(abs(f)**.74,f)
  r=wave(t)**.48
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  if name=='living sensory eye socket':
   # Tapered mineral prong, not a round eyeball on a stem.
   r*=1-.32*clamp((t-.5)*2);u=math.copysign(abs(u)**.66,u);v=math.copysign(abs(v)**.66,v)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)




species='pothollow'
# An actual deep concave shell, not a flat disk on the animal.
# One manifold meridian begins at the underbelly and returns to the
# internal basin floor. The independent water volume lies below the rim.
profile=[(0,13),(23,15),(41,21),(48,29),(51,39),(54,47),(55,55),(54,61),(51,65),(47,65),(44,62),(43,56),(41,49),(32,42),(21,38),(0,37)]
def basin(t,a):
 n=len(profile)-1;i=min(n-1,int(t*n));u=t*n-i
 def smooth(k):
  A,B,C,D=(profile[max(0,min(n,j))][k] for j in (i-1,i,i+1,i+2))
  return .5*((2*B)+(-A+C)*u+(2*A-5*B+4*C-D)*u*u+(-A+3*B-3*C+D)*u*u*u)
 rr=max(0,smooth(0));y=smooth(1)
 rough=(1+.032*math.sin(7*a)+.032*math.cos(3*a)+.045*math.cos(11*a+y*.12)*clamp((.63-t)*5))
 glint=clamp((y-58)*.10)*clamp((.76-t)*7)
 stratum=clamp((.36+.48*math.sin(y*.47+.9*math.cos(a*9)))*1.45)
 # mineral seams are incised into the existing shell relief
 rr*=1-.031*(1-stratum)*clamp((.6-t)*6)
 x=rr*rough*math.cos(a);z=rr*.91*rough*math.sin(a)-8
 # The reference is an angular broken rock bowl with broad flat sides.
 # Square the outer bank progressively, leaving the actual inside basin
 # untouched. The existing physical extremes remain exactly fixed.
 edge=clamp((.75-t)*4)*clamp(t*6)
 def stone_plane(value,lo,hi,mid):
  if abs(value-lo)<.001 or abs(value-hi)<.001:return value
  lim=hi-mid if value>=mid else mid-lo;u=(value-mid)/lim
  return mid+lim*(u+(math.copysign(abs(u)**.59,u)-u)*edge)
 x=stone_plane(x,-55.51844,59.16766,0);z=stone_plane(z,-60.76491,43.15707,-8)
 # Oxidized green rim, dark purple broken exposed strata and bright
 # narrow wet edges; edge angles carry the original two-tone rock.
 glint=clamp((y-63)*.30)*clamp((.76-t)*10)
 seam=clamp((.40+.62*math.sin(y*.60+.65*math.cos(a*9)))*3)
 return(x,y+(1.8*math.sin(7*a)+1.3*math.cos(4*a))*wave(t),z),pigment(.08*glint,.72*glint+.18*seam*(1-glint),.98*(1-glint)*(1-.20*seam))
mesh_part(species,'continuous deep concave pothole shell and layered bank','body',75,52,basin,0)
def water(t,a):
 # Closed volume with planar surface, smooth but subtle rings and
 # directional glints in the actual geometry/material coverage.
 r=42*wave(t)**.58
 y=48+9.0*t
 if t>.5:y=54+.19*math.sin(r*.62+2*a)*clamp(r*.15)
 shimmer=clamp((math.cos(r*.45+1.3*math.sin(a*2))-.74)*3)*clamp((math.cos(a-.7)+.3)*1.3)
 return(r*math.cos(a),y,r*.90*math.sin(a)-8),pigment(.64*shimmer,.98*(1-shimmer*.64),.06)
mesh_part(species,'closed shallow reflecting water volume inside open basin','body',32,48,water,0)
# Actual flattened amphibian head and cheek stripe rather than round orb.
def head(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.54
 x=(31-12*t)*r*math.copysign(abs(u)**.55,u)
 y=40-3*t+r*19*math.copysign(abs(v)**.56,v)
 z=16+57*t
 stripe=clamp((-.12-v)*4.2);brow=clamp((v-.58)*4.8)*clamp((.80-t)*6)
 return(x,y,z),pigment(.06*clamp(v),.98*(1-max(stripe,.65*brow)),.95*max(stripe,brow))
mesh_part(species,'flat broad amphibian skull with waterline cheek band','head',30,32,head,0)
oval(species,'independent rounded lower mouth jaw','jaw',(0,31,53),(24,7,22),lambda t,u,v:pigment(.04,.94*clamp((t-.52)*4),.93*clamp((.63-t)*5)),18,28)
for s in (-1,1):
 # Antennal eye stalks and three folded side gills each.
 curve(species,'upright amphibian sensory eye stalk','head',22,20,lambda t,s=s:(s*(11+10*t),48+29*t,41+4*t),lambda t:7.3*(1-.38*t),lambda t:6.7*(1-.37*t),lambda t,u,v:pigment(.04,.76*clamp(v+.4),.95*clamp(.65-v)))
 oval(species,'living sensory eye socket','head',(s*20,75,46),(10,12,10),lambda t,u,v:pigment(.05,.94*clamp((v+.32)*1.6),.97*clamp((.35-v)*1.8)),18,20)
 for k in range(3):
  z=17-k*20
  curve(species,'sculpted layered lake-bank gill fold','body',18,20,lambda t,s=s,z=z:(s*(34+(21.4 if s<0 else 24.5)*t**1.3),46-18*t,z-21*t),lambda t:11*(1-.78*t),lambda t:6*(1-.58*t),lambda t,u,v:pigment(.05,.92*clamp(v+.65),.97*clamp(-v+.25)))
 for joint,z in [('foot_'+('left' if s<0 else 'right'),19),('hind_'+('left' if s<0 else 'right'),-35)]:
  curve(species,'thick rooted amphibian weight-bearing leg',joint,22,24,lambda t,s=s,z=z:(s*(24+17*t),37-29*t,z+8*t),lambda t:15*(1-.16*t),lambda t:12*(1-.13*t),lambda t,u,v:pigment(.04,.81*clamp(v+.42),.95*clamp(.62-v)))
  oval(species,'flattened lake-dwelling webbed foot',joint,(s*41,9,z+10),(15,7,18),lambda t,u,v:pigment(.04,.96,.12),16,24)
  for d in (-1,0,1):
   curve(species,'webbed toe lobe',joint,12,14,lambda t,s=s,z=z,d=d:(s*41+d*(6+5*t),7-3*t,z+12+18*t),lambda t:6*(1-.55*t),lambda t:4*(1-.43*t),lambda t,u,v:pigment(.05,.95,.12))
scene['source']='Original Northstar Pothollow living pothole lake: physically concave layered rock pool, separate reflective water, folded gill banks and amphibian anatomy.'
(out/'pothollow.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'pothollow.blend').resolve()),compress=True)
print(species,sum(len(p['positions'])for p in parts))
