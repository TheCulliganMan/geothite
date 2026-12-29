"""Hand-thrown planters, seed racks and the neighborhood greenhouse."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Garden houses")
c=HousePaint()

from northstar_art import blade, ramp

bloom=ramp("Daybreak","391d3f 642250 981f53 c02f4a ec4952 ff8482 ffaca3 fff0c7",.59)
petal=ramp("Blue flags","201b46 372676 563b98 7356c3 a687e8 c6a1e6 e6cefc fde7fa",.73)
agave=ramp("Blue aloe","0f2b2b 194b46 216759 398678 58ad93 7cc6a1 9ac98c c0e4a4",.63)


def pot(b,p,r,ink):
    p=Vector(p)
    b.lathe(p,[(0,.622*r,ink[2]),(.09*r,.709*r,ink[3]),(.174*r,.702*r,ink[2]),
            (.218*r,.774*r,ink[3]),(.992*r,.903*r,ink[4]),(1.034*r,.897*r,c.ivory[5]),
            (1.122*r,1.012*r,ink[2]),(1.342*r,r,ink[4]),(1.427*r,.964*r,ink[5]),
            (1.46*r,.848*r,c.ivory[4]),(1.274*r,.809*r,ink[2]),
            (1.177*r,.795*r,c.walnut[1])],17)
    for j in range(11):
        u=ray(tau*j/11)
        b.bore(p+r*(u*.838+Z*.698),p+r*(u*.887+Z*.687),r*.112,c.ivory[5],4)
        peb=p+r*(u*(.161+.047*j)+Z*1.167)
        bead(b,peb,Z*r*.135,r*.116,[c.walnut[2],c.ash[3+j%2]],5)
    return p+Z*r*1.236


def lace(b,p,R,phase,daisy):
    depth=Vector((sin(phase)*.349,-.466,.825)).normalized()
    across=Vector((depth.z,0,-depth.x)).normalized()
    up=depth.cross(across).normalized()
    hues=c.ivory if daisy else bloom
    if daisy:
        for k in range(10):
            t=phase+tau*k/10
            d=across*cos(t)+up*sin(t)
            side=across*(-sin(t))+up*cos(t)
            blade(b,p+d*R*.126,d*R*.881+depth*R*.133,
                  side*(.208*R),depth*R*.104,hues[3:6],True)
        bead(b,p+depth*.091*R,depth*.524*R,R*.326,[c.sun[2],c.sun[4]],10)
        for j in range(6):
            a=tau*j/6
            bead(b,p+(across*cos(a)+up*sin(a))*R*.168+depth*R*.38,
                 depth*R*.143,R*.071,[c.sun[3],c.sun[5]],5)
    else:
        for k in range(11):
            t=phase+2.401*k
            d=across*cos(t)+up*sin(t)
            side=up*cos(t)-across*sin(t)
            r=(1-.073*k)*R
            base=p+depth*(.011*k*R)
            # Cup each petal around the next. The rounded top rolls
            # outward, while the sides disappear down into the calyx.
            last=None
            for layer in range(5):
                z=layer/4
                outer=[]
                inner=[]
                for i in range(7):
                    a=(i-3)*.316
                    u=d*cos(a)+side*sin(a)
                    rho=(.218+.634*z+.121*sin(z*pi))*r
                    h=z*(.719+k*.033-.234*a*a)*R
                    v=base+depth*h+u*rho
                    outer.append(v)
                    inner.append(v-u*(R*.089))
                ids=b.verts(outer+inner[::-1])
                if last:
                    offset=len(b.polys)
                    b.connect(last,ids,bloom[2+int(layer>=3)+k%2])
                    b.polished.extend(range(offset,len(b.polys)))
                else:
                    b.face(ids[::-1],bloom[1])
                last=ids
            b.face(last,bloom[5+k%2])
        bead(b,p+depth*R*.337,depth*R*.732,.281*R,[bloom[2],bloom[3]],9)


def iris(b,p,r,t):
    for i in range(3):
        d=ray(t+i*tau/3)
        v=Z.cross(d)
        blade(b,p,r*(1.08*d-Z*.576),v*r*.422,Z*r*.391,petal[2:5],True)
        blade(b,p+Z*.094*r,r*(.681*d-Z*.202),v*r*.178,Z*r*.274,
              [petal[4],c.sun[4],c.ivory[6]],True)
        d=ray(t+(i+.5)*tau/3)
        blade(b,p,r*(d*.345+Z*.984),Z.cross(d)*r*.447,d*r*.483,
              petal[3:6],True)
    bead(b,p,Z*r*.649,r*.211,[petal[4],petal[6]],7)


def bouquet(name,kind,small,ink):
    b=Joinery(name,c)
    r=2.86 if small else 4.583
    root=pot(b,(0,0,0),r,ink)
    for j in range(13 if not small else 9):
        d=ray(j*2.4+.812)
        lift=.061*j+.131
        extent=1.347-.048*j
        col=j%3
        if kind=="iris":
            lift=1.292+.091*j
            extent=.927-.035*j
        blade(b,root+d*r*.192,r*(d*extent+Z*lift),Z.cross(d)*r*(.163 if kind=="iris" else .354),
              Z*r*.642,c.leaf[col+1:col+4],kind!="iris")
    for j in range(3 if small else 5):
        a=j*2.42-1.88
        d=ray(a)
        y=1.151+.218*j+(.534 if kind=="iris" else 0)-(.37 if small else 0)
        base=root+d*r*.289
        p=root+(d*(.327 if j==4 else .861)+Z*y)*r
        m=(base+p)*.5-d*.431
        stalk(b,[base,m,p-Z*.423,p],[.208,.164,.142,.123],c.leaf[2+j%2],6)
        blade(b,m,d*r*.613+Z*r*.277,Z.cross(d)*r*.224,Z*r*.245,c.leaf[2:5],True)
        if kind=="iris":
            iris(b,p,r*.531,a)
        else:
            lace(b,p,r*(.502+.017*j),a,kind=="daisy")
    b.finish()


def succulent():
    b=Joinery("potagave",c)
    root=pot(b,(0,0,0),4.963,c.sun)
    for j in range(21):
        t=j*2.407
        d=ray(t)
        v=Z.cross(d)
        h=3.711+.364*j
        r=6.651-.306*j
        pt=root+.113*Z
        last=None
        for k,rad in enumerate([.871,1,.891,.562,.037]):
            f=k*.25
            mid=pt+Z*h*f+d*(.38+r*f-.914*sin(f*pi))
            edge=1.023+.357*cos(j)
            ring=b.verts([mid-v*rad*edge-d*.33*rad,mid+d*rad*.189,
                          mid+v*rad*edge-d*.33*rad,mid+d*rad*.683])[::-1]
            if last:
                for i in range(4):
                    b.face([last[i],last[(i+1)%4],ring[(i+1)%4],ring[i]],
                           agave[2+(i%2)+k//2])
            last=ring
        b.face(last,agave[6])
    b.finish()


def fronds(name,mini):
    b=Joinery(name,c)
    r=2.86 if mini else 4.044
    root=pot(b,(0,0,0),r,c.plum if mini else c.ivory)
    for j in range(14 if not mini else 9):
        d=ray(j*2.404)
        s=Z.cross(d)
        h=.27+.192*j
        p=root+(d*(.653-.028*j)+Z*h)*r
        stalk(b,[root,(p+root)*.5-d*.722,p],[.229,.17,.136],c.leaf[2],6)
        direction=d*(1.109+.083*sin(j))+Z*(-.217+.057*j)
        blade(b,p,direction*r,s*r*.54,Z*r*.367,c.leaf[1+j%3:4+j%3],True)
        mid=p+direction*r*.56+Z*r*.515
        b.bend([p,mid,p+direction*r*.934+Z*.261],.098,c.leaf[5],5)
    b.finish()


def seedbed():
    b=Joinery("sprouts",c)
    b.eased((0,0,.529),(11.648,8.741,1.059),.394,c.oak[3])
    for s in (-1,1):
        b.box(s*5.399,0,1.506,.714,8.521,1.821,c.oak[4])
        b.box(0,s*3.895,1.521,10.514,.788,1.848,c.oak[4])
    for i in range(6):
        x,y=(i%3-1)*3.324,(i//3-.5)*3.498
        b.sprig((x,y,.893),1.574,[c.ash,c.teal,c.red][i%3])
    for x in (-3.622,3.677):
        b.box(x,3.119,4.262,.369,.378,6.114,c.oak[5])
        b.front((x,2.981,6.963),(2.329,.337,2.669),.326,c.paper[4])
        b.bore((x,2.878,7.118),(x,2.581,7.118),.62,c.leaf[4],7)
    b.finish()


def conifer():
    b=Joinery("pine",c)
    root=pot(b,(0,0,0),2.381,c.red)
    b.bore(root-Z*.723,root+Z*7.371,.688,c.walnut[3],8,.347)
    for j in range(4):
        mid=root+Z*(1.429+j*1.918)
        h=3.436-.289*j
        r=4.733-.938*j
        base=b.verts(mid+ray(i*tau/16+j*.419)*r*(.811 if i%2 else 1)+Z*(.528 if i%2 else 0)
                     for i in range(16))
        b.face(base[::-1],agave[1])
        half=b.verts(mid+ray(i*tau/16+j*.419)*r*(.466 if i%2 else .539)+Z*h*.432
                     for i in range(16))
        b.connect(base,half,agave[2+j%2])
        q=b.verts([mid+Z*h])[0]
        for i in range(16):
            b.face([half[i],half[(i+1)%16],q],agave[3+i%2])
        for i in range(6):
            d=ray(tau*i/6+j*1.034)
            blade(b,mid+Z*h*.632,d*r*.988-Z*h*.681,Z.cross(d)*r*.322,
                  Z*h*.131,agave[2+j%2:5+j%2],True)
    b.finish()


def orchid():
    b=Joinery("orchidShelf",c)
    p=pot(b,(0,0,0),2.344,c.iris)
    for j in range(7):
        d=ray(2.404*j)
        blade(b,p,d*(4.122-.227*j)+Z*(.243+.437*j),Z.cross(d)*1.278,Z*1.437,
              agave[1+j%3:4+j%3],True)
    for s in (-1,1):
        a=p+Vector((.731*s,.324,3.742))
        t=p+Vector((1.381*s,.187,7.042+.703*s))
        q=t+Vector((1.776*s,-.613,.052))
        b.bend([p,a,t,q,q-Y*.427+X*.428*s],.119,c.leaf[3])
        for pos in (a+Z*.923,t-.498*X*s,q):
            for j in range(5):
                phi=j*tau/5+.261
                u=X*cos(phi)+Z*sin(phi)
                bead(b,pos,u*1.593-Y*.399,.622,[c.iris[5],c.iris[7]],8)
            bead(b,pos-Y*.423,-Y*.619-Z*.735,.449,[c.iris[4],c.plum[4]],8)
            bead(b,pos-Y*.677,-Y*.544,.218,[c.sun[4],c.sun[6]],7)
    b.finish()


def sheaf():
    b=Joinery("wheat",c)
    for j in range(11):
        t=2.407*j
        d=ray(t)
        foot=d*(1.874+.493*cos(j))
        top=d*(1.497+.871*sin(j*.61))+Z*(6.42+1.322*sin(j*1.13))
        b.bend([foot,d*.924+Z*2.917,top],.166,c.oak[5],5)
        axis=Z*.937+d*.311
        for i in range(6):
            v=Z.cross(d)*(.283 if i%2 else -.283)
            bead(b,top+axis*i*.504,axis*1.238+v,.336,[c.sun[2+i%2],c.sun[4+i%2]],6)
        b.bore(top,top+axis*4.096,.142,c.sun[5],5,.063)
    b.lathe((0,0,2.369),[(0,1.741,c.red[1]),(.954,1.688,c.red[3]),(1.438,1.711,c.red[4])],12)
    for j in (-1,1):
        b.bend([(0,-1.644,3.328),(1.419*j,-1.983,3.901),(2.062*j,-1.901,3.613),
                (1.833*j,-1.899,2.899),(0,-1.718,3.184),(1.529*j,-2.243,.517)],
               .221,c.red[3],6)
    b.finish()


for name,kind,mini,ink in [
        ("potrose","rose",False,c.juniper),("potdaisy","daisy",False,c.sky),
        ("potiris","iris",False,c.ivory),("rose","rose",True,c.iris),
        ("daisy","daisy",True,c.teal)]:
    bouquet(name,kind,mini,ink)
fronds("potleaf",False)
fronds("leaf",True)
succulent()
seedbed()
conifer()
sheaf()
orchid()
export(MODELS/"northstar_furnishings"/"florist.glb")
items=[]
for j,name in enumerate(("potleaf","potdaisy","potiris","potrose","potagave")):
    items.append((name,(j-2)*16.412,-12+1.373*cos(j*1.301),0))
for j,name in enumerate(("pine","rose","sprouts","orchidShelf","leaf","daisy","wheat")):
    x=(j-3)*16
    items.extend([("Hutch" if j%3==0 else "Mariner",x,6,0),(name,x,4.781,10.027)])
room_studio(scene,source,studio,c,"florist",items,camera=(14,-133,72),
            focus=(.642,-1.881,10.764),lens=45,wall=47,back=17,depth=59,
            references={"cabinetry":["Mariner","Hutch"]},width=1536,height=811)
