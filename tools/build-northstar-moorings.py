"""Street fittings • drawn for the narrow space behind the original Minnesota notices."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import MODELS, bead, begin, blade, export, ray
from northstar_districts import District
from northstar_farmstead import star
from northstar_housewares import HousePaint, Joinery, X, Y, Z
from northstar_shipyard import life_ring
from northstar_townclock import clock, set_time
from northstar_yard import exhibit


scene,source,studio = begin("Minnesota • behind the signs")
c = HousePaint()
m = District(c)
m.paint,m.enamel = m.red,m.milk
ink,copper,gold = m.tin,m.sage,c.gold
lots = {}


def piece(name,x):
    lots[name] = x
    return Joinery(name,c)


def post(b,x,z,paint=None):
    case = paint or ink
    b.lathe((x,0.,0.),[(0.,1.973,ink[1]),(.832,1.991,ink[2]),
        (1.247,1.676,case[3]),(1.612,1.509,gold[4]),(4.21,1.361,case[3]),
        (5.136,1.054,case[2]),(5.456,1.151,gold[4]),(5.902,.818,case[3]),
        (z-1.318,.639,case[3]),(z-1.038,.945,gold[3]),(z-.286,.946,case[4]),
        (z,.737,case[3])],10)
    for i in range(6):
        v = ray(tau*i/6)
        b.bore(v*1.439+X*x+Z*1.723,v*1.33+X*x+Z*4.148,.136,case[5],5)


def lantern(b,s,glass,x,z):
    p=Vector((x,0.,z))
    b.lathe(p,[(-.257,.754,ink[1]),(.284,1.744,ink[4]),
        (.611,2.316,gold[4]),(1.074,2.173,ink[2])],8,smooth=False)
    # Flat front pane casts one rectangle on the ground. Slim corner
    # muntins and the cap are separate pieces of unlit metal.
    glass.box(x,0.,z+3.423,3.495,3.381,5.102,m.warm)
    for a in (-1,1):
        for d in (-1,1):
            q=p+X*(a*1.736)+Y*(d*1.691)
            b.bore(q+Z*.735,q+Z*5.963,.223,ink[2],6)
        b.box(x,1.761*a,z+4.725,3.726,.242,.264,gold[3])
    b.lathe(p,[(5.63,2.591,ink[1]),(5.917,2.817,gold[4]),
        (6.326,2.951,ink[3]),(6.682,2.748,copper[5]),(7.238,1.419,copper[3]),
        (8.188,.489,copper[4]),(8.715,.621,gold[3]),(9.143,.259,gold[5])],
        8,smooth=False)
    s.lathe(p,[(6.587,2.818,m.snow[4]),(7.261,2.463,m.snow[6]),
               (8.316,.519,m.snow[6])],8,smooth=False)


def lights():
    b=piece("Twin",-56.)
    s=piece("TwinSnow",-56.)
    glass=piece("TwinGlass",-56.)
    post(b,0.,25.)
    for sign in (-1,1):
        x=4.592*sign
        lantern(b,s,glass,x,24.716)
        b.bend([(0.,0.,18.218),(sign*.883,0.,20.384),(sign*2.696,0.,21.223),
                (sign*4.549,0.,22.916),(x,0.,24.375)],.426,ink[2],7)
        b.hoop((sign*2.388,0.,22.861),1.237,.244,copper[4],Y,n=13,sides=5)
    b.bore((-5.841,0.,24.433),(5.841,0.,24.433),.551,ink[2],8)
    b.lathe((0.,0.,24.31),[(0.,1.173,copper[2]),(.775,1.27,copper[3]),
              (1.936,.516,gold[4]),(3.889,.248,gold[5])],8)
    star(b,(0.,-.995,26.369),1.995,gold)
    for part in (b,s,glass):
        part.finish()


def station():
    x=-36.
    b=piece("StreetClock",x)
    post(b,0.,18.945)
    b.bore((0.,1.738,24.584),(0.,-1.413,24.584),6.56,copper[3],28)
    b.lathe((0.,0.,30.845),[(0.,2.212,ink[1]),(.884,2.13,gold[4]),
            (1.091,1.73,ink[2])],10)
    b.lathe((0.,0.,34.032),[(0.,1.936,copper[2]),(.377,2.117,copper[4]),
            (1.417,.453,ink[3]),(2.213,.313,gold[5])],8)
    s=piece("StreetClockSnow",x)
    s.lathe((0.,0.,34.453),[(0.,2.074,m.snow[5]),(.926,.972,m.snow[6])],8)
    glass=piece("ClockGlass",x)
    glass.box(0.,0.,32.97,2.51,2.181,2.577,c.cream)
    for side in (-1,1):
        b.box(side*1.315,0.,32.944,.266,2.483,2.684,copper[2])
    at=(0.,-2.428,24.584)
    plate=clock(b,m,at,5.431,"StationDial")
    for part in (b,s,glass):
        part.finish()
    return plate,at,5.431


def buoy():
    b=piece("Buoy",-17.)
    post(b,0.,30.612,m.sand)
    b.bore((0.,0.,30.723),(0.,-2.486,30.723),.773,ink[2],8)
    b.bend([(0.,-2.358,30.761),(0.,-2.359,29.742),
            (0.,-2.846,29.146),(0.,-3.318,29.582)],.374,gold[4],7)
    life_ring(b,m,(0.,-2.442,23.665),6.516)
    s=piece("BuoySnow",-17.)
    s.bend([(5.032*cos(a),-2.55,25.238+5.032*sin(a))
            for a in [pi*j/12 for j in range(3,10)]],.626,m.snow[5],6)
    b.finish()
    s.finish()


def banner():
    b=piece("Ensign",1.)
    s=piece("EnsignSnow",1.)
    glass=piece("EnsignGlass",1.)
    post(b,-4.832,27.977)
    lantern(b,s,glass,-4.832,27.412)
    b.bore((-6.882,0.,26.527),(7.314,0.,26.527),.456,gold[4],8)
    a=piece("Cloth",1.)
    motif=piece("Embroidery",1.)
    for x in (-.726,5.437):
        b.hoop((x,0.,26.517),.701,.248,ink[1],X,n=12,sides=5)
    for j in range(7):
        def line(i):
            x=-1.721+1.184*i
            return [(x,0.,26.331),(x,0.,17.774-.927*(i%2))]
        p,q=line(j),line(j+1)
        quad=[p[0],p[1],q[1],q[0]]
        a.prism([Vector(v)+Y*.22 for v in quad],-Y*.44,m.blue[4+j%2])
    for sign in (-1,1):
        b.bore((-1.728,sign*.237,25.95),(6.594,sign*.237,25.95),.152,gold[4],6)
        p=Vector((2.417,sign*.246,21.962))
        for k in range(8):
            def pt(i):
                v=pi*i/4
                return p+(X*cos(v)+Z*sin(v))*(3.561 if i%2==0 else 1.229)
            motif.panel([p,pt(k),pt(k+1)][::-sign],m.milk[6] if k%2 else gold[5])
    for part in (b,s,glass,a,motif):
        part.finish()

def sock():
    b=piece("SockPost",20.)
    post(b,-5.714,30.726)
    b.bore((-5.714,0.,28.745),(-2.616,0.,28.745),.294,gold[3],7)
    b.hoop((-2.616,0.,28.745),2.532,.152,ink[1],X,n=16,sides=5)
    a=piece("Sock",20.)
    for i in range(12):
        t=i/11.
        p=Vector((-2.616+t*9.746,.472*sin(6*t),28.745-4.815*t*t))
        current=a.verts(p+Vector((0.,cos(j*pi/6),sin(j*pi/6)))*(2.525-1.631*t)
                        for j in range(12))
        if i:
            paint=m.red[5] if ((i-1)//2)%2==0 else m.milk[6]
            a.connect(last,current,paint)
            a.connect(current,last,paint)
        last=current
    a.finish()
    b.finish()


def mail():
    x=39.
    b=piece("Letters",x)
    post(b,0.,17.314,m.sand)
    b.eased((0.,0.,17.401),(10.316,8.803,1.278),.519,m.sand[4])
    profile=[(-4.124,17.812),(4.124,17.812)]
    profile.extend((4.124*cos(a),22.656+4.124*sin(a)) for a in [j*pi/16 for j in range(17)])
    b.relief(profile,4.103,8.232,m.blue[3])
    b.bend([(u,-4.118,z) for u,z in profile+[profile[0]]],.317,m.blue[5],7)
    b.front((0.,-4.264,22.313),(6.586,.532,1.664),.566,gold[4])
    b.front((0.,-4.553,22.313),(5.626,.312,.886),.306,ink[1])
    b.eased((4.617,-.661,23.26),(.794,1.211,8.216),.184,m.red[5])
    b.front((5.827,-.689,26.637),(3.547,1.282,2.357),.422,m.red[5])
    b.bore((4.065,-.63,19.887),(5.461,-.63,19.887),.773,gold[4],10)
    s=piece("LettersSnow",x)
    cap=[(4.247*cos(j*pi/16),22.664+4.733*sin(j*pi/16)) for j in range(3,14)]
    s.relief(cap,4.118,8.233,m.snow[6])
    b.finish()
    s.finish()


def planter():
    x=57.
    b=piece("Trough",x)
    s=piece("TroughSnow",x)
    v=piece("Phlox",x)
    for u in (-5.039,5.039):
        b.eased((u,0.,3.421),(1.641,3.431,6.842),.215,ink[2],n=1)
        b.eased((u,0.,.439),(2.392,4.169,.878),.245,ink[3],n=1)
    b.eased((0.,0.,8.198),(14.745,6.171,4.267),.732,copper[3])
    b.eased((0.,0.,9.827),(15.27,6.918,1.24),.781,gold[4])
    b.eased((0.,0.,10.467),(14.126,5.7,.666),.933,c.walnut[1])
    s.eased((0.,0.,10.974),(14.358,6.517,1.732),1.04,m.snow[6])
    for i in range(7):
        p=Vector((1.794*(i-3),.97*cos(i*2.574),10.638))
        t=p+Z*(4.611+1.582*sin(i*1.63))
        s.bore(p,p+(t-p)*.563,.137,m.sand[1],5,.09)
        v.bore(p,t,.143,c.leaf[2],5,.078)
        for j in range(6):
            d=ray(tau*j/6+i)*1.536
            blade(v,p,d+Z*1.789,d.cross(Z)*.354,Z*.775,c.leaf[2:5],True)
        for j in range(6):
            a=j*pi/3
            outward=X*cos(a)+Z*sin(a)*.733-Y*sin(a)*.675
            bead(v,t,outward*1.415,.441,(c.red if i%3 else c.ivory)[4:6],5)
        bead(v,t,(-Y+Z)*.31,.422,c.sun[4:6],6)
    for part in (b,s,v):
        part.finish()


lights()
dial=station()
buoy()
banner()
sock()
mail()
planter()
export(MODELS/"northstar_furnishings"/"moorings.glb")
set_time(c,*dial,9,7)
for part in source.objects:
    part.location.x+=lots.get(part.name,-36.)
exhibit(scene,source,studio,c,"moorings",camera=(20.,-174.,70.),focus=(0.,0.,17.),
        width=1456,height=589,lens=49,samples=12,snow_camera=(-33.,-177.,91.),
        summer_only=("Phlox",))
