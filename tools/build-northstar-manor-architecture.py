"""Original Northstar manor architectural suite: oak art glass, red-marble
parlor fireplace, mahogany dining group and real stair heads. No real-world
photographs or proprietary architecture copied."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'oak_dark':(.12,.065,.039),'oak':(.30,.15,.070),'oak_edge':(.48,.25,.11),'mahogany':(.32,.11,.069),'marble_red':(.40,.10,.095),'marble_light':(.55,.24,.23),'marble_dark':(.21,.059,.065),'marble_vein':(.75,.47,.40),'leaded':(.16,.18,.15),'glass_olive':(.32,.48,.26),'glass_amber':(.77,.53,.17),'glass_aqua':(.25,.52,.54),'glass_cream':(.73,.76,.53),'glass_ruby':(.58,.19,.13),'parlor_green':(.105,.27,.20),'linen':(.80,.74,.63),'dinnerware':(.90,.89,.78)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.24 if n.startswith('marble') else .42
 if n.startswith('glass'):p.inputs['Emission Color'].default_value=(*col,1.);p.inputs['Emission Strength'].default_value=.17
 materials[n]=m
def panel(name,x,y,z,w,h):
 cube(name,(x,y,z),(w,.12,h),'oak_dark',.025)
 cube('Inset quarter-sawn oak panel',(x,y-.075,z),(w-.12,.045,h-.12),'oak',.020)
 for xo in [-w*.5+.06,w*.5-.06]:cube('Raised oak bead',(x+xo,y-.105,z),(.045,.045,h-.10),'oak_edge',.012)
 for zo in [-h*.5+.06,h*.5-.06]:cube('Raised oak bead',(x,y-.105,z+zo),(w-.12,.045,.045),'oak_edge',.012)
def glass():
 begin('manor_oak_art_glass')
 cube('Deep oak wall reveal',(0,.13,1.42),(1.76,.54,2.84),'oak_dark',.045,3)
 panel('Raised lower wainscot',0,-.12,.38,1.60,.68)
 cube('Oak window sill',(0,-.25,.78),(1.74,.35,.13),'oak_edge',.035,3)
 pts=[(-.72,.86),(-.72,1.99),(-.50,2.26),(0,2.65),(.50,2.26),(.72,1.99),(.72,.86)]
 relief('Dark leadlight perimeter',pts,-.18,.10,'leaded')
 # Independent custom leaded glass panes in an oak pointed arch.
 for xx in [-1,1]:
  def p(x,z):return (xx*x,z)
  shapes=[([p(0,.93),p(.63,.93),p(.63,1.20),p(0,1.46)],'glass_amber'),([p(0,1.46),p(.63,1.20),p(.63,1.77),p(0,1.94)],'glass_olive'),([p(0,1.94),p(.63,1.77),p(.63,1.99),p(.43,2.18),p(0,2.26)],'glass_aqua'),([p(0,2.26),p(.43,2.18),p(0,2.58)],'glass_cream')]
  for shape,mat in shapes:relief('Individually cut colored glass',shape,-.267,.026,mat)
  for a,b in [((0,1.46),(.63,1.20)),((0,1.94),(.63,1.77)),((0,2.26),(.43,2.18))]:
   rod('Lead came',(xx*a[0],-.302,a[1]),(xx*b[0],-.302,b[1]),.020,'leaded')
 rod('Central vertical mullion',(0,-.315,.86),(0,-.315,2.59),.034,'oak_edge')
 for j in range(len(pts)):
  a=pts[j];b=pts[(j+1)%len(pts)];rod('Shaped oak pointed frame',(a[0],-.318,a[1]),(b[0],-.318,b[1]),.051,'oak_edge')
 relief('Ruby glass rosette',[(0,1.83),(.13,1.70),(0,1.57),(-.13,1.70)],-.325,.035,'glass_ruby')
 cube('Top carved cap',(0,.06,2.86),(1.80,.60,.12),'oak_edge',.03)
def fireplace():
 begin('manor_red_marble_fireplace')
 cube('Oak chimney wainscot',(0,.38,1.25),(3.56,.62,2.5),'oak_dark',.06,3)
 for x in [-1.39,1.39]:
  panel('Overmantel oak side panel',x,.04,1.66,.66,1.24)
 cube('Broad marble hearth foundation',(0,-.25,.13),(3.38,1.55,.24),'marble_dark',.045,3)
 cube('Polished bevel hearth slab',(0,-.25,.27),(3.28,1.43,.105),'marble_red',.032,3)
 for x in [-1.02,1.02]:
  cube('Red-marble jamb',(x,-.29,.99),(.50,.72,1.34),'marble_red',.045,3)
  for j in range(5):
   z=.44+j*.245;curve('Fine hand-laid marble vein',[(x-.23,-.657,z),(x-.05,-.658,z+.055),(x+.07,-.658,z+.03),(x+.23,-.657,z+.13)],.009,'marble_vein')
 cube('Cast iron firebox back',(0,.022,.91),(1.52,.10,1.15),'iron_dark',.035,3)
 cube('Red-marble lintel',(0,-.26,1.64),(2.58,.77,.24),'marble_light',.045,3)
 cube('Overhanging sculpted mantel shelf',(0,-.25,1.81),(2.92,1.03,.15),'marble_dark',.047,4)
 for x in [-1.04,1.04]:cube('Carved mantel corbel',(x,-.58,1.50),(.25,.16,.23),'marble_dark',.04)
 for j in range(6):
  x=-.55+j*.22;rod('Iron fire grate bars',(x,-.65,.43),(x,-.10,.43),.033,'iron_grey')
 for j in range(5):
  x=-.42+j*.21;rod('Charred log',(x-.18,-.49,.49),(x+.17,-.25,.64),.08,'coal')
  for k in range(2):
   h=.16+((j*3+k)%5)*.065
   relief('Small flickering ember',[(x-.075,.50),(x,.74+h),(x+.085,.54)],-.39+k*.12,.075,'fire')
 # Antique round overmantel art-glass mirror/brass frame.
 disc('Overmantel portrait frame',0,-.135,2.18,.31,.080,'antique_brass',28)
 disc('Warm dark overmantel glass',0,-.183,2.18,.258,.042,'glass_amber',28)
 star(0,-.21,2.18,.14,'oak_dark')
def oak_stair(name,up):
 begin(name)
 # Shaft has a low real threshold at the accessible south edge and the
 # staircase is entirely beyond that native warp. No rendered tread on a
 # tile the player physically stands upon.
 # The stair terminates in an actual recessed dark doorway, not a
 # dead-ended brown wall. The jambs leave a visible central opening.
 cube('Recessed stair portal shadow',(0,.66,1.15),(1.14,.12,2.30),'iron_dark',.035)
 for x in [-.63,.63]:
  cube('Carved stair jamb',(x,.48,1.20),(.15,.36,2.22),'oak_dark',.03)
  cube('Jamb highlight',(x,.28,1.20),(.056,.055,2.14),'oak_edge',.012)
 for x in [-.64,.64]:
  cube('Dark oak stair stringer',(x,0,.18),(.12,1.45,.36),'oak_dark',.025)
 for j in range(7):
  y=-.62+j*.185;h=(.06+j*.177 if up else 0.34-j*.042)
  if not up:h=max(.045,h)
  cube('Solid oak stair riser',(0,y,h*.5),(1.16,.195,h),'oak',.025)
  cube('Rounded oak stair nose',(0,y-.012,h+.023),(1.19,.202,.051),'oak_edge',.014)
 # Each baluster fixed to the ascending stringer, with a continuous rail.
 for x in [-.63,.63]:
  for j in [0,2,4,6]:
   y=-.62+j*.185;h=(.06+j*.177 if up else max(.045,0.34-j*.042))
   lathe('Turned oak baluster',(x,y,h),[(.052,0),(.045,.12),(.074,.20),(.04,.28),(.035,.52)],'oak_edge',12)
  h0=.06 if up else .34;h1=1.122 if up else .085
  rod('Continuous carved oak handrail',(x,-.70,h0+.55),(x,.53,h1+.55),.066,'oak_dark')
 cube('Oak lintel beam',(0,.31,2.23),(1.46,.35,.17),'oak_edge',.035)
 star(0,.23,2.12,.067,'antique_brass')
def dining():
 begin('manor_mahogany_dining')
 for x in [-.74,.74]:
  for y in [-.44,.44]:
   lathe('Solid turned table leg',(x,y,0),[(.09,0),(.10,.10),(.05,.19),(.09,.26),(.07,.55),(.10,.65),(.10,.73)],'mahogany',16)
 cube('Table apron',(0,0,.69),(1.82,1.14,.19),'oak_dark',.05,3)
 cube('Hand-polished mahogany top',(0,0,.82),(2.12,1.46,.15),'mahogany',.13,4)
 for y in [-.58,.58]:
  curve('Fine inlaid table border',[(-.87,y,.897),(.87,y,.897)],.011,'oak_edge')
 for x in [-1.24,1.24]:
  for y in [-.43,.43]:
   for dx in [-.17,.17]:
    for dy in [-.15,.15]:rod('Dining chair tapered leg',(x+dx,y+dy,0),(x+dx*.85,y+dy*.85,.39),.035,'mahogany')
   cube('Upholstered dark green dining chair',(x,y,.43),(.46,.42,.12),'parlor_green',.065,4)
   bx=x+(.21 if x>0 else -.21)
   for dy in [-.17,.17]:rod('Curved back support',(bx,y+dy,.44),(bx,y+dy,.99),.036,'oak_dark')
   cube('Carved crest chair rail',(bx,y,.99),(.11,.42,.14),'mahogany',.045,3)
   cube('Chair center back splat',(bx,y,.74),(.08,.17,.36),'oak_edge',.022)
 for x in [-.52,.52]:
  for y in [-.37,.37]:
   lathe('Small white porcelain plate',(x,y,.9),[(0,0),(.17,0),(.18,.018),(.14,.03),(.125,.012),(0,.012)],'dinnerware',20)
 for y in [-.30,.30]:
  lathe('Brass candlestick base',(0,y,.9),[(.11,0),(.09,.03),(.04,.07),(.05,.17),(.06,.19)],'antique_brass',12)
  rod('Ivory candle',(0,y,1.08),(0,y,1.28),.035,'ivory');ball('Amber candle flame',(0,y,1.30),(.028,.028,.052),'hot')
glass();fireplace();oak_stair('manor_oak_stair_up',True);oak_stair('manor_oak_stair_down',False);dining();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('MANOR_ARCHITECTURE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
for name,offset in [('manor_oak_art_glass',(-2.9,1.1,0)),('manor_red_marble_fireplace',(0,1.1,0)),('manor_oak_stair_up',(2.6,1.1,0)),('manor_oak_stair_down',(2.6,-1.8,0)),('manor_mahogany_dining',(-.5,-1.75,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Review studio only');cube('Studio platform',(0,0,-.17),(24,24,.28),'night_stone',.025)
scene=bpy.context.scene;scene.world.color=(.17,.17,.17)
for loc,energy,size,col in [((-7,-8,10),1950,6,(1,.80,.62)),((5,-2,9),1450,6,(.78,.88,1)),((2,7,8),1950,6,(1,.96,.83))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-15,12));o=bpy.context.object;o.rotation_euler=(Vector((0,-.1,1.2))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=10.8;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1500;scene.render.resolution_y=1150;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'northstar-manor-architecture.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-manor-architecture.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
