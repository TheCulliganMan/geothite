"""Original Northstar starter iron ore furnace creatures; native sculpt surfaces."""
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
 # Cindore's physically polygonal ore facets also carry a deliberately
 # planar normal field on the closed indexed skin. Snap the true local
 # surface gradient toward the nearest stone-plane orientation, with a
 # smaller continuous component at the crease. No vertex or joint changes.
 faceted=(species=='mesablast' and name in ('continuous sculpted furnace torso','angular charcoal brow and head cap','faceted articulated ore fist','armored rear firebox corner buttress','armored furnace door surround','heavy articulated ore shoulder')) or species=='cindore' and name in ('continuous sculpted furnace torso','angular charcoal brow and head cap','back ore pellet with chipped facets','heavy articulated ore shoulder','faceted articulated ore fist')
 def native_normal(v):
  n=Vector((v.normal.x,v.normal.z,-v.normal.y))
  if faceted:
   candidates=[Vector((0,1,0)),Vector((0,-1,0))]
   for elev in (-PI/3,-PI/6,0,PI/6,PI/3):
    for k in range(8):
     az=k*PI/4
     candidates.append(Vector((math.cos(elev)*math.cos(az),math.sin(elev),math.cos(elev)*math.sin(az))))
   plane=max(candidates,key=n.dot)
   n=((.45*n+.55*plane) if species=="mesablast" else (.30*n+.70*plane)).normalized()
  return [round(q,6)for q in n]
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[native_normal(v)for v in m.vertices],
   pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],
   indices=[i for tri in m.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
 # Conserve coverage separately from actual palette; studio material color
 # is for editing only, runtime recolors all vertex pigments.
 mats={'cindore':(8/31,7/31,8/31,1),'pelletor':(12/31,8/31,7/31,1),'mesablast':(5/31,10/31,16/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'cindore':((1,13/31,3/31),(8/31,7/31,8/31)),'pelletor':((1,21/31,5/31),(12/31,8/31,7/31)),'mesablast':((1,9/31,5/31),(5/31,10/31,16/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def soften(t):
 t=clamp(t);return t*t*(3-2*t)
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




def rock(species,name,joint,c,rr,phase,hot=0,rows=14,sides=18,box=.65):
 # Cut polyhedral clinker. Asymmetric fractured strata and ridged faces,
 # with actual narrower molten fissures between darker exterior lobes.
 def sample(t,a):
  v=-math.cos(PI*t);r=wave(t)**.45
  u=math.cos(a);f=math.sin(a)
  chisel=(.08*math.cos(5*a+phase+5*t)+.07*math.cos(3*a-phase)+.06*math.sin(8*t+4*a))
  chisel+=.035*math.copysign(abs(math.cos(7*a+4*t))**.45,math.cos(7*a+4*t))
  fissure=clamp((.16-abs(math.sin(2.4*a+4.8*t+phase+.4*math.sin(t*17))))*7)
  back_seam=0
  if species=='cindore' and name=='continuous sculpted furnace torso':
   path=.28*2/PI*math.asin(math.sin(3.5*PI*t))
   back_seam=clamp((.21-abs(u-path))*6.5)*clamp((-f-.57)*4)*clamp((t-.13)*10)*clamp((.99-t)*12)
  rad=r*(1+chisel-.07*fissure-.035*back_seam)
  x=rr[0]*rad*math.copysign(abs(u)**box,u)+4*v*math.sin(phase)
  z=rr[2]*rad*math.copysign(abs(f)**box,f)
  y=rr[1]*math.copysign(abs(v)**.78,v)+r*2.5*math.sin(3*a+phase)
  fire=max(back_seam,hot*fissure*clamp((t-.22)*2.8))
  if species=='cindore':
   # The juvenile is one squat angular clinker, not the adult's broad
   # gorilla-like ore limbs. Facet each actual native ring into a hard
   # polygonal cut, taper the central mass and fit the rear chunks close.
   # Explicit extreme contacts preserve the previous physical envelope.
   delta=(a+PI/8)%(PI/4)-PI/8
   poly=math.cos(PI/8)/math.cos(delta)
   if name=='continuous sculpted furnace torso':
    x*=poly*(1.35-.55*t)
    oldz=z
    z*=poly*(1.33-.53*t)
    if c[2]+oldz < -31.5:z=oldz
    z=max(z,-33.00216-c[2])
   elif name=='angular charcoal brow and head cap':
    x*=poly*(1.28-.42*t)*(1-.40*soften((t-.42)*3.3))
    if z>-21.2:z*=poly*(1-.35*soften((t-.53)*3.5))
    # The actual upper charcoal face is a low broad rock plane with
    # the eye recess carried on the rock itself, not a visor bridge.
    z+=6.7*r*soften((f-.12)*2.3)*soften((t-.08)*5)*soften((.94-t)*5)
   elif name=='back ore pellet with chipped facets':
    x*=(.78 if c[1]<35 else .59)*poly
    z*=(.61 if c[1]<35 else .48)*poly
    y*=(.86 if c[1]<35 else .73)
   elif name=='heavy articulated ore shoulder':
    x*=.91+.09*poly
    y*=.72
    z*=.69*poly
   elif name=='faceted articulated ore fist':
    # Outer x extrema are the actual articulated ore reach. Lower,
    # flattened clinker blocks replace the large rounded ape forearms.
    y*=.70
    z*=.78*poly
   elif name=='weight bearing armored mining foot':
    # Preserve the exact original planted foot geometry and pigment.
    face=soften((v+.1)*2.7)*soften((math.cos(5*a+phase+5*t)-.32)*3)
    fleck=.36*soften((face-.62)*3.4)*soften((.15-abs(math.sin(5.2*a+7*t+phase)))*8)
    return(c[0]+x,c[1]+y,c[2]+z),pigment(fleck*(1-fire)+.09*fire,.99*fire,.99*(1-fire)*(1-fleck))
   # Real pale graphite facets on the hard exposed planes so the native
   # dim side light can describe the ore instead of a near-black mass.
   plane=(int((a+PI/16)/(PI/4))%3)
   plane_light=(.13,.06,.20)[plane]*soften((v+.35)*2)
   if name=='angular charcoal brow and head cap':plane_light*=1-.63*soften((f-.10)*2.0)
   fleck=.038+plane_light+.18*soften((.15-abs(math.sin(5.2*a+7*t+phase)))*8)*soften((v+.1)*1.8)
   px,py,pz=c[0]+x,c[1]+y,c[2]+z
   if name in ('continuous sculpted furnace torso','angular charcoal brow and head cap','back ore pellet with chipped facets'):
    path2=8*2/PI*math.asin(math.sin((py-6)*PI/25+.65))
    vein=soften((6.8-abs(px-path2))*1.4)*soften((-f-.13)*4.0)
    vein*=soften((py-6)*.45)*soften((77-py)*.45)
    fire=max(.23*fire,vein)
   if name in ('continuous sculpted furnace torso','angular charcoal brow and head cap','back ore pellet with chipped facets','heavy articulated ore shoulder','faceted articulated ore fist'):
    # A continuous side-facing ore fracture links the front grin to the
    # rear vein. Its actual world-space jagged path crosses the fitted
    # plates; a genuine lateral battle silhouette can read the hot core.
    pathz=1+6.5*2/PI*math.asin(math.sin((py-31)*PI/22+.6))
    side_vein=soften((5.1-abs(pz-pathz))*1.95)*soften((abs(u)-.32)*4.1)
    side_vein*=soften((abs(px)-11)*.38)*soften((py-27)*.50)*soften((79-py)*.45)
    fire=max(fire,side_vein)
   return(c[0]+x,c[1]+y,c[2]+z),pigment(fleck*(1-fire)+.085*fire,.99*fire,.99*(1-fire)*(1-fleck))
  spec=clamp((u*.5+f*.3+v*.7)*.25+.1)
  return(c[0]+x,c[1]+y,c[2]+z),pigment(.06*spec+.31*fire, .98*fire,.94*(1-fire)*(.89+spec*.11))
 if species=='cindore' and name=='angular charcoal brow and head cap':
  # Redistribute the same exact original width into the lower crown
  # instead of the oversized upper orb. Keep native head/neck extents.
  base_sample=sample
  sampled=[base_sample(j/rows,2*PI*i/sides)[0][0]for j in range(rows+1)for i in range(1 if j in (0,rows)else sides)]
  neg,pos=min(sampled),max(sampled)
  def sample(t,a):
   p,c=base_sample(t,a)
   x=p[0]*(25.03753/pos if p[0]>=0 else -25.32027/neg)
   return(x,p[1],p[2]),c
 mesh_part(species,name,joint,rows,sides,sample,0)

# Adult only: front and rear recessed actual furnace sockets in each
# articulated shoulder, continuous closed surface from back bore floor
# through the forged rim and sidewall into the front bore floor.
def shoulder_firebox(species,side,arm):
 profile=[(0,-16.5),(.50,-16.5),(.56,-18),(.60,-23),(.76,-24),(.90,-21),(1,-10),(1,10),(.90,21),(.76,24),(.60,23),(.56,18),(.50,16.5),(0,16.5)]
 def box(t,a):
  q=t*(len(profile)-1);i=min(len(profile)-2,int(q));f=q-i
  r,z=[profile[i][k]*(1-f)+profile[i+1][k]*f for k in (0,1)]
  u,v=math.cos(a),math.sin(a);x=21*r*math.copysign(abs(u)**(.40+.25*clamp((.9-r)*5)),u);y=23*r*math.copysign(abs(v)**(.40+.28*clamp((.9-r)*5)),v)
  x+=side*(2.2*r*v+6.4*clamp((abs(z)-12)*.17)*(1-r*r));y+=3.8*clamp((abs(z)-12)*.17)*(1-r*r);z+=2.1*r*v
  inside=clamp((.64-r)*9)*clamp((abs(z)-11)*.5)
  rim=clamp((r-.58)*4)*clamp((.98-r)*8)*clamp((v+.5)*1.65)
  return(side*34+x,49+y,z),pigment(.25*rim,0,.93*(1-inside)*(.9+.10*rim))
 mesh_part(species,'heavy articulated ore shoulder',arm,54,40,box,0)
 for face in (-1,1):
  for slot in (-1,0,1):
   # Separate dimensional red hot slots, anchored in the recessed
   # black firebox floor, not floating orange blobs or baked decals.
   def louver(t,a,face=face,slot=slot):
    r=wave(t)**.45;u,v=math.cos(a),math.sin(a)
    x=side*40.4+slot*5.4+1.8*r*math.copysign(abs(u)**.62,u)
    y=53-6+12*t
    z=face*17.25+.75*r*v
    return(x,y,z),pigment(.08*clamp(v+.35),.96,0)
   mesh_part(species,'recessed shoulder furnace louver',arm,12,14,louver,0)

def pelletor_rear_furnace(species):
 # The approved rear sprite has two broad horizontal hot apertures
 # across a single rounded iron-ore shell, with a thick dark divider.
 # A closed radial loft forms a genuinely recessed back-facing opening.
 profile=[(0,-22),(.64,-22),(.91,-27),(1,-33),(.91,-36),(.72,-37),(.63,-34),(.55,-31),(0,-31)]
 def shell(t,a):
  q=t*(len(profile)-1);i=min(len(profile)-2,int(q));f=q-i
  r,z=[profile[i][k]*(1-f)+profile[i+1][k]*f for k in (0,1)]
  u,v=math.cos(a),math.sin(a)
  x=18*r*math.copysign(abs(u)**.53,u)
  y=21*r*math.copysign(abs(v)**.62,v)
  cavity=clamp((.70-r)*8)*clamp((-z-28)*.55)
  outer=clamp((v+.8)*.36)*clamp((r-.67)*5)
  return(x,39+y,z),pigment(.24*outer,0,.95*(1-cavity))
 mesh_part(species,'rounded recessed twin rear furnace surround','body',40,36,shell,0)
 # Separate deep hot bar surfaces, divided vertically by a dark ore bridge.
 for y in (34,44):
  def slot(t,a,y=y):
   rad=wave(t)**.44;u,v=math.cos(a),math.sin(a)
   return(-9.5+19*t,y+2.9*rad*math.copysign(abs(u)**.65,u),-32.4+.85*rad*v),pigment(.10*clamp(v+.4),.98,0)
  mesh_part(species,'recessed rear molten furnace port','body',18,20,slot,0)
 def divider(t,a):
  rad=wave(t)**.53;u,v=math.cos(a),math.sin(a)
  return(-13+26*t,39+2.2*rad*u,-33.5+2.5*rad*v),pigment(.08*clamp(v+.5),0,.96)
 mesh_part(species,'dark iron bridge separating rear ports','body',18,20,divider,0)

def rear_firebox(species):
 # Closed rear inset with four horizontal slots, actual larger forged
 # rectangular surround from the approved rear portrait.
 profile=[(0,-23),(.72,-23),(1,-28),(1,-35),(.82,-38),(.69,-38),(.58,-33),(0,-33)]
 def shell(t,a):
  q=t*(len(profile)-1);i=min(len(profile)-2,int(q));f=q-i
  r,z=[profile[i][k]*(1-f)+profile[i+1][k]*f for k in (0,1)]
  u,v=math.cos(a),math.sin(a);x=18*r*math.copysign(abs(u)**.48,u);y=24*r*math.copysign(abs(v)**.43,v)
  inside=clamp((.69-r)*8)*clamp((-z-30)*.5);rim=clamp((r-.65)*4)*clamp((.98-r)*8)*clamp((v+.6)*1.6)
  return(x,39+y,z),pigment(.22*rim,0,.96*(1-inside)*(.93+.07*rim))
 mesh_part(species,'armored rear firebox recessed surround','body',28,32,shell,0)
 for y in (27,35,43,51):
  def slot(t,a,y=y):
   rad=wave(t)**.43;u,v=math.cos(a),math.sin(a)
   return(-8.5+17*t,y+2.2*rad*math.copysign(abs(u)**.61,u),-33.75+.75*rad*v),pigment(.08*clamp(v+.4),.97,0)
  mesh_part(species,'rear heat exhaust cooling louver','body',14,16,slot,0)

for stage,species in enumerate(('cindore','pelletor','mesablast')):
 w=(24,33,34)[stage]
 # Ore starts as a squatting charcoal chunk, grows to a broad ore pellet
 # cluster, then becomes the iron furnace giant with a distinct torso.
 rock(species,'continuous sculpted furnace torso','body',(0,33,-3),(w+2,29,26),.8,.12 if stage==2 else .45,40 if stage==0 else 26,48 if stage==0 else 32,.37 if stage==2 else .62)
 rock(species,'angular charcoal brow and head cap','head',(0,56 if stage<2 else 64,0),(22 if stage<2 else 25,20 if stage<2 else 17,20),1.8,.09,24,28,.55)
 # Crown fissure: rooted flame-like molten ore spire before adult's
 # actual flue takes over. Distinct silhouette and native CREST hinge.
 if stage<2:
  def crown(t,a):
   u=math.cos(a);v=math.sin(a);r=wave(t)**.61
   x=r*(16+5*stage)*(1-.5*t)*u+8*t*t
   y=60+33*t
   z=r*(15+4*stage)*(1-.5*t)*v-8*t
   fire=clamp((t-.34)*3.3+(.16-abs(math.sin(a*3+t*6)))*3.5)
   if stage==0:
    # One solid molten orange splinter, rooted in graphite ore, with
    # a dark tapering edge on the side. No spotted red party hat.
    fire=soften((t-.10)*3.5)*(.60+.40*soften((abs(v)-.10)*2.8))
    return(x,y,z),pigment(.17*fire*soften((t-.65)*4),.99*fire,.97*(1-fire))
   return(x,y,z),pigment(.12*fire*clamp(t-.35),.98*fire,.97*(1-fire))
  mesh_part(species,'splitting molten iron ore crown','crest',28,24,crown,0)
  for s in (-1,1):
   for k in range(3):
    rock(species,'back ore pellet with chipped facets','body',(s*(w-7*k),22+18*k,-19+2*k),(13,13,12),k+s,.48 if stage==0 else .26,14,18)
    if stage==1:
     rock(species,'separate brown iron pellet shoulder','left' if s<0 else 'right',(s*(w+7-6*k),28+12*k,8),(12,12,12),k-s,.27,14,18)
  if stage==0:
   # Physical zigzag in molten seam follows rear armor curvature
   
   # Measure the actual sculpt face. The molten smile is a thin angular
   # seam sitting across the charcoal shell, not a floating orange tube.
   faces=[p for p in parts if p['species']==species and p['name'] in ('continuous sculpted furnace torso','angular charcoal brow and head cap')]
   def front_depth(px,py):
    z=-1e9
    for p in faces:
     vs=p['positions'];idx=p['indices']
     for i in range(0,len(idx),3):
      a,b,c=(vs[idx[i+j]] for j in range(3))
      det=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1])
      if abs(det)<1e-8:continue
      u=((b[1]-c[1])*(px-c[0])+(c[0]-b[0])*(py-c[1]))/det
      v=((c[1]-a[1])*(px-c[0])+(a[0]-c[0])*(py-c[1]))/det
      if u>=0 and v>=0 and u+v<=1:z=max(z,u*a[2]+v*b[2]+(1-u-v)*c[2])
    assert z>-100,(px,py)
    return z
   def molten_smile(t):
    x=-22+44*t
    y=45.38189-7*wave(t)+.85*2/PI*math.asin(math.sin(7*PI*t))
    return(x,y,front_depth(x,y)+.9)
   curve(species,'glowing Cindore lower mouth seam','head',18,20,molten_smile,lambda t:4.9+1.2*wave(t),lambda t:1.9,lambda t,u,v:pigment(.09*soften((u-.45)*4),.99,0))
  else:
   # Authentic round golden central pellet core set into dark collar.
   oval(species,'faceted dark furnace core collar','body',(0,32,24),(18,18,7),lambda t,u,v:pigment(.02,.15,.95),18,24)
   pelletor_rear_furnace(species)
   oval(species,'bright molten circular pellet heart','body',(0,32,30),(13,13,4),lambda t,u,v:pigment(.16*clamp(v+.6),.98*(1-.16*clamp(v+.6)),0),20,24)
 else:
  # Adult's real flue is concave: continuous iron chimney, several
  # collars and inward downturn past the lip to soot-black bore floor.
  profile=[(0,72),(18,72),(18,77),(15,79),(15,83),(13,84),(13,89),(11,91),(12,94),(12,98),(9,98),(8,96),(7,91),(0,90)]
  def flue(t,a):
   k=min(len(profile)-2,int(t*(len(profile)-1)));u=t*(len(profile)-1)-k
   r=profile[k][0]*(1-u)+profile[k+1][0]*u;y=profile[k][1]*(1-u)+profile[k+1][1]*u
   heat=clamp((.84-t)*12)*clamp((t-.69)*16)
   band=clamp((.55+.45*math.cos((y-77)*PI*.42))*.6)
   # Cut an octagonal stack: still the same physically hollow flue,
   # preserving the radius at the cardinal faces and soot bore.
   sector=(a+PI/8)%(PI/4)-PI/8
   R=r*math.cos(PI/8)/math.cos(sector)
   return(R*math.cos(a),y,R*math.sin(a)),pigment(.13*band,.88*heat,.96*(1-heat))
  mesh_part(species,'hollow flared iron furnace chimney and recessed bore','crest',65,30,flue,0)
  # True dimensioned raised hearth surround and inset material core.
  rock(species,'armored furnace door surround','body',(0,33,23),(21,21,6),.5,.05,20,24,.19)
  def door(t,a):
   u,v=math.cos(a),math.sin(a);r=wave(t)**.32
   x=13*r*math.copysign(abs(u)**.36,u)
   y=33-15*math.copysign(abs(math.cos(PI*t))**.46,math.cos(PI*t))
   z=29+4*r*math.copysign(abs(v)**.46,v)
   edge=clamp((.72-abs(u))*6)*clamp((v+.1)*4)
   return(x,y,z),pigment(.025*edge,.96*edge,.98*(1-edge))
  mesh_part(species,'red furnace hearth door inset','body',18,22,door,0)
  # Hot inset hearth and steel grille strips remain integrated.
  def hearth(t,a):
   u,v=math.cos(a),math.sin(a);r=wave(t)**.31
   return(10*r*math.copysign(abs(u)**.45,u),33-12*math.copysign(abs(math.cos(PI*t))**.48,math.cos(PI*t)),32+3*r*math.copysign(abs(v)**.50,v)),pigment(.07,.98,0)
  mesh_part(species,'recessed glowing hearth core','body',18,22,hearth,0)
  for x in (-7,0,7):
   # Three intact steel cooling ribs below the actual uninterrupted
   # orange firebox window, no flame emblem silhouette.
   rock(species,'inset heat resistant hearth grille','body',(x,23,35),(2.6,2.3,1.4),.2,0,8,10,.4)
  for s in (-1,1):
   rock(species,'armored rear firebox corner buttress','body',(s*23,46,-20),(9,21,10),s,.12,18,20,.4)
  rear_firebox(species)
 for s in (-1,1):
  arm='left' if s<0 else 'right';tip='left_tip' if s<0 else 'right_tip';foot='foot_left' if s<0 else 'foot_right'
  if stage==2:shoulder_firebox(species,s,arm)
  else:rock(species,'heavy articulated ore shoulder',arm,(s*w,36 if stage==0 else 45,0),(14,11 if stage==0 else 17+3*stage,17+4*stage),s,.14,20,26,.52)
  rock(species,'faceted articulated ore fist',tip,(s*(w+10),25+2*stage,8),(14+6*(stage==2),13+3*stage,14+3*stage),s+2,.12,18,24,.46)
  rock(species,'weight bearing armored mining foot',foot,(s*(23 if stage<2 else 20),10,8),(17,10,20),s+3,.06,18,24,.4)
  if stage==2:
   for i in (-1,0,1):
    rock(species,'separate armored fist knuckle',tip,(s*44+i*8,25,24),(4,7,5),i,.04,10,12,.5)
    rock(species,'steel boot toe plate',foot,(s*20+i*8,8,23),(4,6,5),i,.03,10,12,.4)
scene['source']='Original Northstar ore starters: Cindore splitting cinder, Pelletor clustered ore heart, Mesablast armored furnace with hollow chimney and actual articulated fists.'
(out/'mining-starters.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'mining-starters.blend').resolve()),compress=True)
if '--mesh-only' in sys.argv:sys.exit(0)
for s in ('cindore','pelletor','mesablast'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))

scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=900;scene.render.resolution_y=820;scene.render.resolution_percentage=100;scene.world.color=(.24,.24,.24);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.25
for ob in coll.objects:ob.hide_render=ob.get('native_species')!='pelletor'
for loc,power,size in [((-3,-4,4),420,3),((4,-2,3),180,4),((1,4,4),260,3)]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=1.8;scene.camera=cam
for name,loc in [('front',(1.7,-4.5,1.6)),('rear',(-1.7,4.5,1.6)),('side',(4.6,0,1.5))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.47))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str((out/('pelletor-'+name+'.png')).resolve());bpy.ops.render.render(write_still=True)
