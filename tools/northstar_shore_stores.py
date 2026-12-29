"""Marine dispensary for the pier and a windswept refreshment room on the point."""
from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_arcades import fan, gallery, lantern, lantern_stoop
from northstar_clinic_styles import porthole, ring
from northstar_copper import folded, metal_hip, rolled
from northstar_districts import lamp, nameboard, outline, seamed_roof, shingled_pitch, shopdoor
from northstar_farmstead import brace, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_winona import flue


def hatch(m,x,z,span,height):
    # The loading bay's gridded lights and rollers sit behind the box sling.
    b=m.body
    b.front((x,13.88,z+height*.5),(span+2.047,4.326,height+1.447),.613,m.tin[2])
    for i in range(9):
        h=height/9.
        u=z+h*(i+.5)
        b.eased((x,11.633,u),(span+.163,1.034,h-.125),.18,m.zinc[2+i%2],n=2)
        if i in (6,7):
            for j in range(4):
                b.front((x+(j-1.5)*span*.229,11.091,u),(span*.215,.289,h-.372),
                        .271,m.hot if j!=2 else m.cold,2)
    for side in (-1,1):
        b.eased((x+side*span*.5,10.932,z+height*.5),(1.332,1.641,height+1.826),
                .319,m.tin[3])
    b.bore((x-span*.524,11.151,z+height+.61),(x+span*.524,11.151,z+height+.61),
           1.162,m.zinc[4],10)


def davit(m,x):
    b,c=m.body,m.c
    # Yellow-painted hoist with a separate pin, cheek plates and haulage fall.
    for j in (-1,1):
        u=x+j*1.597
        b.eased((u,16.476,41.629),(1.942,4.431,21.784),.279,m.tin[2])
        b.bore((u,16.471,40.952),(u,2.79,49.629),.786,m.wheat[4],8)
        b.bore((u,16.475,52.301),(u,2.787,49.652),.31,m.tin[2],7)
        b.eased((u,11.122,49.280),(1.098,19.416,2.014),.216,m.wheat[5])
        b.box(u,16.411,42.877,2.531,5.317,2.394,m.wheat[3])
    b.bore((x-2.925,2.819,49.037),(x+2.925,2.819,49.037),.673,m.zinc[3],10)
    for j in (-1,1):
        b.hoop((x+j*.641,2.819,49.037),1.643,.393,m.zinc[4],axis=X,n=16,sides=6)
    b.bore((x,4.408,49.255),(x,16.627,42.501),.213,m.tin[0],7)
    b.bore((x,1.219,49.062),(x,1.219,15.762),.212,m.tin[0],7)
    b.hoop((x,1.243,15.067),.946,.307,c.gold[4],axis=Y,n=13,sides=6)
    b.bore((x,1.26,17.962),(x,1.26,16.214),.489,m.wheat[4],8)
    for sign in (-1,1):
        a=x+sign*6.291
        b.bore((x,1.251,14.487),(a,4.067,10.619),.246,m.tin[3],8)
        b.bore((x,1.385,14.487),(a,9.079,10.612),.234,m.tin[3],8)
        b.eased((a,6.531,5.604),(.793,7.651,10.297),.277,m.tin[3])
    b.eased((x,6.43,5.432),(13.748,6.812,9.842),.467,c.oak[2])
    for j in range(5):
        b.box(x,3.027,1.634+1.921*j,13.491,.421,1.795,c.oak[4+j%2])
    for sign in (-1,1):
        for v in (1.512,9.476):
            b.knob((x+sign*6.292,2.451,v),.283,c.gold)
    b.front((x,2.644,5.617),(6.622,.538,6.617),.846,m.milk[6])
    for w,h in ((4.714,1.381),(1.381,4.714)):
        b.box(x,2.277,5.617,w,.294,h,m.sage[3])


def medicine(m,x,y,z):
    b,c=m.body,m.c
    # Frosted glass flask, scalloped brass stopper and luminous measure lines.
    b.lathe((x,y,z),[(0.,4.163,c.teal[1]),(.534,5.011,c.teal[2]),(1.276,5.412,c.teal[3]),
            (2.361,5.443,c.teal[5]),(10.481,5.471,c.teal[3]),(11.531,5.323,c.teal[4]),
            (13.541,3.381,c.teal[5]),(13.962,2.549,c.teal[5]),(16.354,2.516,c.teal[4]),
            (16.675,3.298,c.gold[2]),(18.76,3.341,c.gold[4]),(19.439,2.761,c.gold[5])],22)
    for j in range(16):
        a=tau*j/16.
        b.bore((x+3.329*cos(a),y+3.329*sin(a),z+16.878),
               (x+3.329*cos(a),y+3.329*sin(a),z+18.614),.18,c.gold[5],6)
    b.lathe((x,y,z),[(2.462,5.487,c.oak[4]),(2.84,5.612,c.gold[4]),
            (10.264,5.625,m.milk[6]),(10.651,5.449,c.gold[5])],24)
    for w,h in ((5.644,1.829),(1.823,5.614)):
        b.front((x,y-5.562,z+6.49),(w,.782,h),.297,m.sage[3],2)
    for j in range(4):
        b.bore((x-4.811,y-3.217,z+3.621+1.847*j),
               (x-3.819,y-4.317,z+3.621+1.847*j),.194,m.sage[3],7)


def station_roof(m):
    b,s,c=m.body,m.s,m.c
    base=m.eave+.21
    for i in range(3):
        a=10.335+17.384*i
        h=base+10.47
        folded(b,s,m,[(94.488,a+17.397,base),(1.512,a+17.397,base),
                       (94.488,a+3.983,h),(1.512,a+3.983,h)],m.tin,21,seed=i*7)
        # South-facing rake windows let light into each sawtooth.
        for j in range(16):
            u=1.691+5.789*j
            v=u+5.814
            b.prism([(u,a,base-.468),(v,a,base-.468),(v,a+4.124,h),(u,a+4.124,h)][::-1],
                    (0,.734,-.354),m.hot if (j+3*i)%7 in (0,5) else m.pane[3+j%2])
            b.bore((u,a,base-.261),(u,a+4.07,h),.532,m.zinc[3],7)
            b.box((u+v)*.5,a+2.53,base+6.319,v-u+.183,.731,.819,m.tin[4])
        for x in (2.568,93.431):
            end=[(x,a,base-.616),(x,a+17.397,base-.616),
                 (x,a+3.983,h-.819)]
            b.prism(end if x<10. else end[::-1],
                    (1.051 if x<10. else -1.051,0,0),m.tin[3])
            for v in (0.,17.397):
                b.bore((x,a+v,base-.337),(x,a+3.943,h),.716,m.tin[2],8)
        b.bore((1.461,a+4.074,h),(94.547,a+4.074,h),.774,m.tin[4],8)
        s.bore((1.431,a+4.094,h+.981),(94.543,a+4.094,h+.981),.645,m.snow[6],8)


def dockgoods(m):
    b,s,c=m.body,m.s,m.c
    m.enamel=m.tin
    m.house(m.brick,m.grey,m.tin,seed=74,arched=True,crown=m.tin)
    gallery(m,73.189,30.327,5.192,16.248,n=5,bow=.064)
    b.box(40.,14.611,14.613,25.619,4.783,28.684,m.tin[2])
    shopdoor(b,m,40.,12.285,m.red,m.zinc,z=1.764,double=True,glass=m.hot)
    hatch(m,14.545,1.12,16.163,21.521)
    # A cantilevered canopy and two wire stays clear the loading sling.
    b.eased((59.323,9.244,24.992),(67.922,13.346,1.633),.311,m.tin[1])
    b.eased((59.323,8.898,26.006),(68.664,13.815,.719),.377,m.wheat[4])
    s.eased((59.323,8.928,26.923),(68.468,13.497,1.138),.672,m.snow[5])
    b.box(48.,9.751,29.137,87.342,12.127,4.519,m.brick[3])
    for j in range(18):
        u=6.892+4.881*j
        b.front((u,3.69,29.194),(4.52,.785,3.611),.365,m.tin[2])
        b.front((u,3.317,29.198),(3.94,.347,3.071),.273,m.hot if j%4==2 else m.cold)
    for x in (3.248,25.815,54.185,92.741):
        b.eased((x,6.647,15.827),(2.844,4.898,31.557),.287,m.tin[3])
        b.eased((x,6.052,2.52),(3.972,6.227,5.028),.284,m.ledge[3])
        for i in range(6):
            b.knob((x,4.031,6.927+3.213*i),.289,m.zinc)
        b.box(x,5.612,23.914,3.574,6.952,1.788,m.tin[2])
        if x>4.:
            b.bore((x,4.491,30.882),(x,3.381,26.372),.297,m.zinc[4],8)
    for x in (29.281,50.719):m.hanging(x,6.135,24.729,7.994)
    b.eased((48.,8.469,m.eave-.418),(92.593,10.482,1.157),.442,m.tin[4])
    s.eased((48.,7.914,m.eave+.773),(92.588,9.842,1.431),.726,m.snow[5])
    station_roof(m)
    davit(m,14.545)
    nameboard(b,m,"DOCK SUPPLY",42.,1.956,32.588,.873,m.tin[1],c.sun[6],c.gold[3])
    # Cast iron observation cage on the high apron.
    x,y,z=73.158,13.835,46.549
    b.eased((x,y,40.147),(16.273,14.281,11.547),.861,m.tin[2])
    for level in (45.799,66.954):
        b.eased((x,y,level),(17.141,15.427,1.087),.732,m.zinc[3])
        b.eased((x,y,level+.641),(17.629,15.573,.415),.691,c.gold[4])
    for sign in (-1,1):
        for back in (-1,1):
            u=x+sign*7.237
            v=y+back*6.349
            b.bore((u,v,z-.476),(u,v,66.804),.58,m.tin[2],9)
            for h in (z+.473,65.505):
                b.bore((u,v,h-.125),(u,v,h+.914),.804,c.gold[4],9)
    for i in range(4):
        b.eased((x,6.474,37.112+i*2.131),(12.843,1.052,1.433),.294,m.tin[4])
        for u in (-6.244,6.244):
            b.knob((x+u,5.921,37.111+i*2.131),.277,m.zinc)
    medicine(m,x,y,z)
    s.eased((x,y,68.361),(17.787,15.741,1.217),1.021,m.snow[5])
    for k in range(2):
        u=26.552+7.382*k
        b.lathe((u,37.918,38.026),[(0.,2.94,m.tin[1]),(8.174,2.664,m.tin[3]),
                (8.536,3.034,m.zinc[3]),(9.126,3.113,m.zinc[5]),(9.622,2.819,m.tin[2]),
                (12.437,2.72,m.tin[2]),(13.873,3.311,m.zinc[4]),(15.544,2.55,m.tin[3])],13)


def tailwind(m):
    # A fabric cone sewn over two rings. The fore ring rides on three
    # bridles, the back is open. The field uses the axial fraction for wind.
    b,c=m.body,m.c
    stem=Vector((62.253,27.973,62.838))
    b.lathe(stem,[(-24.233,2.241,m.red[2]),(-16.198,1.937,c.oak[4]),(-15.916,2.111,c.gold[4]),
                  (-14.167,1.745,m.milk[5]),(-13.642,.861,m.tin[2]),(1.462,.532,m.tin[4]),
                  (1.724,.758,c.gold[4]),(2.511,.263,c.gold[5])],12)
    for sign in (-1,1):
        b.bore(stem-Z*11.62,stem-Z*18.98+X*6.29*sign,.193,m.tin[3],7)
    ring=stem+X*5.392
    b.hoop(ring,4.831,.186,c.gold[4],axis=X,n=18,sides=6)
    for k in range(3):
        a=tau*k/3.
        b.bore(stem,ring+Vector((0,cos(a),sin(a)))*4.831,.147,m.tin[2],7)
    sock=Joinery("Tailwind",c)
    def surface(u,a,seam=0.):
        t=Vector((22.175*u,.921*sin(7.213*u),-4.024*u**1.63+.619*sin(9.43*u)))
        radius=(4.837-2.497*u)*(1.+.045*sin(u*25.113))-seam
        return ring+t+Vector((0.,cos(a),sin(a)))*radius
    for i in range(20):
        cloth=m.red[4] if (i//4)%2==0 else m.milk[5]
        if i in (0,19):cloth=m.port[2]
        for j in range(14):
            corners=((i,j),(i,j+1),(i+1,j+1),(i+1,j))
            outer=[surface(u/20.,v*tau/14.) for u,v in corners]
            inner=[surface(u/20.,v*tau/14.,.143) for u,v in corners]
            sock.panel(outer,cloth)
            sock.panel(inner[::-1],m.port[1] if (i//4)%2==0 else m.milk[2])
            if i==0:sock.panel([inner[0],inner[1],outer[1],outer[0]],m.red[4])
            if i==19:sock.panel([outer[3],outer[2],inner[2],inner[3]],m.red[4])
    sock.finish()


def sundae(m):
    # An orange cooler, curled paper straw and a slice with a cut-out center.
    b,c=m.body,m.c
    point=Vector((27.428,14.387,39.171))
    b.lathe(point,[(0.,5.685,c.teal[2]),(.616,6.25,c.teal[4]),(1.623,6.191,m.milk[5]),
        (2.121,5.642,c.sky[6]),(4.135,5.911,c.sun[2]),(13.421,7.236,c.sun[3]),
        (15.716,7.871,c.sun[4]),(16.286,8.261,c.sun[5]),(16.856,8.424,c.teal[5]),
        (17.619,8.329,m.milk[6]),(17.681,7.51,c.teal[4]),(17.278,7.264,c.sun[5])],26)
    for z,r in ((3.72,5.971),(14.884,7.724)):
        b.hoop(point+Z*z,r,.374,m.milk[6],n=24,sides=6)
    b.lathe(point+Vector((0.,-6.982,9.545)),[(-.618,4.921,m.port[2]),(.372,4.942,m.port[3]),
            (.583,4.524,m.milk[6])],22,axis=-Y)
    star(b,point+Vector((0.,-7.649,9.545)),3.981,m.red)
    straw=point+Vector((2.72,1.852,16.387))
    bend=straw+Vector((1.347,0.,6.29))
    end=bend+Vector((6.612,0.,3.77))
    for p,q in ((straw,bend),(bend,end)):
        for i in range(5):
            b.bore(p.lerp(q,(i-.047)*.2),p.lerp(q,(i+1.046)*.2),.834,
                   c.teal[3] if i%2 else m.milk[5],10)
    b.hoop(bend,.774,.241,c.teal[3],axis=(end-straw).normalized(),n=12,sides=6)
    v=point+Vector((-6.892,-1.937,17.991))
    for i,ink in enumerate((m.sage[3],c.leaf[4],m.milk[6])):
        b.bore(v+Y*.798,v-Y*(.714+.198*i),5.081-i*.391,ink,24)
    for i in range(8):
        section=[v-Y*1.224+Vector((cos(a),0,sin(a)))*4.017
                 for a in [(i+.083+.208*k)*tau/8. for k in range(5)]]
        b.prism(section+[v-Y*1.224+(section[2]-v+Y*1.224)*.158],-Y*.181,c.sun[4+i%2])


def tap(m,x):
    b,c=m.body,m.c
    m.bay(x,16.932,m.sage,z=6.528,h=15.551,n=3,bow=.65,y=13.886)
    b.eased((x,9.489,3.231),(18.573,11.368,6.471),.661,m.red[3])
    for j in range(8):
        b.front((x+(j-3.5)*2.193,3.794,3.852),(1.921,.663,4.671),.253,
                m.milk[5] if j%2 else m.red[5])
    b.eased((x,9.387,6.651),(19.218,12.39,.934),.463,c.oak[5])
    for j,paint in enumerate((c.sun,c.red,c.teal)):
        p=Vector((x+(j-1)*5.326,8.966,7.113))
        b.lathe(p,[(0.,2.161,m.tin[2]),(.558,2.414,m.tin[3]),(1.142,1.558,c.gold[3]),
                   (2.331,1.429,c.gold[5]),(3.979,2.321,paint[2]),(7.956,2.223,paint[4]),
                   (8.652,2.161,paint[5]),(9.113,2.467,m.zinc[4]),(9.836,2.118,m.zinc[5]),
                   (10.271,.954,m.zinc[3]),(10.795,.473,c.gold[4])],15)
        b.bend([p-Y*1.136+Z*4.126,p-Y*2.87+Z*4.126,p-Y*2.87+Z*3.162],.3,m.zinc[4],7)
        b.bore(p-Y*2.452+Z*4.321,p-Y*2.728+Z*5.369,.214,m.tin[2],7)


def pointshop(m):
    b,s,c=m.body,m.s,m.c
    m.enamel=m.sage
    m.eave=32.786
    m.house(m.milk,m.lime,c.ash,mode="wood",seed=606,crown=m.red,arched=False)
    gallery(m,73.189,30.327,5.192,16.921,n=5,bow=1.607)
    shopdoor(b,m,40.,12.627,m.sage,c.ash,z=1.711,double=True,glass=m.hot)
    b.box(40.,14.612,14.607,23.552,4.378,27.369,m.milk[4])
    tap(m,13.914)
    b.box(48.,8.716,27.761,88.307,14.318,6.341,m.milk[5])
    for i in range(22):
        u=5.771+4.005*i
        b.box(u,1.558,28.196,3.271,.442,3.428,m.sage[3 if i%3==0 else 4])
        b.box(u,1.31,28.196,2.667,.284,2.779,m.hot if i%5==1 else m.cold)
    for i,u in enumerate((3.131,25.896,54.104,92.357)):
        b.lathe((u,6.118,.017),[(0.,2.157,m.sage[2]),(3.666,2.168,m.sage[3]),
            (4.778,1.648,m.sage[5]),(5.231,1.385,m.milk[4]),(20.886,1.026,m.milk[6]),
            (21.955,1.183,m.sage[3]),(22.562,1.711,m.sage[4]),(24.643,1.857,m.sage[4])],10)
        for sign in (-1,1):
            if 0<i<3 or (i==0 and sign==1) or (i==3 and sign==-1):
                brace(b,(u,6.114,17.742),(u+sign*6.488,6.114,24.92),1.213,1.617,m.milk[4])
    m.hood(48.,14.384,26.958,91.386,12.364,3.383,m.red,m.milk,17)
    for u in (29.687,50.313):m.hanging(u,6.428,25.31,9.655)
    # Long wind-cut hipped roof with a copper seam along every other stripe.
    metal_hip(b,s,m,(1.487,2.412,94.513,62.338),33.021,13.796,25.186,14.166,
              m.red,bays=14,seed=61)
    for i in range(2):
        b.eased((27.428,14.618,36.179+i*2.328),(23.417-i*.746,20.146,2.822),
                2.784,m.sage[2+i*2])
    sundae(m)
    tailwind(m)
    nameboard(b,m,"DRINKS",58.198,2.261,36.807,1.167,m.sage[1])
    for x in (42.263,72.919):
        b.bore((x,2.992,34.159),(x,11.441,34.812),.689,m.tin[2],9)
    for x in (7.763,89.142):
        b.box(x,5.454,32.27,2.234,5.286,8.942,c.walnut[4])
        star(b,(x,2.164,34.684),3.709,c.gold)
