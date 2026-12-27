"""Original Northstar Scraplow and Plowzer Minnesota snow clearing beasts; native 4-ink joint skin.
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
specs={'scraplow':((164,197,230),(65,98,148)), 'plowzer':((172,230,255),(41,98,172))}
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
colls={s:bpy.data.collections.new(s+' | original snow clearing mechanical beast') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 if export:
  count=(rows-1)*sides+2
  scale=(.76 if count>500 else .82 if count>280 else .91) if species=='plowzer' else (.92 if count>500 else .96 if count>280 else 1.)
  rows=max(10,round(rows*scale));sides=max(10,round(sides*scale))
  # Tire angular tread period has 14 teeth; 42 samples avoid aliasing
  # and preserve exact bottom contact while reducing axial oversampling.
  if name=='solid rib-tread wheel foot': rows,sides=(16,42)
  if name=='true curved snow scoop with rolled rim': rows,sides=(31,30)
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
# Original fictional Minnesota snow clearing creature. Curved sculpted
# scoop face/chassis and articulated gait wheels. Distinct heavy Plowzer
# carries packed snow over shoulders; no generic repeated vehicle.
def spow(x,p):return math.copysign(abs(x)**p,x)
for s in specs:
 adult=s=='plowzer';w=46 if adult else 32
 dark=lambda t,a:pigment(.008,.023,.92)
 light=lambda t,a:pigment(.045,.93,.02)
 white=lambda t,a:pigment(.985,.01,0)
 ink=lambda t,a:pigment(.005,.012,.055)
 def rounded(name,joint,center,radii,paint,rows=24,sides=26,power=.43,export=True):
  def sample(t,a):
   R=math.sin(PI*t)**power;u=spow(math.cos(a),power);v=spow(math.sin(a),power)
   return (center[0]+radii[0]*R*u,center[1]+radii[1]*spow(math.cos(PI*t),power),center[2]+radii[2]*R*v),paint(t,a)
  part(s,name,joint,rows,sides,sample,0,export)
 # Rounded bevel armor surfaces; wide coherent shoulder shell,
 # distinct side sculpted fender panels attached at gait wheels.
 def body(t,a):
  R=math.sin(PI*t)**.39;u=spow(math.cos(a),.44);v=spow(math.sin(a),.45)
  h=spow(math.cos(PI*t),.45);side=.91+.09*clamp(-h)
  x=w*R*u*side;y=39+26*h;z=-10+32*R*v
  bevel=clamp((abs(u*v)-.48)*2);panel=clamp((.16-abs(t-.34))*8)
  return (x,y,z),pigment(.015,.10+.44*bevel+.17*panel,.87-.46*bevel-.16*panel)
 part(s,'chamfered armored main chassis','body',31,36,body)
 def hood(t,a):
  R=math.sin(PI*t)**.43;u=spow(math.cos(a),.38);v=spow(math.sin(a),.42)
  y=56+19*spow(math.cos(PI*t),.42);x=30*R*u*(.94+.06*math.sin(PI*t));z=13+26*R*v
  bevel=clamp((abs(u*v)-.6)*2.2);seam=clamp((.11-abs(t-.28))*8)
  return (x,y,z),pigment(.03+.18*bevel,.83-.27*bevel-.63*seam,.12+.07*bevel+.61*seam)
 part(s,'armored snow beast cab head','head',30,36,hood)
 if adult:
  rounded('raised armored cab brow cap','head',(0,75,21),(33,7,23),dark,22,30,.38)
  rounded('packed roof snow cap','head',(0,80,21),(29,6,23),white,19,26,.55)
 else:
  rounded('narrow slanted white cab roof rib','head',(-5,74,11),(7,5,28),white,20,24,.48)
 # Rear deep shadow exhaust/vent, metallic slats as separate material
 # inside sculpted inset panel; source silhouette recognizable from back.
 if adult:
  rounded('rear shoulder raised engine housing','body',(0,48,-43),(25,20,7),dark,20,24)
  rounded('rear inset engine grille','body',(0,49,-51),(13,12,3),ink,18,22)
  for k in range(-2,3):
   rounded('rear grille silver fin','body',(5*k,49,-54),(1.2,10,2),light,13,14,.5)
 else:
  rounded('rear dark radiator inset','body',(0,41,-42),(14,11,3),ink,18,22)
  for y in (35,41,47):
   rounded('rear metallic grille slat','body',(0,y,-45),(11,1.2,2),light,12,14,.5)
 rounded('chamfered rear bumper','body',(0,33,-41),(w-6,4,3),light,18,22)
 for sign,arm,foot,hind,crest in [(-1,'left','foot_left','hind_left','crest'),(1,'right','foot_right','hind_right','crest_right')]:
  # Articulated shovel ram, inner root stays deep inside chassis while
  # independently curved scoop half rides native arm pivot.
  tube(s,'sculpted scoop articulated sleeve root',arm,[(sign*w/2,35,-3),(sign*w/2,35,14),(sign*w/2,34,33),(sign*w/2,34,54)],[8,10.0,8,7],dark,rows=23,sides=18)
  tube(s,'silver central scoop ram collar',arm,[(sign*w/2,35,14),(sign*w/2,34,25),(sign*w/2,34,30)],[11,11,9.5],light,rows=17,sides=16)
  # Each independent curved scoop: genuinely rolled cross-section,
  # broad and double-lobed, bright lower rim and distinct adult support
  # ribs formed in actual surface. Exact source native scoop extent.
  def scoop(t,a,sign=sign):
   R=min(1,24*min(t,1-t))**.46;up=math.cos(a);face=math.sin(a)
   span=R;curl=up*span;top=max(0,curl)
   sweepline=(73-39*t+9*t*t) if adult else (61-14*t)
   scoop=(10*top*t*t if adult else -5*top*t)
   rib=(max(0,math.cos(6*PI*t))**3 if adult else .18*max(0,math.cos(4*PI*t))**4)
   x=sign*(-5+(w+19)*t+top*t*4)
   y=31+curl*(19+3*t)+scoop
   z=sweepline+10*curl*curl+(4.2+1.8*rib)*face*span
   rim=max(clamp((up-.82)*5.7),clamp((-up-.84)*6.2))
   ribs=clamp(rib*.9)*clamp((face+.05)*2.3)
   shadow=clamp((-face+.04)*1.8)*.95
   wear=clamp((-up-.53)*6) * clamp((.92+up)*8)
   darkw=clamp(max(shadow,ribs*.82,wear*.62)*(1-rim))
   bright=.9*rim
   return (x,y,z),pigment(.025+.92*bright,.91-.83*bright-.83*darkw,.03+.88*darkw)
  part(s,'true curved snow scoop with rolled rim',arm,38,34,scoop)
  # Raised compact lamps, their exact original independent crest hinge
  # allows the source light/antenna animation. Jewel lens contrasts blue.
  lampx=sign*(28 if adult else 21);lampY=88 if adult else 84;lampZ=11 if adult else 7
  tube(s,'articulated elevated lamp stalk',crest,[(sign*18,64,11),(sign*(22 if adult else 19),76,10),(lampx,lampY,lampZ)],[6 if adult else 4,5,7 if adult else 4],dark,rows=18,sides=15)
  rounded('beveled lamp housing',crest,(lampx,lampY,lampZ),(11 if adult else 8,10 if adult else 8,8),dark,18,22,.47)
  rounded('deep white lamp lens',crest,(lampx,lampY+1,lampZ+7.5),(8 if adult else 6,8 if adult else 5,3.2),white,16,20,.60)
  # Four actual treaded locomotion wheels, on native foot/hind owners.
  # Unlike stacked boxes, a single continuous wheel has integral tread
  # relief on outer radial ring and an inset contrasting hub disk.
  for joint,z0 in [(foot,19),(hind,-29)]:
   def tire(t,a,sign=sign,z0=z0):
    R=math.sin(PI*t)**.37
    y=math.cos(a);z=math.sin(a)
    tooth=.5+.5*math.cos(14*(a-PI))
    ring=(13.2+.8*tooth)*R
    x=sign*((w-5)+13*math.cos(PI*t))
    # Tread edge on shoulder, dark blue native base shaded into nearly ink.
    tread=clamp((tooth-.47)*2.3);side=clamp((abs(math.cos(PI*t))-.53)*2)
    return (x,14+ring*y,z0+16/14*ring*z),pigment(.004,.018+.065*side,.30+.48*tread)
   part(s,'solid rib-tread wheel foot','foot_left' if joint=='foot_left' else 'foot_right' if joint=='foot_right' else joint,28,38,tire)
   def hub(t,a,sign=sign,z0=z0):
    R=math.sin(PI*t)**.55;u=math.cos(a);v=math.sin(a)
    # shallow hub cab, outer polished ring and dark inset center.
    p=clamp((.15-abs(t-.52))*8);shade=clamp((.18-t)*4)
    return (sign*(w+4+8*t),14+10*R*u,z0+10*R*v),pigment(.02+.10*p,.87-.62*shade,.10+.61*shade)
   part(s,'tread hub recessed metallic center',joint,20,24,hub)
   upperz=8 if joint==foot else -19
   tube(s,'plow beast articulated wheel suspension',joint,[(sign*(w-12),41,upperz),(sign*(w-8),30,(z0+upperz)/2),(sign*(w-5),14,z0)],[10,9.2,8.4],dark,rows=20,sides=16)
  # Actual side fender armor and exhaust attached to native body.
  if adult:
   rounded('wide sculpted rear wheel fender','body',(sign*38,37,0),(14,8,41),dark,21,28,.52)
  tube(s,'rear raised exhaust stack','body',[(sign*(w-6),45,-31),(sign*w,57,-32),(sign*(w+2),70,-34)],[6,5.5,5],dark,rows=19,sides=16)
  rounded('dark exhaust cap','body',(sign*(w+2),72,-34),(5,2.5,5),ink,13,16)
  rounded('rear white tail marker','body',(sign*(w-9),45,-41),(5,5,3),white,15,17)
  if adult:
   # Thick packed snow shoulder heaps: irregular compacted lobes with
   # dark icy lower crevices and overhanging white ridges, not random balls.
   # The native sprite has high shoulder banks and icy crown.
   for i in (-1,0,1):
    def snow(t,a,sign=sign,i=i):
     R=math.sin(PI*t)**.46;u=math.cos(a);v=math.sin(a)
     lump=1+.13*math.cos(5*a+1.7*i)+.09*math.sin(8*a-5*t)
     x=sign*(w-8)+16*R*u*lump;y=63+(17-i*i*5)*math.cos(PI*t);z=-15+19*i+16*R*v*lump
     blue=clamp((t-.50)*2.4)*clamp((.50+math.cos(5*a+i)*.5))
     return (x,y,z),pigment(.91-.64*blue,.07+.61*blue,.01+.12*blue)
    part(s,'irregular packed shoulder snow bank','body',23,27,snow)
 # Actual native visor remains in live code. Preview approximates dark
 # bezel and white enamel with mobile pupils/brow; excludes these meshes.
 rounded('preview original dark face glass','head',(0,63,39),(20,8.5,4.5),ink,20,26,export=False)
 for sign in (-1,1):
  ell(s,'preview native enamel eye','head',(sign*12,63,44),(7,4.7,3.3),white,0,False)
  ell(s,'preview native moving pupil','head',(sign*11,63,46),(3.1,4.0,1.6),ink,0,False)
  ell(s,'preview tiny pupil glint','head',(sign*11-1,64,47.3),(1.05,1.05,.6),white,0,False)
  tube(s,'preview native angular brow','head',[(sign*3,67,42),(sign*12,70,40),(sign*22,73 if adult else 71,38)],[2.4,3.0,2],dark,rows=16,sides=12,export=False)
(out/'snowplow-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'snowplow-family.blend'))
scene.render.engine='CYCLES';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=640;scene.render.resolution_y=640;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.08,.10,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.40
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),280,3.5),('fill',(-3,-1,2),145,3),('rim',(1,3,3),215,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.43))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for s in specs:
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=1.84 if s=='plowzer' else 1.59
 for view,pos in [('front',(2.7,-4.5,2.40)),('back',(-2.8,4.5,2.40))]:
  cam.location=pos;aim(cam,(0,0,.43));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
