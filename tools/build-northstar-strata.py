"""Model the route escarpments and their smaller, wave-cut fragments in Blender."""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, blade, export, light, paint, preview, ramp, ray

scene, source, studio = begin("Northstar · exposed bedrock")
basalt = ramp("Blue black basalt", "182533 25374a 374f63 506579 647e8f 8da1ac")
lime = ramp("Limestone", "594538 816044 9e7656 b99367 d5b389 edcf9b fde3b2")
iron = ramp("Banded iron", "272b3c 39374a 614442 813f31 a34c35 bf6846 e39a62")
quartz = ramp("Milky quartz", "c3ac9f eddac1 fde7cb", .4)
granite = ramp("Pink granite", "453e4c 6f6166 866d70 9e807d bfa09c cfb7a8 e0cbb9")
mica = ramp("Mica", "2b2b39 51475a 837485", .35, .32)
leaf = ramp("Kinnikinnick", "283c32 546537 7c922e a0af3b")
moss = ramp("Lichen", "344439 5d6538 879244 abb14b dac65b bcc89a")
Z = Vector((0, 0, 1))
rng = Random(52043)


def ledge(b, center, span, angle, n, layers, lean=(0, 0), grade=(0, 0),
          scatter=.13, facets=None, crown=None, weather=0):
    """Break each joint once, then carry the break through a stack of beds."""
    axis = ray(angle)
    across = Z.cross(axis)
    rays = []
    for k in range(n):
        theta = tau * (k + rng.uniform(-scatter*.7, scatter*.7)) / n
        radius = rng.uniform(1 - scatter, 1 + .58*scatter)
        v = (axis * span[0] * cos(theta) + across * span[1] * sin(theta)) * radius
        v.z = v.x * grade[0] + v.y * grade[1]
        rays.append(v)
    cleft = []
    phase = 6*center[0]+8*center[1] + 3*layers[-1][0]
    if weather and cos(phase*1.74) > -.36:
        # A thin diagonal joint breaks the long, camera-facing wall.
        direction = ray(-pi/2 + sin(phase)*1.22)
        j = max(range(n), key=lambda t: direction.dot(rays[t]+rays[(t+1)%n]))
        a,c = rays[j], rays[(j+1)%n]
        t = .29+.47*rng.random()
        rays[j+1:j+1] = [a.lerp(c,t-.094), a.lerp(c,t)*(.83+.066*sin(phase)), a.lerp(c,t+.09)]
        cleft.append(j+1)
        cleft.append(j+2)
    point = Vector(center)
    skew = Vector((*lean, 0))
    for i, (z, scale, ink) in enumerate(layers):
        root = point + (Z + skew) * z
        if not weather and i == 0 and z < 0:
            ring = b.verts(root + scale*Vector((v.x,v.y,0.)) for v in rays)
        elif weather and i not in (0,len(layers)-1):
            lift = (z - layers[0][0]) / (layers[-1][0]-layers[0][0])
            course = []
            for j,v in enumerate(rays):
                w = v * (scale + weather*.065*sin(j*3.776+phase+z*9.))
                if cleft and cleft[0] <= j <= cleft[-1]+1:
                    w += (c-a)*(.181*lift-.035)*cos(phase)
                w.z += (weather * min(span) * .133 * sin(pi * lift) *
                        (sin(5.*v.x+2.4*v.y+phase)+.48*cos(9.*v.x-7.*v.y+z*2.)))
                course.append(root+w)
            ring = b.verts(course)
        else:
            ring = b.verts(root + scale*v for v in rays)
        if i:
            color = list(ink) if isinstance(ink, tuple) else ink
            if facets and i in facets:
                color = [rng.choice(facets[i]) for _ in rays]
            if cleft:
                if not isinstance(color,list):
                    color = [color for _ in rays]
                for j in cleft:
                    color[j] = layers[max(i-2,0)][2]
            b.connect(last, ring, color)
        else:
            b.face(ring[::-1], ink)
        last = ring
    b.face(last, crown or (ink[0] if isinstance(ink, tuple) else ink))
    if weather:
        # An eroded streak on a top plane, recessed in the unbroken slab.
        pigment = layers[-3][2]
        for j in range(4):
            u = ray(j*2.39996+angle+.93*phase) * min(span)*scale
            v = Z.cross(u)
            c = root + u * (0.14 if j==0 else .61)
            g = .26 if j==0 else .14
            p = [c-u*g, c-v*(g*.22), c+u*g*.32+v*.018, c+v*g*.3]
            for q in p:
                q.z = root.z+(q.x-root.x)*grade[0]+(q.y-root.y)*grade[1]+.002
            b.panel(p,pigment)
    return root


def lichen(b, origin, r, angle, grade, pale=False):
    """Curl the rim of a broken rosette above its flatter centre."""
    for j, (u, v, w) in enumerate([(.0, .0, 1.), (.85, .41, .61),
                                   (-.66, .68, .47), (.17, -.88, .35)]):
        pos = ray(angle) * u * r + ray(angle+pi/2) * v * r
        pos.z = pos.x*grade[0] + pos.y*grade[1] + .004 + j*.002
        pts = []
        for i in range(8):
            d = ray(i * tau / 8 + angle) * w * r * (1.04 if i%2 else .78)
            d.z = d.x*grade[0] + d.y*grade[1] + (.015 if i%2 else .004)*w
            pts.append(origin + pos + d)
        border = b.verts(pts)
        center, = b.verts([origin + pos])
        for i, a in enumerate(border):
            b.face([a, border[(i+1) % len(border)], center],
                   moss[5 if pale and i%3 else (2+j%2 if i%2 else 3+j%2)])


def tuft(b, root, size, theta):
    for j in range(6):
        d = ray(theta + j * 2.4)
        blade(b, root - Z * .012, (d * (.73 - j*.081) + Z*(.53+j*.09)) * size,
              Z.cross(d) * size * (.16 if j%2 else .11), Z * .27 * size,
              leaf[j%2:j%2+3], j%2 == 0)


def columns():
    # Tight joints with dark relief between columns. The two shoulders are
    # sheared back along the strike; the caps are chipped independently.
    b = Work("SplitBasalt")
    for i, (x, y, r, h) in enumerate([
            (-.21, .16, .42, 1.39), (.36, .31, .39, 1.10),
            (-.59, -.32, .35, .86), (-.02, -.39, .34, .69),
            (.54, -.18, .38, .51), (.27, -.64, .21, .24),
            (-.79, .01, .23, .43)]):
        grade = (-.19+.12*(i%3), -.16+.17*(i%2))
        top = ledge(b, (x,y,0), (r, r*.94), .39+i*.047, 6, [
            (-.23,1.07,basalt[0]), (.11,1.12,basalt[1]),
            (.37*h, .99,basalt[2]), (.49*h, .947,basalt[2]),
            (.504*h,.978,basalt[1]), (h-.064, .987,basalt[3]),
            (h-.026, .945,basalt[4]), (h,.83,basalt[5])],
            lean=(.088,.015), grade=grade, scatter=.067,
            facets={2:basalt[1:3], 5:basalt[2:4]}, crown=basalt[3+i%2],weather=.69)
        if i in (1,2,5):
            lichen(b,top+Vector((.16*r,.21*r, (.16*grade[0]+.21*grade[1])*r)),r*.29,i*1.8,grade,True)
        if i == 3:
            tuft(b,top + Vector((.01,.16,-.028)),.23,2.73)
    b.finish()
    b = Work("BasaltSkerries")
    for x, y, r, h in [(-.29,.04,.58,1.16),(.42,.18,.46,.77),(.25,-.43,.37,.36)]:
        ledge(b, (x,y,0), (r, .88*r), .061, 6, [
            (-.069,1.,basalt[0]),(.51*h,.983,basalt[2]),
            (.937*h,.94,basalt[3]),(h,.79,basalt[5])],
            lean=(.10,0), grade=(.077,.093), scatter=.06,
            facets={2:basalt[2:4]}, crown=basalt[4])
    b.finish()


def table():
    b = Work("LimestoneBench")
    grade = (-.083, .088)
    for i, (x,y,w,d,z,h) in enumerate([
            (0.,.0,.967,.709,-.253,.58),(-.13,.038,.826,.68,.23,.32),
            (-.334,.036,.623,.637,.45,.299),(.528,.171,.411,.562,.418,.274),
            (-.36,.045,.628,.676,.642,.277),(.514,.206,.392,.506,.638,.197),
            (-.256,.116,.683,.617,.866,.151),(-.536,-.55,.47,.327,-.156,.438),
            (.178,-.59,.38,.28,-.21,.376),(.72,-.403,.255,.295,-.199,.56)]):
        root = ledge(b, (x,y,z), (w,d), .02+.13*sin(i), 8, [
            (.0,.84,lime[0]),(.14*h,.96,lime[1]),(.61*h,1.,lime[3]),
            (.80*h,1.01,lime[4]),(h,.931,lime[5])],
            grade=grade, scatter=.12, facets={2:lime[2:5]}, crown=lime[5-i%2],weather=1.)
        if i in (5,6,7):
            lichen(b,root + Vector((-.21*w,-.16*d,.017*w-.014*d)), min(w,d)*.235,.62*i,grade)
        if i in (5,7):
            tuft(b,root + Vector((-.17,.06,.009)),.241,i)
    b.finish()
    b = Work("LimestoneShingle")
    for i, (x,y,r,h) in enumerate([(-.23,.15,.815,.57),(-.246,.21,.762,.84),
                                  (.48,-.33,.514,.414)]):
        low = .412 if i == 1 else -.085
        ledge(b,(x,y,0),(r,r*.741),.28,6,[
            (low,.925,lime[0]),(h-.16,1.,lime[2]),(h-.076,.985,lime[3]),(h,.93,lime[5])],
            grade=grade, crown=lime[4+i%2])
    b.finish()

def ferric():
    # Opposite faces of the fold expose red jasper separated by dark,
    # sometimes wafer-thin horizons of harder ore.
    b = Work("JasperFold")
    for i, (x,y,w,d,a,h) in enumerate([
            (-.323,.16,.535,.604,.214,1.127),(.45,.193,.395,.549,.083,.927),
            (.22,-.394,.536,.34,-.11,.586),(-.50,-.453,.383,.292,.20,.37),
            (.755,-.34,.22,.229,-.29,.27)]):
        grade = (-.48 if not i%2 else .31,.15)
        top = ledge(b,(x,y,0),(w,d),a,7,[
            (-.40,1.,iron[0]),(.12*h,1.08,iron[1]),
            (.34*h,1.019,iron[3]),(.39*h,1.01,iron[5]),
            (.55*h,.978,iron[4]),(.657*h,.946,iron[1] if i%3 else iron[2]),
            (.68*h,.929,iron[5]),(.71*h,.951,iron[1]),
            (.921*h,.878,iron[4]),(.972*h,.82,iron[5]),(h,.763,iron[6])],
            lean=(.063,.085),grade=grade,scatter=.147,
            facets={2:iron[2:4], 5:iron[:2], 8:iron[3:5]},crown=iron[2+i%2],weather=.95)
        if i in (1,3):
            lichen(b,top,w*.27,i,grade,True)
    b.finish()
    b = Work("IronFlake")
    for i,(x,y,w,d,h) in enumerate([(-.192,.063,.741,.652,1.032),(.526,-.272,.431,.474,.615)]):
        ledge(b,(x,y,0),(w,d),.47,6 if not i else 5,[
            (-.106,.97,iron[0]),(.421*h,1.,iron[3]),(.55*h,.967,iron[1]),
            (.60*h,.98,iron[6]),(.941*h,.86,iron[4]),(h,.763,iron[5])],
            grade=(-.28,.133),crown=iron[3])
    b.finish()


def erratic():
    b = Work("ShieldGranite")
    for i,(x,y,w,d,h) in enumerate([
            (-.19,.096,.832,.712,1.073),(.552,-.18,.404,.479,.64),
            (-.431,-.59,.474,.261,.333),(.136,-.628,.24,.251,.205)]):
        grade = (-.21, .16)
        top = ledge(b, (x,y,0),(w,d),.327+i*.16,9,[
            (-.35,.79,granite[0]),(.20*h,1.,granite[1]),
            (.47*h,1.04,granite[3]),(.63*h,.965,granite[3]),
            (.664*h,.94,quartz[1] if i==0 else granite[4]),
            (.834*h,.81,granite[4]),(.956*h,.552,granite[5]),
            (h,.322,granite[5])], lean=(-.051,.083), grade=grade,
            scatter=.113,facets={2:granite[1:3],5:granite[3:5],6:granite[4:6]},weather=.86)
        for j in range(4 if i<2 else 1):
            dd = ray(j*2.33) * w * .179
            dd.z = dd.x*grade[0] + dd.y*grade[1]
            if j == 0:
                lichen(b,top + dd,.103*d,.5,grade)
            else:
                ledge(b,top + dd,(.039*w, .023*d),j,5,[
                    (-.011,1.,mica[0]),(.004,.94,mica[2])],grade=grade,
                    crown=quartz[2] if j==1 else mica[1])
    b.finish()
    b = Work("GlacialThrow")
    for i,(x,y,w,d,h) in enumerate([(-.252,.105,.733,.72,.89),(.532,-.227,.469,.526,.514)]):
        ledge(b,(x,y,0),(w,d),.724,6 if not i else 5,[
            (-.089,.885,granite[1]),(.30*h,1.,granite[2]),
            (.61*h,.92,granite[3]),(.671*h,.886,quartz[1]),
            (.926*h,.607,granite[4]),(h,.308,granite[5])],
            grade=(.136,-.137),facets={4:granite[3:5]})
    b.finish()


def show(name, x, y, z, yaw, size):
    o = source.objects[name].copy()
    studio.objects.link(o)
    o.location = (x, y, z)
    o.rotation_euler.z = yaw
    o.scale = (size,)*3
    return o


def scenery(obj):
    source.objects.unlink(obj)
    studio.objects.link(obj)


def study():
    source.hide_render = True
    source.hide_viewport = True
    water = paint("Shallows", "3b797c", .18)
    floor = ramp("Gravel", "37414b 4e5353 595756 626156 867e67 868872")
    b = Work("Reflection pool")
    b.box(0,0,-.141,40,40,.219,water)
    b.box(0,5.26,-.53,36,10.,.98,floor[1])
    for i in range(740):
        x,y = rng.uniform(-7.,7.), rng.uniform(-3.83,5.)
        r = rng.uniform(.034,.38) * (.56 if y < .56 else 1.0)
        z = -.19-.044*cos(x*3.+y*4.) if y<-.54 else -.022
        ledge(b,(x,y,z),(r,r*.89),x,6,[(-.34,.94,floor[0]),
              (.047,1.,floor[1]),(.17*r+.055,.73,rng.choice(floor[1:5]))])
        if i%6==0 and y>-.23:
            tuft(b,Vector((x,y,.023)),rng.uniform(.112,.48),x)
    scenery(b.finish())
    for name, x,y,a,size in [
            ("LimestoneBench",-3.2,.65,.212,1.11),("LimestoneShingle",-3.06,-.55,-.42,.543),
            ("JasperFold",-1.03,.92,-.29,1.18),("IronFlake",-.85,-.52,-.131,.579),
            ("SplitBasalt",1.12,.75,.206,1.21),("BasaltSkerries",1.067,-.49,-.41,.594),
            ("ShieldGranite",3.18,.499,-.36,1.08),("GlacialThrow",3.20,-.674,.616,.462)]:
        show(name,x,y,0.,a,size)
    for i in range(41):
        x,y = rng.uniform(-6.,6.),rng.uniform(2.14,7.1)
        name = "LimestoneBench" if x<-1.83 else "JasperFold" if x<.0 else "SplitBasalt" if x<2.23 else "ShieldGranite"
        show(name,x,y,-.22,rng.uniform(-pi,pi),rng.uniform(.49,1.44))
    for j in range(49):
        x,y = rng.uniform(-5.63,5.66),rng.uniform(-2.88,-.8)
        name = ("GlacialThrow","BasaltSkerries","IronFlake","LimestoneShingle")[j%4]
        show(name,x,y,-.083,rng.uniform(-pi,pi),rng.uniform(.05,.214))
    cam_data = bpy.data.cameras.new("Strata")
    cam = bpy.data.objects.new("Strata",cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (1.46,-13.5,6.66)
    focus = Vector((.03,.38,.546))
    aim(cam,focus)
    cam_data.lens = 59
    cam_data.dof.use_dof = True
    cam_data.dof.focus_distance = (cam.location-Vector((0.,.05,.55))).length
    cam_data.dof.aperture_fstop = .8
    scene.world = bpy.data.worlds.new("Evening")
    scene.world.color = (.22,.30,.43)
    light("Skylight",(4,-4,7),focus,(.56,.78,1.),602,5.61)
    light("Low sun",(-6,-4,6),focus,(1.,.76,.5),1100,1.59)
    light("Rim",(1,4,5),focus,(1.,.81,.58),705,2.15)
    preview("strata",1424,716,14)


columns()
table()
ferric()
erratic()
export(MODELS / "northstar_geology" / "strata.glb")
study()
