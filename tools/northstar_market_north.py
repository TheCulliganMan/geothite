"""Outfitters in the north woods and the mill country."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip, rolled
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate

from northstar_clinic_city import sunburst
from northstar_clinic_north import cross_gable, monitors
from northstar_clinic_roofs import hall
from northstar_districts import seamed_roof
from northstar_navigation import panes
from northstar_pitched import pitch, ridge
from northstar_winona import flue


def log_portico(m,posts,iron,*,honey=False):
    b,s,c=m.body,m.s,m.c
    m.door(iron,posts,light=honey,lanterns=False)
    m.corner(posts,n=2,bow=.873,h=13.727,flowers=not honey)
    m.window(iron,posts,n=5,h=15.661,slats=honey,lit=not honey)
    for i,x in enumerate((3.178,13.123,34.877,60.822)):
        y=5.412
        b.bore((x,y,.167),(x,y,24.162),1.411,posts[3],10,1.131)
        for z in (4.182,19.631,22.318):
            b.bore((x,y,z),(x,y,z+.866),1.436,iron[3],10)
            b.knob((x,y-1.379,z+.424),.304,c.gold)
        b.eased((x,y,1.987),(3.327,3.456,4.072),.386,m.grey[4])
        for side in (-1,1):
            if (i==0 and side<0) or (i==3 and side>0):continue
            brace(b,(x,y,19.321),(x+side*4.063,y,23.618),1.113,1.392,posts[4])
        b.bore((x,12.38,23.638),(x,1.918,23.638),1.306,posts[2],12)
        for j,r in enumerate((1.051,.668,.278)):
            b.bore((x,2.032,23.638),(x,1.836-j*.08,23.638),r,posts[5-j],11)
    b.bore((2.348,4.627,24.431),(61.652,4.627,24.431),1.363,posts[3],12)
    b.eased((32.,8.347,27.827),(57.294,9.647,7.048),.728,iron[2])
    for i in range(14):
        x=5.649+i*4.054
        b.front((x,3.442,27.984),(3.473,.572,4.424),.221,
                m.hot if i%3==int(honey) else m.cold)
        b.box(x,3.231,28.826,3.625,.517,.398,c.gold[4])
    for x in (14.126,33.874):
        m.hanging(x,2.873,24.971,5.821)
    m.fascia(26.413,y=2.314,scale=.721,paint=iron)


def bemidji(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.978,12.663,60.022,59.09)
    m.house(c.ash,m.grey,m.sand,mode="logs",seed=61,crown=m.blue,arched=False)
    log_portico(m,c.walnut,m.blue)
    h=hall(m,27.04,m.blue,c.oak,m.sand,bays=12,recess=4.336)
    # A continuous four-bent truss under the gambrel. Twin glazed bays
    # flank the enamel pack. The projecting beams have visible sawn ends.
    for side in (-1,1):
        x=32.+side*15.479
        panes(b,x,5.713,38.772,7.319,10.628,c.walnut,side>0,True)
        p=32.+side*10.312
        q=32.+side*24.518
        b.box(p,5.876,45.375,1.194,2.964,20.731,c.walnut[3])
        for a,t in (((q,36.468),(p,54.627)),((p,55.968),(32.,h-1.815)),
                    ((p,51.327),(32.,h-2.383))):
            brace(b,(a[0],3.924,a[1]),(t[0],3.924,t[1]),1.132,1.488,c.walnut[3])
        for x,z in ((p,54.812),(p,36.263),(q,36.276)):
            b.bore((x,7.712,z),(x,1.774,z),1.087,c.walnut[3],10)
            b.bore((x,1.863,z),(x,1.583,z),.741,c.ash[5],10)
        b.box(32.+side*15.61,4.644,38.223,9.184,3.132,.853,m.blue[3])
    b.eased((32.,4.042,36.473),(53.119,1.624,1.617),.248,c.walnut[4])
    m.sign(32.,46.424,y=5.273,paint=m.blue,scale=1.089)
    star(b,(32.,4.663,h-5.347),1.669,c.gold)
    flue(b,s,m,22.413,44.316,h-6.52,h+6.87,m.grey)


def ely(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.978,12.663,60.022,59.09)
    m.house(c.walnut,m.ledge,m.sand,mode="logs",seed=517,crown=m.sage,arched=False)
    log_portico(m,c.ash,m.sage,honey=True)
    h=m.eave
    peak=h+32.043
    # Long green roof over a cedar loft. The projecting ends of the
    # rafters have a second, shallower cut at the outer tips.
    for side in (-1,1):
        x=32.+30.636*side
        u=32.+24.477*side
        near,far=(1.373,62.627) if side==1 else (62.627,1.373)
        for j,(a,d,l,t) in enumerate(((x,u,h+.771,h+3.785),(u,32.,h+3.785,peak))):
            folded(b,s,m,((a,near,l),(a,far,l),(d,near,t),(d,far,t)),m.sage,
                   13,seed=31+j,apron=.467)
            for y in (1.686,62.314):
                brace(b,(a,y,l-.473),(d,y,t-.473),1.491,1.764,m.sand[4])
                brace(b,(a,y,l+.413),(d,y,t+.413),.329,1.861,c.gold[4])
            for y in (9.782,61.342):
                b.relief([(a,h-1.128),(d,h-1.128),(d,t-.46),(a,l-.518)],y,3.543,c.walnut[3])
        for i in range(8):
            p=32.+side*(1.464+2.916*i)
            z=peak-abs(p-32.)*(peak-h-3.785)/24.477-1.463
            b.box(p,6.326,(h+z)*.5,2.614,.865,z-h,c.ash[3+(i+1)%2])
        for k in (6.232,11.193,16.393):
            y=6.34
            z=peak-k*1.154-2.68
            x=32.+side*k
            b.front((x,y,(z+h)*.5),(3.941,1.064,z-h-2.714),.262,
                    m.hot if k!=11.193 else m.cold)
            b.box(x,5.631,h+8.364,4.211,.387,.483,c.oak[4])
        brace(b,(32.+side*22.661,2.542,h+.735),(32.,2.542,peak-5.531),
              .864,1.378,c.oak[4])
        brace(b,(32.+side*16.739,2.146,h+6.516),(32.,2.146,h+6.516),
              1.532,1.716,c.ash[4])
    b.bore((32.,1.046,peak+.143),(32.,62.86,peak+.143),.872,m.sage[3])
    s.bore((32.,1.163,peak+.973),(32.,62.869,peak+.973),.921,m.snow[6])
    b.box(32.,5.578,h+13.515,1.726,2.716,27.196,c.oak[4])
    cross_gable(m,24.96,span=16.24,rise=25.76,root=35.699)
    m.sign(47.446,26.448,y=3.298,scale=.681,paint=m.sage)
    # Alpine compass from spun copper with a cream four-pointed inlay.
    p=(32.,3.431,50.674)
    porthole(b,m,p,6.118,m.sage,False)
    star(b,(32.,2.545,50.674),4.693,c.gold)
    for side in (-1,1):
        b.knob((32.+side*15.972,1.163,h+6.521),.675,c.gold)
    flue(b,s,m,19.431,44.671,h+11.438,peak-.371,m.grey)


def rapids(m):
    from northstar_clinic_branches import gable
    b,s,c=m.body,m.s,m.c
    m.eave=34.287
    m.house(m.brick,m.grey,c.walnut,seed=187,arched=False,crown=m.sand)
    m.door(m.tin,c.walnut,light=True)
    m.window(m.tin,c.ash,n=4,h=16.762,slats=True)
    m.corner(c.walnut,n=2,bow=1.618,h=14.438)
    m.truss(3.224,60.776,23.227,m.port,m.grey,y=4.825,height=6.529,sections=12)
    for i in range(5):
        x=8.098+i*11.929
        b.box(x,9.767,26.677,11.911,6.056,8.713,c.walnut[2])
        for j in (-1,1):
            b.front((x+j*2.728,6.649,26.536),(4.761,.667,5.795),.424,
                    m.hot if (i+j)%3 else m.cold)
    m.fascia(26.567,paint=m.port,scale=.71)
    m.sign(47.477,26.48,y=3.618,scale=.764,paint=m.enamel)
    # The factory's two gables spring from a single slate skirt. The
    # north-facing lights further back are separate folded roofs.
    metal_hip(b,s,m,(1.281,6.831,62.719,62.192),m.eave,14.554,6.026,20.887,
              m.tin,bays=13,seed=53)
    outline(b,s,(1.917,2.562,62.083,10.329),m.eave-1.253,1.927,m.tin[3],snow=m.snow[5])
    for i,x in enumerate((16.224,47.776)):
        gable(m,x,m.eave+.273,55.327,27.613,17.716,m.tin,m.sand,c.ash)
        for side in (-1,1):
            brace(b,(x+side*9.263,2.631,33.526),(x+side*6.754,2.631,42.398),
                  1.343,1.241,c.walnut[2])
            b.bore((x+side*9.114,4.663,34.141),(x+side*9.114,1.879,34.141),
                   .737,c.gold[3],10)
        b.box(x,2.943,34.126,24.291,1.841,1.233,m.port[2])
        porthole(b,m,(x,2.428,40.357),4.886,c.gold,True)
        b.box(x,2.077,40.349,.813,.376,8.159,c.walnut[2])
        b.box(x,2.067,40.559,8.194,.446,.663,c.walnut[2])
        star(b,(x,2.041,47.551),1.438,c.gold)
    monitors(m,32.,26.24,12.362,15.573,58.191,10.618,count=3)
    for side in (-1,1):
        x=32.+side*13.632
        b.box(x,35.868,56.937,1.247,46.717,4.543,m.port[3])
        for j in range(7):
            b.box(x,15.686+j*6.718,56.234,2.417,1.474,5.345,c.walnut[2])


def border_tank(m):
    b,s,c=m.body,m.s,m.c
    p=Vector((32.,37.312,55.723))
    dark=m.tin
    # Four legs and crossed tension rods extend into the curved roof.
    for i in (-1,1):
        for j in (-1,1):
            foot=p+Vector((i*6.144,j*6.144,0.))
            b.eased(foot+Z*4.183,(1.353,1.353,11.649),.267,dark[3])
            b.eased(foot+Z*1.136,(2.426,2.426,3.316),.318,dark[1])
            for axis,sign in ((X,i),(Y,j)):
                b.bore(foot+Z*1.317,foot-axis*sign*12.288+Z*9.533,.278,dark[3],7)
        for axis in (X,Y):
            b.eased(p+axis*(i*6.144)+Z*5.641,(1.568,1.578,1.845),.331,c.gold[3])
    b.eased(p+Z*9.807,(19.473,19.473,1.691),1.19,dark[2])
    b.lathe(p,[(10.413,9.71,m.blue[1]),(11.417,10.041,m.blue[3]),
               (12.619,10.233,c.gold[3]),(14.331,10.07,m.enamel[3]),
               (16.21,10.086,m.milk[6]),(18.232,10.086,m.red[4]),
               (21.117,10.07,m.enamel[4]),(21.914,10.246,dark[4]),
               (23.936,10.017,m.enamel[3]),(24.828,11.041,c.gold[4]),
               (25.513,11.164,m.tin[2]),(30.372,1.272,m.red[4])],n=24)
    for i in range(24):
        t=i*tau/24
        d=Vector((cos(t),sin(t),0.))
        for h in (12.142,21.481):
            b.bore(p+d*10.116+Z*h,p+d*10.544+Z*h,.227,c.gold[4],7)
        b.bore(p+d*11.147+Z*25.547,p+d*1.287+Z*30.317,.124,m.red[5],6)
    s.bore(p+Z*25.984,p+Z*31.162,10.999,m.snow[6],24,1.643)
    b.lathe(p,[(29.742,1.409,dark[2]),(30.942,1.783,dark[3]),(31.371,1.821,c.gold[4]),
               (34.119,1.498,c.berry),(34.784,.79,c.berry),(35.184,.086,c.berry)],n=12)
    for x in (-1.737,1.737):
        b.bore(p+Vector((x,-10.913,8.942)),p+Vector((x,-10.913,25.318)),.202,c.gold[3],7)
    for i in range(8):
        q=p-Y*10.913+Z*(9.851+i*2.061)
        b.bore(q-X*1.846,q+X*1.846,.165,c.gold[4],7)


def falls(m):
    from northstar_townclock import clock
    b,s,c=m.body,m.s,m.c
    trim=m.blue
    m.house(m.grey,m.grey,m.pale,seed=227,crown=trim,arched=False)
    m.door(trim,m.port,light=True)
    m.window(trim,n=5,bow=1.77,lit=True)
    m.corner(trim,flowers=False,n=2)
    m.hood(32.,10.617,27.667,60.443,8.145,4.617,trim,m.milk,15)
    m.fascia(26.112,paint=m.enamel)
    m.sign(47.218,26.386,y=3.612,scale=.752,paint=m.enamel)
    b.box(32.,9.839,28.153,55.554,4.834,7.481,trim[2])
    for x in (8.31,55.69):
        m.hanging(x,2.672,23.162,4.814)
    h=m.eave
    # The full breadth of the shop is covered by one rolled barrel with
    # an open fanlight. The enamel dial is a separate local-space part.
    rolled(m,32.,30.371,h,1.513,20.27,(1.709,62.291),m.enamel,wood=trim)
    b.box(32.,8.217,h+1.622,59.873,8.437,3.476,trim[2])
    sunburst(b,m,32.,4.46,h+3.334,23.717,14.381,m.milk)
    at=(32.,1.888,h+10.682)
    r=6.336
    m.dial=(clock(b,m,at,r,"BorderDial"),at,r)
    # Matched spruce silhouettes in warm brass flank the dial.
    for x in (10.929,53.071):
        b.box(x,4.175,h+5.514,.887,1.492,9.228,c.gold[4])
        for j in range(3):
            z=h+3.429+j*2.244
            w=3.877-j*.572
            b.relief([(x-w,z),(x+w,z),(x,z+3.837)],4.522-j*.146,1.143,c.gold[5])
    border_tank(m)
