"""Approved Minnesota F014 original loon sculpts, Blender 4.5 evaluated native joint meshes."""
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
 mats={'loobit':(.192,.322,.451,1),'yodeloon':(.223,.259,.549,1),'reverloon':(.259,.192,.518,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'loobit':((.580,.776,.871),(.192,.322,.451)),'yodeloon':((.420,.710,.839),(.223,.259,.549)),'reverloon':((.482,.741,.937),(.259,.192,.518))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



# Each surface is closed feathered tissue. The dark feather contours,
# white checker markings and throat wave pigments are part of the skin,
# not floating dots, rings or pasted decals.
def clamp(x):return max(0,min(1,x))
def check(t,a):
 u=math.cos(a)
 q=(.5+.5*math.cos(PI*(t*9+.55*math.cos(a))))**14
 v=(.5+.5*math.cos(PI*(u*4+t*1.2)))**12
 return clamp(2*q*v)*clamp((t-.12)*10)*clamp((.93-t)*10)

for species,chick,echo in [('loobit',True,False),('yodeloon',False,False),('reverloon',False,True)]:
 y=61 if chick else 83;z=18 if chick else 25;rhead=17 if chick else 13
 def body(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.64
  # Broad belly narrowing toward tail and chest; wing roots hug scapula.
  x=r*(26 if chick else 23)*u*(.88+.18*t)
  yy=35+6*t-22*r*f
  zz=-43+(79 if chick else 82)*t
  pale=clamp((f-.08)*2.8)
  freckle=check(t,a)*clamp((-f-.12)*3)
  return(x,yy,zz),pigment(.30*pale+.95*freckle,.73*pale+.06*(1-pale),.96*(1-pale)*(1-freckle))
 mesh_part(species,'plumage hull','body',32,32,body,0)
 def neck(t,a):
  u=math.cos(a);f=math.sin(a);rr=max(0,math.sin(PI*t))**.39
  # Long curved native neck, a reverse S profile with a white cheek stripe.
  x=u*rr*(17-8*t if chick else 18-8*t)
  yy=28+(y-25)*t
  zz=14+(z-16)*t+9*math.sin(PI*t)
  radius=(13-4*t if chick else 15-5*t)
  zz+=rr*radius*f
  stripe=clamp(1-9*abs(abs(u)-.65))*clamp((t-.42)*6)
  pale=clamp((f-.30)*3)*.65
  if echo:
   # Native spectral loon has readable long white neck marks on
   # both flanks, not an all-navy neck in the rear three-quarter.
   stripe=max(clamp(1-3.6*abs(abs(u)-.62)),.94*clamp(1-5.5*abs(abs(u)-.90)))*clamp((t-.33)*5.5)
   pale=clamp((f+.02)*2.4)*.62
   return(x,yy,zz),pigment(.94*stripe+.07*pale,.80*pale*(1-stripe),.95*(1-max(stripe,pale)))
  return(x,yy,zz),pigment(.84*stripe+.08*pale,.80*pale,.94*(1-max(stripe,pale)))
 mesh_part(species,'curved neck','body',32,28,neck,0)
 def head(t,a):
  u=math.cos(a);f=math.sin(a);rr=max(0,math.sin(PI*t))**.65
  x=rhead*rr*u; yy=y+(rhead-2)*(2*t-1)
  zz=z+rr*(rhead+2)*f+2*(t-.5)
  cheek=clamp((f-.55)*3)*clamp(1-7*abs(t-.32))
  return(x,yy,zz),pigment(.22*cheek,.35*cheek,.98-.63*cheek)
 mesh_part(species,'rounded crown','head',24,24,head,0)
 def throat(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.70
  wid=24 if chick else (24 if echo else 20)
  yy=(17+41*t if chick else 25+45*t)
  x=wid*r*u
  zz=(30+4*t if chick else 22+10*t)+r*19*f
  # Ring pigment follows oval contours and bell surface. Ring centers at
  # front lower throat; both side and rear are true rounded flesh.
  radius=((x/wid)**2+((yy-(40 if chick else 46))/(21 if chick else 25))**2)**.5
  wave=(.5+.5*math.cos(PI*radius*(7.0 if echo else 5.6)))**4
  front=clamp((f+(.42 if echo else .12))*3)
  if chick: return(x,yy,zz),pigment(.67*clamp((f-.64)*4)*clamp((t-.4)*3),.94,.03)
  return(x,yy,zz+2.3*r*front*wave),pigment(.92*wave*front,.92*front*(1-wave),.96*(1-front))
 mesh_part(species,'call resonator','body',32,32,throat,1)
 for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  def wing(t,a):
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.65
   # The wing leading edge is one thick sculpted shield, primaries
   # graduate from three clean joined quills instead of balls.
   if echo:
    x=side*(11+41*t+8*math.sin(PI*t)+r*13*u)
    yy=37+49*t+r*16*u+5*r*f
    zz=-2-23*t+r*9*f
   else:
    x=side*(13+12*t+r*12*f)
    yy=43-16*t+r*15*u
    zz=11-48*t+r*4*f
   patch=check(t,a)*.97
   band=clamp((t-.43)*7)*clamp((.67-t)*7)*clamp((abs(u)-.25)*3)
   if echo:
    # Three broad pale echo bands flow across the live wing coverts.
    rim=clamp((abs(u)-.44)*2.6)
    wave_mark=clamp((.15-abs(t-(.35+.13*math.sin(3*PI*u))))*6)
    pale=max(rim*.92,wave_mark*.7,band*.8)
    return(x,yy,zz),pigment(.75*patch+.17*pale,.94*pale*(1-patch),.95*(1-pale)*(1-patch))
   return(x,yy,zz),pigment(patch+.77*band*(1-patch),.88*band*(1-patch),.94*(1-patch)*(1-band))
  mesh_part(species,'scapular feathers',arm,32,32,wing,0)
  for i in range(3):
   def primary(t,a):
    u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.67*(.76+.34*t)
    if echo:
     x=side*(24+31*t+7*i+8*math.sin(PI*t)+r*8*u)
     yy=59+23*t-15*i+16*math.sin(PI*t)+r*7*u
     zz=-8-21*t+3*i+r*7*f
    else:
     x=side*(17+9*t+2*i+r*4*f);yy=40-15*t+5*i+r*6*u;zz=6-53*t-3*i+r*4*f
    band=clamp((t-.35)*9)*clamp((.82-t)*9)
    white=clamp((.3-abs(u))*6)*clamp((t-.5)*4)
    if echo:
     pale=max(clamp((abs(u)-.38)*2.2),.85*band)
     glint=.48*clamp((abs(u)-.78)*4)*clamp((.9-t)*3)
     return(x,yy,zz),pigment(.91*glint,.96*pale*(1-glint),.95*(1-pale)*(1-glint))
    return(x,yy,zz),pigment(.93*white,.85*band*(1-white),.95*(1-white)*(1-band))
   mesh_part(species,'primary feather',tip,22,20,primary,0)
  if echo:
   # A ghost wing is two curving overlapping wave-lobes, not a
   # generic spiky angel wing. Raised roots meet the native scapula.
   # F014's broad ghost wing is a genuinely curved wave curtain.
   # The old x/y co-linear cross-section became a skinny upright
   # blade at native battle oblique. Transport independent broad
   # and depth axes along the same continuous sweeping wing root.
   from mathutils import Vector
   def wave_center(t):
    return Vector((side*(25+40*t+8*math.sin(PI*t)),56+34.85*math.sin(PI*t)-5*t,-13-24*t+4*math.sin(PI*t)))
   def echo_plume(t,a):
    u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.52
    center=wave_center(t)
    tangent=(wave_center(min(1,t+.002))-wave_center(max(0,t-.002))).normalized()
    depth_hint=Vector((side*.52,0,.854)).normalized()
    broad=depth_hint.cross(tangent).normalized()
    deep=tangent.cross(broad).normalized()
    scallop=1+.055*(.5+.5*math.cos(5*a+7*t))**3
    wide=(21+4*math.sin(PI*t))*(1-.40*t)
    depth=(12.5-3.5*t)
    p=center+r*scallop*(broad*(wide*u)+deep*(depth*f))
    # Dark central wave mass with broad bright cyan crest and
    # curved pale streaks; both outward faces preserve the same
    # physical wave contour. White only on a narrow raised froth.
    rim=clamp((abs(u)-.38)*2.6+.20*t)
    stroke=clamp((.18-abs(u-.28*math.sin(2*PI*t)))*6)*clamp((t-.12)*6)*clamp((.92-t)*5)
    pale=max(rim,.74*stroke,.14)
    foam=.47*clamp((abs(u)-.77)*5)*clamp((.75-t)*3)
    return tuple(p),pigment(.94*foam,.96*pale*(1-foam),.95*(1-pale)*(1-foam))
   mesh_part(species,'spectral wave lobe',tip,30,28,echo_plume,0)
  def tail(t,a):
   from mathutils import Vector
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.65
   def center(t):
    if chick:return Vector((side*(2+10*t),35-8*t,-17-34*t))
    return Vector((side*(7+14*t+7*math.sin(2*PI*t)),34+(27 if echo else 38)*t+(18 if echo else 11)*math.sin(2*PI*t),-26-(46 if echo else 35)*math.sin(1.64*t)+17*t**4))
   path=center(t)
   tangent=(center(min(1,t+.001))-center(max(0,t-.001))).normalized()
   lateral=tangent.cross(Vector((1,0,0))).normalized()
   across=lateral.cross(tangent).normalized()
   p=path+across*(r*u*(9 if chick else 7))+lateral*(r*f*4)
   band=clamp((abs(u)-.37)*2.1)
   return tuple(p),pigment(.07*band,.94*band,.96*(1-band))
  mesh_part(species,'echo tail' if not chick else 'short paddle tail','body',30,24,tail,0)
  # A real web between native three toes, anchored at the hock.
  def web(t,a):
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.63
   x=side*12+r*u*(7+6*t);yy=4+r*2.8*f;zz=4+21*t+2.5*r*(1-abs(u))
   rib=clamp(1-8*abs(abs(u)-.49))
   return(x,yy,zz),pigment(0,.36*rib,.95-.36*rib)
  mesh_part(species,'webbed paddle',foot,16,24,web,0)

scene['source']='Original Northstar MN_F014 native loon family sculpture / approved front-and-back designs'
(out/'loon-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'loon-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))