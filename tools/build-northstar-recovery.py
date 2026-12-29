"""Northstar care room with a cantilevered treatment lamp and roll-away bedside console."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Riverside • examination room")
c=HousePaint()

from northstar_care import console, heart


def caster(b,x,y,angle,c):
    axis=ray(angle)
    center=Vector((x,y,1.219))
    b.bore((x,y,2.339),(x,y,3.212),.637,c.iron[4],9)
    for s in (-1,1):
        b.lathe(center,[(0,1.211,c.iron[1]),(.447,1.214,c.iron[2]),
                (.595,1.039,c.iron[3]),(.613,.697,c.iron[5]),
                (.69,.582,c.teal[4]),(.779,.363,c.iron[6])],12,s*axis)
        a=center+.721*s*axis
        b.bore(a,a+Vector((0,0,1.764)),.282,c.iron[4],6)


def trolley():
    b=Joinery("Examination",c)
    i=c.ivory
    t=c.teal
    x=-8
    for a in (-1,1):
        for s in (-1,1):
            caster(b,x+17.452*a,s*9.418,1.42+.31*s*a,c)
        b.eased((x+a*17.452,0,3.58),(3.932,22.491,1.452),1.582,t[2])
        b.eased((x+a*17.452,0,4.218),(3.341,21.698,.757),1.427,i[3])
        for s in (-1,1):
            b.eased((x+a*17.452,s*9.417,4.599),(2.376,2.648,.572),.859,
                    c.plum[4] if a>0 else t[4])
    b.eased((x,0,4.079),(35.868,14.125,1.294),1.919,t[3])
    for s in (-1,1):
        v=s*5.649
        for a in (-1,1):
            y=v+1.291*a
            b.bore((x-a*12.63,y,4.516),(x+a*12.63,y,8.347),.782,c.iron[4],8)
        b.bore((x,v-2.326,6.39),(x,v+2.326,6.39),.886,t[5],10)
        b.bore((x,s*7.752,6.39),(x,s*8.265,6.39),.593,i[4],10)
    for h,w,d,q,r,ink in [(8.618,43.791,22.893,1.518,2.759,i[2]),
                          (9.592,46.849,25.654,1.652,3.581,t[2]),
                          (10.328,46.391,25.32,1.161,3.461,i[4]),
                          (11.617,45.292,24.161,2.671,3.389,t[5]),
                          (12.788,44.483,23.939,1.218,3.282,t[6])]:
        b.eased((x,0,h),(w,d,q),r,ink,n=5)
    b.cushion((-23.491,.281,14.806),12.619,20.95,4.751,i[6],t[5],
              Matrix.Rotation(.113,3,"Y") @ Matrix.Rotation(-.034,3,"Z"))
    # Hemmed wrap over the foot of the pad, hung over the front rail.
    path=[(12.192,12.826),(11.973,13.261),(11.377,13.491),(10.8,13.576),
          (9.351,13.652),(7.019,13.722),(0,13.771),(-7.116,13.696),
          (-10.33,13.59),(-11.73,13.41),(-12.345,13.126),(-12.656,12.477),
          (-12.986,11.833),(-13.208,10.352),(-13.414,8.991),(-13.473,8.739)]
    last=None
    for j in range(23):
        u=j/22
        strip=[]
        for n,(y,h) in enumerate(path):
            fall=max(0,n-9)/6
            drape=sin(u*5*pi+.023*y)+.31*cos(u*9*pi+.058*y)
            clearance=.162*max(0,1-abs(n-9)/3)+.124*max(0,1-abs(n-1)/3)
            strip.append((-2.19+14.705*u+.381*cos(y*.123),y-.431*drape*fall,
                          h+clearance+.112*drape+fall*.49*sin(u*3.5*pi)))
        row=b.verts(strip)
        if last:
            for n in range(len(path)-1):
                ink=i[6] if j in (3,5,20) or n==13 else c.sky[4] if j in (1,22) else c.sky[5]
                a,b0=last[n:n+2]
                d,e=row[n:n+2]
                b.face([a,b0,e,d],ink)
        if j==0 or j==22:
            b.bend(strip,.138,c.sky[4],6)
        last=row
    for x0 in (-28.519,-15.122):
        b.bore((x0,12.508,10.14),(x0,12.508,15.439),.411,c.iron[4],9)
    b.bend([(-28.519,12.508,12.118),(-28.519,12.508,15.231),(-27.832,12.508,16.068),
            (-15.752,12.508,16.068),(-15.122,12.508,15.314),(-15.122,12.508,12.118)],.481,i[5])
    for x0 in (-26.013,-7.132):
        b.bore((x0,-12.443,9.882),(x0,-12.991,12.296),.478,c.iron[4],8)
    b.front((-16.519,-13.112,12.568),(21.61,1.832,4.598),1.271,i[6])
    b.front((-16.519,-13.959,12.553),(20.971,.309,3.757),1.042,t[2])
    for x0 in (-23.2,-9.81):
        b.front((x0,-14.171,12.58),(4.845,.365,1.045),.489,t[6])
    heart(b,(-16.519,-14.084,12.508),1.763,c.plum[2],c.plum[5])
    b.finish()


def lamp():
    b=Joinery("Daylight",c)
    i=c.ivory
    t=c.teal
    x=-11.792
    y=12.273
    b.lathe((x,y,9.299),[(0,.912,t[2]),(5.391,.887,t[3]),(6.1,.914,i[4]),
            (14.173,.591,c.iron[5]),(15.179,.807,i[5]),(16.239,.713,t[3])],10)
    elbow=[(x,y,25.296),(-3.829,10.191,28.189),(-6.419,1.961,27.416)]
    for a,d in zip(elbow,elbow[1:]):
        b.bore(a,d,.727,i[5],9)
    for u,v,z in elbow:
        b.lathe((u,v,z-1.043),[(0,.902,t[2]),(.488,1.237,t[4]),(1.588,1.237,i[6]),
                (2.008,.924,t[3])],12)
    axis=Vector((-.484,-.383,-1)).normalized()
    pivot=Vector(elbow[-1])+1.831*axis
    b.bore(elbow[-1],pivot,.587,c.iron[4],10)
    b.lathe(pivot,[(0,1.698,c.iron[3]),(.574,3.214,t[3]),(1.717,4.129,i[6]),
            (2.439,4.008,i[5]),(2.662,3.688,t[5]),(2.711,3.401,c.iron[4])],24,axis)
    aim=Z.rotation_difference(axis)
    for j in range(7):
        delta=Vector((0,0,2.667))
        if j:
            delta+=ray(j*tau/6)*2.071
        b.lathe(pivot+aim@delta,[(0,1.044,t[3]),(.234,.856,c.cool),
                                (.418,.637,c.cream)],10,axis)
    b.finish()


def monitor():
    b=Joinery("Bedside",c)
    x=23.466
    i=c.ivory
    t=c.teal
    for s in (-1,1):
        for j in (-1,1):
            caster(b,x+4.783*j,8.012*s,1.527+.425*j*s,c)
    b.eased((x,0,3.735),(15.053,22.273,1.951),1.66,t[2])
    b.eased((x,0,4.811),(14.751,21.978,.732),1.848,t[4])
    b.eased((x,0,8.17),(13.716,20.15,7.142),1.772,i[3])
    for j in range(2):
        z=6.881+3.207*j
        b.front((x,-9.969,z),(11.967,1.198,2.911),.614,i[6])
        b.front((x,-10.677,z+.415),(4.189,.464,.648),.299,t[3])
    b.eased((x,0,12.331),(15.331,22.147,1.781),1.324,t[3])
    b.eased((x,0,13.171),(14.838,21.714,.596),1.131,i[6])
    b.eased((x,3.943,14.304),(12.019,9.272,1.737),1.134,c.iron[3])
    b.front((x,3.349,19.257),(14.993,10.211,10.197),1.692,t[3],n=5)
    console(b,x,-1.602,19.754,14.91,9.172,c)
    b.eased((x,-6.434,13.738),(12.583,6.177,.914),1.232,t[2])
    for n in range(4):
        u=x+(n-1.5)*2.783
        b.lathe((u,-6.434,14.13),[(0,1.123,c.iron[4]),(.364,1.157,c.iron[2]),
                (.681,.939,c.plum[5] if n==3 else i[6])],10)
    b.bend([(19.725,5.671,20.931),(16.13,6.424,20.447),(15.499,7.412,17.381),
            (15.516,9.731,13.551),(15.237,12.679,11.621),(14.543,13.074,9.432),
            (12.412,12.518,9.217),(10.887,11.437,10.197)],.206,c.iron[3],7)
    for n in range(4):
        b.front((x+4.591,3.637,16.207+.685*n),(6.228,4.259,.299),.121,t[2],2)
    b.finish()


trolley()
lamp()
monitor()
export(MODELS/"northstar_furnishings"/"recovery.glb")
room_studio(scene,source,studio,c,"recovery",[(n,0,0,0) for n in ["Examination","Daylight","Bedside"]],
            camera=(17,-94,79),focus=(0,-.742,12.667),lens=53,depth=62,back=22,wall=26,
            width=1408,height=848,samples=16)
