"""Editable Minnesota freshwater edge models. Blender 4.5.

blender -b --factory-startup --python tools/build-northstar-waterline.py

A piling is anchored at deck height. Pads are anchored at the waterline.
The stage uses linked copies of the exported artwork.
"""
import random
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, paint, preview, ramp, swatches

scene, source, studio = begin("Waterline")
rng = random.Random(2309)
uniform = rng.uniform
z = Vector((0, 0, 1))
oak = ramp("White oak", "462A23 714434 955634 A46643 AE7A52 C88D5E DEAC72 EBC388")
oak_end = ramp("End grain", "78553B 9D6D48 CA9765 EAB777 F1CD88")
tar = ramp("Pitch", "191D23 303331 4F4B3C")
brass = ramp("Delta bronze", "A66733 D3933A F8C968 FFF1A4", .39, .72)
iron = ramp("Steel", "20323B 2C4149 55747A 7FABB7", .32, .60)
hemp = ramp("Sisal", "714631 AA743C D79E59 F0C981 EFD498")
pad = ramp("Water shield", "133C35 1F5940 2E7245 5B9756 82B866 C0C86B")
pink = ramp("Pond rose", "C05261 DC7589 F3ACAD FFDBCA FFFCE7")
gold = ramp("Saffron", "B85617 F19C23 FFD449 FFE38C")


def axis(a):
    return Vector((cos(a), sin(a), 0))


def edge_ring(b, center, radius, sides=12, turn=0):
    return b.verts(center + axis(turn + i*tau/sides)*radius for i in range(sides))


def collar(b, low, high, radius, metal):
    foot = edge_ring(b, z*low, radius-.008)
    ring = edge_ring(b, z*(low+.007), radius)
    rim = edge_ring(b, z*(high-.007), radius)
    top = edge_ring(b, z*high, radius-.008)
    b.connect(foot, ring, metal[0])
    b.connect(ring, rim, metal[1])
    b.connect(rim, top, metal[2])


def hawser(b, path, width, sides=6):
    # A continuous swept rope. The lay turns through successive sections.
    normal = z
    for i, center in enumerate(path):
        tangent = (path[min(i+1, len(path)-1)] - path[max(i-1,0)]).normalized()
        u = tangent.cross(normal).normalized()
        normal = u.cross(tangent)
        phase = tau * .115 * i
        loop = b.verts(center + (normal*cos(phase + tau*j/sides)
                                 + u*sin(phase + tau*j/sides))*width for j in range(sides))
        if not i:
            b.face(loop[::-1], hemp[1])
        else:
            b.connect(old, loop, [hemp[2 if j%2 else 3] for j in range(sides)])
        old = loop
    b.face(old, hemp[2])


def piling():
    b = Work("Mooring")
    colors = [rng.choice(oak[1:5]) for _ in range(12)]
    low = edge_ring(b, z*(-.55), .147)
    b.face(low[::-1], tar[0])
    for h, r, hue in [(-.22,.146,tar[1]), (-.18,.148,tar[2]), (.137,.141,colors),
                      (.37,.136,colors), (.457,.14,colors), (.482,.129,oak[5])]:
        rim = edge_ring(b,z*h,r)
        b.connect(low,rim,hue)
        low = rim
    # Off-center heartwood and curved growth rings are part of the cap.
    for i, r in enumerate([.109, .096, .086, .056, .049, .032]):
        p = z*.482 + axis(-.28)*(.133-r)*.137
        ring = edge_ring(b, p, r)
        b.connect(low, ring, oak_end[[2,1,3,2,1,3][i]])
        low = ring
    b.face(low, oak_end[1])
    for i in range(20):
        a = tau*(i+.67)/20
        v, d = axis(a), axis(a+pi/2)
        p = v * .141 + z * uniform(.01, .14)
        b.panel([p, p+d*.008+z*.041-v*.001, p+d*.005+z*uniform(.073,.155)-v*.003],
                oak[1] if i%3 else oak[5])
    collar(b,.321,.396,.151,iron)
    collar(b,-.093,-.027,.164,iron)
    for i in range(6):
        v = axis((i*2+.5)*tau/12)
        p = z*.359 + v*.144
        b.bore(p,p+v*.018,.022,brass[1],6,.019)
        b.bore(p+v*.018,p+v*.019,.014,brass[2],6)
    # Three continuous turns and the leading line through the last bight.
    rope = [axis(.47 + tau*3.06*i/78)*(.161 + .003*sin(i*.57))
            + z*(.077 + i*.00062*3) for i in range(79)]
    hawser(b, rope, .023)
    path = [axis(.27 + i*.047)*(.185+.013*cos(i*.42)) + z*(.16+.117*sin(i*.24))
            for i in range(14)]
    hawser(b,path,.018)
    b.finish()


def flower(b, o):
    # Curved upper and lower petal faces with a cream-colored midrib.
    for layer, (reach, rise, count) in enumerate([(.176,.071,10), (.113,.148,8), (.064,.168,6)]):
        for j in range(count):
            a = j*tau/count + layer*.41
            r, side = axis(a), axis(a+pi/2)
            center = o + r * .023
            rim = o + r * reach + z * (rise * uniform(.86, 1.06))
            mid = center.lerp(rim,.53) - z*.021 + r*.012
            width = side * (.049 - layer*.009)
            ridge = mid + z*.014 - r*.011
            base, l, tip, h, top, underside = b.verts([
                center,mid-width,rim,mid+width,ridge,mid-z*.007+r*.009])
            for i, (x, y) in enumerate([(base,l),(l,tip),(tip,h),(h,base)]):
                b.face([top,x,y],pink[4 if i in (1,2) else 2+min(layer,1)])
                b.face([underside,y,x],pink[1 if not layer else 2])
    b.bore(o, o + z*.109, .028, gold[1], 7, .041)
    for i in range(9):
        r = axis(i*tau/9)
        b.bore(o + z*.101, o + r*.051 + z*uniform(.142,.176), .014, gold[2], 5, .012)


def shield(b, center, radius, turn):
    def spot(t, distance):
        a = turn + t * 5.89
        lobe = .96 + sin(a*5)*.035 + sin(a*3)*.038
        height = .019 + radius*distance**3*(.053 + .039*sin(a*3.))
        return center + z*height + axis(a)*radius*distance*lobe
    mid = b.verts([spot(.5,0.)])[0]
    rays = 19
    for i in range(rays):
        t, u = i/rays, (i+1)/rays
        p,q = spot(t,.71), spot(u,.71)
        s,v = spot(t,1.), spot(u,1.)
        a,c,d,e = b.verts([p,q,s,v])
        b.face([mid,a,c],pad[4 if i%5==0 else 3])
        b.face([a,d,e,c],pad[2 if i%3 else 3])
        b.panel([s-z*.026,v-z*.026,v,s],pad[0])
        if i % 2:
            b.panel([spot(t,.08)+z*.002,spot(t,.87)+z*.002,
                     spot(t+.009,.48)+z*.003],pad[4])


def lilies():
    for title, blossom in [("Pads", False), ("Waterlily", True)]:
        b = Work(title)
        center = axis(1.06)*.115
        shield(b, center, .322, .1)
        shield(b, axis(-1.88)*.341 - z*.013, .18, -2.)
        if blossom:
            flower(b, center + z*.031 + axis(.29)*.039)
        b.finish()


def grooved_edge():
    b = Work("Fascia")
    # Cell-width oak stringer, two bands of dark tar just above water.
    b.box(0, 0, -.118, 1., .137, .227, oak[2])
    b.box(0, 0, -.198, .999, .149, .091, tar[2])
    b.box(0, 0, -.029, .999, .161, .035, oak[4])
    for x in [-.326, .326]:
        o = Vector((x,-.067,-.096))
        b.bore(o, o + Vector((0,-.023,0)), .046, iron[0], 8)
        b.bore(o + Vector((0,-.023,0)), o + Vector((0,-.031,0)), .032, iron[2], 6, .026)
    b.finish(.005)


def keeper():
    b = Work("Corner")
    b.box(.103,0,-.123,.028,.234,.242,iron[1])
    b.box(-.013,-.104,-.123,.208,.026,.242,iron[1])
    for face in [Vector((1.,0,0)), Vector((0,-1.,0))]:
        for h in [-.068,-.171]:
            o = face*.115 + z*h
            b.bore(o,o+face*.008,.026,brass[0],8)
            b.bore(o+face*.008,o+face*.015,.018,brass[2],6,.015)
    b.finish(.003)


def show(name, x, y, h, yaw=0, size=1):
    item = source.objects[name].copy()
    item.location = (x,y,h)
    item.rotation_euler.z = yaw
    item.scale = (size,)*3
    studio.objects.link(item)
    return item


def scenery(obj):
    source.objects.unlink(obj)
    studio.objects.link(obj)


def water():
    mat = swatches[paint("Lake | studio only","1B716E", .22)]
    tree = mat.node_tree
    surface = tree.nodes["Principled BSDF"]
    surface.inputs["IOR"].default_value = 1.333
    surface.inputs["Transmission Weight"].default_value = .29
    uv = tree.nodes.new("ShaderNodeTexCoord")
    noise = tree.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 2.6
    noise.inputs["Detail"].default_value = 3
    noise.inputs["Roughness"].default_value = .48
    bump = tree.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = .31
    bump.inputs["Distance"].default_value = .045
    tree.links.new(uv.outputs["Object"],noise.inputs["Vector"])
    tree.links.new(noise.outputs["Fac"],bump.inputs["Height"])
    tree.links.new(bump.outputs["Normal"],surface.inputs["Normal"])
    b = Work("Studio pool")
    b.panel([(-40,-40,-.231),(40,-40,-.231),(40,40,-.231),(-40,40,-.231)],"Lake | studio only")
    b.box(0,0,-.89,80,80,.17,paint("Tinted floor","226A64"))
    scenery(b.finish())


def compose():
    source.hide_render = True
    source.hide_viewport = True
    water()
    b = Work("Deck | studio only")
    b.box(-3, 0, -.097, 7.97, 3.92, .14, tar[0])
    for i in range(24):
        x = .827 - i/3
        hue = rng.randint(3,6)
        b.box(x,0,-.038,.317,4,.076,oak[hue])
        for k in range(5):
            y = uniform(-1.87,1.12)
            px = x + uniform(-.117,.117)
            b.panel([(px,y,.0004),(px+.008,y+.32,.0004),
                     (px-.004,y+uniform(.38,.85),.0004)],oak[hue-1])
        for y in [-1.72, 1.72]:
            b.bore((x,y,-.01), (x,y,.002), .022, iron[0], 7)
    scenery(b.finish(.009,2))
    for i in range(4):
        end = .068 if i in (0,3) else 0
        show("Fascia",.895,1.5-i+(-end if i==0 else end),0,pi/2).scale.x = 1-2*end
        for sign in [-1, 1]:
            trim = .068 if i==0 else 0
            show("Fascia",.50-i-trim,sign*1.895,0,pi if sign>0 else 0).scale.x = 1-2*trim
    show("Corner",.867,-1.867,0)
    show("Corner",.867,1.867,0,pi/2)
    for x in [.738,-2.754]:
        for y in [-1.737,1.737]:
            show("Mooring",x,y,0,uniform(0,tau))
    for x,y in [(1.68,-1.34),(2.03,-.6),(2.7,-.75),(1.89,1.14),
                (-1.07,-2.71),(-2.56,-3.02),(1.23,-2.98),(3.13,1.72)]:
        show("Waterlily",x,y,-.23,uniform(0,tau),uniform(.75,1.1))
    for x,y in [(-.36,-2.66),(1.9,-2.36),(1.46,-.64),(2.84,-.03),
                (2.91,1.09),(1.53,.76),(-1.9,-2.63),(-.46,2.52),(2.01,2.36)]:
        show("Pads",x,y,-.23,uniform(0,tau),uniform(.61,.86))
    data = bpy.data.cameras.new("Late light")
    cam = bpy.data.objects.new("Late light",data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (5.83,-8.3,4.2)
    focus = Vector((.69,-1.24,-.079))
    aim(cam, focus)
    data.lens = 79
    data.dof.use_dof = True
    data.dof.focus_distance = (cam.location - focus).length
    data.dof.aperture_fstop = 1.3
    scene.world = bpy.data.worlds.new("Open water")
    scene.world.color = (.24,.36,.51)
    light("Morning",(-4,-3,5), (0,0,0), (1,.73,.40), 545, 1.2)
    light("Lake reflection",(4,-4,3),(0,0,.11),(.48,.74,1), 274, 4.)
    light("Tree break",(0,6,6), (0,0,0),(1,.88,.63),360,3)
    preview("waterline",1260,756,18)


piling()
grooved_edge()
keeper()
lilies()
export(MODELS / "northstar_woodlands" / "waterline.glb")
compose()
