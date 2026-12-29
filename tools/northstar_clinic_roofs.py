"""Broken-pitch mill and northwoods roofs. The section is in lot pixels."""
from math import cos, sin, pi
from mathutils import Vector

from northstar_copper import folded
from northstar_farmstead import brace
from northstar_housewares import X, Y, Z


def hall(m,rise,metal,end,rim,*,valley=False,bays=11,recess=0.):
    b,s=m.body,m.s
    h=m.eave
    x,y,x1,y1=1.337,2.482 if valley else 1.268,62.663,62.732
    if valley:
        r=rise+11.76
        profile=[(x,r),(8.682,rise+10.),(19.164,rise+5.6),(27.68,rise)]
    else:
        profile=[(x,3.04),(6.552,5.28),(14.21,.78*rise),(28.64,rise)]
    points=[(u,h+z) for u,z in profile+[(64.-u,z) for u,z in profile[::-1]]]
    for side in (-1,1):
        front=32.+side*29.053+(recess if side<0 else 0.)
        # Broad vertical panels behind the end molding. Each stops at the
        # pitch break so no joint extends past the hem.
        for i,((u,z),(t,k)) in enumerate(zip(points,points[1:])):
            n=max(1,round((t-u)/2.305))
            for j in range(n):
                l=u+(t-u)*j/n
                r=u+(t-u)*(j+1)/n
                a=z+(k-z)*j/n
                d=z+(k-z)*(j+1)/n
                b.relief([(l,h-1.347),(r,h-1.347),(r,d-.67),(l,a-.67)],
                         front+1.12,2.24,end[2+(j*7+i)%3])
                b.box(l,front+side*1.142,(a+h-2.241)*.5,.213,.494,a-h-.31,end[4])
        b.eased((32.,front,h-.11),(61.421,3.203,1.674),.494,rim[4])
    for i,((a,q),(u,z)) in enumerate(zip(points,points[1:])):
        if q==z:
            w=u-a
            if valley:
                b.eased((32.,32.,q-.583),(w+.723,61.934,1.461),.398,rim[2])
                for j in range(3):
                    b.eased((32.+2.634*(j-1),32.,q+.366),(1.866,61.864,.67),.192,metal[3])
                s.eased((32.,32.,q+1.093),(w-.144,61.342,1.374),.511,m.snow[5])
            else:
                b.eased((32.,32.,q-.213),(w+.594,62.028,1.194),.591,metal[3])
                b.eased((32.,32.,q+.652),(w-.311,62.347,.711),.243,rim[4])
                s.eased((32.,32.,q+1.461),(w+.261,62.292,1.581),.79,m.snow[5])
        else:
            lo,hi=[(a,q),(u,z)] if q<z else [(u,z),(a,q)]
            p,t=(y1,y) if lo[0]<hi[0] else (y,y1)
            pts=[(l,f,j) for l,j in (lo,hi) for f in (p,t)]
            folded(b,s,m,pts,metal,bays,seed=m.seed+i,apron=.417)
        for j in (-1,1):
            front=y if j<0 else y1
            p=Vector((a,front,q-.468))
            t=Vector((u,front,z-.468))
            brace(b,p,t,1.413,1.289,rim[4])
            b.bore(p+Y*j*.654,t+Y*j*.654,.176,rim[5],7)
        b.bore((a,y,q+.251),(a,y1,q+.251),.437,rim[3],8)
    b.bore((x1,y,points[-1][1]+.251),(x1,y1,points[-1][1]+.251),.437,rim[3],8)
    if valley:
        for i in (-1,1):
            p=32.+i*29.987
            b.box(p,32.,h+(rise+10.513)*.5,1.287,59.749,rise+12.522,end[3])
            for row in range(10):
                v=5.133+5.997*row
                b.box(p+i*.673,v,h+9.371,.311,5.731,13.671,metal[2])
                b.box(p+i*.882,v,h+9.421,.164,4.755,11.975,m.hot if row%3 else m.cold)
    else:
        for x in (2.632,61.368):
            b.box(x,32.,h+.286,3.231,57.923,4.111,end[2])
    return h+rise
