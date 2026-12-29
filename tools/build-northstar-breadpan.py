"""International Falls • five scored rolls and one with a mitten pressed into the dough."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("One for the road • International Falls")
c=HousePaint()

from math import exp, hypot
from northstar_art import ramp
from northstar_carving import oval
from northstar_yard import field_study

crust=ramp("Oatmeal and brown sugar","652b15 95421b b5551b d87221 ea8d31 f3ad50 f7c776 ffe0a5",.872)


def pinch(u,v,stamp):
    # Press an asymmetric knitted mitten into the top before baking, leaving
    # a soft lip of dough around it. The other five have a baker's slash.
    if stamp:
        x=u-.176*v+.176
        y=v-.106
        palm=hypot(max(abs(x)-.139,0.),max(abs(y-.232)-.489,0.))-.722
        thumb=hypot(x-1.014,y+.27-.914*(x-1.014))-.443
        cuff=max(abs(x+.143)-.819,abs(y+1.404)-.221)
        d=min(palm,thumb,cuff)
    else:
        d=hypot(max(abs(u+.35*v)-1.446,0.),v-.35*u)-.221
    h=.331/(1.+exp(14*d))-.081*exp(-49.*(d-.142)**2)
    return h


def bun(b,p,angle,scale,stamp):
    last=None
    total=58 if stamp else 32
    rows=26 if stamp else 16
    origin=Vector(p)
    basis=Matrix.Rotation(angle,3,"Z")@Matrix.Scale(scale,3)
    def ring(points):
        nonlocal last
        ids=b.verts(origin+basis@Vector((u,v,z)) for u,v,z,_ in points)
        if last is None:b.face(ids[::-1],crust[2])
        else:
            start=len(b.polys)
            b.connect(last,ids,[crust[index] for *_,index in points])
            b.polished.extend(range(start,len(b.polys)))
        last=ids
    def section(r,z,dye,sculpt=False):
        result=[]
        for i in range(total):
            a=tau*i/total
            u=cos(a)*2.964*r*(1+.022*sin(4*a+angle))
            v=sin(a)*2.648*r*(1+.021*cos(3*a-angle))
            q=pinch(u,v,stamp) if sculpt else 0.
            k=dye if q<.138 else (3 if stamp else 5)
            result.append((u,v,z+.055*cos(3*a)*r-q,k))
        ring(result)
    for s,z,k in ((.729,.0,2),(.919,.211,3),(.984,.742,4),(1.,1.068,5)):
        section(s,z,k)
    for i in range(1,rows+1):
        r=1.-.989*i/rows
        section(r,1.068+2.259*(1-r*r)**.512,4 if r<.797 else 5,True)
    b.face(last,crust[3 if stamp else 5])

    def glaze(u,v,h):
        r=hypot(u/2.964,v/2.648)
        z=1.068+2.259*(1.-r*r)**.512
        return origin+basis@Vector((u,v,z+h))
    if stamp:
        # The rim is a continuous impression, independent of the topology
        # of the roll. Tessellate the inside so it follows the crust.
        def print_patch(path,cx,cy):
            previous=None
            for k in range(5):
                r=(.045,.436,.838,.952,1.)[k]
                row=[]
                for a,z in path:
                    u=cx+(a-cx)*r
                    v=cy+(z-cy)*r
                    x=u-.176+.176*(v+.106)
                    y=v+.106
                    row.append(glaze(x,y,(-.191,-.181,-.128,-.05,.046)[k]))
                ids=b.verts(row)
                if previous is None:b.face(ids,crust[2])
                else:b.connect(ids,previous,crust[2 if k<4 else 3])
                previous=ids
        arch=[(.804*cos(t*pi/16),.638+.764*sin(t*pi/16)) for t in range(17)]
        print_patch([(-.759,-1.043),(.471,-1.043),(.858,-.847),(1.398,-.191),
                 (1.429,.131),(1.274,.288),(1.011,.208),(.783,.013)]+arch+
                 [(-.811,-.381)],.05,-.273)
        print_patch([(-.981,-1.623),(.684,-1.623),(.679,-1.228),(-.978,-1.228)],-.15,-1.42)
    else:
        previous=None
        for i in range(23):
            t=i/11-1.
            x=t*1.628
            w=.246*(1.011-t*t)**.494
            row=[]
            for j in range(7):
                a=j/3-1.
                v=a*w
                z=-.096+.182*a*a+.053*abs(t)
                row.append(glaze((x-.35*v)/1.1225,(v+.35*x)/1.1225,z))
            ids=b.verts(row)
            if previous is not None:
                for j in range(6):
                    b.face([previous[j],ids[j],ids[j+1],previous[j+1]],
                           crust[(5,6,7,7,6,5)[j]])
            previous=ids
            if i%5==2:
                oval(b,row[5]+Z*.035,(.131,.074,.079),crust[7],.38,n=7,rows=4,axis=Z)


def pan():
    b=Joinery("HotRolls",c)
    b.eased((0.,0.,.266),(20.816,13.728,.532),1.135,c.iron[3])
    b.eased((0.,0.,.561),(20.401,13.232,.178),.871,c.wool[5])
    for s in (-1,1):
        b.eased((0.,6.658*s,.659),(19.995,.425,.937),.193,c.iron[4],n=2)
        b.eased((s*10.171,0.,.656),(.444,12.761,.934),.194,c.iron[4],n=2)
        pts=[(s*10.184,-3.93,.693),(s*11.328,-3.849,1.217),
             (s*11.519,-3.112,1.311),(s*11.519,3.112,1.311),
             (s*11.328,3.849,1.217),(s*10.184,3.93,.693)]
        b.bend(pts,.229,c.iron[4],7)
        b.bore(pts[2],pts[3],.467,c.red[4],10)
        for j in range(7):
            b.hoop((11.52*s,j*.746-2.238,1.311),.463,.073,c.red[3],Y,n=9,sides=5)
    for j in range(6):
        x=(j%3-1)*6.334
        y=-3.11 if j<3 else 3.063
        bun(b,(x,y,.649),(.291*j)%1.07-.241,1.021-.035*sin(j*7.25),j==1)
    b.finish()


pan()
export(MODELS/"northstar_furnishings"/"breadpan.glb")
field_study(scene,source,studio,c,"breadpan",[("HotRolls",0.,0.,0.)],
            camera=(5.81,-24.67,37.),focus=(0.,0.,1.067),area=(27.,20.),width=1064,
            height=758,earth=c.teal[2])
