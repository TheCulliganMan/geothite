"""Original native Northstar 2603 striped skink and decoy-tail lizard."""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'rekink':((31/31,24/31,4/31),(0/31,15/31,11/31)), 'revertail':((18/31,30/31,8/31),(0/31,12/31,14/31))}
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def clamp(x):return min(1,max(0,x))
def wave(t):return max(0,math.sin(PI*t))
def pigment(w,l,d):
 w,l,d=(max(0,x)for x in (w,l,d));s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def material(species):
 name=species+' original four-ink preview';mat=bpy.data.materials.get(name)
 if mat:return mat
 mat=bpy.data.materials.new(name);mat.use_nodes=True;mat.diffuse_color=(*PALS[species][0],1);nodes=mat.node_tree.nodes;links=mat.node_tree.links;at=nodes.new('ShaderNodeVertexColor');at.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(at.outputs['Color'],sep.inputs[0]);results=[]
 for j,c in enumerate(((1,1,1),*PALS[species])):
  c=tuple(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in c)
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=c;links.new(sep.outputs[j],n.inputs['Scale']);results.append(n.outputs['Vector'])
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.72;return mat

def part(species,name,joint,rows,sides,sample):
 verts=[];weights=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sample(j/rows,2*PI*i/sides);verts.append(xyz(p));weights.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}';me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free();attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(weights):attr.data[i].color=c
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);objects[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;me.materials.append(material(species));bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(clamp(attr.data[i].color[k]),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for tri in m.loop_triangles for i in tri.vertices]));ev.to_mesh_clear()

def soft(a,p):return math.copysign(abs(a)**p,a)
def smooth(a,b,x):
 t=clamp((x-a)/(b-a));return t*t*(3-2*t)
for species in ('rekink','revertail'):
 adult=species=='revertail';coll=bpy.data.collections.new(species+' / original native anatomy');scene.collection.children.link(coll);objects[species]=coll
 # Longitudinal stripes follow precise 360-degree growing scale rows. The
 # juvenile is gold-green, adult pale chartreuse and deep teal, not a swap.
 def skin(t,a,head=False):
  dark=0;phase=a;u=math.cos(phase);v=math.sin(phase)
  # three continuous back lines along spine and upper flanks, pale belly
  delta=abs((phase-PI/2+PI)%(2*PI)-PI);bands=min(abs(delta-k) for k in (0.,.62,1.22));strip=max(1-smooth(.085,.16,bands),smooth(.29,.54,-v)*.86)
  if head:strip=max(1-smooth(.10,.18,min(abs(delta-k) for k in (0.,.73,1.34))),smooth(.18,.6,-v)*.8)
  # Small overlapping scale scutes follow their native body pigment, not noise.
  scute=(.5+.5*math.cos(13*a+PI*math.floor(t*28)%2))**8
  light=strip;white=(.42 if adult else .025)*strip*max(0,v)
  return pigment(white,(1-white)*light*.97,(1-light)*(.82+.15*scute))
 def torso(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.45;facet=(.5+.5*math.cos(16*a+2.8*math.sin(PI*t*14)))**4
  # Wider pelvis and narrowing neck with believable overlaid scales.
  x=(25+4*adult*wave(t))*rad*soft(u,.83)*(1+.035*facet);y=31+rad*(19+1*adult)*soft(v,.73)+3.0*math.sin(2*PI*t);z=-55+102*t
  return (x,y,z),skin(t,a)
 part(species,'continuous long striped skink mantle','body',60,60,torso)
 # Broad flattened angular reptile skull, forward-pointed narrow snout.
 def skull(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.44;w=25*(1-(.48 if adult else .38)*t)+2.3*adult*wave(t);zz=16+(65 if adult else 64)*t;xx=rad*w*soft(u,.63);yy=34+rad*(19-6*t)*soft(v,.60)-5*t
  # cheeks slope into tapered snout; eye pocket remains under live native eye.
  yy-=2.8*math.exp(-((abs(xx)-16)/6)**2-((zz-57)/9)**2)*max(0,v)
  return (xx,yy,zz),skin(t,a,True)
 part(species,'flattened angular striped skink skull','head',44,56,skull)
 # Tail is a long true curving tapered muscular appendage; parallel transport
 # keeps longitudinal stripes from twisting discontinuously round elbow.
 def swept(label,joint,path,width,depth,rows,sides,paint,pointed=False):
  frames=[];prev=None
  for j in range(rows+1):
   t=j/rows;P=Vector(path(t));axis=(Vector(path(min(1,t+.001)))-Vector(path(max(0,t-.001)))).normalized()
   if prev is None:
    U=axis.cross(Vector((0,1,0))).normalized()
    if U.length<.5:U=axis.cross(Vector((0,0,1))).normalized()
   else:U=prev.rotation_difference(axis)@U;U=(U-axis*U.dot(axis)).normalized()
   V=U.cross(axis).normalized();frames.append((P,U.copy(),V.copy()));prev=axis
  def sample(t,a):
   P,U,V=frames[round(t*rows)];r=wave(t)**.32
   if pointed:r*=1-.88*t
   return tuple(P+U*(math.cos(a)*width(t)*r)+V*(math.sin(a)*depth(t)*r)),paint(t,a)
  part(species,label,joint,rows,sides,sample)
 # Native moving tail split exactly at the original RIGHT and RIGHT_TIP.
 def tail(t):return (63*math.sin(2.01*t),32+41*t*t,-31-32*math.sin(PI*t)+5*t**9)
 def tail_ink(t,a):
  # Three dorsal stripes enter the base, then turn into wide light/dark
  # regeneration collars, continuing around the physical circumference.
  if not adult:return pigment(0,.72*(1-smooth(.0,.35,t))*max(0,math.sin(a)),.94-.65*(1-smooth(.0,.35,t))*max(0,math.sin(a)))
  waveform=math.cos(2*PI*(4.25*t-.10+.08*math.cos(a)))
  band=smooth(-.23,.22,waveform)
  r=pigment(.24*band*max(0,math.sin(a)),.96*band*(1-.24*max(0,math.sin(a))),.94*(1-band))
  mix=smooth(.10,.28,t);base=skin(t,a)
  return tuple((1-mix)*base[k]+mix*r[k] for k in range(4))
 swept('long arched tapering native tail','right',tail,lambda t:15-5*t,lambda t:12-4*t,50,40,tail_ink)
 if not adult:
  def tip(t):return(55-29*t,65+19*math.sin(2*t),-36+23*t*t)
  swept('tapered regenerated tail tip','tip_right',tip,lambda t:13-5*t,lambda t:11-4*t,30,28,lambda t,a:pigment(0,.28*max(0,math.sin(a)),.93),True)
 else:
  # Raised regenerative double-lobed false face: not a second actual
  # animal nor floating eye spheres; bent scleral folds on both front/rear.
  for s in (-1,1):
   def decoy(t,a):
    u,v=math.cos(a),math.sin(a);r=wave(t)**.52
    # Two actual leaves with a narrow split neck and pointed outline,
    # not bulbs. Opposite twists of the broad blades remain readable
    # from oblique native battle viewpoints; the source eye anchors
    # remain x44/66 y88 z-10 and the native joint remains tip_right.
    q=r*(.62+.55*smooth(.08,.40,t)-.30*smooth(.66,.98,t))
    x=55+s*(2+18*t)+q*(10.4 if s<0 else 9.0)*soft(u,.70)
    y=71+26*t+q*2.9*u+s*2.2*wave(t)*smooth(.12,.7,t)
    z=-25+8*t+q*(7.0*soft(v,.65)+s*3.2*u)+s*.20*wave(t)*smooth(.2,.65,t)
    # A small raised central keel gives a leaf its actual folded profile.
    z+=.8*q*(1-abs(u)**.6)*v
    # broad bilateral pale rim with dark central fake eye spot, native gaze
    # animates only forward false eyes, rear marking stays on tail tip.
    # Both broad blade faces have the pale original iris field and
    # a small discrete near-black false-eye spot, with native white
    # highlight. Not a dark green patch with a pale perimeter.
    face=smooth(.25,.65,abs(v));field=smooth(.08,.26,t)*(1-smooth(.83,.98,t))*face
    spot=(1-smooth(.73,1.05,math.sqrt((u/.58)**2+((t-.55)/.245)**2)))*face
    glint=(1-smooth(.075,.20,math.sqrt((u+.16)**2+((t-.50)*3.5)**2)))*spot
    w=.83*glint
    return(x,y,z),pigment(w,.96*field*(1-spot)*(1-w),.94*(1-field)*(1-spot))
   part(species,'folded false-eye tail lobe','tip_right',34,32,decoy)
 # Four independently articulated short tapered legs and three toes each.
 for s,front,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  if adult:
   def crest(t,a):
    u,v=math.cos(a),math.sin(a);r=wave(t)**.4*(1-.88*t);return (s*(14+7*t)+r*6*u,45+14*t+r*2.4*v,47-31*t+r*4*v),pigment(.18*max(0,v),.80*max(0,v),.88*max(0,-v))
   part(species,'raised swept adult neck crest','head',22,22,crest)
  for joint,z in [(front,29),(hind,-32)]:
   # broad thigh to constrained ankle, low sculpted bent limb with real toes.
   def leg(t):return(s*(9+23*t+8*wave(t)),30-25*t,z-6*wave(t)+5*t)
   swept('bent weight bearing skink leg',joint,leg,lambda t:11-4*t,lambda t:9-3*t,28,24,lambda t,a:pigment(0,.91*smooth(.57,.8,t),.94*(1-smooth(.54,.8,t))))
   for i in (-1,0,1):
    def toe(t,i=i):return(s*32+i*(4+3*t),4+2*wave(t)-t,z+5+13*t-2*abs(i))
    swept('separate splayed skink toe',joint,toe,lambda t:3.8,lambda t:2.9,14,16,lambda t,a:pigment(.12*max(0,math.sin(a)) if adult else 0,.85,.1),True)
scene['source']='Authorized native Northstar 2603 Rekink and Revertail. Distinct continuous longitudinal scale stripes and actual regenerative decoy-tail lobes.'
(out/'rekink-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
for species,x in [('rekink',-1.08),('revertail',1.08)]:
 for ob in objects[species].objects:ob.location.x=x
bpy.ops.wm.save_as_mainfile(filepath=str(out/'rekink-family.blend'),compress=True)
# Approximate native eye placements, studio only.
def proxy(p,r,c,x):
 xx,yy,zz=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=12,location=(xx+x,yy,zz));ob=bpy.context.object;ob.name='STUDIO ONLY native gaze proxy';ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new('eye');m.diffuse_color=(*c,1);ob.data.materials.append(m);return ob
for species,x in [('rekink',-1.08),('revertail',1.08)]:
 for s in (-1,1):
  proxy((s*16,40,57),(6.4,4.9,3.6),(.97,.97,.94),x);proxy((s*16,40,62),(3.2,3.6,1.7),(.015,.025,.02),x)
  if species=='revertail':
   proxy((55+s*11,88,-10),(4.1,3.7,2.1),(.84,.95,.67),x);proxy((55+s*11,88,-8),(2.0,3.0,1.4),(.015,.025,.02),x)
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('neutral studio ground');m.diffuse_color=(.23,.26,.26,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.2,.2,.2);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.22
for loc,power,size,col in [((-4,-4,5),450,4,(1,.94,.85)),((4,-2,4),260,3,(.82,.90,1)),((1,4,5),330,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=4.0;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1440;scene.render.resolution_y=900;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(2.1,-5,2.7)),('rear',(-2.1,5,2.7))]:
 cam.location=loc;cam.rotation_euler=(Vector((.18,0,.46))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('rekink-family-'+v+'.png'));bpy.ops.render.render(write_still=True)

scene.render.resolution_x=1000;scene.render.resolution_y=860;cam.data.ortho_scale=1.85
for name,loc in [('front',(2.8,-4.7,1.5)),('rear',(2.8,4.7,1.5)),('side',(5.2,-1.4,1.7))]:
 cam.location=loc;cam.rotation_euler=(Vector((1.13,0,.47))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('revertail-'+name+'-detail.png'));bpy.ops.render.render(write_still=True)
