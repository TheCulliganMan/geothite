"""Brainerd’s windowsill garden, lemonade special and floating herb bed."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Rippletops")
c=HousePaint()
from northstar_art import blade
from northstar_camp import table


def bay():
    b=Joinery("Bay",c)
    table(b,30.833,30.661,7.469,c.juniper,c.oak,False)
    for i in (-1,1):
        for j in (-1,1):
            x,y=14.633*i,14.389*j
            b.bore((x,y,7.28),(x,y,9.07),.443,c.gold[4],9)
            bead(b,Vector((x,y,8.666)),Z*1.19,.671,c.oak[4:6],8)
        b.eased((14.657*i,0,8.235),(.661,28.563,1.184),.242,c.juniper[4])
    b.eased((0,14.609,8.235),(29.295,.73,1.182),.242,c.juniper[4])
    b.bore((-.426,14.51,8.671),(-.426,14.51,23.047),.293,c.oak[3],8)
    for i in range(8):
        a=.317+i*.97
        p=Vector((-.426,14.51,9.361+1.543*i))
        blade(b,p,Vector((3.714*cos(a),-.961,.939+1.914*sin(a))),
              Vector((-.916*sin(a),.086,.726*cos(a))),-Y*.54,c.leaf[1+i%2:4+i%2],True)
    b.finish()


def preserves():
    b=Joinery("Berries",c)
    b.lathe((0,0,0),[(0,3.392,c.teal[1]),(.446,3.948,c.teal[4]),(.771,4.072,c.teal[5]),
                   (1.034,3.933,c.plum[2]),(7.927,3.943,c.plum[2]),(8.894,3.617,c.plum[3]),
                   (9.552,3.41,c.teal[6]),(9.976,3.711,c.iron[4])],21)
    for j in range(5):
        for i in range(11):
            a=(i+.47*j)*tau/11
            p=ray(a)*3.603+Z*(.684+j*1.582+.087*sin(i))
            bead(b,p,Z*1.986,1.093,c.plum[1+(i+j)%2:4+(i+j)%2:2],8)
    for j in (1.219,8.343,9.147):
        b.hoop((0,0,j),4.328 if j<9 else 3.512,.168,c.ivory[5] if j<9 else c.teal[5])
    # Three small dents in the lid. Their grooves are part of the lid
    # profile, including the turned edge.
    b.lathe((0,0,9.641),[(0,3.962,c.gold[2]),(.614,4.04,c.gold[4]),
                            (.696,3.903,c.gold[6]),(.712,3.508,c.gold[3])],24)
    b.hoop((0,0,10.53),3.769,.191,c.gold[5],Z,24,6)
    def lid(q):
        dips=[(1.051,-.885),(-.871,-.414),(.342,1.228)]
        d=min((q.x-x)**2+(q.y-y)**2 for x,y in dips)
        return q+Z*(10.604-.248*max(0.,1.-d/.947)**2)
    last=b.verts([lid(Vector())])
    for i in range(1,10):
        ring=b.verts(lid(ray(tau*j/32)*i*.406) for j in range(32))
        if i==1:
            for j,k in zip(ring[-1:]+ring[:-1],ring):
                b.face([last[0],j,k],c.gold[4])
        else:
            b.connect(ring,last,c.gold[4])
        last=ring
    b.front((0,-4.536,4.987),(6.593,.368,5.421),.631,c.oak[3])
    b.front((0,-4.732,4.987),(6.264,.101,5.117),.714,c.paper[5])
    # The maker’s mark depicts Pipboom with its copper bib and crest.
    for i in range(5):
        a=i*.399-.483
        b.bore((.619,-4.844,5.348),(.719+1.245*cos(a),-4.844,5.461+1.542*sin(a)),.312,
               c.walnut[2+i%2],7,.441)
    b.bore((-.027,-4.805,4.763),(-.027,-5.034,4.763),1.632,c.sun[5],16)
    b.bore((-1.124,-4.815,5.841),(-1.124,-5.148,5.841),1.167,c.sun[5],16)
    b.bore((-1.438,-5.117,5.913),(-1.438,-5.253,5.913),.348,c.iron[0],9)
    b.bore((-1.581,-5.226,6.041),(-1.581,-5.283,6.041),.128,c.paper[6],8)
    b.bore((-1.064,-5.031,4.14),(-1.064,-5.229,4.14),1.027,c.red[2],14)
    b.relief([(-2.093,5.873),(-2.762,5.376),(-1.904,5.446)],-5.035,.198,c.oak[2])
    b.bend([(-1.026,-4.95,6.613),(-.734,-4.95,7.124),(-.254,-4.963,7.293)],.213,c.walnut[2])
    for x in (-1.269,.032):
        b.box(x,-4.955,2.87,.776,.318,.207,c.walnut[2])
    b.finish()


def reedraft(b):
    # The little ceramic planter straddles the planting bed. The stems
    # hanging through its roots make a shady pocket for the living Jiglet.
    def q(x,y,z):
        return Vector((x-4.965,y-1.516,z+17.426))
    for x,y,r in ((-2.758,1.78,3.252),(1.718,-1.426,3.889)):
        p=q(x,y,1.315)
        b.lathe(p,[(0,r*.642,c.leaf[0]),(.911,r*.914,c.leaf[1]),(1.821,r,c.leaf[2]),
                   (2.656,r,c.sun[4]),(4.274,.905*r,c.sun[5]),(5.14,r*.719,c.sun[6]),
                   (5.686,.4*r,c.sun[6])],15)
        for s in (-1,1):
            b.bend([p+X*(r*.462*s)+Z*2.307,p+X*(r*.895*s)+Z*2.563-Y*.822,
                    p+X*(r*1.196*s)+Z*1.772-Y*1.911,p+X*(r*1.248*s)-Z*.814-Y*2.648],
                   .884,c.leaf[1],9)
            for j in (-1,0,1):
                base=p+X*(r*1.251*s)-Z*.919-Y*2.653
                bead(b,base+X*j*.445,Vector((.645*s+.624*j,-2.173,.173)),.588,c.sun[4:6],8)
    for i in range(7):
        a=i*tau/7
        blade(b,q(1.753,-1.424,7.083),ray(a)*3.872-Z*1.98,
              ray(a+pi/2)*1.651,Z*.773,c.leaf[1:4],True)
    for sign in (-1,1):
        p=q(1.669+sign*1.441,-5.04,4.87)
        bead(b,p-Z*.971,Z*2.115,.779,c.ivory[5:7],10)
        bead(b,p-Z*.803-Y*.407,Z*1.812,.572,c.iron[0:2],10)
        bead(b,p-Y*.841+X*.145+Z*.151,Z*.566,.198,c.paper[5:7],7)
        st=q(-1.742+sign*2.683,sign*(-1.56),6.891)
        tip=st+Vector((sign*4.03,-1.097,5.378))
        b.bend([st,st+Z*3.572,st+Z*5.476+X*sign,st+Z*6.149+X*sign*2.014,tip],.284,c.leaf[1],7)
        for i in range(6):
            u=ray(i*tau/6)
            bead(b,tip+u*.621,-Z*1.262+u*.484,.445,c.sun[4:6],7)
        bead(b,tip,-Z*1.786,.664,c.sun[5:7],8)
    b.bend([q(1.157,-5.272,4.067),q(1.639,-5.368,3.768),q(2.281,-5.279,4.061)],.122,c.iron[0])
    for x in (-6.2,-1.2,3.67):
        pts=[q(x+.543*sin(i*1.173+x),2.98+.248*cos(i+x),1.521-1.13*i) for i in range(7)]
        b.bend(pts,.183,c.leaf[2],6)
        for i in (2,3,5):
            b.bore(pts[i],pts[i]+Vector((1.143*sin(x+i),.581,-1.569)),.146,c.leaf[3],6,.038)


def hydroponics():
    b=Joinery("Herbs",c)
    table(b,31.726,31.643,5.237,c.juniper,c.ash,False)
    b.eased((0,0,5.331),(30.932,30.731,.614),.68,c.teal[3])
    for i in (-1,1):
        for j in (-1,1):
            b.bore((i*14.742,j*14.742,5.016),(i*14.742,j*14.742,17.62),.663,c.juniper[2],9)
            b.bore((i*14.742,j*14.742,16.18),(i*14.742,j*14.742,17.611),.827,c.gold[4],9)
        b.eased((0,i*14.86,16.977),(30.053,1.069,1.492),.354,c.juniper[3])
        b.eased((i*14.86,0,16.977),(1.057,30.011,1.492),.313,c.juniper[3])
        b.box(0,i*15.435,17.282,29.504,.084,.227,c.gold[5])
    for i in range(47):
        p=ray(i*2.401)*((i*.6783)%1)*13.893+Z*5.447
        bead(b,p,Z*(.641+.354*(i%3)),.81+(i%5)*.226,c.ash[2+i%3:4+i%3],6)
    for i in range(5):
        x=-11.811+5.873*i
        b.eased((x,9.748,17.14),(5.681,9.43,.976),.243,c.oak[4+i%2])
    b.eased((-5.833,-2.662,17.118),(17.878,14.607,.876),.533,c.leaf[2])
    for i,x in enumerate((-10.,-1.851,7.494)):
        b.sprig((x,9.75,17.579),3.042,c.teal if i==1 else c.oak)
        b.bore((x,9.75,17.421),(x,9.75,14.05),2.543,c.walnut[2],9,1.742)
        for j in range(4):
            p=Vector((x+1.271*cos(j*1.588),9.749+1.538*sin(j*1.588),14.119))
            b.bend([p,p-Z*1.646+X*.437,p-Y*.627-Z*3.217,p+X*.619-Y*.315-Z*5],.155,c.wool[4],5)
    reedraft(b)
    b.finish()

def rail():
    b=Joinery("KettleRail",c)
    b.eased((0,14.26,29.188),(31.476,3.474,1.404),.636,c.walnut[3])
    b.eased((0,11.54,30.083),(31.674,8.881,1.19),.564,c.oak[4])
    for i in range(9):
        x=(i-4)*3.372
        b.front((x,14.973,14.621),(3.461,1.968,28.432),.163,c.teal[3+i%2])
        b.box(x,13.831,14.671,.274,.293,28.115,c.teal[5])
    for i,x in enumerate((-12.51,-7.188,-1.423)):
        jars(b,x,11.81,30.678,4.294+i*.718,2.146+i*.159,(c.red,c.juniper,c.teal)[i])
    p=Vector((8.428,11.482,30.672))
    b.lathe(p,[(0,3.28,c.iron[1]),(.964,3.749,c.red[2]),(2.323,3.882,c.red[4]),
                  (3.274,3.461,c.red[4]),(4.683,2.531,c.red[5]),(4.872,2.396,c.iron[3]),
                  (5.173,2.438,c.iron[6]),(5.809,.588,c.iron[5]),(6.443,.849,c.walnut[1])])
    b.bend([p+Vector((x,.213,h)) for x,h in ((-3.022,2.7),(-4.278,4.913),(-3.677,7.982),
            (-1.914,9.626),(1.914,9.626),(3.677,7.982),(4.288,4.913),(3.022,2.7))],.427,c.iron[2],7)
    b.bore(p+X*2.682+Z*2.236,p+X*6.079+Z*5.176,.982,c.iron[5],9,.683)
    b.bore(p-X*1.914+Z*9.626,p+X*1.914+Z*9.626,.729,c.walnut[3],9)
    b.finish()


def lemonade():
    b=Joinery("Cherries",c)
    b.eased((0,.294,.369),(14.727,14.622,.738),1.644,c.juniper[2])
    b.eased((0,.294,.739),(14.517,14.371,.417),1.616,c.teal[4])
    b.eased((0,.294,.944),(13.931,13.688,.276),1.544,c.wool[5])
    for s in (-1,1):
        p=Vector((3.399*s,.068+1.126*s,1.081))
        b.lathe(p,[(0,2.163,c.teal[4]),(.245,2.332,c.teal[6]),(.743,2.251,c.sky[7]),
                   (1.419,2.361,c.sun[3]),(5.892,2.852,c.sun[5]),(6.15,2.934,c.sun[6]),
                   (6.544,2.947,c.teal[6]),(6.727,2.872,c.ivory[6]),(6.728,2.643,c.teal[7]),
                   (6.109,2.588,c.teal[6]),(6.043,2.536,c.sun[5])],18)
        # A flash down the side, ice, paper straw, and one dark cherry each.
        b.bore(p+Vector((-1.169,-2.034,1.443)),p+Vector((-1.459,-2.458,5.769)),.143,c.ivory[6],6)
        for i in range(3):
            a=i*2.417-.491
            b.eased(p+ray(a)*1.316+Z*6.203,(1.647,1.516,1.239),.308,c.sky[7],
                    turn=Matrix.Rotation(a,3,'Z')@Matrix.Rotation(.367,3,'X'))
        base=p+Vector((1.128*s,1.187,5.187))
        straw=Vector((.421*s,.291,1.126))
        for i in range(5):
            b.bore(base+i*straw,base+(i+1)*straw,.261,c.ivory[6] if i%2 else c.teal[4],9)
        b.bore(base+5*straw,base+5.023*straw,.151,c.teal[2],9)
        fruit=p+Vector((-1.179*s,-1.176,6.523))
        bead(b,fruit,Z*2.417,1.193,c.plum[1:5:2],11)
        bead(b,fruit+Vector((-.591,-.973,1.33)),Z*.681,.198,c.plum[5:7],7)
        stem=fruit+Z*2.068
        b.bend([stem,stem+Z*1.132-X*.126*s,stem+Z*2.203+X*.217*s,stem+Z*3.121+X*1.113*s],
               .141,c.walnut[2],6)
        blade(b,stem+Z*2.411+X*.486*s,Vector((2.381*s,-.331,.883)),
              Y*.681,Z*.326,c.leaf[2:5],True)
        lemon=p+Vector((.54*s,-2.454,6.981))
        normal=Vector((.328*s,-.922,.473)).normalized()
        b.bore(lemon-normal*.136,lemon+normal*.157,1.457,c.sun[4],16)
        b.bore(lemon+normal*.135,lemon+normal*.199,1.338,c.ivory[5],16)
        t=Z.rotation_difference(normal)
        for j in range(7):
            loop=[lemon+normal*.193+t@ray(a*tau/7)*r
                  for a,r in [(j+.5,.274),(j+.069,1.206),(j+.5,1.206),(j+.931,1.206)]]
            b.prism(loop,normal*.069,c.sun[5])
    b.finish()


def runner():
    b=Joinery("Brunch",c)
    table(b,31.323,30.977,9.125,c.walnut,c.oak,False)
    # Woven gingham on the bias, hemmed down the two opposite sides.
    def point(i,j):
        a=i*1.434
        return Vector((a,j*1.482,9.314+.039*cos(a*3.91)))
    for j in range(-10,10):
        for i in range(-7,7):
            ink=(c.paper[5],c.red[6],c.red[3])[i%2+j%2]
            b.panel([point(i,j),point(i+1,j),point(i+1,j+1),point(i,j+1)],ink)
    for sign in (-1,1):
        b.bore(point(7*sign,-10),point(7*sign,10),.125,c.red[4],7)
        for i in range(-7,7):
            a=point(i,10*sign)
            d=point(i+1,10*sign)
            f=Vector((0,sign*.845,-.398))
            g=f+Vector((0,sign*.163,-2.327+.156*sin(i*1.613)))
            ink=c.red[6] if i%2 else c.red[3]
            b.panel([a,a+f,d+f,d][::-sign],ink)
            b.panel([a+f,a+g,d+g,d+f][::-sign],ink)
            for j in range(3):
                p=a.lerp(d,(j+.5)/3)+g
                b.bore(p,p-Z*.846,.097,c.wool[5],6)
    b.finish()


bay()
preserves()
hydroponics()
rail()
lemonade()
runner()
export(MODELS/"northstar_furnishings"/"rippletops.glb")
parts=[("Bay",-34.03,14,0),("potrose",-41.74,17.38,7.469,0,.91),("potdaisy",-27.91,19.83,7.469,0,1.14),
       ("potleaf",-30.23,6.318,7.469,0,.756),("Herbs",-.482,13.996,0),
       ("Range",25.93,18.419,0,0,.986),("Washstand",41.76,18.419,0,0,.986),
       ("KettleRail",33.85,14,0),("Brunch",26.191,-18.076,0),
       ("toast",20.199,-13.582,9.324,.218,1.015),("waffle",31.861,-22.787,9.324,.29,.937),
       ("cup",18.281,-25.692,9.324,0,.746),("teapot",33.865,-10.798,9.324,0,.792),
       ("sideboard",-34.163,-14.128,0),("Berries",-34.163,-14.128,10.069),
       ("TillStand",-11.737,-14.128,0),("Cherries",-11.737,-14.128,10.293)]
room_studio(scene,source,studio,c,"rippletops",parts,
            camera=(12,-115,99),focus=(0,-2.8,12.81),lens=44,back=30,depth=85,
            wall=58,width=1544,height=1016,samples=16,
            references={"florist":["potrose","potdaisy","potleaf"],"kitchen":["Range","Washstand"],
                        "bakery":["toast"],"pantry":["waffle"],"stoneware":["cup","teapot"],
                        "cabinetry":["sideboard"],"checkout":["TillStand"]})
