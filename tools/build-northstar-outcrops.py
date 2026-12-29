"""Regional cross sections, Siphlet fossil casts and the Basin escutcheons."""
from math import cos, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export, light, ramp
from northstar_cavern import point, shard, studio_wall
from northstar_karst import X, Y, Z, crag
from northstar_machinery import Machine, WorksPaint

scene,source,studio = begin("Stone readings")
c = WorksPaint()
rng = random.Random(51441)
flint = ramp("Chert","101729 1f2851 283660 3c5987 598896 80b8cc b5dbea cef8ff",.28)
jade = ramp("Verdigris","162025 173341 1a595f 258375 36a994 75d8af c2ffdc feffe7",.39,.27)


def course(b,x,h,w,d,lean,base,seam,stone,ink):
    # A separate vein runs through each course with matching rake. Offset
    # fragments on the two sides keep the broken fault line readable.
    phase = rng.random()
    outline = [(-.94,-.23),(-.51,-.93),(.01,-1.01),(.76,-.78),
               (.998,-.13),(.651,.91),(-.714,.957)]
    for j,(y,band,run) in enumerate([(0,.82,0),(.13,1,1),(.69,.95,2),(.86,.88,3),
             (1,.93,2),(1.042,.94,5),(1.107,.894,6),(1.174,.879,3),
             (1.233,.918,2),(1.54,.92,3),(1.929,.878,3),(2,.716,5)]):
        z = y*seam if y<1 else seam+(h-seam)*(y-1)
        drift = sin(y*3.1+phase)*.042
        center = Vector((x+lean*z/h+drift,-.138+drift*.741,base+z))
        pts = []
        for i,(u,v) in enumerate(outline):
            r = w*band*(1.+.064*sin(i*4.181+phase))
            t = center + Vector((r*u, d*band*v,
                0. if j==0 else u*r*.26+v*.064+.131*cos(3.16*u+phase)*(y>1.6)))
            pts.append(t)
        ring = b.verts(pts)
        if not j:
            b.face(ring[::-1],stone[0])
        else:
            pigment = ink if j in (5,6) else stone
            b.connect(last,ring,[pigment[min(7,run+k)] for k in (0,1,0,-1,-1,-1,1)])
        last = ring
    b.face(last,stone[6])


def joint_wall(name,stone,ink,dip,veer):
    b = Machine(name,c)
    ribs = {
        "OreFault": [(-1.37,.462,3.68),(-.72,.462,3.749),(-.035,.412,2.964),
                     (.61,.482,3.321),(1.28,.456,3.421)],
        "Chert": [(-1.491,.257,1.93),(-1.089,.341,2.778),(-.661,.264,3.19),
                  (-.217,.351,3.86),(.275,.321,3.97),(.767,.314,3.36),
                  (1.199,.26,2.44),(1.525,.214,1.981)],
        "Pegmatite": [(-1.26,.632,2.831),(-.385,.758,4.181),(.89,.891,3.766)],
    }[name]
    for j,(x,w,h) in enumerate(ribs):
        h += rng.uniform(-.125,.198)
        v = veer*rng.uniform(.714,1.)
        s = min(h-.24,1.814 + x*dip + (.276 if x>.35 else -.091))
        course(b,x-v*.5,h,w,rng.uniform(.44,.547),v,.052,s,stone,ink)
        if name=="Chert":
            shard(b,rng,(x+v*.37,-.123,h-.47),(-.159,-.093,.831),.82*w,stone,
                  c.aqua,count=6,rise=.49)
        if name=="Pegmatite":
            for k in range(2):
                crag(b,rng,(x-.076*k,-.41,.074+.427*k),
                     (.753-k*.112,.507,1.375-.165*k),stone,sides=6,tilt=(.073,.153))
            crag(b,rng,(x+.083,-.255,h-.716),(.778,.613,.797),stone,
                 sides=6,tilt=(.134,-.037))
    for j in range(9):
        x = (j-4)*.386
        crag(b,rng,(x,-.488,.046),(.387,.297,rng.uniform(.27,.694)),
             stone,rough=.091,cut=.247)
    for j,(x,w,h) in enumerate(ribs):
        z = min(h-.3,1.821+x*dip+(.276 if x>.35 else -.091))
        for k in range(2):
            crag(b,rng,(x+(.203*k-.107),-.481,z-.117*k),
                 (.176,.249,.131),ink,sides=5,tilt=(dip,.026))
    if name=="Chert":
        for j in range(7):
            x = j*.472-1.364
            shard(b,rng,(x,-.447,.103),(-.354,-.174,.982+.428*cos(x*2.453)),
                  .193,flint,c.glass[5],5,.601)
    b.finish()


def compass():
    b = Machine("SevenRays",c)
    # This relief repeats the seven rays of the three calibrated dials.
    b.bore((0,.26,2.17),(0,-.274,2.17),1.722,jade[1],20,1.788)
    b.bore((0,-.268,2.17),(0,-.383,2.17),1.758,c.gold[3],20,1.722)
    b.bore((0,-.371,2.17),(0,-.42,2.17),1.628,jade[2],20,1.61)
    b.arch(0,-.434,2.17,1.534,.043,.033,jade[5],0,tau,28)
    q = Vector((0,-.462,1.417))
    for j in range(-3,4):
        a = j*.397
        ax = X*sin(a)+Z*cos(a)
        cross = X*cos(a)-Z*sin(a)
        reach = 2.1 - abs(j)*.09
        p = q+ax*reach
        b.prism([q,p-cross*.312,p+ax*.265,p+cross*.312][::-1],(0,-.091,0),jade[3+j%2])
        b.bore(q-Y*.12,p-Y*.12,.052,c.gold[4],6,.097)
        b.bore(p-Y*.109,p-Y*.214,.123,c.pearl,7,.073)
    for j in range(-2,3):
        x = j*.314
        b.bore((x,-.42,1.33),(x,-.627,1.33),.146,c.gold[2],7)
    b.bore((0,-.52,1.412),(0,-.731,1.412),.32,c.gold[4],9,.297)
    b.bore((0,-.723,1.412),(0,-.846,1.412),.177,c.aqua,9,.08)
    for j in range(6):
        a = tau*(j+.5)/6
        b.bolt((1.667*cos(a),-.398,2.17+1.667*sin(a)),.058)
    b.finish()


joint_wall("OreFault",c.iron,c.honey,.398,.562)
joint_wall("Chert",flint,c.glass,-.236,-.417)
joint_wall("Pegmatite",c.granite,c.lilac,.122,.179)
compass()

def monument(b,h,stone):
    corners = [(-.93,.38),(-.87,-.565),(-.43,-.84),(.44,-.929),(.84,-.579),
               (.943,.308),(.469,.822),(-.452,.884)]
    for i,(z,fac,k) in enumerate([(0,.971,1),(.117,.998,1),(.267,.936,2),
            (.603,.925,2),(.658,.877,1),(.674,.907,4),(.808,.937,3),(.964,.888,4),(1,.795,5)]):
        pts = []
        for j,(x,y) in enumerate(corners):
            v = (.071*sin(j*1.7+i*.31)-.106*y) if 0<i<7 else 0.
            pts.append((x*fac,y*fac,h*(z+v)))
        ring = b.verts(pts)
        if i:
            b.connect(last,ring,[stone[k+t] for t in (-1,0,1,0,-1,0,1,1)])
        else:
            b.face(ring[::-1],stone[0])
        last = ring
    b.face(last,stone[3])


def cast():
    b = Machine("ChamberCast",c)
    monument(b,1.87,c.bluff)
    # A skewed chamber cone with mineral-filled transverse septa. The
    # narrow top is embedded in the far wall; the flared mouth faces us.
    def fossil(q,u,v,f):
        ax = u.cross(v)
        def pt(x,y,z):
            return q+f*(u*x+v*y+ax*z)
        for i in range(7):
            y = -.512+i*.174
            r = .419-i*.049
            pts = [pt(x,y+t,z) for x,t,z in [(0,-.052,0),(r,-.126,.02),
                   (.82*r,.101,0),(0,.17,.011),(-.82*r,.101,0),(-r,-.126,.02)]]
            b.prism(pts,ax*(.04*f),c.honey[3+i%2])
            b.tube([pt(r*x,y+t,.084) for x,t in [
                (-1.,-.104),(-.569,-.036),(0,-.009),(.578,-.036),(1,-.104)]],
                .039*f,c.honey[6])
        b.bore(pt(0,-.564,.064),pt(0,-.571,.122),.148*f,c.shadow[1],9)
        b.bore(pt(0,-.566,.119),pt(0,-.571,.139),.08*f,c.honey[5],8)
    fossil(Vector((0,.026,1.885)),Vector((.88,.475,0)),Vector((-.475,.88,0)),.863)
    fossil(Vector((-.011,-.802,1.199)),X,Z,.636)
    b.finish()


def trace(name,tall=False,scar=False,branch=False):
    b = Machine(name,c)
    h = 1.782 if tall else 1.097
    monument(b,h,c.slate)
    if scar:
        for j in (-1,1):
            pts = [Vector((x+j*.353,y,h+.013)) for x,y in [
                (.17 if tall else .036,-.51),(.038,-.218),(.009,.126),(-.063,.482)]]
            b.tube(pts,.116,c.shadow[0])
            b.tube([p+Z*.094-X*.042 for p in pts],.041,c.honey[5])
            if tall:
                b.tube([pts[0],(j*.323,-.785,h-.108),(j*.171,-.832,h-.529)],
                       .064,c.honey[4])
    if branch:
        a = Vector((-.71,-.289,h+.131))
        end = Vector((.647,.177,h+.146))
        stem = end-a
        b.bore(a,end,.148,c.wood[3],8,.164)
        for j in range(6):
            start = j*tau/6
            delta = Vector((.053*sin(start),-.134*sin(start),.136*cos(start)))
            b.bore(a+delta+stem*.076,end+delta-stem*.19,.025,c.wood[1+j%3],5)
        for scale,delta in [(.39,(-.19,.535,.112)),(.583,(.134,-.469,.114))]:
            p = a + stem*scale
            b.bore(p,p+Vector(delta),.112,c.wood[3],6,.042)
        for tip,drift in [(a,-stem),(end,stem)]:
            b.bore(tip-drift*.013,tip+drift*.032,.126,c.honey[4],8,.091)
            if scar:
                direction = drift.normalized()
                for i in range(3):
                    center = tip - direction*(.123*i)
                    b.bore(center-.049*direction,center+.043*direction,.197,c.honey[5],8,.152)
    b.finish()


cast()
trace("Driftwood",branch=True)
trace("Stripped",scar=True,branch=True)
trace("Waterline",scar=True)
trace("Pillar",tall=True,scar=True)
trace("Ledge")

def basin(name,pulled=None):
    b = Machine(name,c)
    for z,h,r,d,ink in [(0,.146,.904,.963,c.shale[1]),(.141,.171,.944,.812,jade[2]),
        (.289,.087,.873,.883,c.gold[3]),(.376,.578,.801,.752,c.shale[2]),
        (.903,.134,.824,.857,c.gold[2]),(1.037,.131,.9,.882,jade[4]),
        (1.161,.086,.918,.889,c.gold[4]),(1.243,.059,.777,.754,c.blue[1])]:
        b.bore((0,0,z),(0,0,z+h),r,ink,16,d)
    for j in range(12):
        a = tau*j/12
        x,y = .756*cos(a),.756*sin(a)
        b.bore((x,y,.414),(x,y,.874),.064,jade[3],6,.054)
        b.bolt((x*1.067,y*1.067,1.248),.038,Z)
    if pulled is None:
        # Brass hand rests over a seven-rayed face. No fictitious reading:
        # each indicator is held by the script and shown in its dialogue.
        for j in range(-3,4):
            angle = j*.393
            p = Vector((.612*sin(angle),.901*cos(angle)-.362,1.334))
            b.bore((0,-.341,1.324),p,.037,c.paper[3],7,.077)
            b.bore(p,p+.044*Z,.076,c.pearl,6,.057)
        b.bore((0,0,1.27),(0,0,1.491),.128,c.gold[2],9)
        b.wheel((0,0,1.509),Z,.664,c.gold[4])
        b.bore((0,0,1.664),(0,0,1.736),.122,c.aqua,8,.084)
    else:
        b.box(0,0,1.376,.658,1.242,.183,jade[3])
        b.box(0,0,1.478,.261,1.128,.072,c.shale[0])
        b.bore((-.417,0,1.541),(.417,0,1.541),.159,c.gold[2],10)
        y,z = (-.563,1.814) if pulled else (.238,2.308)
        p = Vector((0,y,z))
        b.bore((0,0,1.537),p,.127,c.gold[4],9)
        b.bore((0,0,1.537),p.lerp(Vector((0,0,1.537)),.665),.189,c.gold[2],9,.153)
        b.bore(p-X*.65,p+X*.65,.158,c.paper[3],10)
        for sign in (-1,1):
            b.bore(p+X*sign*.482,p+X*sign*.671,.189,c.gold[2],10)
            b.bore(p+X*sign*.617,p+X*sign*.686,.167,c.aqua if pulled else c.citrine,10)
    b.finish()


basin("BasinDial")
basin("Latched",False)
basin("Released",True)
export(MODELS/"northstar_geology"/"outcrops.glb")
light("Bronze",(-4.552,-5.95,5.238),(0,-3.16,1),(1,.618,.316),361,5.94)
light("Front",(.19,-8.529,3.18),(0,-4.06,.88),(.837,.852,1),172,4.252)
light("Vault blue",(4.477,-5.86,3.873),(3.38,-3.64,1),(.312,.842,1),258,3.95)
point("Dial reflections",(1.39,-1.302,2.061),(.447,.913,1.),49)
studio_wall(scene,source,studio,c,"outcrops",[
    ("OreFault",-5.803,0,0),("Chert",-1.941,0,0),("SevenRays",1.942,0,0),
    ("Pegmatite",5.81,0,0),("ChamberCast",-5.433,-3.232,0),
    ("Waterline",-3.233,-3.572,0),("Pillar",-1.074,-3.122,0),
    ("BasinDial",1.064,-3.336,0),("Latched",3.624,-3.637,0),
    ("Released",5.642,-3.117,0),("Driftwood",-2.153,-5.861,0),
    ("Stripped",0,-6.023,0),("Ledge",2.153,-5.864,0)],
    inks=c.shadow,camera=(1.348,-20.146,10.85),target=(0,-2.513,1.98),
    width=1536,height=858,lens=41,samples=16)
