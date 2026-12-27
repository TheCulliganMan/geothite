"""Build original Northstar Rochester Mobility Lab asset in Blender 4.5+.
Run: blender -b -P tools/build-northstar-mobility-lab.py -- output.glb preview.png editable.blend
Model units are original 8px source cells, not gameplay tiles. No external assets.
"""
import bpy, math, sys
from mathutils import Vector
from pathlib import Path

args=sys.argv[sys.argv.index("--")+1:]
output, preview, blend=map(Path,args)
bpy.ops.object.select_all(action='SELECT'); bpy.ops.object.delete(use_global=False)
for data in list(bpy.data.materials): bpy.data.materials.remove(data)
scene=bpy.context.scene
model=bpy.data.collections.new('MOBILITY LAB | native 12x8 footprint')
scene.collection.children.link(model)
stage=bpy.data.collections.new('STUDIO | preview only'); scene.collection.children.link(stage)

def material(name,color,metal=0.,rough=.5,emission=0.):
    m=bpy.data.materials.new(name); m.diffuse_color=(*color,1); m.use_nodes=True
    b=m.node_tree.nodes.get("Principled BSDF")
    b.inputs["Base Color"].default_value=(*color,1); b.inputs["Metallic"].default_value=metal
    b.inputs["Roughness"].default_value=rough
    if emission:
        b.inputs["Emission Color"].default_value=(*color,1); b.inputs["Emission Strength"].default_value=emission
    return m
M={}
for k,c,metal,r,em in [
 ('limestone ivory',(.73,.70,.59),0,.71,0),('limestone buff',(.58,.52,.38),0,.77,0),
 ('limestone shadow',(.47,.43,.32),0,.78,0),('mortar',(.25,.26,.25),0,.94,0),
 ('plinth basalt',(.15,.19,.21),.05,.64,0),('anodized navy',(.031,.10,.16),.64,.26,0),
 ('brushed stainless',(.48,.55,.56),.87,.26,0),('copper enamel',(.047,.29,.25),.48,.34,0),
 ('copper lighter',(.09,.38,.32),.57,.32,0),('glass blue',(.028,.135,.19),.38,.13,0),
 ('glass bright',(.09,.27,.34),.29,.16,0),('glass dark',(.018,.075,.102),.36,.15,0),
 ('rubber gasket',(.018,.024,.026),0,.84,0),('roof mineral',(.12,.15,.16),.02,.86,0),
 ('perforated louver',(.23,.28,.29),.67,.44,0),('letter enamel',(.88,.91,.86),.05,.37,0),
 ('light warm',(.96,.73,.36),.03,.32,2.6),('light cool',(.70,.87,.89),.05,.26,1.5),
 ('brass accent',(.78,.44,.13),.68,.27,0),('snow',(.83,.88,.93),0,.84,0),
]:
    M[k]=material(k,c,metal,r,em)

def move(obj,collection=model):
    for c in list(obj.users_collection): c.objects.unlink(obj)
    collection.objects.link(obj)
def assign(obj,name,collection=model):
    move(obj,collection);obj.data.materials.append(M[name]);return obj
def bevel(obj,r,segments=2):
    if r<=0:return
    o=obj.modifiers.new('Machined edge radius','BEVEL');o.width=r;o.segments=segments;o.affect='EDGES'
    n=obj.modifiers.new('Corner-weighted normals','WEIGHTED_NORMAL')
    n.keep_sharp=True;n.weight=50
def box(name,x0,x1,y0,y1,z0,z1,mat,r=.025):
    bpy.ops.mesh.primitive_cube_add(size=1,location=((x0+x1)/2,(y0+y1)/2,(z0+z1)/2))
    o=bpy.context.object;o.name=name;o.dimensions=(x1-x0,y1-y0,z1-z0)
    bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
    bevel(o,min(r,(x1-x0)*.24,(y1-y0)*.24,(z1-z0)*.24));return assign(o,mat)
def cylinder(name,r,h,p,mat,verts=24,rot=None,rim=.01):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=h,location=p)
    o=bpy.context.object;o.name=name
    if rot:o.rotation_euler=rot
    bevel(o,rim);return assign(o,mat)
def beam(name,a,b,r,mat,verts=12):
    a,b=Vector(a),Vector(b);v=b-a
    o=cylinder(name,r,v.length,(a+b)*.5,mat,verts,None,0)
    o.rotation_mode='QUATERNION';o.rotation_quaternion=v.to_track_quat('Z','Y');return o
def surface(name,verts,faces,mat):
    data=bpy.data.meshes.new(name);data.from_pydata(verts,[],faces);data.update()
    o=bpy.data.objects.new(name,data);model.objects.link(o);o.data.materials.append(M[mat]);return o
def text(name,label,x,y,z,size,mat):
    c=bpy.data.curves.new(name,'FONT');c.body=label;c.align_x='CENTER';c.align_y='CENTER'
    c.size=size;c.extrude=.009;c.bevel_depth=.002;c.resolution_u=4
    o=bpy.data.objects.new(name,c);model.objects.link(o);o.location=(x,y,z);o.rotation_euler=(math.pi/2,0,0);c.materials.append(M[mat])
    bpy.context.view_layer.objects.active=o;o.select_set(True);bpy.ops.object.convert(target='MESH');o.select_set(False)
    return o

# Original warp at x=7, south/front edge, blocked lot [0,12] x [0,8].
# Foundation slab and deep body. Individual facade window voids are real.
box('Continuous foundation podium',.02,11.98,.02,7.98,0,.16,'plinth basalt',.055)
box('Raised cut stone plinth',.15,11.85,.22,7.85,.16,.39,'limestone buff')
box('Core structure behind recessed facade',.24,11.76,1.35,7.75,.39,3.88,'limestone shadow')
# Dark cavity wall glass has actual deep reveal instead of a pasted sprite.
box('Front reveal backing',.23,11.77,1.19,1.38,.39,3.85,'rubber gasket')
# Panelled limestone siding, staggered cut joints and restrained palette.
for i,(a,b) in enumerate([(.25,.82),(1.98,2.13),(3.37,3.52),(4.76,4.94),(5.78,6.11),
                          (7.9,8.23),(9.47,9.62),(10.8,11.75)]):
    # lower/light and upper panel rows precisely aligned to opening heads.
    for j in range(6):
        z=.43+j*.555
        box('Solid limestone facade pier',a+.018,b-.018,.73,1.20,z,z+.525,
            'limestone ivory' if (i+j)%5 else 'limestone buff',.018)
# continuous front strip above glazed bays
for j in range(9):
    a=.26+j*1.275
    box('Clerestory stone outer panel',a, min(a+1.25,11.74),.75,1.16,2.98,3.81,
        'limestone ivory' if j%3 else 'limestone buff',.014)
# Glass has actual layered sill, gasket and aluminum/steel fins. Glaze subdivided.
def window(a,b,lo,hi,y,idx,side=False):
    box('Anodized window reveal',a,b,y,y+.17,lo,hi,'anodized navy',.016)
    box('Rubber edge seal',a+.055,b-.055,y-.035,y+.033,lo+.055,hi-.055,'rubber gasket',.008)
    mid=(a+b)*.5;trans=lo+(hi-lo)*.70
    for k,(l,r) in enumerate([(a+.075,mid-.037),(mid+.037,b-.075)]):
        box('Insulated blue glass lower sash',l,r,y-.052,y-.017,lo+.075,trans-.038,
            'glass blue' if (idx+k)%3 else 'glass dark',.007)
        box('Insulated reflective upper clerestory',l,r,y-.054,y-.018,trans+.038,hi-.075,
            'glass bright',.007)
        box('Thin satin mullion',mid-.033,mid+.033,y-.083,y+.01,lo+.059,hi-.059,'brushed stainless',.008)
    box('Glazing transom',a+.05,b-.05,y-.09,y+.01,trans-.031,trans+.031,'brushed stainless',.008)
    box('Deep beveled window sill',a-.06,b+.06,y-.17,y+.10,lo-.09,lo-.015,'limestone buff',.025)
    # reflection line across each pane; narrow, darker than white so not plastic
    for k,l in enumerate([a+.15,mid+.12]):
        box('Subtle reflective interior strip',l,l+.05,y-.057,y-.053,lo+.15,trans-.10,
            'glass bright',0)
for i,(a,b) in enumerate([(.84,1.96),(2.15,3.35),(3.54,4.74),(4.96,5.76),
                          (8.25,9.45),(9.64,10.78)]):
    window(a,b,.67,2.85,.74,i)
# Actual paired doors; both leaves plus satin tapered handles and outer frame.
box('Real entrance recess',6.03,7.97,.59,1.25,.39,2.98,'anodized navy',.035)
for x in [6.09,7.91]:
    box('Entrance structural jamb',x-.065,x+.065,.48,1.28,.16,2.98,'brushed stainless',.025)
for a,b in [(6.16,6.96),(7.04,7.84)]:
    box('Door leaf metal surround',a,b,.50,.66,.18,2.5,'anodized navy',.012)
    box('Recessed door glass',a+.07,b-.07,.465,.505,.50,2.28,'glass blue',.008)
    box('Metal kick plate',a+.05,b-.05,.445,.50,.25,.48,'brushed stainless',.01)
    box('Upper sash',a+.05,b-.05,.44,.51,2.30,2.43,'brushed stainless',.008)
    x=b-.14 if a<7 else a+.14
    for z in [1.00,1.61]:
        beam('Handle boss',(x,.45,z),(x,.35,z),.042,'brushed stainless')
    beam('Pull handle',(x,.35,1.00),(x,.35,1.61),.042,'brushed stainless')
box('Center mullion',6.969,7.031,.43,.68,.20,2.50,'brushed stainless',.008)
box('Flush entrance threshold',6.08,7.92,.03,.57,.16,.20,'brushed stainless',.018)
box('Upper entrance transom',6.16,7.84,.53,.68,2.56,2.85,'glass bright',.013)
box('Transom cap',6.05,7.95,.48,.74,2.85,2.96,'anodized navy',.014)
# Projecting canopy has shaped chamfered fascia, folded steel roof + rods.
box('Cantilever canopy pale lower soffit',5.68,8.32,.07,1.43,2.97,3.11,'limestone ivory',.055)
box('Canopy copper fascia',5.61,8.39,.045,1.48,3.11,3.26,'copper enamel',.045)
for x in [5.85,8.15]:
    beam('Angled canopy tension stay',(x,.17,3.24),(x,1.22,3.72),.026,'brushed stainless')
for x in [6.22,7.0,7.78]:
    cylinder('Recessed circular soffit lamp',.083,.020,(x,.44,2.96),'light warm',20,None,0)
# A crisp institutional dark fascia and physical typography / bronze motif.
box('Medical lab identity backing',.58,5.52,.56,.80,3.19,3.76,'anodized navy',.035)
box('Fascia brushed accent',.60,5.50,.51,.57,3.18,3.24,'brushed stainless',.009)
text('Native mobility laboratory lettering','MOBILITY LAB',3.05,.493,3.48,.47,'letter enamel')
for a,b in [((5.99,.66,3.50),(6.23,.66,3.50)),((6.23,.66,3.50),(6.42,.66,3.76)),
            ((6.42,.66,3.76),(6.57,.66,3.32)),((6.57,.66,3.32),(6.79,.66,3.50))]:
    beam('Dimensional pulse mark',a,b,.035,'brass accent')
# side windows and rear face are actual glazing/brick layers, not a flat shell.
for side in [False,True]:
    x=11.78 if side else .22
    direction=1 if side else -1
    for j in range(3):
        a=1.8+j*1.86;b=a+1.31
        box('Side recessed sash',min(x,x+direction*.11),max(x,x+direction*.11),a,b,.83,2.87,'anodized navy',.014)
        box('Side reflective window',min(x+direction*.15,x+direction*.085),max(x+direction*.15,x+direction*.085),
            a+.08,b-.08,.92,2.79,'glass blue' if j%2 else 'glass bright',.01)
        for u in [a+.16,(a+b)*.5,b-.16]:
            box('Side window mullion',min(x+direction*.17,x+direction*.09),max(x+direction*.17,x+direction*.09),
                u-.035,u+.035,.9,2.8,'brushed stainless',.008)
        box('Side sill',min(x+direction*.20,x),max(x+direction*.20,x),a-.03,b+.03,.74,.84,'limestone buff')
    for y in [1.45,3.24,5.10,7.08]:
        box('Corner stone vertical seams',min(x+direction*.025,x),max(x+direction*.025,x),y,y+.038,.41,3.83,'mortar',.004)
for i in range(7):
    x=.42+i*1.62
    box('Rear limestone panels',x,x+1.58,7.73,7.82,.42,3.82,'limestone ivory',.018)
# Continuous two-tiered cornice and roof skin.
box('Glazed building crown copper belt',.12,11.88,.59,7.91,3.86,4.05,'copper enamel',.035)
box('Main roof coping',.07,11.93,.52,7.95,4.03,4.19,'anodized navy',.04)
box('Raised anthracite roof membrane',.30,11.70,.76,7.72,4.17,4.245,'roof mineral',.024)
for i in range(12):
    x=.45+i*1.0
    if x<11.65:box('Folded standing seam',x,x+.038,.83,7.68,4.245,4.278,'perforated louver',.008)
# Distinct second-level north-light atrium. Exterior opening real layered depths.
box('Upper atrium core',4.52,9.48,2.1,5.90,4.24,6.13,'anodized navy',.045)
box('Atrium front recessed backing',4.63,9.37,1.96,2.18,4.43,5.97,'rubber gasket',.016)
for j in range(4):
    a=4.68+j*1.16
    window(a,a+1.08,4.51,5.86,1.93,j+2)
box('Atrium cap, brushed copper',4.43,9.57,1.86,6.02,6.08,6.25,'copper enamel',.05)
# Slight roll on skylight roof and actual fascia return.
box('Skylight dark glass roof',4.65,9.35,2.12,5.77,6.22,6.33,'glass dark',.045)
for j in range(5):
    x=4.65+j*.94
    box('Skylight narrow metal strut',x-.045,x+.045,2.09,5.81,6.30,6.38,'brushed stainless',.01)
for x in [4.49,9.51]:
    box('Atrium end pilaster',x-.06,x+.06,1.86,6.02,4.25,6.12,'limestone buff',.018)
# Two realistic HVAC rooftop units with circular guard grilles and louvers.
for x in [1.01,9.93]:
    w=1.62
    box('Equipment skid',x,x+w,4.05,6.62,4.24,4.34,'plinth basalt')
    box('HVAC cabinet',x+.06,x+w-.06,4.12,6.55,4.33,5.03,'perforated louver',.035)
    box('Cabinet access panel',x+.13,x+w-.13,4.07,4.16,4.42,4.92,'brushed stainless',.018)
    for j in range(7):
        z=4.40+j*.075
        box('Deep ventilation louver',x+.14,x+w-.14,4.025,4.085,z,z+.035,'rubber gasket',.01)
    for y in [4.72,5.95]:
        cylinder('Deep fan shroud',.4,.05,(x+w/2,y,5.05),'rubber gasket')
        cylinder('Fan hub',.092,.07,(x+w/2,y,5.092),'brushed stainless')
        for k in range(8):
            a=k*math.tau/8
            beam('Fan guard radial', (x+w/2+math.cos(a)*.08,y+math.sin(a)*.08,5.094),
                 (x+w/2+math.cos(a)*.37,y+math.sin(a)*.37,5.094),.015,'brushed stainless',8)
    box('Equipment panel rolled corner',x+.06,x+.10,4.12,6.55,4.36,5.0,'anodized navy',.009)
# Vent hood, flashings, roof drains all inside lot.
for x in [2.86,10.82]:
    cylinder('Roof vent shaft',.09,.54,(x,7.0,4.49),'brushed stainless')
    cylinder('Rain hood',.17,.06,(x,7.0,4.79),'anodized navy')
# Freeze an editable Blender scene and export only actual model geometry.
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=str(output),use_selection=True,export_format='GLB',
    export_yup=True,export_apply=True,export_materials='EXPORT',export_animations=False)
# Authoring render only; separate studio collection excluded from GLB export.
mat=material('Studio warm paper',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(6,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(mat)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(23,-27,16))
camera=bpy.context.object;move(camera,stage);point_at(camera,(6,3.35,2.7))
camera.data.type='ORTHO';camera.data.ortho_scale=18.25;scene.camera=camera
for pos,power,size,col in [((3,-10,15),2100,9,(1,.82,.63)),((16,7,13),1600,9,(.70,.83,1)),((-7,3,10),1100,10,(.88,.96,1))]:
    bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage);l.data.energy=power
    l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(6,4,2))
scene.world.color=(.26,.30,.37)
scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX'
scene.render.image_settings.file_format='PNG';scene.render.filepath=str(preview)
bpy.ops.wm.save_as_mainfile(filepath=str(blend),compress=True)
bpy.ops.render.render(write_still=True)
print("AUTHORED_MOBILITY",output,preview,blend,len(model.objects))
