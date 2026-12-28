"""Original Minnesota branch-marten evolution, authorized Northstar 2603 fronts/backs.
Blender 4.5 CPU: blender -b --threads 4 --python tools/build-northstar-crook.py -- target/crook-family
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'crookit':((25/31,16/31,8/31),(10/31,7/31,9/31)), 'crookveil':((13/31,10/31,16/31),(6/31,8/31,11/31))}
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
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.70;return mat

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
for species,adult in [('crookit',False),('crookveil',True)]:
 coll=bpy.data.collections.new(species+' / original native anatomy');scene.collection.children.link(coll);objects[species]=coll
 gap=37 if adult else 24;neck=38 if adult else 49;r=17 if adult else 20
 # The low long branch-marten is built as one continuous, curved torso.
 # The older creature is longer, lower and sharply tucked at the waist.
 def body(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.57
  shoulder=math.exp(-((t-.74)/.22)**2);haunch=math.exp(-((t-.25)/.18)**2)
  width=rad*(r-2+5*shoulder+3*haunch-(3.0 if adult else 1.0)*math.exp(-((t-.50)/.15)**2))
  yy=41+(11 if adult else 14)*math.sin(PI*t)+rad*(r+4+3*shoulder)*v
  xx=width*soft(u,.82 if adult else .98);zz=-gap-18+(2*gap+37)*t
  # Chestnut juvenile markings are broad dark chevrons across shoulder and
  # rump, while mature purple dorsal stripe sweeps down navy flanks.
  if adult:
   stripe=clamp((.28-abs(v-.46-.25*math.cos(2.5*PI*t)))*8)*clamp((.50+abs(u))*2)
   ridge=clamp((v-.64)*5);light=max(stripe*.83,ridge*.90)
   white=clamp((t-.83)*7)*clamp((-v-.55)*5)*.18
   c=pigment(white,light*(1-white),.96*(1-light)*(1-white))
  else:
   # Juvenile original has dark patches over its raised back and
   # shoulders, rather than an unmarked orange dome. The irregular
   # angular edges continue onto the visible side, not a flat decal.
   edge=.025*math.sin(12*a+15*t)
   mark=max(clamp((.14-abs(t-.29+.11*u+edge))*20),clamp((.11-abs(t-.68-.12*u-edge))*20))*clamp((v+.30)*3)
   belly=clamp((-v-.54)*5)*clamp((t-.65)*6)*.70
   c=pigment(belly,.96*(1-mark)*(1-belly),.79*mark*(1-belly))
  return(xx,yy,zz),c
 part(species,'continuous arched marten torso','body',38,38,body)
 # Two true integrated angled dorsal tufts, pointed and pronounced on the
 # mature stage. Cub has softer short peaks visible on its orange spine.
 for k,(z0,h,lean) in enumerate([(gap*.40,29 if adult else 24,-8),(-gap*.26,20 if adult else 17,-6)]):
  def crest(t,a):
   u,v=math.cos(a),math.sin(a);rad=(min(1.,t*6,(1-t)*1.6)**.77 if adult else wave(t)**.69)
   xx=rad*(13 if adult else 10)*soft(u,.52 if adult else .73);yy=60+h*t+rad*2.6*u
   zz=z0+lean*t+rad*(13-3*t)*soft(v,.61)
   rim=clamp((abs(u)-.66)*3.2);top=clamp((t-.18)*3)
   if not adult:
    cap=clamp((t-.22)*3.8)
    return(xx,yy,zz),pigment(.025*(1-cap),.91*(1-cap),.77*cap)
   return(xx,yy,zz),pigment(.025*top,.90*top*(.62+.38*rim),.94*(1-top)+.32*top*(1-rim))
  part(species,'swept dorsal branch-fur crest','body',23,26,crest)
 # Bifurcated original brush. Native root is [0,41,-gap+8], same angular
 # timing and same joint. Root and two lobes are true independent closed
 # sculpted forms, continuously overlapping under the fork.
 def stem(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.45;w=(11-3*t)*rad
  xc=12*t;yc=36+43*t-9*math.sin(PI*t);zc=-gap+9-38*t+5*math.sin(PI*t)
  x=xc+w*u;y=yc-5*v*rad*(1-t);z=zc+v*w*.82
  line=clamp((abs(u)-.60)*3)*clamp((t-.18)*4)
  return(x,y,z),pigment(.02*line,.92*line+.12*(1-line),.88*(1-line))
 part(species,'continuous curved fork-tail root','brush',28,30,stem)
 for s in (-1,1):
  def branch(t,a):
   u,v=math.cos(a),math.sin(a);rad=(min(1.,t*5,(1-t)*1.65)**.72 if adult else wave(t)**.36)
   xc=12+s*(23 if adult else 17)*t;yc=72+(35 if adult else 27)*t;zc=-gap-28-5*t
   # Adult tips are genuine angled branch points, juvenile rounded twin
   # lobes. The broad dark inner surface is bordered in the source light ink.
   w=(8.2 if adult else 10.6)*rad*(.80+.20*t)
   x=xc+w*soft(u,.73 if adult else .92);y=yc+w*.28*u*s;z=zc+rad*(6.7 if adult else 8.7)*soft(v,.72)
   border=clamp((abs(u)-.48)*3.3)
   tip=clamp((t-.70)*3)*(1. if not adult else .65)
   light=max(border,tip)
   if not adult:
    # Preserve authored neutral tips and the genuine branch root.
    if x>12:x=12+(x-12)*21.35157/22.19645
    if y>72:y=72+(y-72)*27.25959/27.40763
    if z<-52:z=-52+(z+52)*9.68332/11.56168
    # Original fork's dark end patches wrap the actual lobes.
    dark=clamp((t-.49)*5)*(.82+.18*abs(v))
    return(x,y,z),pigment(.02*(1-dark),.96*(1-dark),.80*dark)
   return(x,y,z),pigment(.03*light,.95*light,.96*(1-light))
  part(species,'separate sculpted fork-tail lobe','brush',30,30,branch)
 # Broad cheek and actual distinct low angular face. The native gaze/eye
 # holders and articulated jaws will render above this head as before.
 def skull(t,a):
  u,v=math.cos(a),math.sin(a);rad=(min(1.,t*5,(1-t)*1.8)**.62 if adult else wave(t)**.63)
  xx=rad*(20.5 if adult else 22)*soft(u,.72 if adult else .95)*(1-.17*t)
  yy=neck+3-(11 if adult else 8)*t+rad*(17 if adult else 19)*soft(v,.83 if adult else 1.)
  zz=gap-5+41*t
  if adult:
   mask=clamp((.55-v)*4)*clamp((t-.29)*3.4);rim=clamp((v-.23)*4)*clamp((t-.10)*4)
   white=clamp((-v-.54)*6)*clamp((t-.56)*4)*.72
   c=pigment(white,.88*rim*(1-mask)*(1-white),.93*(1-rim)*(1-white)*(1-.60*mask))
  else:
   mask=clamp((abs(u)-.62)*4)*clamp((t-.43)*5)*clamp((.65-v)*5)
   white=clamp((-v-.30)*4)*clamp((t-.40)*4)
   c=pigment(white,.96*(1-mask)*(1-white),.90*mask*(1-white))
  return(xx,yy,zz),c
 part(species,'angular marten skull' if adult else 'round bright marten skull','head',34,36,skull)
 def muzzle(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.58
  xx=rad*(12.5 if adult else 14)*soft(u,.86);yy=neck-6-1.5*t+rad*7.7*v;zz=gap+18+18*t
  white=clamp((-v-.15)*2.5)*.70 if adult else clamp((t+.34)*1.8)
  return(xx,yy,zz),pigment(.88*white,.12*(1-white),.91*(1-white))
 part(species,'sculpted pale cheek and muzzle','head',24,28,muzzle)
 for s,foot,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  def ear(t,a):
   u,v=math.cos(a),math.sin(a);rad=(min(1.,t*5,(1-t)*1.65)**.78 if adult else wave(t)**.37)
   xx=s*(15+5*t)+rad*(6.9 if adult else 7.4)*soft(u,.78)
   yy=neck+8+(22 if adult else 16)*t+rad*v*3
   zz=gap+7-6*t+rad*5.2*v
   hollow=clamp((v-.13)*4)*clamp((.90-t)*6)
   c=pigment(.035*(1-hollow),.91*(1-hollow),.93*hollow) if not adult else pigment(.01,.74*(1-hollow)*clamp(t*3),.95*hollow+.72*(1-hollow)*(1-clamp(t*3)))
   return(xx,yy,zz),c
  part(species,'swept sharp ear' if adult else 'rounded attentive ear','head',22,26,ear)
  for joint,z0,isfront in [(foot,gap,True),(hind,-gap,False)]:
   def leg(t,a):
    u,v=math.cos(a),math.sin(a);rad=wave(t)**.48
    xx=s*(10+5*t)+rad*(9-3*t)*u;yy=45-35*t
    zz=z0-4*t+(3 if isfront else -7)*math.sin(PI*t)+rad*(9-2*t)*v
    edge=clamp((v-.40)*3)*clamp((.69-t)*3)
    return(xx,yy,zz),pigment(.025*edge,.83*edge if not adult else .38*edge,.94*(1-edge))
   part(species,'continuous foreleg' if isfront else 'flexed hind hock',joint,23,24,leg)
   def paw(t,a):
    u,v=math.cos(a),math.sin(a);rad=wave(t)**.54
    return(s*15+rad*10*soft(u,.78),7+rad*7*v,z0-8+23*t),pigment(.03*clamp(v),.12*clamp(v),.93-.12*clamp(v))
   part(species,'grounded marten paw',joint,20,22,paw)
   for d in (-1,0,1):
    def toe(t,a):
     u,v=math.cos(a),math.sin(a);rad=wave(t)**.46
     return(s*15+d*5.5+rad*3.3*u,3.8+rad*3.6*v,z0+11+10*t-2*abs(d)),pigment(.025*clamp(v),.16*clamp(v),.92-.25*clamp(t))
    part(species,'small rooted toe',joint,10,12,toe)

scene['source']='Authorized Northstar 2603 Crookit/Crookveil fronts/backs, original native marten joint owners and four-ink pigment weights.'
(out/'crook-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
for i,species in enumerate(('crookit','crookveil')):
 offset=(-1.12,1.12)[i]
 for ob in objects[species].objects:ob.location.x=offset;ob['studio_offset_x']=offset
bpy.ops.wm.save_as_mainfile(filepath=str(out/'crook-family.blend'),compress=True)
for n in ('crookit','crookveil'):
 a=[p for p in parts if p['species']==n];print(n,'parts',len(a),'vertices',sum(len(p['positions'])for p in a),'triangles',sum(len(p['indices'])//3 for p in a),flush=True)
if "--mesh-only" in sys.argv:raise SystemExit(0)
# Studio-only original native moving eye/nose approximation, not exported.
for i,(species,adult) in enumerate([('crookit',False),('crookveil',True)]):
 offset=(-1.12,1.12)[i];gap=37 if adult else 24;neck=38 if adult else 49
 def proxy(name,p,r,color):
  x,y,z=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=12,location=(x+offset,y,z));ob=bpy.context.object;ob.name='STUDIO ONLY '+name;ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);ob.data.materials.append(m)
 for s in (-1,1):
  proxy('native white eye',(s*10,neck+1,gap+29),(6,4,3),(1,.96,.90));proxy('native pupil',(s*9,neck+1,gap+32),(3.2,3.2,2.1),(.025,.025,.035))
 proxy('native nose',(0,neck-3,gap+36),(5,3.5,3.5),(.025,.023,.03))
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));ground=bpy.context.object;m=bpy.data.materials.new('Neutral studio ground');m.diffuse_color=(.23,.26,.26,1);ground.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.28
for loc,power,size,col in [((-4,-4,5),450,4,(1,.94,.85)),((4,-2,4),260,3,(.82,.90,1)),((1,4,5),330,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=4.6;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1200;scene.render.resolution_y=720;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for name,loc in [('front',(3.0,-5.4,2.8)),('rear',(-3.0,5.4,2.8))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.50))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('crook-family-'+name+'.png'));bpy.ops.render.render(write_still=True)
