"""Winter shelters on the 12 by 12 drawing. The first bay is the door."""
from math import cos, pi, sin, tau

from mathutils import Matrix, Vector

from northstar_districts import courses, lamp, outline, shopdoor
from northstar_farmstead import brace
from northstar_housewares import X, Y, Z


def lodge(m,wall,trim,door,seed,*,eave=37.683,logs=True,hot=True):
    m.eave=eave
    m.rect=(4.921,22.741,91.079,91.361)
    m.house(wall,m.ledge,trim,mode="logs" if logs else "wood",
            seed=seed,arched=False,cornice=False)
    b,s,c=m.body,m.s,m.c
    b.eased((48.,12.911,2.214),(87.448,19.418,4.402),.697,m.ledge[3])
    for i in range(9):
        y=4.344+2.121*i
        b.eased((48.,y,4.721),(87.746,2.043,.714),.151,c.ash[3+int((i+2)%3>0)])
    shopdoor(b,m,24.,13.527,door,trim,z=5.068,glass=m.hot if hot else m.cold)
    b.box(24.,17.976,16.998,18.117,9.968,24.268,trim[2])
    for j in range(3):
        h=1.662*(j+1)
        b.eased((24.,2.314+.834*j,h*.5),(17.737-j*.338,3.784-j*.678,h),
                .342,c.ash[2+j%2])
        b.eased((24.,.848+1.354*j,h),(18.136-j*.338,1.348,.371),.23,c.ash[5])
    m.bay(8.962,7.619,trim,lit=hot,z=11.372,h=15.161,y=18.463,n=1,bow=.724)
    for u in (14.221,33.779,61.964,89.291):
        b.lathe((u,7.635,4.86),[(0.,2.243,m.ledge[2]),(3.517,2.187,m.ledge[4]),
            (4.362,2.384,m.ledge[5]),(4.681,1.676,trim[2]),
            (6.115,1.691,trim[3]),(6.661,1.828,trim[5]),(7.276,1.432,trim[3]),
            (eave-14.166,1.281,trim[4]),(eave-13.988,1.573,trim[5]),
            (eave-13.424,1.741,trim[3]),(eave-9.11,1.721,trim[2]),
            (eave-8.421,2.292,trim[4])],8,smooth=False)
        for sign in (-1,1):
            if u+sign*7.6>94.:continue
            brace(b,(u,7.617,eave-10.364),(u+sign*7.6,7.617,eave-3.849),
                  2.032,2.256,trim[3])
        b.knob((u,5.857,eave-10.778),.396,c.gold)
    for u in (14.233,33.767):
        lamp(b,m,u,6.614,19.112,m.tin)
    b.eased((48.,8.116,eave-4.026),(87.127,6.547,2.515),.286,trim[2])
    outline(b,s,(3.564,4.791,92.436,92.752),eave-2.745,1.752,trim[3],over=.746)
    outline(b,s,(3.121,3.452,92.879,93.311),eave-1.071,1.294,trim[4],over=.747)
    for j in range(15):
        x=6.164+5.977*j
        b.eased((x,10.429,eave-3.126),(2.021,16.156,2.734),.187,trim[4])
        b.bore((x,2.587,eave-3.147),(x,2.189,eave-3.147),.519,c.oak[5],7)
    for x,w in ((9.155,9.672),(62.366,58.627)):
        s.eased((x,4.382,5.268),(w,2.878,.991),.952,m.snow[5])
    # Short drips gather underneath a few exposed joists.
    for j,length in enumerate((1.539,2.838,1.988,3.894,1.521,2.516,3.746,1.827,2.25)):
        x=(6.2,8.1,39.172,41.29,42.46,64.72,84.941,85.949,87.149)[j]
        s.lathe((x,3.671,eave-1.353),[(0.,.661,m.snow[6]),(1.145,.537,m.snow[5]),
            (2.187+length,.082,c.sky[6])],6,-Z,smooth=False)


def stack(m,x,y,foot,top,block):
    b,s,c=m.body,m.s,m.c
    rect=(x-4.492,y-4.951,x+4.492,y+4.951)
    courses(b,m,rect,foot,top,block,step=5.198,row=2.504,seed=157)
    outline(b,s,rect,top-1.368,1.787,block[3],over=.542)
    outline(b,s,rect,top+.328,1.324,m.ledge[5],over=1.072,snow=m.snow[5])
    b.lathe((x,y,top+1.324),[(0.,3.775,c.iron[2]),(1.996,3.772,c.iron[3]),
        (2.726,3.029,c.iron[3]),(6.343,3.078,m.tin[2]),(6.626,3.713,m.tin[3]),
        (7.421,3.746,m.tin[4]),(7.474,2.616,c.iron[0])],14)
    for i in range(6):
        t=tau*i/6
        p=Vector((x+3.262*cos(t),y+3.262*sin(t),top+8.247))
        b.bore(p,p+Z*3.525,.189,c.iron[2],7)
    b.lathe((x,y,top+11.302),[(0.,5.122,c.iron[2]),(.522,5.198,c.iron[4]),
        (2.698,.336,m.tin[4])],16)
    s.lathe((x,y,top+11.662),[(0.,5.061,m.snow[4]),(.893,5.162,m.snow[5]),
        (2.956,.942,m.snow[6])],16)


def pine_mark(b,p,dye,scale=1.):
    x,y,z=p
    b.eased((x,y,z),(1.146*scale,1.377,7.143*scale),.261,b.c.ash[4])
    for j in range(3):
        w=(3.612-.714*j)*scale
        v=z+(.241+1.981*j)*scale
        for side in (-1,1):
            path=[(x+side*w,y,v-2.241*scale),(x,y,v+2.711*scale),
                  (x,y-.874,v-1.616*scale)]
            if side==1:path.reverse()
            b.prism(path,(0,.756,0),dye[3+int(side>0)])
