"""Original Northstar signature furnishings, independently sculpted in Blender.

blender -b --threads 4 --python tools/build-northstar-signature-interiors.py -- target/northstar-signatures [--skip-preview]
Runtime JSON is the repository's static furniture format; editable blend and
GLB are review/export products only. Original source placement is Rust-owned.
"""
import bpy, math, sys, json
from pathlib import Path
from mathutils import Vector
from collections import defaultdict
args=sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else ['target/northstar-signatures']
out=Path(args[0]).resolve();out.mkdir(parents=True,exist_ok=True)
runtime=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_furnishings';runtime.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for c in list(bpy.data.collections):
 if c.name!='Collection':bpy.data.collections.remove(c)
materials={};assets={};active=None
colors={
 'walnut':(.20,.075,.045),'polished_walnut':(.33,.14,.078),'edge_wood':(.47,.235,.10),'dark_wood':(.085,.035,.028),'burl':(.40,.20,.088),
 'antique_brass':(.69,.43,.13),'beveled_brass':(.89,.64,.27),'ivory':(.89,.84,.68),'ebony':(.045,.031,.044),
 'pipe_tin':(.62,.66,.66),'pipe_shade':(.40,.46,.48),'fluted_gold':(.55,.34,.115),'clock_face':(.93,.86,.65),
 'ink':(.085,.055,.05),'wine':(.27,.035,.055),'leather':(.13,.24,.25),'teal':(.13,.52,.48),'teal_lite':(.29,.68,.59),
 'chrome':(.60,.70,.72),'sofa_dark':(.052,.15,.17),'cloth_seam':(.39,.73,.64),'book_red':(.55,.11,.18),'book_blue':(.12,.28,.49),
 'book_green':(.24,.43,.21),'book_ochre':(.72,.42,.13),'paper':(.81,.75,.58),'ceramic':(.78,.78,.64)}
for n,col in colors.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True
 p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.31 if 'brass' in n or n in ('pipe_tin','chrome') else .50 if 'wood' in n or 'walnut' in n else .73
 p.inputs['Metallic'].default_value=.72 if n in ('antique_brass','beveled_brass','pipe_tin','pipe_shade','fluted_gold','chrome') else .0
 materials[n]=m

def begin(name):
 global active
 active=bpy.data.collections.new(name);bpy.context.scene.collection.children.link(active);assets[name]=active

def put(obj,name,mat):
 obj.name=name
 for c in list(obj.users_collection):c.objects.unlink(obj)
 active.objects.link(obj);obj.data.materials.append(materials[mat]);return obj

def bevel(obj,w=.02,segments=2):
 b=obj.modifiers.new('Artisan-rounded molding','BEVEL');b.width=w;b.segments=segments;b.limit_method='ANGLE';b.harden_normals=True
 bpy.context.view_layer.objects.active=obj;bpy.ops.object.modifier_apply(modifier=b.name)
 return obj

def cube(name,loc,dim,mat,w=.025,segments=2):
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=put(bpy.context.object,name,mat);o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if w:bevel(o,min(w,min(dim)*.3),segments)
 return o

def lathe(name,loc,profile,mat,segments=20):
 vs=[];fs=[]
 for r,z in profile:
  for j in range(segments):a=math.tau*j/segments;vs.append((loc[0]+r*math.cos(a),loc[1]+r*math.sin(a),loc[2]+z))
 for i in range(len(profile)-1):
  for j in range(segments):fs.append((i*segments+j,i*segments+(j+1)%segments,(i+1)*segments+(j+1)%segments,(i+1)*segments+j))
 me=bpy.data.meshes.new(name);me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new(name,me);active.objects.link(o);me.materials.append(materials[mat]);
 for f in me.polygons:f.use_smooth=True
 return o

def rod(name,a,b,r,mat,verts=12):
 a,b=Vector(a),Vector(b);d=b-a;bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=d.length,location=(a+b)/2);o=put(bpy.context.object,name,mat);o.rotation_euler=d.to_track_quat('Z','Y').to_euler();
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o

def ball(name,loc,scale,mat):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=8,radius=1,location=loc);o=put(bpy.context.object,name,mat);o.scale=scale;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 for f in o.data.polygons:f.use_smooth=True
 return o

def curve(name,points,r,mat):
 c=bpy.data.curves.new(name,'CURVE');c.dimensions='3D';c.resolution_u=2;c.bevel_depth=r;c.bevel_resolution=1
 s=c.splines.new('POLY');s.points.add(len(points)-1)
 for p,xyz in zip(s.points,points):p.co=(*xyz,1.)
 o=bpy.data.objects.new(name,c);active.objects.link(o);c.materials.append(materials[mat]);bpy.ops.object.select_all(action='DESELECT');bpy.context.view_layer.objects.active=o;o.select_set(True);bpy.ops.object.convert(target='MESH');o.select_set(False);return o

def arch(name,x,y,z,width,rise,r,mat):
 # Elliptical timber frame, pointed arch variant by joining two shallow curves.
 pts=[]
 for j in range(19):
  a=math.pi*j/18;pts.append((x+width*.5*math.cos(a),y,z+rise*math.sin(a)**.86))
 return curve(name,pts,r,mat)

def arched_case(name,x,y,low,top,width,rise,depth,mat):
 pts=[(x-width*.5,low),(x+width*.5,low)]
 for j in range(17):
  a=math.pi*j/16;pts.append((x+width*.5*math.cos(a),top-rise+rise*math.sin(a)**.88))
 n=len(pts);vs=[(xx,y+d,zz) for d in [-depth*.5,depth*.5] for xx,zz in pts]
 fs=[tuple(range(n-1,-1,-1)),tuple(range(n,2*n))]
 for j in range(n):fs.append((j,(j+1)%n,(j+1)%n+n,j+n))
 me=bpy.data.meshes.new(name);me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new(name,me);active.objects.link(o);me.materials.append(materials[mat]);bpy.ops.object.select_all(action='DESELECT');o.select_set(True);bpy.context.view_layer.objects.active=o;bevel(o,.025,3);return o

def panel(x,y,z,w,h,kind='burl'):
 cube('Recessed framed walnut panel',(x,y,z),(w,.10,h),'dark_wood',.015)
 cube('Raised burl inset',(x,y-.052,z),(w-.11,.09,h-.11),kind,.045,3)
 for xx in (x-w/2+.048,x+w/2-.048):cube('Carved stile',(xx,y-.105,z),(.047,.04,h-.065),'edge_wood',.009)
 for zz in (z-h/2+.048,z+h/2-.048):cube('Carved rail',(x,y-.105,zz),(w-.065,.04,.047),'edge_wood',.009)

def organ():
 begin('gothic_pipe_organ')
 # Proportions reference an original late-Victorian parlor instrument, not a
 # modern church stage. Triptych pipe towers, open console and bench.
 cube('Footed oak case plinth',(0,.02,.11),(4.95,1.28,.22),'dark_wood',.065,3)
 cube('Ovolo lower skirt',(0,.02,.25),(4.82,1.20,.16),'edge_wood',.035,3)
 cube('Common resonator back frame',(0,.43,.82),(4.65,.26,1.00),'walnut',.055,3)
 cube('Pipe chest',(0,.14,.77),(4.63,.78,.80),'polished_walnut',.035)
 for x in [-2.16,-.76,.76,2.16]:
  lathe('Turned tower pilaster',(x,-.30,.55),[(.13,0),(.17,.04),(.14,.12),(.10,.22),(.08,1.83),(.12,1.93),(.15,2.03),(.14,2.10)],'edge_wood',18)
  cube('Gilded pilaster panel',(x,-.390,1.66),(.055,.045,1.76),'antique_brass',.012)
 for center,width,top in [(-1.47,1.28,2.94),(0,1.40,3.43),(1.47,1.28,2.94)]:
  arched_case('Swept solid walnut resonator back',center,.31,.83,top+.055,width+.12,.55,.28,'walnut')
  arched_case('Deep arched pipe well',center,-.04,1.06,top-.04,width-.05,.47,.13,'dark_wood')
  for x in [center-width*.5,center+width*.5]:cube('Arch jamb',(x,-.36,2.04),(.115,.22,1.68),'polished_walnut',.018)
  arch('Swept Gothic arch molding',center,-.37,top-.50,width,.50,.074,'edge_wood')
  arch('Gilt inner tracery',center,-.454,top-.49,width-.14,.421,.028,'beveled_brass')
  for j in range(7):
   x=center+(j-3)*width*.12;h=top-.21-abs(j-3)*.135
   # Capped toe, resonator with independently coloured collar, and open lip.
   r=.065+(.025*(3-abs(j-3))/3);base=1.12
   lathe('Open resonator', (x,-.245,base),[(r*.55,0),(r*.68,.12),(r,.30),(r,h-base-.065),(r*1.09,h-base-.035),(r*1.09,h-base),(r*.77,h-base),(r*.77,h-base-.13)],'pipe_tin',16)
   cube('Cut resonator speaking mouth',(x,-.245-r-.004,base+.52),(r*1.05,.018,.095),'pipe_shade',.008)
   cube('Gilt resonator foot',(x,-.245,.98),(r*1.9,.20,.065),'antique_brass',.012)
  ball('Carved crown finial',(center,-.43,top+.08),(.11,.085,.15),'beveled_brass')
 for x in [-1.79,1.79]:
  cube('Keyboard end pedestal',(x,-.59,.57),(.80,.67,.97),'walnut',.035)
  panel(x,-.94,.60,.64,.74)
  for z in [.96,1.17,1.34]:
   for dx in [-.22,0,.22]:ball('Turned stop knob',(x+dx,-.90,z),(.051,.053,.051),'ivory')
 cube('Keyboard support ledge',(0,-.55,1.18),(2.80,.80,.14),'polished_walnut',.035)
 for row in [0,1]:
  yy=-.94+row*.27;zz=1.23+row*.15
  cube('Recessed ebony key bed',(0,yy,zz),(2.72,.43,.075),'ebony',.015)
  for j in range(25):
   x=-1.29+j*.106;cube('Individual ivory manual key',(x,yy,zz+.055),(.099,.36,.050),'ivory',.005,2)
   if j%7 not in (2,6) and j<24:cube('Individual ebony raised key',(x+.062,yy+.075,zz+.103),(.049,.17,.06),'ebony',.007,2)
 for x in [-1.18,-.90,-.62,-.34,-.06,.22,.50,.78,1.06]:cube('Radiating oak pedal',(x,-.58,.19),(.18,.70,.085),'polished_walnut',.012)
 cube('Pedalboard toe rail',(0,-.92,.15),(2.72,.11,.14),'dark_wood',.022)
 # Separate bench inside same original organ footprint.
 for x in [-1.05,1.05]:
  for y in [-1.56,-1.10]:lathe('Bench turned leg',(x,y,.02),[(.095,0),(.10,.05),(.075,.09),(.059,.60),(.09,.68),(.10,.70)],'polished_walnut',12)
 cube('Bench apron',(0,-1.34,.71),(2.45,.64,.15),'walnut',.025)
 cube('Tufted wine bench upholstery',(0,-1.34,.84),(2.52,.70,.17),'wine',.066,4)
 for x in [-.78,0,.78]:ball('Tufted upholstery button',(x,-1.34,.921),(.043,.043,.015),'antique_brass')

def clock():
 begin('gothic_longcase_clock')
 cube('Stepped clock plinth',(0,0,.085),(1.19,.65,.15),'dark_wood',.037);cube('Clock lower apron',(0,0,.22),(1.08,.59,.14),'edge_wood',.028)
 cube('Carved case back',(0,.23,1.14),(.95,.13,1.78),'walnut',.03)
 for x in [-.47,.47]:cube('Tapered long-case stile',(x,0,1.11),(.17,.53,1.80),'polished_walnut',.022)
 cube('Raised lower cabinet',(0,-.03,.45),(.92,.53,.52),'walnut',.025);panel(0,-.31,.45,.77,.40)
 # Open chamber and real brass pendulum, visible rather than painted face.
 cube('Pendulum chamber lining',(0,.15,1.07),(.76,.13,1.02),'dark_wood',.014)
 rod('Brass pendulum rod',(0,-.18,.91),(0,-.18,1.61),.023,'antique_brass')
 ball('Polished pendulum bob',(0,-.187,.93),(.16,.052,.16),'beveled_brass')
 for x in [-.385,.385]:cube('Pendulum aperture diamond bead',(x,-.295,1.11),(.045,.07,1.06),'edge_wood',.012)
 cube('Pendulum glazed bay lintel',(0,-.25,1.63),(.92,.18,.12),'polished_walnut',.020)
 arched_case('Shaped clock hood',0,.02,1.65,2.51,1.08,.29,.61,'walnut')
 # Dial as real horizontal cylinder rotated to face viewer; bezel and ticks.
 def dial(rad,depth,y,mat):
  bpy.ops.mesh.primitive_cylinder_add(vertices=48,radius=rad,depth=depth,location=(0,y,1.98));o=put(bpy.context.object,'Dial '+mat,mat);o.rotation_euler.x=math.pi/2;bevel(o,.009,2);return o
 dial(.43,.10,-.30,'antique_brass');dial(.375,.035,-.365,'clock_face')
 for j in range(12):
  a=math.tau*j/12;r=.31;x=r*math.sin(a);z=1.98+r*math.cos(a)
  rod('Hour marker',(x*.90,-.388,1.98+(z-1.98)*.90),(x,-.388,z),.012,'ink',6)
 rod('Clock minute hand',(0,-.397,1.98),(-.11,-.397,2.18),.012,'ink',8);rod('Clock hour hand',(0,-.407,1.98),(.13,-.407,2.02),.019,'ink',8)
 ball('Dial central brass pivot',(0,-.42,1.98),(.036,.013,.036),'beveled_brass')
 cube('Crown shoulder ledge',(0,0,2.22),(1.18,.68,.095),'edge_wood',.028)
 arch('Clock swept swan-neck crown',0,-.28,2.35,.96,.24,.055,'polished_walnut')
 ball('Turned crown finial',(0,-.06,2.63),(.085,.085,.11),'beveled_brass')

def chest():
 begin('carved_library_cabinet')
 for x in [-.60,.60]:
  for y in [-.29,.29]:lathe('Turned bun foot',(x,y,.015),[(.10,0),(.12,.035),(.115,.10),(.08,.155),(.07,.20)],'dark_wood',16)
 cube('Molded toe apron',(0,0,.24),(1.55,.78,.13),'edge_wood',.040)
 cube('Walnut case core',(0,0,.69),(1.45,.73,.80),'walnut',.035)
 for x in [-.68,.68]:cube('Sculpted vertical stile',(x,-.365,.69),(.10,.11,.76),'edge_wood',.023)
 for z in [.46,.76,1.00]:
  cube('Individually fitted drawer',(0,-.389,z),(1.22,.13,.22),'polished_walnut',.035,3)
  cube('Recessed drawer field',(0,-.465,z),(1.04,.026,.145),'burl',.015)
  for x in [-.37,.37]:
   ball('Antiqued escutcheon',(x,-.493,z),(.07,.016,.035),'antique_brass');curve('Suspended bail drawer pull',[(x-.051,-.503,z),(x-.031,-.535,z-.042),(x+.031,-.535,z-.042),(x+.051,-.503,z)],.012,'beveled_brass')
 cube('Coved edge tabletop',(0,0,1.14),(1.65,.91,.15),'edge_wood',.055,4)
 cube('Inset walnut top',(0,0,1.218),(1.50,.77,.04),'polished_walnut',.014)
 for x in [-.70,.70]:cube('Brass top inlay',(x,0,1.242),(.016,.70,.008),'antique_brass',.003)
 for y in [-.345,.345]:cube('Brass top inlay',(0,y,1.242),(1.42,.013,.008),'antique_brass',.003)
 # Book stack, small lamp: actual old sprite themes without baking source art.
 for j,(col,ang) in enumerate([('book_blue',.06),('book_ochre',-.09),('book_red',.03)]):
  o=cube('Bound volume',(-.30,.045,1.29+j*.08),(.45,.33,.071),col,.012);o.rotation_euler.z=ang
  cube('Fine paper leaves',(-.30,-.105,1.29+j*.08),(.41,.035,.042),'paper',.006)
 lathe('Reading lamp brass base',(.47,.06,1.25),[(.13,0),(.16,.03),(.11,.055),(.041,.09),(.035,.33),(.06,.35)],'antique_brass',20)
 lathe('Ivory lampshade',(.47,.06,1.58),[(.16,0),(.195,.035),(.107,.25),(.074,.255),(.069,.245)],'ceramic',24)

def sofa():
 begin('rounded_link_lounge_sofa')
 for x in [-1.44,1.44]:
  for y in [-.32,.39]:rod('Rounded chromed support',(x,y,.02),(x*.94,y*.89,.22),.055,'chrome')
 cube('Low upholstered body',(0,0,.32),(3.20,1.18,.35),'sofa_dark',.16,4)
 cube('Continuous contoured back',(0,.42,.81),(3.15,.36,.96),'teal',.17,5)
 for x in [-1.05,0,1.05]:
  cube('Individual lofted seat cushion',(x,-.12,.53),(.99,.76,.23),'teal_lite',.125,5)
  cube('Individual shaped lumbar cushion',(x,.28,.96),(.99,.25,.62),'teal_lite',.12,5)
  # Distinct inset seams arc around the actual visible cushion fronts.
  curve('Piped cushion seam',[(x-.42,-.43,.57),(x-.29,-.49,.60),(x+.29,-.49,.60),(x+.42,-.43,.57)],.013,'cloth_seam')
 for x in [-1.58,1.58]:
  cube('Rounded soft armrest',(x,-.025,.73),(.31,1.08,.46),'teal',.125,5)
  cube('Contrasting armrest edge cushion',(x,-.05,.973),(.28,.90,.075),'teal_lite',.033,3)

organ();clock();chest();sofa();bpy.context.view_layer.update()
# Existing repository static furniture mesh encoding, split by true material.
def export(name,col):
 groups={}
 for obj in col.objects:
  if obj.type!='MESH':continue
  me=obj.data;me.calc_loop_triangles();normal_matrix=obj.matrix_world.to_3x3().inverted().transposed()
  for tri in me.loop_triangles:
   if tri.area<1e-9:continue
   mat=me.materials[tri.material_index]
   d=groups.setdefault(mat.name,{'positions':[],'normals':[],'indices':[],'base_color':[round(v,6) for v in mat.diffuse_color],'material':mat.name,'lookup':{}})
   for vi,li in zip(tri.vertices,tri.loops):
    v=obj.matrix_world@me.vertices[vi].co;n=(normal_matrix@me.corner_normals[li].vector).normalized()
    pos=(round(v.x,6),round(v.z,6),round(-v.y,6));norm=(round(n.x,6),round(n.z,6),round(-n.y,6));key=pos+norm
    if key not in d['lookup']:d['lookup'][key]=len(d['positions'])//3;d['positions'].extend(pos);d['normals'].extend(norm)
    d['indices'].append(d['lookup'][key])
 primitives=[]
 for _,d in sorted(groups.items()):del d['lookup'];primitives.append(d)
 points=[tuple(g['positions'][i:i+3]) for g in primitives for i in range(0,len(g['positions']),3)]
 bounds={'min':[min(v[i] for v in points) for i in range(3)],'max':[max(v[i] for v in points) for i in range(3)]}
 data={'name':name,'coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
 (runtime/f'{name}.mesh.json').write_text(json.dumps(data,separators=(',',':'))+'\n');return {k:v for k,v in data.items() if k!='primitives'}

stats={name:export(name,col) for name,col in assets.items()};print('SIGNATURES',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
# Review-only stage, not part of any runtime geometry.
for name,offset in [('gothic_pipe_organ',(-2.9,.4,0)),('gothic_longcase_clock',(1.5,1.4,0)),('carved_library_cabinet',(1.9,-.9,0)),('rounded_link_lounge_sofa',(1.8,-3.0,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Preview studio (not runtime)');cube('Neutral studio platform',(0,0,-.18),(25,25,.30),'sofa_dark',.02)
scene=bpy.context.scene;scene.world.color=(.18,.18,.18)
for loc,energy,size,col in [((-6,-8,10),1800,7,(1,.81,.59)),((5,-3,7),1200,5,(.70,.87,1)),((0,7,8),1600,5,(1,.94,.74))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1.2))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-14,11));o=bpy.context.object;o.rotation_euler=(Vector((0,-.7,1.25))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=12;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=20;scene.cycles.use_denoising=True;scene.render.resolution_x=1400;scene.render.resolution_y=1150;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'signature-furniture.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-signature-furniture.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
