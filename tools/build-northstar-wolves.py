"""Northstar F151 trail wolf family original Blender native source."""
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
 mats={'trailpup':(.42,.16,.71,1),'pathfang':(.322,.16,.741,1),'waywolf':(.353,.129,.776,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'trailpup':((.42,.776,1),(.42,.16,.71)),'pathfang':((.290,.839,.969),(.322,.16,.741)),'waywolf':((.353,.871,1),(.353,.129,.776))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
for stage,species in enumerate(('trailpup','pathfang','waywolf')):
 gap=18+stage*8;h=39+stage*5;y=h+22;z=gap+9
 # One elongated athletic body arising from short, cobby puppy
 # proportions; final has powerful scapula and lean curved waist.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.56
  shoulder=math.exp(-((t-.72)/.17)**2)
  haunch=math.exp(-((t-.26)/.16)**2)
  x=r*(21+5*shoulder+4*haunch-stage*2*(1-shoulder))*u
  yy=h+4*shoulder+2.4*haunch+r*(19+4*shoulder-3*stage*(1-shoulder))*f
  zz=-gap-17+(2*gap+38)*t
  top=clamp((f+.11)*3)
  belly=clamp((-f-.61)*3)
  if stage==2:
   # The actual mature guardian has a broad forked path mark on each
   # shoulder. Follow the physical flank in longitudinal/height
   # coordinates: lower trunk divides into two swept upper branches.
   base=.61+.095*f
   spread=.170*clamp((f+.09)*1.50)
   trunk=clamp((.068-abs(t-base))*34)*clamp((.32-f)*6)*clamp((f+.78)*6)
   fork=max(clamp((.060-abs(t-(base-spread)))*35),
            clamp((.060-abs(t-(base+spread)))*35))*clamp((f+.12)*6)
   stripe=max(trunk,fork)*clamp((abs(u)-.32)*4.1)
  else: stripe=0
  white=max(.97*belly,.97*stripe)
  return(x,yy,zz),pigment(white,.92*(1-top)*(1-white),.95*top*(1-white))
 mesh_part(species,'athletic torso','body',52 if stage==2 else 36,48 if stage==2 else 36,body,0)
 def neck(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.56
  x=r*(23-stage*2-5*t)*u
  yy=h-9+39*t
  zz=gap+4+7*t+r*(21-7*t)*f
  chest=clamp((f+.05)*2.5)
  return(x,yy,zz),pigment(.96*chest,.16*(1-chest),.90*(1-chest))
 mesh_part(species,'broad chest and neck','body',30,30,neck,0)
 def skull(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.63
  x=r*(27-stage*2)*u*(1-.27*t)
  yy=y-5*t+r*(22-stage*1.5)*f
  zz=z-24+47*t
  # Native broad cyan cheek blaze and white lower cheek.
  white=clamp((-f-.05)*2.1)*clamp((t-.3)*4)
  blaze=clamp(1-8*abs(abs(u)-.62))*clamp((t-.23)*4)*clamp((.91-t)*4)
  return(x,yy,zz),pigment(white,.95*blaze*(1-white),.96*(1-max(white,blaze)))
 mesh_part(species,'expressive canine skull','head',34,34,skull,0)
 def muzzle(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.56
  x=r*(18-stage*2-5*t)*u
  yy=y-7-2*t+r*(11-4*t)*f
  zz=z+6+(24+3*stage)*t
  lower=clamp((.30-f)*2.5)
  blaze=clamp((f-.46)*3)*clamp(1-4*abs(u))
  return(x,yy,zz),pigment(.97*lower,.95*(1-lower)*(.92-.5*blaze),.8*blaze*(1-lower))
 mesh_part(species,'tapered wolf muzzle','head',30,28,muzzle,0)
 for side,front,hind,earjoint in [(-1,'foot_left','hind_left','crest'),(1,'foot_right','hind_right','crest_right')]:
  def ear(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.60*(1.25-.65*t)
   x=side*(13+7*t)+r*10*u
   yy=y+7+(28+stage*1.5)*t
   zz=z+2-(7+stage)*t*t+r*6*f-2.2*r*clamp(f)**4
   if stage==2:
    # Mature sentinel's angular swept ear, with actual thin inner
    # surface and broad taper instead of an inflated puppy cone.
    x=side*(13+7*t)+r*(10-2.6*t)*math.copysign(abs(u)**.68,u)
    zz=z+2-(7+stage)*t*t+r*3.9*math.copysign(abs(f)**.82,f)-1.4*r*clamp(f)**4
   inner=clamp((f-.06)*2.3)*clamp((.9-t)*4)
   rim=clamp((abs(u)-.72)*3)
   return(x,yy,zz),pigment(.91*inner*(1-rim)*.64,.83*rim+.22*inner,.93*(1-max(inner,rim)))
  mesh_part(species,'sculpted inner ear',earjoint,26,28,ear,0)
  def cheek(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.63
   x=side*(11+(20+stage*3)*t)+r*7*u
   yy=y-3-9*t+9*wave(t)+r*10*f
   zz=z+8-27*t+r*4.5*u
   white=clamp((.28-f)*2.9)
   return(x,yy,zz),pigment(.96*white,.40*(1-white),.72*(1-white))
  mesh_part(species,'swept cheek ruff','head',24,24,cheek,0)
  # Four articulated legs with actual hock and visible defined toes.
  for joint,z0,front_leg in [(front,gap,True),(hind,-gap,False)]:
   def leg(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.43
    x=side*(15+stage+3*t)+r*(11-5*t+stage*1.3*(1-t))*u
    yy=h+9-(h+1)*t
    zz=z0+(3 if front_leg else -5)*t+(-5 if front_leg else 9)*math.sin(PI*t)+r*(12-5*t)*f
    if stage==2:
     # Real flexed hock and carpal taper, seated into existing
     # shoulder/hip and exact planted paws; no extra cosmetic spheres.
     mid=wave(t)
     x-=side*2.6*mid
     zz+=(-1.7 if front_leg else 6.5)*math.sin(2*PI*t)*mid
     yy+=2.2*mid
     if not front_leg:
      zz-=2.5*mid
      zz+=3.5*mid*clamp((t-.67)*5)
      yy-=6.5*mid*clamp((t-.67)*5)
    sock=clamp((t-.64)*7)
    stripe=clamp(1-8*abs(abs(u)-.55))*clamp((.78-t)*8)*clamp((t-.42)*7)
    white=max(sock,stripe*(.96 if stage==2 and not front_leg else .83))
    return(x,yy,zz),pigment(.96*white,.91*(1-white),.20*clamp((1-t)*3)*(1-white))
   mesh_part(species,'foreleg' if front_leg else 'hind hock',joint,28,24,leg,0)
   def paw(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.55
    x=side*(18+stage)+r*10*u
    yy=6+r*5.5*f;zz=z0-6+22*t
    grooves=clamp((t-.62)*4)*(1-(.5+.5*math.cos(3*PI*u))**16)
    return(x,yy-.65*grooves,zz),pigment(.95-.40*grooves,.05,.29*grooves)
   mesh_part(species,'shaped three-toe paw',joint,23,26,paw,0)
  # Two swept upper mane fronds used by Pathfang and Waywolf. Final
  # adds a third trailing crest, visibly growing in shape and length.
  for i in range(stage+1):
   def crest(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.61
    if stage==2:
     # Three overlapping flattened, tapered pelt locks lie into the
     # neck and scapula instead of six identical cylindrical spikes.
     # Local transported cross-section keeps broad fur face and thin
     # sculpted folded edge independent of the swept centerline.
     from mathutils import Vector
     def center(v):
      return Vector((side*(8+3*i+(8-1.5*i)*v),72.5-3.8*i+(4-1.5*i)*v+5.7*wave(v),
                     gap+7-13*i-(39-2*i)*v))
     p=center(t);axis=(center(min(1,t+.001))-center(max(0,t-.001))).normalized()
     across=Vector((1,0,0));across=(across-axis*across.dot(axis)).normalized()
     normal=across.cross(axis).normalized()
     r=wave(t)**.48*(1-.48*t)
     taper=1+.19*math.sin(6*PI*t+.65*i)*abs(u)**3
     W=(15-1.1*i)*r*taper*(1-.38*clamp((t-.62)*3));D=(8.5-1.0*i)*r*(1-.26*clamp((t-.28)*2))
     outer=math.copysign(abs(u)**.70,u);depth=math.copysign(abs(f)**.80,f)
     p+=across*(W*outer)+normal*(D*depth+.10*W*(outer*outer-.50)*side)
     line=clamp((abs(u)-.23)*2.8)*clamp((t-.12)*5)
     white=.42*clamp((abs(u)-.76)*5)*clamp((.85-t)*3)*clamp((t-.18)*4)
     return tuple(p),pigment(white,.96*line*(1-white),.96*(1-line)*(1-white))
    x=side*(7+13*t+r*6*u)
    yy=h+17+(16+stage*6)*t+r*11*f
    zz=gap+10-14*i-(31+stage*3)*t+r*6*u
    line=clamp((abs(u)-.50)*2.5)*clamp((t-.3)*4)
    white=line*clamp((.9-t)*5)*(.84 if stage==2 else .1)
    return(x,yy,zz),pigment(white,.92*line*(1-white),.96*(1-line)*(1-white))
   mesh_part(species,'swept directional mane','body',21 if stage==2 else 25,20 if stage==2 else 24,crest,0)
 # Tail curve with transported local cross-section; the puppy is round
 # and curled, adult has an elegant extended swept white-tipped plume.
 def tail(t,a):
  from mathutils import Vector
  def center(t):
   if stage==0:return Vector((8*math.sin(PI*t),h+3+37*math.sin(PI*t/1.5),-gap+5-36*t+8*math.sin(PI*t)))
   return Vector((8*math.sin(PI*t)+3*stage*t,h+4+(38 if stage==1 else 15)*t+8*wave(t),-gap+5-(61+8*stage)*t))
  p=center(t)
  tangent=(center(min(1,t+.001))-center(max(0,t-.001))).normalized()
  lateral=tangent.cross(Vector((1,0,0))).normalized();across=lateral.cross(tangent).normalized()
  u=math.cos(a);f=math.sin(a);r=wave(t)**.57*(.65+.65*t)
  if stage==2:
   # Long natural level plume tapers at its actual brush tip; the
   # split fur-edge scallops are real shallow contour, not new parts.
   # Flatten the broad plume into its original jagged wind-swept
   # leaf silhouette. The cross-section is genuinely asymmetric and
   # ridged, while the exact native brush root and rear tip stay put.
   r*=1-.68*clamp((t-.60)*2.7)
   r*=1+.17*math.cos(6*a+8*t)*clamp((t-.18)*2.4)*clamp((.97-t)*4)
   p+=across*(r*18*math.copysign(abs(u)**.72,u))+lateral*(r*9.0*math.copysign(abs(f)**.8,f))
   p.y-=5.5*wave(t)
  else:
   p+=across*(r*(14+stage*2)*u)+lateral*(r*(15+stage*1.3)*f)
  white=clamp((t-.67)*6)
  band=clamp((t-.34)*4)
  return tuple(p),pigment(.98*white,.90*band*(1-white),.94*(1-band)*(1-white))
 mesh_part(species,'white tipped sweeping tail','brush',36,32,tail,0)
scene['source']='Original MN_F151 trail wolf family / approved active cyan-purple pigments, native weighted animation'
(out/'wolf-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'wolf-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))