"""Link native sculpts into a Blender tank study. Only the opaque tank exports."""
from math import pi
import bpy
from mathutils import Matrix, Vector

from northstar_art import MODELS, Work, light, paint
from northstar_housewares import Joinery, X, Y, Z


def clear_material():
    glass=paint("Survey glass","95e1eb",.18)
    tree=bpy.data.materials[glass].node_tree
    clear=tree.nodes.new("ShaderNodeBsdfTransparent")
    clear.inputs[0].default_value=(.916,.988,1,1)
    mix=tree.nodes.new("ShaderNodeMixShader")
    mix.inputs[0].default_value=.093
    tree.links.new(clear.outputs[0],mix.inputs[1])
    tree.links.new(tree.nodes["Principled BSDF"].outputs[0],mix.inputs[2])
    tree.links.new(mix.outputs[0],tree.nodes["Material Output"].inputs[0])
    return glass


def tank(source,studio,c,w,d,offset=(0,0,0)):
    base=Vector(offset)
    b=Work("Preview glazing")
    x,y=w/2-1.2,d/2-1.2
    glass=clear_material()
    b.panel([(-x,-y,15.95),(x,-y,15.95),(x,y,15.95),(-x,y,15.95)],glass)
    for side in (-1,1):
        b.panel([(-x,side*y,5.2),(x,side*y,5.2),(x,side*y,17),(-x,side*y,17)],glass)
        b.panel([(side*x,-y,5.2),(side*x,y,5.2),(side*x,y,17),(side*x,-y,17)],glass)
    obj=b.finish()
    obj.location=offset
    source.objects.unlink(obj)
    studio.objects.link(obj)
    light("Rail glow",base+Vector((0,d*.5-13,18.4)),base+Z*4,(.47,1,1),w*d*.72,23)
    placements=[
        ("pikeling",.28,.30,11.5,18,.38),
        ("jiglet",.56,.52,11.7,15,2.90),
        ("rillbow",.75,.28,11.4,15,2.46),
        ("keypout",.28,.658,9.,13,-.22),
        ("rillbow",.71,.697,9.,11,.48)
    ] if w>70 else [
        ("pikeling",.30,.36,11.3,9.5,.16),
        ("keypout",.67,.66,9.5,10,2.69),
        ("jiglet",.70,.24,12,8,.85)
    ]
    bubbles=Joinery("Return bubbles",c)
    for x in (9,w-10):
        for j in range(5):
            root=(x+(j%3)*.45-w/2,d/2-7.5-j%2,6.2+j*1.85)
            bubbles.lathe(root,[(-.286,.054,c.teal[5]),(-.164,.207,c.teal[5]),
                          (0,.25,c.teal[6]),(.153,.213,c.sky[6]),(.267,.146,c.cool)],7)
    obj=bubbles.finish()
    source.objects.unlink(obj)
    studio.objects.link(obj)
    obj.location=offset
    skins={}
    for token,u,v,h,length,heading in placements:
        family,skew,a,r={
            "pikeling":("pike",.135,(.12,-.51,.52),.06),
            "jiglet":("jiglet",.464,(.12,-.33,.46),.09),
            "keypout":("burbot",.43,(.22,-.61,.53),.08),
            "rillbow":("trout",.45,(.19,-.54,.50),.09),
        }[token]
        if token not in skins:
            filepath=MODELS/"northstar_species"/(family+"-family.blend")
            with bpy.data.libraries.load(str(filepath),link=True) as (catalog,requested):
                requested.collections=["Northstar / "+token]
            skin=requested.collections[0]
            skins[token]=skin
        skin=skins[token]
        # The models' dynamic eyelids and pupils are supplied by Rust.
        # Show their open pose on the same native head sockets here.
        eyes=Joinery(token+" face",c)
        for sign in (-1,1):
            root=Vector((a[0]*sign,a[1],a[2]))
            for delta,k,ink in ((0,1,c.ivory[6]),(.68,.69,c.iron[0]),(1.25,.206,c.ivory[7])):
                p=root+r*((-Y+.51*X*sign)*delta+(.364 if k<.5 else 0)*Z)
                eyes.lathe(p,[(r*k*z,r*k*f,ink) for z,f in
                           [(-1,.11),(-.89,.51),(-.53,.89),(0,1),(.5,.89),(.89,.51),(1,.11)]],10)
        obj=eyes.finish()
        source.objects.unlink(obj)
        studio.objects.link(obj)
        align=Matrix.Rotation(pi/2+skew,4,'Z')
        verts=[align@o.matrix_world@v.co for o in skin.objects if o.type=='MESH' for v in o.data.vertices]
        lo=Vector(tuple(map(min,zip(*verts))))
        hi=Vector(tuple(map(max,zip(*verts))))
        middle=(lo+hi)*.5
        radius=max((p-middle).xy.length for p in verts)
        scale=min(length/(2*radius),6/(hi.z-lo.z))
        placement=(Matrix.Translation(base+Vector(((u-.5)*w,(.5-v)*d,h)))@
                   Matrix.Rotation(-heading,4,'Z')@Matrix.Scale(scale,4)@
                   Matrix.Translation(-middle)@align)
        instance=bpy.data.objects.new(token,None)
        studio.objects.link(instance)
        instance.instance_type='COLLECTION'
        instance.instance_collection=skin
        instance.matrix_world=placement
        obj.matrix_world=placement
