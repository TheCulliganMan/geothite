"""Original Lake Superior agate line, authorized Northstar 2603 front/back references.
Blender 4.5 CPU: blender -b --threads 4 --python tools/build-northstar-agates.py -- target/agate-family
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'agatot':((29/31,16/31,7/31),(10/31,12/31,15/31)), 'bandrake':((24/31,8/31,10/31),(9/31,16/31,20/31)), 'fortigard':((28/31,11/31,6/31),(4/31,9/31,14/31))}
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
# The local field is shared along the complete 360-degree ovoid. Native
# pigment proportions are part of the curved geometry, not decal textures.
def ovoid(species,name,joint,c,r,rows=36,sides=40,seed=0,band=False,cap=False,pow=.70):
 def sample(t,a):
  ca,sa=math.cos(a),math.sin(a);latitude=PI*(t-.5);h=math.sin(latitude)
  # Physically bend the mesh parallels to the inclined agate seam. Each
  # entire vertex ring carries one layer, avoiding a jagged sampled stripe.
  theta=latitude+math.cos(latitude)*(.28*ca-.10*sa+.035*math.sin(3*a+seed)) if band else latitude
  v=math.sin(theta);rad=max(0,math.cos(theta))**pow
  facet=(.5+.5*math.cos(7*a+2*v+seed))**5
  x=rad*soft(ca,.85)*(1-.045*facet);z=rad*soft(sa,.89)*(1-.036*facet);y=v
  if band:
   # Broad uninterrupted slanted native quartz rim; introduce no unrelated veins.
   main=clamp((.17-abs(h+.30))*30)
   seam=0.0 # original broad uninterrupted quartz course
   if species=='bandrake':
    # Native stone guardian carries a visible V in its chest and one
    # continuous mineral vein under its rear slate plates. Use the real
    # 3D surface latitude (v), not a generic low belly stripe hidden by
    # the four feet; retain dark cap on the crown and underbody.
    if name=='polished agate face stone':
     vein=-.43+.60*abs(ca)**.82+.02*(1-sa)
     width=.16
    else:
     vein=.27-.46*max(0,sa)**1.2+.08*abs(ca)
     width=.155
    main=clamp((width+.025-abs(v-vein))*24)
    seam=clamp((width+.028-abs(v-vein))*34)*.25
   layer=main
   helmet=clamp((h-.39)*22) if cap else 0
   ridge=(.005+.010*main+.009*seam)
   c0=pigment((1-helmet)*layer,(1-helmet)*(1-layer)*.96,helmet*.96)
  else:
   # Rock has a darker weathered side and light fractured upper tips.
   caplight=clamp((y-.35)*2.2);crease=.11*facet
   c0=pigment(.10*caplight,.12*caplight,.95-.15*caplight-.05*crease)
   ridge=.007
  if species=='agatot' and cap:
   # The original crown is a dark irregular mineral crust with bright
   # chips, rather than a glossy helmet. Subtle actual fracture planes
   # live only in the cap; the polished broad quartz course stays intact.
   capmask=clamp((h-.43)*7)*rad
   planes=(.5+.5*math.cos(5*a+2.6*v+.3))**1.1
   fracture=(.5+.5*math.cos(5*a+2.6*v+.3))**10
   chip=max(0,1-((math.sin(a+.45)*1.7)**2+((v-.78)*6.0)**2))
   chip=max(chip*.60,max(0,1-((math.sin(a-1.65)*2.5)**2+((v-.63)*9)**2))*.28)
   # Fractures cannot change the locomotion/neck envelope: x/z are
   # unchanged at their outer midsection, y and tip remain unchanged.
   inset=.10*capmask*(.32+.68*fracture)
   x*=1-inset;z*=1-inset
   geode=helmet*clamp((h-.40)*18)*(.028+.065*planes+.83*clamp((chip-.16)*3.8))*(1-.22*fracture)
   c0=pigment(c0[0]+geode,c0[1],max(0,c0[2]-geode))
  return(c[0]+r[0]*x*(1+ridge),c[1]+r[1]*y,c[2]+r[2]*z*(1+ridge)),c0
 part(species,name,joint,rows,sides,sample)

def pebble(species,name,joint,c,r,seed=0,rows=18,sides=22,rough=.12):
 def sample(t,a):
  v=math.sin(PI*(t-.5));rad=math.cos(PI*(t-.5))**.66;u=math.cos(a);z=math.sin(a)
  # Rounded polygonal stone rather than a sphere: uneven facets and
  # organic clipped crown, without adding rock needles not in the sprite.
  facet=(1-rough*(.5+.5*math.cos(5*a+seed+3*v))**4)*(1+.025*math.cos(9*a-seed)*rad)
  xx=rad*soft(u,.51)*facet;zz=rad*soft(z,.58)*facet;yy=soft(v,.47)+.07*rad*u
  top=clamp((v-.32+.12*u)*3);seam=clamp((abs(z)-.78)*4)*top*.35
  if species=='agatot' and name=='little dark stone fist':
   # Irregular rounded slate chips, wider at the knuckles and tapered
   # into the body, rather than a square plastic hand. Keep the extreme
   # reach and the old contact points; carve solely within the surface.
   chip=rad*(.5+.5*math.cos(4*a+3*v+seed))**3
   xx*=1-.16*chip*max(0,1-(abs(xx)/.94)**10)
   zz*=1-.15*chip*max(0,1-(abs(zz)/.94)**10)
   seam+=.32*chip*clamp((v+.1)*1.85)
  return(c[0]+r[0]*xx,max(0.,c[1]+r[1]*yy),c[2]+r[2]*zz),pigment(.16*top+seam,0.,.96-.20*top-seam)
 part(species,name,joint,rows,sides,sample)

def limb(species,name,joint,side,top,bottom,width,depth,striped=False,rows=22,sides=24):
 def sample(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.50
  x=top[0]*(1-t)+bottom[0]*t+rad*width*soft(u,.65)*(1-.22*t)
  y=top[1]*(1-t)+bottom[1]*t+rad*2.4*v;z=top[2]*(1-t)+bottom[2]*t+rad*depth*soft(v,.70)
  if striped:
   h=t+.10*side*u+.045*v
   white=clamp((.115-abs(h-.52))*35)
   pigment0=pigment(white,.97*(1-white),.03*(1-white))
  else:
   tip=clamp((t-.55)*5);pigment0=pigment(.04*clamp(v),.95*(1-tip),.95*tip)
  return (x,y,z),pigment0
 part(species,name,joint,rows,sides,sample)

for species in ('agatot','bandrake','fortigard'):
 coll=bpy.data.collections.new(species+' / original native anatomy');scene.collection.children.link(coll);objects[species]=coll
 if species!='fortigard':
  long=species=='bandrake';z=33 if long else 0
  # Agatot is genuinely one small polished orange stone with a dark cap.
  # Bandrake adds a long low quadrupedal body, broad chest and rounded
  # dorsal nodules; it does not reuse Agatot with an enlarged scalar.
  ovoid(species,'polished agate face stone','head',(0,45,z),(34 if long else 32,30,29),40,48,2 if long else .25,True,True,.76)
  if long:
   ovoid(species,'long low agate drake torso','body',(0,39,-10),(34,30,42),40,48,2.3,True,False,.62)
   for k,(x,y,d,r) in enumerate([(0,65,3,(13,13,13)),(0,61,-18,(15,13,13)),(0,54,-36,(12,13,12)),(-24,50,-3,(10,13,14)),(24,50,-3,(10,13,14)),(-24,44,-24,(9,11,12)),(24,44,-24,(9,11,12))]):
    pebble(species,'rounded dorsal slate nodule','body',(x,y,d),r,k*.5,20,24,.10)
   for s in (-1,1):
    pebble(species,'small head slate nodule','head',(s*16,64,z+19),(5,5,4),s,14,18,.09)
  for side,arm,foot,hind in [(-1,'left','foot_left','hind_left'),(1,'right','foot_right','hind_right')]:
   if long:
    for j,d in [(foot,22),(hind,-25)]:
     limb(species,'drake forelimb' if j==foot else 'drake hock',j,side,(side*20,40,d),(side*23,11,d),12,11,False,20,22)
     pebble(species,'squared grounded slate paw',j,(side*23,9,d+3),(14,9,15),side,18,24,.07)
    pebble(species,'shoulder slate flange',arm,(side*25,55,-8),(11,13,18),side,18,24,.10)
   else:
    limb(species,'short pebble ankle',foot,side,(side*12,34,z),(side*18,8,z),8,9,False,18,20)
    pebble(species,'rounded dark grounded foot',foot,(side*18,10,z),(14,10,15),side,18,22,.08)
    pebble(species,'little dark stone fist',arm,(side*33,34,2),(10,13,12),side,20,24,.09)
  continue
 # The original F006 shield is a solid pointed polygonal agate cut,
 # broader at its upper shoulders, not a round painted oval. A convex
 # cross-section with softly beveled corners preserves the exact silhouette.
 shield_outline=[(38,10),(34,27),(17,37),(0,39),(-17,37),(-34,27),(-38,10),(-30,-13),(-16,-28),(0,-39),(16,-28),(30,-13)]
 def shield_radius(a):
  u,v=math.cos(a),math.sin(a);hits=[]
  for p,q in zip(shield_outline,shield_outline[1:]+shield_outline[:1]):
   dx,dy=q[0]-p[0],q[1]-p[1];den=u*dy-v*dx
   if abs(den)<1e-7:continue
   r=(p[0]*dy-p[1]*dx)/den;f=(p[0]*v-p[1]*u)/den
   if r>=0 and -.00001<=f<=1.00001:hits.append(r)
  return min(hits) if hits else 35.
 # Six broad fused slate crystal faces in the exact rear source cut.
 # They are actual shallow faceting of the existing solid slab, not added
 # disconnected stones or generic noisy texture.
 rear_crust=[(-.28,.26),(.11,.31),(.33,.05),(-.27,-.09),(-.03,-.35),(.23,-.24)]
 # Fortigard is a distinct upright mineral guardian. It keeps both
 # authentic cut faces, pointed lower shield outline, large navy fists
 # and a helmet-like head with its original animated visor left intact.
 pebble(species,'compact central mineral body','body',(0,42,0),(31,33,22),.3,24,32,.05)
 for side in (-1,1):
  front=side==1
  def cut(t,a):
   u,v=math.cos(a),math.sin(a)
   # Back pole inside torso, full rounded triangular rim, then a shallow
   # polished exposed cut face narrowing inward to the dark crystal core.
   radius=(t/.16)**.57 if t<.16 else (1-t)/.84
   radius=max(0,radius);line=radius*(1+.030*math.cos(5*a+3*radius)+.024*math.sin(3*a-1.4*radius))
   r=shield_radius(a)
   # Slight rounding preserves the source smooth bevel without losing
   # the broad shoulders and distinctly pointed foot of the shield.
   x=line*(.91*r*u+.09*35*soft(u,.86)*(1+.29*v))
   y=47+line*(.91*r*v+.09*39*soft(v,.86))
   # Off-centre nested mineral rings follow the actual shield perimeter.
   q=radius+.031*math.sin(5*a+2.7*radius)*radius*(1-radius)
   if front:
    q+=.050*u*(1-radius)-.028*v*(1-radius)
    core=clamp((.32-q)*45)
    white=max(clamp((.060-abs(q-.40))*44),clamp((.085-abs(q-.71))*43))
   else:
    core=clamp((.58-q)*44)
    white=clamp((.064-abs(q-.66))*45)
   white*=1-core
   mineral=.09*clamp((.33-q)*4)*clamp((.5+.5*math.cos(7*a+4*q))-.64)*core
   glint=clamp((.965-radius)*44)*clamp((radius-.88)*35)*(.5+.5*math.cos(a-.9))**7
   color=pigment(white+.20*mineral+.25*glint,(1-core)*(1-white)*.97,.97*core*(1-mineral))
   step=1.10*white*(.4+.6*radius)+.14*math.cos(9*a)*core*radius
   if not front:
    # Broad actual geological fracture boundaries. Each slate face is
    # convex at its centre, low along its fused seam, and naturally
    # brighter up-left. The outer single quartz ring remains untouched.
    p=(u*radius,v*radius)
    distances=sorted(((p[0]-cx)**2+(p[1]-cy)**2,k,cx,cy) for k,(cx,cy) in enumerate(rear_crust))
    dist,k,cx,cy=distances[0];gap=distances[1][0]-dist
    seam=clamp((.035-gap)*29)*core
    plane=clamp(1-math.sqrt(dist)*3.3)*core
    facet=core*(.66+1.16*plane)*(1-seam)-.88*seam
    step+=facet
    highlight=core*clamp((.18-math.sqrt((p[0]-cx+.07)**2+(p[1]-cy-.09)**2))*8)*(.10+.15*plane)*(1-seam)
    color=pigment(color[0]+highlight,color[1],max(0,color[2]*(1-.40*seam)-highlight))
   z=side*(14+29*t+2*(1-radius)+step)
   return (x*side,y,z),color
  part(species,'cut front agate fortification shield' if front else 'cut rear agate deep core shield','body',52,64,cut)
 # Actual helmet and face plate, native visor remains as animated overlay.
 pebble(species,'dark angular helmet','head',(0,82,2),(19,16,17),.5,24,28,.10)
 def forehead(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.52
  return(rad*17*soft(u,.50),88+rad*9*soft(v,.58),13+10*t),pigment(.035,.96,.015)
 part(species,'orange mineral forehead plate','head',20,28,forehead)
 def crest(t,a):
  u,v=math.cos(a),math.sin(a);rad=wave(t)**.45
  return(rad*11*soft(u,.45),95+10*t,rad*14*soft(v,.55)),pigment(.52*clamp((t-.68)*5),.93*(1-clamp((t-.68)*5)),.025)
 part(species,'polished orange helmet crest','crest',18,22,crest)
 for side,arm,tip,foot in [(-1,'left','tip_left','foot_left'),(1,'right','tip_right','foot_right')]:
  pebble(species,'towering slate shoulder crystal','head',(side*24,82 if side>0 else 79,1),(10,18 if side>0 else 15,14),side,22,26,.14)
  pebble(species,'rear shield side mineral chip','body',(side*24,42,-21),(6,9,5),side,16,18,.13)
  limb(species,'continuous striped orange mineral arm',arm,side,(side*33,73,1),(side*41,32,5),14,15,True,28,30)
  pebble(species,'large dark slate fist',tip,(side*43,28,9),(12,13,13),side,20,24,.08)
  for d in (-1,0,1):
   pebble(species,'recessed dark knuckle',tip,(side*(43+d*6),24,20),(3.1,4.5,3.0),d,12,16,.06)
  pebble(species,'broad flat dark guardian foot',foot,(side*20,10,6),(15,10,18),side,20,24,.08)

scene['source']='Authorized Northstar 2603 Agatot/Bandrake/Fortigard front/back; native four-ink proportions, unchanged rig articulation.'
(out/'agate-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
for i,species in enumerate(('agatot','bandrake','fortigard')):
 offset=(-1.65,0.,1.65)[i]
 for ob in objects[species].objects:ob.location.x=offset;ob['studio_offset_x']=offset
bpy.ops.wm.save_as_mainfile(filepath=str(out/'agate-family.blend'),compress=True)
for n in ('agatot','bandrake','fortigard'):
 a=[p for p in parts if p['species']==n];print(n,'parts',len(a),'vertices',sum(len(p['positions'])for p in a),'triangles',sum(len(p['indices'])//3 for p in a),flush=True)
if '--mesh-only' in sys.argv: raise SystemExit(0)
# Studio proxies only: retain actual native runtime expressive eyes/mouth.
for i,species in enumerate(('agatot','bandrake','fortigard')):
 z=33 if species=='bandrake' else 0;offset=(-1.65,0.,1.65)[i]
 def proxy(name,p,r,color):
  x,y,z=xyz(p);bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=12,location=(x+offset,y,z));ob=bpy.context.object;ob.name='STUDIO ONLY '+name;ob.scale=[r[0]/100,r[2]/100,r[1]/100];m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);ob.data.materials.append(m)
 if species=='fortigard':
  proxy('native visor',(0,88,20),(17,8,5),(.025,.025,.035))
  for s in (-1,1):
   proxy('native enamel eye',(s*8,88,26),(5.4,4,2),(1,1,1));proxy('native pupil',(s*7,88,28),(2.7,3.6,1.5),(.02,.02,.03))
 else:
  for s in (-1,1):
   proxy('native white lid',(s*12,51,z+26),(8,8,4),(1,1,1));proxy('native animated pupil',(s*11,51,z+29),(4,5,3),(.02,.02,.025))
  for x in range(-9,10,3):proxy('native smile',(x,41+(3.4*(x/10)**2 if species=='agatot' else -1.6*x/10),z+30-1.8*(x/10)**2),(2.5,1.4,1.5),(.025,.025,.03))
# Neutral studio, not in the editable anatomy source or game assets.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.006));ground=bpy.context.object;m=bpy.data.materials.new('Neutral studio ground');m.diffuse_color=(.20,.24,.24,1);ground.data.materials.append(m)
scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.42
for loc,power,size,col in [((-4,-4,5),420,4,(1,.94,.85)),((4,-2,4),240,3,(.82,.90,1)),((1,4,5),310,3,(.95,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=5.3;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1400;scene.render.resolution_y=720;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for name,loc in [('front',(1.5,-6,2.8)),('rear',(-1.5,6,2.8))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.46))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('agate-family-'+name+'.png'));bpy.ops.render.render(write_still=True)
