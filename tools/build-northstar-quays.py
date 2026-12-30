"""Mississippi banks • hand-split granite, limestone and lock hardware.

Each piece is four 8px cells wide, rooted at the current waterline. The client
fits its vertical datum to the actual retaining wall, including on terraces.
"""
from math import pi, sin
from pathlib import Path
from random import Random
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import SOURCE, MODELS, begin, export, ramp
from northstar_housewares import HousePaint, Joinery, Y

scene, group, studio = begin("Mississippi • granite and silver limestone")
c = HousePaint()
pink = ramp("Split rose granite", "2d2630 483d46 6b5155 825f5d 9f7266 b98b79 d1a691 e7c2a6")
silver = ramp("River limestone", "202231 323342 504952 766763 998476 b09981 c4b299 ddd2b9")
blue = ramp("Waterline", "142332 263541 374350 455361 5c6772 81818b 9898a3")
patina = ramp("Old mooring bronze", "101823 1a2931 233e41 305758 397568 5e9579 96b592")
powder = ramp("Snow", "596886 7689a5 8ba1ba abc1d2 c9dbe6 e1ebf4 f0f7fa")


def ashlar(b, x, z, w, h, palette, level, depth, rng):
    # Two narrow broken arrises catch the sun. Each center projects a
    # different distance so the blocks have real changing shadows at dusk.
    r = min(.38, w*.14, h*.17)
    loop = [(0,r),(r,0),(w-r,0),(w,r),(w,h-r),(w-r,h),(r,h),(0,h-r)]
    outer = b.verts((x+a, .148, z+d) for a,d in loop)
    inner = b.verts((x+a, -depth, z+d) for a,d in loop)
    split = b.verts((x+a+(1.-a*2/w)*rng.uniform(.14,.31),-depth-rng.uniform(.14,.32),
                     z+d+(1.-d*2/h)*rng.uniform(.12,.28)) for a,d in loop)
    b.connect(outer,inner,palette[level-2])
    b.connect(inner,split,[palette[level+v] for v in (-1,-2,-1,-1,0,1,0,-1)])
    b.face(split,palette[level])


def wall(name, stone, seed):
    b = Joinery(name,c)
    rng = Random(seed)
    b.box(16.,-.132,7.84,32.,.612,16.21,stone[1])
    # Staggered head joints alternate at the quoins of a full reach.
    heights = [-.51,2.192,5.34,8.453,11.61,14.36]
    for j,(low,high) in enumerate(zip(heights,heights[1:])):
        joints = [0., 4.81, 13.02, 20.65, 28.41, 32.] if j%2 else [0.,8.21,16.37,24.09,32.]
        for i,(l,r) in enumerate(zip(joints,joints[1:])):
            key = 2+min(2,j)+rng.choice([0,0,1])
            ashlar(b,l+.042,low+.045,r-l-.085,high-low-.108,
                   blue if j<1 else stone,key,rng.uniform(.82,1.21),rng)
    b.eased((16.,-.72,14.581),(32.,2.078,.41),.082,stone[3],n=1)
    # Broad cap stones return onto the narrow non-walkable shore band.
    for i in range(4):
        x = 4.+8*i
        b.eased((x,1.97,15.67),(7.946,7.66,1.803),.205,stone[5+rng.randint(0,1)],n=2)
        b.eased((x,-1.812,15.83),(7.863,.21,.649),.086,stone[6],n=1)
    b.finish()


def arch():
    b = Joinery("Spillway",c)
    # Shadowed opening with a ring of individually keyed voussoirs.
    b.front((16.,-1.536,2.564),(9.217,.422,6.04),.577,c.iron[0],n=2)
    b.bore((16.,-1.46,5.46),(16.,-1.73,5.46),4.591,c.iron[0],28)
    for sign in (-1,1):
        for j in range(2):
            b.front((16.+sign*5.11,-1.472,1.158+j*2.821),(1.689,2.241,2.693),
                    .176,silver[4+j],n=1)
    for j in range(11):
        r = 6.21 if j!=5 else 6.827
        b.arch(16.,-.963,5.36,r,r-4.381,1.54+.09*(j%3),silver[5+j%2],
               j*pi/11+.005,(j+1)*pi/11-.005,3)
    for j in range(-3,4):
        x = 16.+1.213*j
        top = 5.7+(4.36**2-(1.213*j)**2)**.5
        b.bore((x,-1.922,-.2),(x,-1.922,top),.204,patina[2],7)
    for z in (1.31,5.452):
        b.eased((16.,-2.071,z),(9.341,.57,.478),.097,patina[4],n=1)
    b.finish()


def ring():
    b = Joinery("Mooring",c)
    for j in range(4):
        b.front((16.,-1.447,1.352+j*3.625),(6.972-j*.31,2.461,3.5),
                .306,silver[3+j%2],n=2)
    b.front((16.,-2.62,10.45),(3.928,.725,4.324),.435,patina[2],n=2)
    for x in (14.74,17.26):
        for z in (9.048,11.82):
            b.bore((x,-2.86,z),(x,-3.207,z),.342,c.gold[2],7)
    b.bore((16.,-2.88,10.41),(16.,-4.038,10.41),.836,patina[3],10)
    b.hoop((16.,-3.628,7.81),2.48,.44,c.gold[2],Y,20,6)
    b.hoop((16.,-3.667,7.81),2.21,.163,c.gold[4],Y,20,5)
    b.finish()


def sill():
    b = Joinery("Snow",c)
    for i in range(4):
        b.eased((4.+8*i,1.97,16.684),(7.99,7.363,.941+.082*sin(i*3.19)),
                .506,powder[5],n=3)
    b.finish()


wall("Granite",pink,372)
wall("Limestone",silver,64)
arch()
ring()
sill()
export(MODELS / "northstar_furnishings" / "quays.glb")
for obj in group.objects:
    obj.location.x = 36. if obj.name in ("Limestone","Mooring") else 0.
    if obj.name == "Snow":
        obj.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "quays.blend"),compress=True)
