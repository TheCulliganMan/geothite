"""F009 original red-pine seed and resin lantern guardian native Blender sculpts."""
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
 mats={'pinit':(.420,.259,.129,1),'pitchwick':(.094,.420,.224,1),'pyropine':(.094,.322,.259,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'pinit':((.420,.710,.259),(.420,.259,.129)),'pitchwick':((1,.647,.161),(.094,.420,.224)),'pyropine':((1,.518,.129),(.094,.322,.259))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def mature_flame(t,a):
 # Broad, tapered white interior is visible in the approved native
 # front AND rear. Four soft directional lobes keep the white core
 # readable from the oblique battle camera without a flat stripe.
 u=math.cos(a);f=math.sin(a)
 core=clamp((t-.16)*7)*clamp((.79-t)*6)
 # Do not paint a horizontal white belt. Four lengthwise pointed
 # tongues with orange gutters ensure every oblique view sees at
 # least one actual flame core with its own bright tapered outline.
 lobe=clamp((math.cos(4*a+.30+.65*t)-(.66-.73*core))*3.4)
 white=.96*core*lobe
 return pigment(white,.98*(1-white),.006)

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
  r=wave(t)**.47
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)
for stage,species in enumerate(('pinit','pitchwick','pyropine')):
 # Seed is round; adolescent slim live trunk and mature broad guardian.
 def trunk(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.40
  radius=(25-9*t if stage==0 else (17-4*t if stage==1 else 24-6*t))
  furrow=(.5+.5*math.cos(7*a-4*t))**6
  x=u*r*(radius-1.6*furrow);yy=7+(59 if stage==0 else 71)*t
  zz=-3+r*(radius-2-1.3*furrow)*f
  if stage==0:return(x,yy,zz),pigment(.09*clamp((f-.4)*2),0,.96)
  seam=clamp(1-8*abs(u-.26*math.sin(6*t)))*clamp((f-.08)*3)*clamp(1.4-2*t)
  core=clamp(1-16*abs(u-.26*math.sin(6*t)))*seam
  return(x,yy,zz),pigment(.80*core,.97*seam*(1-core),.97*(1-seam))
 mesh_part(species,'heartwood body','body',36,36,trunk,0)
 # Low face integrated the cone/trunk just beneath the crown.
 def head(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.63
  x=r*(23 if stage==0 else (17 if stage==1 else 21))*u
  yy=23+35*t;zz=1+r*(22 if stage==0 else 19)*f
  bark=clamp((f-.78)*3)*.25
  return(x,yy,zz),pigment(.12*bark,.1*bark,.96)
 mesh_part(species,'living bark face','head',30,32,head,0)
 if stage in (0,2):
  # Four large cone scales at seed stage; three thick large mature
  # chest/back armor scales. Each closed wrap has a broad rounded lip
  # with a curling asymmetric lower edge, not an animal pine hat.
  count=4 if stage==0 else 3
  for i in range(count):
   def scale(t,a,i=i):
    # One broad overlapping woody scale, not a circular necklace.
    # Different azimuths let the scales wrap around front and rear.
    from mathutils import Vector
    az=[0,.89,-.89,PI][i] if stage==0 else [0,.91,-.91][i]
    outward=Vector((math.sin(az),0,math.cos(az)))
    lateral=Vector((math.cos(az),0,-math.sin(az)))
    u=math.cos(a);f=math.sin(a);r=wave(t)**.60
    y0=([9,23,32,34][i] if stage==0 else [13,26,35][i])
    h=(21 if stage==0 else 27)
    width=(18 if stage==0 else 22)
    # Petal curls slightly outward at the lower taper and folds back
    # deeply into the underlying trunk at its rounded top.
    center=outward*(13+8*wave(t)+4*(1-t))+Vector((0,y0+h*t,0))
    point=center+lateral*(width*r*u)+outward*(r*(6+1.7*abs(u))*f)
    rim=clamp((f-.14)*2.6)*clamp((abs(u)-.55)*2.2)
    sheen=.48*rim
    if stage==2:
     seam=clamp(1-7.5*abs(t-(.21+.115*u)))*clamp((f+.32)*4)
     thin=clamp(1-20*abs(t-(.19+.115*u)))*seam
     return tuple(point),pigment(.16*thin,.98*seam*(1-.16*thin),.95*(1-seam))
    return tuple(point),pigment(sheen,.16*rim if stage==2 else 0,.96*(1-sheen))
   mesh_part(species,'overlapping cone scale','head' if stage==0 and i>=2 else 'body',24,32,scale,0)
  if stage==2:
   # The mature source rear explicitly shows three overlapping
   # orange-edged scales. The original front-only three lofts left
   # the rear body as an unmarked capsule in native battle.
   for i in range(3):
    def rear_scale(t,a,i=i):
     from mathutils import Vector
     az=PI+[-.18,.20,-.12][i]
     outward=Vector((math.sin(az),0,math.cos(az)))
     lateral=Vector((math.cos(az),0,-math.sin(az)))
     u=math.cos(a);f=math.sin(a);r=wave(t)**.58
     center=outward*(12+9*wave(t)+5*(1-t))+Vector((0,[10,23,35][i]+26*t,0))
     point=center+lateral*(22*r*u)+outward*(r*(6+1.8*abs(u))*f)
     # A diagonal orange resin seam follows the actual raised lip,
     # not a broad color fill. Upper shoulder still overlaps trunk.
     seam=clamp(1-5.6*abs(t-(.20+.115*u)))*clamp((f+.34)*4)
     thin=clamp(1-20*abs(t-(.19+.115*u)))*seam
     return tuple(point),pigment(.28*thin,.96*seam*(1-.28*thin),.94*(1-seam))
    mesh_part(species,'rear overlapping resin-edged cone scale','body',16,20,rear_scale,0)

 if stage>0:
  # Whorled living needles as coherent botanical canopy masses, with
  # actual radial lobed silhouette and raised narrow stem ridges.
  tiers=3 if stage==1 else 4
  for i in range(tiers):
   def hood(t,a,i=i):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.48*(1.22-.65*t)
    radius=(30-5*i+(6 if stage==2 else 0))
    branches=(.5+.5*math.cos(9*a+.66*i))**6
    rad=r*radius*(.70+.28*branches)
    if stage==1:
     # Adolescent sapling's three pointed, sparse needle skirts. The
     # established nine lobes overlap across its real canopy;
     # sharpen their radial branches without making a second adult.
     phase=(9*a+.66*i)%(2*PI);tooth=1-abs(phase-PI)/PI
     branches=(1-tooth)**1.4
     rad=r*radius*(.53+.45*branches)
    if stage==2:
     # Mature pine is cut into genuine sharply tapering bough fans,
     # not a stack of inflated round pinecone scales. Nine regularly
     # alternating angular silhouettes appear from every bearing.
     phase=(9*a+.66*i)%(2*PI);tooth=1-abs(phase-PI)/PI
     branches=(1-tooth)**1.7
     rad=r*radius*(.49+.49*branches)
    x=rad*u+1.9*i
    yy=48+i*12+24*t-6*r*branches
    if stage==2: yy-=7*branches*r*(1-t)
    if stage==1: yy-=5*branches*r*(1-t)

    zz=rad*f*(.992868 if stage==2 else 1.)-3
    if stage==1 and i==0 and zz<-3:zz=-3+(zz+3)*27.01128/26.42644
    vein=(.5+.5*math.cos(9*a+.66*i+.9*t))**10
    # The active dark-green shade is the real canopy ink, white glints
    # and tiny resin traces limited to needle high points.
    return(x,yy,zz),pigment(.15*vein*clamp((-f+.1)*2),.08*vein,.95)
   mesh_part(species,'scalloped living pine whorl','crest',28 if stage==2 else 30,36 if stage==2 else 40,hood,0)
 for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  # Rooted feet, no detached shoe. Two thick toes on each mature root.
  def root(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.51
   x=side*(3+24*t)+r*(9+stage)*u
   yy=19-14*t+r*6*f;zz=2+18*t+3*wave(t)
   return(x,yy,zz),pigment(.06*clamp(f),.14*clamp(f) if stage>0 else 0,.95)
  mesh_part(species,'grounded living root','foot_left' if side<0 else 'foot_right',26,28,root,0)
  def toe(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.56
   return(side*(9+13*t)+r*7*u,10-7*t+r*4.5*f,8+16*t),pigment(.08*clamp(f),0,.96)
  mesh_part(species,'secondary root toe',foot,22,24,toe,0)
  if stage==0:
   # Seed's two short green needle arms, not branches with flames.
   def leaf(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.65
    return(side*(17+21*t)+r*7*u,29-10*t+r*5*f,4+8*t),pigment(.22*clamp(f),.96*(1-.22*clamp(f)),0)
   mesh_part(species,'needle leaf arm',arm,24,24,leaf,0)
   # Bold paired needle eyebrows, face-bound for natural head motion.
   def brow(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.64
    return(side*(7+17*t)+r*5*u,47+12*t+r*4*f,20+3*t),pigment(.15*clamp(f),.96,0)
   mesh_part(species,'green needle brow','head',22,24,brow,0)
  else:
   # Living torch branch bends up from trunk; connected anatomical
   # branch translates into closed amber resin droplet on wrist owner.
   reach=(42 if stage==1 else 54);lamp_y=(41 if stage==1 else 38+8*side)
   def branch(t):
    return(side*(13+(reach-13)*t),28+(lamp_y-28)*t-9*wave(t),3+10*t)
   curve(species,'resin-bearing living branch',arm,30,28,branch,lambda t:8-4*t,lambda t:7-3*t,lambda t,u,f:pigment(.12*clamp(f),.14*clamp(f),.95))
   def lamp(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.64*(1.35-.52*t)
    x=side*reach+r*(14 if stage==1 else 16)*u
    yy=lamp_y-9+44*t;zz=13+r*10*f
    if stage==2:
     # Slightly swept, asymmetrical tips retain the existing organ
     # dimensions and exact branch pivot, not a toy-like round pear.
     flare=1+.035*math.sin(3*a+8*t)*wave(t)
     tip_bias=clamp((t-.60)/.40)**2
     # Breaking asymmetrical flame tongue; a secondary curl follows
     # the rising outer wall rather than a circular pear shoulder.
     r*=1.14-.82*clamp((t-.36)/.64)
     lobe=1+.22*math.sin(3*a+6*t)*wave(t)
     lean=side*6*math.sin(PI*t)*t+side*6*tip_bias
     x=side*(reach+4.2*tip_bias)+r*16*u*flare*lobe*(.98554 if side<0 else 1.004124)+lean
     # Preserve authored neutral width around the real wrist pivot.
     x=side*reach+(x-side*reach)*((71.73837-54)/(76.22404-54) if side<0 else (71.73835-54)/(79.81336-54)) if side*x>reach else x

     yy+=8*wave(t)*clamp((t-.34)*2)*(.5+.5*math.cos(2*a+7*t))**3
     zz=13+r*10*f*flare*lobe-3.3*t*t-2.3*tip_bias
     return (x,yy,zz),mature_flame(t,a)
    # Shorter young flames have a straight single crest and a pale
    # interior on both fore and aft faces. Genuine cross-section taper
    # and asymmetrical sides, not an orange opaque teardrop.
    r*=1.18-.78*clamp((t-.35)/.65)
    flick=1+.16*math.sin(3*a+5*t)*wave(t)
    x=side*(reach+4.0*t*t)+r*14*u*flick
    # Keep the original neutral geometry bounds around the real wrists.
    if side*x>reach:
     x=side*reach+(x-side*reach)*((57.52106-42)/(58.75611-42) if side<0 else (57.52107-42)/(62.81843-42))
    zz=13+r*10*f*flick-3*t*t
    if zz>13:zz=13+(zz-13)*11.08648/13.38796
    yy+=4.5*wave(t)*clamp((t-.30)*2)*(.5+.5*math.cos(2*a+6*t))**3
    core=clamp((t-.10)*6)*clamp((.82-t)*5)
    wick=clamp((abs(f)-.36)*3)*core*clamp((.80-abs(u-.10*math.sin(PI*t)))*2)
    return(x,yy,zz),pigment(.97*wick,.98*(1-wick),.008)
   mesh_part(species,'closed resin lantern organ',tip,28 if stage==2 else 32,28 if stage==2 else 32,lamp,0)
 if stage==0:
  # One single unlit green resin teardrop physically connected to
  # asymmetrically rising flexible needle stem.
  def budstem(t):return(2+20*t,58+29*wave(t)+14*t,-1+6*t)
  curve(species,'unlit seed bud stem','crest',24,22,budstem,lambda t:5-2*t,lambda t:4,lambda t,u,f:pigment(.12*clamp(f),.95,0))
  def bud(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.55*(1.30-.55*t)
   return(22+r*11*u,62+29*t,6+r*9*f),pigment(.83*clamp((f-.65)*4)*clamp((t-.4)*4),.96,0)
  mesh_part(species,'single unlit resin bud','crest',27,28,bud,0)
  for side in (-1,1):
   def needle(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.62
    return(side*(3+20*t)+r*5*u,56+20*t,2+r*4*f),pigment(.12*clamp(f),.96,0)
   mesh_part(species,'short crown needle','crest',20,22,needle,0)
 if stage==2:
  # Third elevated, offset lantern on its own existing RIGHT_CREST
  # hinge, never a free flame growing from the crown.
  def high_branch(t):return(11+32*t+9*wave(t),64+37*t+10*wave(t),-7+3*t)
  curve(species,'high resin-bearing living branch','crest_right',30,28,high_branch,lambda t:8-4*t,lambda t:7-3*t,lambda t,u,f:pigment(.10*clamp(f),.12*clamp(f),.96))
  def highlamp(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.64*(1.35-.52*t)
   flare=1+.035*math.sin(3*a+8*t)*wave(t)
   tip_bias=clamp((t-.60)/.40)**2
   r*=1.14-.82*clamp((t-.36)/.64)
   lobe=1+.22*math.sin(3*a+6*t)*wave(t)
   lean=6*math.sin(PI*t)*t+6*tip_bias
   rise=8*wave(t)*clamp((t-.34)*2)*(.5+.5*math.cos(2*a+7*t))**3
   return(43+4.2*tip_bias+r*16*u*flare*lobe+lean,92+43*t+rise,-4+r*11*f*flare*lobe-3.3*t*t-2.3*tip_bias),mature_flame(t,a)
  mesh_part(species,'closed resin lantern organ','crest_right',28,28,highlamp,0)
scene['source']='Original Minnesota F009 seed, sapling and resin-lantern pine guardian / approved anatomical forms'
(out/'pine-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'pine-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))

