"""Original Northstar legendary Bunjant; authorized 2603 front/back reference.
Blender 4.5 CPU: blender -b --threads 4 --python tools/build-northstar-bunjant.py -- target/bunjant
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'bunjant':((17/31,24/31,11/31),(10/31,9/31,4/31))}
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
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.85;return mat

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
name='bunjant';coll=bpy.data.collections.new('Bunjant / original living northern timber');scene.collection.children.link(coll);objects[name]=coll
# Broad soft-edged authentic green moss islands growing over carved native
# olive bark; black trough weight is the implicit fourth native ink.
def skin(t,a,phase=0.,green=.52):
 g=(math.sin(3*a+phase+.38*math.sin(6*t))+.38*math.sin(7*a-.8*t+phase*.73)+.28*math.sin(9*t+phase*.81))/1.66
 cover=clamp((g+(green-.5)*1.2-.11)*2.15)
 flute=(.5+.5*math.cos(6*a+.8*math.sin(4*t+phase)+phase))**4
 cover*=1-.68*flute
 shade=.29*flute
 return pigment(.065*cover*(.5+.5*math.cos(a-1.4))*clamp((t-.2)*2.8),.91*cover,.96*(1-cover)-shade*(1-cover))

def moss(t,a,phase=0.):
 stripe=.5+.5*math.sin(6*t+2*math.cos(a)+phase)
 edge=clamp((abs(math.cos(a))-.72)*3.4)
 grain=(.5+.5*math.cos(2*a+.60*t+phase))**4
 cover=clamp(.54+.26*stripe-.17*edge-.48*grain)
 return pigment(.03*cover,.94*cover,.93*(1-cover))

def plate(t,a,phase):
 # Authored shoulder bark: a few large alternating live-moss slabs rather
 # than narrow noisy streaks. Offset the seams so the wood feels grown.
 u=(a+phase*.14+.07*math.sin(8*t))%(2*PI)
 x=u/(2*PI)*5; y=t*3+.16*math.sin(2*a)
 xq=math.floor(x);yq=math.floor(y)
 seam=max(clamp((.11-min(x%1,1-x%1))*8),clamp((.095-min(y%1,1-y%1))*9))
 moss_weight=.95 if (xq+yq)%2==0 else .11
 return pigment(.015*moss_weight,moss_weight*(1-.40*seam),(.99-.91*moss_weight)*(1-.24*seam)),seam

def tube(label,joint,start,end,width,depth,phase=0.,bow=(0,0,0),rows=22,sides=24,kind='bark',point=False):
 a,b=Vector(start),Vector(end);delta=b-a;tangent=delta.normalized();right=tangent.cross(Vector((0,0,1))).normalized();forward=right.cross(tangent).normalized();curve=Vector(bow)
 def sample(t,angle):
  u,v=math.cos(angle),math.sin(angle)
  # Tool-worn timber branches taper and change cross section where bent.
  rad=(min(1.,t*5,(1-t)*9)**.55 if kind=='prong' else min(1.,t*5,(1-t)*1.9)**.62 if point else wave(t)**.47)
  twist=math.cos(6*angle+.8*math.sin(4*t+phase)+phase)
  flutes=1+(.19 if kind!='leaf' else .15)*twist-.052*math.cos(11*angle-4*t+phase)
  section=(width[0]*(1-t)+width[1]*t)*rad*flutes
  deep=(depth[0]*(1-t)+depth[1]*t)*rad*(1+.045*twist)
  c=a+delta*t+curve*math.sin(PI*t);p=c+right*section*soft(u,.72)+forward*deep*soft(v,.78)
  color=moss(t,angle,phase) if kind=='leaf' else skin(t,angle,phase,.50)
  if label=='massive carved shoulder and forearm':
   bark,seam=plate(t,angle,phase)
   coverage=clamp((.64-t)*4)
   color=tuple(color[i]*(1-coverage)+bark[i]*coverage for i in range(4))
   p-= (right*math.cos(angle)+forward*math.sin(angle))*rad*coverage*seam*.75
  if 'draped shoulder moss' in label:
   # Broad outward-facing plates, triangular runoff toward the distal edge.
   bark,seam=plate(t,angle,phase)
   color=tuple(.76*bark[i]+.24*color[i] for i in range(4))
   p-=(right*u+forward*v)*rad*seam*.50
  if label=='drooping rooted moss beard':
   ridge=(.5+.5*math.cos(4*angle+phase+2*t))**4
   p-=(right*u+forward*v)*rad*ridge*1.1
   color=pigment(.01,.94*(1-.72*ridge),.12+.32*ridge)
  if kind=='prong':
   cap=clamp((t-.86)*7);p.y+=rad*clamp((t-.62)*3)*2.0*u
   color=tuple((1-cap)*color[i]+cap*pigment(.07,.21,.64)[i] for i in range(4))
  return tuple(p),color
 part(name,label,joint,rows,sides,sample)

# Broad asymmetrically fluted trunk. Green growth is integrated into real
# raised bark surfaces, particularly the broad rounded shoulders and upper
# chest rather than an unrelated speckled decal.
def torso(t,a):
 u,v=math.cos(a),math.sin(a);rad=wave(t)**.46
 flute=math.cos(6*a+.8*math.sin(4*t+1.2)+1.2);grain=math.cos(13*a-3*t+.9)
 w=(23+7*t)*rad*(1+.105*flute+.055*grain)
 x=w*soft(u,.83);y=11+58*t;z=w*.70*soft(v,.82)+3.4*t-4*(1-t)
 return(x,y,z),skin(t,a,1.2,.56)
part(name,'continuous weathered trunk torso','body',36,40,torso)
# Stern broad head rooted under the prong crown. Dark eye pockets are on
# the same head surface; actual gaze/brow still animate at their native loci.
def head(t,a):
 u,v=math.cos(a),math.sin(a);rad=wave(t)**.58
 crest=(.5+.5*math.cos(7*a+4*t+.5))**4
 x=19.2*rad*soft(u,.76)*(1+.044*crest);y=50+44*t+rad*1.3*u
 z=1+20*rad*soft(v,.76)*(1-.042*crest)
 # Transition from cheeks into a broad lichen-covered brow. Recess the
 # two inner eye pits slightly without burying the native animated eyes.
 eye=math.exp(-((abs(x)-9)/6.5)**2-((y-74)/5.)**2)*clamp((v-.35)*3.)
 z-=2.2*eye
 col=skin(t,a,4.1,.63);weight=clamp(eye*.85)
 return(x,y,z),pigment(col[0]*(1-weight),col[1]*(1-weight),col[2]*(1-weight)+.58*weight)
part(name,'carved stern living-wood head','head',34,38,head)
# The original silhouette's branching broken stump crown. The central
# branch and separate shorter side prongs have real fluted bevels and
# irregular rim heights, not generic cones or foliage spikes.
for k,(start,end,w,d) in enumerate([
 ((0,80,0),(-3,112,-4),(6.8,3.2),(6.4,2.4)),
 ((-8,82,0),(-19,107,-9),(6.2,2.8),(5.4,2.8)),
 ((-12,84,-3),(-29,101,-10),(4.9,2.4),(4.6,2.4)),
 ((8,82,0),(18,109,-7),(6.0,2.8),(5.4,2.4)),
 ((13,85,-3),(27,103,-11),(4.8,2.3),(4.5,2.3)),
]):
 tube('weathered crown prong','crest',start,end,w,d,k*.8,(1.2*(-1)**k,0.,1.0),18,20,'prong',True)
# Long shaggy moss and bark beard. The shorter outer locks overlap the
# centre of the trunk, leaving the original face unoccluded.
for i in (-2,-1,0,1,2):
 tube('drooping rooted moss beard','head',(i*5,68,14),(i*9,33+i*i*3,28),(7.4,3.5),(5.2,2.1),i*.75,(i*.8,2.4,2.8),20,20,'leaf',True)
for side,arm,tip,crest,foot in [(-1,'left','tip_left','crest','foot_left'),(1,'right','tip_right','crest_right','foot_right')]:
 # Shoulder and forearm stay a single strong bent timber form. Native
 # arm pivot at +/-23,54,1 and palm pivot at +/-43,37,10 are retained.
 tube('massive carved shoulder and forearm',arm,(side*23,59,1),(side*45,36,10),(16,12),(14,12),side*1.5,(side*8,5.,-1.),24,26,'bark')
 # Each huge fist is a real timber end: broad convex transverse cut
 # face directed outward/front, concentric annual-ring grooves in relief.
 def hand(t,a):
  u,v=math.cos(a),math.sin(a)
  # Axis points slightly outward as in the stooped illustrated front.
  axis=Vector((side*.40,-.23,.884)).normalized()
  right=Vector((axis.z,0,-axis.x)).normalized();up=axis.cross(right).normalized()
  if t<.58:
   rad=math.sin(PI*.5*t/.58)**.53
   along=-13+24*t/.58
  else:
   q=(t-.58)/.42
   rad=max(0,1-q)**.75
   along=11+2.8*math.sin(PI*.5*q)
  r=rad*(1+.025*math.cos(5*a+side))
  c=Vector((side*47.5,32.5,12))+axis*along
  ring=math.cos(2*PI*(rad*2.5+.035*math.sin(3*a+side)))
  groove=clamp((ring-.28)*1.36)
  p=c+right*(14.5*r*soft(u,.85))+up*(15*r*soft(v,.86))
  if t>=.58:
   p-=axis*groove*.68*rad
   # Three readable, irregular olive/moss growth rings; black implicit
   # pigment in grooves, exact four original inks retained.
   light=clamp(.28+.52*(.5-.5*ring)+.10*math.sin(a+side))
   color=pigment(.025*light,light*(1-.3*groove),.88*(1-light)*(1-.35*groove))
   if t==1:color=pigment(0,.2,.74)
  else:
   color=skin(t,a,side*1.2+2,.64)
  return tuple(p),color
 part(name,'massive root fist palm',tip,24,24,hand)
 for i in (-1,0,1):
  tube('root finger',tip,(side*(47+i*5),33,14),(side*(50+i*8),12+5*i*i,23),(5.4,2.5),(5.1,2.2),i*.9+side,(side*1.8,-1.2,2.1),12,14,'bark',False)
 # Mature shoulder cloak: original three front and three back locks on
 # each side are low moss leaves rooted into the living shoulder. They
 # remain on the native corresponding crest joint, not static decoration.
 for i in (-1,0,1):
  tube('forward draped shoulder moss',crest,(side*(20+5*i),87,-2),(side*(28+5*i),49,18),(10.0,5.3),(4.7,2.),i*.8+side,(side*5,3,5.),16,16,'leaf',True)
  tube('rear draped shoulder moss',crest,(side*(11+6*i),88,-3),(side*(18+9*i),33+i*6,-32),(11.0,5.4),(5,2.2),i*.9-side,(side*4,2.,-6.),16,16,'leaf',True)
 # Moss on each swinging upper limb is attached to that arm, not cloak.
 for i in (-1,0,1):
  tube('attached upper-arm moss mat',arm,(side*25,69,8*i),(side*46,42,10*i),(7.6,3.2),(3.0,1.6),i*.8+side,(side*3,2.,2.),13,14,'leaf',True)
 # Original broad short weight-bearing root ankles and large planted feet.
 tube('root-bearing trunk leg',foot,(side*14,35,0),(side*25,6,4),(11.5,13.2),(10,10),side*.8,(side*2.,0.,0.),22,22,'bark')
 def foot_pad(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.51
  return(side*25+rad*14.5*soft(u,.76),6+rad*5.9*soft(v,.76),-7+31*t),skin(t,a,side+1.,.63)
 part(name,'broad moss-covered grounded root foot',foot,20,22,foot_pad)
 for i in (-1,0,1):
  tube('separate grounded root toe',foot,(side*25+i*7,7,13),(side*25+i*8,3,27-abs(i)*3),(5.7,2.7),(4,2.7),i+side,(0,0,0),10,14,'bark',False)

scene['source']='Authorized Northstar 2603 Bunjant fronts/backs; original native two arm, tip, crest, foot and head joints with four-ink bark/moss pigment.'
(out/'bunjant.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'bunjant.blend'),compress=True)
print('bunjant parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts),flush=True)
# Studio-only original native eye/brow proxy to inspect head placement.
def proxy(name,p,r,color):
 x,y,z=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=12,location=(x,y,z));ob=bpy.context.object;ob.name='STUDIO ONLY '+name;ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);ob.data.materials.append(m);return ob
for s in (-1,1):
 proxy('native animated eye',(s*9,74,20),(5.1,5,3),(.025,.025,.02));proxy('native pupil glint',(s*9-1,75.5,22.6),(1.5,1.5,1.2),(.95,.95,.92))
 proxy('native stern brow',(s*10,81,17),(8,3,5),(.15,.13,.07)).rotation_euler.y=-s*.38
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.009));ground=bpy.context.object;m=bpy.data.materials.new('Neutral studio ground');m.diffuse_color=(.23,.26,.26,1);ground.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.25
for loc,power,size,col in [((-4,-4,5),450,4,(1,.94,.85)),((4,-2,4),260,3,(.82,.90,1)),((1,4,5),330,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=1.85;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=900;scene.render.resolution_y=960;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(1.9,-4.6,2.1)),('rear',(-1.9,4.6,2.1))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.55))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('bunjant-'+v+'.png'));bpy.ops.render.render(write_still=True)
