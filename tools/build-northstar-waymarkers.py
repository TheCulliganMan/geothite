"""Cedar trail boards with region-specific finials and cast brass route IDs."""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, bead, begin, export, light, preview, ramp, reference_meshes

scene, source, studio = begin("Northstar · trail markers")
rng = Random(12353)
timber = ramp("Western red cedar", "321e1b 51291c 763b23 94512a b16c35 ce8743 e4aa59")
iron = ramp("Forged steel", "132335 22313c 41545e 677680 b5b9b1", .35, .36)
brass = ramp("Bronze", "663616 995624 d38633 edac4f f3d380 ffe4aa", .31, .39)
porcelain = ramp("Porcelain", "b6bdad f0e7cf fff9df")
evergreen = ramp("Forest", "0c3030 14473f 1a6555 208772 69bc83")
brick = ramp("Taconite", "58222a 7c2c27 aa4127 c85731 eb8044")
harbor = ramp("Arrowhead", "0c2a49 0e4568 12678a 128ebb 52c9df")
ochre = ramp("Prairie", "692b19 903e18 b8591c dc8627 fcb836")
Y = Vector((0,1,0))
Z = Vector((0,0,1))


def plate(b, path, depth, thick, ink):
    # Trace the visible face in X/Z. The lettering plane has depth zero.
    path = list(path)
    area = sum(x*path[(i+1)%len(path)][1] - z*path[(i+1)%len(path)][0]
               for i,(x,z) in enumerate(path))
    if area < 0:
        path.reverse()
    b.prism([(x,-depth+thick,z) for x,z in path], (0,-thick,0), ink)


def outline(x,z,w,h,r):
    l,rgt = x-w/2,x+w/2
    a,c = z-h/2,z+h/2
    return [(l+r,a),(rgt-r,a),(rgt,a+r),(rgt,c-r),
            (rgt-r,c),(l+r,c),(l,c-r),(l,a+r)]


def stud(b, x, d, z, r, ink):
    b.bore((x,-d+.008,z),(x,-d-.01,z),r,ink,8,.83*r)


def bar(b, a, c, r, d, ink, n=6):
    b.bore((a[0],-d,a[1]),(c[0],-d,c[1]),r,ink,n)


def frame():
    b = Work("Cedar")
    for side in (-1,1):
        x = .713*side
        b.box(x,.226,.897,.167,.173,1.794,timber[3])
        for u,ink in [(-.082, timber[2]),(.082,timber[4])]:
            b.box(x+u,.216,.857,.011,.153,1.714,ink)
        for j in range(4):
            t = x + (j-1.56)*.031
            z = rng.uniform(.177,.251)
            plate(b,[(t,z),(t+.011,z+.054),(t+.002,z+.16),(t-.001,z+.103)],
                  -.138,.006,timber[4-j%3])
        for h,w,k,ink in [(.126,.235,.252,iron[1]),(.237,.241,.047,iron[2]),
                           (.275,.215,.038,brass[3]),(.413,.197,.043,iron[1])]:
            b.box(x,.217,h,w,w,k,ink)
        stud(b,x,-.094,.143,.039,brass[2])
        bar(b,(x,.324),(.492*side,.582),.047,-.208,timber[2])
        b.box(x,.225,1.66,.209,.199,.105,brass[1])
    # Back slats are visible on a free orbit, with staggered joints.
    plate(b,outline(0,1.112,1.717,1.195,.075),-.043,.074,timber[0])
    for j in range(6):
        z = .633 + .19*j
        plate(b,outline(0,z,1.754,.185,.026),-.104,.067,timber[2+j%3])
        for i in range(3):
            x = rng.uniform(-.73,.52)
            a = z+rng.uniform(-.066,.066)
            l = rng.uniform(.092,.284)
            plate(b,[(x,a),(x+.037,a-.008),(x+l,a+.008),(x+.087,a+.006)],
                  -.1715,.006,timber[1+j%3])
    for x in (-.716,.716):
        for z in (.62,1.112,1.592):
            b.bore((x,.309,z),(x,.339,z),.034,iron[2],7,.025)
    b.box(0,.105,.53,1.812,.19,.119,timber[4])
    b.box(0,.092,.587,1.805,.201,.028,brass[3])
    b.box(0,.164,1.719,1.84,.336,.07,timber[1])
    b.finish(.007)


def village():
    # The flat notice at the Winona and Mankato crossroads has neither
    # route numerals nor a canopy. Coordinates use the modern 10x3 crop.
    oak=ramp("Bur oak","2e211d 4e3425 715137 966f43 b38955 c79e6e dbbe87")
    b=Work("VillageOak")
    for s in (-1,1):
        x=s*.715
        b.box(x,.214,.864,.192,.254,1.728,oak[2])
        b.box(x,.207,.074,.232,.288,.148,oak[0])
        b.box(x,.207,.161,.215,.264,.032,oak[1])
        b.box(x,.211,.198,.201,.252,.042,oak[3])
    b.box(0,.192,1.061,1.627,.231,1.372,oak[3])
    b.box(0,.132,.39,1.714,.252,.121,oak[2])
    b.box(0,.123,.484,1.721,.253,.076,oak[5])
    for j in range(5):
        z=.64+.243*j
        plate(b,outline(0,z,1.63,.238,.022),-.031,.055,oak[4+j%2])
        for k in range(3):
            x=-.675+k*.423+.059*sin(17*j+4*k)
            t=z+.061*sin(j*5.65-k*1.72)
            plate(b,[(x,t),(x+.064,t+.013),(x+.365,t-.009),(x+.199,t-.016)],
                  -.026,.012,oak[3+j%2])
    # A fine rabbet in the wood around the original live ink.
    plate(b,outline(0,1.356,1.268,.468,.026),-.018,.058,oak[1])
    plate(b,outline(0,1.356,1.206,.403,.008),-.008,.026,oak[6])
    for s in (-1,1):
        for z in (.593,1.609):
            b.box(.752*s,.015,z,.064,.045,.064,oak[0])
            b.bore((.752*s,0,z),(.752*s,-.019,z),.024,iron[2],6)
    b.box(0,.178,1.784,1.812,.479,.103,oak[2])
    b.box(0,.176,1.861,1.746,.452,.055,oak[5])
    b.finish(.005)


def frame_window():
    # Normalized opening stretches to each live inscription from the atlas.
    b = Work("Window")
    plate(b,outline(0,0,1.085,1.158,.052),-.022,.053,brass[2])
    plate(b,outline(0,0,1.042,1.082,.026),-.008,.021,porcelain[1])
    for side in (-1,1):
        b.box(.517*side,0,0,.012,.021,1.035,brass[4])
        b.box(0,.002,.529*side,1.016,.021,.033,brass[4])
    b.finish(.002)


def shield(b, colors):
    for w,h,ink,d in [(.722,.455,iron[0],.004),(.666,.426,brass[3],.019),
                       (.600,.372,colors[0],.029),(.562,.336,colors[1],.034)]:
        path = outline(0,.521,w,h,.078)
        path.insert(1,(0.,.521-.5*h-.042))
        plate(b,path,d,.035,ink)
    for side in (-1,1):
        for j in range(2):
            plate(b,[(.28*side,.509+j*.078),(.654*side,.531+j*.078),
                     (.76*side,.563+j*.078),(.26*side,.563+j*.078)],
                  .006,.024,brass[3+j])
        stud(b,side*.282,.024,.52,.018,brass[5])


def canopy(b, colors, pitch):
    # Individually folded standing seams wrap the drip edge.
    b.box(0,.155,1.751,1.869,.431,.04,brass[3])
    for j in range(8):
        x = -.935+j*.234
        for start,end in [(-.039,.167),(.167,.359)]:
            top = 1.783 + pitch
            z1 = top if start==.167 else 1.783
            z2 = top if end==.167 else 1.783
            b.prism([(x,start,z1),(x+.236,start,z1),(x+.236,end,z2),(x,end,z2)],
                    (0,0,-.033),colors[2+j%2])
            b.bore((x+.007,start,z1),(x+.007,end,z2),.009,colors[1],5)
    b.box(0,.163,1.789+pitch,1.867,.049,.038,brass[3])


def star(b, x, z, d, s):
    center = (x,-d-.018,z)
    for i in range(4):
        t = i*pi/2
        tip = (x+s*cos(t),-d,z+s*sin(t))
        for a,c in [(-pi/4,2),(pi/4,5)]:
            low = (x+.42*s*cos(t+a),-d,z+.42*s*sin(t+a))
            b.panel([center,low,tip] if a<0 else [center,tip,low],brass[c])


def pine(b, x, z, s, colors):
    for j in range(3):
        w,h = s*(.51-j*.097), z+j*s*.216
        plate(b,[(x-w,h),(x-.13*w,h-.044*s),(x+w,h),(x,h+.514*s)],
              .018+.006*j,.018,colors[j])


def decoration(b, kind, colors):
    plate(b,outline(0,1.125,1.743,1.174,.063),-.026,.046,colors[0])
    for side in (-1,1):
        b.box(.846*side,.031,1.132,.041,.063,1.071,brass[2])
        b.box(.851*side,-.004,1.132,.018,.018,1.055,brass[4])
        for h in [.68,1.32,1.61]:
            stud(b,.846*side,.008,h,.019,brass[5])
    shield(b,colors)
    canopy(b,colors,{"Pine":.129,"Wheat":.086,"Iron":.032,"Shore":.074,"Town":.064}[kind])
    # Interest at the ends of the eaves is visible coming along the path.
    for side in (-1,1):
        x = .88*side
        if kind == "Iron":
            for j in range(3):
                plate(b,outline(x-side*j*.026,1.77-j*.034,.108,.046,.011),
                      .02,.107,iron[2+j%2])
        if kind == "Shore":
            for z in (1.727,1.682):
                b.box(x,.141,z,.073,.23,.032,porcelain[1])
        if kind in ("Wheat","Town"):
            b.box(x,.138,1.677,.068,.191,.132,colors[2])
            stud(b,x,-.042,1.672,.023,brass[4])


def emblem(kind, colors):
    b = Work(kind+"Frame")
    decoration(b,kind,colors)
    b.finish(.004)
    b = Work(kind+"Relief")
    plate(b,outline(0,.91,1.495,.337,.048),-.009,.029,colors[1])
    if kind == "Town":
        star(b,0,.911,.016,.129)
        for side in (-1,1):
            for i in range(3):
                x = (.254+i*.144)*side
                b.box(x,-.003,.86,.108,.025,.137+i*.036,colors[2+i%2])
                b.box(x,-.023,.885,.064,.017,.046,brass[4])
    if kind == "Pine":
        stud(b,.295,.003,.951,.091,brass[4])
        for j,x in enumerate([-.532,-.202,.057,.461,.613]):
            pine(b,x,.792,.238 if j%2 else .179,[evergreen[2],evergreen[4],porcelain[1]])
        for side in (-1,1):
            bar(b,(.712*side,.788),(.067*side,.811),.014,.036,brass[3])
    if kind == "Shore":
        for j in range(2):
            for k in range(6):
                x = -.625+.247*k
                b.arch(x,-.003-j*.009,.806+j*.095,.133,.039,.018,
                       porcelain[1] if j else harbor[4],.286,pi-.286,7)
        stud(b,.397,.039,.981,.062,brass[4])
    if kind == "Iron":
        for j,x in enumerate([-.493,-.307,.071,.319,.527]):
            h = .198 if j%2 else .139
            plate(b,[(x-.20,.789),(x+.189,.789),(x+.043,.81+h),(x-.021,.818+h)],
                  .008+j*.002,.023,brick[2+j%3])
        b.bore((0,.019,.914),(0.,-.026,.914),.141,iron[2],12)
        b.bore((0,-.021,.914),(0.,-.035,.914),.113,iron[0],12)
        for i in range(6):
            a = i*tau/6
            bar(b,(0,.914),(.120*cos(a),.914+.120*sin(a)),.009,.042,brass[3])
        stud(b,0,.047,.914,.041,brass[4])
    if kind == "Wheat":
        for side in (-1,1):
            bar(b,(-.07*side,.777),(.608*side,1.027),.011,.017,brass[3])
            for i in range(6):
                for sign in [-1,1]:
                    p = Vector(((.106+.08*i)*side,-.021,.838+.029*i))
                    v = Vector(((.118-.026*sign)*side,0,.035+.063*sign))
                    bead(b,p,v,.032,brass[3:5],5)
    b.finish()

def cast_digits():
    # Hand-lettered geometric alphabet. All ornaments and digits are real
    # relief, including the counters of the 0, 6, 8 and 9.
    oval = [(0,3),(.91,3),(1.79,2.14),(1.79,-2.14),(.91,-3),
            (-.91,-3),(-1.79,-2.14),(-1.79,2.14),(-.91,3),(0,3)]
    six = [(1.66,2.42),(.97,3),(-.77,3),(-1.78,1.78),(-1.78,-2.14),
           (-.99,-3),(.93,-3),(1.78,-2.2),(1.78,-.74),(.96,.07),(-1.70,.07)]
    paths = [
        [oval],
        [[(-1.36,1.97),(.18,3),(.18,-3)],[(-1.36,-3),(1.49,-3)]],
        [[(-1.78,1.71),(-1.78,2.17),(-.91,3),(.89,3),(1.77,2.15),
          (1.77,.969),(-1.78,-2.306),(-1.78,-3),(1.78,-3)]],
        [[(-1.72,3),(1.72,3),(1.72,2.404),(-.302,.05),(.84,.05),(1.72,-.81),
          (1.72,-2.18),(.88,-3),(-.99,-3),(-1.81,-2.27)]],
        [[(.89,-3),(.89,3),(.432,3),(-1.89,-.485),(-1.89,-1.07),(1.86,-1.07)]],
        [[(1.59,3),(-1.53,3),(-1.66,.33),(.75,.33),(1.72,-.64),(1.72,-2.08),
          (.934,-3),(-.964,-3),(-1.76,-2.34)]],
        [six],
        [[(-1.69,2.16),(-1.69,3),(1.81,3),(1.81,2.274),(-.91,-3)]],
        [[(0,0),(-.85,0),(-1.64,.753),(-1.64,2.17),(-.89,3),
          (.89,3),(1.64,2.17),(1.64,.74),(.85,0),(0,0)],
         [(0,0),(.91,0),(1.76,-.81),(1.76,-2.12),(.93,-3),
          (-.93,-3),(-1.76,-2.12),(-1.76,-.81),(-.91,0),(0,0)]],
        [[(-x,-z) for x,z in six]],
    ]
    for i, lines in enumerate(paths):
        b = Work("Numeral"+str(i))
        for path in lines:
            pts = [Vector((x*.038,0,z*.038)) for x,z in path]
            for a,c in zip(pts,pts[1:]):
                edge = (a-c).normalized().cross(Y)*.0205
                plate(b,[(v.x,v.z) for v in (a+edge,c+edge,c-edge,a-edge)],.017,.025,porcelain[2])
            for p in pts:
                b.bore(p+.007*Y,p-.0187*Y,.021,porcelain[2],8)
        b.finish()
    b = Work("Compass")
    star(b,0,0,.007,.143)
    for i in (-1,1):
        stud(b,.162*i,0.,0,.019,brass[4])
    b.finish()


def place(name, x,y,z,scale=(1,1,1),parent=None):
    o = source.objects[name].copy()
    studio.objects.link(o)
    o.parent = parent
    o.location = (x,y,z)
    o.scale = scale
    return o


def group(name):
    o = bpy.data.objects.new(name,None)
    studio.objects.link(o)
    return o


def swatch(kind,x,y,yaw,route):
    parent = group("Example · "+kind)
    parent.location = (x,y,0)
    parent.rotation_euler.z = yaw
    wide = route == "02"
    parent.scale.z = 1.8/1.95 if wide else 1.
    if kind=="Oak":
        place("VillageOak",0,0,0,parent=parent)
    else:
        for name in ["Cedar",kind+"Frame"]:
            place(name,0,0,0,parent=parent)
    if not wide and kind!="Oak":
        place(kind+"Relief",0,0,0,parent=parent)
    elif wide:
        for side in (-1,1):
            place(kind+"Relief",.567*side,-.021,.189,(.294,.475,.464),parent)
    low,high = (.808,1.709) if wide else (1.16,1.552)
    width = 1.569 if wide else 1.194
    if kind!="Oak":
        place("Window",0,0,(low+high)*.5,(width,1,high-low),parent)
    if route:
        for k,num in enumerate(route):
            place("Numeral"+num,(k-.5)*.216,-.036,.525,parent=parent)
    elif kind!="Oak":
        place("Compass",0,-.036,.525,parent=parent)
    # Studio-only cartographic swatches in the openings reserved for the
    # live scene atlas. The export never includes the studio.
    b = Work(kind+" · presentation insert")
    field = timber if kind=="Oak" else palette[kind]
    if wide:
        for i in range(6):
            b.box((i-2.5)*.225,-.001,1.225,.2,.011,.588,field[1+(i%3)])
        for i in range(16):
            x1 = (i-8.)*.084
            x2 = x1+.084
            bar(b,(x1,1.21+.123*sin(x1*6.)),(x2,1.21+.123*sin(x2*6.)),.027,.024,porcelain[1])
        for x in (-.64,.65):
            stud(b,x,.038,1.21+.123*sin(x*6.),.057,brass[4])
    elif kind=="Oak":
        for j,length in enumerate((.725,.947,.564)):
            b.box(-.474+length/2,-.005,1.454-j*.103,length,.011,.032,field[1])
    else:
        for side in (-1,1):
            b.box(side*.346,-.005,1.353,.316,.021,.033,field[2])
            stud(b,side*.496,.005,1.353,.039,field[2])
        for j in range(8):
            a = tau*j/8
            stud(b,.107*cos(a),.012,1.355+.107*sin(a),.019,field[2])
        star(b,0,1.355,.01,.101)
    obj = b.finish()
    source.objects.unlink(obj)
    studio.objects.link(obj)
    obj.parent = parent


def scene_study():
    source.hide_render = True
    source.hide_viewport = True
    swatch("Pine",-4.046,.023,.41,"06")
    swatch("Wheat",-2.019,.06,.213,"02")
    swatch("Oak",0,.009,-.039,"")
    swatch("Iron",2.009,-.036,-.181,"09")
    swatch("Shore",4.061,.109,-.279,"11")
    b = Work("Sand and moss")
    sand = ramp("Path", "887257 917a56 b2916c bba171")
    meadow = ramp("Verge", "354332 495331 5d6937 728342 9b9b53")
    b.box(0,0,-.529,55,55,1.,meadow[0])
    for i in range(1520):
        x,y = rng.uniform(-7.,7.),rng.uniform(-4.,5.)
        z = rng.uniform(-.06,-.029)
        r = rng.uniform(.113,.473)
        ink = rng.choice((sand if y<-.591+.075*sin(x*4) else meadow)[:4])
        b.bore((x,y,-.145),(x,y,z+.055),r,ink,8,r*.69)
    floor = b.finish()
    source.objects.unlink(floor)
    studio.objects.link(floor)
    meshes = reference_meshes("windfall",["WhiteSpruce","ForestCap"])
    meshes.update(reference_meshes("trail-plants",["Lupine","Columbine","Fiddlehead","Switchgrass","Coneflower"]))
    meshes.update(reference_meshes("strata",["LimestoneShingle","GlacialThrow","IronFlake","BasaltSkerries"]))
    def scatter(name,x,y,z,s):
        o = bpy.data.objects.new(name,meshes[name])
        studio.objects.link(o)
        o.location = (x,y,z)
        o.rotation_euler.z = rng.uniform(0,tau)
        o.scale = (s,)*3
    for i in range(153):
        scatter("WhiteSpruce",rng.uniform(-9.,9.),rng.uniform(2.46,10.1),0,
                rng.uniform(.9,2.83))
    for i in range(37):
        x,y = rng.uniform(-6.7,6.7),rng.uniform(.49,1.875)
        scatter(["LimestoneShingle","GlacialThrow","IronFlake","BasaltSkerries"][i%4],
                x,y,-.06,rng.uniform(.137,.661))
    for i in range(260):
        x,y = rng.uniform(-5.6,5.6),rng.uniform(-.942,2.13)
        name = ["Switchgrass","Fiddlehead","Lupine","Coneflower","Columbine"][i%5]
        s = rng.uniform(.289,.663)*(.584 if y<.38 else 1.)
        if abs(x)%.99 < .10:
            s *= 1.45
        scatter(name,x,y,.0,s)
    cam_data = bpy.data.cameras.new("Route boards")
    cam = bpy.data.objects.new("Route boards",cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (.523,-15.373,4.725)
    focus = Vector((.0,0.,.95))
    aim(cam,focus)
    cam_data.lens = 51
    cam_data.dof.use_dof = True
    cam_data.dof.focus_distance = (cam.location-focus).length
    cam_data.dof.aperture_fstop = .54
    scene.world = bpy.data.worlds.new("Sky fill")
    scene.world.color = (.19,.256,.368)
    light("Break in the trees",(-4,-5,6),focus,(1.,.794,.53),1256,2.56)
    light("Blue fill",(5,-4,4),focus,(.671,.867,1.),645,4.)
    light("Needle rim",(3,4,5),focus,(1.,.79,.527),961,2.47)
    preview("waymarkers",1780,694,18)


palette = {"Pine":evergreen,"Wheat":ochre,"Iron":brick,"Shore":harbor,"Town":evergreen}
frame()
village()
frame_window()
for kind,colors in palette.items():
    emblem(kind,colors)
cast_digits()
export(MODELS/"northstar_architecture"/"waymarkers.glb")
scene_study()
