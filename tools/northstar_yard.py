"""A daylight turntable for authored Minnesota landscapes and monuments."""
from mathutils import Vector
import bpy

from northstar_art import Work, aim, light, preview, ramp


def exhibit(scene,source,studio,c,name,camera,focus,*,winter=False,width=1300,height=937,
            references=None,lens=52,samples=17,plinth=None,snow_camera=None,summer_only=(),
            water=None):
    from northstar_art import reference_meshes
    grounds=Work("Lake" if water is not None else "Review meadow")
    sod=ramp("Footpath","775240 ac7c58 d99f61 f2d08a",.97)
    meadow=c.ivory[5] if winter else c.leaf[3]
    if water is None:
        grounds.box(0,0,-2.53,2600,2600,5.,meadow)
    else:
        level,surface=water
        grounds.box(0,0,level-2.5,2600,2600,5.,surface)
    if plinth:
        w,d=plinth
        grounds.box(0,0,-1.02,w+.019,d+.018,2.03,c.ivory[5] if winter else sod[2])
    obj=grounds.finish()
    source.objects.unlink(obj)
    studio.objects.link(obj)
    ground=obj
    for part in source.objects:
        if part.name.endswith("Snow"):
            part.hide_render=not winter
            part.hide_viewport=not winter
        elif part.name in summer_only:
            part.hide_render=part.hide_viewport=winter
    for library,pieces in (references or {}).items():
        data=reference_meshes(library,list(dict.fromkeys(p[0] for p in pieces)))
        for piece,x,y,z,*args in pieces:
            obj=bpy.data.objects.new(piece+" in position",data[piece])
            studio.objects.link(obj)
            obj.location=(x,y,z)
            if piece.endswith("Snow"):obj.hide_render=obj.hide_viewport=not winter
            if args:obj.rotation_euler.z=args[0]
            if len(args)>1:obj.scale=(args[1],)*3
    cam=bpy.data.objects.new("From the lane",bpy.data.cameras.new("From the lane"))
    studio.objects.link(cam)
    cam.location=camera
    cam.data.lens=lens
    aim(cam,focus)
    scene.camera=cam
    scene.world=bpy.data.worlds.new("North sky")
    scene.world.color=(.315,.432,.621)
    f=Vector(focus)
    size=(Vector(camera)-f).length*.58
    light("Dawn",f+Vector((-.784,-.91,1.15))*size,f,(1,.846,.631),size*size*10.69,size*.521)
    light("Reflection",f+Vector((.85,-.537,.619))*size,f,(.567,.753,1.),size*size*4.08,size*.773)
    light("Rim",f+Vector((.483,.72,.86))*size,f,(1,.678,.416),size*size*8.81,size*.561)
    preview(name,width,height,samples)
    if snow_camera:
        # Keep a single editable scene. The reverse winter angle shares the
        # same geometry and is rendered after the working file is saved.
        from northstar_art import SOURCE, swatches
        for part in source.objects:
            if part.name.endswith("Snow"):
                part.hide_render=False
            elif part.name in summer_only:
                part.hide_render=True
        for part in studio.objects:
            if part.name.endswith("Snow in position"):
                part.hide_render=False
        snow_tone=swatches[c.ivory[5]]
        for material in ground.material_slots:
            material.material=snow_tone
        cam.location=snow_camera
        aim(cam,focus)
        scene.render.filepath=str(SOURCE/(name+"-snow-preview.png"))
        bpy.ops.render.render(write_still=True)

def field_study(scene,source,studio,c,name,sites,*,camera,focus,area,earth=None,width=1328,height=838):
    source.hide_render=True
    source.hide_viewport=True
    for part,x,y,*args in sites:
        obj=source.objects[part].copy()
        studio.objects.link(obj)
        obj.location=(x,y,0)
        if args:obj.rotation_euler.z=args[0]
        if len(args)>1:obj.scale=(args[1],)*3
    frame=Work("Leaf bed")
    w,d=area
    frame.box(0,0,-1.033,w,d,2.037,earth or c.wool[2])
    obj=frame.finish(.353,3)
    source.objects.unlink(obj)
    studio.objects.link(obj)
    exhibit(scene,source,studio,c,name,camera,focus,width=width,height=height)
