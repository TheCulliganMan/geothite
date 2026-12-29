"""Cedar Portage canoe, two paddles, pack and shoulder rack."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The carry")
c=HousePaint()

from northstar_gates import case, compass, miniature

from northstar_outpost import backpack, paddle
from northstar_canoe import canoe


def cradle():
    b=Joinery("Carry",c)
    b.eased((0,0,.989),(30.817,29.751,1.978),.972,c.walnut[2])
    b.eased((0,0,1.724),(31.246,30.254,.727),1.092,c.ash[4])
    b.eased((0,0,2.096),(30.521,29.668,.277),.946,c.gold[3])
    b.eased((0,0,2.286),(30.223,29.217,.437),.713,c.juniper[3])
    for sign in (-1,1):
        x=10.887*sign
        b.eased((x,3.382,3.541),(4.864,21.843,2.675),.527,c.ash[3])
        b.eased((x,6.211,11.864),(2.996,4.116,18.782),.373,c.walnut[4])
        b.eased((x,5.783,5.618),(3.134,4.174,1.384),.336,c.walnut[2])
        for z in (4.968,6.276,18.781,21.246):
            b.eased((x,6.193,z),(3.737,4.744,.463),.421,c.gold[3])
        b.bore((x,-4.017,4.286),(x,5.489,12.677),.864,c.ash[4],8)
        b.bore((x,5.974,4.664),(x,12.178,12.742),.729,c.walnut[3],8)
        for z in (7.832,17.564):
            b.bore((x,4.293,z),(x,3.776,z),.404,c.gold[4],10)
    b.eased((0,5.981,13.025),(23.133,2.613,2.82),.72,c.ash[4])
    b.eased((0,5.923,19.881),(23.625,3.188,1.884),.993,c.walnut[3])
    for sign in (-1,1):
        x=sign*8.684
        b.bend([(x,-1.881,24.166),(x,-1.778,21.899),(x,.183,20.494),
                (x,3.312,19.927),(x,6.447,20.51),(x,9.182,22.913),(x,9.708,24.153)],
                .781,c.walnut[3],9)
        b.hoop((x,-1.783,23.574),.809,.148,c.gold[3],n=12)
    b.finish()


def rig():
    b=Joinery("Paddles",c)
    for side in (-1,1):
        paddle(b,pi+.142*side,11.914,.788,1.267,c.sun if side==1 else c.teal,side*4.353)
        x=side*4.001
        b.bore((x,5.186,14.436),(x,.826,14.436),.321,c.walnut[2],9)
        b.hoop((x,.828,14.436),.905,.228,c.gold[3],Z,n=14)
    b.finish()


cradle()
rig()
b=Joinery("Canoe",c)
b.origin=Vector((0,3.916,18.373))
canoe(b,c.plum)
b.origin=Vector()
b.finish()
b=Joinery("Rainpack",c)
b.rotation=Matrix.Rotation(-.112,3,"Z")@Matrix.Scale(.768,3)
backpack(b,(-4.721,-9.874,2.472),c.juniper)
b.rotation=Matrix.Identity(3)
for i in range(5):
    b.hoop((4.633,-10.021,3.049+i*.851),3.324-.155*i,.518,c.wool[3+(i%2)],Z,n=26)
b.finish()

export(MODELS/"northstar_furnishings"/"portagerack.glb")
room_studio(scene,source,studio,c,"portagerack",
            [(name,0,0,0) for name in ("Carry","Canoe","Paddles","Rainpack")],
            camera=(8,-60,49),focus=(0,.471,13.393),lens=47,back=18,wall=51,depth=74,
            width=1072,height=876,samples=18)
