"""Original Northstar F045 Kettlurk: sculpted waterfall vortex, approved native front/back."""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'kettlurk':((12/31,25/31,29/31),(7/31,7/31,20/31))}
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
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.48;return mat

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
name='kettlurk';coll=bpy.data.collections.new(name+' / continuous waterfall apparition');scene.collection.children.link(coll);objects[name]=coll
# Stream surface has broad, angular, physically sculpted sheet edges and
# river-cut grooves. White and indigo ribbons follow the entire stream
# along its length. Never paint a blue sphere with thin decorative stripes.
def smooth(a,b,x):
 t=clamp((x-a)/(b-a));return t*t*(3-2*t)
def stream(label,joint,center,width,depth,rows=42,sides=30,turn=0.,pointed=False):
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;P=Vector(center(t));axis=(Vector(center(min(1,t+.001)))-Vector(center(max(0,t-.001)))).normalized()
  if prev is None:
   U=axis.cross(Vector((0,0,1))).normalized()
   if U.length<.5:U=axis.cross(Vector((1,0,0))).normalized()
  else:U=prev.rotation_difference(axis)@U;U=(U-axis*U.dot(axis)).normalized()
  V=U.cross(axis).normalized();frames.append((P,U.copy(),V.copy()));prev=axis
 def sample(t,a):
  p,U,V=frames[round(t*rows)];u,v=math.cos(a),math.sin(a);r=wave(t)**.43
  if pointed:r*=1-.91*t
  # Sinuous ridges actually rise from the water sheet; sharply folded
  # outer edges avoid the inflatable rounded profile of the rejected art.
  phase=1.1*math.sin(2*PI*t)+turn;groove=(.5+.5*math.cos(5*a+2*t+turn))**4
  x=r*width(t)*soft(u,.55)*(1+.17*groove);d=r*depth(t)*soft(v,.88)*(1+.38*groove)*(.25+.75*max(0,1-abs(u))**.40)
  if label in ('interwoven current','raised blade of spiral foam'):
   # Edge crests rise and fall in actual longitudinal perspective, not an oval tube.
   x*=1+.15*math.sin(7*PI*t+turn)*abs(u)**3;d+=r*depth(t)*.22*math.cos(9*t+3*a+turn)*abs(v)**4
  P=p+U*(x*math.cos(phase*.23)-d*math.sin(phase*.23))+V*(x*math.sin(phase*.23)+d*math.cos(phase*.23))
  # White crest on BOTH visible faces. Broad cyan middle and deep narrow
  # trough recur around the side so original back is as readable as front.
  stripe=math.cos(2*a+phase);foam=smooth(.24,.71,stripe)
  trough=smooth(.14,.76,-stripe)*(.76+.24*smooth(.05,.5,abs(v)))
  return tuple(P),pigment(.98*foam,.98*(1-foam)*(1-trough),.98*(1-foam)*trough)
 part(name,label,joint,rows,sides,sample)
# Actual vortex: two continuous broad arcs coil around empty space. Each
# follows much more than a semicircle, with tapering overlapping tips under
# the other arc. This forms a coherent double spiral from either camera.
for s in (-1,1):
 def arc(t):
  theta=PI*(1.42*t-.21);RR=1+.04*math.sin(2*PI*t)
  return(s*((29+5*math.sin(2*theta))*math.sin(theta))*RR+8*s*math.cos(theta)+2.6*s*math.sin(theta)**2,49+s*32*math.cos(theta)+5*math.sin(theta),5+s*(5+8*math.sin(theta))+5*math.sin(2*PI*t))
 stream('interwoven current','body',arc,lambda t:5+9*wave(t)**1.7*(.76+.24*math.cos(2*PI*t+s)),lambda t:2.8+2.8*wave(t),48,32,s*.7)
for s in (-1,1):
 def surge(t):
  theta=PI*(.12+1.10*t)
  return(s*35*math.sin(theta)+8*s*math.cos(theta),49+s*32*math.cos(theta)+5*math.sin(theta),8+s*7+6*math.sin(2*theta))
 stream('raised blade of spiral foam','body',surge,lambda t:4+7*wave(t),lambda t:1.0+wave(t),34,18,s*.55,True)
# A shallow sculpted bridge over the vortex attaches the face/two shoulders
# to the current body, cutting cleanly across its crown instead of a ball.
def cross(t):return(-36+72*t,70+9*wave(t)+5*math.sin(2*PI*t),4+7*wave(t))
stream('transverse shoulder surge','body',cross,lambda t:7+2*wave(t),lambda t:2.5+1.5*wave(t),34,28,.4)
# Tapered central face of translucent ice-like water, strongly angular nose
# and white flared forehead planes. Eyes and brows stay native animated.
def mask(t,a):
 u,v=math.cos(a),math.sin(a);r=wave(t)**.43;X=15*r*soft(u,.45)*(0.34+.80*t);Y=72+35*t+3.5*r*u;Z=7+2*t+r*12*soft(v,.48)+11*(1-t)**2
 bridge=clamp((.22-abs(u))*6)*smooth(.0,.48,v);side=smooth(.2,.7,abs(u));upper=smooth(.63,.82,t);white=clamp(bridge*.85+side*.55+upper*.35);dark=smooth(.05,.73,-v)*.94
 slash=smooth(.14,.38,abs(u))*smooth(.16,.56,v)*smooth(.17,.39,t)*(1-smooth(.58,.83,t));dark=max(dark,.93*slash);white*=1-.94*slash
 return(X,Y,Z),pigment(white,.97*(1-white)*(1-dark),.98*(1-white)*dark)
part(name,'angular water mask','head',32,32,mask)
# Sharp forked white water-crown horns; broader ridged root, taper to a
# directed sweep, no floppy rabbit ears. Tiny center crest joins two forks.
for s,arm,tip,crest,foot in [(-1,'left','tip_left','crest','foot_left'),(1,'right','tip_right','crest_right','foot_right')]:
 def horn(t):return(s*(5+10*t+2*wave(t)),99+24*t+3*wave(t),7-39*t+3*wave(t))
 stream('swept horn',crest,horn,lambda t:4.4+1.8*wave(t),lambda t:2.2+wave(t),26,22,s*.4,True)
 def fork(t):return(s*(9+20*t),99+14*t+6*wave(t),4-30*t)
 stream('forked crown crest',crest,fork,lambda t:3.7+wave(t),lambda t:1.7+wave(t),20,18,s*.6,True)
 # Native shoulder and palm hinges remain fixed. Flow over hinge and joint
 # overlap rather than visibly segmented rounded upper arms and wrists.
 def upper(t):return(s*(19+23*t+6*wave(t)),77-26*t,3+13*t+3*wave(t))
 stream('upper current arm',arm,upper,lambda t:5.4+2.0*wave(t),lambda t:3.4+1.3*wave(t),30,26,s*.6)
 def palm(t):return(s*(35+16*t+6*wave(t)),63-33*t,12+10*t+4*wave(t))
 stream('webbed palm',tip,palm,lambda t:6.3+2.1*wave(t),lambda t:3.6+1.5*wave(t),30,26,s*.5)
 # Thin plunging blades physically fold and web into palms with pointed
 # separated hooks; no round mass at end of each finger.
 for i in (-1,0,1):
  def finger(t,i=i):return(s*(48+8*t+3*wave(t))+i*(7+6*t),36-24*t-5*wave(t)+3*abs(i),23+9*wave(t)-6*t+2*i)
  stream('curved web finger',tip,finger,lambda t:6-2*t,lambda t:2.8-0.8*t,20,16,s*.3,True)
 def lower(t):return(s*(13+13*t+7*wave(t)),30-23*t,4+17*t)
 stream('lower current leg',foot,lower,lambda t:8+3*wave(t),lambda t:4+2*wave(t),26,22,s*.5)
 # Low splashing wavelike feet, broad white front ridges, on y=0 native floor.
 def step(t,a):
  u,v=math.cos(a),math.sin(a);r=wave(t)**.40;ridge=(.5+.5*math.cos(4*a+2*t))**5
  X=s*(19+10*t)+r*(10+7*(1-t))*soft(u,.80);Y=max(0,6-5*t+r*(3.5+2*(1-t))*soft(v,.75));Z=2+34*t+5*r*math.cos(3*PI*u)
  light=smooth(-.1,.65,v);white=clamp(light*(.5+.5*ridge));return(X,Y,Z),pigment(white,(1-white)*light*.95,(1-white)*(1-light)*.95)
 part(name,'braced water foot',foot,24,26,step)
 for i in (-1,1):
  def splash(t,i=i):return(s*(24+9*t)+i*9*t,4+13*wave(t)-3*t,12+16*t+3*i)
  stream('foaming foot spur',foot,splash,lambda t:4.8+wave(t),lambda t:1.9,16,16,s*.4,True)
scene['source']='Authorized Northstar F045 Kettlurk, redesigned from 2603 sprite; true open vortex and sculpted foam sheets.'
(out/'kettlurk-guardian.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str(out/'kettlurk-guardian.blend'),compress=True)
print('vertices',sum(len(p['positions'])for p in parts),'parts',len(parts),flush=True)
# Studio-only proxies for original native eye hinge coordinates, not exported.
def proxy(p,r,c):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=22,ring_count=12,location=xyz(p));ob=bpy.context.object;ob.name='STUDIO ONLY native eye proxy';ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new('eye');m.diffuse_color=(*c,1);ob.data.materials.append(m);return ob
for s in (-1,1):
 proxy((s*7,91,21.5),(3.8,1.55,1.2),(.04,.11,.18)).rotation_euler.y=-s*.40;proxy((s*7,91.4,22.55),(1.6,.85,.65),(.58,.86,.93)).rotation_euler.y=-s*.40;proxy((s*7,93,22),(4.2,.95,1.1),(.06,.06,.32)).rotation_euler.y=-s*.40
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('neutral studio ground');m.diffuse_color=(.23,.26,.26,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.18
for loc,power,size,col in [((-4,-4,5),500,4,(1,.95,.87)),((4,-2,4),280,3,(.82,.90,1)),((1,4,5),380,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=1.84;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1000;scene.render.resolution_y=960;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(1,-4.6,1.45)),('rear',(-1,4.6,1.45)),('side',(4.6,0,1.45))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.62))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('kettlurk-'+v+'.png'));bpy.ops.render.render(write_still=True)
