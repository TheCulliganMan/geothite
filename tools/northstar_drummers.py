"""The Pipboom line. Painted wood at the quarry and a hand-drawn ranger notice."""

from math import cos, pi, sin

from mathutils import Matrix, Vector

from northstar_art import bead
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


def boomruff(m,x,y,z):
    """A relief for Veska, patterned on the MN_114 studio portrait."""
    b,oak,cream,amber=m.b,m.c.walnut,m.c.ivory,m.sand
    rotate(b,0.,(x,y,z))
    # Fan blades are fixed at the root and wider toward the rounded edge.
    for j in range(-5,6):
        a=(j/5)*1.827
        d=X*sin(a)+Z*cos(a)
        f=Vector((0.,.146,-3.274))+d*5.648
        tint=amber if j%2 else oak
        bead(b,f,d*9.823,2.213,tint[2:4],9)
        bead(b,f+d*4.264-Y*1.583,d*4.575,1.476,tint[3:5],8)
    for s in (-1,1):
        # The swept ears curl away from the orbital disc.
        b.relief([(s*u,v) for u,v in ((3.511,5.067),(5.424,5.221),(7.917,3.832),
                  (9.473,3.672),(8.339,2.038),(5.242,.428),(3.281,1.091))],1.048,3.387,oak[2])
        b.relief([(s*u,v) for u,v in ((2.986,5.711),(4.916,8.053),(5.945,5.187),
                  (4.838,3.812))],.521,2.983,oak[3])
    b.lathe((0.,1.311,1.142),[(0.,5.912,oak[1]),(2.818,6.343,oak[2]),
            (4.223,5.801,oak[3]),(5.014,4.484,oak[3]),(5.464,2.773,oak[4])],24,-Y)
    b.relief([(-2.704,6.272),(-1.047,7.138),(1.021,7.138),(2.819,6.321),
              (1.413,3.231),(0.,1.942),(-1.434,3.202)],-3.431,.746,amber[4])
    for i in (-1,0,1):
        h=10.788 if i<0 else 9.588-i*.861
        v=[Vector((u,-3.316,t)) for u,t in ((i*1.136,5.682),(i*1.746,8.711),
           (i*1.938+.768,h),(i*2.011+2.617,h+.628))]
        b.bend(v,1.161,oak[3] if i else amber[4],9)
        b.bore(v[-1],v[-1]+X*1.111-Z*.216,1.136,oak[3] if i else amber[4],9,.042)
    for s in (-1,1):
        e=Vector((s*3.049,-3.812,2.384))
        b.lathe(e,[(0.,2.426,oak[1]),(.469,2.188,m.jet[0]),(.801,1.886,cream[6])],18,-Y)
        b.lathe(e-X*(s*.384)-Y*.681,[(0.,1.35,oak[2]),(.486,1.321,oak[2]),
                (.772,1.174,m.jet[0])],16,-Y)
        b.bore(e-X*(s*.771)-Y*1.352+Z*.481,e-X*(s*.771)-Y*1.568+Z*.481,.462,m.cream,10)
        # Twin resonance chambers. Retain the large orange cheeks, distinct
        # from Pipboom's single dark round marking and Prairondo's long crest.
        q=Vector((s*3.393,-.738,-3.941))
        b.lathe(q,[(0.,3.812,amber[2]),(2.712,4.279,amber[2]),(4.116,3.863,m.wheat[3]),
                (4.861,3.039,m.wheat[4]),(5.412,1.718,m.wheat[5])],22,-Y)
        b.bore(q-X*1.111-Y*5.041+Z*1.793,q-X*1.111-Y*5.612+Z*1.793,.611,cream[5],9)
    b.lathe((0.,-3.818,.137),[(.073,1.543,amber[2]),(1.827,1.471,amber[4]),
            (2.571,.999,amber[5]),(3.441,.164,amber[3])],8,-Y)
    rotate(b)


def pipboom(m,x,y,z,size=1.):
    """Pinned outline of MN_113. Someone has just added the feet in red pencil."""
    b,c=m.b,m.c
    rotate(b,0.,(x,y,z))
    b.rotation=Matrix.Scale(size,3)
    b.front((0.,0.,0.),(15.868,1.473,16.213),.757,c.walnut[2])
    b.box(0.,-.838,0.,14.813,.543,15.149,c.paper[5])
    ink=c.walnut[1]
    def pen(points,paint=ink,r=.176,d=1.831):
        b.bend([(a,-d,t) for a,t in points],r,paint,6)
    for j in range(7):
        a=j*.243+.128
        d=X*sin(a)+Z*cos(a)
        q=Vector((1.387,-1.214,-1.422))+d*.914
        b.bore(q,q+d*4.521,.393,c.gold[4] if j%2 else ink,7,.641)
    face=Vector((-1.231,-1.707,.165))
    b.lathe(face,[(0.,3.954,ink),(.184,3.881,ink),(.254,3.531,c.gold[5])],22,-Y)
    for i in range(3):
        pen([(-1.321+i*.516,3.661),(-1.043+i*.674,5.36-.457*i),
             (i*.816,6.113-i*.516)],d=2.023,r=.311)
    b.relief([(-6.648,.767),(-4.276,1.436),(-4.511,.171)],-1.981,.441,c.oak[3])
    for p,r,col in (((-3.,-2.189,1.229),1.026,ink),((-3.271,-2.471,1.43),.377,c.ivory[6]),
                     ((-3.114,-2.169,-1.261),1.594,c.oak[2])):
        b.bore(p,Vector(p)-Y*.29,r,col,13)
    for i in range(3):
        pen([(1.414,.167-i*.491),(4.831-i*.389,-.321-i*.854)],ink,.341,2.123)
    for i in (-1,1):
        pen([(i*1.156,-3.137),(i*1.714,-5.621),(i*1.714-1.428,-5.987)],c.plum[3],.239,2.174)
    for s in (-1,1):
        b.bore((s*6.437,-.936,6.646),(s*6.437,-1.648,6.646),.529,c.plum[3],8)
    rotate(b)
