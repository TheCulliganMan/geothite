"""The East Side, mill district and Duluth field office."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip, seal
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_storefronts import signal
from northstar_navigation import panes, rotate
from northstar_clinic_city import sunburst
from northstar_clinic_north import monitors
from northstar_districts import clapboards, shopdoor
from northstar_pitched import hip, pitch, ridge
from northstar_winona import dormer, flue


def gable(m,x,base,peak,w,depth,roof,trim,panels):
    b,s=m.body,m.s
    r=w/2
    y=1.581
    front=y+2.122
    b.relief([(x-r,base-6.021),(x+r,base-6.021),(x+r,base-1.126),
              (x,peak-.382),(x-r,base-1.126)],depth,depth-front,panels[2])
    n=2*int(w/5.468)+1
    for i in range(n):
        u=x-r+(i+.5)*w/n
        z=peak-(peak-base)*abs(u-x)/r-1.631
        b.box(u,front,.5*(base-5.826+z),w/n-.196,.856,z-base+5.826,panels[3+i%2])
    for side in (-1,1):
        px=x+side*(r+1.067)
        near,far=(y,depth) if side==1 else (depth,y)
        pitch(b,s,m,(px,near,base),(px,far,base),(x,near,peak),(x,far,peak),
              roof,trim,seed=5*side+21,w=4.671,h=2.711)
        brace(b,(px,y+.139,base-.726),(x,y+.139,peak-.737),1.663,1.33,trim[5])
        brace(b,(px-side*1.195,y+.079,base-2.121),(x,y+.079,peak-3.057),.833,1.119,trim[3])
    ridge(b,s,m,(x,y-.238,peak),(x,depth,peak),roof)


def turret(m):
    b,s,c=m.body,m.s,m.c
    x,y=49.531,14.746
    base=43.338
    hood=base+4.081
    sides=10
    def p(i,r,z):
        a=(i+.5)*tau/sides
        return Vector((x+r*sin(a),y-r*cos(a),z))
    def ring(low,high,a,d,ink,cap=None):
        piece=cap if cap else b
        for i in range(sides):
            piece.panel([p(i,a,low),p(i+1,a,low),p(i+1,d,high),p(i,d,high)],ink)
    # Two stitched courses of scalloped clapboard above a granite footing.
    ring(.088,4.389,11.671,11.671,m.grey[3])
    ring(4.389,4.727,11.683,10.735,m.pale[5])
    ring(4.726,base,10.672,10.672,m.port[3])
    for j in range(4):
        for z in (4.72,22.952,39.562):
            ring(z+j*.981,z+.946+j*.981,11.091,10.716,m.red[3+j%2])
    for i in range(sides):
        angle=i*tau/sides
        v=Vector((sin(angle),-cos(angle),0.))
        rotate(b,angle,Vector((x,y,0.))+v*10.176)
        for j,(z,h) in enumerate(((9.712,11.633),(27.676,9.842))):
            b.front((0.,-.238,z+h*.5),(5.721,1.048,h+1.161),1.671,c.walnut[2])
            b.front((0.,-.834,z+h*.5),(4.817,.483,h+.335),1.521,m.milk[4])
            b.front((0.,-1.064,z+h*.5),(3.896,.217,h-.817),1.117,
                    m.hot if (i+j)%4 in (0,3) else m.cold)
            b.box(0.,-1.243,z+h*.635,4.098,.353,.376,m.pale[4])
            b.eased((0.,-.733,z-.281),(6.187,2.354,.861),.193,m.pale[5])
        star(b,(0.,-1.147,24.589),1.445,c.gold)
        rotate(b)
        b.bore(p(i,10.941,5.036),p(i,10.941,base+.268),.453,m.pale[5],8)
        b.bore(p(i,12.479,hood),p(i,1.498,hood+16.721),.391,m.tin[2],8)
        s.bore(p(i,11.416,hood+2.359),p(i,2.315,hood+16.486),.332,m.snow[5],8)
    for z,h,a,d,ink in ((base,1.35,10.794,12.373,c.gold[3]),
                         (base+1.35,.845,12.373,12.582,m.pale[5]),
                         (base+2.195,1.886,12.582,12.471,c.walnut[3])):
        ring(z,z+h,a,d,ink)
    for j in range(7):
        ring(hood+j*2.416,hood+(j+1)*2.416,12.884-j*1.538,10.833-j*1.538,m.tin[3+j%2])
    ring(hood+.852,hood+17.501,12.673,1.835,m.snow[5],s)
    b.lathe((x,y,hood+15.661),[(0.,2.694,m.tin[3]),(1.878,2.061,m.tin[4]),
                (2.644,.861,c.gold[4]),(3.527,1.134,c.gold[5]),(4.846,.697,c.gold[4]),
                (8.253,.062,c.gold[5])],12)


def notched_hip(m):
    # Clipped front and east folds, returning behind the turret windows.
    b,s=m.body,m.s
    h=m.eave
    edge=39.463
    for i,(y,z,w,ink) in enumerate(((6.771,h-3.741,1.233,m.port[2]),
        (4.136,h-2.536,1.161,m.port[4]),(2.552,h-1.42,1.331,m.pale[5]))):
        outline(b,s,(2.41,14.,61.59,60.796+.637*i),z,w,ink,over=.344+i*.426)
        outline(b,s,(2.41,y,edge-.081,13.694),z+.027,w,ink,over=.344+i*.426)
    b.eased((21.067,8.692,h-3.788),(36.167,10.612,2.346),.295,m.brick[3])
    for j in range(7):
        b.box(4.164+j*5.061,4.91,h-2.942,1.118,3.856,1.173,m.pale[5])
    x,u,y,v=1.239,62.761,1.691,62.309
    a,r,c,d=[Vector((l,f,h)) for l,f in ((x,y),(u,y),(u,v),(x,v))]
    i,j=[Vector((l,32.,h+20.813)) for l in (x+7.351,u-7.351)]
    q=Vector((edge,y,h))
    t=Vector((edge,32.,i.z))
    p=q.lerp(t,.4133)
    stop=r.lerp(j,.4133)
    for key,face in enumerate(((a,q,i,t),(p,stop,t,j),(stop,c,j,j),(c,d,j,i),(d,a,i,i))):
        pitch(b,s,m,*face,m.tin,m.pale,seed=41+key*73)
    for p1,p2 in ((a,i),(stop,j),(c,j),(d,i),(i,j)):
        ridge(b,s,m,p1,p2,m.tin,.652)
    b.relief([(58.073,h-1.246),(61.713,h-1.246),(61.713,stop.z-1.031),
              (58.073,stop.z-1.031)],15.284,1.143,m.port[3])


def east(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.grey,m.pale,seed=32,cornice=False)
    m.door(m.port,light=True)
    m.bay(8.122,7.232,c.walnut,n=2,y=8.391,bow=1.387)
    m.planter(8.273,3.781,6.913,m.pale)
    m.arcade((3.132,13.235,34.765),m.brick,m.pale,base=21.418,rise=7.914)
    sunburst(b,m,24.,7.801,23.371,8.719,6.238,c.gold)
    for x in (13.235,34.765):
        b.bore((x,3.413,28.367),(x,4.929,33.648),.362,c.gold[3],7)
        b.knob((x,3.386,29.516),.612,c.gold)
    notched_hip(m)
    gable(m,23.154,38.224,58.331,30.037,35.242,m.tin,m.pale,m.port)
    m.escutcheon(23.157,2.636,42.896,6.671)
    turret(m)
    flue(b,s,m,13.226,43.361,39.876,57.336,m.brick)


def sawteeth(m,*,sheet=None,brick=None):
    sheet=sheet or m.red
    brick=brick or m.port
    b,s,c=m.body,m.s,m.c
    y,v=3.682,60.318
    h=m.eave-.819
    peak=h+25.382
    for j in range(3):
        x=1.881+j*20.079
        u=x+20.08
        for front in (y,v):
            b.relief([(x,h),(u,h),(u,h+9.76),(x,peak)],
                     front+1.446,2.892,sheet[3+j%2])
            b.relief([(x+1.244,h+1.173),(u-1.504,h+1.173),(u-1.504,h+8.327),
                      (x+1.244,peak-2.393)],front+1.561,3.123,brick[3])
            for i in range(5):
                left=x+1.851+i*3.301
                right=left+2.812
                high=peak-3.272-i*2.553
                b.relief([(left,h+1.892),(right,h+1.892),(right,high-2.193),(left,high)],
                         front+1.776,3.551,m.hot if (j+2*i)%5 in (1,2) else m.cold)
                b.box(left+1.413,front-1.819,h+6.233,2.916,.353,.423,m.tin[3])
        # Tall side windows under each south-facing fold.
        b.box(x+.674,32.,h+11.776,1.353,v-y,24.61,brick[2])
        for k in range(10):
            t=y+3.328+k*5.547
            b.box(x-.017,t,h+16.673,.347,4.938,11.113,
                  m.hot if (k+j)%4 else m.cold)
            b.box(x-.252,t,h+18.794,.37,5.413,.344,m.tin[3])
        b.box(u-.521,32.,h+4.731,1.046,v-y,9.746,sheet[3])
        folded(b,s,m,((u+.246,1.51,h+10.274),(u+.246,62.49,h+10.274),
                      (x-.731,1.51,peak),(x-.731,62.49,peak)),sheet,11,seed=71+j)
        for f in (1.546,62.454):
            brace(b,(x-.698,f,peak-.531),(u+.214,f,h+9.943),1.517,1.279,m.tin[2])
            brace(b,(x-.698,f,peak+.329),(u+.214,f,h+10.803),.357,1.416,c.gold[3])
        b.bore((x-.526,1.346,peak+.134),(x-.526,62.667,peak+.134),.568,sheet[4],8)
    b.box(32.,32.,h+.527,59.992,57.911,1.173,brick[2])


def berry_bins(m):
    """The outdoor berry counter under the clinic's west window."""
    b,s,c=m.body,m.s,m.c
    for x in (6.572,26.119):
        b.eased((x,4.535,8.717),(1.082,1.12,17.428),.152,c.oak[2])
        b.eased((x,4.535,1.044),(1.724,1.68,2.077),.273,m.grey[3])
    for j in range(7):
        x=7.317+3.013*j
        paint=c.juniper[4] if j%2==0 else c.ivory[5]
        b.prism([(x-1.51,.596,16.733),(x+1.51,.596,16.733),
                 (x+1.51,7.698,20.622),(x-1.51,7.698,20.622)],(0,0,.48),paint)
        b.front((x,.846,16.178),(3.031,.746,2.165),.783,paint,3)
    s.prism([(5.73,.526,17.129),(26.95,.526,17.129),
             (26.95,7.749,21.018),(5.73,7.749,21.018)],(0,0,1.19),m.snow[5])
    b.eased((16.372,4.043,2.214),(17.936,5.86,4.163),.283,c.oak[2])
    for j in range(6):
        b.box(8.924+2.984*j,1.031,2.233,2.817,.451,3.841,c.oak[3+j%2])
    for row in range(2):
        y,z=2.407+row*3.145,4.646+row*2.078
        b.eased((16.372,y,z-.395),(18.357,3.256,1.21),.226,c.oak[4])
        b.box(16.372,y-1.486,z+.24,18.197,.485,1.132,c.oak[3])
        for col,palette in enumerate((c.red,c.sky,c.sun)):
            x=10.439+5.942*col
            b.box(x+2.904,y,z+.25,.472,3.19,1.65,c.oak[5])
            for i in range(5):
                u=x+(i%3-1)*1.825+(i//3)*.875
                v=y-.25+.99*(i//3)
                h=z+.49+.872*(i//3)
                b.lathe((u,v,h),[(-.686,.41,palette[2]),(-.189,.913,palette[3]),
                                (.378,.861,palette[4]),(.81,.436,palette[5]),
                                (.76,.19,c.leaf[3])],7)
                b.bore((u,v,h+.689),(u+.344,v+.133,h+1.212),.27,c.leaf[4],5,.059)


def mill(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.grey,m.grey,seed=137,crown=m.tin,arched=False)
    shopdoor(b,m,40.,8.682,m.tin,m.pale,z=1.933,double=True,glass=m.hot)
    b.box(40.,10.913,14.133,21.129,4.371,26.113,m.brick[2])
    m.bay(16.251,23.818,m.tin,n=6,z=6.339,h=15.973)
    m.bay(55.633,7.618,m.tin,n=2,z=6.339,h=15.973,lit=False)
    for x in (3.737,29.211,50.789,60.263):
        b.eased((x,7.553,15.882),(3.015,8.618,31.685),.271,m.brick[3])
        for j in range(6):
            b.eased((x,3.461,3.084+4.311*j),(3.425,2.682,4.077),.263,m.grey[4+j%2])
        b.eased((x,3.232,27.864),(4.064,3.879,2.921),.421,m.tin[3])
        b.bore((x,1.296,28.132),(x,.856,28.132),.528,c.gold[4],8)
    b.eased((32.,8.246,26.843),(57.443,10.117,7.632),.892,m.tin[2])
    for j in range(17):
        x=5.646+j*3.303
        b.front((x,3.139,27.281),(2.774,.466,4.712),.614,
                m.hot if j%4 in (1,2) else m.pane[4])
    for x in (29.217,50.783):
        m.hanging(x+(-1 if x>40. else 1)*2.618,3.115,24.229,4.137)
    b.eased((40.,6.358,24.243),(23.971,11.275,1.126),.382,m.tin[3])
    b.eased((40.,6.363,25.164),(24.611,11.692,1.187),.571,m.red[4])
    s.eased((40.,6.377,26.018),(24.77,11.732,1.374),.631,m.snow[5])
    m.planter(55.521,4.481,6.784,m.pale)
    berry_bins(m)
    sawteeth(m)
    m.escutcheon(32.,2.754,39.362,8.457,pulse=True)
    for side in (-1,1):
        x=32.+side*21.146
        b.front((x,1.848,36.751),(13.547,1.206,4.534),.431,m.port[2])
        for i in range(5):
            b.front((x+(i-2)*2.437,1.114,36.851),(1.624,.546,2.671),.614,m.sea)




def breakwater(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.214,12.663,92.786,59.366)
    m.house(m.lime,m.grey,m.blue,mode="wood",seed=105,crown=m.blue)
    shopdoor(b,m,40.,8.682,m.port,m.milk,z=1.804,double=True,glass=m.hot)
    b.box(40.,10.926,15.313,20.724,4.231,28.777,m.blue[2])
    m.bay(16.763,22.713,m.blue,n=5,z=6.892,h=14.235,bow=1.611)
    m.bay(61.882,18.992,m.blue,n=4,z=6.892,h=14.235,bow=1.463)
    m.bay(82.167,18.121,m.blue,n=4,z=6.892,h=14.235,bow=1.118,lit=False)
    m.planter(13.362,3.936,13.716,m.blue)
    m.planter(83.833,3.775,10.551,m.blue)
    m.bench(61.852,15.938,3.973,c.ash)
    m.arcade((3.433,29.321,50.679,72.138,92.567),
             m.milk,m.blue,depth=4.251,base=21.253,rise=7.518)
    # One broad porch across all three native panels. Recessed transoms
    # carry the same blue and amber panes as the harbor's signal houses.
    sunburst(b,m,40.,7.893,23.526,7.672,5.511,c.gold)
    for x in (9.626,22.871,56.133,66.913,77.331,87.593):
        b.front((x,9.067,26.832),(10.724,6.262,8.181),1.114,m.blue[2])
        b.front((x,5.824,24.631),(6.829,.673,3.971),1.872,
                m.hot if x in (9.626,56.133,87.593) else m.cold)
    for x in (32.166,47.834):
        lamp(b,m,x,6.449,15.169,m.tin)
    for x in (23.716,78.812):
        m.hanging(x,3.52,23.318,4.813)
    hip(b,s,m,(1.428,1.652,94.572,62.348),m.eave,22.464,7.287,m.blue,m.milk,
        seed=55,run=27.718)
    gable(m,45.664,37.412,59.318,34.87,33.918,m.blue,m.milk,m.port)
    m.escutcheon(45.664,2.783,43.831,7.731,pulse=True)
    for x in (13.978,80.583):
        dormer(b,s,m,x,36.819,9.971,m.blue,m.pale,width=13.617)
    m.plate(86.526,15.768,2.127,post=False)
    for z in (13.242,18.333):
        b.bore((86.526,2.481,z),(86.526,9.113,z),.355,c.gold[3],8)
    flue(b,s,m,68.629,45.692,41.374,58.148,m.brick)
    signal(m,25.836,19.336)
