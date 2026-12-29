"""Check-in runner with folded selvages, split pine and two-way path marks."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Woven crossings")
c=HousePaint()

from northstar_gates import case, compass, miniature


def textile(name,w,wool,edge,pattern):
    b=Joinery(name,c)
    b.eased((0,0,.142),(w-.691,31.82,.284),.862,wool[1])
    b.eased((0,0,.268),(w-1.527,31.587,.134),.647,wool[3])
    for sign in (-1,1):
        for y,d,col in [(14.346,2.514,wool[2]),(13.273,.432,edge[4]),
                        (12.12,.46,c.ivory[4]),(11.322,.613,wool[4])]:
            b.box(0,sign*y,.361,w-1.856,d,.043,col)
        for i in range(int(w/4)-1):
            x=-w*.5+4+i*4
            b.box(x,sign*14.591,.401,1.332,1.352,.052,edge[4],pi/4)
        for j in range(20):
            b.box(sign*(w*.5-.776),-14.291+j*1.491,.236,1.472,.87,.163,wool[4+j%2])
        b.box(sign*(w*.5-1.792),0,.363,.557,23.053,.06,edge[4])
    def patch(path,z,col):
        area=sum(x*r-y*q for (x,y),(q,r) in zip(path,path[1:]+path[:1]))
        b.panel([(x,y,z) for x,y in path[::1 if area>0 else -1]],col)
    def stripe(q,t,h,col):
        delta=Vector(t)-Vector(q)
        center=(Vector(q)+Vector(t))*.5
        rot=Vector((1,0)).angle_signed(delta)
        b.box(center.x,center.y,.391,delta.length+.116,h,.066,col,-rot)
    if pattern=="Prairie":
        for j in range(19):
            x=(j-9)*4.713
            for i in range(3):
                v=(i-1)*6.714
                b.eased((x,v,.439),(3.733,5.576,.216),.791,wool[2] if j%2 else wool[4],n=2)
                for k in (-1,0,1):
                    b.box(x+1.066*k,v,.591,.368,3.927,.147,wool[1])
        for s in (-1,1):
            for j in range(2):
                v=(3.486+j*3.663)*s
                patch([(-7,v),(0,v+s*3.956),(7,v),(7,v-s*2.12),(0,v+s*1.836),(-7,v-s*2.12)],.679,c.ivory[5])
    else:
        n=int(w/16)-1
        for j in range(n):
            x=(j+.5-n/2)*16
            if j==n//2:
                continue
            if pattern=="Cedar":
                for s in (-1,1):
                    stripe((x-7,s*7.196),(x+1,s*4.425),1.092,wool[6])
                    stripe((x+1,s*4.425),(x+9,s*7.196),1.092,wool[6])
                continue
            b.box(x,-6.116,.416,1.523,4.811,.096,edge[4])
            for i in range(3):
                y=-5.134+i*3.264
                u=6.183-i*1.854
                patch([(x-u,y),(x,y+6.751-i*.199),(x+u,y)],.511+i*.058,
                      (wool if j%2 else edge)[4+i])
                patch([(x,y),(x,y+6.751-i*.199),(x+u,y)],.54+i*.058,edge[4])
        if pattern=="Cedar":
            for s in (-1,1):
                u=s*(w*.5-6.123)
                stripe((u-2*s,3.865),(u+2*s,0),1.49,edge[5])
                stripe((u-2*s,-3.865),(u+2*s,0),1.49,edge[5])
        # Eight-pointed quilt star references the beacon at the field lab.
        for i in range(8):
            u=ray(tau*i/8)
            v=Vector((-u.y,u.x,0))
            tip=u*(9.963 if i%2==0 else 6.861)
            for s in (-1,1):
                p=3.981*u+2.023*s*v
                patch([(0,0),(tip.x,tip.y),(p.x,p.y)],.674+i*.009,
                      c.ivory[5] if s==1 else edge[4])
        b.box(0,0,.811,3.328,3.328,.069,edge[3],pi/4)
    b.finish()


textile("Source",96,c.juniper,c.sun,"Pines")
textile("Forest",96,c.walnut,c.oak,"Pines")
textile("Carry",128,c.teal,c.gold,"Cedar")
textile("TwoWay",96,c.iron,c.ash,"Prairie")
export(MODELS/"northstar_furnishings"/"crossweave.glb")
room_studio(scene,source,studio,c,"crossweave",
            [("Source",-65,17,0),("Forest",65,17,0),("Carry",-64,-17,0),("TwoWay",65,-17,0)],
            camera=(11,-69,245),focus=(0,-1,0),lens=34,back=51,wall=59,depth=111,
            width=1568,height=688,samples=13)
