"""Route 1 • Josie’s drying line."""
from pathlib import Path
import sys
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_housewares import HousePaint, Joinery, Y
from northstar_storefronts import Storefront
from northstar_navigation import rotate
from northstar_districts import shingled_pitch
from northstar_route_porches import workbench, workshop
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Route 1 • Josie’s drying line")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



workshop(m,m.red,m.milk,m.sage,111,eave=32.518)
m.bay(46.274,20.746,m.milk,z=9.997,h=13.502,y=13.766,bow=.68,n=3)
m.planter(8.522,5.118,8.384,m.sage)
workbench(m,46.414,7.884,21.936,m.sage)
shingled_pitch(b,s,m,(1.891,2.632,62.109,63.16),32.619,21.481,m.red,m.blue,m.milk,seed=161)
flue(b,s,m,50.976,39.519,37.14,52.224,m.brick)
# A porthole made by a photographer. Six curved brass iris leaves
# around an amber light, with a separate retaining ring and screw heads.
p=Vector((32.,5.547,40.986))
b.lathe(p,[(0.,7.647,c.ash[2]),(.556,7.879,c.walnut[2]),(.691,7.661,c.gold[4]),
           (1.301,7.559,c.gold[4]),(1.557,6.936,m.tin[2]),(1.617,6.374,m.tin[2]),
           (1.694,5.839,m.sage[1]),(1.689,4.767,m.tin[3]),(1.84,3.821,m.warm)],36,-Y)
for j in range(6):
    a=j*tau/6
    def at(t,r,y):
        return p+Vector((cos(a+t)*r,y,sin(a+t)*r))
    b.bend([at(i*.11,3.856+.359*i,-1.912) for i in range(7)],.221,c.gold[4],6)
    b.knob(at(-.237,6.602,-1.508),.347,m.milk)
# A line of prints above the camera. A bluff framed against the sun,
# rye on the farm, and Josie's thumb in the corner of the last exposure.
b.bend([(33.586+j*1.266,4.494,22.185-1.814*sin(pi*j/20))
         for j in range(21)],.143,c.wool[4])
b=Joinery("Snapshots",c)
for j in range(3):
    x=39.479+j*6.862
    z=22.185-1.814*sin(pi*(x-33.586)/25.32)
    b.rotation=Matrix.Rotation((.093,-.129,.102)[j],3,"Y")
    b.origin=Vector((x,4.437,z))
    b.front((0.,0.,-2.361),(6.144,.251,6.443),.124,c.ivory[6])
    b.box(0.,-.137,-1.993,5.338,.181,4.734,c.sky[4] if j==1 else c.teal[4])
    b.bore((1.242,-.199,-.861),(1.242,-.27,-.861),.746,c.sun[5],9)
    b.relief([(-2.664,-3.231),(-2.664,-1.764),(-1.694,-.856),
              (.456,-2.416),(1.843,-1.748),(2.667,-2.297),(2.667,-3.246)],-.222,.087,m.sage[1])
    b.box(0.,-.285,-3.782,5.338,.118,1.163,c.oak[4] if j==1 else c.leaf[4])
    if j==1:
        for i in range(5):
            u=-1.839+i*.882
            b.bore((u,-.398,-4.21),(u+.351,-.398,-2.655),.127,c.sun[5],6)
    if j==2:
        b.front((-2.011,-.341,-2.923),(1.562,.168,3.042),.617,c.red[6])
    b.eased((.061,-.395,.334),(.662,.51,1.983),.124,c.oak[4])
    b.bore((.074,-.587,.486),(.074,-.79,.486),.139,c.iron[2],6)
    rotate(b)
b.finish()
b=m.body
# The leather strap has slipped over the near edge of the bench.
b.bend([(40.749,8.302,11.891),(39.871,5.122,8.513),(40.242,1.116,7.154),
        (41.167,.978,5.426),(43.22,.871,4.117),(45.298,.976,4.283),
        (48.848,.97,5.73),(50.923,1.281,7.826),(52.301,7.245,11.871)],
       .337,c.walnut[3],8)

m.finish()
export(MODELS/"northstar_furnishings"/"josie.glb")
exhibit(scene,source,studio,c,"josie",camera=(76.,-128.,76.),focus=(32.,25.,24.756),
        lens=54,snow_camera=(-38.,-124.,80.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={"fieldkit":[("camera",46.47,8.51,7.884,-.064,1.03)]})
