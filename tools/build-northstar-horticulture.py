"""Flower show mercantiles. Striped canvas, star lamps and cut paper flags."""

from math import cos, pi, sin
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, bead, export
from northstar_districts import District
from northstar_farmstead import star
from northstar_housewares import HousePaint, Joinery, Y, Z


def roof(m):
    b=Joinery("Frame",m.c)
    silk=Joinery("Canvas",m.c)
    cap=Joinery("Frost",m.c)
    # Side stays attach to the two counter returns. The rigid valance ends
    # behind the vendor. Each seam rises in a curve toward the high mast.
    def point(d,t):
        edge=Vector((32.+d,22.993+10.1*t,24.676+1.193*t))
        delta=1.-abs(d)/32
        return edge+Z*((11.356-1.193*t)*delta**1.384+.23*cos(d*pi/4.))
    for j in range(16):
        l=-32.+4.*j
        r=l+4.
        group= b if j%2 else silk
        color=m.milk[5+j%3] if j%2 else m.milk[6]
        corners=[point(l,0),point(r,0),point(r,1),point(l,1)]
        group.prism(corners,Z*.593,color)
        cap.prism([p+Z*.524 for p in corners],Z*.926,m.snow[6])
        a,q=corners[:2]
        trim=[(a.x,a.z+.271)]
        for k in range(7):
            t=k/6.
            trim.append((a.x+(q.x-a.x)*t,a.z+(q.z-a.z)*t-1.931-1.756*sin(pi*t)))
        trim.append((q.x,q.z+.271))
        group.relief(trim,23.318,.471,color)
        b.bend([(x,22.76,z) for x,z in trim[1:-1]],.16,m.gold[5],sides=6)
        if j:
            b.bore(point(l,0)+Z*.54,point(l,1)+Z*.54,.139,m.gold[5],5)
    for d in (-1,1):
        x=32.+d*28.16
        b.bore((x,26.,.393),(x,26.,24.651),.978,m.sand[2],8)
        b.lathe((x,26.,0.),[(0.,1.524,m.tin[2]),(2.92,1.47,m.sage[2]),(3.514,1.1,m.gold[4])],n=9)
        b.bore((x,23.041,23.766),(x,36.,24.613),.815,m.sand[4],8)
        b.bore((x,23.437,23.761),(x,26.,13.471),.661,m.sand[3],6)
        o=Vector((x,23.892,20.46))
        b.lathe(o,[(-3.356,.322,m.gold[3]),(-2.068,1.675,m.tin[2]),(-1.743,1.758,m.gold[3]),
                   (.371,2.262,m.warm),(2.125,1.664,m.warm),(2.224,2.015,m.tin[3]),
                   (3.09,.435,m.gold[4])],n=8)
        for i in range(4):
            a=i*pi*.5+.69
            v=Vector((cos(a),sin(a),0))
            b.bore(o-Z*1.82+v*1.786,o+Z*1.976+v*2.038,.142,m.gold[4],6)
        # Marquee posts connect the lettering with the center of the pitched canvas.
        x=32.+d*12.111
        b.bore((x,21.651,25.653),(x,24.237,32.765),.531,m.gold[3],7)
    star(b,(32.,22.483,33.817),3.363,m.gold)
    for x in (4.927,59.073):
        b.bore((x,26.,24.113),(x,26.,42.682),.384,m.tin[3],7)
        bead(b,Vector((x,26.,42.12)),Z*2.83,1.109,[m.gold[4],m.gold[6]],sides=7)
    for part in (b,silk,cap):
        part.finish()


def festoon(m):
    b=Joinery("Flags",m.c)
    for x,d in ((4.927,1),(59.073,-1)):
        for i in range(6):
            l = x+d*(.3+i*1.733)
            r = l+d*1.733
            p = Vector((l,26.+.67*sin(i*.861),41.312-i*.241))
            q = Vector((r,26.+.67*sin((i+1)*.861),41.312-(i+1)*.241))
            k = (p-Z*(6.591-i*1.087),q-Z*(6.591-(i+1)*1.087),q,p)
            b.prism(k,Y*.212,m.milk[6])
    b.finish()


def build():
    begin("Flower Show | Minnesota State Fair")
    m=District(HousePaint())
    m.gold=m.c.gold
    roof(m)
    festoon(m)
    export(MODELS / "northstar_furnishings" / "horticulture.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "horticulture.blend"),compress=True)


if __name__=="__main__":
    build()
