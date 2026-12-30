"""Detroit Lakes • the canoe apprentice and the spring survey."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_bluff_stores import paddle
from northstar_canoe import canoe
from northstar_districts import seamed_roof, shingled_pitch
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_residences import Home
from northstar_winona import flue


def apprentice():
    m = Home("paddlebench", "Detroit Lakes • the apprentice", eave=34., face=15.72)
    b, s, c = m.body, m.s, m.c
    oxblood = ramp("Berry roof", "330f22 571428 7a1d34 99213b b52c41 cd4656 ea6d68 fd9887")
    m.house(m.sand, m.ledge, m.milk, mode="wood", seed=151, crown=oxblood, arched=False)
    m.door(oxblood, m.blue, light=True)
    shingled_pitch(b,s,m,m.roof,33.7,22.26,m.milk,oxblood,m.milk,seed=17)
    flue(b,s,m,10.5,43.32,35.72,51.38,m.brick)
    # Circular loft glazing with a brass retaining ring.
    p = Vector((32.,5.31,42.55))
    for depth, radius, shade in ((.1,7.65,oxblood[2]),(.9,7.1,c.gold[4]),
                                 (1.22,6.47,c.iron[1]),(1.34,5.97,m.cold)):
        b.bore(p+1.24*Y,p-depth*Y,radius,shade,36)
    b.hoop(p-Y*1.42,5.31,.27,m.milk[5],Y,30)
    for angle in range(4):
        delta = (X*cos(angle*pi/4)+Z*sin(angle*pi/4))*5.46
        b.bore(p-1.56*Y-delta,p-1.56*Y+delta,.153,m.milk[5],6)
    b.knob(p-1.67*Y,1.193,c.gold)
    m.bay(8.57,8.81,oxblood,y=11.8,h=14.62,n=2,bow=1.36)
    m.planter(8.6,5.68,9.24,m.blue)
    m.bay(46.83,23.51,m.blue,y=13.74,z=7.12,h=16.91,n=3)
    m.floorboards(34.25,62.,1.35,15.87)
    m.sloping_hood(47.11,1.51,16.69,25.23,29.03,4.11,oxblood,m.milk)
    # Two notched cradles keep the bent hull on its keel. Leave both
    # seat wells open, so the yoke reads from the overhead camera.
    for x in (40.71,53.86):
        for sign in (-1,1):
            b.bore((x,7.68+sign*4.57,1.83),(x,7.68-sign*3.8,7.52),.617,c.ash[3],7)
            b.bore((x,7.68+sign*4.57,1.78),(x,7.68+sign*4.57,2.71),.76,c.iron[3],7)
        b.eased((x,7.68,5.28),(1.46,7.327,.955),.194,c.ash[4])
    b.origin = Vector((47.28,7.68,5.75))
    canoe(b,c.teal)
    b.origin = Vector()
    paddle(b,m,47.45,6.227,18.52,pi/2,oxblood)
    # The apprentice knows this paddle by its nicks at the heel.
    for i in range(6):
        x = 35.78+.79*i
        z = 16.74-.053*i
        b.relief([(x-.25,z),(x+.32,z),(x+.13,z+.42+i%3*.13)],5.626,.238,c.walnut[1])
    for x in (40.44,56.32):
        b.bend([Vector((x,14.1,17.23)),Vector((x,5.32,17.31)),
                Vector((x,5.12,18.71))],.235,c.gold[4])
    m.save()


def chart(m):
    b, c = m.body, m.c
    b.front((46.86,8.91,15.9),(21.82,2.54,15.9),.71,c.ash[1])
    b.front((46.86,7.49,15.86),(20.34,.626,14.36),.51,c.ash[5])
    b.front((46.86,7.12,15.84),(18.48,.421,12.851),.32,c.paper[5])
    # A little lake, with separate banks and a curling stream from the hills.
    contour = [(40.,14.),(40.95,17.6),(43.77,18.5),(46.26,17.9),(47.78,18.73),
               (50.86,17.44),(50.12,15.66),(51.47,14.39),(48.26,12.05),
               (45.33,11.89),(44.12,13.31),(41.58,12.81)]
    for layer, color in enumerate((c.leaf[4],c.teal[4],m.blue[4])):
        scale = 1.-layer*.17
        b.relief([(45.5+(x-45.5)*scale,15.+(z-15.)*scale) for x,z in contour],
                 6.95-layer*.21,.259,color)
    b.bend([(53.41,6.48,21.13),(52.78,6.48,19.76),(51.69,6.48,19.62),
            (51.27,6.48,18.27),(48.71,6.48,16.18)],.361,c.teal[4])
    for x in (38.45,55.34):
        for z in (10.21,21.46):
            b.knob((x,6.739,z),.448,m.red)
    star(b,(40.16,6.62,20.34),1.57,c.walnut)


def ranger():
    m = Home("springoffice", "Detroit Lakes • the ranger", back=43.59, eave=32.16)
    b, s, c = m.body, m.s, m.c
    spruce = ramp("Spruce needles", "182022 18302d 174534 205c42 2c754e 498962 5b9f71 a1be89")
    m.house(c.ash, m.ledge, spruce, mode="logs", seed=244, crown=spruce, arched=False)
    m.door(m.sand, spruce, light=True)
    seamed_roof(b,s,m,m.roof,32.13,21.63,spruce,m.milk,bays=7)
    flue(b,s,m,52.2,28.47,33.72,49.22,m.ledge)
    # A north star and sighting ring above the survey board.
    p = Vector((32.,3.21,40.05))
    b.bore(p,p-Y*1.21,7.8,spruce[1],32)
    b.hoop(p-Y*1.34,7.13,.463,c.gold[4],Y,24,6)
    star(b,p-Y*1.48,6.71,c.gold)
    for x in (19.42,44.58):
        panes(b,x,3.26,33.28,5.62,5.01,m.milk,True,False)
    m.bay(9.21,7.28,spruce,y=10.59,h=14.16)
    m.planter(8.76,5.02,8.67,m.sand)
    m.sloping_hood(46.97,2.17,13.42,25.83,27.11,3.39,spruce,m.milk,bays=6)
    for x in (36.51,57.48):
        b.eased((x,9.74,12.67),(1.91,2.47,25.24),.22,c.ash[3])
    chart(m)
    # Survey tripod with its own brass level and splayed feet.
    center = Vector((49.,3.09,10.52))
    for i in range(3):
        d = Vector((cos(i*2*pi/3),sin(i*2*pi/3),0))
        ground = center+2.96*d-Z*10.27
        b.bore(center+d*.69,ground,.423,c.oak[3+i],7)
        b.bore(ground,ground+Z*1.04,.519,c.iron[2],7)
    b.lathe(center,[(0.,1.91,c.iron[2]),(.7,1.93,c.gold[4]),(1.69,.76,c.iron[3])],12)
    axis = Vector((.81,-.57,.121)).normalized()
    b.lathe(center+Z*2.29,[(-3.93,.674,c.iron[1]),(-3.,.688,c.gold[4]),
            (-2.79,.847,c.iron[2]),(2.92,.986,c.gold[3]),(3.21,1.282,c.gold[5]),
            (3.73,1.251,c.iron[2]),(3.767,.824,c.teal[4])],14,axis=axis)
    m.save()


apprentice()
ranger()
