"""Original native Castorock / Castoroar fossil beaver family.
Reference: authorized Northstar 2603 front/back sprites and native 4-ink GBC palettes.
blender -b --threads 4 --python tools/build-northstar-beavers.py -- target/beaver-family
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'castorock':((.741935,.645161,.483871),(.387097,.322581,.258065)), 'castoroar':((.645161,.741935,.774194),(.322581,.387097,.483871))}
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
for species,adult in [('castorock',False),('castoroar',True)]:
 coll=bpy.data.collections.new(species+' / original native anatomy');scene.collection.children.link(coll);objects[species]=coll
 gap=31 if adult else 21;r=37 if adult else 29
 # Dense low torso, high shoulder and lower rounded rump. Broad rock plates
 # grow from this one smoothly sculpted body, not free-floating boulders.
 def torso(t,a):
  x,z=math.cos(a),math.sin(a);rad=wave(t)**.63;shoulder=math.exp(-((t-.68)/.23)**2)
  yy=40+5*shoulder+rad*(27+5*shoulder)*z;xx=rad*(r+2+2*shoulder)*x;zz=-gap-21+(gap*2+45)*t
  pale=clamp((z-.10)*2.7)*.36;crease=.16*(.5+.5*math.cos(18*t+3*x))**6*clamp(-z+.8)
  return(xx,yy,zz),pigment(.05*pale,.62*pale,.94-.45*pale-.1*crease)
 part(species,'continuous low fossil-beaver torso','body',28,30,torso)
 def skull(t,a):
  x,v=math.cos(a),math.sin(a);rad=wave(t)**.60
  xx=rad*(25 if adult else 23)*soft(x,.67 if adult else .94)*(1-.18*t)+1.1*rad*math.sin(PI*t);yy=58-5*t+rad*(21.5 if adult else 22)*soft(v,.76 if adult else 1.);zz=gap-9+48*t
  cheek=clamp((-v+.52)*2.1)*clamp((.91-t)*4);brow=clamp((v-.32)*4)*clamp((t-.27)*4);stone=.19*(.5+.5*math.cos(5*a+8*t))**6
  if adult:
   # Real fossil face: shallow broken planes around the solid cheek,
   # not a soft grey beaver doll. Keep original skull envelope and
   # active eye anchors; dark flanks frame the central mineral brow.
   facet=(.5+.5*math.cos(7*a+10*t))**4
   xx*=1-.085*facet*wave(t)
   yy-=1.5*facet*wave(t)*clamp(v+.06)
   slate=clamp((abs(x)-.34)*2.8)*clamp((.90-t)*4)*clamp((v+.35)*3)
   seam=(.5+.5*math.cos(8*a+14*t))**9*wave(t)
   return(xx,yy,zz),pigment(.48*brow*(1-slate)*(1-seam),.85*cheek*(1-.65*slate)+.75*brow*(1-slate),.92*slate+.68*seam+.23*(1-cheek))
  return(xx,yy,zz),pigment(.10*brow,.80*cheek+.86*brow*(1-cheek),.83*(1-cheek)*(1-brow)+stone)
 part(species,'rounded stone skull with sloping forehead','head',28,28,skull)
 def muzzle(t,a):
  x,v=math.cos(a),math.sin(a);rad=wave(t)**.58
  xx=rad*(18.5 if adult else 17)*soft(x,.76);yy=51-3*t+rad*9.4*v;zz=gap+25+21*t;white=clamp((t-.67)*5)*clamp((v+.45)*3)
  return(xx,yy,zz),pigment(.27*white,.42*white,.92*(1-white))
 part(species,'broad blunt chisel muzzle','head',20,24,muzzle)
 for side,foot,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  def ear(t,a):
   x,v=math.cos(a),math.sin(a);rad=wave(t)**.52;hollow=clamp((v-.12)*5)*clamp((.9-t)*5)
   return(side*(16+3*t)+rad*7*x,65+15*t+rad*6*v,gap+5+rad*5.6*v),pigment(.10*(1-hollow),.86*(1-hollow),.93*hollow)
  part(species,'small high round fossil ear','head',16,20,ear)
  def tusk(t,a):
   x,v=math.cos(a),math.sin(a);rad=(min(1,t*16,(1-t)*24))**.42
   # Wide planar rounded-rectangle incisor, a slightly angled flat chisel
   # end matching the paired native white fangs (adult extends farther).
   width=(7.0 if adult else 6.15)*(1+.16*t);xx=side*(7.4+2.5*t)+rad*width*soft(x,.38)
   yy=51-(41 if adult else 34)*t+rad*1.05*v;zz=gap+37+12*math.sin(PI*t*.64)+rad*(4.9-1.2*t)*soft(v,.53)
   rim=clamp((t-.75)*5)*clamp((-v+.35)*2.5);groove=clamp((1-abs(x))*2)*.11
   if adult:
    # The original teeth are long broad fossil incisors, not tusks
    # made of blank white plastic. Preserve both native chisel tips
    # and outer source length; add a planar lateral mineral shadow.
    xx=side*(7.4+2.5*t)+(xx-side*(7.4+2.5*t))*(1-.12*clamp((t-.38)*3))
    edge=clamp((abs(x)-.43)*2.8)*clamp((t-.15)*4)
    # Weathered chisel planes: side/front faces receive separate mineral
    # deposits. A shallow diagonal chip is cut into the flank, away from
    # tooth-root contact and the actual distal tip / native head envelope.
    band=clamp(1-4.5*abs(t-.56+.14*x))*clamp((t-.22)*5)*clamp((.88-t)*7)
    notch=band*clamp((abs(x)-.53)*3)*wave(t)
    xx-=side*.95*notch
    yy+=1.15*notch
    stain=clamp((abs(x)-.25)*2.25)*clamp((t-.10)*4)
    weather=clamp(.74*stain+.86*band+.45*rim)
    return(xx,yy,zz),pigment(.96*(1-weather),.99*weather*(1-.45*band),.86*weather*band+.35*weather*rim)
   return(xx,yy,zz),pigment(.97-.43*rim-.08*groove,.31*rim+.07*groove,.08*rim)
  part(species,'separate ivory chisel incisor','head',24,22,tusk)
  for joint,z0,isfront in [(foot,gap,True),(hind,-gap,False)]:
   def limb(t,a):
    x,v=math.cos(a),math.sin(a);rad=wave(t)**.50
    xx=side*(r-5+3*t)+rad*(14-4*t)*soft(x,.80);yy=49-39*t;zz=z0+(3 if isfront else -6)*math.sin(PI*t)+rad*(13-3*t)*v
    if adult:
     # Angular mineral shoulder and ankle plane. Shift the upper root
     # into the barrel and carry lower shank into the actual fixed palm.
     xx-=side*2.8*wave(t)*clamp((.66-t)*3.1)
     xx=side*(r-5+3*t)+(xx-side*(r-5+3*t))*(1-.12*clamp((t-.35)*3))
     yy-=4.0*wave(t)*clamp((t-.57)*5)
     if not isfront:zz+=4.0*wave(t)*clamp((t-.32)*3.4)
    face=clamp((v-.04)*1.7)*clamp((.75-t)*2.0)
    if adult:
     # Weight-bearing rock limbs have distinct fractured axial planes,
     # light outer shale faces, and dark joints rather than rubber blobs.
     facet=abs(math.sin(3*a+.35))**2
     xx=side*(r-5+3*t)+(xx-side*(r-5+3*t))*(1-.21*facet*rad)
     zz=z0+(zz-z0)*(1-.13*facet*rad)
     if not isfront:xx-=side*2.4*rad*clamp((.52-t)*4)
     face=clamp((side*x+.34)*2.4)*clamp((t-.10)*4)*clamp((.97-t)*5)
     fracture=clamp(1-5*abs(math.sin(2.5*PI*t+.81*v+.43*side)))*face
     light=face*(1-fracture)
     return(xx,yy,zz),pigment(.50*light,.80*light+.21*(1-face),.91*(1-light))
    return(xx,yy,zz),pigment(.08*face,.76*face,.94*(1-face))
   part(species,'weight-bearing forelimb' if isfront else 'rounded rear haunch',joint,20,20,limb)
   def paw(t,a):
    x,v=math.cos(a),math.sin(a);rad=wave(t)**.58
    if adult:
     # Broad angular stone palms still have exactly the same cardinal
     # width and sole point. Flatten the top and cut mineral facets.
     xx=side*(r-1)+rad*13*soft(x,.52)
     yy=7+rad*7*soft(v,.49)
     fracture=clamp(1-3.7*abs(math.sin(3.2*PI*t+1.8*x)))
     light=clamp((v+.16)*2.4)*(1-.88*fracture)
     return(xx,yy,z0-8+29*t),pigment(.44*light,.80*light,.92*(1-light))
    return(side*(r-1)+rad*13*x,7+rad*7*v,z0-8+29*t),pigment(.05*clamp(v),.24*clamp(v),.94-.23*clamp(v))
   part(species,'low broad grounded palm',joint,18,20,paw)
   for digit in (-1,0,1):
    def toe(t,a):
     x,v=math.cos(a),math.sin(a);rad=wave(t)**.48
     if adult:
      # Clearly separate three dark stone toes with pale mineral
      # knuckles and angled narrow terminal claws.
      width=4.6*rad*(1-.32*clamp((t-.45)*2.0))
      cap=clamp((v+.15)*2.2)*clamp((.84-t)*5)
      claw=clamp((t-.50)*2.4)*clamp((v+.22)*2.0)
      return(side*(r-1)+digit*7+width*soft(x,.46),5.3+rad*4.1*soft(v,.64),z0+15+11*t-abs(digit)*2),pigment(.73*cap,.42*cap+.72*claw,.94*(1-cap)*(1-.65*claw))
     return(side*(r-1)+digit*7+rad*4.6*x,5.3+rad*4.1*v,z0+15+11*t-abs(digit)*2),pigment(.04*clamp(v),.75*clamp(v)*clamp(1.5-1.4*t),.90-.52*clamp(v)-.58*clamp((t-.68)*4))
    part(species,'separate webbed fossil digit',joint,10,12,toe)
  # Continuous arched overlapping basalt courses. Curved plates follow the
  # back/flank, broad fractured face and a narrow ivory mineral edge match
  # the original rear sprite. Each plate attaches beneath the shoulder skin.
  for k,z0 in enumerate((22,3,-17)):
   def shield(t,a):
    x,v=math.cos(a),math.sin(a);rad=wave(t)**.48;hump=math.sin(PI*t*.92)
    w=(15.6 if adult else 12.9)*(1-.18*t);th=(8.5 if adult else 7.0)*(1-.22*t)
    cx=side*(2+(r+7)*t);cy=64+(26 if adult else 18)*hump-40*t;cz=z0-12*t
    # Fitted curving normal follows the flank; the diagonal band has
    # uneven chipped edges without detached crystalline spikes.
    ns=side*(.2+.8*t);ny=1-.71*t;f=1+(.15 if adult else .09)*math.cos(7*a+3*t+k)*rad
    xx=cx+ns*th*rad*v*f;yy=cy+ny*th*rad*soft(v,.52 if adult else .76)*f;zz=cz+w*rad*soft(x,.36 if adult else .57)*f
    top=clamp((v+.22)*3.4);edge=clamp((abs(x)-.80)*5)*top
    fissure=.34*(.5+.5*math.cos(20*t+9*x+k))**12*top
    if adult:
     # Broad visibly fractured mineral shield rather than stacked
     # pale round bands: chamfered planes and chipped longitudinal
     # edges follow the actual torso instead of free ornaments.
     bevel=abs(math.sin(4*a+1.9*t+k*.42))**.75
     zz=cz+(zz-cz)*(1-.29*bevel*rad)
     yy-=3.4*bevel*rad*clamp(v+.25)
     xx-=side*(1.8+1.8*(k==2))*rad*clamp((t-.15)*2.5)
     # Strong pale fractured armor facets across each actual plate,
     # not low-contrast grooves restricted to its outer seam. Cut
     # transverse fault in the exposed face, keep the rooted end intact.
     fault=clamp(1-3.1*abs(math.sin(3.6*PI*t+2.1*x+.8*k)))
     fault*=clamp((t-.12)*4)*top*rad
     xx-=side*3.2*fault
     yy-=3.5*fault
     grain=clamp(1-3.2*abs(math.sin(4.3*PI*t+2.0*x+k)))
     mineral=clamp((v+.02)*2.7)*(1-.84*grain)
     dark=clamp(1-top+.98*grain*top+.22*bevel*top)
     return(xx,yy,zz),pigment(.70*mineral*(1-dark),.84*top*(1-.35*mineral)*(1-dark),.96*dark)
    return(xx,yy,zz),pigment((.90 if adult else .53)*edge+.16*top*(1-edge),.86*top*(1-edge)-fissure,.94*(1-top)+.77*fissure)
   part(species,'overlapping fractured dorsal shield','body',26,26,shield)
 # Centerline weathered stone ridges, pronounced points on the older stage.
 for k,z0 in enumerate((22,0,-21)):
  def ridge(t,a):
   x,v=math.cos(a),math.sin(a);rad=(min(1.,t*5,(1-t)*6))**(.29 if adult else .54);irreg=1+.08*math.cos(6*a+k)
   xx=rad*(9.8 if adult else 8.6)*soft(x,.42 if adult else .66)*irreg;yy=62+(32 if adult else 20)*t+rad*3.4*v+rad*2.3*x;zz=z0-7*t+rad*9.4*soft(v,.70)*irreg
   cap=clamp((t-.68)*5);seam=clamp((abs(x)-.82)*6)
   if adult:
    # Rear crown blocks step down into the true fossil spine, with
    # broad slate cracks and irregular chamfered side edges.
    if k==2:yy-=6.2*t+2.7*wave(t)
    xx*=1-.16*wave(t)*abs(math.sin(3*a+k))
    zz=z0-7*t+(zz-(z0-7*t))*(1-.15*wave(t)*abs(math.cos(3*a+k)))
    vein=clamp(1-4.2*abs(math.sin(5*PI*t+1.7*x+k)))*clamp((t-.2)*3)
    fracture=clamp(1-4.2*abs(math.sin(3.8*PI*t+2.4*x+k)))
    pale=clamp((t-.16)*2.3)*clamp((v+.55)*2.2)*(1-.88*fracture)
    return(xx,yy,zz),pigment(.67*pale,.77*pale+.48*cap*(1-fracture),.96*max(fracture,(1-pale)*(1-clamp(v+.55))))
   return(xx,yy,zz),pigment(.72*cap*seam,.85*cap*(1-seam)+.58*(1-cap)*clamp(v+.45),.82*(1-cap)*(1-clamp(v+.45)))
  part(species,'weathered dorsal ridge block','body',16,20,ridge)
 def stem(t,a):
  x,v=math.cos(a),math.sin(a);rad=wave(t)**.47
  return(19*t+rad*12*x,34-9*t+rad*9*v,-gap-32*t),pigment(.04*clamp(v),.32*clamp(v),.93-.30*clamp(v))
 part(species,'continuous tail root','brush',18,22,stem)
 def paddle(t,a):
  x,v=math.cos(a),math.sin(a);rad=wave(t)**.54;w=rad*(15+(18 if adult else 13)*t)
  # Diamond grooves across the flattened broad top surface. Both sides
  # retain readable scale courses; narrow side seam stays naturally dark.
  d1=abs(math.sin(PI*((5.8 if adult else 4.6)*t+2.0*x)));d2=abs(math.sin(PI*((5.8 if adult else 4.6)*t-2.0*x)));groove=clamp((min(d1,d2)-.09)*4.6);flat=clamp((abs(v)-.18)*2.7)
  xx=12+25*t+w*x;yy=23+10*t*t+rad*v*(5.6+1.3*groove*flat);zz=-gap-12-54*t+w*x*.36
  return(xx,yy,zz),pigment(.11*groove*flat,.88*groove*flat,.96*(1-groove*flat))
 part(species,'flattened diamond-scaled fossil paddle','brush',40,40,paddle)

scene['source']='Authorized Northstar 2603 Castorock and Castoroar front/back anatomy; four-ink native pigment weights, unchanged joint anchors and animation. No new gameplay assets.'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from castorock_fossil import apply_castorock_fossil
apply_castorock_fossil(parts)
# Same exact juvenile fossil surfaces in native export and editable preview.
for ob,p in zip(objects['castorock'].objects,[p for p in parts if p['species']=='castorock']):
 assert ob['native_part']==p['name'] and ob['native_joint']==p['joint']
 for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
  ob.data.vertices[i].co=xyz(v)
  ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
 ob.data.update()
(out/'beaver-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
# Editable source keeps both distinct collections and exact local mesh
# coordinates. Separate them for a readable studio viewport; transforms do not
# enter the evaluated native JSON emitted above.
for i,species in enumerate(('castorock','castoroar')):
 offset=(-1.12,1.12)[i]
 for ob in objects[species].objects:ob.location.x=offset;ob['studio_offset_x']=offset
bpy.ops.wm.save_as_mainfile(filepath=str(out/'beaver-family.blend'),compress=True)
print('native parts',len(parts),'vertices',sum(len(p['positions']) for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts),flush=True)
if '--mesh-only' in sys.argv: raise SystemExit(0)
# Studio-only representative native animated eye/nose proxies. Actual game
# retains the original eye-joint/gaze and jaw rendering; do not export these.
for i,(species,adult) in enumerate([('castorock',False),('castoroar',True)]):
 offset=(-1.12,1.12)[i];gap=31 if adult else 21
 def proxy(name,p,scale,color):
  xx,yy,zz=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=10,location=(xx+offset,yy,zz));ob=bpy.context.object;ob.name='STUDIO ONLY '+name;ob.scale=[scale[0]/100,scale[2]/100,scale[1]/100];m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);ob.data.materials.append(m)
 for side in (-1,1):
  proxy('native animated eyeball', (side*12,59,gap+34), (5.8,4.7,3.0),(1,.96,.85));proxy('native pupil',(side*11,59,gap+36),(2.9,3.2,2.1),(.025,.02,.015))
 proxy('native nose',(0,53,gap+44),(7,4,4),(.04,.035,.03))
# Neutral plinth and same front/rear camera magnification; no palette overrides.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));ground=bpy.context.object;m=bpy.data.materials.new('Studio neutral ground');m.diffuse_color=(.24,.29,.29,1);ground.data.materials.append(m)
scene.world.color=(.20,.20,.20)
scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.42
for loc,power,size,col in [((-4,-4,5),420,4,(1,.94,.85)),((4,-2,4),240,3,(.82,.90,1)),((1,4,5),310,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=4.4;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1200;scene.render.resolution_y=720;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for name,loc in [('front',(2.3,-5.4,3.2)),('rear',(-2.3,5.4,3.2))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.43))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('beaver-family-'+name+'.png'));bpy.ops.render.render(write_still=True)
