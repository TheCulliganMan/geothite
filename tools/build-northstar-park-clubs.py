"""Park Point's social clubs. Two very different endings to a day on the lake."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_districts import lake_chair
from northstar_docks import flagstaff, industrial_sash
from northstar_fog import field_chart
from northstar_housewares import cup
from northstar_marine import dial
from northstar_outpost import paddle
from northstar_shipyard import cable, life_ring


def porch(m, l, f, r, a, wood):
    b = m.b
    for x in (l+2.518, (l+r)*.5, r-2.518):
        for y in (f+2.263,a-2.263):
            b.bore((x,y,.014),(x,y,3.862),1.467,wood[2],10)
            b.hoop((x,y,1.371),1.473,.272,m.jet[4],n=10,sides=5)
    b.eased(((l+r)*.5,(f+a)*.5,3.201),(r-l,a-f,1.521),.336,wood[2],n=1)
    n = round((r-l)/3.476)
    pitch = (r-l)/n
    for j in range(n):
        x = l+(j+.5)*pitch
        b.box(x,(f+a)*.5,4.275,pitch-.123,a-f+.246,.656,wood[3+(j*7%17)%3])
        for y in (f+.914,a-.914):
            b.bore((x,y,4.576),(x,y,4.646),.141,m.jet[4],5)
    b.box((l+r)*.5,f,3.447,r-l+.562,.759,1.733,m.jet[3])


def anchor(m,x,y,z,r):
    b,g = m.b,m.gold
    p = Vector((x,y,z))
    b.hoop(p+Z*r*.748,.203*r,.067*r,g[4],axis=Y,n=14)
    b.bore(p-Z*r*.592,p+Z*r*.632,.091*r,g[4],8)
    b.bore(p-X*r*.454+Z*r*.391,p+X*r*.454+Z*r*.391,.066*r,g[5],7)
    pts = [p+(X*sin(a*.162)-Z*cos(a*.162))*r*.671 for a in range(-8,9)]
    b.bend(pts,.087*r,g[4],8)
    for s in (-1,1):
        b.relief([(x+s*a*r,z+t*r) for a,t in [(.428,-.174),(.832,-.327),(.731,.051)]],
                 y+.083*r,.16*r,g[5])


def last_hand(m,x,y,z):
    b,c = m.b,m.c
    for s in (-1,1):
        lake_chair(b,x+s*14.177,y+1.361,z,-s*1.134,c.ash,.843)
    b.lathe((x,y,z),[(0.,4.817,m.jet[1]),(.662,4.82,m.jet[3]),(1.597,1.462,m.jet[3]),
            (7.179,1.122,m.jet[4]),(7.724,6.676,c.walnut[2]),(8.674,7.474,c.walnut[4]),
            (9.349,7.362,c.oak[5]),(9.434,6.667,c.juniper[3])],18)
    for k,(dx,dy,a) in enumerate([(-2.483,-1.673,.269),(-.213,-.576,-.473),
                                  (1.834,2.167,.626),(3.246,-1.467,-.248)]):
        rotate(b,a,(x+dx,y+dy,z+9.447+k*.103))
        b.eased((0.,0.,.039),(2.368,3.393,.104),.228,c.paper[6],n=2)
        for j in range(2+k):
            b.box(.444*(-1)**j,-.998+.483*j,.114,.549,.549,.049,
                  m.red[5] if k%2 else m.jet[1],yaw=.785)
        rotate(b)
    b.eased((x-3.677,y+2.163,z+10.196),(2.94,3.94,1.446),.217,c.paper[4])
    b.eased((x-3.677,y+2.163,z+10.958),(2.648,3.671,.116),.19,m.red[4])
    cup(b,x+.374,y+4.781,z+9.488,c.sky,.859)
    # An unfinished hand sits out in warm weather. A tarpaulin covers it in winter.
    cap = m.cap
    cap.lathe((x,y,z+8.763),[(0.,7.999,m.snow[1]),(1.341,7.825,m.snow[2]),
              (3.945,5.789,m.snow[5]),(4.672,3.799,m.snow[6])],16)


def foghorn(m,x,y,z,s):
    b,g = m.b,m.gold
    foot = Vector((x,y,z))
    axis = Vector((s*.283,-1.,.217)).normalized()
    p = foot+Z*6.915
    b.lathe(foot,[(0.,2.434,m.jet[1]),(1.389,2.264,m.jet[3]),
            (2.211,1.276,m.jet[4]),(6.968,1.237,m.jet[3])],12)
    b.lathe(p,[(-3.611,2.941,m.jet[1]),(-2.461,3.268,m.jet[3]),(1.236,3.266,m.jet[4]),
            (1.562,2.916,g[3]),(3.116,1.792,g[4]),(8.432,2.012,g[3]),
            (13.516,3.28,g[4]),(16.417,4.831,g[4]),(18.671,6.736,g[5]),
            (19.132,7.986,g[4]),(20.109,8.087,g[5]),(20.167,7.272,g[6]),
            (18.576,5.928,g[3]),(15.921,3.88,g[2]),(12.268,2.273,g[1]),
            (9.229,1.455,m.jet[0])],28,axis)
    for k,r in ((2.831,2.293),(6.753,2.054),(19.766,7.967)):
        b.hoop(p+axis*k,r,.312,g[5],axis=axis,n=22,sides=6)
    for dx in (-1,1):
        b.bore(foot+X*dx*3.682-Y*11.369,p+axis*11.384+X*dx*1.896,.524,m.jet[4],7)
    b.bend([p-axis*3.312,p-axis*5.413,p-axis*6.472-Z*1.864,
            foot-axis*6.724-Z*.611],.622,m.jet[3],7)


def sailors():
    m = Lot("lastdeal","Sailors' Club · Last Hand",128,96)
    b,cap,c = m.b,m.cap,m.c
    house = (9.244,33.717,120.766,88.011)
    m.shell(house,49.671,siding=m.red,trim=m.milk)
    m.returns(house,[8.741,32.633],m.milk,spacing=19.,w=9.546,h=11.744)
    outline(b,cap,house,25.611,1.872,m.milk[5],over=1.254,r=.235)
    m.hip((5.982,30.641,124.228,91.743),51.124,13.527,m.jet,ridge=(.672,.167))
    m.stack(108,71,52.673,72.425,m.brick)
    porch(m,62.941,2.383,121.578,33.633,c.oak)
    for j,x in enumerate((74.621,91.518,108.311)):
        industrial_sash(m,x,33.372,9.328,14.492,12.69,lit=j!=1,frame=m.milk)
        panes(b,x,33.373,31.624,11.251,12.119,m.milk,j==1,True)
    awning(b,cap,m,92.179,32.663,26.811,55.418,10.663,3.79,11,m.blue,m.milk)
    last_hand(m,91.736,16.366,4.664)
    m.rail((65.316,5.588,4.628),(65.316,32.658,4.628),trim=m.jet)
    m.rail((119.681,5.588,4.628),(119.681,32.658,4.628),trim=m.jet)
    for x in (65.316,119.681):
        b.bore((x,5.588,4.674),(x,5.588,18.636),.884,m.milk[5],9)
        lamp(b,m,x,5.588,18.311)
        b.bore((x,5.588,.231),(x,5.588,5.142),1.774,c.walnut[3],10)
    life_ring(b,m,(116.773,4.521,8.724),5.361)
    # A square watch room faces the pier above a much older gabled entrance.
    entry = (8.939,11.844,64.193,38.374)
    m.shell(entry,53.817,siding=m.red,trim=m.milk)
    m.door_at(11.576,40,m.jet,m.milk,double=True,glass=m.warm)
    m.port((18.614,11.421,14.919),5.785,m.gold,lit=False)
    lamp(b,m,26.116,10.173,21.118)
    lamp(b,m,54.348,10.173,21.118)
    m.shed((26.138,3.139,54.261,12.061),27.621,2.652,m.sage)
    nameboard(b,m,"SAILORS CLUB",36.582,10.837,33.171,.912,m.jet[2],m.cream)
    for x in (18.412,54.777):
        panes(b,x,11.221,39.433,11.542,10.594,m.milk,True,False)
    b.bore((36.581,11.887,45.232),(36.581,10.313,45.232),8.371,m.jet[2],24)
    b.hoop((36.581,10.312,45.232),7.994,.476,m.gold[4],axis=Y,n=24)
    anchor(m,36.581,9.748,44.583,7.548)
    for a,p,t in faces(entry)[1::2]:
        rotate(b,a,p)
        for z in (10.789,36.419):
            panes(b,t*.5,-.361,z,10.628,12.992,m.milk,z<12,False)
        rotate(b)
    m.hip((5.271,8.461,67.785,45.814),55.213,7.779,m.jet,ridge=(.756,.752))
    ledge = (9.632,13.171,62.813,44.418)
    outline(b,cap,ledge,62.583,1.639,m.milk[5],over=.527,r=.276)
    for x in (11.382,60.673):
        m.rail((x,14.478,64.171),(x,43.172,64.171),trim=m.jet)
    m.rail((12.411,14.316,64.134),(59.214,14.316,64.134),3.816,m.jet)
    for s in (-1,1):
        foghorn(m,36.217+s*8.763,23.991,64.025,s)
    watch = (16.187,31.362,56.751,57.673)
    outline(b,cap,watch,62.731,15.446,m.milk[4],over=0.,r=.463)
    for a,p,t in faces(watch):
        rotate(b,a,p)
        industrial_sash(m,t*.5,-.243,67.427,t-4.12,8.119,
                        posts=4 if t>30. else 3,rows=2,lit=t>30.,frame=m.jet)
        rotate(b)
    m.hip((13.422,28.621,59.479,60.588),79.446,8.789,m.sage,ridge=(.36,.161))
    flagstaff(m,37.457,44.517,88.371,24.261,[m.red[4],m.blue[4],m.milk[5]],.821)
    m.finish()


def regatta(m,x,y,z):
    """A fluted porcelain trophy with the winning hull just above the rim."""
    b,g = m.b,m.gold
    p = Vector((x,y,z))
    b.lathe(p,[(0.,9.216,m.blue[1]),(.916,9.63,m.blue[3]),(1.412,12.673,m.milk[5]),
            (2.272,13.296,g[4]),(2.461,11.563,m.milk[5]),(1.863,6.714,m.milk[3]),
            (2.317,5.641,m.blue[3]),(3.333,5.973,g[4]),(5.227,8.049,m.milk[6]),
            (8.532,9.627,m.milk[6]),(9.331,9.841,m.blue[4]),(10.236,10.072,m.milk[6]),
            (11.041,10.192,m.blue[4]),(11.715,10.414,g[5]),(11.796,9.731,g[5]),
            (11.134,9.449,m.milk[4]),(10.787,9.256,m.glaze[4])],32)
    b.bend([p+X*(8.132+5.931*cos(t*pi/18))+Z*(7.273+2.979*sin(t*pi/18))
            for t in range(-10,10)],.936,m.milk[6],9)
    star(b,(x,y-9.661,z+6.823),2.851,g)
    # Release the two sails at the leech, keeping the luff fast to the mast.
    low = p+Z*11.476
    for s in (-1,1):
        start = low+Z*2.676+X*s*.486
        for i in range(10):
            def sheet(u,t):
                return (start+X*(s*u*(1.-t)*(7.912 if s<0 else 6.562))
                        +Z*(t*(13.82 if s<0 else 11.113)+u*(1.-t)*.713)
                        -Y*(1.854*(1.-t)*sin(u*pi)))
            for j in range(4):
                patch=[sheet(i/10,j/4),sheet((i+1)/10,j/4),
                       sheet((i+1)/10,(j+1)/4),sheet(i/10,(j+1)/4)]
                if j==3:
                    patch.pop()
                pigment=m.red[5] if s<0 and j==2 else m.c.ivory[6] if s<0 else m.c.sun[5]
                for turn in (1,-1):
                    b.panel(patch[::turn],pigment)
    b.bore(low,low+Z*18.472,.448,m.jet[2],8)
    b.bore(low-X*8.847+Z*2.787,low+X*7.378+Z*2.787,.345,m.gold[4],6)
    b.relief([(x+u,z+v) for u,v in [(.251,27.945),(5.942,29.427),(.251,30.237)]],y+.16,.407,m.red[5])
    b.relief([(x+u,z+v) for u,v in [(-8.636,14.138),(-6.821,10.663),
             (4.934,10.663),(9.435,14.769),(1.873,13.812)]],y+1.729,3.711,m.red[5])
    b.bore((x-8.815,y-2.022,z+13.699),(x+8.644,y-2.022,z+13.762),.259,g[4],6)


def race_line(m,a,q,sag):
    b = m.b
    points=cable(b,a,q,sag,.193,m.jet[3],n=36)
    shades = [m.red[5],m.wheat[5],m.glaze[5],m.blue[4],m.c.ivory[5]]
    for j in range(2,34,3):
        p,r=points[j],points[j+2]
        low=p.lerp(r,.677)-Z*4.47-Y*.938
        tip=p.lerp(r,.511)-Y*.287
        for order in (1,-1):
            for l,h in ((p,tip),(tip,r)):
                b.panel([l,h,low][::order],shades[(j//3)%5])
        b.bore(p-Z*.477,p+Z*.241,.316,m.gold[5],6)


def keelwing():
    m=Lot("regatta","Keelwing Club · Summer Race",128,96)
    b,cap,c=m.b,m.cap,m.c
    rect=(8.371,28.327,120.351,88.388)
    m.shell(rect,50.544,siding=m.milk,trim=m.blue)
    m.returns(rect,[9.617,32.883],m.blue,w=10.644,h=12.862,spacing=18.)
    outline(b,cap,rect,26.162,1.622,m.blue[2],over=.953)
    outline(b,cap,rect,28.329,.761,m.gold[4],over=.816)
    m.hip((5.124,24.341,123.181,91.875),51.976,16.569,m.glaze,ridge=(.611,.115))
    m.stack(20,71,53.616,68.144,m.lime)
    # Long upper gallery, with the barometer within reach of the start line.
    for j,x in enumerate((76.114,92.897,109.761)):
        industrial_sash(m,x,28.083,33.761,14.417,12.388,lit=j!=2,frame=m.blue)
    porch(m,63.123,4.451,120.347,28.622,c.ash)
    outline(b,cap,(62.39,4.316,121.781,28.611),26.253,2.689,m.blue[2],over=.25)
    for x in (66.018,117.463):
        for y in (7.744,25.571):
            b.lathe((x,y,4.453),[(0.,2.083,m.blue[1]),(3.457,2.027,m.blue[2]),
                    (4.129,1.836,m.gold[4]),(4.681,1.297,m.milk[4]),(19.112,1.246,m.milk[5]),
                    (20.532,1.974,m.blue[3]),(22.681,2.017,m.blue[3])],10)
        m.rail((x,5.241,28.851),(x,26.761,28.851),6.113,m.blue)
    m.rail((65.261,5.266,28.851),(118.231,5.266,28.851),6.113,m.blue,pitch=4.867)
    for j,x in enumerate((73.484,79.181,84.777)):
        paddle(b,0.,14.848,16.819,1.588,(m.red,m.glaze,c.sun)[j],x=x)
    for h in (7.832,15.823):
        b.box(79.126,18.252,h,19.786,2.056,1.582,c.walnut[4])
    for x in (70.589,87.685):
        b.box(x,18.629,10.691,1.526,2.141,13.932,c.walnut[3])
        b.box(x,18.651,5.183,2.327,8.681,1.78,c.walnut[3])
    field_chart(m,103.524,26.618,15.554,21.316)
    b.front((101.861,6.162,16.111),(17.861,2.171,20.324),2.334,m.blue[2])
    b.box(101.861,6.671,9.918,3.162,2.621,14.763,m.blue[1])
    dial(b,(101.861,4.873,17.331),7.826,1.116)
    nameboard(b,m,"TAP",101.861,4.844,9.388,.511,m.red[4],m.cream)
    life_ring(b,m,(118.031,6.761,20.621),5.051)
    race_line(m,(64.319,3.777,34.831),(119.836,3.797,34.831),3.949)
    # The deep blue gable is a windbreak for the trophy on the porch roof.
    face=(8.471,15.751,65.651,33.327)
    m.shell(face,54.366,siding=m.blue,trim=m.milk)
    m.door_at(14.847,paint=m.red,trim=m.milk,double=True,glass=m.warm)
    for x in (18.679,56.392):
        m.port((x,15.211,14.116),5.923,m.gold,lit=x<22)
    for x in (27.776,51.811):
        lamp(b,m,x,14.811,21.224)
    outline(b,cap,(6.233,2.686,67.461,16.519),26.278,2.446,m.jet[3],over=.421)
    outline(b,cap,(6.233,2.686,67.461,16.519),28.623,.557,m.gold[4],over=.547)
    for x in (10.118,63.221):
        brace(b,(x,14.916,18.716),(x,3.683,26.267),1.823,2.056,m.milk[5])
    nameboard(b,m,"KEELWING CLUB",36.929,3.191,30.528,.984,m.blue[2],m.cream)
    seamed_roof(b,cap,m,(4.737,11.917,69.216,57.036),55.618,22.773,m.glaze,m.milk,10)
    for x in (15.824,57.923):
        panes(b,x,15.342,39.328,8.897,12.319,m.milk,True,True)
    b.bore((36.976,13.367,59.628),(36.976,11.929,59.628),9.537,m.blue[1],24)
    b.hoop((36.976,11.927,59.628),9.272,.48,m.gold[4],Y,26,6)
    b.eased((36.362,15.936,33.472),(33.361,27.716,2.357),.41,m.blue[2])
    regatta(m,36.362,15.963,34.614)
    flagstaff(m,86.421,58.413,68.759,28.46,[m.glaze[4],m.red[5],m.blue[4]])
    race_line(m,(37.066,17.281,79.397),(86.396,58.221,95.149),6.526)
    m.finish()


{"lastdeal":sailors,"regatta":keelwing}[sys.argv[sys.argv.index("--")+1]]()
