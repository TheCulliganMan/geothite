"""Northstar stage artwork. Run with Blender 4.5 from the repository root.

blender -b --factory-startup --python tools/build-northstar-stages.py -- fieldhouse
blender -b --factory-startup --python tools/build-northstar-stages.py -- iron-gallery

X is camera right, Y recedes from the court, Z is height. The battle adapter
rotates these axes into its world. Lights and the review camera are excluded.
"""
import math
import random
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, paint, preview, ramp, swatches

NAME = sys.argv[sys.argv.index("--") + 1]
scene, stage, studio = begin(NAME)
rng = random.Random(7529)
uniform = rng.uniform


def star(b, x, y, z, height, gold, shadow):
    # A pressed four-point star. Alternating faces meet on a folded ridge.
    for i in range(4):
        angle = i * pi/2
        r = height * (0.8 if i % 2 == 0 else 1)
        tip = (x + r * cos(angle), y, z + r * sin(angle))
        center = (x, y - height * 0.19, z)
        for side in (-1, 1):
            a = angle + side * pi / 4
            shoulder = (x + height * 0.26 * cos(a), y, z + height * 0.26 * sin(a))
            points = [center, tip, shoulder]
            b.panel(points if side == 1 else points[::-1], gold if side == 1 else shadow)


def court():
    maple = ramp("Quarter-sawn maple", "AB7751 B3815C BA875F B98457 B58358 AE7A51 BF8E65", .41)
    dark = ramp("Walnut end grain", "654332 543629 614336 603A2D", .56)
    paint("Routed joint", "52372A", .69)
    paint("Court teal", "185965", .38)
    paint("Court cream", "FBE5AE", .39)
    paint("Court red", "923532", .42)
    boards = Work("Maple sprung court")
    boards.box(0, 0, -.039, 50, 50, .202, "Routed joint")
    for j in range(-49, 49):
        y = (j + .5) * .29
        x = -17 + uniform(-3.7, 0)
        while x < 17:
            length = uniform(2.4, 4.15)
            tone = rng.choice(maple if abs(y) < 6 and abs(x + length*.5) < 11 else dark)
            boards.box(x + length*.5, y, .065, length - .008, .283, .01, tone)
            x += length
    boards.finish()
    # The centre stays at the original contact height. Staggered ring
    # radii keep the northern star clear of the four encounter stations.
    inlay = Work("Painted court boundaries")
    for r1, r2, mat in [(5.3, 5.57, "Court teal"), (5.2, 5.29, "Court cream"),
                        (5.084, 5.13, "Court red"), (1.59, 1.64, "Court teal"),
                        (1.47, 1.5, "Court cream")]:
        for i in range(144):
            a, b = i * tau / 144, (i + 1) * tau / 144
            inlay.panel([(r * cos(t), r * sin(t), .073)
                         for r, t in [(r1, a), (r2, a), (r2, b), (r1, b)]], mat)
    for side in (-1, 1):
        for r in (5.77, 5.91):
            inlay.box(0, side*r, .071, 29, .048, .004, "Court cream")
        for index in range(12):
            u = (index + .5) * pi / 12
            inlay.box(5.435 * cos(u), side * 5.435 * sin(u), .074,
                      .14, .058, .002, "Court cream", side*u)
    inlay.finish()


def fieldhouse():
    court()
    enamel = paint("Lake enamel", "194253", .25, .19)
    iron = paint("Gunmetal", "16232D", .47, .55)
    iron_lit = paint("Blue steel", "476477", .39, .68)
    copper = paint("Burnished brass", "BF8147", .33, .66)
    gold = paint("Polished edges", "F2BA64", .28, .57)
    white = paint("Porcelain", "EBDAB8", .34, .12)
    dark = paint("Recess", "0E1920")
    wainscot = paint("Walnut cladding", "593227", .53)
    wood = paint("Oak rail", "9A5330", .39)
    block = paint("Carved sandstone", "9B8364", .88)
    step = paint("Bluestone", "415567", .74)
    lamp = paint("Wired amber glass", "FFCB73", .26, 0, 1.75)
    glass = ramp("Ice blue clerestory", "5186A0 76ACBE 548EA9 87B9C4", .23, .16)
    cloth = ramp("Woven wool", "923B35 165F68 375480", .87)
    seats = ramp("Curved birch seats", "823B2F A74736 8F3829 913528", .42)
    oak = ramp("Gallery slats", "713C29 90492C 814124 854C32", .62)
    bay = .366
    r = 9.5
    half = math.tan(bay/2)
    for i in range(-4, 5):
        a = i * bay
        origin = (r*sin(a), r*cos(a), 0)
        wall = Work(f"Bay {i + 5} | masonry", origin, -a)
        width = 2 * r * half
        wall.box(0, .58, 4.2, width + .38, .64, 9, dark)
        wall.box(0, .08, 1.95, width + .27, .34, 4.1, step)
        wall.box(0, .03, 3.55, width + .13, .65, .28, block)
        wall.box(0, -.16, 3.39, width + .21, .32, .09, copper)
        wall.box(0, -.14, 3.76, width + .24, .30, .12, white)
        wall.box(0, -.07, 7.05, width + .34, .76, .41, wainscot)
        wall.box(0, -.21, 6.79, width + .28, .50, .13, gold)
        wall.box(0, .02, 7.97, width + .36, .51, 1.74, enamel)
        # Rusticated piers and imposts.
        x = -width/2
        wall.box(x, 0, 4.27, .38, .87, 8.56, iron)
        wall.box(x, -.42, 4.41, .22, .16, 6.8, enamel)
        for z in (.45, 1.17, 3.58, 5.37, 6.94):
            wall.box(x, -.085, z, .52, 1., .165, block)
            wall.box(x, -.11, z + .095, .55, 1.03, .044, copper)
        for k in (-1, 1):
            wall.box(x + k*.124, -.502, 4.17, .032, .067, 5.58, copper)
        wall.finish(.018)
        lights = Work(f"Bay {i+5} | fanlight", origin, -a)
        # Window segments sit behind the ribs so the fanlight has a deep reveal.
        for k in range(7):
            t = (k - 3) * .376
            height = 1.46 + math.sqrt(max(0, 1.32**2 - t**2))
            lights.box(t, .132, 3.81 + height*.5, .349, .09, height, glass[(k+i)%4])
            lights.box(t + .188, .022, 3.81 + height*.5, .035, .11, height + .02, iron)
        lights.arch(0, .22, 5.22, 1.53, .21, .42, wainscot, count=18)
        lights.arch(0, -.202, 5.22, 1.37, .043, .037, gold, count=24)
        lights.box(0, .0, 5.22, 2.68, .2, .091, iron)
        for k in range(1, 8):
            t = pi*k/8
            lights.bore((0, -.05, 5.22), (1.36*cos(t), -.05, 5.22 + 1.36*sin(t)), .029, iron, 6)
        for k in (-1, 1):
            lights.box(k*1.426, .035, 4.54, .275, .43, 1.57, wainscot)
            lights.box(k*1.337, -.21, 4.54, .055, .09, 1.54, copper)
        lights.finish()
        # Two low gallery tiers sit just above the board. Every third bay
        # is an aisle, with an inset double door behind the rail.
        terrace = Work(f"Bay {i+5} | seating", origin, -a)
        trim = Work(f"Bay {i+5} | stair rods", origin, -a)
        passage = i % 3 == 0
        if passage:
            terrace.box(0, -.128, 1.64, 2.38, .21, 3.20, dark)
            for k in (-1, 1):
                terrace.box(k*.519, -.26, 1.37, .986, .096, 2.61, enamel)
                for h in (.55, 2.10):
                    terrace.box(k*.521, -.32, h, .78, .06, .86, iron)
                    terrace.box(k*.521, -.36, h, .67, .057, .74, glass[0] if h > 1 else enamel)
                terrace.box(k*.47, -.40, 1.32, .87, .075, .067, copper)
                terrace.box(k*1.161, -.31, 1.41, .187, .29, 2.74, wood)
                for j in range(8):
                    y = -2.33 + j*.255
                    trim.box(k*1.268, y, .16+j*.158, .57, .264, .21, step)
                    trim.box(k*1.268, y-.127, .244+j*.158, .57, .038, .027, gold)
                trim.bore((k*1.023, -2.55, 1.02), (k*1.023, -.52, 2.15), .035, gold, 8)
                for y in (-2.5, -1.58, -.56):
                    trim.bore((k*1.023, y, .15), (k*1.023, y, 1.02+(y+2.55)*.56), .028, iron_lit, 7)
            terrace.box(0, -.33, 2.76, 2.63, .41, .18, wood)
            terrace.box(0, -.28, 3.004, 2.29, .20, .227, lamp)
            trim.bore((0, -.40, 2.94), (0, -.53, 2.94), .396, enamel, 20)
            trim.arch(0, -.534, 2.94, .392, .052, .03, gold, 0, tau, 24)
            star(trim, 0, -.567, 2.94, .302, white, gold)
        else:
            for j in range(4):
                y = -2.37 + .571*j
                height = .38*j + .61
                cols = 2*(r+y)*half
                terrace.box(0, y, height*.5, cols+.15, .59, height, step)
                terrace.box(0, y-.08, height-.055, cols+.11, .54, .077, wood)
                for k in range(5):
                    x = (k-2) * cols/5
                    shade = rng.choice(seats)
                    terrace.box(x, y, height+.10, .38, .13, .20, iron)
                    terrace.box(x, y-.079, height+.205, .425, .36, .069, shade)
                    terrace.box(x, y+.12, height+.365, .423, .062, .339, shade)
                    trim.box(x, y+.096, height+.549, .439, .066, .043, wood)
                    trim.box(x, y+.064, height+.476, .109, .011, .045, white)
            for k in range(14):
                terrace.box((k-6.5)*.226, -.21, 2.71, .19, .12, 1.27, oak[k%4])
            trim.box(0, -.35, 3.12, 3.12, .19, .082, copper)
        terrace.finish(.014)
        trim.finish()
        # Segmented, curved kickboards. The near edge carries a brass
        # pinstripe and backlit transom. The corners meet on exact mitres.
        boards = Work(f"Bay {i+5} | boards", origin, -a)
        for y, height, z, depth, mat in [
                (-2.89, .18, .14, .43, iron), (-2.89, .82, .63, .33, enamel),
                (-3.056, .062, .32, .027, gold), (-3.057, .029, .429, .027, copper),
                (-2.92, .088, .98, .39, white), (-2.919, .094, 1.064, .435, wood),
                (-3.133, .033, 1.038, .027, lamp)]:
            w = (r+y)*half
            boards.box(0, y, z, 2*w + .046, depth, height, mat)
        for k in range(-3, 4):
            boards.box(k*.331, -3.063, .675, .245, .044, .35, iron)
            boards.box(k*.331, -3.094, .672, .209, .023, .30, enamel)
        for k in (-1, 1):
            boards.box(k*1.138, -3.076, .64, .093, .125, .758, copper)
        boards.bore((0, -3.10, .68), (0, -3.171, .68), .269, iron, 16)
        boards.arch(0, -3.175, .68, .25, .024, .007, gold, 0, tau, 16)
        star(boards, 0, -3.19, .68, .205, white, gold)
        boards.finish(.007)
        # Wall pennants have a bowed fabric surface and unequal cut tails.
        flags = Work(f"Bay {i+5} | sewn pennants", origin, -a)
        for side in (-1, 1):
            x = side*1.084
            flags.bore((x-.43, -.61, 5.57), (x+.43, -.61, 5.57), .033, gold, 8)
            for k in range(8):
                def strip(j, t):
                    dx = (j-4)*.073
                    return (x+dx, -.605 - .03*sin(j*1.62 + i) - t*.085,
                            5.54 - t*(2.97 + abs(dx)))
                for top, bottom, ink in [(0, .08, gold), (.08, .81, cloth[(i+side)%3]),
                                         (.81, .84, white), (.84, .891, copper),
                                         (.891, 1, cloth[(i+side)%3])]:
                    flags.panel([strip(k, bottom), strip(k+1, bottom),
                                 strip(k+1, top), strip(k, top)], ink)
            star(flags, x, -.729, 4.52, .302, white, gold)
        flags.finish()




def cave_vertex(x, y):
    edge = 5.3 + .48*sin(x*.72+y*.16) + .24*cos(y*1.19)
    away = min(1., max(0., (math.hypot(x, y) - edge) / 2.4))
    wave = .48*sin(x*.61+y*.28) + .26*cos(y*.86-x*.39) + .16*sin(x*1.41+y*1.22)
    return .07 + away * (wave * .36 + min(1., max(0., y*.08)) * 1.28)


def terrain(x, y):
    # Interpolate on the same SW-NE diagonal as the runtime triangle list.
    i, j = math.floor(x), math.floor(y)
    u, v = x - i, y - j
    a, b = cave_vertex(i, j), cave_vertex(i+1, j+1)
    if u >= v:
        return a * (1-u) + b * v + cave_vertex(i+1, j) * (u-v)
    return a * (1-v) + b * u + cave_vertex(i, j+1) * (v-u)


def preview_slate():
    vertices = [(x, y, cave_vertex(x, y))
                for y in range(-26, 35) for x in range(-30, 31)]
    faces = []
    for row in range(60):
        for col in range(60):
            i = row*61 + col
            faces.extend([(i, i+1, i+62), (i, i+62, i+61)])
    mesh = bpy.data.meshes.new("Review floor | runtime lattice")
    mesh.from_pydata(vertices, [], faces)
    uv = mesh.uv_layers.new()
    for i, loop in enumerate(mesh.loops):
        x, y, z = vertices[loop.vertex_index]
        # Project onto the runtime lattice and use its ground_uv distortion.
        x, y = x * 1.000264, y * 1.000264
        u = x + .71 * sin(.18 * x + .21 * y) + .24 * cos(.45 * y - .27 * x)
        v = y + .64 * cos(.26 * x - .15 * y) + .27 * sin(.39 * y + .31 * x)
        uv.data[i].uv = (u / 4.8, 1 - v / 4.8)
    for poly in mesh.polygons:
        poly.use_smooth = True
    mesh.update()
    base = bpy.data.objects.new("Review floor", mesh)
    studio.objects.link(base)
    mat = swatches[paint("Slate | review only", "826D68", .56)]
    mesh.materials.append(mat)
    tree = mat.node_tree
    bsdf = tree.nodes["Principled BSDF"]

    def texture(suffix):
        image = bpy.data.images.load(str(ROOT / "assets" / "terrain" / "battle" /
                                         f"slate-{suffix}.png"))
        image.filepath = "//../../assets/terrain/battle/slate-" + suffix + ".png"
        if suffix != "albedo":
            image.colorspace_settings.name = "Non-Color"
        sampler = tree.nodes.new("ShaderNodeTexImage")
        sampler.image = image
        return sampler.outputs["Color"]

    mul = tree.nodes.new("ShaderNodeMixRGB")
    mul.blend_type = "MULTIPLY"
    mul.inputs[0].default_value = 1
    mul.inputs[1].default_value = (.28, .25, .23, 1)
    tree.links.new(texture("albedo"), mul.inputs[2])
    tree.links.new(mul.outputs["Color"], bsdf.inputs["Base Color"])
    normal = tree.nodes.new("ShaderNodeNormalMap")
    tree.links.new(texture("normal"), normal.inputs["Color"])
    tree.links.new(normal.outputs["Normal"], bsdf.inputs["Normal"])
    packed = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(texture("roughness"), packed.inputs[0])
    tree.links.new(packed.outputs[1], bsdf.inputs["Roughness"])


def gallery():
    # Low volcanic shelves, angular iron formation and a roof split by a narrow
    # opening. The rust seams follow the same fold across neighbouring faces.
    cold = ramp("Banded gneiss", "343D52 485065 445066 3C4B61 516079 566780", .74)
    warm = ramp("Oxide layer", "815047 754947 906158 72504A 895A4D", .63, .14)
    teal = ramp("Chlorite", "285560 2C6770 315565 436D78", .47)
    slate = ramp("Scree", "526074 4C556F 414962 6C6D7E 6D686E 6B5E60", .74)
    shadow = ramp("Deep slate", "152234 1D2A42 253147 212E44 1A263E", .75)
    mica = ramp("Mica", "A08980 BFA493 88777A E1B57A", .35, .48)
    vein = ramp("Copper", "904933 A75B38 C87B4F 915035", .32, .45)
    beryl = ramp("Beryl", "2C7182 539CAA 338491 5FAFAC 2F7588 7EC4BF", .23, .29)
    glow = paint("Luminous inclusions", "72DED1", .23, .05, .53)
    frost = paint("Pale calcite", "CDF7E8", .29, .11, .26)



    def shard(work, x, y, bottom, r, height, colors, lean, crystal=False):
        n = rng.choice([5, 6, 7]) if not crystal else 6
        a = uniform(0, pi)
        foot = []
        for j in range(n):
            t = a + (j + uniform(-.13, .13))*tau/n
            radius = r*uniform(.91, 1.09)
            foot.append((cos(t)*radius, sin(t)*radius, uniform(-1, 1)))
        crest = uniform(-.23, .23)
        long = uniform(.64, .98)
        ylean = uniform(-.18, .18)
        rings = []
        for level, spread in [(-.12, .86), (.24, 1.), (.79, .83), (.92, .61 if not crystal else .43)]:
            ring = []
            for dx, dy, noise in foot:
                slope = crest*dx + .12*dy + noise*.093*min(height, r*1.7)
                yy = y + dy*spread*long + level*ylean*height
                xx = x + dx*spread + lean*height*level
                zz = bottom + level*height + (slope if level > 0 else 0)
                ring.append((xx, yy, zz))
            rings.append(work.verts(ring))
        work.face(rings[0][::-1], colors[0])
        for index in range(3):
            ink = [rng.choice(colors) for _ in range(n)]
            if crystal:
                ink = [rng.choice(beryl[index:] if index < 2 else [glow, beryl[4], beryl[5]])
                       for _ in range(n)]
            work.connect(rings[index], rings[index+1], ink)
        if crystal:
            tip = work.verts([(x + lean*height, y + ylean*height,
                               bottom + height*1.06)])[0]
            for k in range(n):
                work.face([rings[-1][k-1], rings[-1][k], tip],
                          rng.choice([frost, glow, beryl[5]]))
        else:
            work.face(rings[-1], rng.choice(colors[1:]))

    def folded_shelf(work, x, y, z, w, depth, h, turn, shear, shades, seam):
        # Broken planes separated by a thin oxide contact. Different cut angles
        # above and below each vein pick up the key light across the whole wall.
        corners = [(-.5,-.22),(-.38,-.50),(.22,-.52),(.47,-.33),
                   (.54,.14),(.28,.46),(-.32,.51),(-.52,.27)]
        rim = []
        for u, v in corners:
            u += uniform(-.065, .065)
            v += uniform(-.08, .08)
            dx = w*u*cos(turn) - depth*v*sin(turn)
            dy = w*u*sin(turn) + depth*v*cos(turn)
            rim.append((dx, dy, .15*dx + .10*dy + uniform(-.09, .09)))
        line = uniform(.37, .73)
        steps = [(-.13,.89), (.06,1), (line,.95), (line+.041,.947), (.925,.91), (1,.78)]
        if seam is None:
            steps = [(-.13,.89), (.06,1), (.925,.91), (1,.78)]
        rings = []
        face_colors = [rng.choice(shades) for _ in corners]
        for j, (t, radius) in enumerate(steps):
            level = []
            for dx, dy, relief in rim:
                fold = .22 * sin((x + dx)*.73 + (y+dy)*.44) + .14*sin((y+dy)*1.3)
                level.append((x + dx*radius + shear*t, y + dy*radius + t*.08,
                              z + h*t + relief + fold))
            ring = work.verts(level)
            if rings:
                paint_course = face_colors if j not in (1, len(steps)-1) else [
                    rng.choice(shades) for _ in corners]
                if j == 3 and seam:
                    paint_course = [rng.choice(seam) for _ in corners]
                work.connect(rings[-1], ring, paint_course)
            rings.append(ring)
        work.face(rings[0][::-1], shades[0])
        work.face(rings[-1], rng.choice(shades[1:]))

    # Long receding neck of the passage and receding roof silhouettes.
    distance = Work("Deep passage")
    for layer in range(3):
        for j in range(16):
            x = (j-7.5)*2.12
            y = 16 + layer*4.4 + uniform(-1., 1.)
            h = 4.4 + layer*3.2 + abs(x-2)*.41 + uniform(-1.1, 2.5)
            shard(distance, x, y, -2, uniform(1.6, 2.9), h, shadow, .03*sin(j*2.4))
    distance.finish()
    for side in (-1, 1):
        ridge = Work(("West" if side < 0 else "East") + " folded basalt")
        for i in range(9):
            x = 1.4 + side*(3.42 + 1.98*i)
            y = 11.25 - .73*min(i, 6) + uniform(-.32, .4)
            base = -1.53
            skew = uniform(-.38, .38)
            limb = uniform(-.4, .4)
            for level in range(7):
                height = uniform(1.15, 2.46)
                shift = -side*.25 * max(0, level-2)
                wx = x + shift + uniform(-.43, .43)
                wy = y + uniform(-.52, .25)
                tones = [shadow, cold, warm, cold, cold, cold, shadow][level]
                seam = vein if level in (1, 2) else mica if level == 3 else None
                folded_shelf(ridge, wx, wy, base, uniform(2.73, 4.28),
                             uniform(2.40, 4.04), height, limb, skew, tones, seam)
                base += height * .84
        ridge.finish(.022)
        columns = Work(("West" if side < 0 else "East") + " jointing")
        for i in range(42):
            x = 1.3 + side*uniform(2.26, 13.86)
            y = max(5.3, 9.37 - .37*abs(x) + uniform(-.48, 1.33))
            footing = terrain(x, y)-.43
            h = uniform(.91, 3.51) + max(0, abs(x)-6)*.315
            stone = rng.choice([cold, cold, shadow, warm, cold, shadow])
            shard(columns, x, y, footing, uniform(.37, .98), h, stone,
                  -side*uniform(.02, .24))
        columns.finish(.012)
    arch = Work("Undercut roof and pillars")
    for j in range(8):
        x = -4 + j*1.53
        z = 4.55 - .15*abs(x-1.2)**1.54
        folded_shelf(arch, x, 11.4, z, 3, 3.9, uniform(3.5, 6.0),
                     sin(j)*.38, -.31, shadow, None)
    for i in range(17):
        x = uniform(-2.16, 5.19)
        h = uniform(.32, 1.38)
        top = 5.01 - .15*abs(x-1.2)**1.54
        y = uniform(9.3, 11.8)
        arch.bore((x+.03, y, top-h), (x, y, top+.69), .026, rng.choice(cold), 6, uniform(.13,.34))
    arch.finish(.016)
    apron = Work("Broken foot of the escarpment")
    for i in range(108):
        x = uniform(-14., 14.)
        y = max(4.73, 8.93 - .301*abs(x) + uniform(-.68, .85))
        height = uniform(.26, 1.10)
        depth = terrain(x, y)
        if y < 6 and abs(x) < 4.85:
            continue
        folded_shelf(apron, x, y, depth-.37, uniform(.81, 2.45),
                     uniform(.75, 1.36), height, uniform(-.6, .65), .16,
                     rng.choice([slate, cold, cold, warm, shadow, teal]), None)
    apron.finish()
    gravel = Work("Shale and copper fragments")
    for i in range(340):
        x = uniform(-10.56, 10.37)
        y = uniform(5.33, 8.11) - abs(x)*.19
        radius = math.hypot(x,y)
        if radius < 5.73:
            continue
        r = uniform(.048,.28) * min(1., (radius - 5.42)/2)
        z = terrain(x, y) - .072
        shard(gravel, x, y, z, r, .08+r*uniform(.35,1.45),
              rng.choice([cold, slate, warm, teal, slate, slate, slate, vein]), .11)
    gravel.finish()
    for number, (x, y, height, count) in enumerate([
            (-8.74, 4.54, 1.54, 14), (-5.4, 6.36, 1.31, 11),
            (-2.53, 7.70, .86, 8), (-.37, 11.25, 1.2, 8),
            (3.94, 7.08, 1.15, 9), (6.78, 5.79, 1.77, 16),
            (8.67, 4.52, .82, 9), (10.98, 4.30, 2.80, 15)]):
        cluster = Work(f"Pegmatite pocket {number+1}")
        for j in range(count):
            dx = uniform(-.61, .61)
            dy = uniform(-.4, .47)
            h = height * uniform(.53, 1.34) * (1.1-.75*abs(dx))
            shard(cluster, x+dx, y+dy, terrain(x+dx, y+dy)-.18,
                  uniform(.073, .159)*height, h, beryl, dx*.78, crystal=True)
        cluster.finish()


def deliver():
    export(MODELS / "northstar_stages" / (NAME + ".glb"))
    # Composition at the same elevation and vertical angle as a battle camera.
    cam_data = bpy.data.cameras.new("Three-quarter court")
    cam_data.sensor_fit = "VERTICAL"
    cam_data.angle = .58
    cam = bpy.data.objects.new("Three-quarter court", cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (0, -14, 6.3)
    aim(cam, (0, 0, .80))
    world = bpy.data.worlds.new("Northstar")
    scene.world = world
    if NAME == "fieldhouse":
        world.color = (.105, .143, .19)
        light("Late sun", (-9, -6, 11), (1, 2, 0), (1, .81, .57), 2370, 6)
        light("Clerestory", (1, 5, 8), (0, 0, 0), (.55, .82, 1), 1620, 7)
        light("Rim", (10, -2, 6), (0, 4, 1), (1, .77, .55), 1500, 4)
    else:
        world.color = (.10, .13, .19)
        light("Mouth of cave", (-7, -3, 10), (1, 3, 0), (1, .73, .49), 2110, 5)
        light("Waterlight", (7, -7, 9), (4, 3, 1), (.44, .78, 1), 1450, 5)
        light("Crevice", (2, 11, 4), (0, 6, 1), (.18, .72, 1), 1080, 3)
        preview_slate()
    preview(NAME)


if NAME == "fieldhouse":
    fieldhouse()
elif NAME == "iron-gallery":
    gallery()
else:
    raise ValueError(NAME)
deliver()
