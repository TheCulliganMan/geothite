"""Original native Minnesota haunted knit family. Authorized 2603 front/back references.
Blender 4.5 CPU: blender -b --threads 4 --python tools/build-northstar-mittens.py -- target/mittens-family
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'mitwist':((29/31,27/31,19/31),(10/31,15/31,19/31)), 'mispair':((28/31,25/31,18/31),(12/31,19/31,24/31)), 'shawlter':((30/31,24/31,12/31),(8/31,19/31,23/31))}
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
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.87;return mat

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
def knit_relief(t,a,columns=8,rows=7):
 # Genuine small V-shaped knitted loops in the surface, staggered in
 # alternating rows. The joined loop's raised sides have a tiny wool rim.
 u=(a/(2*PI)*columns)%1.;v=(t*rows)%1.
 loop=math.exp(-((u-.16-.30*v)/.110)**2)+math.exp(-((u-.84+.30*v)/.110)**2)
 line=clamp(loop)*math.sin(PI*v)**.55
 return line

def thread_color(blue,edge=0.,loop=0.):
 # The shadow is the implicit native ink; all hue comes from the blue or
 # gold roles of the installed palette, never a generated RGB trim.
 darken=.24*(1-loop)+.18*edge
 return pigment(.02*loop, (1-darken)*(not blue), (1-darken)*blue)

def mitten(species,x,y,side,single,arm,tip):
 blue=side<0 and not single;thumb_side=1 if single else side
 # Original tall palm, squared soft cuff shoulder, rounded closed top.
 # The natural knitted loop relief continues over the entire back and palm.
 def palm(t,a):
  f,u=math.cos(a),math.sin(a);rad=max(0,1-(2*t-1)**6)**.50;cuff=.92+.08*clamp((t-.16)*8)
  dx=20*rad*soft(u,.82)*cuff;dz=13.3*rad*soft(f,.83);k=knit_relief(t,a)
  seam=abs(u)**16*.55;relief=rad*(.78*k+.45*seam)
  xx=x+dx+side*4*t**3+relief*u;yy=y+58*t-23;zz=dz+6*t**4-3.3*math.sin(PI*t)+relief*f
  if species=='shawlter':
   # The approved blue mate is taller, narrower and softly crooked,
   # the yellow mate actually squat. Taper wool side-relief without
   # moving the live eye or thumb roots.
   yy+=(5 if blue else -6)*clamp((t-.50)*2)**1.5
   xx+=(-2.3 if blue else 1.7)*rad*u*clamp((t-.22)*2)
   zz-=.24*dz*abs(u)**1.5
   xx-=relief*u*.36;zz-=relief*f*.36
  # Actual gold mitten only has broad diagonal blue course near its bottom.
  # Tilt the broad course with a gentle sloping structure: source does not
  # have stripes on the blue mate. A perimeter seam is darker wool.
  stripe=clamp((.075-abs(t-.24+.045*u))*35) if not blue else 0
  color=thread_color(blue,seam,k);band=thread_color(not blue,seam,k)
  return(xx,yy,zz),tuple((1-stripe)*color[i]+stripe*band[i] for i in range(4))
 part(species,'mitten',arm,50,56,palm)
 def cuff(t,a):
  f,u=math.cos(a),math.sin(a);rad=clamp(6*wave(t))**.48
  # Gold cuff of the blue mitten is softer and relatively smooth, while
  # the blue cuff of the gold mate has the original strong knitted rib.
  rib=math.cos(12*a);depth=(1.10 if not blue else .31)*rib*rad
  xx=x+18.6*rad*soft(u,.44)+depth*u;yy=y-34+17*t+(.66 if not blue else .18)*rib*rad*(1-t)**3
  zz=12.7*rad*soft(f,.54)+depth*f
  seam=clamp((abs(t-.5)-.39)*10);shade=(.85 if not blue else .18)*(1-rib)/2+.13*seam
  col=thread_color(not blue,shade,.50+.50*rib)
  return(xx,yy,zz),col
 part(species,'knit cuff',arm,24,48,cuff)
 def thumb(t,a):
  f,u=math.cos(a),math.sin(a);rad=wave(t)**.49;k=knit_relief(t,a,8,6)
  gusset=clamp(1-8*abs(t-.30+.13*f))
  xx=x+thumb_side*(12+19*t+3.6*rad)+(9.9+.4*k)*rad*u
  yy=y-8+31*t+rad*1.4*f
  zz=2+(9.2+.5*k)*rad*f+6*t*t
  return(xx,yy,zz),thread_color(blue,.40*gusset+.30*abs(u)**12,k)
 part(species,'thumb',tip,29,36,thumb)

def outline(u):
 v=abs(u);return (46+25*v**1.6-3*u, 7+64*v**1.35-3*u)
def cloth_center(u,v):
 # Low soft folds sweep from the hanging point out toward both stitch ends.
 # The shawl now billows behind both mittens and curves back to their
 # sides. Unlike the old near-flat plate, the large curved cloth panel
 # has a readable oblique silhouette and the white fold is visible
 # from both front and rear battle views.
 return -22+6*(1-u*u)+35*abs(u)**2+3.8*math.cos(2.15*PI*u+1.15*v)*(1-abs(u))+2*math.sin(PI*v)+4*u*(1-v*v)
def cloth_front(x,y):
 u=x/68;top,bottom=outline(u);v=max(-1,min(1,(2*y-top-bottom)/(top-bottom)))
 a=soft(v,1/.52);f=math.sqrt(max(0,1-a*a))
 return cloth_center(u,v)+3.0*soft(f,.65)*max(0,1-u*u)**.40

for species in ('mitwist','mispair','shawlter'):
 coll=bpy.data.collections.new(species+' / original native textiles');scene.collection.children.link(coll);objects[species]=coll
 single=species=='mitwist';shawl=species=='shawlter'
 for s,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
  if single and s>0:continue
  x=0 if single else s*(33 if shawl else 26);y=72-7*s if shawl else 48-s*6
  mitten(species,x,y,s,single,'head' if single else arm,'head' if single else tip)
 if not shawl:continue
 def cloth(t,a):
  u=2*t-1;f,v=math.sin(a),math.cos(a);span=max(0,1-u*u)**.4;top,bottom=outline(u)
  vv=soft(v,.52);x=68*u;y=(top+bottom)/2+(top-bottom)/2*vv
  # Closed thin front/back fabric shell with genuine drape depth. Softer
  # raised diagonal weave follows the same cloth on both sides.
  fold=cloth_center(u,vv);weave=knit_relief(t,a,14,16)*span
  z=fold+3*soft(f,.65)*span+.32*weave*f
  # White cloth, a blue woven diamond seen on both sides, and actual gold
  # tips on the two outer hems. No facial disk or third pair of eyes.
  diamond=clamp((1-abs((u+.235)/.25)-abs((vv+.06)/.70))*4.0)
  edge=clamp((abs(u)-.71)*9)*clamp((.17-vv)*4)
  hem=clamp((abs(vv)-.90)*10)*clamp((abs(u)-.60)*4)*.32
  # One physical diagonal sewn rear lap (reference rear portrait).
  # Restrained pigment only at the actual seam, not a fake third face.
  lap=clamp((.065-abs(vv+.14+.95*u))*15)*clamp((abs(u)-.14)*4) if f<0 else 0
  white=(1-diamond)*(1-edge)*(1-.11*(1-weave)-hem-.43*lap)
  return(x,y,z-.85*lap),pigment(white,edge*(1-diamond),diamond)
 part(species,'shawl','body',68,64,cloth)
 def fold_stitch(t,a):
  f,u=math.sin(a),math.cos(a);rad=wave(t)**.50;x=12+11*(2*t-1);y=27-5*math.sin(PI*t)
  z=cloth_front(x,y)+.65+rad*f*1.05
  return(x,y+rad*u*1.5,z),pigment(.04*rad*clamp(f),0,0)
 part(species,'smiling fold','body',30,20,fold_stitch)
 for x,y in [(-18,22),(0,12),(18,22)]:
  def tassel(t,a):
   f,u=math.cos(a),math.sin(a);rad=wave(t)**.42;rib=.50+.5*math.cos(7*a+2*t)
   xx=x+rad*(3.8+.46*rib)*soft(u,.61);yy=y+7-15*t;zz=cloth_center(x/68,-1)+rad*(2.7+.38*rib)*f+.8*t
   return(xx,yy,zz),thread_color(False,.19*(1-rib),rib)
  part(species,'gold hanging knit tab','body',25,20,tassel)

scene['source']='Authorized Northstar 2603 Mitwist/Mispair/Shawlter front/back anatomy; closed dimensional textile relief and native four-ink weights. Native eye hinges retained.'
(out/'mittens-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
for i,species in enumerate(('mitwist','mispair','shawlter')):
 offset=(-1.55,0.,1.55)[i]
 for ob in objects[species].objects:ob.location.x=offset;ob['studio_offset_x']=offset
bpy.ops.wm.save_as_mainfile(filepath=str(out/'mittens-family.blend'),compress=True)
for n in ('mitwist','mispair','shawlter'):
 a=[p for p in parts if p['species']==n];print(n,'parts',len(a),'vertices',sum(len(p['positions'])for p in a),'triangles',sum(len(p['indices'])//3 for p in a),flush=True)
# Studio-only preview of original native eye pivots and animated pupils.
for i,species in enumerate(('mitwist','mispair','shawlter')):
 single=species=='mitwist';shawl=species=='shawlter';offset=(-1.55,0.,1.55)[i]
 def proxy(name,p,r,color):
  x,y,z=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=14,location=(x+offset,y,z));ob=bpy.context.object;ob.name='STUDIO ONLY '+name;ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);ob.data.materials.append(m)
 for s in (-1,1):
  if single and s>0:continue
  x=0 if single else s*(33 if shawl else 26);y=72-7*s if shawl else 48-s*6
  proxy('native white eye lid',(x,y+8,13),(8,11,6),(1,1,1));proxy('native animated pupil',(x-2*s,y+7,17),(4,7,3),(.025,.025,.035))
# Hovering species intentionally stand above neutral studio floor for the proof.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.10));ground=bpy.context.object;m=bpy.data.materials.new('Neutral studio ground');m.diffuse_color=(.22,.25,.25,1);ground.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.42
for loc,power,size,col in [((-4,-4,5),420,4,(1,.94,.85)),((4,-2,4),240,3,(.82,.90,1)),((1,4,5),310,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=5.2;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1400;scene.render.resolution_y=720;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for name,loc in [('front',(1.1,-6,2.2)),('rear',(-1.1,6,2.2))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.48))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('mittens-family-'+name+'.png'));bpy.ops.render.render(write_still=True)
# Detailed textile close-up of the final stage with original eye proxies.
cam.data.ortho_scale=1.65;scene.render.resolution_x=920;scene.render.resolution_y=820
for name,loc in [('front',(2.6,-3.8,1.4)),('rear',(2.6,3.8,1.4)),('oblique',(5.3,-2.1,1.4))]:
 cam.location=loc;cam.rotation_euler=(Vector((1.55,0,.50))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('shawlter-'+name+'-detail.png'));bpy.ops.render.render(write_still=True)
