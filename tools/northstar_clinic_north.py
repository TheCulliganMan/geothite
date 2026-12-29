"""Health stations on the Headwaters and along the northern border."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip, seal
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate
from northstar_clinic_roofs import hall
from northstar_winona import flue


def leech(m):
    b,s,c=m.body,m.s,m.c
    # The first two rows are living trees. The donor's compact clinic
    # occupies exactly the remaining six rows with a lower entrance head.
    m.rect=(3.214,12.663,60.786,43.366)
    m.eave=28.337
    m.house(c.ash,m.lime,c.walnut,mode="wood",seed=44,crown=m.port,arched=False)
    m.door(c.walnut,step=1.791)
    m.bay(8.412,8.822,m.pale,n=2,z=6.685,h=14.612)
    m.bay(47.224,23.871,m.pale,n=5,z=6.685,h=14.612,bow=1.763)
    for x in (3.145,12.946,35.054,60.855):
        b.eased((x,7.263,12.219),(2.943,6.976,24.428),.263,c.walnut[3])
        for z in (2.394,21.528):
            b.eased((x,6.262,z),(3.634,5.864,3.117),.387,m.sand[4])
            b.knob((x,3.154,z),.411,c.gold)
    b.eased((32.,6.583,23.593),(60.112,7.796,1.731),.501,m.sand[3])
    for p in b.points:
        p.z*=23.52/m.eave
    m.eave=23.52
    m.planter(8.293,3.612,6.246,c.walnut)
    m.planter(42.636,3.524,11.553,c.walnut)
    m.plate(54.735,14.328,2.471,post=False)
    for z in (11.161,17.225):
        b.bore((54.735,2.463,z),(54.735,8.841,z),.387,c.gold[3],8)
    metal_hip(b,s,m,(1.047,1.361,62.953,46.639),23.52,10.56,20.08,9.76,m.red,bays=13,seed=14)
    flue(b,s,m,51.753,30.431,27.634,36.412,m.brick)
    for x in (25.727,38.273):
        b.bore((x,3.775,30.153),(x,19.341,30.153),.672,c.walnut[2],9)
    b.front((32.,5.391,29.338),(15.766,3.173,11.468),2.217,m.port[3])
    m.escutcheon(32.,3.287,32.966,8.124)


def porch(m,post,trim,*,light,hood):
    b,c=m.body,m.c
    m.door(post,light=light,lanterns=not hood)
    m.bay(8.493,7.763,trim,n=2,h=14.094,y=9.333,bow=.972)
    m.bay(47.292,23.636,trim,n=5,h=14.093,y=9.658,bow=1.644)
    for i,x in enumerate((3.936,12.762,35.237,60.064)):
        b.lathe((x,5.117,.079),[(0.,1.886,m.ledge[2]),(3.835,1.866,m.ledge[4]),
                (4.327,1.638,c.gold[3]),(4.882,1.467,post[3]),(5.063,1.178,post[4]),
                (19.724,1.082,post[3]),(20.641,1.427,trim[3]),(21.227,1.567,post[3]),
                (23.742,1.642,post[4]),(24.17,1.872,post[3])],10,smooth=False)
        for j in (-1,1):
            if i==0 and j<0 or i==3 and j>0:continue
            brace(b,(x,5.114,19.811),(x+4.35*j,5.114,24.117),1.038,1.364,post[4])
            b.knob((x+.217*j,3.561,20.486),.188,c.gold)
    b.eased((32.,6.244,24.267),(60.234,7.458,1.933),.624,post[3])
    for j in range(12):
        x=5.864+4.754*j
        b.front((x,8.014,27.622),(4.701,9.134,6.157),.622,post[2])
        b.front((x,3.367,27.614),(4.136,.268,4.791),.633,
                m.hot if j%5 in (0,3) else m.cold)
        b.box(x,3.104,27.639,.331,.321,4.844,trim[4])
    b.eased((32.,6.642,30.291),(59.73,8.357,1.442),.536,trim[3])
    if hood:
        for x in (14.147,33.853):
            m.hanging(x,3.134,23.477,4.917)
    m.planter(8.461,4.082,6.167,trim)


def bemidji(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.989,12.663,60.011,59.066)
    m.house(c.ash,m.grey,m.pale,mode="logs",seed=11,crown=m.blue,arched=False)
    porch(m,c.walnut,m.pale,light=True,hood=True)
    m.bench(47.713,18.918,3.467,m.sand)
    h=hall(m,25.2,m.blue,c.ash,m.pale,bays=12)
    # A birch lodge truss surrounds a winter-sky roundel and two windows.
    for d in (-1,1):
        p=(32.+d*16.541,1.144,37.124)
        q=(32.+d*15.476,1.144,53.831)
        r=(32.+d*.84,1.144,58.119)
        brace(b,p,q,1.033,1.184,c.walnut[3])
        brace(b,q,r,1.163,1.173,c.walnut[4])
        brace(b,p,r,.871,.974,c.walnut[3])
        b.knob((q[0],.511,q[2]),.364,c.gold)
        x=32.+d*20.379
        porthole(b,m,(x,1.527,41.973),2.64,m.pale,d<0)
    b.front((32.,1.682,54.324),(8.121,2.511,5.921),1.294,m.blue[2])
    star(b,(32.,.465,54.286),2.196,c.gold)
    m.escutcheon(32.,2.704,43.221,8.238)
    # Snow guards follow the lower change in pitch. A copper-topped flue
    # rests on the west fold and a ridge board caps the three roof sections.
    flue(b,s,m,14.632,46.889,48.781,h+1.948,m.grey)
    for side in (-1,1):
        x=32.+side*23.474
        for j in range(11):
            y=6.214+j*5.167
            b.bore((x,y,41.787),(x,y,45.571),.241,m.tin[2],7)
        b.bore((x,4.638,45.516),(x,59.362,45.516),.182,c.gold[4],7)


def cross_gable(m,center,*,span=13.76,rise=27.6,root=40.72):
    """Infill on the east slope above the lake road."""
    b,s,c=m.body,m.s,m.c
    h=m.eave
    z,low,peak=h+4.48,h+12.96,h+rise
    reach=62.794
    rim=span-1.002
    for side in (-1,1):
        y=center+side*span
        start,end=(62.983,root) if side>0 else (root,62.983)
        folded(b,s,m,((start,y,low),(end,y,low),(start,center,peak),(end,center,peak)),
               m.sage,5,seed=14)
        b.box(51.4,y-side*.998,(z+low)*.5,21.09,.838,low-z,c.walnut[2])
        b.bore((62.946,y,low-.39),(62.946,center,peak-.39),.594,m.sand[4],9)
    b.bore((root-.25,center,peak+.329),(63.274,center,peak+.329),.582,m.sage[4],8)
    s.bore((root,center,peak+1.086),(63.334,center,peak+1.086),.593,m.snow[5],9)
    rotate(b,pi/2,(reach,center,0))
    # Radial upper panes, rectangular lower ones and a sawn sill.
    for i in range(8):
        u=-rim+i*rim/4
        v=u+rim/4
        top=lambda t:peak-.994-abs(t)*(peak-low)/span
        b.relief([(u,z),(v,z),(v,top(v)),(u,top(u))],1.26,1.311,
                 m.hot if i in (0,3,4,7) else m.cold)
        b.box(u,-.17,(z+top(u))*.5,.428,.781,top(u)-z+.968,m.sand[3])
    b.box(rim,-.17,(z+top(rim))*.5,.421,.782,top(rim)-z+.96,m.sand[3])
    for level in (z,low):
        b.eased((0.,-.25,level),(rim*2+1.117,1.274,1.064),.232,c.walnut[4])
    for i in (-1,1):
        brace(b,(0.,-.436,low),(i*5.918,-.436,peak-7.777),.871,.622,c.walnut[4])
    rotate(b)


def ely(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.978,12.663,60.022,59.09)
    m.house(c.walnut,m.ledge,m.sand,mode="logs",seed=57,crown=m.sage,arched=False)
    porch(m,c.ash,m.sage,light=False,hood=False)
    m.planter(48.112,4.116,17.269,c.walnut)
    m.hood(47.228,8.771,24.437,22.637,6.523,3.064,m.sage,m.pale)
    h=hall(m,30.4,m.sage,c.walnut,m.sand,bays=13)
    cross_gable(m,37.2)
    # Timberwork over the paired entrance. Hand-cut tapered morning stars
    # sit on the ends of the truss and the log ridge.
    for d in (-1,1):
        u=32.+d*17.514
        b.front((u,1.443,43.691),(7.668,1.494,12.511),3.163,m.sand[3])
        for j in range(2):
            b.front((u,.764,41.214+j*4.959),(5.571,.542,4.582),1.152,
                    m.hot if d>0 else m.cold)
        b.box(u,.446,43.747,.671,.348,10.865,c.walnut[3])
        b.box(u,.402,43.655,6.443,.311,.612,c.walnut[3])
        brace(b,(32.+d*.142,1.179,h-2.832),(u,1.179,h-8.061),1.263,1.287,m.sand[4])
        brace(b,(u,1.179,h-8.061),(32.+d*11.037,1.179,h-16.411),1.119,1.152,c.ash[5])
        star(b,(u,.72,h-9.267),2.146,c.gold)
    for j in range(5):
        x=32.+(j-2)*3.118
        b.front((x,1.817,55.268),(2.692,1.348,4.286),.967,m.hot if j in (0,2,4) else m.pane[4])
    b.box(32.,1.278,51.967,18.492,1.612,1.317,c.ash[3])
    b.box(32.,1.217,58.449,17.397,1.322,.783,c.ash[3])
    m.escutcheon(32.,2.698,43.906,8.252)
    flue(b,s,m,13.514,44.362,h-14.33,h+.437,m.ledge)


def monitors(m,x,width,near,pitch,z,rise,*,count=2):
    """Pairs of northlight windows above the high service bay."""
    b,s,c=m.body,m.s,m.c
    l,r=x-width/2,x+width/2
    for i in range(count):
        y=near+i*pitch
        far=y+pitch
        b.box(x,y+pitch*.5,z-1.396,width,pitch,4.683,m.port[3])
        b.box(x,y+.831,z+.461*rise,width,1.663,rise+2.346,m.brick[2])
        for j in range(5):
            w=(width-1.)/5
            u=l+.5+w*(j+.5)
            b.front((u,y-.131,z+.486*rise),(w-.716,.346,rise-.861),.556,
                    m.hot if (i+j)%3 else m.cold)
            b.box(u,y-.279,z+.677*rise,w-.446,.466,.418,m.port[3])
        for d in (l,r):
            b.prism([Vector((d-.341,y,z-.398)),Vector((d-.341,far,z-.398)),
                     Vector((d-.341,far,z+.587)),Vector((d-.341,y,z+rise))],
                    X*.727,m.brick[4])
        folded(b,s,m,((r+.676,far,z+.71),(l-.676,far,z+.71),
                      (r+.676,y-.923,z+rise+.661),(l-.676,y-.923,z+rise+.661)),
               m.tin,6,seed=m.seed+i)
        b.eased((x,y-.913,z+rise+.137),(width+2.042,1.462,1.517),.374,m.red[4])


def rapids(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.grey,m.grey,seed=67,crown=m.pale)
    m.door(m.tin)
    m.bay(8.445,7.842,m.tin,h=13.72,n=2)
    m.bay(47.493,22.779,m.tin,h=14.01,bow=3.531,n=6)
    m.planter(8.199,4.274,7.813,m.port)
    m.planter(47.371,3.083,17.847,m.port)
    b.eased((32.,8.183,27.314),(56.182,10.842,7.077),.752,m.tin[2])
    for i in range(15):
        b.front((6.142+i*3.731,2.752,27.016),(3.377,.626,4.566),.914,
                m.hot if i%7 in (1,2,4,6) else m.cold)
    m.truss(3.616,60.384,24.783,m.port,m.grey,y=1.963,height=4.377,sections=15)
    for x in (13.347,34.653):
        b.box(x,6.558,12.459,2.161,3.418,24.811,m.tin[2])
        for z in (3.242,21.233):
            b.eased((x,6.138,z),(3.171,3.617,4.636),.257,m.grey[4])
            b.front((x,4.412,z),(2.535,.817,1.462),.317,c.gold[3])
    h=hall(m,30.4,m.red,m.brick,m.port,bays=10)
    monitors(m,32.,21.6,8.48,23.36,h+.693,9.273)
    for i in range(15):
        x=12.421+i*2.797
        # The lower edge follows the top of the enamel roundel. Keep the
        # sill and the glass outside the full radius, including the bevel.
        edge=max(0.,abs(x-32.)-1.632)
        floor=max(45.943,45.156+8.613*max(0.,1.-(edge/10.342)**2)**.5)
        top=50.562+min(i,14-i)*1.411
        b.front((x,1.492,(floor+top)*.5),(2.353,1.143,top-floor),
                .631,m.hot if i%4 else m.cold)
        b.eased((x,1.334,floor-.313),(2.72,1.227,.611),.218,m.pale[5])
    for x in (21.282,42.718):
        b.front((x,1.148,51.776),(.643,1.214,13.568),.297,m.red[3])
    b.box(32.,1.253,61.055,15.488,1.322,1.044,m.port[3])
    m.escutcheon(32.,2.747,43.717,8.584,pulse=True)
    for x in (16.871,47.129):
        b.front((x,1.279,40.641),(8.339,1.508,5.958),1.296,m.tin[3])
        for j in range(3):
            b.front((x+2.175*(j-1),.618,40.578),(1.677,.644,4.421),.361,m.hot)
    flue(b,s,m,52.352,39.427,43.761,63.488,m.brick)


def weather_lantern(m):
    b,s,c=m.body,m.s,m.c
    h=m.eave
    def point(i,z,r):
        a=(i+.5)*pi/4
        return Vector((52.8+r*sin(a),20.08-r*cos(a),h+z))
    def span(start,end,r1,r2,ink,piece=b):
        for i in range(8):
            piece.panel([point(i,start,r1),point(i+1,start,r1),point(i+1,end,r2),
                         point(i,end,r2)],ink)
    span(.32,24.16,10.961,8.64,m.tin[3])
    span(24.16,25.312,8.64,9.68,c.gold[3])
    span(25.312,25.92,9.68,9.68,m.red[4])
    for i in range(8):
        a,p=point(i,25.92,9.611),point(i+1,25.92,9.611)
        b.panel([a,p,p+Z*9.931,a+Z*9.931],m.hot if i%3 else m.cold)
        b.bore(point(i,25.461,9.662),point(i,35.964,9.662),.468,m.tin[3],8)
        b.bore(point(i,32.427,9.727),point(i+1,32.427,9.727),.286,m.tin[3],7)
        b.bore(point(i,35.853,9.671),point(i,36.966,10.781),.418,c.gold[4],7)
        b.bore(point(i,36.859,11.03),point(i,41.76,2.346),.426,m.tin[3],7)
        b.bore(point(i,4.211,10.684),point(i,24.376,8.78),.34,m.tin[4],7)
    span(35.84,36.96,9.68,11.04,m.port[3])
    span(36.96,41.76,11.04,2.32,m.red[4])
    span(37.476,42.327,11.053,2.157,m.snow[5],s)
    span(36.962,37.476,11.043,11.053,m.snow[4],s)
    b.lathe((52.8,20.08,h+40.883),[(0.,2.514,m.tin[2]),(1.819,2.362,m.tin[3]),
            (2.437,1.789,c.gold[4]),(4.691,.716,c.gold[3]),(7.138,.141,c.gold[4])],8)
    b.knob((52.8,20.08,h+46.786),.816,c.gold)


def falls(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.grey,m.ledge,m.pale,seed=55,crown=m.tin,arched=False)
    m.door(m.tin,light=True,lanterns=False)
    m.bay(8.818,7.779,m.tin,n=2,z=7.777,h=14.497)
    m.bay(47.422,22.611,m.tin,n=5,bow=.687,z=7.777,h=14.497)
    m.bench(44.542,14.271,3.576,c.ash)
    m.planter(8.64,4.192,7.311,m.port)
    for x in (3.862,12.774,35.226,60.138):
        b.eased((x,7.277,14.938),(2.479,7.738,29.807),.387,m.tin[3])
        for z in (3.472,22.346):
            b.eased((x,6.621,z),(3.25,7.879,4.871),.352,m.zinc[3])
            b.front((x,2.602,z),(1.712,.434,3.661),.424,m.red[4])
    # Ribbed shelter extending across the entire south platform.
    b.eased((32.,6.729,24.417),(60.826,11.627,1.476),.639,m.port[3])
    b.eased((32.,6.81,25.366),(61.747,12.481,.887),.816,m.red[4])
    s.eased((32.,6.884,26.163),(61.614,12.474,1.143),.882,m.snow[5])
    for x in (13.741,34.259):
        m.hanging(x,3.176,23.974,4.631)
    b.box(32.,8.226,28.717,56.147,8.821,5.826,m.grey[2])
    for j in range(15):
        x=6.333+j*3.664
        b.front((x,3.617,28.373),(3.271,.581,4.963),1.315,m.pale[4])
        b.front((x,3.328,28.413),(2.712,.455,4.392),1.291,
                m.hot if j%7 in (0,2,3,4) else m.cold)
    hall(m,25.2,m.tin,m.blue,m.zinc,bays=10)
    weather_lantern(m)
    m.escutcheon(24.,2.681,43.364,8.099,pulse=True)
    for x in (37.331,43.598):
        b.front((x,1.538,43.919),(5.616,1.367,10.944),2.148,m.tin[2])
        b.front((x,.872,43.885),(4.284,.576,9.883),1.672,m.hot)
        b.box(x,.483,44.713,4.32,.373,.431,m.tin[4])
    for j in range(5):
        x=26.227+2.94*j
        b.front((x,1.534,54.461),(2.214,1.36,4.474),.774,
                m.hot if j in (0,2,4) else m.pane[4])
    flue(b,s,m,16.421,46.17,48.932,60.443,m.brick)
