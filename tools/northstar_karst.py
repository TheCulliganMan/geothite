"""Chipped masonry, natural stone and mine hardware for the Northstar scenes."""
from math import cos, pi, sin, tau

from mathutils import Vector
from northstar_art import paint, ramp, ray

X = Vector((1,0,0))
Y = Vector((0,1,0))
Z = Vector((0,0,1))


class RockPaint:
    def __init__(self):
        self.drift = ramp("Buff dolostone", "3a2d2b 654433 926343 af7951 c69a6b dab988 ecd2a2 fbe5ba")
        self.bluff = ramp("Damp limestone", "27272a 463e36 675640 856d54 a08763 b9a47a d2ba8a eed3a7")
        self.granite = ramp("Gneiss", "292637 453b4b 635560 836e72 a28989 b39791 c5b0a6 e9d4c3")
        self.slate = ramp("Shield", "15192a 232433 394054 525b6a 687281 7c8b95 97a7ad c2c9ca")
        self.iron = ramp("Jasper", "271d29 42282f 6b362f 8e4837 b15a40 cd724d d98a61 f3ae75")
        self.ice = ramp("Ice", "294467 386183 488eaa 61b9d2 9bdfeb c3f1f7 e0fbff f8fefe",.275)
        self.snow = ramp("Snow", "546284 7e95af a7bed3 c9dfed def1f2 e8fbfd f4feff ffffff")
        self.foliage = ramp("Moss", "1d3328 2d5235 456c31 6f8c33 99ac41 e0c35c")
        self.steel = ramp("Cold rivets", "12161e 1e2835 344657 506678 788da5 a5baca",.39,.48)
        self.wood = ramp("Mine timber", "251e1d 432c22 5f3928 805031 975e37 b67944 c38d50 dba663")
        self.gold = ramp("Brass", "60381e 925329 b97630 de9e43 f1c272 f9dda5",.32,.38)
        self.flame = paint("Wick","ffbb42",.26,0,3.2)
        self.glow = paint("Caged glass","ffe79a",.23,0,2.3)


def crag(b,rng,at,size,ink,angle=0.,sides=7,tilt=(0,0),rough=.13,cut=.14):
    """Four connected planar rings, from the buried course to a broad table."""
    x,y,z = size
    axis = ray(angle)
    across = Z.cross(axis)
    variation = rng.uniform(-.21,.21)
    base = Vector(at)
    rim = []
    for k in range(sides):
        a = (k+rng.uniform(-rough,rough))*tau/sides
        d = (x*axis*cos(a)+y*across*sin(a))*rng.uniform(1.-rough,1.+rough*.51)
        d.z = tilt[0]*d.x+tilt[1]*d.y
        rim.append(d)
    for i,(rise,width) in enumerate([(0.,.825),(.218,1.),(.853,.90+cut*.346),(1.,1.-cut)]):
        center = base + (Z+axis*variation)*rise*z
        def sample(v):
            if i in (0,3):
                return center+v*width
            return center+v*(width+rng.uniform(-.06,.045))+Z*z*rng.uniform(-.061,.041)
        pts = b.verts(sample(d) for d in rim)
        if i:
            b.connect(lo,pts,[ink[1+(i-1)*2+rng.randrange(2)] for d in rim])
        else:
            b.face(pts[::-1],ink[0])
        lo = pts
    b.face(lo,ink[5])
    return center


def joint(b,p,q,w,d,ink):
    """Squared timber or dressed stone spanning a sloping opening."""
    u = (Vector(q)-Vector(p)).normalized()
    n = u.cross(Y).normalized()*w*.5
    v = Y*d*.5
    start = Vector(p)
    b.prism([start-v-n,start+v-n,start+v+n,start-v+n],Vector(q)-start,ink)


def lamp(b,p,scale,colors):
    """A loop-mounted oil lantern with a flared top, wick and glass guard."""
    base = Vector(p)
    s = scale
    def v(x,y,z):
        return base+Vector((x,y,z))*s
    iron,gold = colors.steel,colors.gold
    for h,low,high,d,ink in [
        (-.32,.227,.181,.067,iron[1]),(-.26,.188,.208,.046,gold[3]),
        (-.222,.159,.196,.094,colors.flame),(-.14,.196,.158,.281,colors.glow),
        (.13,.204,.21,.042,gold[4]),(.166,.29,.14,.114,iron[2]),
        (.268,.124,.108,.089,gold[2]),(.343,.162,.044,.067,iron[1])]:
        b.bore(v(0,0,h),v(0,0,h+d),low*s,ink,10,high*s)
    for i in range(4):
        u = ray(i*pi*.5+pi*.25)*s
        b.bore(v(0,0,-.24)+u*.185,v(0,0,.166)+u*.192,.019*s,iron[1],5)
    for i in range(12):
        def q(a):
            return v(.137*cos(a),0,.43+.153*sin(a))
        b.bore(q(tau*i/12),q(tau*(i+1)/12),.016*s,iron[3],5)
    b.bore(v(0,0,-.347),v(0,0,-.294),.085*s,gold[1],8,.119*s)
