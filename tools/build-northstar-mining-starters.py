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
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],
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
  spec=clamp((u*.5+f*.3+v*.7)*.25+.1)
  return(c[0]+x,c[1]+y,c[2]+z),pigment(.06*spec+.31*fire, .98*fire,.94*(1-fire)*(.89+spec*.11))
 mesh_part(species,name,joint,rows,sides,sample,0)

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
   return(x,y,z),pigment(.12*fire*clamp(t-.35),.98*fire,.97*(1-fire))
  mesh_part(species,'splitting molten iron ore crown','crest',28,24,crown,0)
  for s in (-1,1):
   for k in range(3):
    rock(species,'back ore pellet with chipped facets','body',(s*(w-7*k),22+18*k,-19+2*k),(13,13,12),k+s,.48 if stage==0 else .26,14,18)
    if stage==1:
     rock(species,'separate brown iron pellet shoulder','left' if s<0 else 'right',(s*(w+7-6*k),28+12*k,8),(12,12,12),k-s,.27,14,18)
  if stage==0:
   # Physical zigzag in molten seam follows rear armor curvature
   
   curve(species,'glowing Cindore lower mouth seam','head',18,20,lambda t:(-18+36*t,43-7*wave(t),21+5*wave(t)),lambda t:4.5,lambda t:3.5,lambda t,u,v:pigment(.15,.97,.03))
  else:
   # Authentic round golden central pellet core set into dark collar.
   oval(species,'faceted dark furnace core collar','body',(0,32,24),(18,18,7),lambda t,u,v:pigment(.02,.15,.95),18,24)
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
   return(r*math.cos(a),y,r*math.sin(a)),pigment(.03*band,.88*heat,.96*(1-heat))
  mesh_part(species,'hollow flared iron furnace chimney and recessed bore','crest',65,30,flue,0)
  # True dimensioned raised hearth surround and inset material core.
  rock(species,'armored furnace door surround','body',(0,33,23),(21,21,6),.5,.05,20,24,.27)
  rock(species,'red furnace hearth door inset','body',(0,33,29),(12,15,4),.8,.96,18,22,.32)
  # Hot inset hearth and steel grille strips remain integrated.
  oval(species,'recessed glowing hearth core','body',(0,33,32),(10,12,3),lambda t,u,v:pigment(.09,.99,.0),18,22)
  for x in (-7,0,7):
   rock(species,'inset heat resistant hearth grille','body',(x,28,35),(1.2,8,1.4),.2,0,8,10,.4)
  for s in (-1,1):
   rock(species,'armored rear firebox corner buttress','body',(s*23,46,-20),(9,21,10),s,.12,18,20,.4)
  for y in (31,40,49):
   oval(species,'rear heat exhaust cooling louver','body',(0,y,-32),(15,2.5,4),lambda t,u,v:pigment(.04,.95,.05),12,22)
 for s in (-1,1):
  arm='left' if s<0 else 'right';tip='left_tip' if s<0 else 'right_tip';foot='foot_left' if s<0 else 'foot_right'
  rock(species,'heavy articulated ore shoulder',arm,(s*w,45 if stage<2 else 49,0),(14+7*(stage==2),17+3*stage,17+4*stage),s,.14,20,26,.52)
  rock(species,'faceted articulated ore fist',tip,(s*(w+10),25+2*stage,8),(14+6*(stage==2),13+3*stage,14+3*stage),s+2,.12,18,24,.46)
  rock(species,'weight bearing armored mining foot',foot,(s*(23 if stage<2 else 20),10,8),(17,10,20),s+3,.06,18,24,.4)
  if stage==2:
   oval(species,'red embedded shoulder furnace indicator',arm,(s*35,53,24),(9,10,4),lambda t,u,v:pigment(.12,.98,.08),16,20)
   for i in (-1,0,1):
    rock(species,'separate armored fist knuckle',tip,(s*44+i*8,25,24),(4,7,5),i,.04,10,12,.5)
    rock(species,'steel boot toe plate',foot,(s*20+i*8,8,23),(4,6,5),i,.03,10,12,.4)
scene['source']='Original Northstar ore starters: Cindore splitting cinder, Pelletor clustered ore heart, Mesablast armored furnace with hollow chimney and actual articulated fists.'
(out/'mining-starters.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'mining-starters.blend').resolve()),compress=True)
for s in ('cindore','pelletor','mesablast'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))
