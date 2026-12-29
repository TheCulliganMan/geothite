"""An eight-point star and six pairs of socks above the lodge fire."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Six pairs above the fire")
c=HousePaint()


from random import Random
from northstar_art import ramp
from northstar_masonry import flag
from northstar_mothlight import compass

r=Random(8455)
rock=ramp("Banded gneiss","2b2024 402b30 4b3836 674f44 73625a 907665 97887e ae9a84 c5b098",.85)


def course(b,lo,hi,y,z,h,n):
    x=lo
    for i in range(n):
        u=lo+(hi-lo)*(i+1)/n+(r.uniform(-1.559,1.51) if i+1<n else 0)
        flag(b,x,u,y,z,z+h,r.randrange(3,9),rock,r)
        x=u


def socks(b):
    b.bore((-36.989,4.457,43.835),(36.989,4.457,43.835),.422,c.gold[4],9)
    for s in (-1,1):
        b.bore((s*36.455,4.466,43.824),(s*36.455,14.11,43.824),.711,c.gold[3],9)
        b.knob((36.455*s,4.189,43.824),.947)
    for i in range(12):
        x=(i-5.5)*5.647
        z=41.464+.38*sin(1.963*i)
        wool=[c.plum,c.juniper,c.sun,c.red,c.sky,c.juniper][i//2]
        b.hoop((x,4.45,43.269),.872,.184,c.wool[3],X,n=10,sides=5)
        b.relief([(x-1.137,z+.402),(x-1.147,z-2.383),(x-2.456,z-3.47),
                  (x-2.194,z-4.859),(x-1.388,z-5.208),(x+1.287,z-3.525),
                  (x+1.028,z+.441)],4.495,1.112,wool[4])
        b.relief([(x-1.586,z-2.751),(x-2.665,z-3.437),(x-2.626,z-4.416),
                  (x-2.021,z-5.167),(x-1.397,z-5.266),(x-.651,z-4.733)],4.661,1.393,wool[2])
        b.front((x,3.778,z+.517),(3.309,1.611,1.599),.543,c.wool[5],n=2)
        b.front((x,3.378,z-1.185),(2.214,.242,.567),.146,wool[6],n=2)


def star_wall(b):
    b.box(0,19.193,54.624,95.877,9.857,44.567,c.walnut[2])
    for i in range(7):
        z=34.123+i*6.174
        b.eased((0,13.973,z),(95.512,4.941,6.056),.37,c.walnut[3+i%2])
    for s in (-1,1):
        b.eased((s*44.501,12.315,55.456),(6.85,10.931,40.875),.618,c.walnut[3])
        b.front((s*44.501,6.881,55.37),(3.588,1.407,39.442),.514,c.red[3])
        b.box(s*44.501,6.068,55.631,.674,.317,39.012,c.gold[3])
        b.front((s*31.531,10.841,58.547),(17.569,3.291,28.341),2.446,c.sky[1])
        for z in (50.459,68.122):
            b.bore((s*31.531,7.217,z-4.16),(s*31.531,7.217,z+4.164),.706,c.gold[4])
        compass(b,s*31.531,6.949,59.48,7.93,True)
        b.box(s*18.618,10.429,55.467,7.24,5.187,39.984,rock[1])
        for i in range(7):
            course(b,18.618*s-3.993,18.618*s+3.993,6.917,35.921+5.517*i,5.501,1)
    b.lathe((0,12.411,59.211),[(0,13.81,c.walnut[2]),(3.441,14.649,c.walnut[3]),
        (4.635,14.523,c.gold[3]),(5.326,13.984,c.gold[5]),(5.539,12.596,c.oak[4]),
        (5.117,11.907,c.walnut[2]),(5.346,11.204,c.red[2])],32,-Y)
    for j in range(8):
        a=(j+.5)*tau/8
        b.bore((cos(a)*12.993,7.193,59.211+sin(a)*12.993),
               (cos(a)*12.993,6.273,59.211+sin(a)*12.993),.529,c.gold[2],7)
    compass(b,0,7.284,59.211,9.548)
    b.eased((0,10.928,75.881),(95.984,18.746,4.189),.989,c.walnut[3])
    b.eased((0,10.337,75.781),(95.986,19.732,.684),.328,c.gold[3])


def firebox(b):
    b.box(0,21.727,16.267,95.975,6.48,32.52,rock[1])
    b.front((0,18.431,16.127),(46.14,4.449,30.762),4.089,c.iron[0])
    b.eased((0,9.739,1.112),(95.983,19.424,2.224),.751,rock[4])
    for i in range(9):
        b.eased(((i-4)*10.632,9.591,2.738),(10.568,19.012,1.257),.336,rock[5+i%3])
    for s in (-1,1):
        b.box(s*34.984,12.896,16.758,25.895,14.632,26.978,rock[1])
        for i in range(5):
            course(b,s*34.987-12.907,s*34.987+12.907,4.671,3.239+5.151*i,5.123,3-i%2)
        b.front((22.571*s,8.679,12.675),(3.197,10.613,19.063),.519,c.iron[2])
        b.eased((22.565*s,8.883,21.833),(4.604,12.144,1.861),.425,c.gold[3])
    def arch(x,k=0):
        return 21.288+(6.917+k)*(1-(x/(22.766+.327*k))**2)+k*.741
    for i in range(-6,7):
        x0=(i-.491)*3.437
        x1=(i+.491)*3.437
        b.relief([(x0,arch(x0)),(x1,arch(x1)),(x1*1.213,30.769),
                  (x0*1.213,30.769)],17.399,13.338+(.764 if i==0 else .046),
                 rock[6+i%3])
    b.bend([(x,3.499,arch(x)-.496) for x in [i*1.859 for i in range(-12,13)]],
           .827,c.iron[2],9)
    for z,w,d,h,ink in [(30.099,94.616,17.488,2.496,c.walnut[2]),
                         (31.482,95.877,20.233,1.537,c.walnut[4]),
                         (32.174,95.951,21.523,.501,c.gold[3]),
                         (33.774,95.986,22.217,2.777,c.oak[4])]:
        b.eased((0,11.514,z),(w,d,h),.689,ink)


b=Joinery("Vault",c)
firebox(b)
star_wall(b)
socks(b)
b.finish()
export(MODELS/"northstar_furnishings"/"vault.glb")
room_studio(scene,source,studio,c,"vault",
    [("Vault",0,0,0),("Coals",0,16.916,-1.746,0,2.191),
     ("Gallery",-128,0,0),("Gallery",128,0,0),("Runner",0,-16,0)],
    camera=(16,-146,79),focus=(0,3.461,39.264),lens=41,back=26,depth=109,wall=125,
    width=1360,height=1080,samples=14,references={"hearth":["Coals"],"marquetry":["Gallery","Runner"]})
