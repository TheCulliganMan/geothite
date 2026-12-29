"""F091 original living rhythm helpers / native sculpted Blender skins."""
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
   p,c=sampler(j/rows,2*PI*i/sides)
   if species=='valorythm' and name in ('electrode palm','padded electrode digit','padded thumb') and p[1]<53:
    # The adult's lower two hands splay outwards in the actual
    # packed art, not a duplicate upright upper-hand stance.
    # Rotate each entire lower hand together around its exact
    # pulse wrist, preserving all digit meshes and tip owners.
    x,y,z=p;side=math.copysign(1,x);dx=x-side*44;dy=y-28
    sn,cs=math.sin(-side*.35),math.cos(-side*.35)
    p=(side*44+.92597114*(cs*dx-sn*dy),28+sn*dx+cs*dy,z)
   verts.append(xyz(p));colors.append(c)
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
 mats={'pipulse':(.192,.42,.678,1),'cadenset':(.161,.353,.647,1),'valorythm':(.129,.290,.580,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'pipulse':((.969,.808,.482),(.192,.420,.678)),'cadenset':((.937,.678,.290),(.161,.353,.647)),'valorythm':((.969,.741,.388),(.129,.290,.580))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def smooth(lo,hi,x):
 t=clamp((x-lo)/(hi-lo));return t*t*(3-2*t)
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
  r=wave(t)**.42
  q=p+r*(width(t)*u*lateral+depth(t)*f*normal)
  if species=='pipulse' and name=='sweeping rhythm crest':
   # Long asymmetric ivory/gold ear is a leaf-like conductor, not
   # a round white thumb. Thin its side plane and sweep the tip;
   # exact original crown height stays on the authored source.
   taper=smooth(.45,.93,t)
   q.x=p.x+(q.x-p.x)*(1-.43*taper)-1.8*(1-smooth(.0,.24,t))+4.2*smooth(.30,.90,t)
   q.z=p.z+(q.z-p.z)*(1-(.38-.16*wave(t))*smooth(.18,.48,t))*(1-.16*taper)
  if species=='valorythm' and name=='sweeping rhythm crest':
   # The adult's conductor is a broad curved golden blade, not
   # swollen rubber. Thin its actual depth, keeping the tallest
   # part and silhouette's existing y-envelope exactly.
   q.z=p.z+(q.z-p.z)*(.62-.14*clamp((t-.5)*2))
  if species=='valorythm' and name=='rhythm arm':
   # Broad native shoulder flows into a visibly narrow elbow
   # and tapered wrist. Keep endpoint anchors where hands move.
   delta=q-p
   q=p+delta*(1-.18*wave(t)*clamp((t-.21)*2.7))
   if p.y<40:
    q.y+=2.5*wave(t)
    if center(0)[1]<40:
     seat=clamp(1-t/.30)**1.4
     q.x-=math.copysign(1,p.x)*3.0*seat
     q.y+=4.0*seat
  return tuple(q),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)
for n,species in enumerate(('pipulse','cadenset','valorythm'),1):
 y=52 if n==1 else 69
 # Compact bright infant torso and muscular two-lobe elastic adult.
 # The V pulse stripe is native color on a true continuous chest.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.57
  if n==1:
   x=24*r*u;yy=10+46*t;zz=2+18*r*f
  else:
   hip=math.exp(-((t-.28)/.18)**2)
   chest=math.exp(-((t-.73)/.21)**2)
   x=r*(12+13*hip+9*chest+(n-2)*2)*u;yy=10+49*t
   if n==3:yy+=14*(1-t)**2;x*=1-.15*wave(t)*clamp((.58-t)*4)
   zz=3+r*(13+5*hip+5*chest)*f
  front=clamp((f-.04)*2.6)
  mark1=clamp(1-12*abs(t-(.57+.16*abs(u))))
  mark2=clamp(1-13*abs(t-(.77+.10*abs(u)))) if n==3 else 0
  if n==3:
   # The approved adult has two broad, continuous conductor pulses on
   # its pale chest, not two tiny seam-like marks. Infant/midstage untouched.
   mark1=1-smooth(.035,.09,abs(t-(.57+.16*abs(u))))
   mark2=1-smooth(.035,.09,abs(t-(.77+.10*abs(u))))
  mark=max(mark1,mark2)*front
  flank=clamp(1-10*abs(t-.30-.06*math.cos(a)))*clamp((-f+.35)*2)
  if n==1:
   # Native Pipulse carries a broad golden pulse sweep wrapping the
   # blue back and front gold sash, not a hairline dark seam.
   arc=1-smooth(.08,.155,abs(t-(.48+.13*u+.04*f)))
   rear=smooth(-.02,.58,-f)
   flank=max(flank*.5,arc*rear)
   mark=(1-smooth(.055,.125,abs(t-(.48+.15*abs(u)))))*front
  return(x,yy,zz),pigment(.97*front*(1-mark),.94*max(mark,flank),.96*(1-max(front,flank)))
 mesh_part(species,'elastic two-lobe torso' if n>1 else 'rounded pulse torso','body',30,32,body,0)
 # A white expressive mask is integrated into the true rounded skull.
 def head(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.62
  x=(24 if n==1 else 21)*r*u
  yy=y-21+42*t;zz=2+21*r*f-7*t**3
  mask=clamp((f-.04)*3)*clamp((.77-t)*5)
  edge=clamp(1-8*abs(f-.18))*clamp((.83-t)*4)
  if n==1:
   # White projected muzzle and large single-side pale face, with
   # the original gold eyebrow/temple boundary on the dark blue head.
   # The actual native animated eyes retain their original anchors.
   mask=smooth(.18,.59,f)*smooth(.0,.15,.81-t)
   border=(1-smooth(.10,.24,abs(f-.35)))*smooth(.10,.30,t)*smooth(.0,.13,.86-t)
   brow=(1-smooth(.055,.125,abs(t-(.57+.07*abs(u)))))*smooth(.34,.64,f)
   edge=max(border,brow)
   mask*=1-.87*edge
   x*=1-.12*smooth(.57,.93,t)
  if n==3:
   # Original adult has a sharply bounded pale face and gold
   # forehead slash around the brow. Avoid infant white globes.
   mask=clamp((f-.17)*3.7)*clamp((.75-t)*6)
   edge=max(edge,clamp(1-9*abs(f-.48))*clamp((t-.48)*5)*clamp((.92-t)*7))
  return(x,yy,zz),pigment(.95*mask,.94*edge*(1-mask),.96*(1-max(mask,edge)))
 mesh_part(species,'sculpted rhythm skull','head',28,32,head,0)
 def muzzle(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.55
  return(r*(15 if n==1 else 12)*u,y-6+7*r*f-4*t,16+14*t),pigment(.98,.02,0)
 mesh_part(species,'short pale muzzle','head',24,28,muzzle,0)
 # Actual large asymmetric golden crest: infant short upright curl;
 # adult sweeping flexible conductor blade, broad white leading highlight.
 def crest(t):
  if n==1:return(5+14*t+5*wave(t),y+12+27*t+7*wave(t),4-13*t)
  return(4+(34 if n==2 else 43)*t,y+9+34*wave(t)+19*t,4-29*t-3*wave(t))
 def crest_colour(t,u,f):
  white=clamp((f-.14)*2.6)*clamp((.97-t)*6)
  gold=clamp((f+.55)*2.0)
  if n==1:
   # Cream leading face, warm broad outside margin, blue rooted
   # base. Both exposed sides match the asymmetrical packed crest.
   base=smooth(.02,.28,t)
   rim=max(smooth(.54,.91,abs(u)),smooth(.78,.97,t)*.83)
   white=base*(1-rim)*(.82+.18*abs(f))
   gold=base*max(rim,.12)*(1-white)
   return pigment(.97*white,.98*gold,.96*(1-max(white,gold)))
  if n==3:
   # Native Valorythm: broad gold blade, narrow ivory leading edge and
   # dark navy underside. Keep the exact existing crown geometry and rig.
   white=smooth(.82,.98,f)*clamp((.99-t)*8)
   gold=smooth(-.65,-.05,f)
  return pigment(.96*white,.96*gold*(1-white),.95*(1-max(white,gold)))
 curve(species,'sweeping rhythm crest','crest',32,30,crest,lambda t:(12 if n==1 else 17)*(1-.26*t),lambda t:8+4*wave(t),crest_colour)
 # Short counter-ear differs from crest; two only. It attaches to HEAD.
 def ear(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.64
  x=-14-9*t+r*8*u;yy=y+9+(18 if n==1 else 14)*t+r*5*u;zz=1-7*t+r*7*f
  if n==1:
   # Short opposite ear is blue with a golden edge in the original,
   # not a second solid yellow antenna. Thin the back-facing shape.
   zz=1-7*t+r*(7-1.5*smooth(.20,.52,t))*f
   x+=1.5*(1-smooth(.0,.28,t))
   edge=smooth(.45,.90,abs(u))*smooth(.15,.62,t)
   cap=smooth(.70,.95,t)*smooth(-.4,.6,f)
   gold=max(edge,cap)
   return(x,yy,zz),pigment(.13*cap,.98*gold,.96*(1-gold))
  return(x,yy,zz),pigment(.15*clamp(f),.94*clamp((f+.25)*2.6),.94*clamp((-f+.1)*2.3))
 mesh_part(species,'short opposite counter-ear','head',22,24,ear,0)
 for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  # Native lower limb and broad rooted foot. Digits are sculpted grooves
  # in actual sole, rather than separate colored disks.
  span=13+n*4
  def leg(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.45
   x=side*(span*.44+span*.54*t)+r*(10-3*t)*u;yy=31-23*t;z=6*t+r*(10-4*t)*f
   if n==3:
    # Longer exposed adult thighs emerge from a higher pelvis,
    # with a flexed shank and actual fixed planted sole.
    x+=side*2.5*wave(t)*clamp((.90-t)*5)
    z-=3.8*math.sin(2*PI*t)*wave(t)
    yy+=3.5*wave(t)*clamp((.88-t)*5)
   return(x,yy,z),pigment(.08*clamp(f),.93*clamp((t-.65)*4.2),.96*clamp((.80-t)*4.5))
  mesh_part(species,'resilient foot shank',foot,23,24,leg,0)
  def paw(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.55
   x=side*span+r*(10+2*n)*u
   yy=6+r*6*f;zz=-4+23*t
   split=clamp((t-.7)*4.2)*(1-(.5+.5*math.cos(3*PI*u))**14)
   front=clamp((t-.32)*3.8)
   return(x,yy-.35*split,zz),pigment(.93*front*(1-split*.20),.92*clamp((t-.83)*8),.93*(1-front))
  mesh_part(species,'planted padded foot',foot,24,26,paw,0)
  lanes={1:[(32,24,26)],2:[(48,37,39)],3:[(51,65,42),(32,28,44)]}[n]
  for root,h,reach in lanes:
   # Fat integrated arm with bent elbow and alternating pulse bands.
   def arm_path(t):
    return(side*(11+(reach-11)*t+4*wave(t)),root+(h-root)*t-(4 if n==1 else 7)*wave(t),2+11*t+4*wave(t))
   def arm_color(t,u,f):
    band=max(clamp(1-9*abs(t-.29)),clamp(1-11*abs(t-.78)))
    bright=.18*clamp(f)
    return pigment(bright*band,.96*band*(1-bright),.94*(1-band))
   curve(species,'rhythm arm',arm,26,24,arm_path,lambda t:(7 if n==1 else 10)+2*wave(t),lambda t:(6.5 if n==1 else 9)+2*wave(t),arm_color)
   if n==1:
    def small_paw(t,a):
     u=math.cos(a);f=math.sin(a);r=wave(t)**.55
     return(side*reach+r*8*u,h+15*(t-.5),10+8*r*f),pigment(.96,.04,0)
    mesh_part(species,'rounded baby paw',tip,18,20,small_paw,0)
    continue
   # Cuff crescent encloses the shoulder, a genuine thick curved arch.
   if root>=48:
    def crescent(t):
     ang=-.4+3.9*t
     return(side*(20+12*math.cos(ang)),root+12*math.sin(ang),2+4*wave(t))
    curve(species,'shoulder crescent',arm,24,22,crescent,lambda t:5.2,lambda t:5.5,lambda t,u,f:pigment(.10*clamp(f),.96,.04))
   # Adult padded palm, actual rich center pigment, four attached fingers.
   def palm(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.55
    x=side*reach+r*10*u;yy=h+20*(t-.5);zz=13+r*7*f
    circle=clamp(1-((u/.70)**2+((t-.5)/.24)**2))*clamp((f-.13)*3)
    if n==3:
     # Four clearly defined gold electrode centers in the approved adult
     # portrait. Warm round discs remain inset inside their ivory padding.
     ellipse=1-((u/.85)**2+((t-.5)/.31)**2)
     circle=smooth(.02,.33,ellipse)*smooth(.10,.55,f)
    return(x,yy,zz),pigment(.97*(1-circle),.96*circle,0)
   mesh_part(species,'electrode palm',tip,24,26,palm,0)
   for i in (-1,0,1,2):
    thumb=i==2
    def finger(t,i=i,thumb=thumb):
     if thumb:return(side*(reach+6+11*t),h-3+11*t,13+3*wave(t))
     return(side*reach+i*(5+5*t),h+6+(16-3*abs(i))*t,13+3*wave(t))
    curve(species,'padded thumb' if thumb else 'padded electrode digit',tip,12,14,finger,lambda t:5.0-2.4*t,lambda t:4.3-1.8*t,lambda t,u,f:pigment(.97,.02,0))
 # A single baby and paired adult beat paddles, all with actual
 # organically connected tail stalks and body-bound animation.
 weights=[(20,42,-32)] if n==1 else [(29,32,-41),(-19,20,-40)]
 for x,h,z in weights:
  def tail(t):
   seat=5.2*smooth(.35,.95,t) if n==1 else 0.
   return(x*t+3*wave(t),29+(h-29)*t-9*wave(t),-10+(z+10)*t-seat)
  curve(species,'curved beat-tail stem','body',24,22,tail,lambda t:5-1.6*t,lambda t:4.5-1.4*t,lambda t,u,f:pigment(0,.06,.97))
  def weight(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.64
   patch=clamp((t-.28)*3.2)*clamp((u*(1 if x>0 else -1)+.22)*2.4)
   if n==1:
    # Rounded paddle-like counterweight with a dark-blue center and
    # asymmetric golden crescent, not a yellow ball. Flatten the
    # exposed face while keeping its real deepest tail extent.
    xx=x+r*10*math.copysign(abs(u)**.77,u)
    zz=z+r*(4.64*f-3.36)
    rim=max(smooth(.66,.94,abs(u)),smooth(.58,.96,abs(2*t-1)))
    patch=clamp(rim*(.88+.12*clamp(u))+.14*smooth(.0,.35,.34-t))
    return(xx,h+26*(t-.5),zz),pigment(.12*patch,.98*patch,.96*(1-patch))
   return(x+r*10*u,h+26*(t-.5),z+r*8*f),pigment(.13*patch,.96*patch,.96*(1-patch))
  mesh_part(species,'beat counterweight','body',26,28,weight,0)
scene['source']='Original Minnesota MN_F091 Pipulse, Cadenset and Valorythm, approved native colors and anatomy'
(out/'rhythm-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'rhythm-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))