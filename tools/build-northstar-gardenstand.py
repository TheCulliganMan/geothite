"""Saint Paul • Flower Mail."""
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


scene,source,studio=begin("Saint Paul • Flower Mail")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s
tin,stone,gold=m.tin,m.lime,c.gold


from northstar_flower_mail import hanging_bowl, petals, sprig
from northstar_mailroom import mail
from northstar_market import display
from northstar_stalls import kiosk

m.enamel=c.plum
kiosk(m,m.milk,m.sage,m.lime,113,eave=31.184)
m.door(m.sage,c.plum,light=True,lanterns=False)
m.window(m.sage,m.sage,n=4,h=16.221,bow=1.526)
m.corner(m.sage,n=2,bow=1.197,lit=True)
m.hood(47.246,10.664,25.492,25.841,9.171,3.574,c.plum,c.wool,7)
for x in (13.55,34.45):
    b.lathe((x,5.491,.047),[(0.,1.721,c.ash[2]),(2.991,1.712,c.ash[3]),
        (3.452,2.035,c.ash[4]),(4.593,1.348,m.sage[2]),(21.135,1.002,m.sage[4]),
        (22.748,1.465,c.oak[4]),(23.981,1.853,m.sage[3]),(26.691,1.984,m.sage[5])],10)
    lamp(b,m,x,5.452,14.847,m.tin)
for v in (24.757,25.932):
    b.eased((32.,6.463,v),(60.131,9.738,1.231),.262,m.sage[3 if v<25 else 4])
for j in range(10):
    x=5.648+5.856*j
    b.box(x,4.038,27.546,5.357,.608,3.827,m.hot if j%2 else m.cold)
# A clerestory along the back has small openers under the serrated crest.
lantern(m,32.,6.149,31.986,57.876,22.475,14.387,bays=5)
for k in range(5):
    v=7.226+4.914*k
    b.lathe((32.,v,47.326),[(0.,.737,c.gold[2]),(1.323,.639,c.gold[3]),
            (1.828,.887,c.gold[5]),(2.316,.462,c.gold[4]),(3.558,.081,c.gold[3])],9)
# One giant wax seal in the center of the envelope. Its flower is built
# from individual curled metal tiles. The letters are a separate oak rail.
b.front((27.63,4.096,39.057),(25.219,2.165,17.013),2.264,m.sage[1])
b.front((27.63,3.03,39.057),(24.231,.525,16.151),1.638,c.gold[4])
mail(b,(27.63,2.962,39.057),1.948,slant=pi/2,ink=c.plum)
petals(b,m,Vector((27.63,1.321,38.967)),2.211,c.red,phase=.12,count=6)
for x,d in ((13.183,-1),(42.077,1)):
    sprig(b,m,Vector((x,3.963,35.651)),d,6.422)
    petals(b,m,Vector((x,2.891,36.741)),4.092,c.plum,phase=.431)
nameboard(b,m,"FLOWER MAIL",30.416,1.893,28.526,.775,m.sage[2],c.paper[6])
b.bore((6.667,6.385,26.157),(6.667,6.385,22.657),.349,c.oak[3],8)
hanging_bowl(m,6.919,6.393,14.336,c.plum)

m.finish()
export(MODELS/"northstar_furnishings"/"gardenstand.glb")
exhibit(scene,source,studio,c,"gardenstand",camera=(78.,-119.,72.),focus=(32.,13.,22.732),
        lens=57,snow_camera=(-25.,-114.,74.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references=display(("Flowers","Preserves")))
