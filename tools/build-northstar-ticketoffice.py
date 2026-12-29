"""Studio steps, locking shutter, crowd ropes and lost property at Union Depot."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • mail room below")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


w=c.walnut


def doors():
    b=Joinery("Studio",c)
    b.eased((0,.213,1.302),(31.931,15.331,2.562),.512,t[1])
    b.eased((0,1.161,12.961),(31.623,13.282,24.373),.449,t[3])
    for x in (-14.831,-1.844,14.699):
        b.front((x,-5.522,13.114),(1.616,3.316,26.112),.466,t[2])
        b.front((x,-7.186,12.617),(.631,.342,21.009),.211,a[5])
    b.front((-8.277,-5.811,9.211),(11.584,1.481,17.921),.53,t[1])
    for j in range(7):
        b.box(-8.213,-6.572,1.715+2.171*j,10.533,.721,1.97,i[2+j%2])
    for j in range(3):
        b.drawer(6.368,-6.169,4.513+j*4.762,13.881,4.332,w)
    b.eased((0,.099,19.143),(31.867,15.723,1.051),.541,a[4])
    b.front((0,-5.729,23.792),(31.851,3.594,9.122),1.199,a[5])
    b.front((0,-7.367,23.792),(31.063,.838,8.332),.881,t[1])
    from northstar_housewares import channels
    channels(b,"STUDIO",4.661,23.713,4.317,[(-7.917,.521,c.glaze)])
    b.eased((0,0,28.493),(31.944,15.906,1.486),.818,t[3])
    b.eased((0,0,29.414),(31.333,15.211,.638),.616,a[4])
    for x in (-12.713,-8.024,-3.321,1.47,6.143,10.842):
        b.eased((x,1.872,29.964),(2.513,7.527,.581),.611,t[2])
    b.finish()


def steps():
    b=Joinery("Steps",c)
    b.box(0,0,-10.681,16,16,1.886,i[0])
    for s in (-1,1):
        b.box(s*7.567,0,-5.438,.867,16,11.064,i[2])
        b.box(0,s*7.781,-5.471,15.124,.439,10.952,t[2])
        b.box(s*7.403,0,.121,1.194,16,.251,a[3])
        b.bend([(s*7.354,-4.613,.148),(s*7.354,-4.613,2.916),
                (s*7.354,-3.469,3.897),(s*7.354,6.436,3.897),
                (s*7.354,7.227,3.012),(s*7.354,7.227,.071)],.358,a[4],sides=8)
    b.box(0,7.427,-2.964,11.314,.362,.531,c.glaze)
    for j in range(5):
        z=-.918*j
        y=-6.239+j*3.115
        b.box(0,y,z-1.293,14.651,3.122,2.477,i[2+j%2])
        b.box(0,y+.921,z-.117,13.813-j*1.157,.831,.336,c.pan[6-j//2])
        b.box(0,y-.115,z-.053,8.772-j*.775,.257,.071,i[1])
    b.finish()
    b=Joinery("Shutter",c)
    for x in (-6.31,6.31):
        b.eased((x,.427,.734),(2.802,14.971,1.419),.783,i[1])
        b.eased((x,.533,5.78),(2.089,12.093,10.364),.724,t[2])
        b.eased((x,.661,11.337),(2.877,14.271,1.274),.691,a[4])
    for y in (-4.614,.214,5.064):
        b.bore((-6.733,y,10.027),(6.733,y,10.027),.601,i[4],10)
    for k in range(5):
        b.box(0,-5.396,3.471+k*1.409,12.757,1.784,1.362,i[3+k%2])
    b.front((0,-6.288,7.332),(7.586,.98,6.109),1.163,c.claret[3])
    b.front((0,-6.872,7.332),(6.263,.493,1.63),.444,c.glaze)
    b.finish()


def luggage():
    b=Joinery("Luggage",c)
    for x in (-12.094,12.094):
        for y in (-5.36,5.36):
            b.bore((x-1.117,y,1.698),(x+1.117,y,1.698),1.684,i[1],10)
            b.bore((x-1.45,y,1.698),(x+1.45,y,1.698),.836,a[4],10)
    b.eased((0,0,3.618),(31.779,15.789,1.359),1.731,t[3])
    b.eased((0,0,4.248),(31.537,15.63,.436),1.662,a[3])
    for side in (-1,1):
        b.bend([(side*14.448,y,z) for y,z in [(-5.552,3.961),(-5.552,14.979),
                (-5.146,16.412),(-4.298,16.789),(4.298,16.789),(5.552,15.334),
                (5.552,3.961)]],.662,a[4],sides=8)
    for x,z,width,h,color in [(-5.774,7.791,15.482,6.737,w),(-5.736,13.411,14.289,4.532,c.claret),
                              (8.039,12.21,10.924,15.481,t)]:
        b.eased((x,0,z),(width,12.519,h),1.054,color[3])
        b.eased((x,0,z+.322),(width+.254,12.817,.73),1.117,color[2])
        for s in (-1,1):
            dx=x+s*width*.286
            b.box(dx,0,z,1.377,13.027,h+.311,color[1])
            b.front((dx,-6.542,z+.461),(1.749,.526,1.721),.369,a[4])
            b.box(dx,-6.837,z+.608,1.018,.186,.636,w[2])
        b.bend([(x-1.632,-6.353,z),(x-1.32,-7.147,z),(x+1.332,-7.147,z),
                (x+1.648,-6.356,z)],.345,a[4])
    b.front((8.711,-6.601,8.283),(3.892,.387,4.923),.334,c.pan[5])
    b.box(8.668,-6.911,9.473,2.411,.333,.612,c.claret[3])
    b.box(8.659,-6.916,7.833,2.237,.211,.483,t[2])
    b.finish()


def cordon():
    b=Joinery("Cordon",c)
    for x in (-27.423,0,27.423):
        b.lathe((x,0,0),[(0,3.782,i[2]),(.694,4.349,i[3]),(1.391,3.976,a[4]),
                  (1.911,2.31,a[3]),(2.371,1.316,t[4]),(4.513,.796,t[2]),
                  (10.825,.726,t[3]),(11.988,1.307,a[4]),(12.531,1.376,a[5]),
                  (13.579,.882,a[3]),(14.617,1.432,a[4]),(15.6,1.312,a[4]),(16.33,.41,a[6])],n=12)
    for s in (-1,1):
        rope=[(s*j*27.423/16,0,12.193-4.836*sin(pi*j/16)) for j in range(17)]
        b.bend(rope,.864,c.claret[3],sides=10)
        for j,k in [(0,2),(-3,-1)]:
            b.bore(rope[j],rope[k],.927,a[4],10)
    b.finish()


doors()
steps()
luggage()
cordon()
export(MODELS/"northstar_rail"/"ticketoffice.glb")
pose=[("Studio",-38,12,0),("Steps",-46,-4,0),("Studio",-2,12,0),
      ("Shutter",-10,-4,0),("Cordon",18,-23,0),("Luggage",38,9,0)]
studio_view(scene,source,studio,c,"ticketoffice",pose,(31,-144,112),(0,-1,10.664),
            lens=50,width=1512,height=882,ground=False,floor=-13.,
            lamps=[(-46,-4,4,273)])
