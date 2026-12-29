"""The low stage clavier, club benches and enameled marquee lights."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, channels, cup, jars, room_studio


scene,source,studio=begin("Across the river from the bandstand")
c=HousePaint()



def keyboard():
    b=Joinery("keys",c)
    # An unbroken run with two octaves per section. The north edge
    # stays low under the hop arrows on the apron.
    b.box(0,.328,.889,31.978,13.866,1.778,c.walnut[1])
    b.box(0,.328,1.907,31.989,14.267,.477,c.gold[3])
    b.box(0,.398,3.79,31.961,13.811,3.393,c.walnut[3])
    for i in range(4):
        x=-12+i*8
        b.front((x,-6.71,3.782),(7.267,.554,2.886),.419,c.walnut[2])
        b.front((x,-7.018,3.782),(6.418,.284,2.103),.477,c.walnut[4])
        for s in (-1,1):
            b.bore((x+s*2.388,-7.088,3.782),(x+s*2.388,-7.355,3.782),.257,c.gold[4],8)
        b.relief([(x,4.657),(x+.929,3.782),(x,2.907),(x-.929,3.782)],-7.114,.286,c.gold[4])
    b.box(0,-.168,5.623,31.99,14.973,.704,c.walnut[2])
    b.box(0,-.209,6.008,31.989,14.992,.25,c.red[2])
    w=32/14
    for i in range(14):
        x=(i-6.5)*w
        b.eased((x,-2.014,6.793),(w-.067,10.141,1.363),.175,c.ivory[5],n=2)
        if i%7 not in (2,6):
            b.eased((x+w/2,-.161,7.921),(w*.623,6.062,1.287),.211,c.iron[1])
            b.eased((x+w/2,.004,8.588),(w*.586,5.528,.198),.098,c.iron[2],n=2)
    b.box(0,5.292,7.231,31.984,4.411,2.456,c.walnut[3])
    b.box(0,5.284,8.624,31.989,4.689,.616,c.walnut[4])
    b.box(0,2.872,8.227,31.981,.472,.281,c.gold[4])
    for x in (-10.667,0,10.667):
        b.lathe((x,5.063,8.924),[(0,1.862,c.iron[1]),(.329,1.992,c.iron[3]),
                                 (.542,1.866,c.gold[3]),(.792,1.642,c.gold[5]),(.935,1.395,c.lit),
                                 (1.461,1.263,c.cream),(1.892,.693,c.cream),(2.003,.457,c.cream)],12)
    b.finish()


def bench():
    b=Joinery("bench",c)
    for s in (-1,1):
        x=12.463*s
        for y in (-4.184,4.184):
            b.eased((x,y,3.861),(2.076,2.084,7.722),.242,c.ash[3])
            b.eased((x,y,.78),(2.281,2.237,1.56),.282,c.walnut[2])
            b.eased((x,y,1.67),(2.293,2.248,.459),.208,c.gold[3])
        b.box(x,.021,6.358,2.697,11.657,1.872,c.walnut[3])
        b.box(x,.021,3.878,1.356,8.527,.932,c.ash[3])
    b.box(0,0,3.828,25.587,1.071,1.184,c.walnut[2])
    for y in (-4.281,4.281):
        b.box(0,y,6.584,24.632,1.483,1.636,c.walnut[4])
    for j in range(4):
        y=(j-1.5)*3.025
        b.eased((0,y,7.878),(30.619,2.971,1.304),.332,c.oak[j%2+4])
        for s in (-1,1):
            b.bore((12.475*s,y,8.498),(12.475*s,y,8.588),.348,c.walnut[2],9)
            b.bore((12.475*s,y,8.534),(12.475*s,y,8.652),.237,c.gold[4],9)
    b.cushion((-6.461,.014,9.136),10.277,10.324,1.274,c.juniper[4],c.wool[5])
    b.cushion((6.461,.014,9.136),10.277,10.324,1.274,c.juniper[4],c.wool[5])
    b.finish()





def marquee(label,ink,accent):
    b=Joinery(label,c)
    b.box(0,4.939,15.146,63.968,5.982,30.292,c.walnut[2])
    for j in range(12):
        b.eased(((j-5.5)*5.135,1.761,6.945),(5.022,3.014,12.683),.163,c.walnut[3+j%2],n=1)
    for z,h,d,col in ((.782,1.564,10.637,c.walnut[2]),(1.873,.619,11.031,c.walnut[4]),
                      (10.451,1.556,10.47,c.walnut[2]),(11.169,.638,11.526,c.ash[5]),
                      (11.709,.456,11.627,c.gold[3]),(29.536,.687,11.876,c.walnut[4]),
                      (30.229,.777,12.212,c.gold[4]),(31.119,1.416,12.892,c.walnut[3])):
        b.box(0,7.891-d*.5,z,63.972,d,h,col)
    for s in (-1,1):
        for j in range(3):
            x=(26.638+j*1.914)*s
            b.eased((x,-.254,6.574),(1.75,4.64,9.694),.424,ink[j+2])
            b.front((x,-2.699,6.148),(.593,.481,6.991),.229,c.gold[4])
    b.front((0,-.237,20.562),(63.831,6.827,18.336),2.547,ink[1],5)
    b.front((0,-3.583,20.562),(63.274,1.243,17.998),2.327,c.gold[3],5)
    b.front((0,-4.283,20.562),(62.177,.772,16.961),2.119,ink[3],5)
    b.front((0,-4.754,20.562),(60.481,.531,12.386),1.457,c.gold[4],4)
    b.front((0,-5.033,20.562),(59.714,.297,11.684),1.21,ink[1],4)
    for j in range(19):
        x=(j-9)*3.119
        for z in (13.313,27.827):
            b.lathe((x,-4.578,z),[(0,.893,c.walnut[1]),(.171,.905,c.gold[3]),
                                  (.421,.752,c.gold[4]),(.562,.656,c.lit),(.784,.473,c.cream),
                                  (.898,.293,c.cream)],9,-Y)
    for s in (-1,1):
        x=s*25.867
        star=[]
        for j in range(8):
            a=tau*j/8
            reach=1 if not j%2 else .332
            star.append((x+3.734*cos(a)*reach,20.562+4.215*sin(a)*reach))
        b.relief(star,-5.157,.511,c.gold[4])
        b.bore((x,-5.563,20.562),(x,-5.966,20.562),.904,accent,8)
    channels(b,label,min(8.787,44.017/len(label)),20.562,7.29,
             [(-5.151,.913,c.gold[3]),(-5.516,.66,accent)])
    b.finish()


keyboard()
bench()
marquee("MUSIC",c.teal,c.cream)
marquee("ARENA",c.red,c.lit)
marquee("FAIR",c.juniper,c.cream)
marquee("CORNER",c.plum,c.cool)
export(MODELS/"northstar_furnishings"/"recital.glb")
items=[("MUSIC",0,8,0),("keys",-16,-8,0),("keys",16,-8,0),("bench",-9,-27,0)]
room_studio(scene,source,studio,c,"recital",items,camera=(19,-108,77),focus=(0,-8.341,12.148),
            lens=46,wall=47,depth=72,back=17,width=1440,height=1030)
