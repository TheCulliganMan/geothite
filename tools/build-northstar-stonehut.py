"""Gunflint • Stones on June’s map."""
from pathlib import Path
import sys
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import faces, nameboard, outline
from northstar_farmstead import brace
from northstar_housewares import HousePaint, Y
from northstar_storefronts import Storefront
from northstar_navigation import rotate
from northstar_ranger_huts import lodge, pine_mark, stack
from northstar_bank_house import split_logs
from northstar_copper import metal_hip
from northstar_yard import exhibit


scene,source,studio=begin("Gunflint • Stones on June’s map")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



lodge(m,c.ash,m.sage,m.red,1212)
m.bay(74.916,20.561,m.milk,z=12.756,h=14.763,n=3,bow=1.243,y=17.776)
split_logs(m,74.976,11.918,19.141,z=5.091,n=6)
metal_hip(b,s,m,(2.019,2.611,93.981,93.833),37.784,21.524,28.617,22.162,m.sage,bays=13)
stack(m,79.433,63.238,46.826,68.619,m.grey)
# Reinforced look-out with glazed returns and a walk all the way around.
base=(23.171,27.821,72.829,68.179)
outline(b,s,base,55.317,3.627,c.ash[3],over=.421)
outline(b,s,base,58.721,3.012,c.walnut[2],over=1.742,snow=m.snow[4])
outline(b,s,(31.671,35.424,64.329,60.576),60.149,16.985,c.walnut[2],over=.682)
for index,(a,p,w) in enumerate(faces((31.671,35.424,64.329,60.576))):
    rotate(b,a,p)
    count=4 if index%2==0 else 3
    for j in range(count):
        u=w*(j+.5)/count
        b.front((u,-.79,69.549),(w/count-.475,1.134,12.224),.197,c.oak[4])
        b.front((u,-1.387,69.526),(w/count-1.491,.496,10.967),.162,
                m.hot if (index+j)%4!=2 else m.pane[2])
        b.box(u,-1.714,72.117,w/count-.688,.546,.771,c.oak[3])
    rotate(b)
for k,(a,p,w) in enumerate(faces(base)):
    for part in (b,s):rotate(part,a,p)
    count=8 if k%2==0 else 7
    for i in range(count):
        x=w*i/count
        b.eased((x,0.,65.16),(1.287,1.366,7.415),.139,c.ash[3])
        brace(b,(x,0.,62.692),(x+w/count,0.,67.896),.587,.692,c.ash[4])
    for z in (62.498,68.571):
        b.eased((w*.5,0,z),(w+1.516,1.731,1.123),.197,c.oak[4])
    s.eased((w*.5,0,69.691),(w+1.575,1.734,1.253),.596,m.snow[6])
    for part in (b,s):rotate(part)
outline(b,s,(28.629,32.141,67.371,63.859),76.721,1.587,m.milk[4],over=.962)
metal_hip(b,s,m,(26.832,30.422,69.168,65.578),78.146,16.117,15.331,11.387,m.sage,bays=7)
b.lathe((48.,48.,88.94),[(0.,2.128,m.tin[2]),(2.221,1.413,c.gold[4]),
        (4.512,.454,m.tin[2]),(8.311,.381,c.gold[4]),(8.631,.819,c.gold[5]),
        (9.364,.761,c.gold[4]),(9.916,.181,c.gold[5])],12)
# On the trail chart north is up. The two pins lie at the door and
# the upper cave, with the left fork reaching the western map edge.
b.front((47.832,15.224,19.444),(23.986,10.676,25.33),.779,c.walnut[3])
b.front((47.838,9.646,20.322),(22.152,1.224,19.669),.551,c.paper[4])
def chart(x,y):return Vector((37.447+x*.323,8.867,29.461-y*.387))
def stroke(path,r,ink):
    b.bend([chart(u,v) for u,v in path],r,ink,7)
for offset in range(3):
    stroke([(30,2+offset*4),(37,5+offset*4),(46,4+offset*4),(54,9+offset*4),
            (63,10+offset*4)],.217,m.grey[3+offset])
stroke([(12,0),(11,7),(17,14),(24,16),(24,21),(15,23),(19,30),(23,35),(18,47)],.932,m.blue[4])
stroke([(0,29),(9,31),(18,27),(24,30),(31,27),(37,26),(42,30),(49,34),(49,45)],.464,m.red[3])
stroke([(42,30),(41,23),(37,20),(40,15)],.443,m.red[3])
for x,y,ink in ((40,15,c.walnut),(49,45,m.red)):
    p=chart(x,y)
    b.bore(p,p-Y*.627,1.059,ink[3],10)
    b.knob(p-Y*.59,.688,c.gold)
for x,y in ((8,6),(18,8),(26,7),(5,18),(33,38),(8,39),(56,25)):
    p=chart(x,y)
    pine_mark(b,(p.x,p.y-.419,p.z),c.leaf,.276)
nameboard(b,m,"TRAIL",47.839,2.186,31.691,.906,m.sage[2],m.milk[6],c.oak[4])
# A banded agate sits on the chart ledge and leaves the western fork clear.
b.eased((47.831,8.516,10.461),(24.714,9.896,1.372),.298,c.oak[4])
for x in (40.149,55.051):
    b.eased((x,10.797,7.161),(1.346,2.316,5.682),.317,c.walnut[2])
for j in range(3):
    pine_mark(b,(68.413+6.912*j,4.181,28.784),c.leaf,.641+.195*(j%2))

m.finish()
export(MODELS/"northstar_furnishings"/"stonehut.glb")
exhibit(scene,source,studio,c,"stonehut",camera=(132.,-177.,123.),focus=(48.,43.,44.329),
        lens=47,snow_camera=(-51.,-172.,128.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={"fieldkit":[("rock",42.165,7.173,11.154,.176,.752)]})
