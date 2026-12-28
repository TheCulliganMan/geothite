"""F154 original native Minnesota snow buntings with articulated feather fans."""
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
 mats={'snowpip':(.161,.353,.808,1),'squallfin':(.161,.322,.808,1),'whitewhirl':(.192,.259,.776,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'snowpip':((.353,.871,1),(.161,.353,.808)),'squallfin':((.224,.906,.906),(.161,.322,.808)),'whitewhirl':((.259,.871,1),(.192,.259,.776))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def curve(species,name,joint,rows,sides,center,width,depth,colour,twist=None):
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
  if twist is not None:
   # Rotate the actual feather cross-section about its transported shaft;
   # the weather fan remains a solid closed vane but presents a pale face
   # in an honest oblique battle rather than a narrow edge.
   angle=twist(t);c=math.cos(angle);si=math.sin(angle)
   lateral,normal=c*lateral+si*normal,-si*lateral+c*normal
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)
for stage,species in enumerate(('snowpip','squallfin','whitewhirl')):
 small=stage==0;spiral=stage==2;y=48 if small else 52
 # A round real snow bunting body grows a broader shoulder and
 # tucked chest while keeping the bird's compact, non-eagle silhouette.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.63
  x=r*(26 if spiral else 24 if small else 23)*u
  yy=34+4*t+r*(24 if spiral else 21 if small else 20)*f
  zz=(-32+61*t) if spiral else (-30+56*t)
  chest=clamp((.4-f)*2.6)*clamp((t-.15)*3)
  top=clamp((f-.25)*2.5)
  if spiral:
   # Pale chest and broad upper mantle, blue saddle only on the rear.
   white=clamp(chest+.24*clamp((.24-f)*1.9))
   return(x,yy,zz),pigment(.98*white,.85*(1-max(white,top*.75)),.93*top*(1-white))
  return(x,yy,zz),pigment(.95*chest,.94*(1-max(chest,top*.78)),.95*top*(1-chest))
 mesh_part(species,'compact buoyant bird body','body',32,36,body,0)
 # White cheek, dark ear patch and icy crown are integral paint on
 # the actual gently curved plump head; no helmet or stacked spheres.
 def head(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.61
  x=r*(25 if spiral else 22 if small else 20)*u
  yy=(34+48*t) if spiral else (y-20+40*t)
  zz=(14+23*r*f) if spiral else (9+20*r*f)
  cheek=clamp((f-.06)*2.8)*clamp((.8-t)*3)
  patch=clamp(1-5*abs(abs(u)-.82))*clamp(1-4*abs(t-.43))
  white=cheek*(1-patch)
  upper=clamp((t-.58)*3.3)
  if spiral:
   # Strong snow-white cheek and crown from front AND rear, and separate
   # dark ear/cheek shape matching the authored 2D bird. The moving eye
   # is placed on this larger true face by the native expression rig.
   mask_radius=((abs(u)-.83)/.25)**2+((t-.43)/.22)**2
   side_mask=clamp((1.15-mask_radius)*3)*clamp((f+.50)*3)
   saddle=clamp((-f-.15)*2.5)*clamp((.72-t)*4)
   crown=clamp((t-.45)*3.5)*(.88+.12*max(0,f))
   cheek=clamp((f+.10)*2.1)*clamp((.86-t)*3.8)
   pale=max(cheek,crown)*(1-side_mask)*(1-saddle*.78)
   return(x,yy,zz),pigment(.98*pale,.87*(1-max(pale,side_mask,saddle*.78)),.72*saddle*(1-side_mask)+.12*side_mask)
  return(x,yy,zz),pigment(.96*max(white,.72*upper*(1-patch)),.90*(1-max(white,patch,upper*.62)),.95*patch+.45*clamp((-f-.5)*2)*(1-patch))
 mesh_part(species,'snow bunting rounded head','head',30,34,head,0)
 for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  up=1 if stage==1 else side
  # Actual arm shoulder body and leading edge. Adult banking posture
  # curved upward on one side and around belly on other.
  def wing(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.55
   if small:
    x=side*(12+12*t+r*8*f);yy=36-6*t+r*13*u;zz=7-28*t+r*5*f
   elif spiral:
    x=side*(12+28*t+15*wave(t)-4*t*t+r*5*f)
    yy=39+up*(20*t+11*wave(t))+r*11*u;zz=2-20*t+r*7*f
   else:
    x=side*(13+28*t+6*wave(t)+r*8*f)
    yy=38+25*t+8*wave(t)+r*12*u;zz=2-13*t+r*5*f
   edge=clamp((t-.23)*3.5)*clamp((abs(u)-.35)*2.2)
   if spiral:
    # Indigo leading bone and thin icy rim are physically continuous
    # with the feather vanes, visible from a rear-quarter camera.
    return(x,yy,zz),pigment(.33*edge,.88*edge+.17*(1-edge),.84*(1-edge))
   return(x,yy,zz),pigment(.79*edge,.80*(1-edge)*(.72 if small else .40),.95*(1-edge)*(.28 if small else .78))
  mesh_part(species,'curved leading wing and shoulder',arm,30,30,wing,0)
  count=3 if small else 5
  for i in range(count):
   # Each broad layered feather vane is sculpted with a raised central
   # shaft and physical overlap. Upper/lower wing retain native motion.
   def feather(t,a,i=i):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.70*(.78+.48*t)
    if small:
     x=side*(19+(11+3*i)*t+r*4*f)
     yy=35+(8-i*9)*t+r*7*u
     zz=4-(23+3*i)*t+r*7*u
    elif spiral:
     # Adult C bank: one fan curves high above crown, opposite folds
     # around lower body. Broad feather tips create clean contour.
     x=side*(25+26*wave(t)+(8*i+2)*t-23*t*t+r*4*f)
     yy=42+up*(8+((53-7*i) if up>0 else (30-4*i))*t+6*wave(t))+r*8*u
     zz=-4-(14+4*i)*t+r*7*f
    else:
     x=side*(22+(25+5*i)*t+r*4*f)
     yy=43+(49-10*i)*t+5*wave(t)+r*7*u
     zz=-4-(15+3*i)*t+r*7*f
    shaft=(.5+.5*math.cos(4*PI*u+1.2*t))**8
    zz+=1.2*r*shaft*f
    white=clamp((t-.32)*2.8)*clamp((.86-abs(u))*2.7)
    dark=clamp((.31-t)*3.2)
    return(x,yy,zz),pigment(.96*white,.95*(1-max(white,dark)),.94*dark*(1-white))
   if spiral:
    # Parallel transported feather frames keep the actual curved bank
    # broad and manifold through the C-shaped outer bend.
    def feather_path(t,i=i):
     # Broad curved C-fan with a genuinely separate arc of five
     # broad rounded tips. Roots stay across the existing distal
     # articulated wing; staggered depths expose the white faces
     # from the native battle rear/oblique view.
     endpoint_x=(9,22,35,49,61)[i]
     endpoint_y=(99,108,104,96,82)[i] if up>0 else (9,5,7,13,24)[i]
     start_x=30+2.1*i;start_y=42+up*(12+i*1.5)
     return(side*(start_x*(1-t)+endpoint_x*t+6*wave(t)),
       start_y*(1-t)+endpoint_y*t+(5 if up>0 else -2)*wave(t),
       -7+((-34-3*i) if up>0 else (30+2*i))*t+5*wave(t))
    def feather_colour(t,u,f,i=i):
     white=clamp((t-.27)*3.2)*clamp((1.02-abs(u))*3.1)
     dark=max(clamp((.29-t)*3.6),clamp((abs(u)-.68)*3.0)*clamp((.81-t)*5))
     if i==0:
      leading=max(clamp((.5+u)*1.5)*clamp((t-.1)*5),.86*clamp((t-.04)*5)*clamp((.98-abs(u))*4))
      dark=max(dark,leading);white*=1-leading*.90
     return pigment(.98*white,.91*(1-max(white,dark)),.98*dark*(1-white))
    curve(species,'broad snow feather vane',tip,26,24,feather_path,
      lambda t:12.6*(.86+.38*t),lambda t:5.0*(.85+.24*t),feather_colour,
      lambda t:side*(.52 if up>0 else .32)*wave(t)**.75)
   else:
    mesh_part(species,'broad snow feather vane',arm if small else tip,26,24,feather,0)
  # Sculpted actual bird hock and three grasping toes with thin skin;
  # feet are independently native articulated during landings.
  def hock(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.52
   return(side*(8+5*t)+r*4*u,21-17*t,3+5*t+r*4*f),pigment(.1*clamp(f),.82,.10)
  mesh_part(species,'bird hock',foot,18,20,hock,0)
  for i in (-1,0,1):
   def toe(t,a,i=i):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.55
    return(side*13+i*7*t+r*3*u,4+r*2*f,5+(15-3*abs(i))*t),pigment(.08*clamp(f),.89,.08)
   mesh_part(species,'grasping bird toe',foot,14,16,toe,0)
 # The adult's exactly THREE actual attached trailing feathers are
 # long elegant ribbon vanes; juvenile/teen retain shorter fans.
 for i in (-1,0,1):
  def tail(t,a,i=i):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.62*(.78+.48*t)
   x=i*4+(i*(30 if spiral else 15)+11*(1 if spiral else 0))*t+r*(10.5 if spiral else 7)*u
   yy=33+(6 if small else (29+8*i if spiral else 7))*t-(28 if spiral else 6)*t*t+r*4*f+(6*wave(t) if spiral else 0)
   zz=-11-((67+12*i) if spiral else (31 if small else 46))*t
   shaft=clamp(1-5*abs(u));edge=clamp((abs(u)-.58)*2.8)
   if spiral:
    panel=clamp((t-.10)*2.7)*(1-edge*.75)
    return(x,yy,zz),pigment(.98*panel,.92*(1-panel)*(1-clamp((.26-t)*4)),.90*clamp((.26-t)*4))
   return(x,yy,zz),pigment(.95*clamp((t-.18)*2.5)*(1-edge),.94*edge,.91*clamp((.25-t)*4))
  mesh_part(species,'attached tail feather streamer' if spiral else 'short attached tail feather','body',30,24,tail,0)
scene['source']='Actual approved F154 Minnesota snow bunting line; original anatomy and wing motion'
(out/'bunting-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'bunting-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))