"""Original Northstar taconite armored ore dragons; native sculpt surfaces."""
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
 mats={'taconib':(8/31,11/31,15/31,1),'pelletank':(6/31,9/31,13/31,1),'taconarch':(5/31,7/31,12/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'taconib':((19/31,15/31,13/31),(8/31,11/31,15/31)),'pelletank':((17/31,20/31,24/31),(6/31,9/31,13/31)),'taconarch':((15/31,22/31,25/31),(5/31,7/31,12/31))};light,dark=pals[species];sums=[];parts_c=[];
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




for stage,species in enumerate(('taconib','pelletank','taconarch'),1):
 # A longitudinal animal torso, with muscular flanks below real
 # articulated mineral armor. Increasing bulk is in the native rig
 # scale and physical morphology, not a biped ore golem recolor.
 def body(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.51
  return(r*(25+stage*3)*u,35+r*(23+stage*1.3)*v,-56+95*t),pigment(.035,.27*clamp(v+.4),.97*clamp(.65-v))
 mesh_part(species,'continuous long ore dragon ribcage','body',24,26,body,0)
 def neck(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.51
  return(r*(21+2*stage)*u,39+11*t+r*(20-1.5*t)*v,5+38*t),pigment(.03,.92*clamp(v+.45),.93*clamp(.76-v))
 mesh_part(species,'strong sloping mineral-armored neck','body',18,20,neck,0)
 # Long reptilian wedge front, articulated lower jaw, broad ridged brows.
 def skull(t,a):
  u=math.cos(a);v=math.sin(a);r=wave(t)**.49
  width=(24+2.8*stage)*(1-(.34 if stage==3 else .17 if stage==2 else .24)*t)
  x=r*width*math.copysign(abs(u)**.73,u)
  y=57-(12 if stage==1 else 8 if stage==2 else 7)*t+r*(20-10*t)*math.copysign(abs(v)**(.76 if stage<3 else .49),v)
  z=19+54*t
  ridge=clamp((.15-abs(abs(u)-.48))*10)*clamp(v+.65)
  if stage==2:
   # Slate armored muzzle keeps narrow dark nasal rim and cheek facets.
   muzzle=clamp((t-.63)*4.0)*clamp((.26-v)*3.5)
   side=clamp((abs(u)-.72)*4)*clamp((.52-v)*2.4)
   ridge=max(ridge,muzzle*.94,side*.80)
  return(x,y,z),pigment(.035,.96*(1-ridge),.95*ridge)
 mesh_part(species,'angular long reptile skull and integrated snout','head',30,30,skull,0)
 oval(species,'moving broad armored reptile lower jaw','jaw',(0,36,52),(17,8,23),lambda t,u,v:pigment(.05,.2*clamp(v),.95),18,26)
 for s in (-1,1):
  curve(species,'upper jaw individual ivory fang','head',16,14,lambda t,s=s:(s*(12-2*t),42-10*t,66+2*t),lambda t:3*(1-.8*t),lambda t:3*(1-.8*t),lambda t,u,v:pigment(.97,.02,0))
  curve(species,'armored sweeping reptilian cheek flange','head',22,20,lambda t,s=s:(s*(16+9*t),52+15*t,44-27*t),lambda t:8*(1-.68*t),lambda t:6*(1-.6*t),lambda t,u,v:pigment(.04,.93*clamp(v+.67),.97*clamp(-v+.25)))
  joint='crest' if stage==3 else 'head'
  if stage<3:curve(species,'tapered faceted backward horn',joint,22,20,lambda t,s=s:(s*(12+(6+stage*4)*t),66+(12+stage*5)*t,26-15*t),lambda t:8*(1-.82*t),lambda t:7*(1-.77*t),lambda t,u,v:pigment(.03,.23*clamp(v),.99*clamp(.83-v*.18)))
  if stage>=2:
   curve(species,'raised mineral brow ridge','head',20,18,lambda t,s=s:(s*(6+10*t),67+(5 if stage==2 else 8)*t,50-26*t),lambda t:5.7*(1-.62*t),lambda t:4.5*(1-.55*t),lambda t,u,v:pigment(.04,.96,.1))
  if stage==3:
   # F050's adult crown has exactly two broad swept mineral blades,
   # not a cluster of horns. Flat face folds and one dark underside.
   def crown(t,a):
    r=wave(t)**.46;u=math.cos(a);v=math.sin(a)
    x=s*(12+20*t)+r*(10-3*t)*u
    y=62+31*t+r*(10.2-5.9*t)*v+2.8*r*(1-u*u)
    z=51-78*t
    return (x,y,z),pigment(.025,.96*clamp((v+.42)*2),.98*clamp((.45-v)*2))
   mesh_part(species,'mature fluted ore crown swept shield blade','crest',30,26,crown,0)
 # Distinct graduated armor: the approved adult has three large
 # overlapping smooth scallops rather than four narrow spiked bands.
 for k in range(3 if stage==3 else stage+1):
  z=(12-k*23) if stage==3 else 13-k*17
  y=(61-k*4) if stage==3 else 54-k*4
  def plate(t,a,z=z,y=y,k=k):
   u=-math.cos(PI*t);r=wave(t)**.52;f=math.cos(a);v=math.sin(a)
   if stage==3:
    # Substantial dorsal mineral plates, each wrapping down both flanks.
    # The rounded edge narrows toward the flank. Dark seams remain open visually.
    x=u*(37-1.5*k)
    py=y-19*u*u+r*(15-1.5*k)*v
    pz=z-10*u*u+r*(19-1.7*k)*f-3*r*v
    lip=clamp((-f-.64)*5)*clamp(v+.95)
    pigment_light=clamp((v+.42)*2)*(.96-.66*lip)
    return(x,py,pz),pigment(.025,pigment_light,.97*(1-pigment_light))
   if stage==2:
    # Mid-stage original has jagged angular pellet boulders with dark
    # separated slabs, rather than peaked dragon fins like its baby.
    x=u*32.4
    f=math.copysign(abs(f)**.28,f);v=math.copysign(abs(v)**.34,v)
    shoulders=.55+.45*clamp(1-abs(u)*1.8)
    py=y-15*u*u+r*(13+6*shoulders)*v
    pz=z-8*u*u+r*14.8*f-4*r*v
    lip=clamp((abs(f)-.83)*8)*clamp(v+.92)
    crease=clamp((.15-abs(abs(u)-.47))*8)*clamp(v+.85)
    side=clamp((v+.62)*2.4)
    shade=max(lip*.90,crease*.62,1-side)
    return(x,py,pz),pigment(.03,.96*(1-shade),.98*shade)
   crest=math.exp(-(u/.27)**2)
   x=u*(27+2.7*stage)
   py=y-15*u*u+r*(12+stage*2+7*crest-2.3*math.exp(-((abs(u)-.33)/.11)**2))*v
   pz=z-8*u*u+r*(13+2*stage)*f-6*r*v
   lip=clamp((-f-.48)*3)*clamp(v+.6)
   ridge=clamp((.17-abs(abs(u)-.33))*9)*clamp(v+.25)
   return(x,py,pz),pigment(.05*clamp(v),.97*(1-max(lip,ridge)),.96*max(lip,ridge))
  mesh_part(species,'overlapping wrapped taconite dorsal armor scute','body',24 if stage==3 else 18,26 if stage==3 else 20,plate,0)
 # Long articulated taper and armored ore tail fan, curling upward.
 curve(species,'long muscular armored ore dragon tail','brush',28,20,lambda t:(16*t*t,31-13*t+8*t**5,-30-58*t),lambda t:19*(1-.70*t),lambda t:16*(1-.71*t),lambda t,u,v:pigment(.04,.28*clamp(v+.5),.95*clamp(.78-v*.3)))
 for k in range(stage):
  curve(species,'overlapping armored tail scute','brush',18,20,lambda t,k=k:(6+k*4+6*t,32-k*3+7*t,-44-k*11-14*t),lambda t:(13-k*2)*(1-.62*t),lambda t:8*(1-.57*t),lambda t,u,v:pigment(.04,.96,.12))
 if stage==3:
  # Tail is a substantial plate rising and curling inward, not a thin thorn.
  curve(species,'upturned tapered armored tail tip','brush',32,28,lambda t:(12+13*math.sin(PI*t),22+35*t,-74-27*math.sin(PI*t)+6*t),lambda t:16*(1-.34*t),lambda t:9*(1-.48*t),lambda t,u,v:pigment(.03,.95*clamp(v+.75),.97*clamp(-v+.30)))
 else:
  curve(species,'upturned tapered armored tail tip','brush',22,22,lambda t:(12+22*t,22+25*t,-74-29*t),lambda t:11*(1-.81*t),lambda t:10*(1-.78*t),lambda t,u,v:pigment(.04,.96*clamp(v+.7),.98*clamp(-v+.2)))
 for s in (-1,1):
  # Four grounded animal legs with large mineral shoulder plates
  # continuous to the joints and articulated individual ivory claws.
  arm='left' if s<0 else 'right'
  if stage==3:
   oval(species,'moving armored shoulder mineral plate',arm,(s*24,38,16),(17+stage,17,17),lambda t,u,v,s=s:pigment(.025,.96*clamp((s*u-.1)*4),.97*clamp((.52-s*u)*4)),16,18)
  elif stage==2:
   def shoulder(t,a):
    r=wave(t);u=math.cos(a);v=math.sin(a)
    x=s*24+r*19*math.copysign(abs(u)**.40,u)
    y=38-17*math.cos(PI*t)
    z=16+r*17*math.copysign(abs(v)**.37,v)
    facet=clamp((s*u-.12)*4)*clamp((.82-abs(math.cos(PI*t)))*5)
    return(x,y,z),pigment(.03,.96*facet,.98*(1-facet))
   mesh_part(species,'moving armored shoulder mineral plate',arm,16,18,shoulder,0)
  else:
   oval(species,'moving armored shoulder mineral plate',arm,(s*24,38,16),(17+stage,17,17),lambda t,u,v:pigment(.035,.85*clamp(v+.3),.97*clamp(.63-v)),16,18)
  if stage==2:
   def haunch(t,a):
    r=wave(t);u=math.cos(a);v=math.sin(a)
    x=s*25+r*15*math.copysign(abs(u)**.40,u)
    y=43-15*math.cos(PI*t)
    z=-28+r*15*math.copysign(abs(v)**.38,v)
    p=clamp((s*u-.03)*4)*clamp((.86-abs(math.cos(PI*t)))*5)
    return(x,y,z),pigment(.03,.97*p,.98*(1-p))
   mesh_part(species,'rear ore haunch facet','body',16,20,haunch,0)
  elif stage>1:
   oval(species,'rear ore haunch facet','body',(s*25,43,-28),(15,15,15),lambda t,u,v,s=s:pigment(.025,.96*clamp((s*u-.1)*4),.97*clamp((.52-s*u)*4)) if stage==3 else pigment(.04,.91*clamp(v+.55),.94*clamp(-v+.29)),16,20)
  for joint,z in [('foot_'+('left' if s<0 else 'right'),24),('hind_'+('left' if s<0 else 'right'),-34)]:
   curve(species,'weight-bearing muscular ore dragon leg',joint,16,18,lambda t,s=s,z=z:(s*(23+5*t),40-32*t,z+4*t),lambda t:12+stage*(1-.27*t),lambda t:12*(1-.24*t),lambda t,u,v:pigment(.04,.91*clamp(v+.45),.96*clamp(.7-v)))
   oval(species,'broad planted mineral armored foot',joint,(s*28,8,z+10),(15,8,17),lambda t,u,v:pigment(.035,.16,.97),12,16)
   for k in (-1,0,1):
    curve(species,'individual ivory ore dragon claw',joint,12,12,lambda t,s=s,z=z,k=k:(s*28+k*(8+2*t),8-5*t,z+21+(12-k*k*4)*t),lambda t:4*(1-.74*t),lambda t:4*(1-.72*t),lambda t,u,v:pigment(.96,.04,0))

scene['source']='Original Northstar Taconib, Pelletank and Taconarch; quadruped armored ore dragons with approved brown/slate/cold blue mineral palettes, progressive scutes and actual independent claws.'
(out/'taconite-dragons.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'taconite-dragons.blend').resolve()),compress=True)
for s in ('taconib','pelletank','taconarch'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))
