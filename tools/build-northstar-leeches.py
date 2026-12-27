"""Original Northstar leech line. Rebuild with Blender 4.5 CPU, -- target/leech-family."""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'leechimp':((16/31,24/31,22/31),(8/31,10/31,16/31)), 'leechurge':((18/31,18/31,25/31),(7/31,5/31,12/31))}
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
# Smooth, continuous annelid body follows a bent axis, with annular grooves
# molded into its skin rather than independent alternating toy spheres.
for species in ('leechimp','leechurge'):
 adult=species=='leechurge';rings=6 if adult else 3;y=23+rings*8;z=-9+rings*8
 coll=bpy.data.collections.new(species+' / original native anatomy');scene.collection.children.link(coll);objects[species]=coll
 def trunk(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.36
  k=t*(rings+1.3);groove=(.5+.5*math.cos(2*PI*k))**8;band=clamp((.29-abs((k+.13)%1-.5))*12)
  w=(24+4*adult*math.sin(PI*t))*rad*(1-(.12 if adult else .06)*groove)
  # bent axis from rear anchor to lifted face; local cross-section transverse
  return (w*u,16+(y-8)*t+.71*w*v,-25+(z+20)*t-.71*w*v),pigment(.04*max(v,0),band*(.83 if adult else .98),(.97-band*.85)*(1-.20*groove))
 part(species,'continuous annulated bent mantle','body',56,36,trunk)
 def face(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.52
  top=15+4*adult; xx=27*rad*soft(u,.82);yy=y-20+(42+adult*5)*t;zz=z+22*rad*v
  # Broad side-eye recess with light edge in original native palette.
  edge=clamp((abs(xx)-13)/9)*clamp((yy-y+4)/12)*max(v,0)
  return(xx,yy,zz),pigment(.02*max(v,0),.88*edge,.93-.85*edge)
 part(species,'sculpted curved leech head','head',32,36,face)
 def cup(name,joint,center,radii,depths,adult_fold,front):
  # A closed concave cup: projected lip and physical internal funnel;
  # profile traverses back pole, outer rim and inward to recessed floor.
  rows=28
  def sample(t,a):
   k=t*(len(radii)-1);i=min(int(k),len(radii)-2);f=k-i
   radius=(1-f)*radii[i]+f*radii[i+1];d=(1-f)*depths[i]+f*depths[i+1]
   crest=math.cos(8*a);r=radius*(1+adult_fold*crest*wave(t)**2);d+=front*adult_fold*13*crest*wave(t)**2
   lip=clamp((.19-abs(t-.5))*16);inside=clamp((t-.64)*7)
   return(center[0]+r*math.cos(a),center[1]+r*math.sin(a)*(.28 if name=='low hind sucker' else 1),center[2]+front*d),pigment(.045*lip,lip*(1-inside)*.97,(1-lip)*(1-inside)*.93)
  part(species,name,joint,rows,40,sample)
 cup('corrugated concave feeding funnel','jaw',(0,y-3,z),[0,17,21,22,20,17,15,13,10,0],[9,12,18,25,30,32,31,29,27,26],.10 if adult else .035,1)
 cup('trailing concave anchoring sucker','body',(0,25,-10),[0,15,21,18,14,11,9,0],[9,10,21,29,32,30,26,24],.05,-1)
 def tube(name,joint,start,end,w,d,bend,light=False,rows=20,sides=20):
  A=Vector(start);B=Vector(end);C=Vector(bend)
  def sample(t,a):
   P=A.lerp(B,t)+C*wave(t);axis=(B-A+C*(PI*math.cos(PI*t))).normalized();U=axis.cross(Vector((0,0,1))).normalized();V=axis.cross(U).normalized();rad=wave(t)**.4*(1-.72*t if name=='radial recurved sucker tooth' else 1);P+=U*(math.cos(a)*w*rad)+V*(math.sin(a)*d*rad)
   return tuple(P),pigment(0,.85 if light else .13,.08 if light else .84)
  part(species,name,joint,rows,sides,sample)
 # Broad fingers are small inward-facing suction disks, not mittens.
 for s,arm,foot,hind in [(-1,'left','foot_left','hind_left'),(1,'right','foot_right','hind_right')]:
  hand=23 if adult else 48
  tube('flexible muscular arm',arm,(s*14,37,-4),(s*39,hand,15),10 if adult else 6,7,(s*6,-6,3))
  cup('cupped hand adhesive pad',arm,(s*39,hand,15),[0,7,11,12,10,8,5,0],[0,1,2,5,8,7,5,4],.03,1)
  tube('planted foreleg',foot,(s*9,26,-7),(s*19,5,9),10,8,(s*3,0,1))
  def pad(t,a):
   u,v=math.cos(a),math.sin(a);rad=wave(t)**.5
   return(s*21+rad*16*u,5+rad*5*v,-4+30*t),pigment(.03,.85,.11)
  part(species,'low flared front traction foot',foot,18,20,pad)
  if adult:
   tube('supporting hind leg',hind,(s*13,26,-13),(s*29,4,-29),12,8,(s*4,0,2))
   cup('low hind sucker',hind,(s*30,5,-26),[0,10,17,15,12,9,0],[0,1,2,5,7,5,3],.03,-1)
 # Inner tapered tooth hooks, native adult pale/student dark, remain with jaw.
 for j in range(8):
  a=j*PI/4;u,v=math.cos(a),math.sin(a)
  tube('radial recurved sucker tooth','jaw',(u*15,y-3+v*15,z+28),(u*5,y-3+v*5,z+33),2.6,2.0,(u*1.6,v*1.6,1.2),adult,10,12)
scene['source']='Authorized original Northstar 2603 native Leechimp/Leechurge front/back.'
(out/'leech-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
for species,x in [('leechimp',-.75),('leechurge',.75)]:
 for ob in objects[species].objects:ob.location.x=x
bpy.ops.wm.save_as_mainfile(filepath=str(out/'leech-family.blend'),compress=True)
for species,x,rings in [('leechimp',-.75,3),('leechurge',.75,6)]:
 y,z=23+rings*8,-9+rings*8
 for s in (-1,1):
  for offset,r,c in [(0,(8,9,7),(1,1,1)),(5.8,(4.5,6,2.5),(.015,.015,.015)),(7.5,(1.6,1.8,1),(.98,.98,.98))]:
   xx,yy,zz=xyz((s*20,y+8,z+14+offset));bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=12,location=(xx+x,yy,zz));ob=bpy.context.object;ob.name='STUDIO ONLY native gaze proxy';ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new('gaze');m.diffuse_color=(*c,1);ob.data.materials.append(m)
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('neutral studio ground');m.diffuse_color=(.23,.26,.26,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.25
for loc,power,size,col in [((-4,-4,5),450,4,(1,.94,.85)),((4,-2,4),260,3,(.82,.90,1)),((1,4,5),330,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=2.95;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=20;scene.cycles.use_denoising=True;scene.render.resolution_x=1280;scene.render.resolution_y=800;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(1.1,-5,2.1)),('rear',(-1.1,5,2.1))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.53))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('leech-family-'+v+'.png'));bpy.ops.render.render(write_still=True)
