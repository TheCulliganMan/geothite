"""Original Northstar legendary blue ox Babehemoth; native sculpt surfaces."""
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
 mats={'babehemoth':(4/31,7/31,19/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'babehemoth':((10/31,20/31,1),(4/31,7/31,19/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)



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
  c=colour(t,u,f)
  if 'shoulder fur lock' in name:
   # The large white locks grow from one mantle. Form shallow parallel
   # feathered fur folds along the direction of growth; no separate rigid
   # ornament or detached surface. Native light-blue resolves the recesses.
   ridge=.5+.5*math.cos(5*a+1.8*t)
   groove=.5+.5*math.cos(5*a+1.8*t+PI)
   r*=1+.075*ridge*wave(t)**.7
   c=pigment(c[0]*(1-.19*groove*wave(t)),c[1]+.15*groove*wave(t),c[2])
  delta=r*(width(t)*u*lateral+depth(t)*f*normal)
  if 'crescent ivory ox horn' in name:
   # Actual legendary ivory is a crescent blade rather than a
   # swollen tube. Preserve the exposed silhouette's outer bend
   # and exact horn points; hollow the inner curve and sharpen its
   # depth along the true longitudinal root.
   inward=max(0,-math.copysign(1,p.x)*delta.x)
   delta.x+=math.copysign(1,p.x)*inward*.49*clamp((t-.12)*4)
   delta.z*=1-.43*clamp((t-.10)*4)
   seat=clamp(1-t/.34)**1.45
   p=p+Vector((-math.copysign(1,p.x)*12.0*seat,-12.0*seat,0))
   line=clamp(1-9*abs(math.sin(5*PI*t+.15*u)))
   c=pigment(c[0],c[1]+.12*line*wave(t),c[2]+.09*line*wave(t))
  if 'shoulder fur lock' in name or 'chest beard and mane lock' in name:
   # Layered snowy fur hangs from the real neck, with tapered
   # sharp ends and longitudinal folds instead of cotton ropes.
   delta.z*=1-.38*clamp((t-.13)*3.5)
   delta.x*=1-.24*clamp((t-.50)*3.5)
   delta.z+=1.15*wave(t)*math.cos(3*a+2*t)*clamp((t-.2)*3)
  if 'haunch and hock' in name:
   # Shift the genuine upper shank rearward and return into its
   # existing cloven toe support. Articulate anatomical hock.
   delta.x*=1-.18*clamp((t-.36)*4)*clamp((.97-t)*6)
   p=p+Vector((0,0,-5.5*math.sin(2*PI*t)*wave(t)*clamp((t-.18)*4)+7.5*wave(t)*clamp((t-.62)*4)))
  if 'foreleg musculature' in name:
   delta.x*=1-.21*clamp((t-.30)*3.5)*clamp((.94-t)*5)
   delta.z*=1-.14*clamp((t-.16)*3.5)*clamp((.94-t)*5)
   p=p+Vector((0,0,3.5*math.sin(2*PI*t)*wave(t)))
  return tuple(p+delta),c
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)



species='babehemoth'
# The legendary bull has a single continuous massive torso: prominent
# withers, broad barrel/ribcage, lowered hindquarters and dark ventral hide.
def body(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.51
 shoulder=math.exp(-((t-.72)/.22)**2)
 rump=math.exp(-((t-.32)/.26)**2)
 x=r*(33+11*shoulder+5*rump)*u
 y=46+10*shoulder+r*(28+9*shoulder)*v
 # The approved ox has a pointed white withers crest rather than a
 # perfectly spherical back. Raise the real continuous fur surface.
 y+=7.0*max(0,1-abs(t-.71)/.095)**.70*max(0,v)**6
 z=-62+114*t
 # The approved snowy mantle covers the upper shoulder well down the
 # back, with broad overlapping fur points, not a ring of narrow locks.
 shag=math.sin(9*a+22*t)*.055+math.cos(5*a-14*t)*.035
 white=clamp((t-.38+shag)*9.4)*clamp((v+.48)*2.6)
 lower=clamp((-v-.12)*2.1)
 return(x,y,z),pigment(.98*white,.97*(1-white)*(1-lower*.79),.94*(1-white)*lower)
mesh_part(species,'single muscular ox barrel with snowy shoulder yoke','body',34,34,body,0)
# Correct broad muscular transition from withers to the heavy lowered head.
def neck(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.53
 x=r*(34-9*t)*u
 y=58-8*t+r*(28-7*t)*v
 z=18+38*t
 white=clamp((v+.35)*2.7)*clamp((.78-t)*3.7)
 return(x,y,z),pigment(.98*white,.94*(1-white)*clamp(v+.45),.93*(1-white)*clamp(.66-v))
mesh_part(species,'strong sloping bovine neck and white shoulder fur','body',26,28,neck,0)
# Long sculpted bovine skull; the cheek and muzzle are continuous rather
# than stacked cartoon balls. A darker muzzle band is inherent to the hide.
def skull(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.52
 width=25*(1-.25*t)+3.5*math.exp(-((t-.74)/.2)**2)
 x=r*width*u;y=62-16*t+r*(21-7*t)*v;z=32+56*t
 brow=clamp((v-.13)*2.8)*clamp((.66-t)*3.5)*clamp(.66+1.3*(.55-abs(u)))
 dark=clamp((t-.56)*3.5+(-v-.12)*1.8+.35*clamp((abs(u)-.48)*2.6)*clamp((v+.1)*3))
 return(x,y,z),pigment(.90*brow,.96*(1-max(brow,dark)),.96*dark*(1-brow))
mesh_part(species,'long angular powerful bovine skull','head',30,32,skull,0)
# Broad, real flat-front ox nose/muzzle rounded at lower edge. Its actual
# two nostrils are painted plus recessed native small nostril surfaces.
def muzzle(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.28
 x=r*19*math.copysign(abs(u)**.59,u);y=44+r*10*math.copysign(abs(v)**.72,v)-2*t;z=65+22*t
 spot=clamp(1-4*abs(abs(u)-.38))*clamp((t-.55)*3)*clamp((v+.1)*2.1)
 chin=clamp((-v-.12)*2.1)
 return(x,y,z),pigment(.12*chin,.43*chin,.98*(1-spot)*clamp(.82+.13*chin))
mesh_part(species,'heavy broad dark bovine muzzle','head',20,26,muzzle,0)
def lower(t,a):
 u=math.cos(a);v=math.sin(a);r=wave(t)**.52
 return(r*20*(1-.34*t)*u,37-5*wave(t)+r*8*v,57+28*t),pigment(.45*clamp(-v),.91*clamp(-v+.22),.89*clamp(v))
mesh_part(species,'lower jaw and soft chin under muzzle','jaw',20,26,lower,0)

# Two huge curved crescent horns. Skin ends are deep inside the skull;
# ivory lamellar ridges gently follow actual swept horn curvature.
for s in [-1,1]:
 def horn(t,s=s):
  # A true crescent: broad lower sweep outwards, then return inwards.
  # The old thin spike ended only 14 units inside its maximum.
  return(s*(21+39*math.sin(PI*.85*t)),67+47*t**1.33,50+8*wave(t)-13*t)
 def horn_colour(t,u,v):
  ring=clamp(1-11*abs(math.sin(6*PI*t+.15*u)))
  dark=clamp((.19-t)*4.3)*clamp(-v+.66)
  return pigment(.96*(1-dark)*(.83+.13*ring),.29*dark,.92*dark)
 curve(species,'great upward crescent ivory ox horn','head',34,26,horn,lambda t:(16.3-9.4*t)*(1+.16*wave(t)),lambda t:11.1-5.4*t,horn_colour)
 # Real leathery bovine ears tucked beneath the horn roots.
 def ear(t,s=s):
  return(s*(18+24*t),62-12*t+4*wave(t),45-7*t)
 curve(species,'flattened bovine ear below horn','head',18,18,ear,lambda t:9*(1-.25*t),lambda t:5.1*(1-.24*t),lambda t,u,v:pigment(.29*clamp(v),.96*clamp(-v+.4),.86*clamp(v+.12)))
 # Large cascading shoulder fur locks are physically rooted in the white
 # yoke, broad at base, tapered at tip. No random disconnected hair pieces.
 for j in range(4):
  z=(36,20,2,-18)[j]
  def fur(t,s=s,j=j,z=z):
   seat=clamp(1-t/.55)**1.7
   return(s*(21+(18-j)*wave(t*.81)+3*t-(3+j*.8)*seat),81-(43+3*(j%2))*t+1.3*j-(7+3.9*j)*seat,z-(12+3*j)*t)
  curve(species,'layered cascading white shoulder fur lock','body',18,18,fur,lambda t:(11.5-j*.65)*(1-.68*t),lambda t:(12.0-j*.65)*(1-.55*t),lambda t,u,v:pigment(.98*clamp(.79+.26*v),.38*clamp(-v),.12*clamp(-v)))
 # Additional actual chest mane taper hangs over foreleg above shoulder.
 def breast(t,s=s):
  return(s*(14+11*wave(t)),68-43*t,42+2*wave(t)-3*t)
 curve(species,'white heavy chest beard and mane lock','body',18,18,breast,lambda t:12*(1-.68*t),lambda t:8*(1-.66*t),lambda t,u,v:pigment(.95*clamp(.81+.34*v),.40*clamp(-v),0))
 # Four genuinely weight-bearing legs, distinct fore shoulder and rear hock.
 for forward,joint in [(True,'foot_left' if s<0 else 'foot_right'),(False,'hind_left' if s<0 else 'hind_right')]:
  z0=23 if forward else -37
  def leg(t,s=s,z0=z0,forward=forward):
   return(s*(25+7*wave(t*.60)), 53-43*t,z0-(3 if forward else 9)*wave(t)+(-2 if forward else 4)*t)
  def legcolour(t,u,v,forward=forward):
   white=clamp((t-.72)*4.4)*.74
   dark=clamp((-v+.21)*1.6)
   return pigment(.96*white,.94*(1-white)*(1-.74*dark),.94*dark*(1-white))
  curve(species,'broad foreleg musculature' if forward else 'strong rear haunch and hock',joint,22,22,leg,lambda t:17-8*t if forward else 17-9*t,lambda t:16-7*t,legcolour)
  # Both toe halves are separate closed cloven hooves with a broad flat
  # bearing pad, pale edge and darker inner cleft, not a single rounded shoe.
  hoofx=s*31;hoofz=z0+(-2 if forward else 4)
  for digit in [-1,1]:
   def hoof(t,a,digit=digit,hoofx=hoofx,hoofz=hoofz):
    u=math.cos(a);v=math.sin(a);r=wave(t)**.14
    x=hoofx+digit*5.8+r*5.8*math.copysign(abs(u)**.53,u);y=1+16*t+0.40*r*v;z=hoofz+3+r*12*math.copysign(abs(v)**.54,v)
    edge=clamp((v+.30)*2.2)*clamp((.92-t)*4.5)
    return(x,y,z),pigment(.98*edge,.94*(1-edge)*clamp(v+.24),.88*(1-edge)*clamp(-v+.35))
   mesh_part(species,'individual cloven white blue hoof toe',joint,12,16,hoof,0)
# Forehead fringe frames the white crescent horns and stern eyes.
for i in [-1,0,1]:
 def browfur(t,i=i):
  return(i*10-4*t,78-23*t+2*wave(t),45+19*t)
 curve(species,'white tousled forehead fur fringe','head',14,18,browfur,lambda t:7.7*(1-.74*t),lambda t:5.6*(1-.70*t),lambda t,u,v:pigment(.97*clamp(.85+.25*v),.38*clamp(-v),0))
def chinbeard(t):return(0,39-21*t,55-11*t)
curve(species,'tapered white ox chin beard','head',16,18,chinbeard,lambda t:12*(1-.78*t),lambda t:8*(1-.65*t),lambda t,u,v:pigment(.98*clamp(.8+.3*v),.32*clamp(-v),0))
# Tail remains the existing independent BRUSH hinge; upturned plume is
# attached along the full root, and the white brush is a coherent solid tuft.
def tail(t):return(17*t,49+18*t*t,-51-28*wave(t*.77))
curve(species,'upturned muscular tail root','brush',20,20,tail,lambda t:8-3*t,lambda t:7-3*t,lambda t,u,v:pigment(.16*clamp(v),.96*clamp(v+.38),.91*clamp(-v+.22)))
for k in [-1,0,1]:
 def tuft(t,k=k):
  return(13+15*t+7*k*wave(t),62+22*t-4*k*k*t,-70-9*wave(t)+5*k*t)
 curve(species,'white raised tail brush lock','brush',16,18,tuft,lambda t:8.5*(1-.76*t),lambda t:6.5*(1-.72*t),lambda t,u,v:pigment(.98*clamp(.83+.20*v),.33*clamp(-v),0))
scene['source']='Original legendary Minnesota blue ox Babehemoth, exact source ivory horns, snowy shoulder fur and cobalt body, native cloven hoof and brush articulation.'
(out/'babehemoth.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'babehemoth.blend').resolve()),compress=True)
print('BABEHEMOTH_PARTS',len(parts),'vertices',sum(len(p['positions'])for p in parts))

if '--mesh-only' in sys.argv: raise SystemExit(0)
# CPU front/rear studio proof from actual source geometry only.
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=900;scene.render.resolution_y=820;scene.render.resolution_percentage=100
scene.world.color=(.22,.22,.22);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.40
from mathutils import Vector
for loc,power,size in [((-3,-4,4),360,3),((4,-2,3),180,4),((1,4,4),240,3)]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.rotation_euler=(Vector((0,0,.60))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=2.08;scene.camera=cam
for name,loc in [('front',(2.7,-3.8,1.8)),('rear',(-2.3,4.1,1.8)),('side',(4.8,0,1.5))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.57))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str((out/('babehemoth-'+name+'.png')).resolve());bpy.ops.render.render(write_still=True)
