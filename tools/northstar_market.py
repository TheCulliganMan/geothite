"""Shared trade mark and glazed display joinery for the regional marts."""
from math import cos, sin, tau
from mathutils import Matrix, Vector

from northstar_art import ramp
from northstar_districts import nameboard
from northstar_navigation import rotate
from northstar_storefronts import Storefront


def river():
    return ramp("River enamel","101534 182248 203e71 1d5791 2379b1 439bcd 82ceeb",.391,.179)


def satchel(b,x0,y0,z0,indigo,brass,milk,scale=1.,n=8):
    # Brass stays pass through the backing and into the roof rail.
    x,y,z=0.,5.394,36.96
    b.rotation=Matrix.Scale(scale,3)
    b.origin=Vector((x0,y0,z0))-b.rotation@Vector((x,y,z))
    for sign in (-1,1):
        u=x+sign*3.186
        b.eased((u,y+2.,33.49),(1.748,4.582,8.115),.28,indigo[1])
        b.bore((u,y+.35,36.282),(u,y+8.938,32.832),.551,brass[3],8)
    for i,(rad,ink) in enumerate(((8.911,indigo[1]),(8.661,brass[5]),(7.961,indigo[1]),
                                  (7.634,indigo[4]),(7.122,milk[6]))):
        corners=[(x+rad*cos((j+.5)*tau/n),z+rad*sin((j+.5)*tau/n)) for j in range(n)]
        b.relief(corners,y+.527-.373*i if not i else y-.373*i,1.091 if not i else .557,ink)
    for sign in (-1,1):
        b.bend([(x+sign*2.348,3.107,z+1.814),(x+sign*2.084,3.044,z+3.392),
                (x+sign*1.329,3.02,z+4.043),(x,3.02,z+4.18)],.481,indigo[2],9)
    b.front((x,2.997,z-.863),(8.447,1.336,6.643),1.027,indigo[2],4)
    b.front((x,2.463,z-.742),(8.018,.441,6.126),.737,indigo[4],3)
    b.front((x,2.182,z+.719),(8.173,.779,3.097),.934,indigo[3],3)
    b.front((x,1.797,z-.697),(1.543,.421,1.726),.298,brass[5],3)
    b.knob((x,1.552,z-.717),.327,brass)
    for sign in (-1,1):
        b.knob((x+sign*2.821,1.735,z+1.367),.296,brass)
    rotate(b)


class Market(Storefront):
    def __init__(self,c):
        super().__init__(c,"Merchant")
        self.enamel=river()
        self.dial=None

    def sign(self,x=46.97,z=35.191,*,y=5.357,scale=.96,sides=8,paint=None):
        satchel(self.body,x,y,z,paint or self.enamel,self.c.gold,self.milk,scale,sides)

    def fascia(self,z=26.138,*,y=2.379,x=24.,scale=.724,paint=None):
        nameboard(self.body,self,"MART",x,y,z,scale,(paint or self.enamel)[2],
                  self.milk[6],self.c.gold[4])

    def window(self,trim,wood=None,*,n=5,h=16.593,bow=0.,lit=True,slats=False):
        # The window recedes behind the stall. Small goods on the top slab
        # share the same model as the islands inside, even in winter.
        b=self.body
        brass=self.c.gold
        wood=wood or trim
        x=47.47
        self.bay(x,23.076,trim,z=5.46,h=h,n=n,bow=bow,y=9.816+bow,lit=lit)
        b.eased((x,5.672,2.253),(21.986,8.28,4.497),.386,wood[2])
        b.eased((x,5.644,.398),(22.374,8.368,.734),.341,trim[1])
        b.eased((x,5.446,4.714),(22.618,8.672,.611),.386,wood[4])
        b.eased((x,5.446,5.189),(22.792,8.884,.372),.31,brass[4])
        if slats:
            for i in range(9):
                p=x+2.369*(i-4)
                b.box(p,1.553,2.465,2.217,.328,3.329,wood[3+i%2])
                b.bore((p,1.438,3.497),(p,1.166,3.497),.152,brass[2],7)
        else:
            for i in range(3):
                p=x+7.037*(i-1)
                b.front((p,1.51,2.558),(6.618,.411,3.273),.292,wood[3])
                b.front((p,1.273,2.558),(5.767,.233,2.414),.192,wood[4])
                b.knob((p,1.025,3.037),.347)

    def corner(self,trim,*,h=13.756,n=2,bow=1.21,lit=True,flowers=True):
        self.bay(8.349,8.497,trim,h=h,n=n,bow=bow,lit=lit)
        if flowers:
            self.planter(8.062,4.213,8.513,trim)
        else:
            self.bench(8.121,8.534,4.618,self.c.ash)


# Both bays have fixed plinths, so the same references work across roof types.
def display(pair):
    result={}
    for i,name in enumerate(pair):
        stem="provisions" if name in ("Flowers","Bread","Harvest","Preserves") else "drygoods"
        if name.startswith("mpls"):stem="merchants"
        else:name="store"+name
        x,y,a=(42.183,5.169,-.127) if not i else (52.581,5.437,.092)
        result.setdefault(stem,[]).append((name,x,y,5.361,a,.714))
    return result
