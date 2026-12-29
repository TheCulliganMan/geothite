"""Five stories on the mill street. Minneapolis department store."""
from pathlib import Path
import sys
from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import fan, gallery, lantern, lantern_stoop
from northstar_art import MODELS, begin, export, ramp
from northstar_districts import courses, faces, lamp, nameboard, outline, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_housewares import HousePaint, Joinery, X, Y, Z
from northstar_market import Market
from northstar_navigation import panes, rotate
from northstar_townclock import clock, set_time
from northstar_yard import exhibit


scene,source,studio=begin("Minneapolis  •  Department Store")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s
tin,stone,gold=m.tin,m.lime,c.gold

m.enamel=ramp("Peacock bronze","13182b 112433 15363e 164452 24606a 438388 75a6aa",.39,.351)
brass=m.enamel
m.rect=(6.314,15.638,153.686,216.043)
w,d=160.,224.
z0=37.93
bay=24.066
shoulder=z0+bay*4


def showroom():
    rect=m.rect
    courses(b,m,rect,.11,6.412,m.ledge,step=14.876,row=3.191)
    b.box(80.,115.841,21.581,147.4,200.375,31.227,stone[3])
    for x,width,n in [(18.885,20.26,4),(42.831,20.13,4),(100.416,21.854,4),(131.521,31.157,6)]:
        gallery(m,x,width,5.72,16.935,n=n,back=14.465,bow=.812,hot=x<30 or x>110)
        m.hood(x,14.657,25.915,width+3.041,12.148,3.351,brass,m.milk,n=2*n+1)
    for x in (6.62,30.887,54.927,88.137,113.389,149.523):
        b.eased((x,10.244,12.837),(3.157,10.969,25.588),.297,stone[4],n=2)
        for h,span,reach,ink in [(1.58,3.524,3.171,2),(3.433,3.977,.617,3),
                                 (22.528,3.984,1.276,5),(24.661,4.33,3.104,4)]:
            b.eased((x,9.977,h),(span,12.13,reach),.29,stone[ink],n=2)
        b.front((x,4.714,13.483),(2.443,.342,15.932),.34,stone[3],2)
        lamp(b,m,x,4.719,14.325,brass)
    lantern_stoop(m,72.,15.251,brass,m.port)
    for x,span in ((30.817,50.581),(119.665,63.618)):
        b.box(x,13.073,30.258,span,6.36,8.44,brass[2])
        for sign in (-1,1):
            b.box(x,9.655,30.344+sign*3.087,span,.822,.539,gold[4])
        for i in range(9):
            t=(i-4)*span/9.
            if i%2:
                star(b,(x+t,9.833,30.288),1.765,gold)
            else:
                b.front((x+t,9.633,30.288),(span*.092,.885,4.721),.842,brass[4],3)
    for j,(a,p,span) in enumerate(faces(rect)):
        if not j:continue
        rotate(b,a,p)
        qty=7 if j%2 else 5
        for i in range(qty):
            x=(i+.5)*span/qty
            panes(b,x,-1.083,6.216,15.71,15.175,brass,(i+j)%3==0,False)
            for k in (-1,1):
                b.box(x+k*10.222,-.961,16.641,2.438,2.273,28.184,stone[4])
        rotate(b)
    for base,h,r,tone in [(32.441,2.287,1.12,3),(34.621,1.386,2.871,5),(35.968,2.152,1.238,4)]:
        outline(b,s,rect,base,h,stone[tone],r)
    nameboard(b,m,"DEPT STORE",72.,3.477,30.745,1.032,brass[2],m.milk[6],gold[4])
    for sign in (-1,1):
        a=72.+sign*21.083
        b.bore((a,3.415,30.752),(a,11.824,30.752),.652,brass[1],10)
        b.front((72.+sign*14.347,2.046,25.539),(1.458,.975,3.625),.254,gold[4],2)
    # The 72-pixel door axis is eight pixels west of the building's axis.
    # Step down at the shoulders to clear the wall sills on either side.
    for j in range(3):
        b.front((72.,10.46-j*.218,43.456),(36.-j*2.672,3.131,23.016-j*.478),
                3.824-j*.496,(brass[1],gold[3],brass[3])[j],4)
    for sign in (-1,1):
        for j in range(3):
            x=72.+sign*(10.61+j*1.672)
            b.front((x,8.376,43.549),(.877,.675,15.446-j*3.706),.339,gold[4],2)
    m.sign(72.,43.785,y=9.559,scale=1.073,sides=12)


def upper_works():
    rect=m.rect
    b.box(80.,115.841,(shoulder+z0)*.5,147.384,200.416,shoulder-z0+.186,m.brick[3])
    for j,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        rotate(s,a,p)
        count=9 if j%2 else 7
        pitch=span/count
        width=pitch-5.238
        for i in range(count+1):
            x=i*pitch
            edge=i in (0,count)
            broad=edge or (j==0 and i in (2,5))
            step=4.236 if broad else 3.207
            b.box(x,-.812,(shoulder+z0)*.5,step,2.859,shoulder-z0,m.brick[4])
            for k in (-1,1):
                b.box(x+k*(step*.5-.28),-2.311,(shoulder+z0)*.5,.61,.624,shoulder-z0,stone[4])
            for k in range(4):
                z=z0+bay*k
                b.box(x,-2.383,z+1.127,step+.592,1.147,2.264,stone[5])
                if j==0 or edge:
                    b.front((x,-2.275,z+bay*.529),(step-1.712,.583,17.631),.266,m.brick[5],1)
            if i==count:continue
            x+=pitch*.5
            for k in range(4):
                z=z0+bay*k
                top=k==3
                h=11.82 if top else 16.097
                warm=(i*7+k*3+j*k)%13 in (1,4,9)
                shade=brass[1]
                if j==0 and i in (2,3) and k==0:
                    b.box(x,-1.368,z+9.481,pitch-3.665,3.083,18.372,brass[2])
                    for t in range(7):
                        b.box(x+(t-3)*2.094,-3.141,z+9.476,.734,.615,18.291,brass[4])
                else:
                    b.box(x,-.572,z+3.12+h*.5,width+.948,1.423,h+1.132,shade)
                    for t in (-1,0,1):
                        glass=m.hot if warm and t!=1 else m.pane[3+(i+j+k+t)%2]
                        b.box(x+t*width/3.,-1.343,z+3.135+h*.5,width/3.-.594,.213,h-.512,glass)
                    b.box(x,-1.543,z+3.146+.69*h,width+.971,.391,.593,brass[4])
                    b.box(x,-1.083,z+2.736,width+2.076,2.857,1.133,stone[5])
                    if top:
                        fan(b,m,x,-.895,z+14.993,width*.5,5.995,stone)
                    else:
                        b.box(x,-1.044,z+19.748,width+1.341,2.024,1.231,stone[4])
                        b.box(x,-.478,z+22.451,width+1.296,1.19,3.509,m.brick[4+(i+k)%2])
                        if j==0:
                            for t in range(3):
                                b.front((x+(t-1)*4.592,-1.194,z+22.389),
                                        (3.942,.487,2.642),.255,m.brick[2],1)
                                b.front((x+(t-1)*4.592,-1.376,z+22.389),
                                        (3.016,.353,1.83),.21,m.brick[5],1)
                if (i+j)%3==1:
                    s.eased((x,-1.797,z+3.472),(width+1.76,2.176,.666),.239,m.snow[6],n=2)
        rotate(s)
        rotate(b)
    for h,thick,reach,ink in ((-.73,1.526,2.681,stone[5]),(.698,1.124,2.259,stone[3]),
                               (1.817,2.882,3.732,stone[4]),(4.653,1.245,4.712,stone[6]),
                               (5.812,1.449,5.253,m.sage[3])):
        outline(b,s,rect,shoulder+h,thick,ink,reach)
    top=shoulder+7.285
    outline(b,s,rect,top-.098,.799,m.sage[2],2.617,snow=m.snow[5])
    for j,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        rotate(s,a,p)
        n=23 if j%2 else 17
        for i in range(n):
            u=span*(i+.5)/n
            b.box(u,-3.414,shoulder+1.799,2.267,1.678,3.551,stone[5])
        for h,f,w in ((top+2.188,5,4.737),(top+4.576,3,5.664)):
            b.box(span*.5,0.,h,span+3.721,w,4.737 if f==5 else 1.042,m.sage[f])
        s.eased((span*.5,0.,top+5.636),(span+4.197,6.234,1.271),.553,m.snow[7])
        rotate(b)
        rotate(s)
    return top


def reservoir(x,y,level):
    # Recreate the elevated water tank that identifies this building
    # from the north. The exposed wind braces land on four stone pads.
    for i in range(4):
        a=pi*.5*i
        q=Vector((x,y,level))
        rotate(b,a,q)
        b.eased((-10.,-10.,1.682),(5.582,5.583,3.381),.332,m.ledge[4])
        b.box(-10.,-10.,11.361,2.196,2.196,18.711,tin[2])
        for lo,hi,t in ((3.31,18.374,-10.58),(18.374,3.31,-9.423)):
            brace(b,(-10.,t,lo),(10.,t,hi),.966,.855,tin[4])
        b.box(0.,-10.067,18.74,23.583,2.594,2.719,tin[3])
    rotate(b)
    b.lathe((x,y,level),[(1.,1.893,tin[3]),(21.,1.893,tin[3]),(21.1,17.056,tin[4]),
        (22.74,17.056,tin[3]),(23.,16.522,m.red[2]),(42.9,16.459,m.red[4]),
        (43.44,17.49,m.red[3]),(44.,18.594,tin[3]),(45.279,18.418,m.sage[4]),
        (51.592,2.62,m.sage[3]),(52.45,2.53,m.sage[5]),(54.19,1.103,gold[3])],36)
    s.lathe((x,y,level),[(45.11,18.431,m.snow[5]),(46.272,18.614,m.snow[6]),
                          (52.681,2.881,m.snow[7])],36)
    for z in (23.916,26.138,39.244,42.082):
        b.hoop((x,y,level+z),16.457,.487,tin[4],n=36,sides=6)
    for i in range(18):
        a=i*tau/18.
        b.bore((x+18.124*cos(a),y+18.124*sin(a),level+45.466),
               (x+2.381*cos(a),y+2.381*sin(a),level+51.588),.294,m.sage[5],6)
    def face(u,v):
        a=u/16.474+.276
        return Vector((x+16.708*sin(a),y-16.708*cos(a),level+32.637+v))
    casting(b,"MPLS",lambda u,v:face(u*1.868,v*1.793),m.milk[6],.584)
    for i in (-1,1):
        b.bore((x-17.948,y+i*2.477,level+.693),(x-17.948,y+i*2.477,level+46.037),
               .469,tin[2],7)
    for i in range(13):
        z=level+3.29+i*3.292
        b.bore((x-17.99,y-2.498,z),(x-17.99,y+2.498,z),.363,tin[4],7)


def lift_head(x,y,z):
    b.eased((x,y,z+6.3),(25.886,34.866,12.626),.764,stone[4])
    for j in range(4):
        b.box(x,y-17.53,z+5.265,19.356,.82,8.187,tin[2])
        b.box(x,y-18.084,z+2.556+1.833*j,18.371,1.816,.799,m.sage[4])
    for q in (-1,1):
        b.box(x+q*11.662,y-17.425,z+6.254,1.665,2.426,12.538,stone[5])
    b.eased((x,y,z+13.081),(28.472,37.251,1.427),.831,m.sage[3])
    s.eased((x,y,z+14.383),(28.742,37.415,1.441),.891,m.snow[7])
    for sign in (-1,1):
        b.lathe((x,y+sign*8.27,z+13.87),[(0,4.437,m.sage[3]),(1.53,4.245,m.sage[4]),
                (2.,3.436,tin[2]),(3.881,3.436,tin[1]),(4.523,5.071,m.sage[4]),
                (6.76,1.332,m.sage[3])],14)


def shoulders(h):
    for x in (11.454,148.546):
        b.eased((x,18.282,h*.5+17.221),(15.947,17.127,h-31.637),.839,m.brick[4],n=3)
        for i in range(4):
            z=z0+i*bay
            b.front((x,9.794,z+11.967),(10.854,.574,20.581),.763,stone[4],2)
            b.front((x,9.532,z+12.117),(9.345,.648,18.951),.662,brass[1],2)
            for k in (-1,0,1):
                b.box(x+k*2.823,9.095,z+12.203,2.277,.394,17.841,m.pane[3+(i+k)%2])
            b.box(x,8.81,z+12.663,10.124,.483,.652,gold[3])
            for sign in (-1,1):
                b.box(x+sign*6.721,9.214,z+11.51,1.234,1.439,bay+.143,stone[5])
        b.eased((x,18.35,h+1.784),(18.292,19.802,2.162),.619,stone[5],n=2)
        b.eased((x,18.341,h+3.513),(19.423,20.358,1.415),.634,m.sage[3],n=2)
        b.eased((x,18.345,h+5.7),(14.337,15.463,3.515),.693,m.sage[4],n=2)
        s.eased((x,18.331,h+4.72),(19.607,20.494,1.328),.755,m.snow[6],n=2)
        s.eased((x,18.31,h+8.091),(14.855,15.821,1.486),.776,m.snow[7],n=2)
        b.lathe((x,18.32,h+7.424),[(0.,3.976,tin[4]),(1.7,3.758,m.sage[3]),
               (2.665,2.388,m.sage[4]),(6.42,.648,m.sage[3]),(9.571,.458,gold[4]),
               (10.732,.175,gold[5])],8)
        star(b,(x,9.661,h-3.588),4.127,gold)
    for side in (-1,1):
        x=72.+side*20.784
        b.front((x,12.422,43.513),(7.746,6.453,18.753),2.182,brass[2],4)
        b.front((x,9.395,43.513),(6.882,.813,17.956),1.995,brass[4],4)
        b.bore((x,8.811,35.426),(x,8.811,48.527),.352,gold[4],7)
        for i in range(4):
            for sgn in (-1,1):
                b.bore((x,8.811,38.169+i*2.231),(x+sgn*(2.513-.26*i),8.933,40.914+i*2.231),
                       .566,gold[4+i%2],8)
        star(b,(x,8.914,49.319),2.223,gold)


showroom()
top=upper_works()
shoulders(top)
reservoir(124.,156.135,top+.623)
lift_head(29.25,170.873,top+.562)
lantern(m,79.,51.26,top+1.49,48.96,125.375,12.302,bays=10)
for x in (25.,132.):
    for y in (52.,95.):
        lantern(m,x,y,top+1.39,18.81,30.832,5.867,bays=3)
at=(148.546,6.189,43.914)
r=7.716
dial=clock(b,m,at,r,"ArcadeDial")
m.finish()
export(MODELS/"northstar_furnishings"/"department.glb")
set_time(c,dial,at,r,10,12)
shop={
    "merchants":[("mplsBallPair",14.,8.675,5.96,-.07,.74),("mplsMist",23.859,8.438,5.96,.08,.74),
                 ("mplsCases",39.7,8.5,5.96,.13,.78),("mplsCarbon",48.836,8.747,5.965,-.18,.74)],
    "drygoods":[("storeChest",95.714,8.555,5.96,.09,.74),("storePack",105.394,8.122,5.96,-.11,.75),
                ("storeLantern",122.,8.448,5.96,.012,.732),("storeRolls",131.248,8.57,5.96,-.12,.691),
                ("storeFlasks",141.367,8.854,5.96,.151,.751)]}
exhibit(scene,source,studio,c,"department",camera=(267.,-339.,197.),focus=(80.,84.,74.),
        lens=49,snow_camera=(-187.,-306.,261.),width=1288,height=1252,samples=14,references=shop)
