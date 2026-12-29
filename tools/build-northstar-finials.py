"""Glazed Owletch • cast eave and garden ornaments at the Duluth manor."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Owletch • manor finials")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_gothic import Stone, arch_points, lancet, leaves, stonework
from northstar_navigation import rotate
from northstar_yard import exhibit


m=Stone(c)
stone=m.mauve
trim=m.trim
green=m.green
slate=m.slate
snow=m.snow

from northstar_art import ramp
from northstar_carving import curl, form, oval


# Original MN_F148 first stage. Cast only once for both of the roof
# consoles and the low pier. Three curved blades form each split wing.
amethyst=ramp("Amethyst glaze","17182f 27204b 433277 59458a 8865aa ae8bd5 cfb0e3 e7dbf2",.268,.311)


def guardian(b):
    b.lathe((0,0,0),[(0,5.271,trim[1]),(.72,5.326,trim[5]),(1.646,4.429,trim[3]),
             (2.221,4.851,green[2]),(2.751,4.791,green[4])],10,smooth=False)
    oval(b,(0,0,6.029),(3.483,2.81,3.562),lambda i,j: amethyst[(1,3,6,2,7,2,4,2,4)[j]],
         rows=9,n=16)
    oval(b,(0,-.634,9.352),(4.713,3.877,3.994),
         lambda i,j: amethyst[(1,3,2,4,2,4,2,4,2,4,2,4)[j]],rows=12,n=18,power=.941)
    for s in (-1,1):
        for j in range(3):
            sx=s*(5.679+.969*j)
            tip=(sx-.493*s,0.313,4.68-.596*j,.061)
            curl(b,[(s*2.147,.691,8.041,1.159),(s*(3.447+j*.436),.129,8.139+.56*j,.991),
                    (sx*.927,-.172,7.286,.914),(sx,-.307,5.816-j*.507,.661)],
                 amethyst[5-j%2],8)
            curl(b,[(sx,-.307,5.953-j*.507,.658),(sx+s*.027,-.101,5.012-.516*j,.543),tip],
                 amethyst[2],7)
        for j in range(3):
            x=1.513*s+(j-1)*.648
            curl(b,[(s*1.437,-.512,3.836,.631),(x,-1.719,3.086,.342),
                    (x+.147*s,-2.617,2.893,.149)],amethyst[5],6)
        oval(b,(s*1.973,-3.571,9.568),(2.316,1.361,2.649),amethyst[1],s*.138,n=12,rows=6)
        oval(b,(s*1.977,-3.896,9.596),(2.064,1.178,2.376),amethyst[7],s*.14,n=12,rows=6)
        oval(b,(s*1.831,-4.794,9.598),(1.156,.688,1.388),amethyst[0],s*.286,n=12,rows=6)
        oval(b,(s*1.781,-5.258,9.512),(.703,.448,.874),c.gold[5],s*.243,n=10,rows=5)
        oval(b,(s*1.719,-5.592,9.684),(.422,.269,.548),amethyst[0],n=9,rows=5)
        b.bore((s*1.663-.087,-5.777,9.916),(s*1.663-.087,-5.886,9.916),.147,m.mist,8)
        curl(b,[(s*.698,-5.26,9.511,.137),(s*1.562,-5.309,10.429,.281),
                (s*2.716,-4.991,10.934,.174),(s*3.321,-4.616,10.911,.091)],amethyst[1],7)
        for j in range(2):
            oval(b,(s*(.867+j*.932),2.406,4.731+j*.317),
                 (.827,2.313,.537),amethyst[2+j],s*.31,axis=Z,n=8,rows=4)
    form(b,[(0,-5.677,7.591,.052,.049),(0,-5.48,8.42,.501,.391),
            (0,-4.884,9.283,.801,.576),(0,-4.777,9.509,.599,.563)],trim[6],8)


b=Joinery("OwletchFinial",c)
cap=Joinery("FinialSnow",c)
guardian(b)
oval(cap,(0,-.481,12.966),(2.476,2.383,.721),snow[6],n=11,rows=4)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"finials.glb")
exhibit(scene,source,studio,c,"finials",camera=(12.686,-31.248,15.334),focus=(0,0,6.913),
        lens=55,width=1034,height=869,samples=16)
