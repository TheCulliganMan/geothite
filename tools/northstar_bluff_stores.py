"""A pine lodge under the bluff and a copper-roofed Waterfall outfitter."""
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


def balsam(b,m,x,y,z,h):
    r=h*.263
    b.box(x,y,z+h*.251,r*.356,.749,h*.502,m.c.oak[4])
    for i in range(3):
        w=r*(1.-.185*i)
        v=z+h*(.167+.205*i)
        for s in (-1,1):
            b.relief([(x,v),(x+s*w,v-.074*h),(x,v+.421*h)],
                     y-.181-.221*i,.421,m.sage[4+(s==-1)])
        b.bore((x-w,y-.636-.221*i,v-.074*h),(x,y-.637-.221*i,v+.413*h),
               .133,m.c.gold[5],6)


def boot_room(m):
    # The sloping handgrips and leather wrist straps are on the street side.
    b,c=m.body,m.c
    x=13.418
    for j in range(4):
        a=x+(j-1.5)*3.344
        b.eased((a,8.649,12.43),(3.214,2.747,24.352),.18,c.oak[2+j%2],n=1)
        b.box(a,7.219,15.325,.278,.199,16.566,c.oak[4])
    for v in (3.851,19.284):
        b.eased((x,6.718,v),(15.768,3.663,1.816),.264,c.walnut[2])
        for side in (-1,1):
            b.knob((x+side*6.843,4.824,v),.42,c.gold)
    for j,paint in enumerate((m.sage,m.port,m.wheat,m.enamel)):
        u=x+(j-1.5)*3.1
        a=Vector((u-.627,3.815,.826))
        end=Vector((u+.941,3.635,20.463+.781*cos(4.81*j)))
        axis=(end-a).normalized()
        b.bore(a,end,.434,c.ash[5],8)
        b.lathe(a,[(0.,.25,m.tin[2]),(1.237,.631,m.tin[4]),(1.631,.57,c.gold[3]),
            (2.557,.467,c.gold[4])],8,axis=axis)
        b.lathe(end,[(-6.41,.483,paint[3]),(-5.774,.578,paint[4]),(-5.449,.68,c.gold[3]),
            (-5.127,.743,c.walnut[2]),(-4.411,.637,c.walnut[3]),(-1.121,.772,c.walnut[2]),
            (-.913,.816,c.gold[4]),(-.14,.868,paint[4]),(.31,.654,paint[5])],10,axis=axis)
        b.bend([end-Y*.531,end-Y*1.358-X*.731-Z*.995,end-Y*1.119-X*.623-Z*3.472,
                end-Y*.934-Z*3.82,end-Y*.753+X*.451-Z*1.542,end-Y*.356],.19,paint[4],7)
    b.eased((x,4.381,.639),(15.266,5.472,1.226),.496,c.walnut[3])
    for i in (-1,1):
        b.bore((x+6.73*i,4.31,2.243),(x+6.73*i,4.31,.851),.453,c.gold[3],8)
    b.bore((x-6.795,3.132,3.819),(x+6.795,3.132,3.819),.386,m.tin[3],8)


def hillgear(m):
    b,s,c=m.body,m.s,m.c
    m.rect=(3.872,15.646,92.128,59.792)
    m.eave=33.41
    m.enamel=c.juniper
    m.house(c.oak,m.ledge,c.walnut,mode="logs",seed=741,arched=False,cornice=False)
    boot_room(m)
    gallery(m,73.189,30.327,5.192,16.341,n=5,bow=1.074)
    shopdoor(b,m,40.,12.826,m.red,c.walnut,z=1.838,double=True,glass=m.hot)
    b.box(40.,14.438,13.615,22.429,4.642,26.821,c.walnut[2])
    # Square stone anchor piers, split cedar columns and pegged knees.
    for j,x in enumerate((3.725,24.843,55.157,92.077)):
        b.eased((x,5.43,3.397),(5.278,6.513,6.781),.786,m.ledge[3])
        for i in range(3):
            b.eased((x,5.388,1.182+2.116*i),(5.446,6.678,2.023),.477,m.ledge[4+(i+j)%2])
        b.eased((x,5.386,6.813),(5.98,7.063,1.403),.446,m.ledge[6])
        for a in (-1,1):
            b.eased((x+a*.986,5.391,18.148),(1.875,3.362,22.557),.253,c.walnut[3+j%2])
            b.box(x+a*.997,3.698,17.556,.567,.323,19.897,c.oak[3])
            if 0<j<3 or (j==0 and a>0) or (j==3 and a<0):
                brace(b,(x,5.742,21.874),(x+7.418*a,5.742,29.495),1.983,2.15,c.walnut[3])
        for v in (8.37,21.197,28.441):
            b.eased((x,5.394,v),(4.291,4.087,1.411),.414,m.tin[2])
            for t in (-1,1):
                b.knob((x+t*.973,3.349,v),.274,c.gold)
    for x in (28.667,51.333):
        m.hanging(x,8.572,27.241,9.318)
    b.eased((48.,9.267,30.788),(91.531,13.754,5.474),.295,c.walnut[2])
    for i in range(3):
        b.eased((48.,3.108,28.717+i*1.875),(92.448,2.49,1.749),.351,c.oak[3+i%2])
    for i in range(14):
        u=5.211+6.564*i
        b.eased((u,8.233,26.538),(1.773,12.987,2.955),.162,c.walnut[3])
        b.knob((u,1.688,26.809),.323,c.gold)
    # Side roof meets the main gable below the chimney flashing.
    folded(b,s,m,[(94.26,2.787,34.112),(94.26,62.128,34.112),
                   (55.544,2.787,45.013),(55.544,62.128,45.013)],m.sage,11)
    for y in (4.232,61.632):
        b.relief([(59.123,32.986),(92.241,32.986),(92.241,33.363),(59.123,43.211)],
                 y+.794,1.722,c.walnut[3])
        brace(b,(57.811,y,43.224),(94.728,y,32.881),2.186,1.889,c.oak[4])
    b.relief([(58.431,32.646),(92.248,32.646),(92.248,34.011),(58.431,43.381)],
             60.993,56.542,c.walnut[2])
    shingled_pitch(b,s,m,(1.731,1.923,78.269,62.162),33.814,27.583,c.walnut,m.sage,c.oak,
                   seed=499,thaw=.361)
    flue(b,s,m,66.912,46.813,39.742,57.218,m.grey)
    for i in (-1,1):
        a=40.+i*9.567
        b.front((a,4.564,40.597),(5.625,1.347,12.973),.497,c.walnut[2])
        b.front((a,3.794,40.686),(4.584,.651,11.819),.243,m.hot)
        for z in (38.137,43.381):
            b.box(a,3.429,z,4.963,.683,.73,c.walnut[4])
        for j in range(3):
            balsam(b,m,40.+i*(14.522+4.916*j),4.882,34.428,11.438-3.264*j)
    for u,v,r in ((40.,49.124,9.254),(17.135,29.455,2.128),(62.873,29.455,2.128)):
        if r>3.:
            for j,skin in enumerate((c.walnut[1],c.gold[4],c.juniper[1])):
                b.bore((u,5.474-j*1.051,v),(u,4.371-j*1.051,v),r-j*.492,skin,12)
            balsam(b,m,u,2.252,v-6.811,13.482)
        else:
            star(b,(u,1.725,v),r,c.gold)
    nameboard(b,m,"TRAIL GEAR",40.,2.188,31.529,.867,c.juniper[1])


def paddle(b,m,x,y,z,slope,paint,scale=1.):
    # Cut-out shoulders, beaded centerline, a palm grip and a leather ferrule.
    c=m.c
    turn=Matrix.Rotation(slope,3,"Y")
    def pos(u,v,h):
        return Vector((x,y,z))+turn@Vector((u,v,h))*scale
    def plank(points,v,d,ink):
        path=[pos(u,0.,h) for u,h in points]
        b.relief([(p.x,p.z) for p in path],y+v*scale,d*scale,ink)
    b.lathe(pos(0.,0.,0.),[(t*scale,r*scale,color) for t,r,color in (
        (-9.843,.616,c.ash[2]),(1.781,.491,c.oak[5]),(1.876,.777,c.walnut[1]),
        (3.627,.713,c.walnut[3]),(4.046,.737,c.gold[4]),(4.112,.453,c.ash[3]),
        (12.36,.461,c.oak[5]),(12.877,.656,c.oak[4]))],10,axis=turn@Z)
    b.eased(pos(0.,0.,12.996),Vector((3.227,1.197,1.223))*scale,.51*scale,c.walnut[3],turn=turn)
    for sign in (-1,1):
        def stripe(r,d):
            return [(u*sign*r,-7.832+(h+7.832)*d) for u,h in (
                    (-.079,-1.392),(1.932,-3.637),(2.369,-6.184),(2.075,-12.04),
                    (1.724,-13.217),(.873,-13.656),(-.079,-13.736))]
        plank(stripe(1.,1.),.353,.804,c.walnut[2])
        plank(stripe(.847,.929),-.443,.282,paint[4+(sign==1)])
        plank([(0.,-6.935),(1.879*sign,-8.512),(1.859*sign,-9.667),(0.,-8.124)],
              -.718,.143,c.gold[4])
    b.bore(pos(0.,-.567,-3.199),pos(0.,-.677,-12.912),.314*scale,c.ash[5],8)


def enamel_falls(m):
    # Five separate blue glass tubes step over the lip. Their painted
    # vertical runs pick up a downward sweep in the exterior renderer.
    b,c=m.body,m.c
    tube=Joinery("WaterfallGlass",c)
    x,y,z=40.,5.375,46.583
    b.lathe((x,y,z),[(-3.514,11.811,m.tin[2]),(-.357,11.98,m.tin[2]),(.063,11.991,c.gold[4]),
        (.817,11.232,c.gold[5]),(.831,10.986,m.tin[1]),(1.07,10.421,m.enamel[2])],36,axis=-Y)
    b.hoop((x,y-1.034,z),9.869,.287,c.teal[5],axis=Y,n=36,sides=6)
    for i in range(5):
        u=x+1.617*(i-2)
        v=y-1.351
        h=z+5.642-.21*(i-2)**2
        p=u+.429*sin(2.571*i)
        tube.bend([(u-1.546,v,h-.745),(u-1.049,v-.174,h),(u,v-.369,h+.132),
                   (u+.137,v-.711,h-.421),(u,v-.884,h-1.042),
                   (p,v-.917,z-3.84),(p+.734,v-1.082,z-4.773)],
                  .582 if i in (0,2) else .486,c.teal[4+i%3],8)
    for j in range(2):
        b.bend([(x+k*(.91-j*.247),y-2.563,z-4.782-2.126*j+.481*sin(k*1.428))
                for k in range(-7,8)],.562,m.milk[6],8)
    for sign in (-1,1):
        for u,v,r in ((5.436,.146,.49),(6.833,-1.221,.422),(5.931,-2.778,.563)):
            b.bore((x+sign*u,y-.94,z+v),(x+sign*u,y-1.727,z+v),r,c.teal[6],9)
    tube.finish()


def lakegear(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.milk,m.grey,m.enamel,mode="wood",seed=119,arched=False,crown=c.oak)
    gallery(m,73.189,30.327,5.192,17.189,n=4,bow=1.271)
    lantern_stoop(m,40.,15.315,m.enamel,c.sun)
    # Paddles hang on clips outside the left bay and cross behind the crest.
    m.bay(13.391,16.383,m.enamel,n=3,z=4.698,h=16.842,y=12.435,bow=2.111)
    b.eased((13.43,7.484,1.859),(18.717,8.529,3.581),.742,m.enamel[1])
    b.eased((13.43,7.189,3.675),(19.247,9.17,.484),.604,c.gold[4])
    for j,paint in enumerate((c.sun,m.red,c.teal)):
        u=7.767+5.746*j
        paddle(b,m,u,5.569,13.676,.068,paint,.707)
        b.bore((u+.399,7.185,19.361),(u+.399,5.011,19.361),.605,m.tin[2],8)
    for sign in (-1,1):
        u=40.+sign*12.828
        paddle(b,m,u,6.493,41.458,-sign*1.673,c.sun,.681)
        for j in range(2):
            a=40.+sign*(8.774+8.837*j)
            b.bore((a,13.773,41.054+.856*j),(a,6.191,41.054+.856*j),.645,c.oak[2],8)
    b.box(48.,11.217,27.556,89.524,10.799,9.375,m.enamel[2])
    for j,x in enumerate((7.642,17.291,62.33,73.153,83.976)):
        porthole(b,m,(x,5.538,28.677),2.759,m.zinc,j%3!=1)
    for x,w in ((13.391,20.86),(73.189,35.774)):
        m.hood(x,13.443,26.092,w,11.114,3.751,m.wheat,m.milk,round(w/3.064))
    for x in (2.961,92.941):
        b.eased((x,6.027,15.991),(2.58,2.867,31.913),.281,m.enamel[3])
        for z in (2.566,22.721,30.132):
            b.eased((x,6.114,z),(3.641,3.921,3.762),.278,c.oak[4])
        b.bore((x,6.024,23.29),(x,13.716,23.29),.551,m.tin[1],8)
    nameboard(b,m,"WATERFALL",40.,2.876,31.682,.958,m.enamel[1])
    h=m.eave
    metal_hip(b,s,m,(1.633,3.116,94.367,62.348),h,9.713,19.639,10.611,c.teal,bays=17,seed=51)
    rolled(m,40.,23.161,h,2.936,22.143,(3.233,61.444),m.enamel,n=16,bays=9,
           front=9.841,wood=c.ash)
    for i in range(19):
        a=(i+.5)*pi/19
        q=Vector((40.-cos(a)*21.655,7.99,37.851+sin(a)*20.297))
        p=Vector((40.-cos(a)*6.117,7.987,41.423+sin(a)*5.429))
        brace(b,q,p,1.78,.945,c.sun[4] if i%2==0 else c.oak[3])
        b.knob(q-Y*.561,.429,c.gold)
    enamel_falls(m)
    ring(b,m,(82.024,5.533,43.127),4.603)
    b.eased((82.024,8.465,40.837),(1.438,1.682,14.311),.213,m.tin[2])
    b.bore((82.024,8.771,47.762),(82.024,5.479,47.762),.391,c.gold[4],8)
