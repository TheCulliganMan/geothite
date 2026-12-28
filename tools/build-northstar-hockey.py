"""Original Northstar Pucklet, Skatuff and Goalossus ice hockey creatures; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-tactunnel.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
scene.render.threads_mode='FIXED';scene.render.threads=3
PI=math.pi
specs={'pucklet':((131,197,238),(41,82,123)), 'skatuff':((148,213,238),(49,98,148)), 'goalossus':((106,189,246),(49,74,139))}
parts=[]
def xyz(p):x,y,z=p;return (x/100,-z/100,y/100)
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w=0,l=0,d=0):
 a=[max(0,min(1,x)) for x in (w,l,d)];s=max(1,sum(a));return (*[x/s for x in a],1)
def clamp(x):return max(0,min(1,x))
def materials(species):
 mat=bpy.data.materials.new(species+' native pigment studio');mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links
 a=nodes.new('ShaderNodeVertexColor');a.layer_name='NativePigmentWeights'
 sep=nodes.new('ShaderNodeSeparateColor');links.new(a.outputs['Color'],sep.inputs[0])
 pal=[(1,1,1),*[tuple(v/255 for v in rgb) for rgb in specs[species]]]
 # RGB555 colors are sRGB source. Studio shader converts them to linear.
 linear=lambda v:v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
 cs=[]
 for j,color in enumerate(pal):
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=tuple(linear(x) for x in color)
  links.new(sep.outputs[j],n.inputs['Scale']);cs.append(n.outputs['Vector'])
 ad=nodes.new('ShaderNodeVectorMath');ad.operation='ADD';links.new(cs[0],ad.inputs[0]);links.new(cs[1],ad.inputs[1])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(ad.outputs[0],add.inputs[0]);links.new(cs[2],add.inputs[1])
 p=nodes.get('Principled BSDF');links.new(add.outputs[0],p.inputs['Base Color']);p.inputs['Roughness'].default_value=.57;p.inputs['Specular IOR Level'].default_value=.29
 return mat
mats={s:materials(s) for s in specs}
colls={s:bpy.data.collections.new(s+' | original living ice skater') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export and species!='pucklet':
  count=(rows-1)*sides+2
  scale=(.77 if count>430 else .83 if count>220 else .94) if species=='goalossus' else (.92 if count>500 else .96 if count>280 else 1.)
  rows=max(10,round(rows*scale));sides=max(10,round(sides*scale))
  if name=='level icy skate runner with rolled toe':rows,sides=29,20
  if name=='contoured native ice chest guard':rows,sides=34,35
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i+1),ring(1,i)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j,i+1),ring(j+1,i+1),ring(j+1,i)))
  faces.append((ring(rows-1,i),ring(rows-1,i+1),len(verts)-1))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attrs=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attrs.data[i].color=c
 for f in me.polygons:f.use_smooth=True
 ob=bpy.data.objects.new(label,me);colls[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;ob['preview_only']=not export
 me.materials.append(mats[species])
 if level:
  m=ob.modifiers.new('Smooth sculpt','SUBSURF');m.levels=level;m.render_levels=level
 if not export:return
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);mesh=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);mesh.calc_loop_triangles();attr=mesh.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in mesh.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in mesh.vertices],pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(mesh.vertices))],indices=[i for tri in mesh.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
def ell(s,n,j,center,radii,paint,level=0,export=True):
 def sample(t,a):
  R=math.sin(PI*t);x=math.cos(a);z=math.sin(a)
  return (center[0]+radii[0]*R*x,center[1]+radii[1]*math.cos(PI*t),center[2]+radii[2]*R*z),paint(t,a)
 part(s,n,j,15,20,sample,level,export)
def tube(s,n,j,points,radii,paint,rows=22,sides=14,level=0,export=True):
 points=[Vector(v) for v in points]
 # Stable sweep frame selected from the whole curve, not from a switching
 # per-sample up vector (which can twist a vertical steam curl or keel).
 axes=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
 tangents=[(b-a).normalized() for a,b in zip(points,points[1:])]
 ref=min(axes,key=lambda axis:max(abs(axis.dot(t)) for t in tangents))
 def sample(t,a):
  u=t*(len(points)-1);i=min(len(points)-2,int(u));b=u-i
  A=points[max(0,i-1)];B=points[i];C1=points[i+1];D=points[min(len(points)-1,i+2)]
  Q=(-A+3*B-3*C1+D);R=(2*A-5*B+4*C1-D);S=(-A+C1)
  C=.5*((2*B)+S*b+R*b*b+Q*b*b*b)
  tangent=(S+2*R*b+3*Q*b*b).normalized();v=tangent.cross(ref)
  if v.length<.1:v=tangent.cross(Vector((0,0,1)))
  v.normalize();w=tangent.cross(v).normalized()
  R=(radii[i]*(1-b)+radii[i+1]*b)*min(1,math.sin(PI*t)*12)
  q=C+R*(math.cos(a)*v+math.sin(a)*w)
  return q,paint(t,a)
 part(s,n,j,rows,sides,sample,level,export)
# Ice hockey-inspired original native elemental, not a team logo or a
# person in costume. Puck creature becomes a living ice skater, then
# giant goalie with broad shoulder guards and asymmetric catching hands.
def spow(x,p):return math.copysign(abs(x)**p,x)
for stage,s in enumerate(specs):
 goal=stage==2;young=stage==0
 blue=lambda t,a:pigment(.01,.025,.94)
 ice=lambda t,a:pigment(.055,.91,.035)
 white=lambda t,a:pigment(.98,.015,0)
 ink=lambda t,a:pigment(.004,.01,.055)
 def roundbox(name,joint,center,radii,paint,rows=23,sides=24,power=.52,export=True):
  def sample(t,a):
   R=math.sin(PI*t)**power;u=spow(math.cos(a),power);v=spow(math.sin(a),power)
   return (center[0]+radii[0]*R*u,center[1]+radii[1]*spow(math.cos(PI*t),power),center[2]+radii[2]*R*v),paint(t,a)
  part(s,name,joint,rows,sides,sample,0,export)
 if young:
  # Exact lifted puck silhouette, genuine radial profile with ribbed
  # black-blue side band, rounded icy bevel and little ice top lens.
  profile=[(0.,16.),(37.,16.),(42.,18.),(44.,21.),(44.,24.),(45.,25.),(45.,27.),(44.,28.),(44.,37.),(44.,40.),(42.,42.),(39.,43.),(37.,43.),(33.,44.),(24.,45.),(15.,45.),(0.,45.)]
  def puck(t,a):
   j=min(15,int(t*16));f=t*16-j
   R=profile[j][0]+f*(profile[j+1][0]-profile[j][0]);y=profile[j][1]+f*(profile[j+1][1]-profile[j][1])
   rib=(.5+.5*math.cos(32*a))*clamp((.13-abs(t-.46))*8)
   R+=R*.023*rib
   x=math.cos(a)*R;z=math.sin(a)*R;lift=6*(x/44)**4
   upper=clamp((t-.45)*5);rim=clamp((.10-abs(t-.66))*10)
   flash=clamp((.11-abs(t-.78+.05*math.sin(a)))*8)
   return (x,y+lift,z),pigment(.04+.62*rim+.25*flash,.84*upper-.44*rim,.93-.83*upper-.25*rim)
  part(s,'beveled native lifted puck body lens','head',44,96,puck)
  ell(s,'rounded small underside ice body','body',(0,22,0),(34,12,26),blue)
 else:
  # Broad living ice chest guard: native yoke band shaped into shell,
  # pale stripe under upper body and curved lower waist.
  width=37 if goal else 23
  def chest(t,a):
   R=math.sin(PI*t)**.42;u=math.cos(a);v=math.sin(a)
   x=u*R*width*(.68+.57*t);y=21+55*t;z=21*R*v+8*t
   vcut=t-.33*abs(u);yoke=clamp((vcut-.41)*14)
   border=clamp((.085-abs(vcut-.47))*13);border=border*border*(3-2*border);belt=clamp((.07-abs(t-.17))*15)
   lightw=max(yoke,belt)
   return (x,y,z),pigment(.025+.92*border,.88*lightw*(1-border),.93-.87*lightw-.58*border)
  part(s,'contoured native ice chest guard','body',34,35,chest)
  if goal:
   # The mature guardian's cut ice yoke is one continuous angular shield
   # growing out of both sides of its torso. The rear view has the large
   # triangular cyan plate with a pale top and dark sculpted lower folds
   # in the actual approved close-back sprite, not a horizontal collar.
   def yoke(t,a):
    # Closed front and rear triangular cut-ice faces. A steep narrow
    # perimeter bridges the two planes; neither face shrinks into a
    # rounded collar at its lower point.
    u=math.cos(a);v=math.sin(a);R=math.sin(PI*t)**.46
    x=31*R*spow(u,.80)*(.86+.40*v)
    y=51+23.5*R*spow(v,.82)
    side=math.cos(PI*t);face=min(1,abs(side)*4.5)
    z=4+math.copysign(23.5*face,side)
    z+=math.copysign(1.8*face*(1-abs(u)*R)**3,side)
    upper=clamp((y-56-.42*x)*.30) if side<0 else clamp((y-58+.17*x)*.22)
    central=.80*clamp((1.7-abs(x))/1.7)*clamp((y-34)*.12)*clamp(-side*4)
    outer=clamp((abs(x)-10)*.052)
    shade=clamp(.96-.64*outer-.58*clamp((54-y)*.11)+.10*clamp(x*.07)) if side<0 else clamp(.96-.64*outer-.32*clamp((47-y)*.11)+.10*clamp(x*.07))
    whiteweight=max(.96*upper,central)*(.7+.3*face)
    return (x,y,z),pigment(whiteweight,.98*shade*(1-whiteweight),.98*(1-shade)*(1-whiteweight))
   part(s,'broad white sculpted yoke armor','body',23,28,yoke)
  else:
   roundbox('broad white sculpted yoke armor','body',(0,61,4),(22,8,21),white,23,28,.58)
  ell(s,'dark collar under helmet','body',(0,70,6),(17,17,16),blue)
  # Native ice mask narrows at chin and sweeps back on Skatuff; broad
  # goalie's solid naturally grown mask with dark side vents.
  def helmet(t,a):
   R=math.sin(PI*t)**.48;u=math.cos(a);v=math.sin(a)
   wid=23.8 if goal else 22;reach=8 if goal else 24
   if goal:
    # Cross-section is a bevelled angular head rather than a round helmet.
    fac=.68+.32/max(1.,abs(u)+abs(v))
    y=55+53*t-reach*t*v*R*.47-5.2*R*abs(u)
    x=u*R*wid*(.58+.42*math.sin(PI*t)**.8)*fac
    z=16+24*R*v*fac-reach*t*t
   else:
    x=u*R*wid*(.67+.6*t);y=55+53*t-reach*t*v*R*.47;z=16+24*R*v-reach*t*t
   face=clamp((v*R+.09)*12);crown=1 if goal else clamp((t+.23*abs(u)-.58)*9)
   stripe=clamp((.14-abs(abs(u)-.48))*8)
   band=clamp((.07-abs(t-.52))*23) if goal else clamp((.18-abs(t-.64-.29*v))*9)
   dark=max(stripe,band*clamp(-v*2))
   p=clamp(crown*face)
   if goal and v<0:
    # The native rear of the mask is pale glacial crystal with long,
    # slender indigo vents; these follow the real mask surface toward
    # the crown rather than a black toy helmet with round projections.
    back=clamp(-v*R*8)
    vents=max(clamp((.13-abs(abs(u)-.31))*25),clamp((.115-abs(abs(u)-.67))*25))
    vents*=clamp((t-.28)*13)*clamp((.96-t)*16)*back
    brim=clamp((t-.69-.12*u)*8)*back
    pale=clamp(.54*back+.41*brim)*(1-vents)
    p=max(p,pale)*(1-vents)
    dark=max(vents,.72*dark*(1-back))
   return (x,y,z),pigment(.025+.92*p,.92*(1-dark)*(1-p),.94*dark*(1-p))
  part(s,'sculpted tapered native living ice helmet','head',38,42,helmet)
  if goal:
   # Goalossus pale full-face cage naturally grown. Real curved jaw
   # panel with deep dark vertical vent pigment, external narrow struts.
   def cage(t,a):
    R=math.sin(PI*t)**.42;u=spow(math.cos(a),.60);v=math.sin(a)
    h=math.cos(PI*t);x=16*R*u*(.63+.37*(.5+.5*h));y=67+12*h;z=35+6*R*v
    stripes=clamp((.12-abs(math.sin(x/6*PI)))*8)*clamp((.8-abs(math.cos(PI*t)))*3)
    return (x,y,z),pigment(.94-.87*stripes,.04+.12*stripes,.015+.72*stripes)
   part(s,'grown ice mask jaw cage with recessed vents','head',27,30,cage)
   for i in (-2,-1,0,1,2):
    roundbox('actual dark recessed goalie breath slit','head',(i*4.7,65+abs(i)*1.65,40.65),(1.25,6.1-abs(i)*.8,.65),blue,13,14,.47)
   for sign in (-1,1):
    tube(s,'ice mask cheek protective arch','head',[(sign*13,64,35),(sign*17,78,38),(sign*18,88,30)],[3.8,3.4,2.5],white,rows=21,sides=15)
    for y in (86,94):
     ell(s,'deep mask side vent','head',(sign*(19 if y==86 else 15),y,20),(1.5,4.0,2.3),blue)
    tube(s,'lower visor icy jaw edge','head',[(sign*1,77,42),(sign*9,77,42),(sign*16,75,37)],[2.5,2.8,2],ice,rows=15,sides=14)
   def clasp(t,a):
    R=math.sin(PI*t)**.6;u=spow(math.cos(a),.58);v=math.sin(a)
    x=3.2*R*u*(.7+.3*t);y=73+18*t-2.2*R*abs(u)
    z=-9+1.35*R*v
    return (x,y,z),pigment(.04,.45*clamp(t*1.4),.92-.42*clamp(t*1.4))
   part(s,'rear mask dark clasp','head',18,20,clasp)
   def inset(t,a):
    R=math.sin(PI*t)**.54;u=math.cos(a);v=math.sin(a)
    return (1.6*R*u,77+10*t,-10.1+.65*R*v),pigment(.71,.26,.015)
   part(s,'rear mask frosted clasp inset','head',14,17,inset)
   tube(s,'center mask slender upper bridge','head',[(0,74,44),(0,83,45),(0,92,44)],[2.0,1.8,1.6],white,rows=17,sides=12)
   def crest(t,a):
    R=math.sin(PI*t)**.45;u=math.cos(a);v=math.sin(a)
    # Crest is a sharply faceted wedge blended into the mask, swept
    # rearward and pale along the crown exactly like the source ice hood.
    x=7*R*spow(u,.70)
    y=92+16*t-2.4*R*abs(u)
    z=-2+20*R*spow(v,.65)
    cap=clamp((t-.47+.08*u)*5)
    white=.30+.64*cap*clamp((v+.8)*1.5)
    return (x,y,z),pigment(white,.90*(1-white)*(.7+.3*cap),.25*(1-white))
   part(s,'goalie thick curved rear crest','crest',20,22,crest)
  else:
   # Skatuff's distinctive swept icy skate-shaped crest (not bulky cage).
   tube(s,'swept back skater blade crest','crest',[(0,94,13),(0,108,-4),(0,120,-39)],[12,10,1.0],ice,rows=25,sides=18)
   tube(s,'white inner crest gleam','crest',[(0,99,14),(0,111,-1),(0,121,-34)],[7,5,1],white,rows=22,sides=16)
   ell(s,'ice cheek lower face shield','head',(0,69,31),(11,12,7),ice)
   for sign in (-1,1):
    tube(s,'swept lateral helmet blade','head',[(sign*11,79,14),(sign*20,91,-2),(sign*30,96,-28)],[8,7,1.0],ice,rows=24,sides=17)
    tube(s,'white swept helm edge','head',[(sign*13,83,14),(sign*23,91,-2),(sign*29,98,-25)],[5,4,1],white,rows=21,sides=14)
    tube(s,'white forehead guard','head',[(sign*5,90,39),(sign*13,98,24),(sign*23,103,5)],[5.5,5,1.2],white,rows=23,sides=16)
 # Original four articulation families: exact live shoulder/hand pivots
 # and left/right foot ownership, original Pucklet core paws vs later
 # skates. Real closed pads curved to anatomy.
 for sign,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  if young:
   tube(s,'puck short upper ice arm',arm,[(sign*31,31,0),(sign*41,27,1),(sign*53,24,2)],[10,8,7],blue,rows=20,sides=16)
   def mitt(t,a,sign=sign):
    R=math.sin(PI*t)**.58;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t);whitecap=clamp((h-.4)*2.2)
    return (sign*54+14*R*u,25+8*h,4+12*R*v),pigment(.06+.85*whitecap,.40+.36*clamp(h)-.36*whitecap,.53-.38*clamp(h))
   part(s,'short rounded puck wing-like mitten',tip,23,24,mitt)
   ell(s,'lower puck gait foot base',foot,(sign*20,14,3),(10,10,11),blue)
   def smallfoot(t,a,sign=sign):
    R=math.sin(PI*t)**.50;u=math.cos(a);v=math.sin(a)
    return (sign*21+10*R*u,10*t,8+13*R*v),pigment(.05+.58*clamp(v),.89-.57*clamp(v),.035)
   part(s,'young puck grounded ice pad foot',foot,19,22,smallfoot)
   continue
  x=43 if goal else 29
  # Rounded actual molded shoulder shells, white top snow/ice cap, blue
  # shadow stripe around arm transition. Adult broader and shieldlike.
  def shoulder(t,a,sign=sign,x=x):
   R=math.sin(PI*t)**.51;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t)
   snowcap=clamp((h-.35)*2.4);stripe=clamp((.09-abs(t-.51))*10)
   if goal:
    # Flat-edged oval crystal pads are dark indigo with one broad
    # diagonal cyan highlight, not white snow spheres or cloth padding.
    R=math.sin(PI*t)**.38
    u=spow(u,.76);v=spow(v,.70)
    facet=.82+.18/max(1.,abs(u)+abs(v))
    u*=facet;v*=facet
    light=.94*clamp((h+.34*sign*u-.17*v-.28)*3.0)
    rim=.12*clamp((.11-abs(t-.25))*9)
    return (sign*x+18*R*u,66+16*h,2+19*R*v),pigment(rim,.95*light*(1-rim),.96*(1-light)*(1-rim))
   return (sign*x+18*R*u,66+16*h,2+19*R*v),pigment(.025+.90*snowcap,.85-.77*snowcap-.7*stripe,.11+.65*stripe)
  part(s,'contoured living ice shoulder pad',arm,29,30,shoulder)
  tube(s,'forearm under shoulder ice shell',arm,[(sign*x,64,0),(sign*(x+5),54,4),(sign*(x+9),45,10)],[11,10,9],blue,rows=20,sides=18)
  if goal:
   if sign<0:
    # Asymmetrical left goalie blocker: sculpted, bevel-corrected flat
    # face with raised real reinforcing ribs, not a generic round glove.
    def blocker(t,a):
     R=math.sin(PI*t)**.30;u=spow(math.cos(a),.34);v=spow(math.sin(a),.31)
     y=44+24*spow(math.cos(PI*t),.38);x=-55+16*R*u
     z=20+15*R*v;front=clamp((v-.1)*3);edge=clamp((abs(u)-.69)*4)
     return (x,y,z),pigment(.025+.80*edge*front,.92*front-.70*edge*front,.92*(1-front)+.04)
    part(s,'left asymmetric goalie ice blocker pad',tip,28,29,blocker)
    for k in (-1,0,1):
     roundbox('raised relief blocker reinforcement rib',tip,(-55+k*8,44,32.8),(1.4,15,1.1),blue,16,15,.37)
   else:
    # Right catching glove has genuinely cupped surface and open inner
    # pocket, dark depth surrounded by raised white/blue ice lip.
    def catcher(t,a):
     R=math.sin(PI*t)**.45;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t)
     x=55+22*R*u-8*h;y=45+24*h
     hollow=1-clamp((abs(u)+.55*abs(h))*1.14)
     lip=clamp((abs(u)+.5*abs(h)-.54)*3)*clamp(v*2)
     z=16+16*R*v-12*clamp(v)*hollow+4*lip
     p=clamp(v*2)*clamp(hollow*1.5)
     return (x,y,z),pigment(.025+.89*lip,.61+.30*lip-.57*p,.25+.68*p-.16*lip)
    part(s,'right cupped goalie catching pocket',tip,31,32,catcher)
    tube(s,'raised white catcher thumb arch',tip,[(41,58,25),(38,47,32),(41,34,33)],[7,7,5.5],white,rows=22,sides=17)
    for k in (-1,0,1):
     tube(s,'raised catching glove finger ridge',tip,[(55+k*5,57,34),(56+k*6,46,37),(58+k*5,35,33)],[1.5,1.8,1.4],ice,rows=17,sides=12)
   for yy in (36,50):
    roundbox('glove rear wrist closure band',tip,(sign*55,yy,3),(13,3,4),ice,14,16)
  else:
   # Skatuff's rounded paired gloves, actual raised light cuff and thumb.
   def glove(t,a,sign=sign):
    R=math.sin(PI*t)**.55;u=math.cos(a);v=math.sin(a);h=math.cos(PI*t)
    cuff=clamp((.10-abs(t-.21))*11);p=clamp((.6-t)*2.8)
    return (sign*41+13*R*u+2*sign*(1-t),43+14*h,13+13*R*v+3*(1-t)),pigment(.025+.91*cuff,.84*p*(1-cuff),.92-.76*p-.65*cuff)
   part(s,'rounded paired skater ice glove',tip,25,28,glove)
   ell(s,'raised articulated thumb ice pad',tip,(sign*33,43,22),(6,9,6),ice)
  # Leg guards and ice-skate runners. Exact level contact and rolled toe
  # profile; blade is genuinely dimensional, not painted on boot.
  xx=sign*(25 if goal else 19)
  tube(s,'native articulated skater leg',foot,[(sign*11,42,0),(xx-sign*3,28,3),(xx,15,1)],[12,10,9],blue,rows=22,sides=20)
  if goal:
   def legpad(t,a,xx=xx,sign=sign):
    R=math.sin(PI*t)**.41;u=spow(math.cos(a),.52);v=spow(math.sin(a),.44);h=math.cos(PI*t)
    front=clamp(v*2);stripe=clamp((.08-abs(math.sin(3*PI*t)))*12)
    return (xx+14*R*u,24+17*h,10+13*R*v),pigment(.025+.27*stripe,.85*front-.35*stripe,.91-.79*front+.09*stripe)
   part(s,'broad goalie leg ice pad','foot_left' if sign<0 else 'foot_right',29,28,legpad)
   for yy in (17,26,35):
    def bolster(t,a,yy=yy):
     R=math.sin(PI*t)**.40;u=spow(math.cos(a),.62);v=math.sin(a)
     h=math.cos(PI*t);x=xx+12.3*R*u;y=yy+4.1*h+1.4*R*sign*u
     return (x,y,20.5+2.4*R*v),pigment(.05+.46*clamp(h-.2),.90-.35*clamp(h-.2),.04)
    part(s,'raised goalie front pad bolster',foot,17,20,bolster)
  else:
   roundbox('skater narrow shin protection scree',foot,(sign*17,28,6),(9,13,7),ice,19,21,.60)
  roundbox('chamfered ice skate boot',foot,(xx,14,8),(12,9,19),blue,23,25,.49)
  roundbox('rounded pale forward skate toe',foot,(xx,11,18),(12,6,15),ice,19,22,.60)
  for z0 in (-5,22):
   roundbox('white skate blade mount column',foot,(xx,6,z0),(4,5,5),white,15,15,.49)
  def blade(t,a,xx=xx):
   R=min(1,22*min(t,1-t))**.35;u=math.cos(a);v=math.sin(a)
   rocker=7*clamp((t-.73)/.27)**2
   return (xx+2.3*R*u,2.6+rocker-2.6*R*v,56*t-16),pigment(.96-.65*clamp(-v),.025+.62*clamp(-v),.01)
  part(s,'level icy skate runner with rolled toe',foot,36,22,blade)
 # Studio-only native live face approximation (whites, pupil, glasses).
 vy=30 if young else 83;vz=41 if young else 39 if goal else 36;span=11 if young else 10
 roundbox('preview live native black visor','head',(0,vy,vz),(span+8,8.5,4.5),ink,20,24,export=False)
 for sign in (-1,1):
  ell(s,'preview native white enamel eye','head',(sign*span,vy,vz+5),(6.7,4.1,3.2),white,0,False)
  ell(s,'preview native pupil','head',(sign*(span-1),vy,vz+7),(3,3.8,1.8),ink,0,False)
  ell(s,'preview actual pupil glint','head',(sign*(span-1)-1,vy+1,vz+9),(1.05,1.05,.6),white,0,False)
  if not young:
   tube(s,'preview native white brow','head',[(sign*2,vy+4,vz+3),(sign*11,vy+7,vz),(sign*21,vy+8,vz-2)],[2.8,3,1.7],white,rows=15,sides=12,export=False)
(out/'hockey-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'hockey-family.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=640;scene.render.resolution_y=640;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.08,.10,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.39
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),265,3.5),('fill',(-3,-1,2),145,3),('rim',(1,3,3),220,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.55))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for stage,s in enumerate(specs):
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=(1.63,1.58,1.91)[stage]
 for view,pos in [('front',(2.2,-4.8,2.25)),('back',(-2.4,4.7,2.25))]:
  cam.location=pos;aim(cam,(0,0,.25 if stage==0 else .60));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
