"""St Cloud Granite Works. Stationary diamond wheel on a twin-rail bridge."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio
from northstar_quarry import feet, mallet, quarry, slab, wheel


scene,source,studio=begin("The stone saw")
c=HousePaint()
quarry(c)
a,f,i,o,r,s=c.gold,c.factory,c.iron,c.oak,c.red,c.shield


def chassis(b):
    feet(b,59.374,26.716,10.169,f)
    b.eased((0,0,5.631),(54.471,22.391,6.913),1.255,i[2])
    for x in (-17.631,-1.562,14.511):
        b.front((x,-11.333,5.816),(15.639,1.241,7.324),.673,f[2])
        for j in range(6):
            b.front((x-4.813+j*1.836,-11.846,5.899),(.662,.732,4.723),.319,i[1])
    b.eased((0,0,10.879),(61.431,28.532,1.832),.993,f[3])
    b.eased((0,0,11.78),(59.03,26.636,.816),.571,i[1])
    for side in (-1,1):
        b.box(0,side*13.235,12.158,59.026,1.347,2.864,f[2])
        b.box(0,side*13.678,13.621,58.981,1.439,.467,f[4])
        b.box(0,side*9.731,12.527,56.136,2.433,.741,i[4])
        b.bore((-28.041,side*9.731,13.221),(28.041,side*9.731,13.221),.743,i[6])
        b.eased((side*29.584,0,12.741),(1.793,27.958,1.849),.231,f[3])
        for j in range(8):
            x=side*(4.214+2.593*j)
            b.bore((x,-13.871,11.676),(x+1.424,-13.871,13.391),.223,s[5],6)
    b.eased((.39,.383,14.49),(38.217,22.191,1.296),.673,i[4])
    slab(b,(0,-.453,16.647),(33.114,15.841,3.018),0,429)
    b.box(-6.756,-.458,18.162,19.513,.249,.061,c.rubber)
    for x in (-17.991,17.991):
        b.eased((x,-3.181,15.913),(2.119,7.776,2.386),.348,a[2])
    b.front((22.412,-12.476,7.811),(12.214,3.732,8.141),.913,s[4])
    b.front((22.412,-14.29,7.811),(11.177,.691,7.217),.736,i[1])
    for j,ink in enumerate([c.cool,c.berry]):
        x=19.443+5.788*j
        b.lathe((x,-14.339,6.559),[(0,1.544,i[4]),(.854,1.518,i[3]),
                (1.114,1.321,ink),(1.448,1.078,ink)],n=10,axis=-Y)
    for j in range(5):
        b.box(18.633+j*1.827,-14.687,9.847,1.081,.433,.91,c.ivory[5] if j<3 else f[4])


def beam(b):
    for side in (-1,1):
        x=side*26.055
        for z,w,d,h,m in [(13.717,7.157,9.32,1.871,i[3]),(15.216,6.447,8.031,1.109,f[4]),
                           (24.523,5.343,6.722,18.736,f[3]),(34.317,6.67,8.227,2.14,f[2]),
                           (36.216,7.339,9.544,2.194,i[4])]:
            b.eased((x,4.138,z),(w,d,h),.677,m)
        b.front((x,.614,24.313),(2.839,1.071,16.137),.731,f[2])
        b.bore((x,-.068,17.046),(x,-.068,31.743),.641,i[5],9)
        for z in (17.271,31.317):
            b.bore((x,-.072,z-.438),(x,-.072,z+.438),1.128,a[3],8)
        b.bore((x,4.14,37.252),(x,4.14,38.211),1.309,i[3],6)
    for h,radius,m in [(33.726,.618,i[3]),(35.134,.961,i[5]),(37.515,.961,i[5])]:
        b.bore((-27.14,3.613,h),(27.14,3.613,h),radius,m,11)
    b.eased((0,6.071,35.397),(56.915,2.121,6.117),.712,i[2])
    b.box(0,6.031,38.659,56.315,2.941,.58,f[4])
    b.bend([(-1.922,5.423,38.131),(-2.331,5.094,41.683),(-6.532,5.318,43.813),
            (-14.336,5.318,44.223),(-21.441,5.318,43.141),(-24.578,5.463,38.749)],
           .683,i[1],sides=8)
    wheel(b,-28.716,4.13,35.329,3.339,-X)


def arbor(b):
    x=1.749
    z=26.744
    b.eased((x,4.733,35.576),(12.619,12.133,9.467),1.182,f[2])
    b.eased((x,4.733,39.857),(13.262,12.714,1.562),.714,f[3])
    b.eased((x,6.111,30.427),(8.616,8.962,10.717),1.17,i[3])
    for j in range(6):
        b.box(x-4.241+j*1.751,5.473,40.853,.987,7.926,.622,i[2])
    b.lathe((x,12.146,z),[(0,2.712,f[1]),(.976,3.814,f[4]),(8.712,3.941,f[2]),
                 (9.761,3.46,a[3]),(10.619,2.34,i[3]),(12.417,1.634,i[1])],n=20,axis=-Y)
    # A thin silver cutting rim is visible below the stationary orange guard.
    b.lathe((x,-.162,z),[(0,7.771,i[4]),(.131,8.247,i[6]),(.371,8.247,i[5]),
                        (.431,7.168,i[4]),(.474,2.416,i[5])],n=48,axis=-Y)
    for j in range(24):
        v=Vector((cos(j*tau/24),0,sin(j*tau/24)))
        p=Vector((x,-.636,z))
        b.bore(p+v*7.18,p+v*8.246,.091,i[2],5)
        if j%2==0:
            b.bore(p+v*5.974,p+v*5.974-Y*.083,.323,i[2],8)
    b.lathe((x,-.509,z),[(0,2.55,i[4]),(.42,2.551,i[3]),(.712,1.516,f[4]),
                   (1.117,1.536,f[3]),(1.331,.876,a[4])],n=10,axis=-Y)
    for side in (-1,1):
        x0=x+side*8.787
        b.bend([(x0,1.663,z+1.379),(x0,1.664,z-.847),
                (x0-side*2.034,.949,z-3.817)],.438,f[4],sides=6)
        b.bore((x0-side*1.821,1.07,z-3.571),(x0-side*2.747,.711,z-4.684),.543,a[4],8,.31)
    outline=[(x+9.238*cos(j*pi/24),z+9.238*sin(j*pi/24)) for j in range(25)]
    b.relief(outline,1.723,3.517,s[3])
    b.bend([(px,-1.721,pz) for px,pz in outline],.326,s[5],sides=6)
    b.front((x,-1.941,z+.326),(19.438,1.217,1.288),.439,s[2])
    b.front((x,-1.996,z+4.721),(8.681,.807,3.512),.742,i[2])
    for j in range(3):
        x0=x-2.461+j*2.014
        b.bore((x0,-2.511,z+3.864),(x0+1.097,-2.511,z+5.512),.287,s[5],7)


b=Joinery("BridgeSaw",c)
chassis(b)
beam(b)
arbor(b)
b.finish()
export(MODELS/"northstar_furnishings"/"sawhouse.glb")
room_studio(scene,source,studio,c,"sawhouse",[("BridgeSaw",0,0,0)],
            camera=(-39,-102,64),focus=(0,.27,20.706),lens=49,back=19,wall=62,
            depth=64,width=1384,height=990)
