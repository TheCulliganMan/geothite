"""Flotation equipment and an iron swivel vise for the five Duluth suppliers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Canal Park • Gear")
c=HousePaint()


def vest():
    b=Joinery("Vest",c)
    j=c.sun
    b.eased((0,.649,.363),(10.867,6.567,.726),1.287,c.iron[2])
    b.bore((0,.741,.697),(0,.741,9.418),.317,c.gold[3])
    b.bore((-4.786,.584,8.215),(4.786,.584,8.215),.339,c.oak[4])
    b.front((0,1.696,5.243),(9.046,1.353,7.286),1.322,j[2])
    for s in [-1,1]:
        x=s*2.941
        b.front((x,-.279,4.432),(5.369,3.139,7.443),.968,j[4])
        b.front((s*3.387,-.267,8.139),(3.447,2.744,5.575),1.351,j[4])
        b.bend([(s*3.246,.941,6.21),(s*3.424,1.34,9.227),
                (s*3.39,.193,9.735),(s*3.387,-.422,9.363)],1.251,j[4],9)
        b.front((s*3.34,-1.666,8.702),(2.147,.312,1.535),.292,c.wool[6])
        b.front((x,-1.943,4.994),(4.077,.395,1.665),.318,j[3])
        b.front((x,-2.172,5.236),(3.462,.128,.297),.118,j[5])
        b.front((x,-2.137,6.618),(4.347,.487,.566),.215,c.ivory[6])
    for h in [2.712,7.319]:
        b.eased((0,.184,h),(11.331,4.684,.864),.914,c.iron[1])
        b.front((0,-2.299,h),(2.847,.621,1.345),.249,c.iron[3])
        b.front((.004,-2.675,h),(1.679,.278,.953),.169,c.ivory[4])
    b.finish()


def ring():
    b=Joinery("Ring",c)
    b.eased((0,0,.479),(11.662,5.723,.957),.696,c.teal[2])
    for s in [-1,1]:
        b.bend([(s*3.763,1.964,.671),(s*3.763,1.068,3.227),(s*3.763,-1.675,3.227),
                (s*3.763,-1.964,4.663)],.276,c.gold[4])
    p=Vector((0,.241,6.406))
    # Four waxed marker bands on the actual tube and a second grab line.
    last=None
    for i in range(41):
        a=i*tau/40
        d=X*cos(a)+Z*sin(a)
        edge=b.verts(p+d*(4.153+1.375*cos(t)) + Y*(1.375*sin(t))
                     for t in (j*tau/10 for j in range(10)))
        if last:
            b.connect(last,edge,c.red[4] if i%10 in (4,5,6,7) else c.ivory[5])
        last=edge
    b.bend([p+(X*cos(a)+Z*sin(a))*(5.635+.39*cos(4*a)) for a in (i*tau/40 for i in range(41))],
           .164,c.oak[4],6)
    for i in range(4):
        a=i*pi/2+pi/4
        b.hoop(p+(X*cos(a)+Z*sin(a))*4.162,1.571,.164,c.oak[4],-X*sin(a)+Z*cos(a),12,6)
    b.finish()


def vise():
    b=Joinery("Vice",c)
    j=c.juniper
    b.lathe((0,.624,0),[(0,3.755,c.iron[2]),(.578,3.961,j[3]),(1.286,3.697,j[4]),
                (1.568,3.219,c.iron[4]),(2.63,2.548,j[3]),(3.626,3.25,j[4])],14)
    b.eased((-.543,.516,4.521),(9.823,5.154,2.99),.838,j[3])
    b.eased((-.138,.51,5.434),(10.116,4.943,.962),.482,c.iron[4])
    for s in [-1,1]:
        x=s*3.981
        b.eased((x,.616,6.543),(3.191,6.276,5.052),.549,j[3])
        b.eased((x,.609,8.744),(3.448,7.477,1.426),.322,c.iron[4])
        b.eased((s*2.296,.613,8.821),(.597,7.764,1.376),.17,c.ivory[3])
        for k in range(4):
            b.box(x,k*1.641-1.828,9.467,2.572,.183,.066,c.iron[2])
    b.lathe((-6.731,.427,5.964),[(0,.949,c.iron[3]),(.318,1.142,c.ivory[4]),
                  (.546,1.026,c.iron[4]),(1.433,1.028,c.iron[3])],10,X)
    b.bend([(-6.265,-2.489,2.629),(-6.265,3.143,9.062)],.246,c.ivory[4])
    for v in [(-6.265,-2.489,2.629),(-6.265,3.143,9.062)]:
        b.lathe(v,[(-.533,.279,c.gold[3]),(0,.566,c.gold[4]),(.533,.279,c.gold[5])],10)
    b.hoop((-4.592,-4.758,.379),1.034,.379,c.iron[5],Z,14,7)
    b.eased((.353,-4.758,.414),(8.479,.997,.477),.328,c.iron[5])
    for s in [-1,1]:
        b.bend([(4.158,-4.758,.44),(4.819,-4.758+s*1.154,.44),
                (6.258,-4.758+s*1.206,.44)],.442,c.iron[5])
    b.finish()


vest()
ring()
vise()
export(MODELS/"northstar_furnishings"/"returns.glb")
pos=[]
for i,name in enumerate(["Vest","Ring","Vice","bait"]):
    x=(i-1.5)*16
    pos.extend([("Dresser",x,0,0),(name,x,0,7.677)])
room_studio(scene,source,studio,c,"returns",pos,camera=(10,-81,51),focus=(0,0,9.113),lens=46,
            depth=63,back=21,references={"shopfloor":["Dresser"],"outfitter":["bait"]})
