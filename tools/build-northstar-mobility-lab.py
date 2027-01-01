"""Build original Northstar Rochester Pokémon Hospital asset in Blender 4.5+.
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
model=bpy.data.collections.new('ROCHESTER HOSPITAL | native 12x8 footprint')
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

# Warm limestone, glazed links and deep red standing seams match the street sprite.
for key,rgb in {
    'roof berry':(.68,.035,.066), 'roof highlight':(.96,.115,.094),
    'wine':(.23,.015,.036), 'cream enamel':(1.,.82,.56),
    'young leaves':(.21,.54,.055),'ivy':(.032,.28,.12),
    'porcelain':(.96,.93,.79),'coral':(1.,.22,.13)
}.items():
    M[key]=material(key,rgb,rough=.39)

STONE='limestone ivory'
TEAL='copper enamel'
NAVY='anodized navy'
GOLD='brass accent'
IVORY='cream enamel'
RED='roof berry'
M['limestone ivory'].diffuse_color=(.95,.78,.57,1)
M['limestone ivory'].node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(.95,.78,.57,1)

def window(x,y,z,w,h,side=0):
    """Two recessed sashes with a high transom and a projecting sill."""
    def part(label,left,right,front,back,low,high,mat,edge=.012):
        if side:
            a,b=sorted([x-side*front,x-side*back])
            box(label,a,b,y+left,y+right,z+low,z+high,mat,edge)
        else:
            box(label,x+left,x+right,y+front,y+back,z+low,z+high,mat,edge)
    r=w/2
    part('Deep reveal',-r,r,-.095,.03,0,h,NAVY,.028)
    part('Low blue sash',-r+.07,r-.07,-.116,-.08,.08,h*.70,'glass blue')
    part('Sky sash',-r+.07,r-.07,-.12,-.08,h*.70,h-.07,'glass bright')
    part('Mullion',-.026,.026,-.154,-.10,.05,h-.05,IVORY)
    part('Transom',-r+.05,r-.05,-.16,-.105,.69*h,.69*h+.055,IVORY)
    part('Sill',-r-.07,r+.07,-.22,.06,-.09,.035,STONE,.025)
    part('Sun hood',-r-.08,r+.08,-.21,.04,h-.01,h+.105,IVORY,.02)

def roof(a,b,y,back,z,rise):
    """Hipped metal roof with real folded ribs and a gilded fascia."""
    a-=.17; b+=.17; y-=.22; back+=.12
    box('Cornice shadow',a,b,y,back,z-.27,z-.16,'wine')
    box('Gold drip course',a,b,y-.02,back,z-.16,z-.09,GOLD)
    box('Enamel eaves',a,b,y,back,z-.09,z+.075,RED,.04)
    d=min(.72,(b-a)/4)
    verts=[(a,y,z),(b,y,z),(b,back,z),(a,back,z),
           (a+d,y+d,z+rise),(b-d,y+d,z+rise),(b-d,back-d,z+rise),(a+d,back-d,z+rise)]
    surface('Standing seam hips',verts,[(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7)],RED)
    for i in range(4):
        beam('Hip cap',verts[i],verts[i+4],.056,'roof highlight',8)
    n=round((b-a)/.51)
    for i in range(1,n):
        x=a+(b-a)*i/n
        u=a+d+(b-a-2*d)*i/n
        beam('Folded roof seam',(x,y,z+.028),(u,y+d,z+rise+.023),.024,'roof highlight',7)
        beam('Roof batten',(u,y+d,z+rise+.015),(u,back-d,z+rise+.015),.018,'wine',6)
    box('Ridge cap',a+d-.04,b-d+.04,y+d-.035,y+d+.07,z+rise-.04,z+rise+.08,'roof highlight')

def wing(a,b,y,z,cols,levels,side=0):
    back=7.78
    box('Ward core',a,b,y,back,.18,z,STONE,.06)
    box('Bluestone plinth',a-.055,b+.055,y-.14,back+.03,.02,.42,'plinth basalt',.04)
    for x in [a+.16,b-.16]:
        box('Corner pilaster',x-.185,x+.185,y-.2,y+.05,.3,z,IVORY,.04)
        box('Corner beading',x-.044,x+.044,y-.222,y-.188,.5,z-.33,GOLD)
    for j in range(levels):
        low=.44+(z-.54)*j/levels
        h=(z-.54)/levels
        box('Belt course',a-.07,b+.07,y-.18,back+.04,low,low+.16,IVORY)
        box('Carmine string course',a-.075,b+.075,y-.19,back+.045,low+.16,low+.25,'wine')
        pitch=(b-a-.69)/cols
        for col in range(cols):
            x=a+.345+pitch*(col+.5)
            if a<7<b and abs(x-7)<1.7:
                continue
            window(x,y,low+.49,pitch-.19,h-.96)
        if side:
            for i in range(4):
                window(b if side==1 else a,y+(.5+i)*(back-y)/4,low+.49,1.04,h-.96,side)
    roof(a,b,y,back,z,.92)

def badge(x,y,z,r):
    for i,(scale,mat) in enumerate([(1.,NAVY),(.95,GOLD),(.865,'wine'),(.815,RED)]):
        cylinder('Round enamel bezel',r*scale,.085,(x,y-.061*i,z),mat,48,(math.pi/2,0,0),.018)
    for w,h in [(.37,1.23),(1.23,.37)]:
        box('Raised white medical cross',x-r*w/2,x+r*w/2,y-.36,y-.21,z-r*h/2,z+r*h/2,'light cool',.034)
        y-=.003

def planter(x,y,z,w):
    box('Glazed flower box',x-w/2,x+w/2,y-.19,y+.19,z,z+.36,TEAL,.06)
    box('Planter rim',x-w/2-.025,x+w/2+.025,y-.21,y+.21,z+.32,z+.4,IVORY)
    for i in range(7):
        a=x+w*(i-3)/8
        h=z+.48+.09*math.sin(2*i)
        for j in [-1,1]:
            beam('Laurel leaf',(a,y,z+.36),(a+j*.14,y-.11,h+.07),.106,'ivy' if j<0 else 'young leaves',7)
        cylinder('Flower',.094,.095,(a,y-.15,h+.11),'coral' if i%2 else 'light warm',8,(math.pi/2,0,0),.02)

# Both wings stay inside the authored footprint. The recessed glazing is visible
# on the left of the admissions pavilion, behind the projecting west ward.
wing(.26,4.06,1.48,6.37,3,2,-1)
wing(4.97,11.72,1.37,8.57,5,3,1)
box('Skywalk frame',3.81,5.26,2.27,6.94,.18,5.98,NAVY)
for i in range(2):
    window(4.505,2.27,.61+i*2.71,1.04,2.33)
box('Skywalk cap',3.83,5.22,2.02,7.02,5.96,6.09,TEAL)
box('Tower',5.26,8.74,.76,6.46,.10,10.34,STONE,.07)
for x in [5.47,8.53]:
    box('Carved stone jamb',x-.19,x+.19,.58,.97,.17,10.22,IVORY,.045)
    box('Fluted jamb inset',x-.056,x+.056,.53,.64,.21,10.18,GOLD)
    for z in [.2,3.83,7.24,9.94]:
        box('Tower capital',x-.245,x+.245,.44,1.13,z,z+.21,'limestone buff',.04)
roof(5.26,8.74,.76,6.46,10.34,1.15)
for x in [6.14,7.,7.86]:
    window(x,.76,4.16,.78,2.55)
badge(7.,.59,8.34,1.52)
# Original door axis, paired glazed leaves, gold pulls and a low stone step.
box('Threshold',5.77,8.23,.015,1.02,.01,.15,'limestone buff',.05)
box('Entry vestibule',5.91,8.09,.44,.84,.14,3.09,NAVY,.04)
for x in [6.5,7.5]:
    box('Crimson door rail',x-.481,x+.481,.32,.48,.14,2.92,'wine',.028)
    box('Door light',x-.41,x+.41,.289,.335,.45,2.79,'glass bright')
    box('Safety stripe',x-.42,x+.42,.27,.32,1.42,1.56,IVORY)
    box('Door kick',x-.42,x+.42,.25,.34,.22,.42,GOLD)
    u=x+(.33 if x<7 else -.33)
    beam('Brass pull',(u,.19,.95),(u,.19,1.55),.044,GOLD)
    for z in [.95,1.55]:
        beam('Pull mount',(u,.19,z),(u,.33,z),.04,GOLD)
for x in [5.47,8.53]:
    box('Sconce plate',x-.151,x+.151,.29,.6,1.7,2.63,NAVY)
    cylinder('Frosted lamp',.139,.61,(x,.22,2.16),'light warm',12,None,.02)
    for z in [1.83,2.49]:
        cylinder('Lantern hood',.169,.08,(x,.22,z),GOLD)
box('Rounded porte cochere',4.99,9.01,.055,1.47,2.96,3.75,RED,.15)
box('Gilt fascia',4.98,9.02,.045,1.51,3.01,3.105,GOLD,.038)
box('Enamel nameboard',5.25,8.75,.022,.18,3.18,3.73,NAVY,.05)
text('Hospital lettering','HOSPITAL',7.,.015,3.46,.566,'light warm')
for x in [1.05,2.16,3.24]:
    planter(x,1.115,.32,1.)
for x in [9.54,10.99]:
    planter(x,.98,.28,1.28)
for x in [1.25,2.65]:
    box('Skylight base',x-.43,x+.43,3.9,5.6,7.25,7.41,NAVY)
    box('Skylight clearstory',x-.38,x+.38,3.96,5.54,7.41,7.51,'glass bright')
    for y in [4.1,4.7,5.3]:
        box('Skylight rib',x-.43,x+.43,y,y+.05,7.45,7.56,GOLD)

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
bpy.ops.object.camera_add(location=(20,-30,17))
camera=bpy.context.object;move(camera,stage);point_at(camera,(6,3.35,5.34))
camera.data.type='ORTHO';camera.data.ortho_scale=20.1;scene.camera=camera
for pos,power,size,col in [((3,-10,15),2100,9,(1,.82,.63)),((16,7,13),1600,9,(.70,.83,1)),((-7,3,10),1100,10,(.88,.96,1))]:
    bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage);l.data.energy=power
    l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(6,4,2))
scene.world.color=(.26,.30,.37)
scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1200;scene.render.resolution_y=1080;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX'
scene.render.image_settings.file_format='PNG';scene.render.filepath=str(preview)
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(blend),compress=True)
bpy.ops.render.render(write_still=True)
print("ROCHESTER_HOSPITAL",output,preview,blend,len(model.objects))
