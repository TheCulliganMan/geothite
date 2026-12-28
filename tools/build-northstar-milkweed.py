"""Original Northstar sticky pod, floss sail and drift canopy source. Exact native pigment weights and existing leaf/crest joints."""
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
 # Studio-only materials use exact selected native RGB555 pigments.
 words={'podlet':(14135,6570),'flossail':(29367,16652),'parafloss':(28249,15595)}
 def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
 light,dark=map(rgb,words[species]);mat=bpy.data.materials.new(label);mat.diffuse_color=(*light,1);mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
 channels=[]
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);channels.append(scale.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(channels[0],add.inputs[0]);links.new(channels[1],add.inputs[1])
 add2=nodes.new('ShaderNodeVectorMath');add2.operation='ADD';links.new(add.outputs['Vector'],add2.inputs[0]);links.new(channels[2],add2.inputs[1]);links.new(add2.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)

from mathutils import Vector
def clamp(v):return max(0.,min(1.,v))
def wave(t):return max(0.,math.sin(PI*t))
def smoothstep(v):v=clamp(v);return v*v*(3-2*v)
def curve(species,name,joint,rows,sides,control,width,depth,colour):
 # Piecewise smooth Catmull-Rom path and parallel transported transverse frame.
 control=[Vector(p) for p in control]
 def center(t):
  x=clamp(t)*(len(control)-1);i=min(len(control)-2,int(x));u=x-i
  a,b,c,d=control[max(i-1,0)],control[i],control[i+1],control[min(i+2,len(control)-1)]
  return .5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=center(t);tangent=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
  if prev is None:
   lateral=tangent.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized();frames.append((p,lateral.copy(),normal));prev=tangent
 def sample(t,a):
  p,lateral,normal=frames[round(t*rows)];u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  r*=1+.025*(.5+.5*math.cos(8*a+13*t))**3
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for stage,species in enumerate(('podlet','flossail','parafloss')):
 if stage==0:
  # Entire sticky seedpod is one teardrop with a curved dorsal split seam,
  # two raised shoulders and a recessed facial panel, not a sphere with
  # leaf props. The high tapered tip follows the approved native front/back.
  def pod(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**(.56+.28*t)
   # The actual Northstar pod bends into a swept leaf tip, not an upright
   # seed-shaped balloon. Only upper course changes: the face, collar,
   # lower width and all root/ground extents retain the original rig.
   taper=smoothstep((t-.61)/.39)
   tilt=8*t*t-3*(1-t)+9.0*taper*taper
   x=tilt+u*r*(27-5*t)*(1-.17*taper)
   slit=.18-.25*t+.12*taper
   fold=smoothstep((t-.52)*5)*smoothstep((.99-t)*20)
   seam=math.exp(-((u-slit)/(.13-.025*fold))**2)*smoothstep((f+.4)*2)
   vein=math.exp(-((u-slit+.105)/.11)**2)*smoothstep((f+.1)*3)
   rear_center=u+.12-.18*t
   rear_rib=smoothstep((.18-abs(rear_center))*12)*smoothstep((-f-.08)*3)
   rear_band=smoothstep((.54-abs(rear_center))*14)*smoothstep((-f-.08)*3)
   # Sharpen the real front fold and back longitudinal rib above the
   # seated face. The dark slit is actually recessed in the pod skin.
   z=f*r*(19-2*t)*(1-.15*seam)-2.5*seam
   z-=3.2*seam*fold
   z+=2.0*fold*vein
   z-=1.1*fold*rear_rib
   y=8+68*t
   # Asymmetric pale convex half, ink-dark split, dark other half and
   # longitudinal bright back vein follow the original two ink planes.
   facing=smoothstep((f+.25)*2.5)
   pale_side=smoothstep((slit+.48-u)*3.6)
   light=max(facing*pale_side,.95*rear_band)
   ink=seam*smoothstep((t-.36)*5)*.90
   white=clamp((.88*vein+.91*rear_rib)*smoothstep((t-.18)*6)*(1-.50*ink))
   dark=clamp(.94*(1-light)+.83*ink)
   return (x,y,z),pigment(.93*white,.95*light*(1-ink)*(1-white),.96*dark*(1-white))
  mesh_part(species,'whole curved milkweed pod and split dorsal rib','head',44,42,pod,0)
  # Actual animated leaf valves follow the pod's outer face, edged with
  # dark green and tucked at the original base hinges. Their blades sit
  # above the skin instead of vanishing inside the smooth seed.
  for side in (-1,1):
   def valve(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.67
    yy=16+58*t;tt=(yy-8)/68
    q=side*(.82+.04*math.sin(PI*t))
    angle=math.atan2(math.sqrt(1-q*q),q)
    surface,_=pod(tt,angle)
    attach=smoothstep(t*5)
    xx=(side*7*(1-attach)+surface[0]*attach)+r*(2.6-.6*t)*u
    # Upper blade remains a continuous tapered fold following the leaf
    # edge; compressed tips and dark sidewalls prevent detached ribbons.
    zz=(-2*(1-attach)+surface[2]*attach)+r*(1.8+1.2*f)
    pale=smoothstep((f+.03)*3)
    rim=smoothstep((.38-abs(u))*5)*pale
    return (xx,yy,zz),pigment(.30*rim,.96*pale*(1-rim*.45),.98*(1-pale))
   mesh_part(species,'curved articulated pod valve','crest' if side<0 else 'crest_right',30,26,valve,0)
  # The seedling collar and two pointed leaf feet support the pod in the
  # original ground gait. Both feet keep their established moving owner.
  def collar(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**.55
   return (r*12*u,3+22*t,r*10*f),pigment(.07,.28,.79)
  mesh_part(species,'low integrated seed collar','body',22,24,collar,0)
  for side in [-1,1]:
   def foot(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.56
    p=(side*(4+13*t)+6*r*u,9-6*t+4*r*f,-2+15*t)
    dark=smoothstep((1-abs(u))*1.4)
    return p,pigment(.04*smoothstep(f),.93*(1-dark),.94*dark)
   mesh_part(species,'pointed seedling leaf foot','foot_left' if side<0 else 'foot_right',22,22,foot,0)
  # Small side leaves are softly curved and rooted at the living collar.
  for side in [-1,1]:
   curve(species,'low folded sticky-pod leaf','left' if side<0 else 'right',24,20,[(side*4,23,-2),(side*12,17,0),(side*19,10,-2)],lambda t:5.7*(1-.35*t),lambda t:2.8,lambda t,u,f:pigment(.10*smoothstep(f),.73*(1-smoothstep(-u)),.89*smoothstep(-u)))
 else:
  mature=stage==2
  # Small pendant purple pod, sharply tapered at the lower end, with an
  # organic ridge around the facial front and no stand-up humanoid trunk.
  def pendant(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**.55
   x=u*r*(18+3*mature)*(0.48+0.59*t)
   y=1+48*t
   z=1+f*r*(18+2*mature)
   groove=(.5+.5*math.cos(8*a-2*t))**7
   face=smoothstep((f-.06)*3)*smoothstep((t-.22)*4)
   rim=.09*groove*(1-face)
   if mature:
    # Mature pendant's face is a tapered lilac seed with deep plum lower
    # shell and eye ridge, not a round white ball. No painted fake eyes.
    lower=smoothstep((.42-t)*5)
    ridge=smoothstep((.25-abs(u))*4)*smoothstep((t-.32)*5)*smoothstep(f*2)
    z+=2.1*ridge
    return (x,y,z),pigment(.035*face,.90*face*(1-.75*lower),max(.86*(1-face),.88*lower,.16*ridge))
   return (x,y,z),pigment(.12*face,.96*face,.91*(1-face-rim))
  mesh_part(species,'tapered living pendant with face planes','head',36,34,pendant,0)
  def stalk(t,a):
   u,f=math.cos(a),math.sin(a);r=wave(t)**.38
   x=(1.5 if mature else -1)*math.sin(PI*t)+u*r*(5-2*t)
   y=37+(44 if mature else 40)*t
   z=-1+2*math.sin(PI*t)+r*4*f
   return (x,y,z),pigment(.03,.17,.92)
  mesh_part(species,'flexing floss stalk','body',28,24,stalk,0)
  # Leaf arms hang loose beneath the naturally hovering sail. The adult
  # curls farther inward into the distinctive native hook-shaped blades.
  for side in [-1,1]:
   owner='left' if side<0 else 'right'
   tip='tip_left' if side<0 else 'tip_right'
   if mature:
    control=[(side*7,36,0),(side*24,40,3),(side*35,31,5),(side*37,18,8)]
    end=[(side*34,23,7),(side*38,13,9),(side*30,6,11),(side*26,9,12)]
   else:
    control=[(side*7,35,0),(side*20,37,2),(side*29,27,5),(side*35,17,7)]
    end=[(side*31,21,6),(side*36,15,8),(side*36,11,9)]
   col=lambda t,u,f:pigment(.08*smoothstep(f),.91*smoothstep((u+.12)*3),.94*smoothstep((-u-.1)*3))
   curve(species,'curved pendant leaf',owner,28,22,control,lambda t:8-2*t,lambda t:3.5-1*t,col)
   if mature:
    # Integrated thickened hooked tip bead, formed from one continuous
    # transported leaf surface rather than a detached round ornament.
    curve(species,'inward hooked mature leaf tip',tip,24,22,end,
       lambda t:5-2*t+3.3*math.exp(-((t-.83)/.15)**2),
       lambda t:3-1*t+2.0*math.exp(-((t-.83)/.16)**2),col)
  # A small collapsed sepal pair at the pointed base keeps the true original
  # lower plant anatomy and existing foot owner without fabricated legs.
  for side in [-1,1]:
   def sepal(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.63
    return (side*(3+2*t)+4*r*u,15-12*t,1+3*r*f),pigment(.01,.21,.95)
   mesh_part(species,'folded pendant sepal','foot_left' if side<0 else 'foot_right',16,18,sepal,0)
  # Paired silk membranes: from pointed triangular glider on stage two to
  # rounded bloom fans on mature Parafloss. Sculpted as closed thin sails,
  # vein system and rolled hems are genuinely part of their curved skin.
  for side in [-1,1]:
   def sail(t,a):
    u,f=math.cos(a),math.sin(a)
    if mature:
     span=wave(t)**.33*(.60+.50*t);length=60
     x=side*(3+length*t+2.5*span*math.cos(4*PI*u))
     # True elevated broad domed fluff lobes. The obsolete side
     # lofts were nearly horizontal (only 25 raw vertical units)
     # and turned into thin propeller blades in the native rear shot.
     # The rounded canopy rises from the same actual stalk to form
     # a wide three-lobed physical parachute instead of a rotor.
     # Silk edge forms broad irregular scallops rather than pillow-like
     # uniform lobes. Keep the same outer canopy elevation and hinge.
     scallop=2.5*(.5+.5*math.cos(6*PI*t+.8*u))**3
     y=72+14*span+11*t+span*(24*u+scallop*abs(u))
     # Front and back both present substantial silk surface. Keep
     # the original total fore/aft envelope while dome breadth is
     # raised vertically; no size or pivot changes.
     z=(36.1107*span*f)
     rib=math.exp(-((u+.39-.16*math.sin(PI*t))/.155)**2)*smoothstep((t-.035)*7)
     z+=math.copysign(1.75*span*rib*abs(u),f)
     lower=smoothstep((-u+.04)*2.4)
     basal=smoothstep((.46-t)*4)
     rim=smoothstep((abs(u)-.79)*7)*smoothstep((t-.08)*5)
     fine=.13*(.5+.5*math.cos(8*PI*u+2*t))**5*lower
     ink=max(.98*rib,.87*rim,.34*basal)
     white=1-max(.72*lower,.69*basal,.96*rib,.82*rim,fine)
     purple=max(.69*lower,.64*basal,.74*rib,fine)
     return (x,y,z),pigment(.98*white,.91*purple*(1-ink*.75),.98*ink)

    else:
     span=wave(t)**.80*(.40+1.05*t);length=50
     x=side*(2+length*t)
     y=75+10*span-2*t-4*u*span
     z=31*span*u
     ridge=(.5+.5*math.cos(4*PI*u-2*t))**7
     y+=f*2.8*span-1.4*ridge*span-.30*z
    rim=smoothstep((abs(u)-.75)*11)*smoothstep((t-.08)*6)
    underside=smoothstep((-f-.12)*2.8)
    vein=max(.84*smoothstep((.20-abs(u))*7),.64*smoothstep((ridge-.45)*3))*smoothstep((t-.06)*4)
    shade=max(.14,rim*.88,underside*.85,vein)
    return (x,y,z),pigment(.96*(1-shade),.92*shade*(1-rim*.52),.94*max(rim*.72,vein*.45,underside*.37))
   mesh_part(species,'rounded silk bloom side fan' if mature else 'triangular silk sail half','crest' if side<0 else 'crest_right',38,38,sail,0)
   if mature:
    # Authentic dark supporting branches across both view faces.
    # Sweep each organic rib along its own physical fan surface,
    # with its root embedded in the existing common stalk. The
    # steep inner fork meets the crown and the lateral branch
    # supports the wide lobe's lower third.
    joint='crest' if side<0 else 'crest_right'
    for face in (-1,1):
     for inside in (False,True):
      points=[(side*2,73,0)]
      for k in range(7):
       q=(k+1)/7
       if inside:
        t=.025+.30*q
        u=-.20+1.11*q
       else:
        t=.025+.83*q
        u=-.39+.16*math.sin(PI*t)
       f=face*math.sqrt(max(0,1-u*u))
       pos,_=sail(t,math.atan2(f,u))
       points.append((pos[0],pos[1],pos[2]-.43*face))
      curve(species,'grown domed silk fork rib' if inside else 'grown lateral silk fan rib',joint,20,16,points,
         lambda t:2.7*(1-.61*t),lambda t:2.15*(1-.43*t),
         lambda t,u,f:pigment(.012,.055,.97))

   # The earlier crest hinge is below the canopy. Preserve its original
   # contact through the animated stalk split instead of a detached sail.
   def stem(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.45
    return (side*(.5+1.5*t)+r*1.8*u,53+(24 if mature else 23)*t,r*1.8*f),pigment(.04,.20,.93)
   mesh_part(species,'crest-bound living sail stem','crest' if side<0 else 'crest_right',20,20,stem,0)
  if mature:
   # Mature fan has a central elevated rounded floss lobe. This is an
   # independent closed petal on the same living stalk, not a third prop.
   def crown(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.37*(.58+.70*t)
    x=r*27*u
    y=79+40*t+3*r*f
    z=-3+3*t+r*14*f
    # A bright broad center hood, dark lateral V ribs and
    # pale purple basal silk are identical front and rear.
    rim=smoothstep((abs(u)-.80)*7)*smoothstep((t-.06)*5)
    lower=.83*smoothstep((.63-t)*4)
    fine=.23*(.5+.5*math.cos(5*a+2*t))**6*smoothstep((.85-t)*5)
    root=smoothstep((.27-t)*6)
    ink=max(.94*rim,.64*root)
    shade=max(ink,lower,fine)
    return (x,y,z),pigment(.98*(1-shade),.94*max(lower,fine)*(1-.8*ink),.97*ink)
   mesh_part(species,'raised mature central floss lobe','body',36,34,crown,0)

scene['source']='Original Minnesota MN_125-127 milkweed evolution, exact approved native pigment roles, pointed seedpod and broad silk sails; native dynamic eyes/mouth assembled in Rust.'
(out/'milkweed-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'milkweed-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
