"""Three original route entrances. The same support curve runs through all three."""
from math import pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import (
    MODELS, Work, aim, bead, begin, blade, export, light, paint, preview, ray, reference_meshes,
)
from northstar_karst import X, Y, Z, RockPaint, crag, joint, lamp

scene,source,studio = begin("Northstar · road cuts")
rng = Random(6751)
c = RockPaint()
# The game scales the crown to the actual headroom in the finished ridge.
H = 3.3
A = H*.68/.9
B = H*.84/.9
arch = [(-.85,0.),(-.85,A),(-.476,B),(0.,H),(.476,B),(.85,A),(.85,0.)]


def stone(b,path,front,depth,ink):
    # A broken plane between the lining ring and its exposed fracture.
    center = sum((Vector((x,0,z)) for x,z in path),Vector())/len(path)
    def ring(at,scale):
        return b.verts([center+(Vector((x,0,z))-center)*scale+Y*at for x,z in path])
    rear = ring(depth,.972)
    arris = ring(front+.066,1.)
    nose = ring(front,.893)
    b.face(rear[::-1],ink[1])
    b.connect(rear,arris,[ink[rng.randrange(1,4)] for _ in path])
    b.connect(arris,nose,[ink[rng.randrange(3,7)] for _ in path])
    b.face(nose,ink[rng.randrange(3,6)])


def segment(b,p,q,outer1,outer2,ink,front,depth):
    a,d = Vector(p),Vector(q)
    l,r = Vector(outer1),Vector(outer2)
    stone(b,[a.lerp(d,.007), a.lerp(d,.993), l.lerp(r,.993), l.lerp(r,.007)],front,depth,ink)


def hanging(b,p,n,size,side):
    start = Vector(p)
    for j in range(n):
        length = size*rng.uniform(.51,1.23)
        start1 = start+X*((j-n*.5)*.106)
        span = Vector((rng.uniform(-.31,.31),rng.uniform(-.04,.04),-length))
        a = start1
        for i in range(5):
            t = (i+1)/5
            d = start1+span*t-Y*.059*sin(2*t)+X*.088*sin(j*.81+t*3.2)
            b.bore(a,d,.019,c.foliage[1],4,.016)
            sign = side*(-1 if (j+i)%2 else 1)
            blade(b,d,Vector((sign*rng.uniform(.081,.161),-.09,-.166)),
                  Y*.013+X*.064,Z*.017,c.foliage[1:4] if i%2 else c.foliage[2:5],True)
            if (i+j)%4 == 0:
                bead(b,d,-Z*.09,.057,c.gold[3:5],5)
            a = d


def sprig(b,p,s):
    for j in range(8):
        v = ray(j*2.41)
        blade(b,p-Z*.017,(v*(.91-j*.052)+Z*(.48+j*.075))*s,
              Z.cross(v)*.169*s,Z*.26*s,c.foliage[j%2+1:j%2+4],j%3!=0)


def lining(b,ink):
    for i,depth in enumerate((.584,1.231,1.76)):
        band = [c.slate[0],ink[0],ink[0],ink[0],ink[1],ink[1],ink[2]]
        for k,(a,v) in enumerate(zip(arch,arch[1:])):
            outer = [(-1.,0.),(-1.03,A+.033),(-.56,B+.122),(0.,H+.16),
                     (.56,B+.122),(1.03,A+.033),(1.,0.)]
            def inset(point):
                return (point[0]*(.972-i*.084),point[1]*(.978-i*.06))
            segment(b,inset(a),inset(v),outer[k],outer[k+1],band,depth,depth+.116)
    for i in range(5):
        z = .031-i*.004
        for j in range(2):
            # Only the last course rises slightly above the flat threshold.
            crag(b,rng,(-.37+.74*j,.132+i*.32,.001),(.411,.201,z),ink,
                 rng.uniform(-.12,.12),7,rough=.059)


def grotto(name,limestone):
    b = Work(name)
    main = c.drift if limestone else c.granite
    alt = c.bluff if limestone else c.slate
    lining(b,alt)
    # Broken, interlocking courses. Bedding runs through each joint and
    # continues horizontally along the Driftless slope.
    for sign in [-1,1]:
        heights = ([.0,.47,.753,1.35,1.616,2.022,2.495] if limestone else
                   [.0,.84,1.294,2.08,2.495])
        if sign>0:
            heights = [h+.102*sin(h*3.6) if k not in (0,len(heights)-1) else h
                       for k,h in enumerate(heights)]
        x = .853*sign
        width = 1.599
        for i,(a,d) in enumerate(zip(heights,heights[1:])):
            upper = rng.uniform(1.273,1.627)
            if i==len(heights)-2:
                upper = 1.37
            p = [(x,a),(x,d),(sign*upper, d+.073*sin(4*d)),
                 (sign*width, a+.062*sin(4*a))]
            ink = main if i%3 else alt
            stone(b,p if sign<0 else p[::-1],rng.uniform(-.253,-.133),.34,ink)
            width = upper
            if i in (0,1,3):
                crag(b,rng,(1.29*sign,-.126,a+.018),
                     (.392,.156,d-a+.043),ink,sign*.238,7,
                     (.10*sign,.018),.18,.128)
        for j in range(4):
            top = crag(b,rng,((1.06+j*.143)*sign,-.158,-.04),
                       (.22+j*.04,.21,.256+rng.random()*.275),main if j%2 else alt,
                       j*.39,7,(.094*sign,-.085))
            if limestone and j==2:
                sprig(b,top,.34)
    exterior = [(-1.37,A),(-.785,B+.363),(.018,H+.391),
                (.823,B+.329),(1.37,A)]
    for i in range(4):
        a,d = Vector(arch[i+1]),Vector(arch[i+2])
        p,q = Vector(exterior[i]),Vector(exterior[i+1])
        n = [2,1,2,2][i] if limestone else [1,2,1,1][i]
        for k in range(n):
            segment(b,a.lerp(d,k/n),a.lerp(d,(k+1)/n),p.lerp(q,k/n),
                    p.lerp(q,(k+1)/n),main if (i+k)%2 else alt,
                    -.166-.13*rng.random(),.36)
    for j in range(5):
        x = (j-2)*.583
        z = 3.479-.154*x*x
        top = crag(b,rng,(x,-.06,z-.112),(.671,.286,.204+rng.random()*.129),
                   main if j%2 else alt,.01,8,(-.098*x,.078),.127,.169)
        if j in (1,4):
            sprig(b,top,.284 if limestone else .234)
    if limestone:
        hanging(b,(-1.167,-.321,3.37),4,.808,1)
        hanging(b,(1.247,-.33,3.33),3,.546,-1)
        hanging(b,(-1.18,-.366,1.495),2,.476,1)
        sprig(b,Vector((1.339,-.196,2.055)),.217)
    else:
        for j in range(10):
            x = rng.choice((1.,-1.))*rng.uniform(.928,1.36)
            top = crag(b,rng,(x,-.185,1.67+.29*sin(x*7.71)),
                       (.19,.128,.214),c.slate,.4*j,6,(.062,.07),.162)
    b.finish()


def frozen():
    b = Work("Frost")
    for j in range(6):
        x = (j-2.5)*.491
        z = 3.59-.151*x*x
        crag(b,rng,(x,-.073,z-.07),(.567,.349,.162),c.snow,.043,8,
             (-.19*x,.033),.12,.24)
    for sign in [-1,1]:
        for j in range(7):
            x = sign*(.871+j*.103)
            z = 3.55-.151*x*x
            h = rng.uniform(.204,.672)
            y = -.328+.063*sin(j*1.03)
            b.bore((x,y,z),(x+.039,y,z-h),rng.uniform(.036,.081),c.ice[3+j%3],5,.004)
        crag(b,rng,(1.353*sign,-.184,.141),(.471,.283,.204),c.snow,
             sign*.245,8,(-.07,.04),.12,.26)
    b.finish()


def adit():
    b = Work("Crib")
    lining(b,c.iron)
    for side in (-1,1):
        for i in range(5):
            d = crag(b,rng,(1.283*side,.07,.585*i-.061),
                     (.47,.316,.712), c.iron if i%2 else c.slate,
                     .06,7,(.185*side,.07),.156)
        x = 1.01*side
        b.box(x,-.179,1.35,.29,.258,2.694,c.wood[3])
        for j in range(3):
            b.box(x+(j-1)*.091,-.311,1.35,.079,.012,2.692,c.wood[3+j%2])
        for z,w in [(.174,.289),(.434,.103),(2.128,.184),(2.489,.287)]:
            b.box(x,-.196,z,.343,.31,w,c.steel[2])
            for u in [-.089,.089]:
                b.bore((x+u,-.33,z),(x+u,-.38,z),.047,c.gold[3],6,.039)
        for j in range(8):
            b.box(x+.41*side,-.119,.214+j*.374,.506,.245,.309,
                  c.wood[rng.randrange(2,6)])
        b.box(x+.39*side,-.251,1.42,.15,.096,2.82,c.steel[1])
        b.box(x,-.265,1.061,.308,.155,.294,c.steel[1])
        for dz in (-.047,.049):
            b.box(x,-.352,1.061+dz,.27,.017,.06,c.gold[4])
        joint(b,(.311*side,-.206,3.405),(x,-.206,2.507),.251,.248,c.wood[4])
        joint(b,(.311*side,-.339,3.405),(x,-.339,2.507),.063,.024,c.wood[5])
        b.box(.469*side,.938,.042,.078,1.841,.071,c.steel[4])
    for j in range(6):
        b.box(0,.133+j*.312,.026,1.549,.136,.036,c.wood[2+j%2])
    for z,color in [(3.53,c.wood[4]),(3.739,c.wood[3])]:
        b.box(0,-.121,z,3.385,.433,.201,color)
    for x in [-1.376,1.376,-.23,.23]:
        b.box(x,-.327,3.629,.161,.092,.443,c.steel[2])
        for z in [3.492,3.768]:
            b.bore((x,-.369,z),(x,-.396,z),.045,c.gold[3],6)
    for i in (-1,1):
        joint(b,(i*.58,-.162,3.338),(i*1.163,-.162,2.562),.157,.143,c.steel[2])
        b.bore((i*1.293,-.16,2.43),(i*1.293,-.571,2.43),.027,c.steel[3],6)
        lamp(b,(i*1.293,-.531,2.096),.612,c)
    b.finish(.008)


def study():
    source.hide_render = True
    source.hide_viewport = True
    refs = reference_meshes("strata",["LimestoneBench","LimestoneShingle","GlacialThrow",
                                        "ShieldGranite","JasperFold","IronFlake"])
    refs.update(reference_meshes("windfall",["ForestCap","WhiteSpruce","WhiteSpruceSnow"]))
    refs.update(reference_meshes("trail-plants",["Lupine","Fiddlehead","Columbine","Switchgrass"]))

    def instance(name,x,y,z,size=1.,yaw=0.):
        if name in refs:
            o = bpy.data.objects.new(name,refs[name])
        else:
            o = source.objects[name].copy()
        studio.objects.link(o)
        o.location = (x,y,z)
        o.scale = (size,)*3
        o.rotation_euler.z = yaw

    ground = Work("The road up")
    black = paint("Beyond", "080815")
    ground.box(0.,0.,-.22,38.,26.,.408,c.bluff[2])
    for j,(name,bank,last,slag,x) in enumerate([
            ("Hollow",c.bluff,"LimestoneBench","LimestoneShingle",-4.74),
            ("Crib",c.iron,"JasperFold","IronFlake",0.),
            ("Shield",c.slate,"ShieldGranite","GlacialThrow",4.74)]):
        instance(name,x,0.,0.)
        ground.box(x,2.02,2.,3.86,.108,4.31,black)
        if j==2:
            instance("Frost",x,0.,0.)
            ground.box(x+1.,0.,-.11,6.8,22.,.214,c.snow[3])
        if j==1:
            for sign in [-1,1]:
                wick = bpy.data.lights.new("Oil flame","POINT")
                wick.color = (1.,.391,.091)
                wick.shadow_soft_size = .22
                wick.energy = 26
                o = bpy.data.objects.new("Lantern",wick)
                studio.objects.link(o)
                o.location = (1.292*sign,-.703,2.11)
        for k in range(8):
            t = (k-3.5)*.699
            u = 3.35-.114*t*t
            top = crag(ground,rng,(x+t,.786,u),(.912,.652,rng.uniform(.71,1.344)),
                       bank,.054,8,(.081,.167))
            instance(last,top.x,top.y+.224,top.z-.133,rng.uniform(.61,1.014),k)
            instance("WhiteSpruceSnow" if j==2 else "WhiteSpruce",
                     x+t,1.83,top.z-.77,rng.uniform(1.23,3.),rng.random()*tau)
        for sign in [-1,1]:
            for k in range(6):
                dx = rng.uniform(1.86,2.276)
                crag(ground,rng,(x+dx*sign,.54,.718*k-.16),
                     (.91,.665,1.048),bank,k*.083,8,(-.046*sign,.15))
            instance(last,x+sign*2.126,-.213,-.06,1.069,.319*sign)
            instance(slag,x+sign*1.84,-.65,-.019,.636,.108*sign)
            if j==2:
                instance("WhiteSpruceSnow",x+sign*1.866,-.47,-.022,.775,.308*sign)
            for k in range(17):
                dx = rng.uniform(1.1,2.575)
                y = rng.uniform(-3.22,-.592)
                instance(slag,x+sign*dx,y,.004,rng.uniform(.043,.326),dx)
                if j!=2 and k%2:
                    flora = ["Fiddlehead","Lupine","Columbine","ForestCap"] if not j else [
                             "Switchgrass","WhiteSpruce","Switchgrass"]
                    instance(rng.choice(flora),x+dx*sign,y,.006,rng.uniform(.31,.823),k)
        for k in range(245):
            dx = rng.uniform(-2.456,2.456)
            r = rng.uniform(.048,.334)
            ink = c.bluff if j!=2 else (c.slate if abs(dx)<1.26 else c.snow)
            crag(ground,rng,(x+dx,rng.uniform(-4.6,-.154),-.064),
                 (r,r*.764,.076+r*.067),ink,k*.096,6)
    terrain = ground.finish()
    source.objects.unlink(terrain)
    studio.objects.link(terrain)
    cam_data = bpy.data.cameras.new("Road cuts")
    cam = bpy.data.objects.new("Road cuts",cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (1.18,-20.9,8.62)
    focus = Vector((0.,-.04,1.755))
    aim(cam,focus)
    cam_data.lens = 57
    scene.world = bpy.data.worlds.new("Hills")
    scene.world.color = (.192,.244,.343)
    light("Skylight",(6,-5,8),focus,(.58,.78,1.),985,6.)
    light("Low sun",(-7,-5,7),focus,(1.,.739,.47),1659,2.25)
    light("Front bounce",(-2,-7,3),focus,(.51,.694,1.),322,8.)
    light("Rim",(1,3,8),focus,(1.,.816,.524),1253,2.03)
    preview("thresholds",1472,720,14)


grotto("Hollow",True)
grotto("Shield",False)
adit()
frozen()
export(MODELS / "northstar_geology" / "thresholds.glb")
study()
