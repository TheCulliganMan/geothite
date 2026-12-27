"""Original Northstar 2603 Crowscare. Rebuild in Blender 4.5 CPU with -- target/crowscare."""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'crowscare':((25/31,19/31,10/31),(8/31,6/31,11/31))}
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
name='crowscare';coll=bpy.data.collections.new(name+' / original native anatomy');scene.collection.children.link(coll);objects[name]=coll
# Cloth is a dark irregular hem around a slim straw core. Wrinkles are
# actual continuous molded ridges, only outer folds catch purple pigment.
def cloth(t,a):
 u,v=math.cos(a),math.sin(a);rad=wave(t)**.37;fold=math.cos(8*a+1.6*math.sin(4*t));w=(13+4*(1-t))*rad*(1+.23*fold)
 return(w*soft(u,.78),24+45*t+5*rad*fold*(1-t),w*.72*soft(v,.78)),pigment(0,.06*clamp((t-.7)*5),.62+.30*max(0,fold))
part(name,'tattered folded scarecrow coat','body',32,34,cloth)
def oval(label,joint,c,r,paint,rows=22,sides=26):
 def sample(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.50
  return(c[0]+r[0]*rad*soft(u,.76),c[1]-r[1]*math.cos(PI*t),c[2]+r[2]*rad*soft(v,.77)),paint(t,a)
 part(name,label,joint,rows,sides,sample)
def tube(label,joint,start,end,w,d,bend,paint,rows=18,sides=18,pointed=False):
 A,B,C=map(Vector,(start,end,bend));ref=Vector((0,0,1))
 if abs((B-A).normalized().dot(ref))>.88:ref=Vector((0,1,0))
 def sample(t,a):
  P=A.lerp(B,t)+C*wave(t);axis=(B-A+C*(PI*math.cos(PI*t))).normalized();U=axis.cross(ref).normalized();V=axis.cross(U).normalized();rad=wave(t)**.37*(1-.85*t if pointed else 1);P+=U*(math.cos(a)*w*rad)+V*(math.sin(a)*d*rad)
  return tuple(P),paint(t,a)
 part(name,label,joint,rows,sides,sample)
def straw(t,a):
 groove=(.5+.5*math.cos(11*a+2*t))**7;return pigment(.04*max(0,math.sin(a)),.92-.24*groove,.06+.10*groove)
def dark(t,a):return pigment(0,0,.55+.28*(.5+.5*math.cos(7*a+2*t)))
def feather(t,a):return pigment(0,0,.08+.32*max(0,math.sin(a))*(.4+.6*wave(t)))
def head(t,a):
 u,v=math.cos(a),math.sin(a);rad=wave(t)**.42;groove=(.5+.5*math.cos(12*a+.85*math.sin(6*t)))**4
 y=50+44*t;xx=19*rad*soft(u,.56)*(1+.11*groove);zz=1+18*rad*soft(v,.64)*(1+.08*groove)
 cheek=clamp((abs(xx)-13)/7)*clamp((74-y)/14);seam=clamp((.09-abs(t-.12))*11)
 return(xx,y,zz),pigment(.03*max(v,0),.94-.39*groove-.17*cheek-.25*seam,.06+.25*groove+.16*cheek+.2*seam)
part(name,'stitched stuffed straw face','head',32,30,head)
# Original pointed straw tufts on head; no pumpkin stem or hat silhouette.
for i in range(5):
 tube('split straw crown tuft','head',(-12+i*5,86,5),(-20+i*9,103+4*(i%3),8+i*.5),4.5,2.7,(-1,3,2),straw,12,14,True)
# Small irregular dark cross-stitches on the actual back seam; original
# straw mask is bound, not an unbroken smooth sphere.
for i in range(7):
 xx=-11+i*3.5;zz=-13.8+abs(xx)*.21
 tube('dark seam binding stitch','head',(xx-1.2,60,zz),(xx+1.2,57.3,zz+.5),1.4,1.1,(0,0,-1.4),dark,10,10)
# Additional narrow split straw strips at the top of its stitched head.
for i in range(5):
 xx=-11+i*5
 tube('fine split crown straw','head',(xx,86,9),(xx-3+i*1.5,97+3*(i%3),14),1.9,1.3,(0,2,2),straw,11,12,True)
# Sharp hooked dark straw face/beak retained below native moving eye region.
tube('hooked dark facial point','head',(0,69,16),(0,65,34),7,5,(0,1,1),dark,20,22,True)
# Frayed broad straw neck collar, native separate animated head.
for i in range(8):
 a=2*PI*i/8;u,v=math.cos(a),math.sin(a)
 tube('frayed straw shoulder collar','head',(u*9,61,v*7),(u*(26+i%3),56-i%2*3,v*21),5,3,(u*2,3,v*2),straw,12,12,True)
for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
 tube('bent slender coat sleeve',arm,(side*9,56,1),(side*30,37,10),4.4,4,(side*9,8,0),dark,20,18)
 # bound cuff follows existing elbow/palm; lower claw fingers independently modeled
 oval('bound straw wrist tassel',arm,(side*29,37,10),(5,6,5),straw,14,16)
 oval('straw knuckle palm',tip,(side*32,32,12),(6,6,6),straw,16,18)
 for i in (-1,0,1):
  tube('long hooked straw finger',tip,(side*(31+i*5),33,14),(side*(35+i*8),12+5*i*i,23),3.9,2.5,(side*5,-1,3),straw,14,14,True)
 tube('ragged long cloth leg',foot,(side*5,46,0),(side*16,5,4),4.5,4,(side*5,1,0),dark,20,18)
 oval('broad straw foot',foot,(side*16,5.5,9),(10,5.5,17),straw,18,20)
 for i in (-1,0,1):
  tube('straw ankle sprig',foot,(side*16+i*3,11,4),(side*16+i*4,16+i%2,12),2.6,2,(i,0,1),straw,10,12,True)
 # seams at hip and clipped pointed hem are attached to body
 for i in range(3):
  tube('frayed hanging coat hem','body',(side*(6+4*i),35,-4+i*3),(side*(8+4*i),15+i*5,-1+i*4),3.7,1.7,(side*2,0,2),dark,12,12,True)
# The original giant crow shadow is a distinctly corvid form in rear/profile:
# slim bent bill, mantle, head, folded/torn primary feathers and two wing layers.
oval('perched crow torso','crest',(13,97,-8),(11,8,15),feather,22,24)
oval('perched crow head','crest',(3,103,0),(7,6,8),feather,18,22)
tube('tapered corvid bill','crest',(-4,101,3),(-20,96,6),5,3,(-1,2,0),feather,14,16,True)
oval('corvid pale eye','crest',(-2,105,6),(1.5,1.5,1.5),lambda t,a:pigment(.97,0,0),12,14)
# The two asymmetric raised flight silhouettes follow the front and rear sprite.
for i in range(5):
 tube('swept separate crow primary','crest',(10+3*i,99,-7-i),(36+5*i,124-5*i,-19-2*i),6.1,2.1,(6,8,-2),feather,18,16,True)
for i in range(4):
 tube('draped separate crow secondary','crest',(11+4*i,99,-8),(22+5*i,80-5*i,-20-i*3),5,2,(5,0,-3),feather,16,14,True)
for i in range(3):
 tube('long folded crow tail feather','crest',(18,96,-17),(23+5*i,83-4*i,-38-2*i),4.4,1.7,(5,1,-3),feather,14,14,True)
scene['source']='Original authorized Northstar 2603 crowscare fronts and backs; native crow shadow crest, straw limbs and dynamic eyes.'
(out/'crowscare.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str(out/'crowscare.blend'),compress=True)
# Native eye proxies for studio only (saved editable neutral source before this).
def proxy(p,r,c):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=18,ring_count=10,location=xyz(p));ob=bpy.context.object;ob.name='STUDIO ONLY native eye proxy';ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new('eye');m.diffuse_color=(*c,1);ob.data.materials.append(m);return ob
for s in (-1,1):
 proxy((s*9,74,19),(4.3,3.1,2.3),(.02,.02,.025));proxy((s*9-1,75.1,21.2),(1.5,1.5,1),(.98,.98,.98));proxy((s*10,79,18),(6.5,1.8,2.8),(.02,.02,.025)).rotation_euler.y=-s*.314
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('neutral studio ground');m.diffuse_color=(.23,.26,.26,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.25
for loc,power,size,col in [((-4,-4,5),450,4,(1,.94,.85)),((4,-2,4),260,3,(.82,.90,1)),((1,4,5),330,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=1.75;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=900;scene.render.resolution_y=960;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(1.2,-4.6,1.7)),('rear',(-1.2,4.6,1.7))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.57))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('crowscare-'+v+'.png'));bpy.ops.render.render(write_still=True)
