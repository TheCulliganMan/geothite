"""A blueberry lattice pie, festival layer cake and crockery for Minnesota kitchens."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The bakery")
c=HousePaint()

from northstar_art import ramp, blade

crust=ramp("Baked","7d2e13 a44313 bd5f19 db7a24 ee9941 f9be68 ffce7d ffebae",.67)
berry=ramp("Wild blueberry","191027 261335 391c47 432462 533782 745bac 9289ce bdd4f1",.29)


def plate(b,r,ink):
    b.lathe((0,0,0),[(0,r*.639,ink[2]),(.167,r*.72,ink[3]),(.546,r*.961,ink[3]),
            (.713,r,ink[4]),(.841,r*.961,ink[5]),(.892,r*.909,c.ivory[5]),
            (.729,r*.871,c.ivory[4]),(.49,r*.707,c.ivory[5])],22)


def pie():
    b=Joinery("pie",c)
    plate(b,5.784,c.plum)
    b.lathe((0,0,.473),[(0,3.694,c.iron[3]),(.298,3.971,c.iron[4]),
            (2.091,4.866,c.iron[5]),(2.294,4.919,c.iron[3]),(2.316,4.616,c.iron[5]),
            (2.407,4.632,crust[3]),(2.738,4.186,crust[5]),(2.382,4.036,berry[1])],27)
    for i in range(18):
        d=ray(tau*i/18)
        bead(b,d*4.435+Z*2.668,d*.32+Z*.777,.791,[crust[3],crust[5]],8)
    for j in range(28):
        p=ray(j*2.4)*.641*(j**.5)+Z*2.779
        bead(b,p,Z*.818,.622,[berry[1],berry[2+j%2]],7)
    for i in (-2,-1,0,1,2):
        u=1.626*i
        h=(4.472**2-u**2)**.5
        for layer in (0,1):
            axis=[X,Y][layer]
            v=[Y,X][layer]
            for j in range(8):
                a=-h+j*h*.25
                z=3.232+.409*(1-((a+h*.125)/h)**2)+layer*.243
                p=axis*(a+h*.125)+v*u+Z*z
                b.eased(p,(h*.269,.689,.314),.099,crust[4+layer],n=1,
                        turn=Matrix.Rotation(pi*.5*layer,3,"Z") @
                             Matrix.Rotation(.821*(a+h*.125)/h**2,3,"Y"))
    b.finish()


def layer_cake():
    b=Joinery("layer",c)
    plate(b,5.582,c.teal)
    b.lathe((0,0,.49),[(0,4.283,crust[1]),(1.693,4.364,crust[4]),(2.023,4.294,c.wool[5]),
            (2.331,4.478,c.plum[3]),(2.645,4.411,c.wool[5]),(4.488,4.355,crust[5]),
            (4.617,4.572,c.ivory[3]),(5.167,4.577,c.ivory[5]),(5.369,4.364,c.ivory[6])],24)
    for i in range(16):
        d=ray(tau*i/16)
        bead(b,d*3.91+Z*5.824,Z*.677,.542,[c.ivory[5],c.ivory[7]],8)
        if not i%2:
            bead(b,d*3.915+Z*6.238,Z*.91,.441,[c.red[2],c.plum[4]],8)
        if i%3:
            bead(b,d*4.371+Z*5.159,-Z*(.723+.284*cos(i*3.1)),.386,[c.ivory[5],c.ivory[4]],7)
    for j in range(3):
        t=(j-1)*2.047
        y=.452 if j%2 else -.377
        b.bore((t,y,5.8),(t,y,9.464),.305,[c.sky,c.plum,c.teal][j][4],10)
        for k in range(3):
            z=6.512+.773*k
            b.bore((t,y,z),(t,y,z+.21),.334,c.ivory[6],10)
        b.bore((t,y,9.42),(t,y,9.947),.066,c.walnut[1],6)
        bead(b,Vector((t,y,9.719)),X*.229+Z*1.482,.391,[c.lit,c.cream],9)
    b.finish()


def waffles():
    b=Joinery("waffle",c)
    plate(b,5.481,c.juniper)
    for k,a in enumerate([-.134,.08]):
        h=.469+1.183*k
        rot=Matrix.Rotation(a,3,"Z")
        b.eased((0,0,h+.546),(7.483,7.632,1.051),.728,crust[3+k],turn=rot)
        for j in range(6):
            x=1.341*(j-2.5)
            for i in (0,1):
                p=rot@(Y*x if i else X*x)
                b.eased(p+Z*(h+1.118),(.418,6.934,.672),.174,crust[4+k],n=2,
                        turn=rot@Matrix.Rotation(pi*.5*i,3,"Z"))
    b.eased((.314,.117,3.478),(2.756,2.222,.901),.248,c.sun[6],turn=Matrix.Rotation(.324,3,"Z"))
    for x in (-1.777,2.162):
        b.bend([(x,1.451,3.163),(x-.227,.054,3.188),(x+.327,-2.341,3.171),
                (x+.218,-3.622,2.942),(x,-3.73,2.122)],.207,crust[1],7)
    b.finish()


def bread():
    b=Joinery("bread",c)
    b.eased((0,0,.41),(11.316,8.672,.813),1.161,c.oak[4])
    for i in range(4):
        b.box(0,(i-1.5)*1.824,.816,10.782,.043,.028,c.ash[3])
    b.lathe((0,.964,.837),[(0,2.962,crust[2]),(.781,3.651,crust[3]),
            (1.991,3.684,crust[4]),(2.896,3.054,crust[4]),(3.731,2.082,crust[5]),
            (4.037,1.278,crust[5])],19)
    for j in (-1,0,1):
        for edge,ink in [(.147,crust[6]),(-.106,crust[3])]:
            pts=[]
            for k in range(-4,5):
                t=(.596-.093*abs(j))*k
                p=ray(-.963)*t+ray(pi*.5-.963)*(1.414*j+edge)
                r=p.length
                z=4.874-.379*max(0,min(r,2.082)-1.278)-.854*max(0,r-2.082)
                pts.append(p+Y*.964+Z*(z+.028))
            stalk(b,pts,[.029,.11,.161,.164,.166,.164,.161,.11,.029],ink,8)
    b.eased((-.253,-3.096,1.761),(9.378,2.269,1.828),.941,crust[4])
    for i in range(-2,3):
        b.bend([(i*1.492-.219,-4.012,2.571),(i*1.492,-3.062,2.706),
                (i*1.492+.319,-2.217,2.574)],.142,crust[6],6)
    b.finish()


def apples(label,crate):
    b=Joinery(label,c)
    if not crate:
        b.lathe((0,0,0),[(0,2.248,c.teal[2]),(.44,2.524,c.teal[3]),(.788,2.413,c.teal[4]),
                (1.237,3.693,c.teal[3]),(2.361,4.581,c.teal[4]),(3.141,4.852,c.ivory[5]),
                (3.661,4.919,c.teal[5]),(3.756,4.574,c.ivory[6]),(2.186,3.797,c.teal[3])],19)
    else:
        b.eased((0,0,.439),(11.918,10.141,.873),.426,c.ash[3])
        for d in (-1,1):
            for s in (-1,1):
                b.box(5.291*d,4.437*s,2.284,.855,.867,4.492,c.walnut[3])
            for j in range(3):
                b.box(0,d*4.934,1.592+j*1.21,11.863,.485,1.023,c.oak[4-j%2])
                b.box(d*5.87,0,1.592+j*1.21,.371,9.826,1.023,c.oak[3+j%2])
    for j in range(9):
        d=ray(j*tau/(6 if j<6 else 3))
        p=d*(2.961 if j<6 else 1.673)+Z*(2.679 if j<6 else 4.778)
        ink=[c.plum,c.red,c.leaf,c.red,c.sun][(j*7+int(crate))%5]
        b.lathe(p,[(0,.781,ink[2]),(.441,1.117,ink[3]),(1.271,1.583,ink[3]),
                   (2.114,1.482,ink[4]),(2.648,1.028,ink[4]),(2.784,.625,ink[5]),
                   (2.542,.165,ink[3])],12)
        t=p+Z*2.437
        b.bore(t,t+d*.226+Z*.967,.146,c.walnut[2],6,.127)
        blade(b,t+Z*.526,d*1.29+Z*.375,Z.cross(d)*.516,Z*.216,c.leaf[2:5],True)
    b.finish()


def stores():
    b=Joinery("pickles",c)
    for x,y,h,ink in [(-2.591,1.467,7.814,c.juniper),(2.397,1.546,7.312,c.leaf),
                      (0,-2.721,6.286,c.sky)]:
        jars(b,x,y,0,h,2.459,ink)
        b.eased((x,y,h*1.039),(3.916,3.916,.446),1.873,c.red[3])
        b.bore((x,y,h*1.047),(x,y,h*1.108),.978,c.ivory[5],12)
        for j in (-1,1):
            m=Vector((x+1.789*j,y-1.403,h*.194))
            bead(b,m,Vector((.146*j,.078,h*.486)),.421,c.leaf[3:5],8)
    b.finish()
    b=Joinery("farmCups",c)
    b.eased((0,0,.396),(11.807,9.678,.779),.643,c.oak[4])
    for j in range(2):
        cup(b,(j-.5)*4.467,1.911,.799,[c.teal,c.plum][j],1.225,2*j-1,False)
    for i in range(3):
        b.lathe((0,-1.893,.792+i*.416),[(0,2.002,c.sky[3]),(.624,3.394,c.teal[4]),
                (.89,3.296,c.ivory[5]),(.921,2.962,c.teal[4]),(.53,2.089,c.ivory[5])],15)
    b.finish()
    b=Joinery("farmPail",c)
    b.lathe((0,0,0),[(0,3.282,c.iron[3]),(.568,3.741,c.iron[5]),(.726,3.41,c.iron[3]),
            (6.533,4.389,c.sky[4]),(6.89,4.736,c.iron[4]),(7.242,4.626,c.iron[6]),
            (7.283,4.334,c.iron[7]),(6.583,4.086,c.iron[3]),(4.891,3.891,c.sky[2])],19)
    b.bend([(4.489*cos(i*pi/16),2.357*sin(i*pi/16),6.267+4.272*sin(i*pi/16))
            for i in range(17)],.196,c.iron[2])
    b.bore((-1.773,2.233,10.488),(1.773,2.233,10.488),.473,c.walnut[3],8)
    b.finish()
    b=Joinery("flourBin",c)
    b.eased((0,0,.761),(14.914,14.311,1.436),.421,c.walnut[3])
    for j in range(9):
        a=tau*j/9
        p=ray(a)*5.761
        b.eased(p+Z*6.311,(1.226,4.611,11.719),.278,c.ash[3+j%2],
                turn=Matrix.Rotation(a,3,"Z"))
    for z in (1.184,9.819):
        b.lathe((0,0,z),[(0,6.803,c.iron[2]),(.244,6.854,c.iron[3]),
                (1.031,6.841,c.iron[4]),(1.217,6.714,c.iron[5])],18)
    b.front((0,-6.471,5.844),(7.432,.438,5.867),.532,c.paper[4])
    for j in range(3):
        b.box(0,-6.736,6.862-j*1.251,4.384+1.147*cos(j*2.067),.158,.437,c.walnut[2])
    b.lathe((0,0,11.957),[(0,5.689,c.ivory[3]),(.364,5.537,c.wool[5]),
            (1.169,4.135,c.wool[6]),(1.707,1.64,c.wool[6])],18)
    b.bore((.449,0,13.318),(4.961,1.851,17.981),.522,c.oak[4],8)
    b.bore((.923,.149,13.618),(-2.458,-.417,12.816),1.511,c.iron[5],12,1.979)
    b.finish()


pie()
layer_cake()
waffles()
bread()
apples("fruit",False)
apples("farmApples",True)
stores()
export(MODELS/"northstar_furnishings"/"pantry.glb")
items=[("flourBin",-32,-12,0)]
for i,name in enumerate(["pickles","farmCups","layer","farmApples","farmPail"]):
    x=(i-2)*16
    items.extend([("Hutch",x,4,0),(name,x,2.781,10.024)])
for i,name in enumerate(["fruit","pie","waffle","bread"]):
    x=(i-1)*16
    items.extend([("sideboard",x,-12,0),(name,x,-12.42,10.024)])
room_studio(scene,source,studio,c,"pantry",items,camera=(15,-103,69),
            focus=(0,-5.13,10.774),lens=44,wall=42,back=15,depth=55,
            references={"cabinetry":["Hutch","sideboard"]},width=1440,height=840)
