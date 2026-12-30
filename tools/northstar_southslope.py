"""Domestic millwork on the south slope. All windows look toward local -Y."""

from math import atan2
from mathutils import Vector

from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_housewares import Z
from northstar_navigation import rotate


def bay(m: Lot, x, y, z, w, h, shade, frame, *, depth=5.736, light=True, sill=True):
    """A full three-face oriel with a pitched cap, side lights and a continuous sill."""
    b,cap=m.b,m.cap
    front=w*.244
    outline=[Vector((x+u,y+v,z)) for u,v in
             [(-w*.5,.328),(-front,-depth),(front,-depth),(w*.5,.328)]]
    center=Vector((x,y-depth*.34,z))
    def rim(s,dz):
        return [center+(p-center)*s+Z*dz for p in outline]
    b.prism(rim(1.,0.),Z*h,shade[3])
    b.prism(rim(1.133,-.936),Z*1.186,frame[4])
    b.prism(rim(1.129,h-.316),Z*1.172,frame[5])
    top=rim(.771,h+2.873)
    bottom=rim(1.147,h+.771)
    b.prism(top,Z*.682,shade[2])
    cap.prism([p+Z*.556 for p in top],Z*1.388,m.snow[6])
    for i,(a,q) in enumerate(zip(outline,outline[1:])):
        v=q-a
        lo=[bottom[i],bottom[i+1],top[i+1],top[i]]
        b.prism(lo,Z*.668,shade[4])
        cap.prism([p+Z*.566 for p in lo],Z*1.218,m.snow[6])
        theta=atan2(v.y,v.x)
        for group in (b,cap):
            rotate(group,theta,(a+q)*.5)
        span=v.length
        b.box(0.,-.163,h*.5,span,.516,h*.935,shade[1])
        for s in (-1,1):
            b.box(s*(span*.5-.358),-.376,h*.494,.783,.912,h*.981,frame[4])
            paint=(m.warm if i==1 else m.cream) if light else m.pane[3+(i==1)]
            b.box(s*span*.232,-.479,h*.427,span*.428-.441,.313,h*.562,paint)
            b.box(s*span*.232,-.48,h*.828,span*.428-.441,.297,h*.142,m.pane[4])
        b.box(0.,-.632,h*.519,.372,.617,h*.928,frame[4])
        for level in (.106,.729,.926):
            b.box(0.,-.676,h*level,span-.282,.672,.682,frame[5])
        if sill:
            b.box(0.,-.821,h*.069,span+.518,1.93,.741,frame[4])
            cap.eased((0.,-1.061,h*.068+.572),(span,1.492,.64),.337,m.snow[6],n=2)
        rotate(b)
        rotate(cap)
    for p,q in zip(bottom,top):
        b.bore(p+Z*.576,q+Z*.576,.237,shade[5],6)
    if z>4.812:
        for s in (-1,1):
            x0=x+s*w*.219
            b.bend([(x0,y-.237,z-4.572),(x0,y-1.312,z-2.861),
                    (x0,y-depth+.62,z-.454)],.814,frame[3],7)


def trellis(m,x,y,z,w,d,paint,frame,*,uprights=True):
    """A small covered stoop with paired turned uprights or short wall brackets."""
    b=m.b
    m.shed((x-w*.5,y-d,x+w*.5,y+.631),z,2.271,paint,frame,6)
    for s in (-1,1):
        u=x+(w*.5-2.081)*s
        if uprights:
            b.lathe((u,y-d+1.234,0.),[(0.,1.492,frame[3]),(2.18,1.45,frame[4]),
                    (2.793,1.148,frame[5]),(5.472,.973,frame[3]),(6.894,.798,frame[5]),
                    (z-7.632,.701,frame[5]),(z-6.783,1.131,frame[3]),
                    (z-5.752,.908,frame[4]),(z-2.237,.936,frame[4])],8)
            brace(b,(u,y-d+1.249,z-7.343),(u-s*4.206,y-d+1.249,z-2.179),
                  .963,1.229,frame[4])
        else:
            b.bore((u,y,z-6.773),(u,y-d+.716,z-2.391),.551,frame[3],8)
        b.box(u,y-.734,z-3.222,1.828,1.611,6.822,frame[4])
