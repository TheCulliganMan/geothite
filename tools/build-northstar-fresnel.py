"""Split Rock's weight-driven optic and the Grand Marais electric lantern."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Keeper's light")
c=HousePaint()


def pedestal(b,r,modern):
    metal=c.iron if modern else c.gold
    trim=c.ivory if modern else c.juniper
    # Low octagonal curb with raised facets, dog bolts and access doors.
    b.lathe((0,0,0),[(0,r*.966,c.iron[0]),(.32,r,c.iron[3]),
            (.82,r,c.iron[2]),(1.03,r-.4,metal[3]),(1.09,r*.9,metal[4]),
            (1.14,r*.89,c.iron[1]),(1.35,r*.865,c.iron[4])],16,smooth=False)
    a=r*.724
    b.lathe((0,0,0),[(1.32,a+1.1,c.iron[2]),(1.7,a+.76,metal[3]),
            (1.74,a,metal[5]),(1.88,a-.33,trim[0]),(2.6,a-.33,trim[2]),
            (2.87,a-.66,trim[4]),(2.88,a-1,metal[4])],48)
    for j in range(16):
        t=(j+.5)*tau/16
        v=ray(t)
        u=ray(t+pi/2)
        b.lathe(v*r*.916+Z*1.0,[(0,.56,c.iron[3]),(.16,.56,metal[2]),
                (.18,.38,metal[5]),(.34,.38,metal[4]),(.4,.32,metal[6])],6,smooth=False)
        if j%2==1:continue
        p=v*(a+.45)+Z*1.375
        b.box(*p,r*.133,r*.046,.148,metal[3],t+pi/2)
        for s in (-1,1):
            b.bore(p+u*s*r*.043,p+u*s*r*.043+Z*.184,.157,metal[6],6)
    if modern:
        b.lathe((0,0,0),[(2.85,8.95,c.iron[4]),(3.1,8.68,c.ivory[4]),
            (3.18,8.62,c.ivory[5]),(4.67,8.32,c.ivory[3]),(4.88,8.05,c.iron[5]),
            (5.4,7.64,c.red[4]),(5.64,7.44,c.red[3]),(5.68,6.85,c.iron[1])],40)
        for j in range(18):
            a=j*tau/18
            b.box(*(ray(a)*8.55+Z*3.935),.77,.29,.88,c.iron[1],a+pi/2)
        return
    b.lathe((0,0,0),[(2.87,14.85,c.iron[0]),(3.3,14.18,c.juniper[3]),
        (3.58,13.29,c.juniper[2]),(3.63,11.02,c.gold[3]),(4.13,10.56,c.juniper[1]),
        (5.84,10.56,c.juniper[2]),(6.09,11.2,c.iron[0]),(6.61,11.44,c.gold[4])],48)
    # Pairs of fluted brackets carry the annular drive race.
    for i in range(8):
        a=(i+.5)*pi/4
        v=ray(a)
        b.box(*(v*12.715+Z*4.55),1.68,4.75,2.35,c.juniper[3],a+pi/2)
        b.bore(v*16.02+Z*2.79,v*13.31+Z*5.85,.66,c.iron[2],8,.85)
        b.bore(v*16.08+Z*2.92,v*13.46+Z*5.96,.387,c.gold[3],8,.59)
        b.lathe(v*14.35,[(5.62,.59,c.gold[3]),(5.96,.59,c.gold[4]),(6.06,.48,c.gold[5])],6)
    for s in [-1,1]:
        p=Vector((s*11.137,-11.137,0))
        b.lathe(p,[(2.4,2.98,c.iron[2]),(3.05,2.98,c.juniper[2]),(3.5,2.48,c.juniper[3]),
              (5.17,2.31,c.juniper[2]),(5.27,1.69,c.gold[3]),(5.33,1.2,c.gold[4]),
              (6.28,1.2,c.iron[1]),(6.83,.98,c.iron[3]),(7.02,.85,c.gold[3])],16)


def pinion(b):
    b.lathe((0,0,0),[(5.36,1.87,c.iron[1]),(5.46,1.954,c.gold[3]),
        (6.18,1.954,c.gold[4]),(6.26,1.863,c.gold[5]),(6.3,1.37,c.iron[1])],24)
    for i in range(12):
        t=i*tau/12
        b.box(*(ray(t)*2.19+Z*5.819),.731,.518,.724,c.gold[4],t)
        if i%2:
            b.bore(ray(t)*1.65+Z*6.213,ray(t)*1.65+Z*6.317,.121,c.iron[1],6)
    b.finish()


pinion(Joinery("Pinion",c))


def turntable(b):
    b.lathe((0,0,0),[(6.35,11.27,c.iron[2]),(6.44,13.48,c.gold[3]),
        (6.86,13.7,c.gold[2]),(7.07,13.77,c.iron[0]),(7.26,14.87,c.juniper[3]),
        (7.84,14.87,c.juniper[2]),(8.03,14.51,c.gold[4]),(8.08,13.31,c.gold[5]),
        (8.43,13.25,c.iron[1]),(8.69,13.42,c.gold[4]),(8.78,13.39,c.gold[3])],64)
    b.hoop((0,0,7.53),14.88,.096,c.gold[3],n=64)
    b.lathe((0,0,0),[(5.33,12.11,c.iron[1]),(5.47,13.17,c.gold[3]),
        (6.12,13.17,c.gold[2]),(6.25,13.12,c.gold[4]),(6.49,12.82,c.iron[1])],72)
    for i in range(72):
        a=i*tau/72
        b.box(*(ray(a)*13.44+Z*5.825),.68,.514,.76,c.gold[4],a)
        if i%3==0:
            p=ray(a)*14.921+Z*7.52
            b.bore(p,p+ray(a)*.19,.19,c.gold[5],6,.138)


def ribs(b,r,low,high,bands,modern):
    # Each prism has a steep return cut and a slightly convex outer facet.
    # Gradually pull in the wall at both ends. The prism pitch also reverses
    # above the lamp's focal plane, where it has to bend light downwards.
    profile=[]
    for j in range(bands):
        dz=(high-low)/bands
        z=low+dz*j
        u=(j+.5)*2/bands-1.
        radius=r*(1-.141*u*u)
        offset=.16*u
        profile.extend([(z,radius-.418,c.sky[2]),(z+dz*(.18+offset),radius+.064,c.teal[4]),
                        (z+dz*(.37+offset),radius+.226,c.sky[6]),
                        (z+dz*(.49+offset),radius+.24,c.ivory[6] if j%3==0 else c.teal[7]),
                        (z+dz*(.81+offset),radius-.026,c.teal[5])])
    profile.append((high,radius-.41,c.sky[3]))
    b.lathe((0,0,0),profile,40 if modern else 56,smooth=False)
    zc=(high+low)/2
    # Two opposed bull's-eyes set in annular prisms. The shallow lens
    # in the modern lantern sits clear of the gasket at either end.
    lens=3.92 if modern else 6.93
    for s in [-1,1]:
        v=Y*s
        center=Z*zc+v*r
        ring=c.iron if modern else c.gold
        b.lathe(center,[(-lens*.33,lens*.975,c.iron[1]),(-.22,lens,ring[2]),
                (.38,lens,ring[3]),(.6,lens-.23,ring[5]),(.62,lens*.92,ring[4]),
                (.628,lens*.82,c.iron[1])],40,v)
        b.hoop(center+v*.51,lens*.91,.118,ring[5],v,n=40)
        for i in range(12):
            q=center+(.952*lens)*(Z*cos(tau*i/12)+X*sin(tau*i/12))
            b.bore(q+v*.581,q+v*.725,.118,ring[6],6)
        glass=[(.61,lens*.86,c.sky[1])]
        for i in range(4):
            a=lens*(.866-i*.151)
            z=.66+(.71 if not modern else .37)*(1-(a/lens)**2)
            glass.extend([(z,a,c.teal[2]),(z+.175,a-lens*.032,c.sky[5]),
                (z+.247,a-lens*.069,c.teal[7]),(z+.194,a-lens*.115,c.teal[5])])
        glass.extend([(z+.19,lens*.246,c.gold[3]),(z+.4,lens*.215,c.cream),
                      (z+.487,lens*.171,c.lit),(z+.56,lens*.097,c.cream)])
        b.lathe(center,glass,36,v,smooth=False)
    b.finish()


def carriage(b,r,low,high,modern):
    metal=c.iron if modern else c.gold
    hood=c.red if modern else c.juniper
    # Keep staves clear of the flanged optical ports, including their bolts.
    div=6 if modern else 8
    for i in range(div):
        angle=(i+.5)*tau/div+pi/2
        if not modern and i%4 in (0,3):
            angle+=.258 if i%4==0 else -.258
        v=ray(angle)
        p=v*(r+.641)
        b.bore(p+Z*(low-.28),p+Z*(high+.43),.142 if modern else .185,metal[4])
        for z,s in ((low,-1),(high,1)):
            b.bore(p+Z*(z+s*.32),p+Z*(z-s*.83),.348,metal[4],10,.222)
            b.hoop(p+Z*(z-s*.66),.266,.076,metal[2],n=10,sides=5)
            if modern:continue
            for d in (-1,1):
                pts=[]
                for j in range(7):
                    u=j/6
                    pts.append(ray(angle+d*.169*u*u)*(r+.637)+Z*(z-s*2.81*(1-u)**2))
                b.bend(pts,.126,metal[3])
    for y in (low,high):
        b.lathe((0,0,y),[(-.35,r-.93,c.iron[0]),(-.26,r+.736,metal[2]),
            (.11,r+.744,metal[4]),(.24,r+.673,metal[5]),(.28,r-1.08,metal[3])],48)
        if not modern:
            b.hoop((0,0,y),r+.765,.063,c.gold[6],n=48,sides=6)
    if modern:
        b.lathe((0,0,0),[(5.7,6.98,c.iron[4]),(6.25,7.36,c.iron[1]),
            (6.48,7.41,c.red[4]),(6.69,7.21,c.red[5])],44)
        b.lathe((0,0,0),[(16.54,7.05,c.iron[2]),(16.81,7.43,c.iron[1]),
            (17.18,7.4,c.red[2]),(17.33,7.32,c.red[4]),(18.04,6.45,c.red[5]),
            (18.58,4.45,c.red[4]),(18.76,1.81,c.red[3]),(19.06,1.72,c.iron[2]),
            (19.43,1.43,c.iron[4]),(19.65,1.14,c.ivory[4])],48)
        b.hoop((0,0,18.13),5.93,.108,c.ivory[5],n=44)
    else:
        turntable(b)
        b.lathe((0,0,0),[(30.99,12.61,c.iron[1]),(31.32,13.52,c.gold[3]),
            (31.59,13.58,c.iron[1]),(31.68,13.93,c.gold[4]),(31.98,13.93,c.gold[5]),
            (32.16,13.51,c.gold[3]),(32.77,12.16,hood[3]),(33.69,8.38,hood[4]),
            (34.21,4.7,hood[3]),(34.27,4.17,c.iron[1]),(34.48,4.09,c.gold[3]),
            (34.84,4.09,c.gold[4]),(35.07,3.84,c.gold[5]),(35.123,2.57,hood[1]),
            (35.62,2.4,hood[2]),(35.79,1.97,c.gold[3]),(36.2,1.37,c.gold[5])],64)
        for i in range(16):
            v=ray(tau*i/16)
            path=[v*r+Z*z for r,z in [(13.27,32.246),(12.21,32.779),(8.38,33.681),(4.55,34.19)]]
            b.bend(path,.128,c.gold[3],6)
            p=v*10.54+Z*33.09
            b.bore(p,p+Z*.26,.212,c.gold[5],6,.162)
        for radius,h in ((8.42,33.611),(12.52,32.48)):
            b.hoop((0,0,h),radius,.162,c.gold[4],n=56,sides=6)
    b.finish()


for electric,prefix,dimensions in ((False,"Cliff",(12.62,8.92,30.93,14)),
                                   (True,"Pier",(6.56,6.67,16.55,8))):
    mount=Joinery(prefix+"Pedestal",c)
    pedestal(mount,13.99 if electric else 24.55,electric)
    mount.finish()
    ribs(Joinery(prefix+"Prisms",c),*dimensions,electric)
    carriage(Joinery(prefix+"Carriage",c),*dimensions[:3],electric)

export(MODELS/"northstar_furnishings"/"fresnel.glb")
room_studio(scene,source,studio,c,"fresnel",[
    (name+part,x,y,0,angle if part!="Pedestal" else 0.)
    for name,x,y,angle in (("Cliff",-14,1,-.165),("Pier",27,-9,.36))
    for part in ("Pedestal","Prisms","Carriage")]
    +[("Pinion",-14+s*11.137,1-11.137,0,6*.165) for s in (-1,1)],
    camera=(21,-121,66),focus=(1,-2,15.8),depth=69,wall=64,back=32,
    lens=49,width=1480,height=947,samples=20)
