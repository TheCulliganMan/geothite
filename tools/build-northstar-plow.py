"""Original Northstar Scraplow and Plowzer Minnesota snow clearing beasts; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-tactunnel.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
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
  if name=='wide articulated tread boot': rows,sides=(24,24)
  if name=='ribbed spring ankle':rows,sides=(24,16)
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
  x=w*R*u*side;y=44+23*h;z=-10+32*R*v
  bevel=clamp((abs(u*v)-.48)*2);panel=clamp((.16-abs(t-.34))*8)
  return (x,y,z),pigment(.015,.10+.44*bevel+.17*panel,.87-.46*bevel-.16*panel)
 part(s,'chamfered armored main chassis','body',31,36,body)
 def hood(t,a):
  R=math.sin(PI*t)**.43;u=spow(math.cos(a),.38);v=spow(math.sin(a),.42)
  y=56+17*spow(math.cos(PI*t),.59);x=29*R*spow(math.cos(a),.62)*(1+.06*math.sin(PI*t));z=13+25*R*spow(math.sin(a),.65)
  bevel=clamp((abs(u*v)-.6)*2.2);seam=clamp((.11-abs(t-.28))*8)
  return (x,y,z),pigment(.03+.18*bevel,.83-.27*bevel-.63*seam,.12+.07*bevel+.61*seam)
 part(s,'armored snow beast cab head','head',30,36,hood)
 if adult:
  rounded('raised armored cab brow cap','head',(0,69,21),(31,6,23),dark,22,30,.38)
  rounded('packed roof snow cap','head',(0,74,23),(27,5,21),white,19,26,.55)
 else:
  rounded('narrow slanted white cab roof rib','head',(-5,74,11),(7,5,28),white,20,24,.48)
 # Rear deep shadow exhaust/vent, metallic slats as separate material
 # inside sculpted inset panel; source silhouette recognizable from back.
 if adult:
  rounded('rear shoulder raised engine housing','body',(0,47,-40),(18,14,5),dark,20,24)
  rounded('rear inset engine grille','body',(0,47,-45),(10,8,2),ink,18,22)
  for k in range(-2,3):
   rounded('rear grille silver fin','body',(4*k,47,-47),(1.0,7,1.6),light,13,14,.5)
 else:
  rounded('rear dark radiator inset','body',(0,41,-42),(14,11,3),ink,18,22)
  for y in (35,41,47):
   rounded('rear metallic grille slat','body',(0,y,-45),(11,1.2,2),light,12,14,.5)
 rounded('chamfered rear bumper','body',(0,33,-41),(w-6,4,3),light,18,22)
 for sign,arm,foot,hind,crest in [(-1,'left','foot_left','hind_left','crest'),(1,'right','foot_right','hind_right','crest_right')]:
  # Articulated shovel ram, inner root stays deep inside chassis while
  # independently curved scoop half rides native arm pivot.
  def jaw(t,a,sign=sign):
   r=math.sin(PI*t)**.46;u,v=math.cos(a),math.sin(a)
   x=sign*(w*.38+2*t)+(14 if adult else 11)*r*spow(u,.54)
   y=43-13*t+(13-3*t)*r*spow(v,.70);z=4+45*t
   edge=clamp((v+.25)*1.1)
   return(x,y,z),pigment(.035*edge,.62*edge,.93*(1-edge))
  part(s,'sculpted articulated grown jaw root',arm,23,18,jaw)
  rounded('pale jaw joint armor',arm,(sign*w*.38,38,25),(11,9,12),light,17,16,.58)
  # Each independent curved scoop: genuinely rolled cross-section,
  # broad and double-lobed, bright lower rim and distinct adult support
  # ribs formed in actual surface. Exact source native scoop extent.
  def scoop(t,a,sign=sign):
   R=min(1,24*min(t,1-t))**.46;up=math.cos(a);face=math.sin(a)
   span=R;curl=up*span;top=max(0,curl)
   sweepline=(70-39*t+9*t*t) if adult else (62-20*t)
   scoop=(10*top*t*t if adult else -5*top*t)
   rib=(max(0,math.cos(6*PI*t))**3 if adult else .18*max(0,math.cos(4*PI*t))**4)
   x=sign*(-5+(w+19)*t+top*t*4)
   y=(23+13*t if adult else 24+9*t)+curl*(17+5*t)+scoop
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
  if adult:
   # Low backward-swept armor crest, no toy vehicle's vertical lamp
   # posts. Same two native crest pivots, three smoothly joined surfaces.
   tube(s,'swept armor crest root',crest,[(sign*18,64,11),(sign*22,73,16),(sign*24,80,15)],[7,9,6],dark,rows=18,sides=15)
   def blade(t,a,sign=sign):
    r=math.sin(PI*t)**.56;u,v=math.cos(a),math.sin(a)
    x=sign*(17+17*t)+r*8*u;y=66+23*t+r*5*v;z=34-39*t+r*7*v
    edge=clamp((v+.2)*2.8)
    return(x,y,z),pigment(.22*edge,.90*edge,.90*(1-edge))
   part(s,'swept armored crest blade',crest,22,26,blade)
   def lip(t,a,sign=sign):
    r=math.sin(PI*t)**.54;u,v=math.cos(a),math.sin(a)
    return(sign*(18+15*t)+r*4*u,71+19*t+r*2*v,30-33*t+r*3*v),pigment(.94,.035,.01)
   part(s,'swept crest white edge',crest,16,20,lip)
  else:
   lampx=sign*21;lampY=84;lampZ=7
   tube(s,'articulated elevated lamp stalk',crest,[(sign*18,64,11),(sign*19,76,10),(lampx,lampY,lampZ)],[4,5,4],dark,rows=18,sides=15)
   rounded('beveled lamp housing',crest,(lampx,lampY,lampZ),(8,8,8),dark,18,22,.47)
   rounded('deep white lamp lens',crest,(lampx,lampY+1,lampZ+7.5),(6,5,3.2),white,16,20,.60)
  # Actual original beasts walk on four powerfully articulated
  # spring legs and grounded rectangular tread-pattern feet, NEVER wheels.
  # Three closed pieces per leg, each same original foot/hind owner.
  for joint,z0 in [(foot,19),(hind,-29)]:
   def boot(t,a,sign=sign,z0=z0):
    R=math.sin(PI*t)**.40;u=spow(math.cos(a),.46);v=spow(math.sin(a),.48)
    tooth=(.5+.5*math.cos(8*PI*t))**3
    height=(12 if adult else 8)*(1-.36*t)
    x=sign*(w-5)+(13 if adult else 11)*R*u
    y=height*(1+R*v)+1.6*R*tooth*max(0,v)
    z=z0-12+((30 if adult else 25)*t)+.65*tooth*R
    top=clamp((v+.12)*1.65);lighten=top*(.32+.62*tooth) if adult else .80*top
    return (x,y,z),pigment(.055*lighten,.94*lighten,.92*(1-lighten))
   part(s,'wide articulated tread boot',joint,26,30,boot)
   # Bevel face plate rises from its boot, matching pale wedge toe of
   # the small original beast and tread-marked face in the adult.
   rounded('armored ankle foot collar',joint,(sign*(w-5),15 if adult else 12,z0+3),(10 if adult else 8,5,8),light,18,22,.52)
   upperz=8 if joint==foot else -19
   def spring(t,a,sign=sign,z0=z0,upperz=upperz):
    r=math.sin(PI*t)**.32;u,v=math.cos(a),math.sin(a)
    x=sign*((w-5)-7*t);y=11+30*t;z=z0+(upperz-z0)*t
    rib=(.5+.5*math.cos(8*PI*t))**2
    width=((11-2*t) if adult else (7.5-1.4*t))*(.72+.27*rib)
    return(x+r*width*u,y,z+r*width*v),pigment(.025,.28+.61*rib,.65-.48*rib)
   part(s,'ribbed spring ankle',joint,28,20,spring)
  # Actual side fender armor and exhaust attached to native body.
  if adult:
   rounded('sloped shoulder armor skirt','body',(sign*38,39,0),(13,9,39),dark,21,28,.52)
  if sign<0:
   tube(s,'short curled exhaust-like tail','body',[(0,45,-32),(1,52,-39),(6,62,-45),(11,67,-40)],[6,5.5,4,3.5],dark,rows=19,sides=16)
   rounded('dark tail cap','body',(11,68,-40),(4,2.5,4),ink,13,16)
  rounded('rear white tail marker','body',(sign*(w-9),45,-41),(5,5,3),white,15,17)
  if adult:
   # Thick packed snow shoulder heaps: irregular compacted lobes with
   # dark icy lower crevices and overhanging white ridges, not random balls.
   # The native sprite has high shoulder banks and icy crown.
   for i in (-1,0,1):
    def snow(t,a,sign=sign,i=i):
     R=math.sin(PI*t)**.46;u=math.cos(a);v=math.sin(a)
     lump=1+.075*math.cos(5*a+1.7*i)+.06*math.sin(8*a-5*t)
     x=sign*(w-8)+18*R*spow(u,.72)*lump;y=65+(15-i*i*3)*spow(math.cos(PI*t),.90)+3.3*R*u*math.sin(1.2*i+0.6);z=-15+19*i+18*R*spow(v,.72)*lump
     blue=clamp((t-.46)*2.0)*clamp((.50+math.cos(5*a+i)*.5))+.30*clamp((.5+.5*math.sin(8*a+13*t+i))**3)*clamp((.72-t)*2)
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
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=False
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
 for view,pos in [('front',(2.0,-4.5,1.7)),('back',(-2.0,4.5,1.7)),('side',(4.6,0,1.5))]:
  cam.location=pos;aim(cam,(0,0,.43));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
