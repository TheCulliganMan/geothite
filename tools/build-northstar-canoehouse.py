"""Detroit Lakes • cedar repair rack with an open hull and a pair of knotted boots."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Shorecraft • Detroit Lakes")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_canoe import canoe
from northstar_districts import clapboards, shingled_pitch
from northstar_outpost import paddle
from northstar_shipyard import cable

b=Joinery("Shorecraft",c)
cap=Joinery("ShorecraftSnow",c)
pine=m.sand
green=m.sage
copper=c.gold


def porch():
    # The warp is in the very last movement column, at x=88.
    rect=(64.717,11.886,94.983,60.887)
    outline(b,cap,rect,.011,2.072,lime[3],.255)
    clapboards(b,m,rect,1.943,23.274,green,milk)
    rotate(b,-pi/2,(94.995,11.886,0))
    b.relief([(0,24.893),(-49,24.893),(-49,30.428),(0,25.912)],.025,30.241,green[3])
    rotate(b)
    for j in range(4):
        w=14.865
        b.eased((88,9.519-j*2.293,1.532-.392*j),(w,2.411,.867),.222,c.ash[5-j%2],n=2)
    b.front((87.95,11.103,12.301),(14.687,1.857,22.128),.772,milk[5],n=3)
    b.front((87.95,10.26,12.179),(12.637,1.369,20.618),.606,tin[2],n=2)
    b.front((87.95,9.66,11.757),(11.939,.856,19.651),.419,m.red[3],n=2)
    b.front((87.95,9.148,15.117),(9.787,.381,10.419),.776,c.ash[1],n=2)
    b.front((87.95,8.935,15.177),(8.746,.241,9.32),.617,c.cream,n=2)
    for k in (-1,1):
        b.box(87.95,8.787,15.212+k*1.585,9.392,.426,.384,c.walnut[3])
        x=87.95+k*2.448
        b.front((x,9.248,5.967),(4.253,.253,5.418),.244,m.red[1],2)
        b.front((x,9.057,5.956),(3.367,.206,4.436),.293,m.red[4],2)
    b.box(87.95,8.837,15.117,.487,.37,9.878,c.walnut[2])
    b.front((92.433,8.971,9.427),(1.293,.398,3.467),.642,copper[3],2)
    b.knob((92.433,8.869,9.427),.847,copper)
    rotate(b,pi/2,(94.117,11.887,0))
    for j in range(3):
        panes(b,8.773+15.544*j,-.153,8.026,10.482,12.157,milk,j==2,False)
    rotate(b)
    # Low shed roof adjoining the taller boat shed, with a hipped drip edge.
    turn=Matrix.Rotation(.093,3,'X')
    for v in range(7):
        x=66.174+4.569*v
        b.eased((x,33.959,28.198),(4.745,57.047,1.729),.259,green[2+v%2],n=2,turn=turn)
        b.eased((x-2.143,33.949,29.059),(.619,57.397,.734),.183,green[5],n=2,turn=turn)
    b.eased((81.783,5.511,25.116),(27.369,1.602,1.917),.352,milk[4],n=2)
    cap.eased((79.742,33.717,29.855),(31.327,57.073,2.04),.994,snow[6],turn=turn)
    lamp(b,m,77.384,10.791,20.033)
    # A small repair token on the closed slats beside the entrance.
    b.front((75.053,10.95,12.765),(6.826,1.193,5.871),.674,c.walnut[3],2)
    star(b,(75.053,10.269,12.765),2.47,copper)


def bow():
    rect=(4.912,19.379,69.668,60.241)
    outline(b,cap,rect,.028,3.371,lime[3],.521)
    clapboards(b,m,rect,3.243,31.274,pine,c.walnut)
    shingled_pitch(b,cap,m,(1.952,9.944,72.273,63.17),33.869,20.775,pine,green,milk,seed=33,thaw=.73)
    for a,p,w in faces(rect)[1:]:
        rotate(b,a,p)
        n=3 if w>50 else 2
        for j in range(n):
            panes(b,(j+.5)*w/n,-.857,9.426,14.878,14.738,milk,j%2==0,False)
        rotate(b)
    # Old inward-folding panels make the boatwright's display window.
    b.front((36.994,18.562,17.696),(54.981,2.349,25.396),.911,c.walnut[2])
    for k in range(6):
        x=14.062+k*9.217
        for j in range(3):
            b.box(x,17.321,10.131+j*7.732,8.09,.483,6.674,m.pane[2+j] if j<2 else m.warm)
        b.box(x-4.527,17.035,17.611,.781,.859,23.716,milk[4])
    for j in (0,1,2,3):
        b.box(37.028,16.895,6.087+j*7.728,56.313,.816,.879,milk[5])
    for x in (8.545,65.629):
        b.eased((x,14.71,17.237),(2.942,8.718,33.97),.421,c.walnut[3],n=2)
        for z in (3.052,28.433):
            b.eased((x,14.698,z),(3.534,9.087,1.403),.479,green[2],n=2)
        lamp(b,m,x,10.241,22.331 if x>50 else 23.337,green)
    for s in (-1,1):
        brace(b,(37.,12.157,49.79),(37.+s*14.3,12.157,35.641),1.597,1.672,c.walnut[2])
    b.eased((37.012,12.171,33.672),(66.441,3.761,3.721),.647,c.walnut[3],n=2)
    b.lathe((37,11.516,44.122),[(0,5.423,c.walnut[2]),(.754,5.496,milk[5]),
                               (1.156,4.89,copper[4]),(1.176,4.331,green[3])],23,-Y)
    paddle(b,.786,44.193,9.054,1.231,m.red,x=37)
    paddle(b,-.786,44.193,8.316,1.236,green,x=37)
    nameboard(b,m,"SHORECRAFT",37.051,10.221,34.197,1.159,green[2],milk[5],copper[4])


def hull():
    # Trestles catch the keel and a pair of broad straps pass underneath.
    for x in (19.4,49.9):
        for sign in (-1,1):
            b.bore((x+sign*3.351,3.631,.218),(x-sign*3.373,3.631,6.213),.768,c.ash[3],7)
            b.bore((x+sign*3.351,13.22,.218),(x-sign*3.373,13.22,6.213),.818,c.ash[3],7)
        b.eased((x,8.357,5.124),(2.418,11.067,1.437),.286,c.ash[4],n=2)
        b.bend([(x,3.621,6.482),(x,5.741,5.659),(x,10.546,5.717),
                (x,13.157,6.968)],.661,c.walnut[2],7)
    b.origin=Vector((34.691,9.626,5.966))
    b.rotation=Matrix.Rotation(.169,3,'X')@Matrix.Scale(1.668,3)
    canoe(b,m.red)
    rotate(b)
    # Repair rack. The narrow serial stripes match the paddles inside.
    for up in (13.538,25.028):
        b.box(56.448,16.601,up,13.295,1.171,1.556,c.ash[2])
    for i,ink in enumerate((c.gold,green,m.red)):
        paddle(b,.074,19.173,15.698,1.424+i*.06,ink,x=51.933+4.487*i)


def knot():
    # The knot instructor found both yellow boots tied together this morning.
    b.eased((72.175,5.623,.426),(12.935,9.377,.814),.933,green[2])
    for j in range(9):
        b.box(66.614+j*1.389,5.517,.847,1.024,8.351,.247,green[4])
    start=Vector((72.221,5.131,6.16))
    for s in (-1,1):
        pts=[start,start+Vector((s*1.712,-.426,.727)),start+Vector((s*1.913,-.903,.47)),
             start+Vector((s*1.329,-.926,-.17)),start+Vector((0,-.295,.104))]
        b.bend(pts,.189,c.red[3],6)
        cable(b,start,(72.279+s*2.274,5.113+s*.386,5.939),.37,.173,c.red[3],7)
        b.bend([start,start+Vector((s*.593,-.673,-.944)),start+Vector((s*.867,-.918,-1.731))],
               .158,c.red[3],6)


porch()
bow()
hull()
knot()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"canoehouse.glb")
exhibit(scene,source,studio,c,"canoehouse",camera=(109.,-141.,77.),focus=(48.,30.,22.2),
        snow_camera=(-21.,-115.,103.),references={"outfitter":[("boots",72.175,5.623,.99,0.,.904)]},
        width=1416,height=954,lens=54,samples=17)
