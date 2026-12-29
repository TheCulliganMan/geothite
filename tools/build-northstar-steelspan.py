"""Short timber walks of the North Shore. Black stone footings and pierced, patinated guardrails."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North Shore walks")
c=HousePaint()

from northstar_art import aim, light, preview, ramp
from northstar_navigation import rotate
import bpy


cedar=ramp("Silvered cedar","30252b 47383c 6c5047 947162 a78568 b58f6a d3ac80 e9c99b",.88)
stone=ramp("Vesicular basalt","161520 25242c 38343e 4c4a50 626069 807b78 a19281 b2a191",.9)
iron=ramp("Marine green","0a1923 0e2530 193238 144943 2a655c 408475 71b393",.37,.43)


def panels(index):
    b=Joinery("Bays" if index else "Plates",c)
    b.box(0,0,-2.128,95.928,31.999,3.724,cedar[0])
    for j in range(8):
        y=-14+4*j
        x0=-17.419*(1 if j%3 else -1)
        cut=x0+.133*(j-3.27) if not index else -x0
        for k,(l,r) in enumerate([(-47.944,cut-.043),(cut+.043,47.944)]):
            tint=(j*7+index*5+k*4)%11
            pigment=cedar[3 if tint==3 else 5 if tint in (7,1,6) else 4]
            b.eased(((l+r)/2,y,-.611),(r-l,3.93,1.222),.169,pigment,.083,2)
            for x in (l+.978,r-.978):
                b.bore((x,y,-.041),(x,y,.066),.186,c.iron[2],7,.172)
            # A V of heartwood on each cut end, one dark pin knot per board.
            p=l+3.817
            b.panel([(p,y+1.513,.022),(p+4.9,y+1.463,.022),
                     (p+9.2,y+1.567,.022),(p+3.4,y+1.716,.022)],cedar[3])
            if (j+k+index)%3==0:
                x=(l+r)*.5
                b.eased((x,y-.37,-.179),(1.926,.712,.403),.351,cedar[3],.012,2)
    for s in (-1,1):
        b.eased((44.212*s,0,-3.26),(7.431,31.988,6.731),.423,stone[2],n=2)
        b.box(s*41.928,0,-4.244,5.882,31.976,5.98,iron[1])
        for j in range(4):
            b.eased((s*43.773,j*8-11.988,-1.913),(8.293,7.887,4.746),.283,
                    stone[3+(j+index)%3],n=2)
            b.eased((s*46.943,j*8-11.988,-5.667),(1.947,7.893,2.871),.284,stone[2+j%2],n=2)
        b.box(s*34.619,0,-.279,1.381,31.96,.714,iron[2])
        b.box(s*34.619,0,.081,.463,31.948,.045,c.gold[3])
        for j in range(7):
            b.eased((s*36.387,-12.882+4.294*j,.045),(1.45,.439,.18),.219,c.iron[2],n=2)
    b.finish()


def post():
    b=Joinery("Pylon",c)
    b.eased((0,0,1.086),(6.586,6.318,2.36),.831,stone[4])
    b.eased((0,0,2.369),(5.785,5.716,.68),.517,stone[6])
    b.eased((0,0,3.189),(4.432,4.432,1.177),.453,iron[2])
    b.eased((0,0,8.12),(3.577,3.577,9.462),.351,iron[3])
    for a in range(4):
        rotate(b,a*pi/2)
        b.front((0,-1.788,8.322),(2.429,.267,7.04),.343,iron[1])
        b.front((0,-1.921,8.261),(1.806,.194,6.257),.329,iron[4])
        b.bore((0,-2.017,10.714),(0,-2.227,10.714),.431,c.gold[4],7)
        b.bore((0,-2.017,5.853),(0,-2.227,5.853),.431,c.gold[3],7)
    rotate(b)
    for z,w,h,ink in [(4.08,4.078,.42,c.gold[3]),(12.385,4.32,.732,iron[2]),
                      (13.297,4.88,1.082,iron[4]),(13.972,4.851,.346,c.gold[3])]:
        b.eased((0,0,z),(w,w,h),.369,ink,n=2)
    b.lathe((0,0,0),[(14.07,3.1,iron[1]),(14.46,3.11,iron[3]),(15.673,1.192,iron[5]),
      (15.81,.968,c.gold[5]),(16.183,.647,c.gold[4])],8,smooth=False)
    b.finish()
    b=Joinery("PylonSnow",c)
    b.lathe((0,0,0),[(14.544,3.063,c.ivory[4]),(15.203,2.744,c.ivory[6]),
         (16.519,1.081,c.ivory[6]),(16.691,.447,c.ivory[5])],10)
    b.finish()


def rail():
    b=Joinery("Truss",c)
    b.eased((0,0,1.118),(31.972,4.243,1.508),.227,stone[3],n=2)
    b.eased((0,0,2.004),(31.992,3.737,.613),.29,stone[5],n=2)
    for z in (3.18,11.674):
        b.eased((0,0,z),(31.964,1.946,1.076),.227,iron[3],n=2)
        b.eased((0,0,z+.56),(31.967,2.26,.361),.184,iron[4],n=2)
    b.eased((0,0,12.887),(31.968,2.869,1.063),.427,c.ash[4])
    for s in (-1,1):
        # Repeated pierced diamond and bowed shoulder.
        b.bore((s*3.84,0,3.28),(s*3.84,0,11.538),.256,iron[3],7)
        for t in (-1,1):
            start=Vector((s*4.,0,7.23+t*.147))
            path=[start+Vector((s*10.061*u,0,t*4.137*sin(u*pi/2))) for u in [0,.2,.4,.58,.8,1]]
            b.bend(path,.273,iron[3],7)
        b.bore((s*14.31,0,3.28),(s*14.31,0,11.634),.342,iron[3],7)
    b.bend([Vector((x,0,z)) for x,z in [(0,11.492),(3.733,7.495),(0,3.563),
                                        (-3.733,7.495),(0,11.492)]],.359,c.gold[3],7)
    b.bore((0,-.31,7.497),(0,.31,7.497),1.281,c.gold[4],8)
    b.bore((0,-.458,7.497),(0,.458,7.497),.887,c.juniper[3],8)
    b.finish()
    b=Joinery("TrussSnow",c)
    b.eased((0,0,13.588),(31.965,2.773,.643),.434,c.ivory[6],n=2)
    b.finish()


panels(0)
panels(1)
post()
rail()
export(MODELS/"northstar_furnishings"/"steelspan.glb")
source.hide_render=True
source.hide_viewport=True
def placed(name,x,y,a=0.,scale=1.):
    obj=source.objects[name].copy()
    studio.objects.link(obj)
    obj.location=(x,y,0)
    obj.rotation_euler.z=a
    obj.scale=(scale,1.,1.)


for i in range(2):
    placed("Bays" if i else "Plates",0,16-32*i)
    for side in [-1,1]:
        placed("Truss",41.947*side,14.44-28.88*i,pi/2,.904)
for y in [-28.481,0,28.481]:
    for side in [-1,1]:
        placed("Pylon",41.947*side,y)
b=Joinery("Quay study",c)
b.box(0,0,-11.626,490,490,7.848,c.teal[3])
for s in (-1,1):
    b.box(0,79.43*s,-6.115,157,95,12.128,c.wool[3])
obj=b.finish()
source.objects.unlink(obj)
studio.objects.link(obj)
cam=bpy.data.objects.new("Approach",bpy.data.cameras.new("Approach"))
studio.objects.link(cam)
cam.location=(113,-117,135)
cam.data.lens=51
aim(cam,(0,0,3))
scene.camera=cam
scene.world=bpy.data.worlds.new("Lake")
scene.world.color=(.269,.383,.516)
light("Afternoon",(-60,-63,77),(0,0,2),(1,.721,.542),90880,51)
light("Ripples",(72,-41,63),(0,0,1),(.57,.782,1.),46400,74)
preview("steelspan",width=1254,height=815,samples=16)
