"""Three enamel dishes for the kitchen crew. Coordinates are relative to the counter."""

from math import cos, sin

from mathutils import Vector

from northstar_art import ray
from northstar_housewares import X, Y, Z


def roll(b,p):
    c=b.c
    b.lathe(p,[(0.,1.588,c.oak[3]),(.398,1.894,c.oak[4]),(1.038,1.741,c.oak[5]),
            (1.567,1.258,c.gold[4]),(1.743,.541,c.gold[5])],12)
    for i in range(2):
        b.bend([p+X*(.591-i*.916+j*.084)+Y*(j*.558)+Z*(1.766-.053*i-.074*j*j)
                for j in range(-2,3)],.134,c.ivory[4],5)


def supper(b,x,y,z,guest):
    """A pepper grinder for Alma, a warm roll for Gus, a cover for Nora."""
    c=b.c
    body={"Alma":c.plum,"Gus":c.teal,"Nora":c.iris}[guest]
    p=Vector((x,y,z))
    b.lathe(p,[(0.,1.739,body[1]),(.241,1.837,body[2]),(.449,2.237,body[3]),
            (1.728,3.297,body[4]),(2.363,3.534,body[4]),(2.494,3.541,c.ivory[5]),
            (2.827,3.362,c.ivory[6]),(2.623,3.061,c.ivory[4]),(2.117,2.911,c.ivory[3]),
            (2.316,2.774,c.oak[3])],18)
    b.hoop(p+Z*1.838,3.302,.11,c.ivory[4],Z,n=18,sides=5)
    if guest=="Nora":
        b.lathe(p,[(2.793,3.483,body[2]),(3.217,3.842,body[4]),
                (3.481,3.528,c.ivory[5]),(4.716,2.632,body[4]),(5.297,.992,body[5]),
                (5.661,.513,c.gold[3]),(6.103,1.074,c.gold[4]),(6.427,.878,c.gold[5])],20)
        return
    for k in range(14):
        v=p+ray(k*2.399)*(.462+.141*k)+Z*2.439
        a=1.436*k
        b.bore(v-.391*(X*cos(a)+Y*sin(a)),v+.391*(X*cos(a)+Y*sin(a)),
               .193,[c.leaf[4],c.oak[2],c.ivory[3],c.gold[4]][k%4],5)
    if guest=="Alma":
        b.lathe(p-X*4.031-Y*1.998,[(0.,1.411,c.walnut[1]),(.668,1.438,c.walnut[3]),
                (.814,1.326,c.gold[4]),(2.311,1.319,c.walnut[3]),(3.824,.736,c.walnut[2]),
                (4.871,1.191,c.walnut[3]),(5.067,1.371,c.gold[5]),(5.689,1.528,c.walnut[2]),
                (6.813,1.239,c.walnut[4]),(7.213,.329,c.walnut[3]),(7.47,.299,c.gold[4])],12)
    else:
        roll(b,p+X*2.138-Y*2.011+Z*2.623)
