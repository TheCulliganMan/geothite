"""A flour exchange converted into the South Market, Minneapolis."""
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


scene,source,studio=begin("South Market  •  Flour arcade")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s
tin,stone,gold=m.tin,m.lime,c.gold

from northstar_copper import rolled

m.enamel=ramp("Painted linden","2b2231 382834 633733 915238 b46b40 d58d53 f1b973",.716)
corn=ramp("Flax ticking","5e2b22 83321f b65822 d77b1d ec9e24 fab844 ffd381",.721)
m.rect=(4.847,15.589,123.153,90.374)
wood=m.enamel
courses(b,m,m.rect,.08,5.276,m.ledge,step=9.36,row=2.65)
courses(b,m,m.rect,5.165,34.162,m.pale,step=10.65,row=3.642,seed=53)

# Low side windows and hatched upper screens below the long roof.
for j,(a,p,span) in enumerate(faces(m.rect)):
    if not j:continue
    rotate(b,a,p)
    rotate(s,a,p)
    count=4 if j%2 else 6
    pitch=span/count
    for i in range(count):
        x=(i+.5)*pitch
        panes(b,x,-.77,8.13,11.496,12.49,wood,(i+j)%3!=0,True)
        for y,ink in ((-.63,wood[2]),(-.836,wood[3])):
            b.eased((x,y,29.512),(15.023,1.265,3.146),.343,ink,n=2)
        b.box(x,-1.541,29.419,13.265,.358,1.646,m.pane[2+i%3])
        for k in (-1,0,1):
            b.box(x+k*3.536,-1.832,29.433,.417,.467,1.777,wood[4])
    for k in range(count+1):
        u=k*pitch
        b.eased((u,-.69,17.196),(1.894,1.965,33.784),.24,wood[3],n=2)
        b.eased((u,-.763,4.031),(2.876,2.715,8.092),.292,m.ledge[4])
        b.eased((u,-1.254,26.262),(3.747,2.755,1.853),.242,wood[4],n=2)
    rotate(b)
    rotate(s)
for z,h,f,ink in ((32.541,.844,1.084,wood[2]),(33.378,1.336,1.91,wood[3]),
                  (34.612,1.382,2.468,wood[5]),(35.916,.695,2.771,m.sage[3])):
    outline(b,s,m.rect,z,h,ink,f)

# A rolling zinc roof, ice stops, clerestory and two vents.
rolled(m,64.,62.442,36.44,3.2,22.833,(6.136,93.683),m.sage,
       n=24,bays=8,front=10.775,wood=wood)
for end in (-1,1):
    x=64.+53.19*end
    for i in range(14):
        y=10.541+5.911*i
        b.bore((x,y,51.35),(x,y,53.349),.237,tin[3],7)
    b.bore((x,10.434,53.163),(x,87.441,53.163),.392,m.sage[2],8)
for x in (42.,86.):
    b.lathe((x,68.,58.371),[(-1.245,5.494,tin[1]),(.35,5.156,m.sage[3]),
          (1.796,3.744,m.sage[4]),(4.291,3.744,m.sage[3]),(4.789,5.376,gold[4]),
          (5.629,5.22,wood[3]),(7.83,4.221,tin[1]),(8.551,5.953,m.sage[4]),
          (10.932,2.776,m.sage[3]),(11.517,1.874,gold[5]),(13.972,.227,gold[4])],16)
    s.lathe((x,68.,58.371),[(8.512,5.946,m.snow[5]),(9.564,6.226,m.snow[6]),
                           (11.995,2.154,m.snow[7])],16)

# A sheaf over the entrance and a long half-round fanlight.
for j,y in enumerate((9.448,94.035)):
    if j:
        rotate(b,pi,(128.,2*y,0))
    fan(b,m,64.,y,38.489,51.651,19.753,m.pale)
    for i in range(-6,7):
        p=i*7.35
        h=18.68*(1.-(p/51.65)**2)**.5
        b.box(64.+p,y-.953,38.475+h*.5,.73,.884,h,wood[4])
    b.bend([(64.+50.556*cos(pi*k/28),y-1.227,38.513+19.214*sin(pi*k/28))
            for k in range(29)],.417,m.sage[4],7)
    if j:rotate(b)

def wheat(x,y,z,angle,scale,stem):
    u=Vector((cos(angle),0,-sin(angle)))
    v=Vector((sin(angle),0,cos(angle)))
    p=Vector((x,y,z))
    b.bore(p,p+v*scale*11.6,.225*scale,stem,7)
    for k in range(5):
        for sign in (-1,1):
            start=p+v*scale*(4.047+k*1.195)
            end=start+scale*(v*2.147+u*sign*(1.642-k*.096))
            b.bore(start,end,.593*scale,corn[4+(k+int(sign>0))%3],8)
            b.bore(end,end+scale*(end-start).normalized()*.877,.148*scale,corn[6],6)
    b.bore(p+v*scale*9.91,p+v*scale*12.449,.593*scale,corn[5],8)

b.lathe((72.,8.065,46.481),[(-2.264,12.292,tin[3]),(-.736,12.863,gold[3]),
        (.718,12.875,gold[5]),(.968,11.881,wood[2]),(1.119,11.316,m.sage[2])],40,axis=-Y)
for i in (-1,0,1):
    wheat(72.,6.541-abs(i)*.815,38.572,.401*i,1.335-.184*abs(i),gold[4])
b.front((72.,4.829,41.857),(6.737,.747,1.542),.533,m.red[4])
star(b,(72.,4.386,41.863),1.217,gold)

# Four aisles converge on a single stone threshold. The summer baskets
# and winter ledges meet the same display sill.
lantern_stoop(m,72.,15.622,wood,m.sage)
for x,width,n,lit in [(17.546,21.115,4,True),(42.257,21.064,4,False),(105.123,30.154,6,True)]:
    gallery(m,x,width,5.514,17.872,n=n,back=14.435,bow=1.325,hot=lit)
    m.hood(x,14.816,26.412,width+2.721,12.223,4.048,corn,m.milk,n=2*n+1)
    b.box(x,12.481,30.397,width+1.975,6.593,6.112,wood[3])
    for k in range(n):
        u=x+(k+.5-n*.5)*width/n
        b.front((u,9.126,30.438),(width/n-.792,.598,4.254),.651,wood[1],2)
        b.front((u,8.915,30.5),(width/n-1.386,.446,3.675),.583,m.hot if k%3 else m.pane[3],2)
        b.box(u,8.673,30.531,.394,.376,3.779,wood[4])
for x in (4.933,29.761,54.642,87.888,122.418):
    b.eased((x,10.061,16.672),(2.712,11.412,33.387),.312,wood[3])
    b.eased((x,9.784,2.461),(3.247,11.997,4.914),.337,m.ledge[4])
    b.eased((x,9.603,5.029),(3.644,12.347,1.072),.254,m.ledge[6])
    b.eased((x,9.744,25.117),(3.537,12.455,1.496),.341,gold[4])
    b.box(x,4.531,14.021,1.925,1.178,14.327,wood[4])
    lamp(b,m,x,4.581,15.519)
    star(b,(x,4.283,30.547),1.318,gold)
b.eased((72.,10.423,30.656),(50.217,11.327,6.084),.651,wood[2])
nameboard(b,m,"SOUTH MARKET",72.,3.623,30.931,.934,m.sage[2],m.milk[6],gold[4])
for x in (15.,113.1):
    m.sign(x,35.825,y=6.967,scale=.625,sides=8,paint=m.sage)
m.finish()
export(MODELS/"northstar_furnishings"/"southmarket.glb")
shop={
    "provisions":[("storeBread",12.941,8.261,5.754,-.06,.674),
        ("storePreserves",22.921,8.367,5.704,.04,.734),("storeHarvest",37.127,8.195,5.743,-.14,.71),
        ("storeFlowers",46.141,8.266,5.726,.184,.709),("storePreserves",104.973,8.291,5.726,-.127,.72),
        ("storeBread",114.274,8.391,5.728,.107,.717)],
    "drygoods":[("storeFlasks",95.625,8.461,5.733,-.067,.734)]}
exhibit(scene,source,studio,c,"southmarket",camera=(143.,-176.,113.),focus=(64.,34.,29.213),
        lens=51,snow_camera=(-33.,-164.,108.),width=1200,height=826,samples=15,references=shop)
