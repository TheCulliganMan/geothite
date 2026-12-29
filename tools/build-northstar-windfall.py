"""Windfall, regrowth and winter forest-floor models for Northstar.

blender -b --factory-startup --python tools/build-northstar-windfall.py

The studio uses linked geometry at a common prototype radius. Each summer
and snow pair shares the same root and major branches.
"""
from math import sin, cos, pi, tau
from pathlib import Path
import random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import (
    MODELS, Botanical, Work, aim, bead, begin, blade, export, light, paint, preview, ramp,
    ray, stalk,
)

scene, source, studio = begin("After the wind")
zero = Vector((0,0,0))
X = Vector((1,0,0))
Y = Vector((0,1,0))
Z = Vector((0,0,1))

wood = ramp("Oak heart", "302128 4A3029 643F30 855634 A77445 CF9357 E8BA78")
paper = ramp("Birch", "41353B 625758 8B705D B89D7B D7C494 ECE5C5 FFF2D9")
moss = ramp("Cushion moss", "243737 324E30 566D2C 849634 A7B845 C5D95D")
fern = ramp("Lady fern", "163F3D 1B653F 398A49 76B347 B4DC51")
fir = ramp("White spruce", "112E30 17493C 206346 34805B 53A26B 99C265")
berry = ramp("Rose hips", "703128 BE3A24 E8542A F3832D")
gill = ramp("Bracket", "5B2E28 9D3E22 C76327 E69036 EDB462 F4DA95 F8E5BA")
birchcap = ramp("Snow", "768EAB A7C4DA CDE3EF E3F2F5 FFFCF3")
pebble = ramp("Lichen stone", "29323A 39464A 586161 788275 A9A786")
floor = ramp("Duff", "34342A 464029 5F562D 717134 8D8843 AFA458")
ink = paint("Decay", "281C27")


def swale(b, center, size, palette, n=7, smooth=True):
    """A low non-spherical mound; color falls away under the overhang."""
    center, size = Vector(center), Vector(size)
    first = len(b.polys)
    phase = center.x*11 + center.y*19
    rim = []
    for j in range(n):
        a = tau*j/n
        rim.append(ray(a)*size*(1+.09*sin(a*3+phase)+.05*cos(2*a)))
    rings = []
    for factor,h in ((.82,-.61),(1.,.04),(.64,.72)):
        rings.append(b.verts(center + v*factor + Z*size.z*(h+.08*sin(j*3.68+phase))
                             for j,v in enumerate(rim)))
    b.face(rings[0][::-1],palette[0])
    b.connect(rings[0],rings[1],palette[0])
    b.connect(rings[1],rings[2],palette[1])
    tip = b.verts([center + Z*size.z + rim[0]*.13])[0]
    for i in range(n):
        b.face([rings[2][i],rings[2][(i+1)%n],tip],palette[2])
    if smooth:
        b.polished.extend(range(first+1,len(b.polys)))


def endgrain(b, center, u, v, radius, count, phase, split=False):
    """A raised bark collar, sapwood, two fine annual rings and an open split."""
    normal = u.cross(v).normalized()
    offset = radius * (.082*u + .071*v)
    layers = []
    for scale,depth in ((1.,0.),(.88,.021),(.775,.027),(.74,.028),
                        (.53,.03),(.49,.031),(.18,.034)):
        ring = []
        for i in range(count):
            t = i*tau/count
            irregular = 1. + .045*sin(t*4+phase)+.021*cos(t*3)
            ring.append(center + (cos(t)*u+sin(t)*v)*scale*radius*irregular
                        + offset*(1-scale) + depth*radius*normal)
        layers.append(b.verts(ring))
    for a,c,shade in zip(layers,layers[1:],(1,6,4,5,3,5)):
        b.connect(a,c,wood[shade])
    b.face(layers[-1],wood[3])
    if split:
        root = center + normal*radius*.053
        b.panel([root + radius*(u*x+v*y) for x,y in
                [(.13,.13),(.68,.43),(.57,.47)]],ink)
        b.panel([root + radius*(u*x+v*y) for x,y in
                [(-.21,-.11),(-.78,-.31),(-.69,-.38)]],ink)


def brackets(b, p, direction, size, ice):
    """Fan-shaped bracket fungi with a terracotta core and pale new rim."""
    side = Z.cross(direction)
    for j, (reach, shift, lift) in enumerate(((1.,0.,0.),(.6,.61,.37),(.73,-.51,.6))):
        center = p + side*size*shift + Z*size*lift
        rings = []
        for r, h in ((.74,-.17),(1.,.012),(.93,.094),(.71,.19),(.39,.25)):
            surf = []
            for k in range(8):
                a = (k/7-.5)*pi*1.18
                scallop = 1.+.039*cos(a*8+j)
                offset = direction*cos(a) + side*.79*sin(a)
                surf.append(center + (offset*scallop*r + Z*(h-.067*cos(a*3))) * reach*size)
            rings.append(b.verts(surf))
        top = birchcap[2:] if ice else [gill[5],gill[3],gill[1]]
        b.face(rings[0][::-1],gill[5])
        for a,c,color in zip(rings,rings[1:],(gill[5],*top)):
            b.connect(a,c,color)
        b.face(rings[-1],birchcap[4] if ice else gill[0])


def tuft(b, p, size, count, phase, winter=False):
    for j in range(count):
        angle = j * 2.4 + phase
        reach = (.48+.14*sin(j*3.1+phase))*size
        step = ray(angle)*reach + Z*(.37+.25*cos(j*1.7))*size
        colors = wood[3:6] if winter else fern[1+(j%2):4+(j%2)]
        blade(b,p,step,ray(angle+pi/2)*.082*size,Z*size*.24,colors)


def windfall(ice):
    b = Botanical("PaperBirch" + ("Snow" if ice else ""))
    # The fallen bole is inclined to show the split end even at a long orbit.
    axis = Vector((1.,-.32,.039)).normalized()
    v = Z.cross(axis).normalized()
    w = axis.cross(v)
    mid = Vector((0,.075,.187))
    n = 14
    old = None
    for i,(s,r) in enumerate(((-.762,.192),(-.64,.191),(-.24,.175),(.08,.157),
                               (.51,.184),(.73,.193))):
        p = mid + axis*s + v*(.029*sin(4*s))
        ring = b.verts(p + (v*cos(tau*k/n)+w*sin(tau*k/n))*r *
                       (1+.045*sin(tau*k*4/n+.78)+.021*cos(tau*k*3/n))
                       for k in range(n))
        if not old:
            endgrain(b,p,-v,w,r,n,-.78)
        else:
            b.connect(old,ring,[paper[5 if k<7 else 3] for k in range(n)])
        old = ring
    endgrain(b,p,v,w,r,n,.78,True)
    # A rolled strip of paper bark catches the side light.
    for a,distance,width in ((1.98,-.59,.26),(2.56,-.11,.24),(1.18,.39,.18)):
        curve = []
        for i in range(5):
            t = i/4
            theta = a+.82*t
            d = v*cos(theta) + w*sin(theta)
            c = mid+axis*distance+d*(.189+.051*t*t)+v*.029*sin(4*distance)
            curve.append(b.verts([c-axis*.017*sin(i),c+axis*(width-.043*sin(i*2.3))]))
        backing = [b.verts([b.points[i]-Z*.006 for i in edge]) for edge in curve]
        for j,(a1,a2) in enumerate(zip(curve,curve[1:])):
            b.face([a1[0],a2[0],a2[1],a1[1]],paper[5+j%2])
            u1,u2 = backing[j],backing[j+1]
            b.face([u1[1],u2[1],u2[0],u1[0]],paper[2])
        b.face(curve[-1]+backing[-1][::-1],paper[3])
    r = random.Random(68)
    for i in range(38):
        s = r.uniform(-.69,.62)
        a = r.uniform(.1,3.68)
        normal = v*cos(a)+w*sin(a)
        p = mid+axis*s+v*.029*sin(4*s)+normal*(.175+.024*abs(s))
        along = axis*r.uniform(.021,.089)
        across = (w*cos(a)-v*sin(a))*r.uniform(.005,.019)
        b.panel([p-along,p+across,p+along,p-across],paper[0 if i%3 else 1])
    fork = mid-axis*.34
    h = fork+Z*.377-v*.117
    b.bore(fork,h,.076,paper[2],7,.051)
    b.bore(h-Z*.075,h+.097*Z+.072*axis,.039,wood[1],5,.021)
    b.bore(h,h+.071*Z-.067*axis,.046,paper[4],5,.028)
    brackets(b,mid+axis*.36-.12*v,.97*-v,.16,ice)
    for j in range(5):
        pos = mid + axis*(-.57+j*.29) + Z*.138
        if ice or j in (0,1,3):
            swale(b,pos,(.262,.16 if ice else .115,.114 if ice else .073),
                  birchcap[2:] if ice else moss[1+(j%2):4+(j%2)],7)
    for j in range(5):
        p = (.12*j-.58)*axis - v*.18
        swale(b,p+Z*.026,(.174,.123,.131),birchcap[1:4] if ice else moss[1:4],6)
    tuft(b,Vector((.31,.31,-.01)),.51,6,1.1,ice)
    b.finish()


def stump(ice):
    b = Botanical("Coppice" + ("Snow" if ice else ""))
    # A buttressed old stump. Roots flatten into the soil and never project
    # through the boundary of an approved tree plot.
    n = 16
    tip = Vector((-.051,.01,.68))
    rings = []
    for t,r in ((-.04,.53),(.13,.408),(.62,.32),(.934,.34),(1.,.331)):
        center = tip*t
        ring = b.verts(center + ray(k*tau/n)*r*(
            1+.104*sin(k*2.77)+.06*cos(k*1.39) if t < 1 else
            1+.045*sin(tau*k*4/n+1.1)+.021*cos(tau*k*3/n))
            + Z*(.032*t*sin(4*k) if t < 1 else 0.) for k in range(n))
        if rings:
            b.connect(rings[-1],ring,[wood[i] for i in (3,1,2,3,2,4,2,3,1,1,2,3,1,2,3,2)])
        rings.append(ring)
    b.face(rings[0][::-1],wood[1])
    endgrain(b, tip, X,Y,.331,n,1.1,True)
    for j in (0, 2, 4, 5, 7, 8, 11, 13, 15):
        d = ray(tau*j/n)
        a = tip*.76 + d*.321
        b.bore(d*.424 + Z*.04, a, .041, wood[2+(j%3)], 4, .016)
        b.bore(a,a+Z*.117+d*.013,.021,wood[3],4,.009)
    for j in range(6):
        angle = .11+j*tau/6
        d = ray(angle)
        width = ray(angle+pi/2)*.1
        p = tip*.69 + d*.27
        elbow = d*(.49+.041*cos(j)) + width*.41
        end = d*(.72+.115*sin(j*5.43))-width*.91
        start = b.verts([p-width,p+d*.12,p+width])
        knee = b.verts([elbow-width*1.3-Z*.016,elbow+Z*.218,elbow+width*1.3-Z*.016])
        ground = b.verts([end+Z*.002])[0]
        for i in range(2):
            b.face([start[i],knee[i],knee[i+1],start[i+1]],wood[3-i])
            b.face([knee[i],ground,knee[i+1]],wood[2+i])
        c = elbow + width*.93 + Z*.095
        swale(b,c,(.194,.145,.12),birchcap[2:] if ice else moss[2:5],6)
    brackets(b,Vector((-.046,-.277,.342)),-Y,.193,ice)
    brackets(b,Vector((.272,-.037,.26)),X,.142,ice)
    if ice:
        swale(b,tip+Z*.018,(.382,.352,.119),birchcap[2:],10)
    else:
        for j in range(3):
            swale(b,tip+ray(j*.58+.41)*.243,(.121,.136,.061),moss[1+j%2:4+j%2],6)
    sprig = tip*.47 + ray(2.59)*.29
    twig = Vector((-.593,.124,1.09))
    stalk(b,[sprig,Vector((-.425,.151,.721)),twig],[.033,.016,.006],wood[2],5)
    for k in range(6):
        a = .24+k*2.4
        p = sprig.lerp(twig,.51+k*.095) + Y*.011
        if ice:
            bead(b,p,ray(a)*.035+Z*.086,.032,berry[1:3],4)
        else:
            blade(b,p,ray(a)*.258+Z*.175,ray(a+pi/2)*.083,Z*.058,fern[2:5],True)
    b.finish()


def spruce(ice):
    b = Botanical("WhiteSpruce" + ("Snow" if ice else ""))
    leader = Vector((.036,-.054,1.53))
    b.bore(-Z*.031,leader,.055,wood[2],7,.012)
    r = random.Random(354)
    for tier,(h,length,count) in enumerate(((.23,.658,7),(.44,.595,6),(.67,.437,5),
                                            (.865,.356,5),(1.05,.22,4),(1.28,.123,3))):
        for j in range(count):
            a = j*tau/count+tier*1.79+r.uniform(-.13,.13)
            d = ray(a)
            side = ray(a+pi/2)
            start = leader*(h/leader.z) + Z*r.uniform(-.051,.068)
            span = length*r.uniform(.9,1.15)
            rise = .135 + .145*r.random()
            delta = d*span + Z*(rise-.46*span)
            # Each lateral branch carries its own terminal bud and two sprays.
            palette = fir[1:4] if j%3 else fir[:3]
            blade(b,start,delta,side*span*.179,Z*.074,palette,True)
            for hand in (-1,1):
                for k in range(2):
                    v = (d+side*hand*(.83-k*.26)).normalized()
                    stem = start + delta*(.185+.29*k) + Z*.039
                    tilt = .065+.05*sin(a*1.9+hand+2*k)
                    blade(b,stem,v*(.52-.134*k)*span+Z*(tilt+delta.z*.36),
                          Z.cross(v)*span*(.131-.023*k), Z*.041,
                          fir[2:5] if (j+k)%2 else fir[1:4])
            if ice and (j+tier)%5 != 1:
                blade(b,start+Z*.063,delta*.77,side*span*.261,
                      Z*.067,birchcap[2:5],True)
            elif not ice:
                bead(b,start+delta*.88,d*.051+Z*.076,.023,fir[4:],4)
    for j in range(8):
        blade(b,leader - Z*(.195-.021*j),ray(j*2.4)*(.107-.006*j)+Z*.122,
              ray(j*2.4+pi/2)*.047,Z*.034,fir[2:5])
    bead(b,leader-Z*.089,Z*.205,.044,birchcap[2:4] if ice else fir[3:5],6)
    for i in range(5):
        swale(b,ray(i*2.4)*.27,(.237,.213,.112),birchcap[1:4] if ice else moss[0:3],6)
    b.finish()


def tufted_bank(ice):
    b = Botanical("ForestCap" + ("Snow" if ice else ""))
    r = random.Random(141)
    for j in range(8):
        d = ray(j*2.4)
        p = d*(.35+.16*cos(j*4.2))
        s = r.uniform(.202,.364)
        swale(b,p+Z*.049,(s,.82*s,.69*s),birchcap[1:4] if ice else moss[1+j%3:4+j%3],6)
        if not j%3:
            tuft(b,p+Z*.09,.445,5,j*4.17,ice)
    for k,(x,y,scale) in enumerate([(-.116,-.18,1.),(.374,-.11,.59),(-.44,.094,.53),
                                     (.161,.34,.72)]):
        p = Vector((x,y,.047))
        ax = (Z+ray(k*2.4+.61)*.138).normalized()
        side = ax.orthogonal().normalized()
        broad = ax.cross(side)
        neck = p + ax*.45*scale
        stalk(b,[p,p+Z*.254*scale,neck],[.103*scale,.053*scale,.074*scale],
              gill[5],6)
        shank = []
        points = [side*cos(i*tau/12)+broad*sin(i*tau/12) for i in range(12)]
        for h,width in ((.044,.051),(-.084,.242),(-.063,.302),(.06,.243),
                        (.134,.161),(.164,.071)):
            rim = b.verts(neck+(v*width*(1.+.08*cos(5*i+k))+ax*h)*scale
                          for i,v in enumerate(points))
            shank.append(rim)
        paint = (gill[4],gill[5],gill[2],gill[3],gill[2])
        for a,c,color in zip(shank,shank[1:],paint):
            b.connect(a,c,color)
        b.face(shank[-1],gill[3])
        if ice:
            swale(b,neck+ax*.146,(.243*scale,.228*scale,.117*scale),birchcap[2:],7)
        else:
            for i,v in enumerate(points[::3]):
                center = neck+(v*.173 + ax*.121)*scale
                bead(b,center-ax*.016,ax*.034*scale,.034*scale,gill[4:6],4)
    b.finish()


def compose():
    source.hide_render = True
    source.hide_viewport = True
    stage = Botanical("Study • mixed forest")
    r = random.Random(565)

    def location(name,x,y,yaw,s):
        item = source.objects[name].copy()
        item.location = (x,y,.013)
        item.rotation_euler.z = yaw
        item.scale = (s,s,s)
        studio.objects.link(item)

    # Winter specimens use a separate ridge behind the foreground patch.
    location("PaperBirch",.32,-.88,-.33,1.26)
    location("ForestCap",-1.088,-.646,.26,.753)
    location("Coppice",-1.913,.28,.387,1.08)
    location("WhiteSpruce",1.91,-.29,-.127,1.277)
    location("WhiteSpruce",-3.11,.19,.928,.813)
    location("CoppiceSnow",1.27,1.46,-.24,.942)
    location("PaperBirchSnow",-.14,1.213,-.18,1.)
    location("ForestCapSnow",2.56,1.236,-.28,.66)
    location("WhiteSpruceSnow",-1.04,2.,-.44,1.136)
    location("WhiteSpruceSnow",-.02,2.47,-.644,.69)
    location("WhiteSpruceSnow",2.386,2.29,-1.021,.91)
    location("WhiteSpruceSnow",-3.18,2.34,1.164,.99)
    stage.box(0,0,-.428,22,22,.831,floor[1])
    stage.box(0,5.496,-.414,22,9,.827,birchcap[1])
    for i in range(575):
        x,y = r.uniform(-6,6),r.uniform(-4,4)
        winter = y > .88 + .17*x + .21*sin(x*1.72)
        radius = r.uniform(.101,.544)
        bank = birchcap[1:4] if winter else floor[1:4]
        swale(stage,(x,y,-.112),(radius,radius*.84,.127+r.uniform(0.,.041)),bank,7)
    for j in range(525):
        a = r.uniform(0,tau)
        x,y = r.uniform(-4,4),r.uniform(-3,3)
        w = r.uniform(.071,.15)
        winter = y > .88 + .17*x + .21*sin(x*1.72)
        if j%2 == 0:
            tuft(stage,Vector((x,y,.018)),r.uniform(.115,.35),6,a,winter)
        else:
            ink = (birchcap[1:4] if winter else pebble[:3] if j%7 else floor[2:5])
            bead(stage,Vector((x,y,-.01)),Z*w*.52,.57*w,ink,5)
    for i in range(24):
        x,y = r.uniform(-7,6),r.uniform(3.75,7.25)
        location("WhiteSpruceSnow",x,y,r.uniform(0.,tau),r.uniform(1.3,3.9))
    soil = stage.finish()
    source.objects.unlink(soil)
    studio.objects.link(soil)
    cam_data = bpy.data.cameras.new("Forest floor")
    cam = bpy.data.objects.new("Birch clearing", cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (3.04,-9.71,5.23)
    target = Vector((.0,.02,.581))
    aim(cam,target)
    cam_data.lens = 57
    cam_data.dof.use_dof = True
    cam_data.dof.focus_distance = (cam.location-Vector((.0,-.35,.53))).length
    cam_data.dof.aperture_fstop = 1.02
    scene.world = bpy.data.worlds.new("Woodland blue")
    scene.world.color = (.21,.31,.41)
    light("Slope",(-6,-2,6),target,(1.,.76,.42),870,2.16)
    light("Skylight",(4,-4,5),target,(.618,.794,1.),475,4.71)
    light("Winter sun",(1.55,4.,4.3),target,(1.,.963,.841),568,2.42)
    preview("windfall",1304,784,14)


for snow in (True,False):
    windfall(snow)
    stump(snow)
    spruce(snow)
    tufted_bank(snow)
export(MODELS / "northstar_woodlands" / "windfall.glb")
compose()
