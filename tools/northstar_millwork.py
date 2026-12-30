"""Small castings used on both sides of the mill district's shop windows."""

from math import cos, sin, tau

from northstar_housewares import Y


def bottle(b, x, y, z, s=1., red=True, sides=10):
    """A crown-sealed, returnable cherry pop bottle."""
    c=b.c
    cap=c.plum if red else c.teal
    glass=c.juniper if red else c.sky
    profile=[(0.,.743,glass[1]),(.168,.961,glass[2]),(.654,.953,glass[3]),
             (.729,.901,glass[1]),(1.132,.901,glass[3]),(1.221,.932,c.ivory[6]),
             (2.495,.932,cap[3]),(2.613,.914,c.ivory[5]),(3.417,.899,glass[3]),
             (3.783,.764,glass[4]),(4.012,.469,glass[3]),(5.194,.322,glass[4]),
             (5.332,.491,glass[2]),(5.594,.503,cap[3]),(5.689,.454,cap[5])]
    b.lathe((x,y,z),[(a*s,r*s,p) for a,r,p in profile],sides)
    b.bore((x,y-.841*s,z+1.885*s),(x,y-.988*s,z+1.885*s),.342*s,c.ivory[6],6)
    b.bore((x-.31*s,y-.842*s,z+2.876*s),(x-.22*s,y-.704*s,z+3.752*s),.056*s,glass[6],5)


def pit_lamp(b,x,y,z,s=1.,lit=True):
    """Wire guard, hurricane glass, oil reservoir, bail and wick adjuster."""
    c=b.c
    bronze=c.gold
    blue=c.teal
    profile=[(0.,2.271,blue[1]),(.341,2.606,blue[3]),(.722,2.691,bronze[4]),
             (1.811,2.431,blue[3]),(2.134,1.881,blue[4]),(2.472,1.178,blue[1]),
             (2.713,1.894,bronze[3]),(2.954,1.941,bronze[5]),
             (3.619,2.156,c.lit if lit else c.sky[4]),
             (4.126,2.137,c.cream if lit else c.sky[5]),
             (7.337,1.627,c.cream if lit else c.sky[3]),
             (7.489,2.147,bronze[2]),(7.893,2.221,bronze[4]),(8.216,1.478,blue[3]),
             (8.936,1.221,blue[2]),(9.163,1.843,blue[4]),(9.562,.561,blue[3])]
    b.lathe((x,y,z),[(a*s,r*s,p) for a,r,p in profile],16)
    for sign in (-1,1):
        b.bend([(x+sign*a*s,y,z+h*s) for a,h in [
            (1.918,1.684),(2.725,2.231),(2.941,3.124),
            (2.578,7.232),(2.119,8.124),(1.331,8.459)]],.218*s,bronze[4],8)
        b.bend([(x+sign*a*s,y+d*s,z+h*s) for a,d,h in [
            (1.684,-1.139,2.679),(.267,-2.173,4.912),
            (-1.425,-1.272,7.434)]],.082*s,bronze[2],6)
    b.bend([(x+3.428*s*cos(j*tau/36),y,z+s*(7.173+5.962*sin(j*tau/36)))
            for j in range(19)],.146*s,c.iron[4],7)
    b.knob((x+.38*s,y-2.291*s,z+1.527*s),.422*s)


def hoist(b, x, y, z, s=1.):
    """A grooved wheel with a central six-sided bolt."""
    c=b.c
    b.lathe((x,y,z),[(0.,2.873*s,c.walnut[3]),(.28*s,3.135*s,c.walnut[4]),
            (1.46*s,3.135*s,c.walnut[3]),(1.89*s,2.846*s,c.oak[3]),
            (1.91*s,2.141*s,c.iron[2]),(2.037*s,1.654*s,c.gold[3]),
            (2.091*s,1.166*s,c.gold[5])],18,-Y)
    b.bore((x,y-2.043*s,z),(x,y-2.479*s,z),.643*s,c.iron[3],6)
