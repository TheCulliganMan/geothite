"""F084 original actual Minnesota sturgeon ancestry and rescue guardian."""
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
 mats={'scutlet':(.224,.388,.451,1),'barbelisk':(.192,.322,.549,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'scutlet':((.647,.776,.647),(.224,.388,.451)),'barbelisk':((.549,.741,.776),(.192,.322,.549))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def arc(v,p):return math.copysign(abs(v)**p,v)
def tapered(t):return min(1,t*7)*(1-t)**.92
def band(t):return (.5+.5*math.cos(2*PI*t))**9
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
for species,adult in [('scutlet',False),('barbelisk',True)]:
 length=54 if adult else 38
 # Genuine elongated sturgeon trunk: rounded juvenile belly and
 # longer tapered adult caudal peduncle, with broad dorsal keel.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  shoulder=.76+.28*math.exp(-((t-.68)/.24)**2)
  if adult:
   # Adult has visible broad dark mineral rows across the flanks
   # rather than a generic slender striped catfish. Each rib follows
   # the actual native body surface; the existing lateral scutes retain
   # root overlap and project as individual plates over these ribs.
   flank=clamp((abs(u)-.30)*3.4)*(.5+.5*math.cos(2*PI*(t*5+.25*abs(f))))**3.2
   relief=.07*flank*clamp((t-.08)*5)*clamp((.95-t)*5)
   x=r*26*shoulder*arc(u,.76)*(.82+.18*abs(f))*(1+relief)
   y=37+4*t+r*18*shoulder*arc(f,.73)+1.7*flank*wave(t)*f
   z=-length*.64+(length*.64+44)*t
   dorsal=clamp((f-.24)*2.5)
   edge=clamp((abs(u)-.45)*3)*band(t*5+.32*f+.10)
   armor=max(.92*dorsal,.94*flank)
   return(x,y,z),pigment(.28*edge,.96*(1-armor),.96*armor)
  x=r*(25 if adult else 25)*shoulder*u
  y=37+4*t+r*(18 if adult else 20)*shoulder*f
  z=-length*.64+(length*.64+44)*t
  pale=clamp((-f-.22)*2.6);dorsal=clamp((f+.11)*2.5)
  # Scute markings are anatomical, sparse shadow around each larger ridge.
  flank=clamp((abs(u)-.52)*2.1)*(.5+.5*math.cos(2*PI*t*(7 if adult else 4)+.45*f))**7
  return(x,y,z),pigment(.17*pale,.96*(1-max(dorsal*.55,flank)),.96*max(dorsal*.55,flank))
 mesh_part(species,'streamlined sturgeon trunk','body',36,32,body,0)
 # Flat, long actual sturgeon rostrum. Broad rear skull tapers smoothly
 # into the extended pointed snout; no square head block.
 def head(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.54
  if adult:
   x=r*30*(1-.52*t)*arc(u,.70)
   y=39+4*t+r*(17-9*t)*arc(f,.64)
   z=15+62*t
   # The original shovel head is a flattened armored wedge. Preserve
   # extreme original head width and the forward point, but compress
   # upper/downward snout cross-section beyond the true eye sockets.
   shovel=clamp((t-.66)*3.2)
   y=39+4*t+(y-39-4*t)*(1-.46*shovel)
   dark=clamp((f-.40)*2.5)*clamp((.93-t)*4)
   brow=clamp((abs(u)-.60)*4)*band(t*2.1+.1)*clamp(f+.4)
   panel=clamp((f-.08)*3)*band(t*3.2+.08*abs(u))
   white=.47*panel+.55*brow
   armor=max(.92*dark,.72*panel)
   return(x,y,z),pigment(white,.97*(1-armor)*(1-white),.95*armor*(1-white))
  width=(29 if adult else 27)*(1-.52*t)
  x=r*width*u
  y=39+4*t+r*(16-8*t)*f
  z=15+62*t
  dorsal=clamp((f-.12)*2.7)
  gleam=clamp(1-8*abs(abs(u)-.36))*dorsal*clamp((t-.2)*2.6)
  edge=clamp((abs(u)-.6)*3)*clamp((.78-t)*2)
  return(x,y,z),pigment(.65*gleam,.97*(1-max(gleam,edge)),.95*edge)
 mesh_part(species,'long flattened sturgeon rostrum','head',36,32,head,0)
 # Four individual flexible sensory barbels genuinely descend from
 # below snout. Rounded ends, no fangs or detached spikes.
 for i in (-3,-1,1,3):
  def sensor(t,i=i):
   return(i*(5+.55*t),35-(28 if adult else 18)*t,56+12*t-4*wave(t))
  curve(species,'pendant sensory barbel','head',24,22,sensor,lambda t:(2.55-1.35*t if adult else 4.3-2*t),lambda t:(2.65-1.3*t if adult else 4.0-1.8*t),lambda t,u,f:pigment(.50*clamp((f+.12)*2),.90*(1-.50*clamp((f+.12)*2)),0))
 # Distinct tapering dorsal scutes and lateral scute row, each is one
 # closed angular mineral plate with actual curved triangular profile.
 count=5 if adult else 3
 for i in range(count):
  z0=25-i*(12 if adult else 15);scl=1-.12*i
  def keel(t,a,i=i):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.60
   if adult:
    # Sharp swept dorsal armor, beveled root embedded in hull.
    r=tapered(t)
    x=r*7*scl*arc(u,.6)
    y=46+31*scl*t+r*2.5*f
    z=z0-17*t+r*12*scl*arc(f,.64)
    edge=clamp((f-.27)*3)*clamp((.91-t)*6)
    return(x,y,z),pigment(.73*edge,.30*edge,.96*(1-edge))
   x=r*(10*scl)*u
   y=47+(30 if adult else 22)*scl*t
   z=z0-12*t+r*(9*scl)*f
   edge=clamp((f-.45)*2.7)*clamp((.86-t)*4)
   return(x,y,z),pigment(.63*edge,.24*edge,.95*(1-edge))
  mesh_part(species,'dorsal scute','body',22,22,keel,0)
  for side in (-1,1):
   def lateral_plate(t,a,i=i):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.61
    if adult:
     # Shallow raised chevrons seated into tapered hull, not isolated beads.
     r=tapered(t)
     # Seat the root inside the real hull but raise the mature
     # overlapping shield-like side scutes: original dark angular
     # patches now actually stand proud instead of disappearing inside
     # the smooth fish barrel. The pectoral/tail rig is not touched.
     x=side*(13+10*scl*t+r*5.5*arc(f,.57)+3.4*wave(t)+1.5*t)
     y=31+17*scl*t+r*3.4*arc(u,.63)
     z=z0+6-8*t+r*10*scl*arc(u,.62)
     glint=clamp((f-.42)*3.6)*clamp((.90-t)*6)*clamp(1-1.4*abs(u))
     edge=clamp((abs(u)-.56)*4)*clamp((f+.2)*2)
     return(x,y,z),pigment(.65*glint+.20*edge,.36*glint+.13*edge,.97*(1-.65*glint-.25*edge))
    x=side*(18+(6*scl)*wave(t))+r*(5*scl)*f
    y=36+12*scl*(2*t-1)+r*3*u
    z=z0+1+r*(11*scl)*u
    glint=clamp((side*f-.28)*3)*clamp((t-.54)*4.0)
    return(x,y,z),pigment(.45*glint,.20*glint,.95*(1-glint))
   mesh_part(species,'lateral scute','body',18,20,lateral_plate,0)
 for side,foot in [(-1,'foot_left'),(1,'foot_right')]:
  # True broad pectoral flipper with radial rays sculpted into both
  # faces, tapered root stays attached beside gill plate.
  def pectoral_path(t):
   return(side*(13+(45 if adult else 37)*t),39-(23 if adult else 28)*t,22-28*t)
  def pectoral_colour(t,u,f):
   ray=(.5+.5*math.cos(7*PI*f+.5*t))**7
   line=clamp((.30+t-abs(f))*2.2)*ray
   return pigment(.60*line,.30*line,.96*(1-line))
  if adult:
   def blade(t,a):
    u,f=math.cos(a),math.sin(a);r=tapered(t)
    x=side*(14+46*t);chord=u*19*r
    z=22-31*t+chord
    y=38-24*t+f*r*(2.5+.9*band(3*u+.18*t))-.22*chord
    line=band(u*3+.18*t)*clamp(r*2.6)*.60
    edge=clamp((abs(u)-.70)*3)*clamp(r*3)
    return(x,y,z),pigment(.40*line,.93*max(line,edge),.97*(1-max(line,edge)))
   mesh_part(species,'broad ray-bearing pectoral fin',foot,30,30,blade,0)
  else:curve(species,'broad ray-bearing pectoral fin',foot,30,30,pectoral_path,
   lambda t:5+1.3*wave(t),lambda t:(18 if adult else 15)*(.78+.58*t),pectoral_colour)
  def pelvic(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.58
   if adult:
    r=tapered(t)
    return(side*(9+26*t),33-14*t+r*2*f,-12-24*t+r*12*u),pigment(.33*clamp(u),.52*clamp(u),.95*(1-.7*clamp(u)))
   return(side*(9+25*t)+r*5*f,33-12*t+r*4*f,-12-17*t+r*11*u),pigment(.13*clamp(f),.22*clamp(f),.96)
  mesh_part(species,'paired pelvic fin','body',24,24,pelvic,0)
 # Curved narrowing muscular caudal stock ends at actual native tail
 # pivot. Heterocercal lobes are deliberately unequal in length and height.
 def tail(t):return(30*t,39+7*t,-length*.12-(length*.88+22)*t)
 def tail_colour(t,u,f):
  pale=clamp((-f-.10)*2.2)
  return pigment(.09*pale,.93*pale,.96*(1-pale))
 if adult:
  def peduncle(t,a):
   u,f=math.cos(a),math.sin(a)
   r=min(1,t*6)*(1-t)**.65
   x,y,z=tail(t)
   stripe=band(t*4+.18*abs(f))*clamp(abs(u)*1.8)
   return(x+r*(15-6*t)*arc(u,.74),y+r*(13-5*t)*arc(f,.72),z),pigment(.26*stripe,.65*stripe,.96*(1-stripe*.55))
  mesh_part(species,'narrowing muscular tail stock','right',36,32,peduncle,0)
 else:curve(species,'narrowing muscular tail stock','right',36,32,tail,lambda t:17-9*t,lambda t:16-7*t,tail_colour)
 for upper in (True,False):
  # The native sturgeon tail is unmistakably asymmetric. Transport
  # the fluke thickness along the true bent path rather than letting a
  # fixed yz cross-section collapse into a narrow line at its lower lobe.
  def fluke(t,upper=upper):
   return(26+8*t,44+(36 if upper else -16)*t,-length-13-(29 if upper else 35)*t)
  def fluke_color(t,u,f):
   ray=(.5+.5*math.cos(7*PI*f+1.6*t))**8
   edge=clamp((abs(f)-.58)*3)+.2*ray
   return pigment(.65*clamp(edge)*clamp(u),.43*clamp(edge),.96*(1-clamp(edge)))
  if adult:
   def blade(t,a,upper=upper):
    u,f=math.cos(a),math.sin(a);r=tapered(t)
    x=26+8*t+r*2.4*f
    dy,dz=(40,-29) if upper else (-21,-35)
    norm=math.hypot(dy,dz);chord=r*(15 if upper else 13)*u
    y=44+dy*t+(-dz/norm)*chord
    z=-length-13+dz*t+(dy/norm)*chord-7*wave(t)
    line=band(u*2.8+.2*t)*clamp(r*3)*.72
    edge=clamp((abs(u)-.65)*3)*clamp(r*3)
    return(x,y,z),pigment(.55*line,.91*max(line,edge),.97*(1-max(line,edge)))
   mesh_part(species,'long upper heterocercal tail lobe' if upper else 'short lower heterocercal tail lobe','tip_right',30,32,blade,0)
  else:curve(species,'long upper heterocercal tail lobe' if upper else 'short lower heterocercal tail lobe',
   'tip_right',30,32,fluke,lambda t:3.7-1.0*t,lambda t:((13 if upper else 10)*(.77+.48*t)),fluke_color)
scene['source']='Original Minnesota F084 Scutlet and Barbelisk anatomically sculpted native sturgeon, approved normal/shiny pigments'
(out/'sturgeon-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'sturgeon-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))