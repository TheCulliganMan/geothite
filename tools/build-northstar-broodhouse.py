"""Leech Lake • warm raceways and the glazed barrel vault of the hatchery."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Leech Lake • hatching house")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from math import atan2

from northstar_carving import oval
from northstar_marine import vent

b=Joinery("Hatchery",c)
cap=Joinery("HatcherySnow",c)
brass=c.gold
zinc=m.zinc
glass=m.pane
paint=c.teal
green=m.sage
edge=13.931
roof=32.294


def vault():
    x=56.
    r=20.664
    z=34.441
    start=7.612
    d=84.03
    def point(a,y,radius=r):
        return Vector((x-radius*cos(a),y,z+radius*sin(a)))
    for face in (start+.314,start+d-.603):
        b.relief([(p.x,p.z) for p in (point(j*pi/26,face) for j in range(27))],face,.553,paint[2])
        for i in range(12):
            lo=i*pi/12+.013
            hi=(i+1)*pi/12-.013
            outline=[point(lo,face,8.),point(lo,face,r-1.383),point((lo+hi)/2,face,r-1.383),
                     point(hi,face,r-1.383),point(hi,face,8.)]
            b.relief([(p.x,p.z) for p in outline],face-.551,.431,glass[3+int(sin(hi)*2.219)])
    b.box(56.,50.,33.3,40.711,82.93,2.893,green[2])
    for i in range(14):
        a=i*pi/14
        e=(i+1)*pi/14
        w=2*r*sin(pi/28)
        angle=(a+e)*.5-pi/2
        turn=Matrix.Rotation(angle,3,"Y")
        p=point((a+e)*.5,start+d/2,r*cos(pi/28))
        b.eased(p,(w+.17,d,1.047),.124,glass[2],n=1,turn=turn)
        for j in range(7):
            center=p+Y*d*(j/7-3/7)+turn@Z*.577
            bright=(i*23+j*13)%7
            b.eased(center,(w-.321,d/7-.68,.309),.102,glass[3+int(2.31*sin(a))+(bright==2)],n=1,turn=turn)
        b.bore(point(a,start-.237,r+.523),point(a,start+d+.13,r+.523),
               .339,brass[5] if i%7==0 else milk[5],6)
    for j in range(8):
        y=start+d*j/7
        b.bend([point(k*pi/28,y,r+.631) for k in range(29)],
               .856 if j in (0,7) else .464,green[4] if j in (0,7) else milk[4],8)
    # Leave a clear strip over the warm water. The
    # accumulation rests against each transverse bar.
    for j in range(7):
        lo=start+j*d/7+.163
        for sign in (-1,1):
            start_a=pi/2+sign*(.241+.049*sin(j*4.778))
            end_a=start_a+sign*(.563+.179*cos(j*4.444))
            last=None
            for i in range(10):
                a=start_a+(end_a-start_a)*i/9
                edge_thick=min(1.,i*.719,(9-i)*.722)
                row=cap.verts(point(a+.02*sin(j+k*.867)*sign,lo+(d/7-.321)*k/6,r+.417+
                          edge_thick*(1.544+.398*cos(k+sign*j))*(.071+.869*sin(k*pi/6))) for k in range(7))
                if last:
                    offset=len(cap.polys)
                    for k in range(6):
                        loop=[last[k],row[k],row[k+1],last[k+1]]
                        cap.face(loop if sign>0 else loop[::-1],snow[6])
                    cap.polished.extend(range(offset,len(cap.polys)))
                last=row


def crest():
    x=56.
    y=5.926
    z=41.287
    b.lathe((x,y,z),[(-2.426,9.879,tin[2]),(-.349,10.21,paint[2]),(.326,10.166,brass[4]),
             (.595,9.586,brass[6]),(.611,8.981,brass[4]),(.338,8.566,green[4])],36,-Y)
    # Lit porcelain shell seen above a pair of ripples.
    egg=[(-4.276,1.032,milk[3]),(-4.011,2.858,milk[5]),(-2.67,4.113,milk[5]),
         (-.525,4.592,milk[6]),(2.137,4.057,milk[6]),(4.291,2.876,milk[5]),
         (5.432,1.522,milk[6]),(5.856,.492,milk[6])]
    b.lathe((x,y+.244,z+.913),egg,24)
    for i,(u,h,r) in enumerate(((-1.821,1.11,1.406),(.446,3.47,.831),(2.174,-.858,1.063))):
        v=Vector((u,-3.326,h*.8)).normalized()
        origin=Vector((x+u,y-3.089,z+1+h))
        b.bore(origin-v*.922,origin+v*.911,r,paint[4+i%2],16,end_radius=r*.843)
    for j in range(2):
        b.bend([(x+i*.42,y-1.234,z-4.257-1.397*j+.49*sin(i*.449)) for i in range(-13+j*3,14-j*3)],
               .446,c.cool if j else glass[6],7)
    for i in range(10):
        a=pi*.012+i*pi*.108
        p=Vector((x+9.462*cos(a),y-.641,z+9.462*sin(a)))
        b.bore(p,p-Y*.364,.312,brass[3],6)


def rooflights(lo,hi,n):
    w=hi-lo
    x=(hi+lo)/2
    d=13.922
    h=7.547
    turn=Matrix.Rotation(atan2(h,d),3,"X")
    for i in range(3):
        y=14.806+i*d
        for s in (-1,1):
            rotate(b,-pi/2,(x+s*(w/2-.443),y,roof))
            b.relief([(0.,-.31),(-d,h),(-d,-.31)],.747,1.438,green[3])
            rotate(b)
        p=(x,y+d/2,roof+h/2)
        length=(d*d+h*h)**.5
        b.eased(p,(w,length,.936),.139,green[2],n=1,turn=turn)
        for k in range(n):
            u=(k+.5)*w/n+lo
            b.eased((u,y+d/2-.23,roof+h/2+.535),(w/n-.711,length-1.138,.53),
                     .196,glass[5-(i+k)%2],n=1,turn=turn)
            b.box(u,y+d-.151,roof+h/2,w/n-.571,.723,h-.719,glass[2])
        b.box(x,y+d,roof+h,w+.537,.964,.922,milk[5])
        for k in range(n+1):
            u=k*w/n+lo
            b.eased((u,y+d/2-.446,roof+h/2+.662),(.562,length+.371,.84),
                    .196,green[5],n=1,turn=turn)
            b.box(u,y+d+.316,roof+h/2,.566,.63,h,milk[5])
        cap.eased((x,y+d/2-.971,roof+h/2+1.234),(w+.77,length-.537,1.516),
                  .734,snow[6],n=3,turn=turn)


def raceway(x,w,seed):
    y=6.913
    for up,d,h,ink in ((.957,9.917,1.819,tin[2]),(3.88,10.611,4.51,paint[3]),
                        (6.133,11.624,1.369,milk[5]),(6.913,10.748,.54,glass[2])):
        b.eased((x,y,up),(w,d,h),1.733,ink,n=3)
    for k in range(2):
        b.eased((x,y+(k-.5)*4.619,7.146),(w-2.489,4.187,.411),.938,glass[4+k],n=3)
    b.box(x,y,7.22,w-1.177,.313,.634,milk[3])
    for i in (-1,1):
        u=x+i*(w/2-3.564)
        b.bend([(u,14.622,5.467),(u,13.543,10.818),(u,12.617,11.546),
                (u,10.24,11.546),(u,9.147,10.716),(u,9.147,8.986)],.781,brass[4],9)
        b.lathe((u,9.147,7.092),[(0,.611,m.sea),(2.318,.463,m.sea),(2.456,.911,zinc[5]),
                                  (3.044,.901,zinc[4])],9)
        for j in range(3):
            b.hoop((u,9.147,7.48-j*.035),.731+j*.514,.082,glass[6],n=14,sides=5)
        for j in range(7):
            v=sin(seed+j*521.67+i)*1.017
            p=(u+cos(i+j*24.56)*(2.433+j*.271),7.487+v*2.618,7.434)
            r=.121+j%4*.058
            oval(b,p,(r,r,r*.714),m.sea,n=7,rows=4)
    for i in range(4):
        b.front((x-4.+i*2.361,1.42,4.177),(1.746,.715,.786),.326,c.cool if i<3 else c.lit,2)
    for s in (-1,1):
        cap.eased((x+s*(w*.5-1.299),y,7.221),(2.783,10.268,1.532),1.063,snow[6],n=3)
    cap.eased((x,1.929,6.948),(w-.718,1.173,1.082),.472,snow[6],n=2)


def glazing(x,w,n):
    b.front((x,edge-.062,17.291),(w,1.431,21.711),1.61,tin[2])
    dx=(w-1.448)/n
    for i in range(n):
        u=x+(i+.5-n*.5)*dx
        for j in range(3):
            b.front((u,edge-.683,10.776+j*6.391),(dx-.613,.663,5.966),
                    .417,m.sea if j==2 and i%3==0 else glass[3+j%2],2)
        b.box(u-dx/2,edge-1.088,17.138,.471,.596,19.471,milk[5])
    for up in (13.986,20.362):
        b.box(x,edge-1.071,up,w-.862,.338,.421,milk[5])
    b.eased((x,edge-.991,27.613),(w+2.519,2.917,1.881),.493,green[3])
    b.eased((x,edge-.686,6.989),(w+1.91,2.338,1.212),.258,milk[4],n=2)


def hall():
    rect=(4.357,edge,123.643,92.981)
    # Teal brick and three courses of white tile carry around to the rear.
    outline(b,cap,rect,.024,3.557,tin[3],.581)
    outline(b,cap,rect,3.531,2.294,green[4],.397)
    courses(b,m,rect,5.571,29.277,material=milk,step=10.412,row=4.116)
    outline(b,cap,rect,28.713,1.31,paint[3],.647)
    outline(b,cap,rect,30.017,1.116,milk[5],1.291)
    outline(b,cap,rect,31.123,1.17,tin[3],1.742,snow=snow[5])
    b.front((56.,12.19,17.256),(42.163,9.497,34.486),1.087,paint[3],3)
    b.front((56.,7.24,14.218),(36.963,1.318,28.754),.902,milk[5],3)
    for i in (-1,1):
        x=56+i*18.831
        b.eased((x,7.074,17.262),(3.213,3.56,33.976),.733,green[3])
        b.eased((x,6.859,2.83),(3.935,4.242,5.61),.54,zinc[4])
        lamp(b,m,56+i*13.469,6.764,19.644,green)
        for j in range(3):
            b.front((56+i*13.627,6.642,8.92+j*2.843),(3.316,1.232,1.211),.467,
                    c.cool if j<2 else c.lit,2)
    shopdoor(b,m,56.,6.722,green,milk,z=1.676,double=True,glass=m.pane[5])
    nameboard(b,m,"HATCHERY",56.,5.49,28.667,1.009,paint[2],milk[6],brass[4])
    glazing(19.387,25.692,4)
    glazing(99.68,41.296,6)
    for a,p,w in faces(rect)[1:]:
        rotate(b,a,p)
        n=round(w/21.077)
        for i in range(n):
            x=w*(i+.5)/n
            panes(b,x,-.496,8.568,w/n*.652,14.832,green,i%3==0,False)
            if i%2:
                vent(b,x,-.646,25.731,w/n*.477,3)
            else:
                b.box(x,-.577,25.721,w/n*.639,1.383,.776,green[4])
            b.box(w*i/n+.677,-.326,16.843,1.57,1.626,23.768,green[3])
        rotate(b)
    raceway(19.371,27.216,11)
    raceway(99.611,41.674,7)


hall()
vault()
crest()
rooflights(4.37,35.543,4)
rooflights(76.471,123.811,6)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"broodhouse.glb")
parts={"aquaculture":[("Filters",0,0,0),("FiltersSnow",0,0,0)]}
exhibit(scene,source,studio,c,"broodhouse",camera=(148.,-183.,124.),focus=(64.,45.,28.),
        snow_camera=(-50.,-174.,165.),references=parts,width=1464,height=953,samples=18,lens=49)
