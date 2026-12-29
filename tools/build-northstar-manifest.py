"""Port of Duluth inbound freight. Lift bridge trusses, marked timber crates and dispatch time."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, channels, room_studio
from northstar_mailroom import folders, mail, parcel
from northstar_rail import clock_face, compass, enamel


scene,source,studio=begin("Duluth receiving platform")
c=HousePaint()
enamel(c)
a,t,m,i,o,g=c.gold,c.tin,c.claret,c.iron,c.oak,c.juniper


def crate(name,w,d,h,quantity):
    b=Joinery(name,c)
    b.eased((0,0,h*.5),(w-1.901,d-1.862,h-1.717),.784,c.walnut[2])
    for j in range(5):
        x=(j-2)*(w-2.712)/5
        b.eased((x,0,h-1.441),((w-2.79)/5,d-2.197,1.089),.168,o[3+j%2],n=1)
        for s in (-1,1):
            b.eased((x,s*(d*.5-1.331),h*.5),((w-2.79)/5,1.027,h-2.183),.136,o[3+j%2],n=1)
            y=(j-2)*(d-2.716)/5
            b.eased((s*(w*.5-1.361),y,h*.5),(1.046,(d-2.814)/5,h-2.181),.131,c.ash[3+j%2],n=1)
    for s in (-1,1):
        for u in (-1,1):
            x,y=s*(w*.5-1.321),u*(d*.5-1.372)
            b.eased((x,y,h*.5),(2.714,2.717,h),.264,o[5],n=2)
            for top in (1.078,h-1.078):
                b.bore((x,u*(d*.5-.407),top),(x,u*(d*.5+.19),top),.372,i[2],8)
            strap=s*(w*.5-4.633)
            b.box(strap,y+u*.896,h*.5,1.212,1.037,h,i[2])
            b.box(strap,0,h-.414,1.194,d-.114,.842,i[3])
            b.box(strap,y+1.371*u,h-2.634,1.553,.417,1.842,a[3])
        for top in (1.147,h-1.147):
            b.eased((0,s*(d*.5-1.042),top),(w-3.141,1.741,2.258),.244,o[4])
            b.eased((s*(w*.5-1.042),0,top),(1.741,d-3.141,2.257),.222,o[4])
        b.box(s*(w*.5-.652),0,h*.5,1.131,d-3.091,1.581,c.ash[4])
        b.eased((0,s*(d*.5-1.197),h-.422),(w-2.729,1.712,.821),.211,c.ash[4])
    # Hand stenciled count and direction arrows belong to the crate.
    b.front((0,-d*.5+.586,h*.5),(w*.443,.547,h*.438),.412,c.pan[5])
    for j in range(quantity):
        x=(j-(quantity-1)*.5)*2.127
        b.box(x,-d*.5+.196,h*.474,.643,.293,h*.187,t[2])
        b.relief([(x-1.042,h*.535),(x,h*.67),(x+1.042,h*.535)],-d*.5+.344,.297,t[2])
    for k in range(3):
        b.box((k-1)*2.068,0,h-.679,.839,d*.393,.667,m[3] if k==1 else c.pan[5])
    b.finish()


def platform():
    b=Joinery("Platform",c)
    for z,w,d,h,ink in [(.773,94.124,62.741,1.545,t[1]),(2.464,93.866,62.334,1.978,t[3]),
                        (3.712,94.716,63.031,.65,a[3]),(4.412,94.672,62.944,.884,o[3])]:
        b.eased((0,0,z),(w,d,h),1.522,ink)
    for j in range(15):
        b.eased(((j-7)*6.168,0,5.126),(6.094,60.273,.617),.173,c.ash[3+j%2])
    for s in (-1,1):
        for h,w,dz,ink in [(10.936,2.451,11.127,t[3]),(17.026,2.451,.943,t[4]),
                          (17.731,2.934,.715,a[3])]:
            b.eased((s*45.728,1.386,h),(w,54.693,dz),.262,ink)
        b.eased((0,s*30.618,5.468),(92.418,1.471,.944),.264,a[3])
    b.eased((0,28.331,13.411),(93.388,4.262,16.017),.964,t[2])
    b.eased((0,28.331,21.843),(93.661,4.489,1.447),.412,t[4])
    b.box(0,25.989,22.052,92.137,.512,.681,a[4])
    for x in (-43.671,-.831,43.671):
        for side in (-1,1):
            post=x+side*1.647
            b.eased((post,27.929,23.017),(1.419,4.833,34.174),.307,t[3])
            b.box(post,25.476,23.231,.741,.391,32.128,t[4])
        for z in (18.448,35.115,39.727):
            b.eased((x,27.928,z),(5.713,5.251,1.097),.266,a[3])
        b.lathe((x,27.929,40.174),[(0,1.927,t[2]),(.786,1.973,a[4]),(1.113,1.319,c.lit),
                 (3.342,1.333,c.glaze),(3.822,1.726,t[3]),(5.471,.151,t[3])],n=11)
    for x in (-22.24,21.498):
        b.eased((x,28.122,35.213),(42.332,3.428,1.353),.327,t[3])
        for k in range(6):
            p=x+(k-3)*6.582
            b.bore((p,27.447,23.046 if k%2==0 else 34.713),
                   (p+6.582,27.447,34.713 if k%2==0 else 23.046),.742,t[4],6)
            b.bore((p,27.19,23.046 if k%2==0 else 34.713),
                   (p,26.721,23.046 if k%2==0 else 34.713),.677,a[4],7)
    b.finish()


def dispatch():
    b=Joinery("DispatchClock",c)
    for s in (-1,1):
        b.front((s*5.377,0,-10.419),(3.913,4.312,10.112),1.241,t[3])
        b.front((s*5.377,-2.217,-11.091),(1.112,.941,7.274),.531,a[3])
    b.eased((0,0,-15.774),(21.377,9.792,1.929),1.151,t[2])
    b.eased((0,0,-14.523),(20.736,9.132,.721),.918,a[3])
    b.lathe((0,2.351,0),[(0,10.726,t[2]),(.813,11.762,t[3]),
             (4.729,11.893,t[4]),(5.214,11.419,a[3]),(5.427,10.743,a[5]),
             (5.122,10.113,i[2]),(4.996,9.763,c.pan[6])],n=40,axis=-Y)
    for j in range(60):
        v=Vector((sin(j*tau/60),0,cos(j*tau/60)))
        p=Vector((0,-2.851,0))
        b.bore(p+v*9.266,p+v*(7.583 if j%5==0 else 8.951),.261 if j%5==0 else .112,t[1],7)
    b.bore((0,-2.852,0),(0,-3.522,0),.991,m[3],13,.614)
    compass(b,(0,-2.898,-4.137),1.484,a)
    b.finish()
    clock_face(c,"PortDial",0,2.734,9.769)


crate("Shipping",19.282,21.714,23.714,3)
crate("Receiving",19.289,20.463,13.972,1)
crate("Transfer",17.631,26.648,18.623,2)
platform()
dispatch()
export(MODELS/"northstar_furnishings"/"manifest.glb")
clock_face(c,"PortHands",0,2.734,9.769,studio=True)
items=[("Platform",0,0,0),("Shipping",-32.82,13.057,5.431),("Receiving",-32.63,-9.817,5.431),
       ("Transfer",-10.492,2.551,5.431,-.033),("log",21.812,-11.528,5.431,-.055,2.249)]
items.extend((name,21.491,17.647,22.169) for name in ("DispatchClock","PortDial","PortHands"))
room_studio(scene,source,studio,c,"manifest",items,camera=(47,-146,106),
            focus=(0,0,17.214),lens=45,back=34,depth=105,wall=73,width=1622,height=1037,
            references={"stationery":["log"]})
