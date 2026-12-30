"""Reading Hall, Duluth. Copper daylight vault over the map tables."""

from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_canalstone import fan, pier
from northstar_districts import lamp, nameboard, outline
from northstar_docks import barrel_roof, industrial_sash
from northstar_duluth import Lot
from northstar_fog import field_chart, report
from northstar_navigation import panes


def bookend(x,y,h,paint):
    """Leather spines at the ends of the entrance. Gilt cords pick up the sun."""
    b.front((x,y,h*.5),(4.984,4.365,h),1.741,paint[2],4)
    b.eased((x,y,h*.5),(4.911,4.552,h-.141),2.137,paint[3],n=4)
    for z in (4.321,6.748,h-4.321,h-6.748,h*.44,h*.68):
        b.eased((x,y,z),(5.277,4.961,.783),2.031,m.gold[4],n=4)
    b.front((x,y-2.243,h*.558),(3.117,.771,7.883),.728,paint[1],3)
    for z,w in ((-1.611,1.863),(.128,1.262),(1.447,1.918)):
        b.box(x,y-2.681,h*.558+z,w,.218,.498,m.gold[5])
    cap.eased((x,y,h+.412),(5.052,4.491,1.037),1.844,m.snow[5])


def lintel():
    for s in (-1,1):
        pier(m,40.+s*11.984,5.364,.015,24.119,1.771,trim=m.sage)
        lamp(b,m,40.+s*10.621,9.692,17.224)
    outline(b,cap,(24.644,2.821,55.356,13.619),23.913,1.939,m.sage[2],over=.681)
    outline(b,cap,(24.442,2.621,55.558,13.641),25.814,1.974,trim[4],over=.991,snow=m.snow[6])
    nameboard(b,m,"READING HALL",40.,2.487,26.414,.759,m.sage[1],m.cream)
    panes(b,40.,10.914,31.185,13.612,11.836,m.sage,True,False)
    fan(m,40.,10.716,43.434,6.771,frame=m.sage,lit=True)
    # Stepped masonry bookends terminate in a curved enamel fog marker.
    for i,(w,z) in enumerate(((29.479,55.671),(22.347,59.362),(15.812,62.769))):
        b.box(40.,11.234,z,w,7.126,4.833,m.plum[3+i%2])
        outline(b,cap,(40.-w*.5,7.624,40.+w*.5,14.876),
                z+1.411,1.075,trim[5],over=.612,snow=m.snow[5])
    report(m,40.,7.514,60.081)
    for s in (-1,1):
        bookend(40.+s*12.654,10.881,54.622,m.sage)
        bookend(40.+s*17.981,12.924,49.341,m.plum)


def map_room():
    # A large, folded survey fills one downstairs bay facing the water.
    for i,x in enumerate((70.377,90.214,110.051)):
        for k in (-1,1):
            b.box(x+k*8.711,16.146,28.643,1.819,2.561,41.187,trim[3])
        if i==1:
            field_chart(m,x,14.827,14.916,14.471)
        else:
            industrial_sash(m,x,16.343,7.826,12.716,14.141,posts=3,rows=3,
                            lit=i==0,frame=m.sage)
        industrial_sash(m,x,16.337,30.014,12.719,11.745,posts=3,rows=3,
                        lit=i!=0,frame=m.sage)
        fan(m,x,16.135,41.952,6.137,frame=m.sage,lit=i!=0)
        for z in (25.07,28.048):
            b.box(x,15.811,z,17.356,1.441,1.017,trim[5])
        for j in range(7):
            # Small brass lozenges inlaid in the band between the two floors.
            u=x+(j-3)*2.171
            b.relief([(u-1.,26.563),(u,25.814),(u+1.,26.563),(u,27.312)],
                     16.371,1.214,m.gold[4])
    clerestory=(68.514,28.538,107.793,76.751)
    outline(b,cap,clerestory,56.137,3.783,m.sage[2],over=1.836)
    outline(b,cap,clerestory,59.311,1.978,m.sage[4],over=1.222)
    barrel_roof(m,clerestory,61.113,10.143,m.sage,ribs=7,glass=True)
    fan(m,88.146,28.621,61.081,6.561,frame=m.sage,lit=False)


m=Lot("chartroom","Reading Hall",128,96)
b,cap,trim=m.b,m.cap,m.lime
rect=(6.276,16.861,121.619,88.382)
m.shell(rect,53.563,m.plum,trim=trim,step=9.78,row=3.448)
m.returns(rect,[8.216,31.112],m.sage,spacing=18.135,w=10.211,h=13.373,arch=True)
for z in (8.165,32.946):
    panes(b,13.717,16.273,z,8.287,12.768,m.sage,True,True)
m.cornice(rect,53.746,step=7.447)
m.hip((3.411,14.472,124.475,91.171),54.237,7.231,m.sage,ridge=(.739,.592))
m.shell((25.221,11.387,54.779,18.024),53.891,m.plum,trim=trim)
m.door_at(10.763,paint=m.sage,trim=trim,double=True,glass=m.warm)
lintel()
map_room()
m.stack(31.,67.,55.194,72.219,m.plum,3.736)
m.finish()
