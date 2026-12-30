"""International Falls • a family tackle shop and the angler's workbench."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Rainy River • At the outfitter")
c=HousePaint()

from northstar_outpost import paddle


# Each case occupies the four solid source cells of one 32 px fixture.
# Use the same back panel, brass half-moon pulls and oiled end grain.
def case():
    b=Joinery("Creel",c)
    for x in (-12.,12.):
        for y in (-11.,11.):
            b.lathe((x,y,0),[(0,1.34,c.juniper[0]),(.31,1.41,c.juniper[1]),
                              (1.17,1.72,c.juniper[3]),(1.55,1.88,c.juniper[4])],9)
    b.eased((0,0,1.43),(29.01,27.57,.79),.383,c.juniper[2])
    b.eased((0,0,4.08),(28.72,27.16,4.832),.35,c.juniper[3])
    for i in (-1,1):
        x=6.89*i
        b.front((x,-13.64,4.18),(13.255,.485,4.19),.41,c.juniper[2])
        b.front((x,-13.96,4.19),(12.726,.31,3.818),.31,c.juniper[4])
        b.front((x,-14.153,4.21),(10.922,.21,2.609),.38,c.juniper[3])
        b.relief([(x+2.116*cos(j*pi/12),3.7+1.071*sin(j*pi/12))
                  for j in range(13)],-14.231,.376,c.gold[4])
        b.front((x,-14.623,3.746),(3.475,.158,.491),.21,c.gold[1])
        for s in (-1,1):
            b.bore((x+1.623*s,-14.608,4.108),(x+1.623*s,-14.716,4.108),.132,c.gold[6],8)
        for j in range(6):
            b.box(i*14.368,(j-2.5)*4.211,4.035,.118,4.142,4.118,c.juniper[3+j%2])
    for z,w,d,h,ink in [(6.35,29.41,28.56,.58,c.juniper[2]),(6.63,29.49,28.67,.245,c.gold[4]),
                         (7.01,30.11,29.21,.658,c.oak[3])]:
        b.eased((0,0,z),(w,d,h),.629,ink)
    for j in range(8):
        b.eased((0,(j-3.5)*3.571,7.41),(29.67,3.564,.318),.153,c.oak[4+j%2],n=2)
    b.finish()


def casing(b,x,y,w,h):
    for i in range(9):
        b.eased((x+w*(i-4)/9,y,h/2),(w/9-.035,1.,h),.091,c.juniper[2+i%2],n=1)
    for sign in (-1,1):
        a=x+(w*.5-.779)*sign
        b.eased((a,y-.427,h*.49),(1.861,2.319,h*.98),.21,c.ash[4])
        b.box(a,y-1.65,h*.5,.43,.201,h-.37,c.oak[5])
        for z in (h-1.41,1.38):
            b.bore((a,y-1.656,z),(a,y-1.928,z),.274,c.gold[4],10)
    b.eased((x,y-.37,h),(w+.41,2.726,1.05),.301,c.walnut[3])
    b.eased((x,y-.371,h+.496),(w+.73,2.983,.529),.213,c.oak[4])
    b.front((x,y-1.74,h+.08),(w-.241,.173,.269),.12,c.gold[5])


def rods():
    b=Joinery("BlankRack",c)
    casing(b,0,3.14,28.158,24.771)
    b.eased((0,-3.311,.371),(27.819,5.272,.747),.34,c.walnut[3])
    b.eased((0,-3.311,.814),(27.316,4.924,.359),.17,c.juniper[3])
    b.eased((0,-1.11,15.686),(27.612,3.821,1.191),.173,c.oak[4])
    for i in range(4):
        x=(i-1.5)*6.44
        b.lathe((x,-3.31,.88),[(0.,1.103,c.gold[3]),(.17,1.213,c.gold[5]),(.23,1.018,c.gold[4]),
                              (.307,.925,c.iron[1])],12)
        b.hoop((x,-3.31,1.203),.873,.133,c.gold[4],n=14,sides=5)
        for s in (-1,1):
            b.bore((x+.66*s,-2.93,16.276),(x+.66*s,-4.098,16.276),.189,c.gold[4],7)
        z=9.75+(i%2)*.37
        b.front((x,2.312,z),(4.917,.884,3.072),.363,c.walnut[3],2)
        b.front((x,1.81,z),(4.406,.152,2.62),.184,c.paper[4],2)
        for k in range(i%3+1):
            b.front((x-1.359+.72*k,1.688,z+.427),(.413,.149,.622),.101,c.red[4],2)
        b.box(x,1.677,z-.433,3.14,.149,.19,c.iron[3])
        # Wound spare line in a line of labeled bins behind the cradle.
        for j in range(2):
            ink=[c.sky,c.red,c.sun,c.juniper][(i+j)%4]
            b.lathe((x,8.363,j*2.156),[(0,2.271,c.iron[1]),(.28,2.356,ink[3]),
                    (.411,1.869,ink[4]),(1.816,1.892,c.wool[4+j]),
                    (1.831,2.364,ink[2]),(2.154,2.347,ink[4]),(2.186,.757,ink[5])],13)
        b.bore((x,8.363,4.33),(x,8.363,4.369),.577,c.iron[1],12)
    b.finish()


def supply():
    b=Joinery("LineTins",c)
    b.eased((0,0,.436),(13.322,14.015,.871),.537,c.walnut[3])
    b.eased((0,0,.952),(12.895,13.647,.459),.252,c.oak[4])
    for i,x in enumerate((-2.968,2.968)):
        ink=[c.juniper,c.teal][i]
        y=2.928
        b.lathe((x,y,1.171),[(0,2.517,c.iron[1]),(.36,2.698,ink[4]),(.616,2.512,c.ivory[6]),
                (4.713,2.512,ink[4]),(4.899,2.61,c.ivory[5]),(5.171,2.73,c.iron[2]),
                (5.561,2.715,c.iron[4]),(5.923,2.385,ink[5]),(6.136,1.695,ink[4])],18)
        b.hoop((x,y,7.328),1.752,.142,c.gold[4],Z,16,6)
        b.bend([(x-.821,y,7.24),(x-.728,y,7.832),(x+.728,y,7.832),(x+.824,y,7.24)],
               .175,c.ivory[5])
        for j in range(5):
            b.bore((x-.67+j*.311,y,7.31),(x-.67+j*.311,y,7.372),.127,c.iron[1],6)
        b.front((x,y-2.514,3.89),(3.368,.208,2.418),.351,c.wool[6])
        b.box(x,y-2.629,4.266,2.295,.121,.371,c.red[4])
        b.box(x,y-2.629,3.521,1.562,.12,.198,c.juniper[1])
        b.bend([(x-2.45,y,5.31),(x-3.,y,5.895),(x-2.632,y,7.825),
                (x-1.28,y,8.761),(x+1.28,y,8.761),(x+2.632,y,7.825),
                (x+3.,y,5.895),(x+2.45,y,5.31)],.089,c.iron[5])
        b.bore((x-1.269,y,8.762),(x+1.269,y,8.762),.263,c.ash[4],10)
        for j in range(4):
            y=-4.623+j*1.042
            b.eased((x,y,2.796),(4.78,.724,3.319),.247,c.ivory[5],n=2)
            b.front((x,y-.369,3.57),(4.565,.106,1.127),.129,ink[3])
            b.box(x,y-.435,2.625,2.54,.103,.145,c.gold[3])
    b.front((0,-5.763,1.851),(12.311,.628,1.614),.245,c.juniper[3])
    b.finish()


def pair():
    b=Joinery("Portage",c)
    # Work from the same template as the field station's upright paddles.
    # Each scarf joint and its keel rest in their own felt-lined chocks.
    for sign in (-1,1):
        yaw=-pi*.252
        offset=Matrix.Rotation(yaw,3,'Z')
        base=offset@Vector((sign*4.146,0,1.69))
        first=len(b.points)
        paddle(b,0.,0.,0.,2.179,c.teal if sign==1 else c.red)
        turn=offset@Matrix.Rotation(-pi/2,3,'X')
        for i in range(first,len(b.points)):
            b.points[i]=turn@b.points[i]+base
        for v,w,z in ((-9.911,3.71,.746),(8.991,6.26,1.327)):
            p=base+offset@(Y*v)
            b.eased((p.x,p.y,z*.5),(w,1.92,z),.243,c.walnut[2],turn=offset)
            b.eased((p.x,p.y,z),(w-.08,1.771,.34),.14,c.juniper[5],turn=offset)
            for s in (-1.,1.):
                q=p+offset@X*(w*.5-.217)*s
                b.bore((q.x,q.y,.128),(q.x,q.y,2.069),.213,c.oak[4],8)
                b.bore((q.x,q.y,2.024),(q.x,q.y,2.177),.234,c.gold[4],8)
    b.finish()


def hook(b,x,y,z,ink):
    p=Vector((x,y,z))
    pts=[p,p-Y*.758,p-Y*1.48]
    for j in range(1,10):
        t=pi*j/9
        pts.append(p-Y*1.48+X*.49*(1.-cos(t))-Y*.714*sin(t)+Z*.19*sin(t))
    b.bend(pts,.093,ink[5],6)
    b.bore(pts[-1],p+X*.955-Y*.78,.102,ink[6],6,.007)
    b.bore(pts[-1]+Y*.29,p+X*.714-Y*1.443,.084,ink[4],6,.012)


def spoons(b,x,y,pal,i):
    # The spoon has a dished front and a plated underside. Its split ring
    # and treble sit in the tray well below the lip.
    def pos(s,t,lift=0.):
        l=1.6 if i==1 else 1.819
        q=sin(s*pi)
        return (x+t*(.28+q*1.056),y+(2.*s-1.)*l,
                1.351+.284*cos(2*s*pi)+.36*t*t+.25*s+lift)
    for j in range(9):
        p,q=j/9,(j+1)/9
        for k in range(4):
            u=k*.5-1
            a=[pos(p,u),pos(p,u+.5),pos(q,u+.5),pos(q,u)]
            b.prism(a,(0,0,.105),c.ivory[5] if 3<=j<5 else
                    c.gold[4] if k==0 and i==1 else pal[2+k])
    b.hoop((x,y+2.118,1.884),.483,.106,c.gold[5],Y,11,5)
    b.hoop((x,y-2.058,1.591),.386,.091,c.iron[6],Z,10,5)
    hook(b,x-.252,y-2.175,1.492,c.iron)
    for k in range(3):
        p=pos(.698,(k-1)*.516,.16)
        b.bore(p,Vector(p)+Z*.072,.139,c.ivory[6],8)


def tray():
    b=Joinery("Compartment",c)
    b.eased((0,0,.451),(28.577,26.68,.906),.884,c.teal[1])
    b.eased((0,0,.848),(28.729,26.722,.237),.642,c.gold[4])
    b.eased((0,0,.965),(28.106,26.191,.273),.733,c.iron[1])
    for i in range(4):
        x=(i-1.5)*9.167
        y=(i-1.5)*8.47
        for z,h,ink in ((1.619,1.31,c.teal[3]),(2.32,.188,c.teal[5])):
            b.eased((x,0,z),(.617,26.153,h),.204,ink,n=2)
            b.eased((0,y,z+.023),(27.713,.577,h),.227,ink,n=2)
    for i,pal in enumerate((c.sun,c.red,c.teal)):
        x=(i-1)*9.167
        for s in (-1,1):
            for k in range(2):
                a=x+s*1.82
                v=8.216+(k-.5)*3.715
                b.lathe((a,v,1.079),[(0.,1.041,c.iron[1]),(.311,1.479,pal[3]),(.912,1.494,pal[4]),
                        (1.229,1.293,c.ivory[6]),(1.47,.768,pal[5]),(1.611,.273,pal[6])],11)
        for j in (-1,1):
            y=-8.469+j*.434
            a=x+1.68*j
            b.hoop((a,y+2.263,2.154),.513,.101,c.iron[6],Z,12,6)
            b.lathe((a,y,2.169),[(-1.73,.271,c.gold[2]),(-.85,1.14,pal[3]),
                    (-.48,1.18,c.ivory[5]),(.55,.974,c.ivory[6]),(1.93,.323,pal[4])],12,Y)
            b.hoop((a,y-1.881,2.137),.369,.114,c.iron[5],Z,11,5)
        for j in (-1.,1.):
            spoons(b,x+j*1.877,.936,pal,i)
    for x in (-9.17,9.17):
        b.front((x,-13.432,1.504),(2.681,.538,1.966),.247,c.gold[3])
        b.front((x,-13.798,1.515),(1.429,.34,.872),.166,c.iron[1])
    b.finish()


def parcel(b,x,case,accent,detail):
    # Paper sleeve over a brass display cup, with a scalloped window.
    b.eased((x,-6.01,1.126),(5.76,5.78,1.587),.512,c.wool[3])
    b.eased((x,-6.01,1.931),(5.84,5.826,.399),.327,case[3])
    b.hoop((x,-6.01,2.129),1.86,.247,c.gold[4],Z,16,6)
    b.lathe((x,-6.01,3.69),[(-1.846,.61,c.ivory[3]),(-1.39,1.604,c.ivory[4]),
             (-.896,1.917,c.ivory[5]),(-.221,2.131,c.ivory[6]),(-.15,2.188,c.iron[1]),
             (.179,2.174,c.iron[2]),(.277,2.12,case[2]),(.871,1.951,case[3]),
             (1.416,1.613,case[4]),(1.917,.933,case[5]),(2.071,.446,case[6])],18)
    b.bore((x,-7.947,3.697),(x,-8.286,3.697),.877,c.iron[1],14)
    b.bore((x,-8.26,3.697),(x,-8.401,3.697),.648,c.ivory[6],14)
    for s in (-1,1):
        d=Vector((s*.84,-.974,.512))
        p=Vector((x,-6.01,3.69))
        b.bend([p+q.normalized()*2.108 for q in
                (d,d+Z*.53,d+Z*1.126+Y*.442,d+Z*1.28+Y*1.563)],.24,accent[4],7)
    for i in range(detail):
        b.bore((x+(i-.5*(detail-1))*.813,-8.966,1.206),
               (x+(i-.5*(detail-1))*.813,-9.056,1.206),.218,c.gold[5],8)


def checkout():
    b=Joinery("Order",c)
    b.eased((0,-5.659,.215),(28.043,9.78,.433),.728,c.juniper[2])
    b.eased((0,-5.661,.43),(27.526,9.316,.22),.74,c.juniper[4])
    parcel(b,-10.341,c.sky,c.red,2)
    parcel(b,10.341,c.teal,c.gold,3)
    # Escape rope bound with two bands, one loose end and a stopper knot.
    for i in range(6):
        b.hoop((0,-5.698,.843+i*.462),2.98-.044*i,.29,c.ash[4+i%2],Z,18,7)
    for sign in (-1,1):
        x=sign*2.705
        b.eased((x,-5.672,2.182),(1.226,1.234,3.524),.382,c.red[3])
        b.box(x,-5.656,3.941,1.23,.339,.07,c.gold[5])
    b.bend([(-1.201,-8.139,3.187),(-2.092,-8.541,2.207),(-2.031,-9.467,1.257),
            (-1.479,-9.87,.849),(.611,-9.914,.806)],.27,c.ash[5])
    b.bore((-.655,-9.885,.84),(.081,-9.885,.84),.457,c.oak[4],10)
    for x,h,pal in [(-5.532,6.044,c.sun),(5.47,5.167,c.sky)]:
        y=-5.937
        b.lathe((x,y,.518),[(0,1.331,c.ivory[3]),(.266,1.522,c.ivory[5]),
                (.554,1.577,pal[3]),(.62,1.578,c.ivory[5]),(.67*h,1.555,pal[4]),
                (.742*h,1.497,pal[5]),(.84*h,1.056,c.ivory[5]),(.86*h,.827,c.iron[2]),
                (.906*h,.801,c.gold[4]),(h,.656,pal[3])],12)
        b.front((x,y-1.452,h*.419+.53),(1.827,.272,1.812),.263,c.ivory[6])
        b.box(x,y-1.602,h*.419+.526,1.331,.114,.321,pal[3])
        b.box(x,y-1.611,h*.419+.521,.319,.109,1.317,pal[3])
        b.eased((x,y-.434,h+.72),(1.762,2.58,.895),.293,pal[3])
        b.bore((x,y-1.712,h+.715),(x,y-1.971,h+.715),.331,c.iron[2],8)
    # A receipt on the ledger, with the pencil lying beside it.
    b.folio((-6.226,-12.109,.002),8.726,2.692,.765,c.plum,-.043)
    for j in range(2):
        x,y=-6.31+j*.494,-12.058
        angle=-.03+.124*j
        b.box(x,y,.811+j*.088,6.236,2.108,.086,c.paper[4+j],angle)
    for i in range(3):
        p=Vector((x,y,0))+ray(angle+pi/2)*(.54-i*.491)
        for dx,w in [(-.817,2.467+i*.341),(2.071,.844)]:
            q=p+ray(angle)*dx
            b.box(q.x,q.y,.974,w,.131,.055,c.iron[3] if i!=2 else c.plum[3],angle)
    b.bore((1.638,-12.278,.231),(9.766,-11.912,.231),.217,c.sun[4],7)
    b.bore((1.643,-12.278,.231),(.882,-12.312,.231),.218,c.oak[6],7,.042)
    b.finish()


for make in (case,rods,supply,pair,tray,checkout):
    make()
export(MODELS/"northstar_furnishings"/"castworks.glb")

parts=[("Creel",x,y,0) for x,y in [(-32,15),(0,15),(32,15),(-21,-17),(16,-17)]]
z=7.569
parts.extend([("BlankRack",-32,15,z),("nets",-6.93,17,z,0,1.018),
              ("LineTins",7.46,11.66,z),("Portage",32,15,z),("Compartment",-21,-17,z),
              ("Order",16,-17,z),("reel",9.042,-10.1,z,.19,1.053),
              ("reel",22.961,-10.1,z,-.23,1.018)])
grips=["Cane","Glass","Lacquer","Glass"]
for i,(tag,scale) in enumerate(zip(grips,[.236,.253,.262,.229])):
    x=-32+(i-1.5)*6.44
    y=15-3.31
    h=z+1.164+17.83*scale
    parts.extend([(tag,x,y,h,0,scale),(tag+"Tip",x,y,h+14.60*scale,0,scale)])
    if i:
        parts.append(("Crank",x-4.63*scale,y-5.42*scale,h-4.3*scale,0,scale))
room_studio(scene,source,studio,c,"castworks",parts,
            camera=(19,-121,97),focus=(0,0,12.1),lens=49,back=32,depth=88,
            wall=51,width=1544,height=1006,samples=16,
            references={"outfitter":["nets","reel"],
                        "shorecast":["Cane","CaneTip","Glass","GlassTip","Lacquer","LacquerTip","Crank"]})
