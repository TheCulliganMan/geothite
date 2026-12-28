"""Northstar F134 moose family original Blender-authorable native meshes."""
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
 mats={'wadebud':(.322,.549,.290,1),'rakehorn':(.161,.451,.518,1),'marshrack':(.129,.353,.482,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'wadebud':((.839,.741,.518),(.322,.549,.290)),'rakehorn':((.580,.808,.388),(.161,.451,.518)),'marshrack':((.678,.808,.42),(.129,.353,.482))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
for stage,species in enumerate(('wadebud','rakehorn','marshrack')):
 fore=18+4*stage;length=34+6*stage
 # One anatomical barrel: smaller calf high rump vs heavier adult shoulder.
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.63
  z=-length-4+(2*length+10)*t
  hump=math.exp(-((t-.69)/.26)**2)
  x=u*r*(21+stage*3+4*hump)
  y=45+7*hump+r*(20+4*stage*hump)*f
  upper=clamp((f-.12)*3.2)
  blaze=clamp((-f-.55)*2.8)*clamp(1-5*abs(t-.65))
  if stage==0:
   foliage=upper*clamp((t-.42)*4)*.95
   return(x,y,z),pigment(.85*blaze,.94*(1-foliage)*(1-blaze),.96*foliage)
  channel=clamp(1-8*abs(abs(u)-(.35+.24*t)))*clamp((f+.1)*4)
  coat=upper*(.20 if stage==1 else .91)
  pigment_light=max(channel*.85,coat)
  return(x,y,z),pigment(.92*blaze,.95*pigment_light*(1-blaze),.96*(1-pigment_light)*(1-blaze))
 mesh_part(species,'shoulder and barrel','body',36,36,body,0)
 # A single broad curved neck anchored in the shoulder with channels
 # that continue toward the antler roots; no bark armor or loose leaves.
 def neck(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.52
  x=u*r*(18+2*stage-6*t)
  y=46+34*t
  z=fore-4+18*t+r*(16-5*t)*f
  stripe=clamp(1-9*abs(abs(u)-.58))*clamp((f+.45)*2.5)
  chest=clamp((f-.48)*3)*clamp(1-2.0*t)
  if stage==0:return(x,y,z),pigment(.9*chest,.93*(1-chest)*(.9-.55*stripe),.9*stripe*(1-chest))
  return(x,y,z),pigment(.97*chest,.96*stripe*(1-chest),.92*(1-stripe)*(1-chest))
 mesh_part(species,'browsing neck','body',30,28,neck,0)
 def head(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.64
  x=u*r*(20+stage*1.6-4*t)
  y=72-13*t+8*math.sin(PI*t)+r*(17-5*t)*f
  z=fore-5+47*t
  stripe=clamp(1-7*abs(u))*clamp((f-.19)*2.8)*clamp(1.8-2.1*t)
  # Calf nose tan; adult deep teal face opposing lime brows.
  if stage==0:return(x,y,z),pigment(.12*stripe,.96-.16*stripe,.16*stripe)
  return(x,y,z),pigment(.13*stripe,.94*stripe,.96*(1-stripe))
 mesh_part(species,'long blunt head','head',32,32,head,1)
 for side,front,hind,antler in [(-1,'foot_left','hind_left','crest'),(1,'foot_right','hind_right','crest_right')]:
  def ear(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.65
   x=side*(12+(25+2*stage)*t+3*r*f)
   y=76-(9+stage*3)*t+r*8*u
   z=fore+12-8*t+r*5*f
   inner=clamp((f-.08)*2.3)
   return(x,y,z),pigment(.12*inner,.94*inner,.96*(1-inner))
  mesh_part(species,'pendulous ear','head',22,24,ear,0)
  # Root-linked antler palm. Three rounded lobes rise from a SINGLE
  # cupped sheet, with deep channels sculpted across both colored faces.
  # Calf is a narrow two-lobe fork; adolescent broad; mature huge.
  # Four substantive broad flattened tines on the adult's ONE
  # continuous palmate rack, separated by deep rounded notches. Solve
  # the upper surface envelope on the existing 40 authoring stations
  # so crest reach, normalized head height and native gait remain exact.
  def mature_tines(t):
   peaks=[(.175,1.0,.082),(.375,.95,.088),(.600,.88,.094),(.825,.76,.095)]
   broad=max(g*math.exp(-((t-c)/w)**6) for c,g,w in peaks)
   return (11+26*broad)/max(.50,wave(t)**.44)
  def adult_antler_scale():
   lo,hi=0.,2.
   for _ in range(48):
    k=(lo+hi)/2
    height=max(82+11*t+2.5*wave(t)+wave(t)**.52*mature_tines(t)*k for t in (j/40 for j in range(41)))
    if height<125.73155:lo=k
    else:hi=k
   return (lo+hi)/2
  antler_scale=adult_antler_scale() if stage==2 else 1.
  def palm(t,a):
   f=math.sin(a);u=math.cos(a);r=wave(t)**.52
   spread=[25,42,58][stage]
   x=side*(10+spread*t)
   b=wave(t)
   lobes=2 if stage==0 else 3
   comb=(.5+.5*math.cos(2*PI*(t-.18)*lobes))**2
   upper=(6+stage*5)+(8+stage*6)*comb
   if stage==2:upper=mature_tines(t)*antler_scale
   lower=3+stage*4
   y=82+[19,14,11][stage]*t+2.5*b+r*(upper if u>=0 else lower)*u
   groove=(.5+.5*math.cos(2*PI*t*lobes+2.4*u))**9
   z=fore+9-9*t+3*b+r*(4+stage*2.8)*f-2.1*groove*r*f
   if stage==2:
    # Palinately flattened woody rack, not rounded conical spikes.
    # A thin continuous antler surface follows actual four-tine crest.
    z=fore+9-9*t+3*b+r*(5.7-1.8*groove)*f
   border=clamp((abs(u)-.73)*3.2)
   if stage==0:return(x,y,z),pigment(.17*border,.08*(1-groove),.96)
   if stage==1:return(x,y,z),pigment(.18*border,.95*(1-groove),.95*groove)
   ridge=clamp((abs(u)-.64)*5)*clamp((mature_tines(t)-15)/20)
   return(x,y,z),pigment(.19*border+.08*ridge,.06*groove,.96*(1-.33*border-.12*ridge)*(1-.41*groove))
  mesh_part(species,'scalloped rake palm',antler,40,28,palm,0)
  # Individually articulated long legs with knee/hock taper and broad
  # split bog hooves: preserve its actual moving hind and front joints.
  for joint,z0,x0,isfront in [(front,fore,16,True),(hind,-fore,15,False)]:
   def limb(t,a):
    u=math.cos(a);f=math.sin(a);r=wave(t)**.41
    x=side*(x0+5*t)+r*(10+stage*1.4-4*t)*u
    y=56-49*t
    z=z0+(-4 if isfront else 2)*t+(-7 if isfront else 8)*math.sin(PI*t)+r*(11-4*t)*f
    light=clamp((t-.58)*4)
    stripe=clamp(1-9*abs(u+.25))*clamp((.75-t)*2.5)
    if stage==0:return(x,y,z),pigment(.12*stripe,.95*(1-light),.95*light)
    if stage==1:return(x,y,z),pigment(.12*stripe,.9*light,.96*(1-light))
    return(x,y,z),pigment(.13*stripe,.88*clamp((.38-t)*3),.96*clamp((t-.05)*3))
   mesh_part(species,'foreleg' if isfront else 'hindleg',joint,26,24,limb,0)
   for toe in (-1,1):
    def hoof(t,a):
     u=math.cos(a);f=math.sin(a);r=wave(t)**.54
     x=side*(x0+5)+toe*(2.8+4.5*t)+r*(5.5+stage*1.0)*u
     y=4+r*4.2*f;z=z0-11+22*t+2.5*t*t
     stripe=.24*clamp((f-.15)*2.5)
     if stage==1:return(x,y,z),pigment(stripe,.92,.07)
     return(x,y,z),pigment(stripe,.11,.94)
    mesh_part(species,'split hoof',joint,18,20,hoof,0)
 def tail(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.64
  return(r*8*u,49+12*t+r*5*f,-length+4-14*t),pigment(.06*clamp(f),.92*(1-t),.93*t)
 mesh_part(species,'short lifted tail','brush',20,22,tail,0)
 if stage:
  def bell(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.62
   if stage==2:
    # Adult marsh moose has a visible hanging browsing bell beneath the
    # muzzle. One flattened tapered root leaf bends toward the front,
    # rather than a short round blob recessed between its legs.
    taper=r*(1-.38*t)
    x=taper*14*u
    y=52-29*t+r*1.5*f
    z=fore+20+13*t+r*3.8*f
    central=clamp(1-2.8*abs(u))
    return(x,y,z),pigment(.16*central*clamp(f),.92*clamp((f+.18)*2.1)*(.65+.35*central),.91*clamp((-f+.25)*2.1))
   return(r*(8+stage*2)*u,51-25*t+r*2*f,fore+20+8*t+r*7*f),pigment(.14*clamp(f),.94*clamp((f+.25)*2.0),.88*clamp((-f+.1)*2.2))
  mesh_part(species,'hanging root bell','body',24,20,bell,0)

scene['source']='Original F134 Minnesota marsh moose family / approved refinement 2026-11-03'
(out/'moose-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'moose-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))