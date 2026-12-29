"""Modelling and studio lighting for the Minnesota underground sets.

In each wall unit, Y=0 is the face, the open room is towards negative Y
and +Z is up. One unit is one visual cell. Only named models are exported.
"""
import random
from math import cos, sin, tau

import bpy
from mathutils import Vector
from northstar_art import Work, aim, light, paint, preview, ramp
from northstar_karst import RockPaint, X, Y, Z, crag


class CavernPaint(RockPaint):
    def __init__(self):
        super().__init__()
        self.shadow = ramp("Dark dolomite", "120f1c 211c2a 30283a 443444 5c4550 76605f 958083 b79c93")
        self.shale = ramp("Cedar slate", "0a141b 12242c 20343e 2d4750 425863 61747c 8c9693 adc1bc")
        self.honey = ramp("Flowstone", "562e28 884f33 b87747 cb945e e6af77 f7cca1 fbe0b1 ffeecc",.37)
        self.glass = ramp("Spar", "243041 23465a 2b7785 47a3ac 82d1c1 b4eee8 dbfcf0 fbffed",.21,.15)
        self.lilac = ramp("Amethyst", "2a1939 463160 71499c 8e5acc ad7bf1 cb9bff e2bbff f6efff",.24,.15)
        self.pearl = paint("Pearlescence","ffebb7",.26,.12,.63)
        self.aqua = paint("Subsurface water","92ffef",.18,.14,1.05)
        self.citrine = paint("Citrine","ffc15a",.23,.24,1.08)
        self.haze = paint("Chalcedony","d8aeff",.16,.17,1.21)


def point(name, at, tint, energy, radius=.55):
    data = bpy.data.lights.new(name,"POINT")
    data.energy = energy
    data.color = tint
    data.shadow_soft_size = radius
    obj = bpy.data.objects.new(name,data)
    bpy.context.scene.collection.children.get("Review lighting and camera").objects.link(obj)
    obj.location = at


def shard(b,rng,p,delta,radius,ink,lit,count=6,rise=.84):
    """Growth facets with a separate reflecting shoulder and oblique crown."""
    axis = Vector(delta)
    root = Vector(p)
    u = axis.orthogonal().normalized()
    v = axis.normalized().cross(u)
    phase = rng.uniform(0,tau)
    edges = []
    for i in range(count):
        a = phase+tau*i/count
        edges.append((u*cos(a)+v*sin(a)) * radius * rng.uniform(.92,1.09))
    face = rng.randrange(count)
    for j,(t,size) in enumerate([(0,.82),(.29,.95),(rise,1.),(rise+.028,.955)]):
        def pt(i,d):
            cut = .045 * cos(tau*(i-face)/count) if j>1 else 0.
            return root + axis*(t+cut) + d*size
        ring = b.verts(pt(i,d) for i,d in enumerate(edges))
        if j:
            b.connect(last,ring,[
                lit if j==3 and i%2==0 else ink[(1,3,5)[j-1]+(i-face)%3]
                for i in range(count)])
        else:
            b.face(ring[::-1],ink[0])
        last = ring
    tip = b.verts([root+axis+edges[face]*.37])[0]
    for i in range(count):
        b.face([ring[i],ring[(i+1)%count],tip],lit if i%3==1 else ink[5+i%3])


def studio_wall(scene,source,studio,c,name,places,inks=None,floor=None,camera=(1.5,-18,5.6),
                target=(0,0,2.15),lens=47,fill=(.58,.65,1.),width=1500,height=745,samples=16):
    """A linked dry-fit against a layered cut, after the GLB export."""
    source.hide_render = True
    source.hide_viewport = True
    for part,x,y,z in places:
        obj = source.objects[part].copy()
        studio.objects.link(obj)
        obj.location = (x,y,z)
    ink = inks or c.shadow
    floor = floor or ink
    b = Work("Outcrop | studio")
    rng = random.Random(15227)
    b.box(0,1.32,2.5,39,1.42,14,ink[1])
    b.box(0,0,-.32,39,24,.624,floor[2])
    z = -.21
    while z<8.:
        dz = rng.uniform(.28,.97)
        x = -19.
        while x<16.:
            dx = rng.uniform(1.19,3.4)
            crag(b,rng,(x+dx,.78,z),(dx,.78,dz*1.33),ink,
                 rng.uniform(-.054,.054),9,(.037,.075),.091)
            x += dx*1.59
        z += dz
    for i in range(225):
        x = rng.uniform(-12,12)
        y = -.37 - rng.random()**3*6.9
        scale = rng.uniform(.053,.53) * (1.08 if y>-1.2 else .79)
        crag(b,rng,(x,y,-.023),(scale,.62*scale,.03+.23*scale),floor,rng.uniform(0,tau),6)
    obj = b.finish()
    source.objects.unlink(obj)
    studio.objects.link(obj)
    cam = bpy.data.objects.new("Face study",bpy.data.cameras.new("Face study"))
    studio.objects.link(cam)
    cam.location = camera
    aim(cam,target)
    cam.data.lens = lens
    scene.camera = cam
    scene.world = bpy.data.worlds.new("Underground")
    scene.world.color = (.045,.039,.065)
    light("Mineral bounce",(-4,-4.6,7.2),(-3,0,2),fill,450,6.5)
    light("Reflected sky",(5.93,-2.11,5.98),(4,0,1.8),(.29,.55,.92),303,4.1)
    light("Near stone",(1,-6,3.1),(0,0,1.2),(.99,.69,.61),142,5.65)
    preview(name,width,height,samples)
