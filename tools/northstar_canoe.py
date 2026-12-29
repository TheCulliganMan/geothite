"""Bent cedar hull for portage racks and lake landings. Length runs along X."""
from math import cos, pi, sin
from mathutils import Vector

from northstar_housewares import Z


def canoe(b,ink):
    """Lay the keel at local height zero. Keep two open seat wells and a real yoke."""
    c=b.c
    def hull(u,v,inside=False):
        # As the sheer rises, narrow waterlines close farther inboard. Sweep
        # the stems forward and pinch the bent cedar slats into the gunwales.
        a=v*1.493
        t=abs(u)
        drop=cos(a)
        x=u*(14.765-2.762*drop*t*t)
        w=(1-t**2.19)*4.824+.024
        h=(1-drop)*(4.493+1.293*t**3)+1.653*t**4
        if inside:
            x-=u*.225
            h+=.301*drop
            w*=.932
        return Vector((x,w*sin(a),h))

    slices=28
    slats=14
    for inside in (False,True):
        prev=None
        for i in range(slices+1):
            u=2*i/slices-1
            ring=b.verts(hull(u,2*j/slats-1,inside) for j in range(slats+1))
            if prev:
                for j in range(slats):
                    strip=min(j,slats-1-j)
                    pine=c.ash[4+strip%2]
                    paint=ink[4] if strip in (2,3) else ink[3] if strip<5 else ink[2]
                    if strip==1:
                        paint=c.ivory[5]
                    face=[prev[j],ring[j],ring[j+1],prev[j+1]]
                    b.face(face if inside else face[::-1],pine if inside else paint)
            prev=ring
    for sign in (-1,1):
        # Outwale and inwale are separately bent; brass screws follow
        # the ribs, even on the sharp curve toward each end.
        out=[hull(2*j/slices-1,sign) for j in range(slices+1)]
        b.bend(out,.281,c.walnut[2],8)
        b.bend([v+Z*.199 for v in out],.217,c.oak[4],8)
        b.bend([hull(2*j/slices-1,sign,True) for j in range(slices+1)],.217,c.walnut[3],7)
        b.bend([hull(sign,j/10) for j in range(11)],.281,c.walnut[2],8)
        for j,p in enumerate(out):
            if j%3==1:
                b.bore(p+Z*.353,p+Z*.496,.145,c.gold[4],7)
        a=hull(sign*.793,-1,True)
        d=hull(sign*.793,1,True)
        e=hull(sign,1,True)
        tri=[e,d,a] if sign==1 else [e,a,d]
        b.prism(tri,Z*.265,c.walnut[4])
    for i in range(-5,6):
        b.bend([hull(i*.138,j/9,True) for j in range(-9,10)],.157,c.oak[3],7)
    for sign in (-1,1):
        x=sign*7.473
        for j in (-1,1):
            b.eased((x+j*.961,0,3.721),(.467,7.555-j*sign*1.289,.589),.196,c.walnut[3])
        for i in range(8):
            b.box(x,(i-3.5)*.787,3.643,1.851,.673,.392,c.oak[4+i%2])
    # Laminated yoke, wider where it rests on the shoulders.
    for side in (-1,1):
        b.bend([(0,side*4.938,4.181),(.064,side*3.082,4.092),
                (.135,side*1.874,4.037),(.863,side*.861,4.186),
                (1.032,0,4.191)],.528,c.ash[4],9)
        b.eased((0,3.091*side,4.146),(1.733,2.533,.693),.534,c.walnut[4])
