"""Broken ironstone, glacial cobbles, a chambered Spire imprint and dressed trail courses."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("In the gravel")
c=HousePaint()

from northstar_art import ramp
from northstar_yard import field_study


granite=ramp("Feldspar","323141 484656 615864 7c7071 a6978d c9bbae ebe2ca f8eed8",.862)
slate=ramp("Basalt","222433 303542 485366 647383 798f9d 98adb5 b7cacc f2f1e6",.924)
flag=ramp("Cream city","663c29 8c6240 ab7a50 c99b63 dcba87 ecd09a f0deae f8efd0",.963)
hematite=ramp("Taconite","312532 522b30 813e31 9d4a31 bc633b de8950 f8b874 edd6ad",.647)
agate=ramp("Agate","493039 863732 b65633 d1753f de9361 f3aa71 f4ceb1 fff7ec",.482)
copper=ramp("Red sugar maple","4c2d2e 6f3029 9e3d20 b94e21 d06424 e78632 fba84e ffd36e",.831)


def chip(b,n,p,w,d,h,a,stone,cut=False):
    v=ray(a)
    t=Z.cross(v)
    start=Vector((*p,-.073))
    if cut:
        corners=[(-.976,-.472),(-.631,-.88),(-.083,-.969),(.185,-.743),
                 (.808,-.862),(.992,-.395),(.916,.564),(.571,.917),
                 (-.312,.944),(-.409,.738),(-.707,.86),(-1,.26)]
    else:
        corners=[(-.653,-.641),(.31,-.932),(.962,-.381),(.784,.553),
                 (.245,.819),(-.698,.709),(-.993,-.063)]
    shape=[v*x*w*.494*(1+.078*cos(n*7+i*2.54))+
           t*y*d*.514*(1+.142*sin(n*8+i*1.32)) for i,(x,y) in enumerate(corners)]
    prev=None
    for k,(z,r) in enumerate([(.0,.934),(.129,1.),(.186,.942),(.222,.978),(.347,.851)]):
        ring=b.verts(start+off*r+Z*(h*z*(1+.147*cos(i*1.64+n))) for i,off in enumerate(shape))
        if prev:
            edge=([1,1,2,3],[2,3,4,4],[1,2,2,2],[4,4,6,5])[k-1]
            b.connect(prev,ring,[stone[edge[i*4//len(shape)]] for i in range(len(shape))])
        prev=ring
    mid=b.verts([start+Z*.461*h+v*(w*.115*cos(n))+t*d*.111])[0]
    for i in range(len(shape)):
        b.face([prev[i-1],prev[i],mid],stone[3+(i+3*n)%4//2+int(cut)])


def broken(red):
    b=Joinery("RedSlag" if red else "Shale",c)
    for j,(x,y,w,d,a) in enumerate([(-6.845,4.094,7.628,5.491,-.177),
                (8.52,3.37,10.35,3.15,.465),(13.654,6.078,2.394,2.128,-.006),
                (-12.847,2.973,1.899,2.458,.166),(-10.382,-3.584,6.436,3.521,-.225),
                (-2.739,.107,5.941,1.843,.599),(.779,-2.633,2.477,3.741,.319),
                (8.849,-4.031,8.747,3.911,.148),(-3.55,-4.044,3.233,1.491,.426),
                (-6.847,-.662,1.258,1.432,-.39),(10.78,-.15,1.155,1.236,.68)]):
        stone=(hematite if j%3 else agate) if red else (slate if j not in (0,5,9) else granite)
        chip(b,j,(x,y),w,d,1.443+(j%3)*.525,a,stone)
    b.finish()


def road(name,stone):
    b=Joinery(name,c)
    if name=="Slabs":
        sites=[(-9.03,4.56,10.592,-.013),(7.766,4.191,10.753,-.046),
               (-10.655,-.076,7.526,.065),(2.07,.23,12.213,.077),(12.548,.673,3.52,-.055),
               (-4.585,-4.731,12.585,-.061),(9.562,-4.387,8.432,.042)]
    else:
        sites=[(-.637,13.053,9.779,.02),(2.358,8.32,8.629,-.051),(-1.723,3.118,10.502,.072),
               (.843,-2.625,11.31,.034),(2.026,-7.902,8.163,-.023),(-3.655,-12.367,6.232,.054)]
    for j,(x,y,w,a) in enumerate(sites):
        chip(b,j,(x,y),w,4.32,.895+j%3*.137,a,stone,True)
        if w>5.5:
            for i in range((j+1)%3):
                p=Vector((x-.138*w+i*.15*w,y+.459-.528*i,.335+j%3*.048))
                b.bore(p,p+ray(a)*(.091+i*.072)*w,.075,stone[6],5,.029)
    b.finish()


def shards():
    b=Joinery("Shards",c)
    for i,(x,y,w,d) in enumerate([(1.473,4.819,6.45,4.934),(-4.254,1.612,4.376,4.685),
                           (.171,-.379,5.112,4.629),(5.271,.964,3.737,4.051),
                           (-4.884,-4.356,4.438,4.197),(-.71,-5.316,2.708,2.216),
                           (4.083,-4.555,3.061,3.856)]):
        chip(b,i,(x,y),w,d,1.684+.734*(i%3),.787-.24*(i%2),[hematite,agate,granite][i%3])
    b.finish()


def spire():
    b=Joinery("Spire",c)
    v=ray(.956)
    t=Z.cross(v)
    start=Z*.15-v*7.238
    # Each chamber leaves two calcite seams on an oxide-tinted trough.
    for i in range(8):
        prev=None
        for k,(u,r,z) in enumerate([(.0,.937,.021),(.174,1.043,.409),(.286,1.032,.375),(.794,.956,.133),(1.,.925,.297)]):
            q=(i+u)/8
            o=start+v*(q*14.496)
            w=r*(3.375*(1-q**1.236)+.176)
            row=b.verts(o+t*w*a+v*(1-abs(a))*.773*(1.-q)+Z*(z+h*(1.-q))
                 for a,h in [(-1.,-.222),(-.82,.102),(-.17,.306),(.0,.463),
                             (.144,.357),(.744,.16),(1.,-.203)])
            if prev:
                cols=([2,4,4,5,4,4],[5,6,6,7,6,6],[3,4,3,5,4,3],[1,2,2,3,2,2])[k-1]
                for j,idx in enumerate(cols):
                    b.face([prev[j],row[j],row[j+1],prev[j+1]],flag[idx])
            prev=row
    for i,(x,y) in enumerate([(-5.68,1.573),(-3.62,2.86),(4.54,-3.177),(5.996,1.756),(1.04,-5.478)]):
        chip(b,i,(x,y),1.271+i%3*.515,1.683,1.167,.521,flag)
    b.finish()


def maple():
    b=Joinery("Maple",c)
    heart=Vector((-.447,-.917,.147))
    # The central fold lifts toward the sun, while each serration casts
    # a short shadow beyond the duller, crimped edge of the leaf.
    half=[(1.731,-2.361),(4.014,-3.113),(3.541,-1.544),(6.735,.684),
          (5.272,1.12),(5.592,3.276),(3.153,2.699),(2.627,4.01),
          (1.33,2.372),(1.954,5.793),(.946,5.212)]
    edge=[(.0,-2.63)]+half+[(0.,7.835)]+[(-x,y) for x,y in reversed(half)]
    v=ray(.621)
    t=Z.cross(v)
    tips=[heart+v*x+t*y+Z*(.533+.468*sin(i*2.345)) for i,(x,y) in enumerate(edge)]
    inside=b.verts(heart+(p-heart)*.695+Z*.314 for p in tips)
    rim=b.verts(tips)
    b.connect(rim,inside,[copper[3+i%4] for i in range(len(tips))])
    center=b.verts([heart+Z*.212])[0]
    for i in range(len(tips)):
        b.face([center,inside[i-1],inside[i]],copper[3+i%3])
    for i in (2,4,6,12,18,20,22):
        q=heart.lerp(tips[i],.914)
        b.bend([heart+Z*.394,heart.lerp(q,.698)+Z*.397,q+Z*.165],.083,copper[6])
    b.bend([heart-t*6.131+Z*.246,heart-t*3.667+v*.481+Z*.771,heart+Z*.369],.152,copper[2])
    b.finish()


broken(False)
broken(True)
road("Seams",flag)
road("Slate",slate)
road("Slabs",flag)
shards()
spire()
maple()
export(MODELS/"northstar_furnishings"/"oreprints.glb")
field_study(scene,source,studio,c,"oreprints",[("Shards",-29.68,14.765),("Spire",-8.927,15.48),
        ("Maple",11.34,14.5),("RedSlag",-.16,-.662),("Shale",18.99,-16.815),
        ("Slabs",-17.197,-16.7),("Seams",-28.615,-.764,0,.55),("Slate",29.026,7.764)],
    camera=(0,-61,125),focus=(0,0,0),area=(79,51),earth=c.wool[2],width=1338,height=906)
