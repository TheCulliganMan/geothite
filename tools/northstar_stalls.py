"""Half-depth shop lots, kept inside the four rows of their native footprints."""
from northstar_districts import clapboards, courses, faces, outline
from northstar_navigation import panes, rotate


def kiosk(m,wood,trim,foot,seed,*,eave=30.631):
    """Trim a 64 by 32 bay. Cut one side window per return."""
    b,s=m.body,m.s
    m.seed=seed
    m.rect=(3.328,12.649,60.672,28.131)
    m.eave=eave
    courses(b,m,(2.45,8.661,61.55,29.062),.019,4.714,foot,step=7.698,row=2.237,seed=seed)
    outline(b,s,(1.941,8.238,62.059,29.667),4.117,.944,foot[5],over=.101)
    clapboards(b,m,m.rect,4.769,eave-5.671,wood,trim,width=2.439)
    for j,(a,p,span) in enumerate(faces(m.rect)):
        if j==0:continue
        rotate(b,a,p)
        n=4 if j==2 else 1
        for i in range(n):
            x=(i+.5)*span/n
            panes(b,x,-.763,9.466,8.886,11.184,trim,(i+seed+j)%3!=1,False)
            for z in (8.618,21.414):
                b.eased((x,-1.256,z),(10.746,2.613,1.426),.213,trim[5 if z>20 else 2],n=2)
        rotate(b)
    b.eased((32.,16.551,eave-1.172),(59.733,27.973,2.556),.339,trim[2])
    b.eased((32.,16.588,eave+.037),(61.627,28.771,.888),.396,trim[4])
    b.box(32.,8.516,eave-3.753,58.371,9.342,3.061,wood[3])
    for j in range(10):
        x=5.648+5.856*j
        b.eased((x,7.254,eave-3.114),(1.741,9.691,1.779),.211,trim[4])
        b.knob((x,2.514,eave-3.154),.366,m.c.gold)
