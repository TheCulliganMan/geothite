"""Riverside swim lines for native BUOY cells. Each link is one walking tile."""

from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export
from northstar_districts import District
from northstar_housewares import HousePaint, Joinery, X, Y, Z


def build():
    begin("Minnesota shore | Swim lines")
    m=District(HousePaint())
    # A dark, waterlogged cable just skims the surface between floats.
    rope=Joinery("Line",m.c)
    rope.bend([(0.,0.,1.17),(4.,0.,.473),(8.,0.,.241),
               (12.,0.,.473),(16.,0.,1.17)],.254,m.tin[3],sides=6)
    rope.finish()
    # The alternating painted bands remain wide enough to read at walking scale.
    b=Joinery("Cork",m.c)
    b.lathe((0.,0.,1.136),[(-3.75,.511,m.tin[1]),(-3.34,1.461,m.red[3]),
        (-2.34,1.886,m.red[5]),(-1.04,2.071,m.milk[5]),(1.04,2.071,m.sand[5]),
        (2.34,1.886,m.milk[5]),(3.34,1.461,m.red[5]),(3.75,.511,m.red[3])],n=9,axis=X)
    for d in (-1,1):
        b.bore(X*(d*3.649)+Z*1.136,
               X*(d*4.084)+Z*1.136,.678,m.tin[2],6)
    b.finish()
    # Taller markers terminate each open end and mark changes of direction.
    b=Joinery("End",m.c)
    b.lathe((0.,0.,0.),[(-1.124,2.411,m.tin[1]),(.231,3.322,m.tin[2]),
             (1.241,3.457,m.red[3]),(1.793,3.252,m.milk[4]),(2.737,2.417,m.red[4]),
             (3.672,1.917,m.red[5]),(5.382,1.624,m.milk[6]),(6.934,1.334,m.red[5]),
             (7.479,1.343,m.tin[2])],n=10)
    b.hoop((0.,0.,8.173),.952,.268,m.tin[3],axis=Y,n=9,sides=5)
    b.finish()
    export(MODELS / "northstar_furnishings" / "swimline.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "swimline.blend"),compress=True)


if __name__=="__main__":
    build()
