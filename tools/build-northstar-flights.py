"""Cave landings. Model units are source pixels. The center of each
2x2 hatch remains at (0,0,0), positive Z is the uphill direction.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, paint, preview
from northstar_cavern import point
from northstar_karst import X, Y, Z, crag
from northstar_machinery import Machine, WorksPaint

scene,source,studio = begin("Mine, karst and glacier landings")
c = WorksPaint()
s = c.steel
rng = random.Random(60860)


def flight(name,ink,trim,signal,up):
    b = Machine(name,c)
    mine = ink==c.blue
    cold = ink==c.green
    foot,top = (.142,27.333) if up else (-12.10,4.971)
    width = 4.85 if up else 3.895
    def at(x,z):
        y = -.861 + .159*z if up else 4.854+.24*z
        return Vector((x,y,z))
    for side in (-1,1):
        x = side*width
        base = at(x,foot)
        cap = at(x,top)
        axis = (cap-base).normalized()
        front = X.cross(axis)
        # A worn rectangular rail with rolled corners and a continuous
        # sunward facet. Leather wraps alternate over the two side plates.
        def sleeve(lo,hi,w,d,face):
            rim = [(-.83,-1),(.83,-1),(1,-.72),(1,.72),(.83,1),(-.83,1),
                   (-1,.72),(-1,-.72)]
            def rim_at(h):
                return b.verts(at(x,h)+X*u*w-front*v*d for u,v in rim)
            low = rim_at(lo)
            high = rim_at(hi)
            b.face(low[::-1],face[1])
            b.face(high,face[4])
            b.connect(low,high,[face[i] for i in [3,5,2,2,1,2,2,4]])
        sleeve(foot,top,.672,.534,ink)
        sleeve(foot+.073,foot+.994,.731,.608,s)
        sleeve(top-1.786,top-.18,.735,.569,trim)
        sleeve(top-.271,top+.069,.749,.631,s)
        for t in [1.346,2.961]:
            sleeve(top-t-.17,top-t+.069,.713,.611,trim if t>2 else ink)
        b.box(x,cap.y-.638,top-1.02,.708,.19,.802,signal)
        if up:
            # A metal shoe anchors each side to the base without bridging
            # the player lane. Stays and fasteners sit behind the rungs.
            b.box(x,-.74,.236,2.253,3.76,.446,s[2])
            b.box(x,-.74,.464,2.031,3.633,.116,trim[2])
            for y in (-2.067,.476):
                b.bolt((x,y,.533),.207,Z)
            for z in (3.852,22.3):
                a = at(x,z)
                b.seam(a,a+Y*2.388,.243,s[3])
                b.box(x,a.y+2.465,z,1.612,.411,2.05,s[1])
                b.bolt((x,a.y-.546,z),.221)
            for k in range(3):
                sleeve(16.208+k*.363,16.546+k*.363,.734,.606,
                       c.rope if k==1 else trim)
            b.bore(at(x,24.39)-Y*.532,at(x,24.39)-Y*.632,.439,s[1],8)
            b.bore(at(x,24.39)-Y*.627,at(x,24.39)-Y*.707,.271,signal,8)
        else:
            # Curved return handles are visible when looking straight down.
            j = cap - Z*.483
            toe = Vector((side*6.76,5.423,.02))
            b.tube([j,j+X*side*.81,j+X*side*1.964-Z*.185,
                    toe+Z*3.072,toe+Z*.483],.366,trim[3])
            b.box(toe.x,toe.y,.181,1.723,2.545,.524,s[2])
            b.bore(toe,toe+Z*1.081,.542,s[3],8)
            b.bolt((toe.x,4.44,.456),.241,Z)
            for k in range(3):
                sleeve(.933+k*.359,1.257+k*.359,.735,.602,
                       c.rope if k!=1 else trim)
    for j in range(9 if up else 5):
        z = (2.049 if up else -10.52)+j*(2.851 if up else 3.04)
        left = at(-width,z)
        right = at(width,z)
        rung = s[3] if mine else c.wood[4+j%2]
        b.bore(left,right,.48,rung,8)
        for side in (-1,1):
            p = at(side*width,z)
            b.bore(p-X*side*1.112,p+X*side*.694,.564,s[2],8)
            b.bolt(p-X*side*.05-Y*.562,.194)
            b.bore(p-X*side*1.313,p-X*side*1.096,.529,trim[3],8)
        # A light-catching top edge and spaced serrations make the up
        # direction legible even against the back wall of the shaft.
        b.box(0,left.y-.1,z+.413,width*2.-2.41,.634,.125,trim[4])
        for k in range(-2,3):
            b.box(k*.809,left.y-.173,z+.494,.166,.427,.079,
                  s[1] if mine else trim[2])
    if cold and up:
        for side in (-1,1):
            for j in range(5):
                crag(b,rng,(side*(width+.69+j*.306),-.611+.67*sin(j),.051),
                     (.537,.721,.57+.716*cos(.34*j)),c.ice,rough=.099)
    b.finish()


for suffix,climb in [("Rise",True),("Drop",False)]:
    flight("Timber"+suffix,c.wood,c.gold,c.pearl,climb)
    flight("Ice"+suffix,c.green,c.copper,c.aqua,climb)
    flight("Iron"+suffix,c.blue,c.amber,c.flame,climb)


def mouth():
    # Profile and depth of a glacially split mouth. Build the liner in
    # the same local frame as the cheeks and the cut-out daylight opening.
    b = Machine("VaultStone",c)
    liner = Work("VaultLining")
    lightwell = Work("Daybreak")
    distant = Work("DistantRim")
    intrados = [(-5.777,0),(-5.52,7.12),(-5.08,13.678),(-4.76,17.752),
                (-3.073,20.06),(-.563,21.457),(1.951,20.71),(4.042,18.716),
                (5.174,15.17),(5.86,9.46),(5.576,0)]
    extrados = [(-7.792,0),(-7.903,6.534),(-7.64,14.465),(-7.31,20.143),
                (-5.51,24.197),(-1.29,26.885),(2.896,25.253),(6.476,21.867),
                (7.56,17.271),(7.763,9.891),(7.895,0)]
    wall = []
    for i,((ax,az),(bx,bz)) in enumerate(zip(intrados,extrados)):
        width = 1.-abs(5-i)*.17
        edge = -3.664+width*2.73+rng.uniform(-.33,.29)
        p = Vector((ax,edge,az))
        q = Vector((bx,edge+.47,bz))
        v = p.lerp(q,.44)-Y*rng.uniform(.314,1.281)
        near = Vector((ax*.947,1.833,az*.974))
        far = Vector((ax*.847,7.65,az*.956))
        wall.append([p,v,q,Vector((bx,7.95,bz)),far,near])
    for j in range(len(wall)-1):
        a = wall[j]
        d = wall[j+1]
        for i in range(6):
            ni = (i+1)%6
            # Draw the visible surface of a continuous tube, open at the
            # threshold. The lining is darkest next to the distant light.
            face = [a[i],d[i],d[ni],a[ni]]
            if i<4:
                b.panel(face,c.bluff[[4,3,2,2][i]])
            else:
                liner.panel(face,c.bluff[1 if i==4 else 3])
        for i in (0,1):
            p = a[i].lerp(d[i],.043)
            q = a[i].lerp(d[i],.968)
            v = a[i+1].lerp(d[i+1],.917)
            u = a[i+1].lerp(d[i+1],.037)
            r = rng.uniform(.142,.439)
            b.prism([p+Y*.116,q+Y*.116,v+Y*.116,u+Y*.116],
                    (.0,-r-.116,0),c.drift[3+(i+j*3)%3])
    # Recessed daylight outlined by the uneven inner vault.
    back = [row[4] for row in wall]
    for j in range(1,len(back)-1):
        lightwell.panel([back[0],back[j+1],back[j]],c.pearl)
    # Several staggered levels behind the stone lining give the sky an
    # irregular horizon and a separate, more distant line of conifers.
    haze = paint("Haze","a8d8d4",.67,0,.31)
    grove = paint("Far spruce","639287",.73,0,.15)
    for row,tint in enumerate([haze,grove]):
        depth = 7.44-row*.174
        for i in range(9):
            x = i-4.574
            def contour(x):
                return 4.44+.714*sin(x*1.11+row*2.09)+.68*cos(x*.73)-row*1.459
            distant.panel([(x,depth,.023),(x+1,depth,.023),
                           (x+1,depth,contour(x+1)),(x,depth,contour(x))],tint)
        for i in range(7):
            x = -3.76+i*1.215+rng.uniform(-.292,.282)
            base = contour(x)-.718
            height = rng.uniform(1.19,4.38)
            for j in range(3):
                span = .158*height*(1-j*.212)
                z = base+.212*j*height
                y = depth-.019-.023*j
                distant.panel([(x-span,y,z),(x+span,y,z),(x,y,z+height*.574)],tint)
    distant.finish()
    for sign in (-1,1):
        for j in range(7):
            pos = (sign*(6.41+rng.uniform(-.3,.22)),-3.275+j*1.379,
                   rng.uniform(.01,.046))
            crag(b,rng,pos,(.936,1.193,1.1+1.16*rng.random()),
                 c.bluff,rough=.071)
        for j in range(9):
            x = sign*(6.005+rng.random()*1.055)
            pos = (x,-4.429-rng.random()*1.311,.018)
            crag(b,rng,pos,(.463,.615,rng.uniform(.29,1.339)),c.drift,sides=5)
    for j in range(13):
        x = -5.265+j*.83
        z = 25.851-.147*x*x
        crag(b,rng,(x,-1.354-.063*x*x,z-1.2),
             (.806,.956,.688+rng.uniform(.19,.83)),c.bluff,rough=.06)
        if j in (0,1,2,3,8,9,10,12):
            length = rng.uniform(1.,4.59)
            b.tube([(x,-2.144-.065*x*x,z-.48),(x+.211,-2.498-.063*x*x,z-1.06),
                    (x-.341,-2.104-.061*x*x,z-length)],.053,c.foliage[1])
            for k in range(4):
                q = Vector((x+.162-.476*k/4,-2.361-.061*x*x,z-.99-(length-.79)*k/4))
                b.bore(q,q+Vector(((-1)**k*.466,-.12,-.521)),.239,c.foliage[2+k%3],5,.007)
    b.finish()
    liner.finish()
    lightwell.finish()


mouth()
export(MODELS/"northstar_geology"/"flights.glb")
source.hide_render = True
source.hide_viewport = True
def show(name,x,y,z):
    obj = source.objects[name].copy()
    studio.objects.link(obj)
    obj.location = (x,y,z)


for x,prefix in [(-28,"Timber"),(-8.718,"Iron"),(28.27,"Ice")]:
    show(prefix+"Rise",x,3,0)
    show(prefix+"Drop",x,-16.34,0)
for part in ("VaultStone","Daybreak","VaultLining","DistantRim"):
    show(part,9.251,1.21,0)
# Separate deck strips leave the shafts open.
b = Work("Shaft deck")
for x in (-28,-8.718,28.27):
    for side in (-1,1):
        b.box(x+side*7.504,-16.34,-6.132,3.875,18.813,12.224,c.shale[3])
        b.box(x,-16.34+side*7.532,-6.132,11.3,3.756,12.224,c.shale[3])
    b.box(x,-16.34,-13.61,16.41,16.32,.73,c.shale[0])
b.box(0,3.39,-5.621,140,20.884,11.2,c.shale[3])
b.box(9.74,-16.34,-5.621,17.91,20.884,11.2,c.shale[3])
for sign in (-1,1):
    b.box(48.43*sign,-16.34,-5.637,22.71,20.884,11.2,c.shale[3])
b.box(0,-42.79,-5.62,140,34.243,11.2,c.shale[3])
for j in range(13):
    for i in range(14):
        b.box(i*9-55+j%2*4.5,12.55,2.46+j*4.47,8.902,5.831,4.362,c.shale[2+(j+3*i)%3])
obj = b.finish(.081)
source.objects.unlink(obj)
studio.objects.link(obj)
cam = bpy.data.objects.new("Landings",bpy.data.cameras.new("Landings"))
studio.objects.link(cam)
cam.location = (10,-98,63)
aim(cam,(0,-3.3,9.848))
cam.data.lens = 44
scene.camera = cam
scene.world = bpy.data.worlds.new("Mine")
scene.world.color = (.073,.083,.122)
light("Cool vault",(11,-27,35),(7,-6,8),(.489,.771,1.),12137,38)
light("Brass return",(-36,-22,23),(-21,0,8),(1,.574,.247),17558,25)
light("Ice light",(34,0,43),(26,-7,2),(.28,.868,1.),17394,26)
point("Daylight",(9.4,6,12.77),(1,.667,.375),2915,5.591)
preview("flights",1512,964,15)
