"""Hand-sewn field gear sized for the northern service desks."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import bead, stalk
from northstar_housewares import X,Y,Z


def slicker(b,origin,ink,patch):
    c=b.c
    pos=b.origin
    b.origin=pos+Vector(origin)
    # Sleeves fall from the shoulder into a loose elbow. Fold a darker
    # return up inside the two cuffs so their openings read from below.
    for s in (-1,1):
        last=None
        for j,(x,y,z,r,tone) in enumerate([
            (5.216,-.382,3.75,.646,0),(5.263,-.411,3.29,.925,1),
            (5.26,-.418,3.316,1.112,1),(5.246,-.336,4.28,1.228,2),
            (5.249,-.333,4.54,1.294,5),(5.342,-.293,5.154,1.271,3),
            (5.128,-.074,6.286,1.17,3),(5.262,.181,6.931,1.256,3),
            (5.067,.121,7.233,1.187,2),(5.127,.148,7.896,1.342,3),
            (4.531,.056,10.711,1.39,3),(3.895,.043,12.316,1.197,4),
            (3.494,.0,12.455,.729,4)]):
            ring=b.verts((s*x+r*(cos(a)+.04*sin(4*a+z)),y+r*sin(a),
                          z+s*.17*cos(a)+.097*cos(4*a+y)) for a in [k*tau/13 for k in range(13)])
            if last:
                start=len(b.polys)
                b.connect(last,ring,ink[tone])
                if j not in (1,2,4):
                    b.polished.extend(range(start,len(b.polys)))
            else:
                b.face(ring[::-1],ink[0])
            last=ring
        b.face(last,ink[4])
        b.front((s*4.894,-1.178,9.547),(1.413,.186,1.725),.553,patch[4])
        b.box(s*4.894,-1.277,9.578,.876,.074,.275,c.ivory[5])
    # Shaped yoke, raised collar and two panels of the shell.
    last=None
    for z,rx,ry,shift,tone in [
            (.68,3.935,1.716,0,1),(.116,4.114,1.927,.114,1),(.08,4.385,2.095,.129,2),
            (.667,4.391,2.147,.105,3),(.912,4.335,2.099,.116,4),(2.041,4.273,2.089,.096,3),
            (4.56,3.885,1.899,.122,3),(5.323,3.83,1.857,.048,2),(5.622,3.874,1.816,.025,4),
            (6.21,4.041,1.976,.088,3),(8.047,4.32,2.012,.068,3),(9.773,4.219,2.188,.014,3),
            (11.564,4.204,2.047,.04,3),(12.236,3.826,1.838,.055,4),(12.849,2.417,1.619,.014,4),
            (12.931,2.12,1.661,0,2),(14.16,2.313,1.679,0,3),(14.219,1.95,1.29,0,5),
            (12.113,1.76,1.047,0,0)]:
        ring=[]
        for i in range(36):
            a=tau*i/36
            ripple=sin(a*7+z*.213)+.46*sin(a*11-z*.4)
            fold=(1+.034*ripple) if z<12 else 1.
            ring.append((rx*fold*cos(a),ry*fold*sin(a)+shift,z+.078*ripple))
        ring=b.verts(ring)
        if last:
            start=len(b.polys)
            b.connect(last,ring,ink[tone])
            b.polished.extend(range(start,len(b.polys)))
        else:
            b.face(ring[::-1],ink[0])
        last=ring
    b.face(last,ink[1])
    for side in (-1,1):
        flap=[(.168,7.389),(2.753,11.88),(1.937,13.822),(.103,11.314)]
        b.relief([(side*x,z) for x,z in flap],-1.675,.596,ink[4])
        b.bend([(side*1.899,-2.31,13.524),(side*.21,-2.31,11.129),
                (side*.216,-2.31,7.479)],.128,patch[5],6)
        b.front((side*2.33,-1.745,3.236),(2.477,.821,2.831),.491,ink[2])
        b.front((side*2.33,-2.178,3.942),(2.566,.246,1.262),.347,ink[4])
        b.bore((side*2.33,-2.316,3.949),(side*2.33,-2.447,3.949),.194,c.gold[4],8)
    b.front((0,-2.067,4.361),(.792,.482,7.637),.192,ink[2])
    for j in range(4):
        b.bore((0,-2.144,1.585+1.706*j),(0,-2.58,1.585+1.706*j),.229,c.gold[4],10)
    b.bend([(-4.059,0,12.059),(-.63,0,14.36),(0,0,14.492),(.616,0,14.36),
            (4.059,0,12.059)],.317,c.oak[4],8)
    b.bend([(0,0,14.44),(0,0,15.058),(-.761,0,15.889),(-.517,0,16.477),
            (.149,0,16.647),(.729,0,15.974)],.164,c.gold[4],7)
    b.origin=pos


def backpack(b,origin,ink):
    c=b.c
    pos=b.origin
    b.origin=pos+Vector(origin)
    b.bend([(-2.283,.769,9.499),(-1.941,.776,11.086),(-1.378,.777,11.524),
            (1.378,.777,11.524),(1.941,.776,11.086),(2.283,.769,9.499)],.491,c.ash[2])
    b.front((0,0,4.99),(10.316,6.647,9.978),1.881,ink[3],5)
    b.front((0,-2.685,3.924),(9.774,3.147,5.628),1.6,ink[4],4)
    b.front((0,-.39,8.526),(11.087,7.234,3.451),1.381,ink[4],4)
    b.front((0,-3.875,7.368),(10.17,1.3,3.015),.786,ink[3])
    b.front((0,-4.572,7.69),(2.67,.126,1.033),.33,c.wool[5])
    for s in (-1,1):
        x=3.036*s
        b.eased((s*5.031,0,3.369),(2.121,4.719,5.868),.939,ink[2])
        b.eased((s*5.031,0,6.032),(2.171,4.908,1.046),.977,ink[4])
        path=[(1.764,.994),(3.491,1.782),(3.538,8.882),(3.441,9.844),
              (3.136,10.246),(2.786,10.418),(-3.516,10.418),(-3.982,10.207),
              (-4.136,9.932),(-4.136,9.188),(-4.592,8.741),(-4.682,6.612),
              (-4.36,4.991),(-4.369,2.924),(-4.019,2.609)]
        belt=[Vector((x,y,z)) for y,z in path]
        for left,right in zip(belt,belt[1:]):
            b.panel([left-X*.517,right-X*.517,right+X*.517,left+X*.517],c.ash[2])
        for side in (-1,1):
            b.bend([p+X*(side*.47) for p in belt],.119,c.ash[3],6)
        b.front((x,-4.688,5.416),(1.77,.397,1.984),.427,c.gold[4])
        b.front((x,-4.917,5.416),(1.131,.169,1.259),.248,c.walnut[3])
        b.box(x,-5.033,5.437,1.775,.124,.247,c.gold[5])
    b.origin=pos


def flask(b,p,ink):
    c=b.c
    b.lathe(p,[(0,2.019,c.iron[2]),(.78,2.079,c.iron[3]),(1.014,1.993,c.iron[5]),
           (7.788,1.993,ink[4]),(8.065,1.935,c.iron[6]),(8.947,1.683,ink[2]),
           (9.233,1.691,c.iron[0]),(9.477,1.899,c.iron[5]),(11.377,1.863,c.iron[4]),
           (11.675,1.555,c.iron[5])],18)
    b.bend([Vector(p)+Vector(v) for v in [(1.722,0,9.93),(2.51,0,9.98),
            (2.577,0,11.008),(1.728,0,11.095)]],.159,c.iron[5])
    b.hoop(Vector(p)+Z*5.1,2.016,.127,c.ivory[4],n=17,sides=6)


def paddle(b,a,z,y,s,pal,x=0):
    c=b.c
    along=Vector((sin(a),0,cos(a)))*s
    across=Vector((cos(a),0,-sin(a)))*s
    root=Vector((x,y,z))
    def q(u,v,d=0):
        return root+along*u+across*v-Y*(d*s)
    b.lathe(q(-5.841,0),[(h*s,r*s,ink) for h,r,ink in [
        (0,.279,c.oak[3]),(.268,.474,c.oak[5]),(1.926,.413,c.oak[4]),
        (2.072,.428,c.walnut[2]),(7.016,.354,c.ash[5]),(7.311,.424,c.gold[3]),
        (7.674,.444,c.gold[5]),(8.215,.326,c.ash[4])]],10,along)
    b.bore(q(-5.706,-.794),q(-5.706,.794),.328*s,c.ash[4],9)
    # Flat scarf joint and laminated, tapered blade.
    outline=[(1.785,.357),(2.792,1.088),(5.39,1.356),(6.106,1.078),(6.355,.213)]
    loop=[q(u,sig*v,-.149) for sig in [1,-1] for u,v in outline[::sig]]
    b.prism(loop,-Y*(s*.317),pal[3])
    for u,w,d,h,ink in [(4.514,1.25,.20,.243,c.ivory[4]),(4.106,1.201,.21,.198,c.ivory[5]),
                         (3.687,1.17,.22,.194,c.gold[4]),(2.849,.161,.23,2.274,c.oak[5])]:
        b.prism([q(u-h/2,-w,d),q(u-h/2,w,d),q(u+h/2,w,d),q(u+h/2,-w,d)],-Y*s*.066,ink)
    b.bore(q(5.318,0,.171),q(5.318,0,.346),s*.382,c.ivory[5],8)


def boots(b,x,y,z,ink):
    c=b.c
    for k in (-1,1):
        b.origin=Vector((x+k*2.317,y+k*.573,z))
        b.rotation=Matrix.Rotation(k*.113,3,'Z')
        b.eased((0,0,.44),(4.04,7.754,.821),1.823,c.iron[1])
        b.eased((0,0,1.341),(3.952,7.663,1.765),1.862,ink[3])
        b.eased((0,1.46,3.146),(3.92,4.62,4.353),1.786,ink[3])
        b.eased((0,1.46,5.144),(3.984,4.75,.91),1.781,ink[4])
        b.eased((0,1.46,5.627),(3.222,4.069,.28),1.496,c.iron[1])
        for i in range(3):
            b.bend([(-1.24,-.48,2.826+i*.748),(0,-1.027,2.707+i*.748),
                    (1.24,-.48,2.826+i*.748)],.132,c.oak[5],6)
    b.origin=Vector((0,0,0))
    b.rotation=Matrix.Identity(3)
