"""Winona’s cross-gabled lookout with the box meant for Burrowbill."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Loft under the pines")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_art import blade, ramp
from northstar_pitched import hip, pitch, ridge
from northstar_winona import FRONT, ROOF, WALL, dormer, fanlight, flowers, flue, porch

b=Joinery("Skywatch",c)
s=Joinery("SkywatchSnow",c)
v=Joinery("SkywatchBloom",c)
roof=ramp("Pine shakes","102428 123234 194038 165443 23644b 36806c 5a9a7a 83c79c",.86)
wood=ramp("Sunbleached fir","573629 7f4d36 996346 b98252 cb9967 dfb47e edcea0 f6e2ba")
porch(b,s,m,m.lime,c.walnut,27.68)
l,f,r,t=ROOF
base,crest=27.68,44.16
p,q,k=16.96,37.12,57.44
y=1.711
# Main planes break along the intersection of the transom and the two
# broad eaves. The two pitches run independently into the same valley.
for i,pts in enumerate((((l,f,base),(p,f,base),(l,32.,crest),(q,32.,crest)),
                        ((k,f,base),(r,f,base),(q,32.,crest),(r,32.,crest)),
                        ((r,t,base),(l,t,base),(r,32.,crest),(l,32.,crest)),
                        ((p,f,base),(p,y,base),(q,32.,crest),(q,y,crest)),
                        ((k,y,base),(k,f,base),(q,y,crest),(q,32.,crest)))):
    pitch(b,s,m,*pts,roof,c.walnut,w=4.233,h=3.06,seed=21+37*i)
ridge(b,s,m,(l,32.,crest),(r,32.,crest),roof)
ridge(b,s,m,(q,y,crest),(q,32.,crest),roof)
for x in (p,k):
    start=Vector((x,f,base))
    high=Vector((q,32.,crest))
    b.bore(start+Z*.233,high+Z*.178,.644,roof[2],8)
    s.bore(start+Z*.827,high+Z*.811,.517,snow[4],8)

def rakes(x1,x2,x3,y):
    for x in (x1,x3):
        a=Vector((x,y,base-.819))
        h=Vector((x2,y,crest-.815))
        inward=(x2-x)*.094
        brace(b,a,h,2.28,1.292,roof[1])
        brace(b,a-Y*.629,h-Y*.629,.935,.457,milk[5])
        brace(b,a+X*inward-Z*.304,h-Z*1.561,.752,1.129,wood[3])
    b.box((x1+x3)/2,y+.661,base-.788,x3-x1-1.04,1.876,1.118,wood[1])
    b.box((x1+x3)/2,y-.013,base-.876,x3-x1-.38,.455,.528,milk[4])


def shakes(x1,x2,x3,y,count):
    b.relief([(x1,base-1.19),(x2,crest-.81),(x3,base-1.19)],y+1.107,1.416,wood[2])
    for j in range(count):
        u=(j+.5)/count
        maximum=(crest-base)*min(u,1.-u)*2
        if maximum<1.12:continue
        x=x1+u*(x3-x1)
        b.box(x,y-.282,base-.642+maximum/2,(x3-x1)/count-.106,.641,
              maximum-.903,wood[3+j%3])


# Full upper walls protect the flank windows and the back of the loft.
for side in (-1,1):
    rotate(b,side*pi/2,(60.438,32.,0.) if side>0 else (3.562,32.,0.))
    shakes(-27.723,0.,27.723,0.,22)
    rakes(-28.72,0.,28.72,-2.469)
    panes(b,0.,-.918,30.196,7.485,6.14,c.walnut,side>0,False)
    rotate(b)
shakes(p+.716,q,k-.716,4.683,19)
rakes(p,q,k,1.781)
panes(b,q,3.994,29.872,8.536,6.773,milk,False,False)
for sign in (-1,1):
    for j in range(6):
        b.front((q+sign*6.669,3.707,29.6+j*.713),(2.374,.933,.612),
                .123,roof[3+j%2],n=2)
    b.box(q+sign*5.346,3.224,31.877,.341,1.113,5.67,wood[2])
star(b,(q,3.655,39.092),1.356,c.gold)
flue(b,s,m,53.318,46.18,31.3,40.727,m.brick)
fanlight(b,m,24.,c.juniper,m.milk)
lamp(b,m,34.331,FRONT-.895,14.6,c.walnut)
for x in (42.214,53.495):
    panes(b,x,FRONT-.887,8.346,7.04,9.201,milk,x<50)
    flowers(b,s,v,m,x,4.432,5.,10.494,roof,8 if x<50 else 6)
b.eased((48.,5.234,4.35),(22.76,4.13,.759),.28,c.walnut[2])
for x in (39.33,55.55):
    b.box(x,5.991,2.16,1.491,3.341,4.099,c.walnut[3])
    b.knob((x,4.168,2.563),.232)

# A wide stoop is shaded by a second tiny gable. The inset round doorway
# faces the river. A roosting Owletch lands on the shelf in the night phase.
box=9.632
b.box(box,5.907,7.77,2.318,2.77,14.33,c.walnut[3])
for sign in (-1,1):
    brace(b,(box,4.194,9.277),(box+sign*4.531,4.194,12.912),.961,1.872,wood[3])
b.eased((box,3.827,13.317),(11.943,7.431,1.014),.31,wood[3])
b.eased((box,3.827,13.859),(12.047,7.612,.283),.13,wood[5])
b.relief([(box-4.783,14.),(box-4.783,22.),(box,25.281),
          (box+4.783,22.),(box+4.783,14.)],8.45,1.478,wood[3])
for i in range(6):
    b.box(box,6.942,14.71+1.351*i,9.431,.456,1.284,wood[4+i%2])
b.lathe((box,6.665,18.47),[(0.,3.131,c.walnut[2]),(.126,3.264,wood[5]),
         (.354,3.281,wood[4]),(.407,2.853,wood[1]),(.433,2.62,c.iron[0])],
         axis=-Y,n=22,smooth=False)
for sign in (-1,1):
    a=Vector((box+sign*5.555,2.758,22.43))
    high=Vector((box,2.758,26.03))
    back=Y*6.633
    ends=(a+back,a,high+back,high) if sign<0 else (a,a+back,high,high+back)
    pitch(b,s,m,*ends,roof,wood,w=2.362,h=2.124,cut=.142)
    brace(b,a-Z*.443,high-Z*.443,.987,1.016,milk[5])
    b.knob((box+sign*4.142,6.614,14.984),.263,m.tin)
ridge(b,s,m,(box,2.758,26.032),(box,8.61,26.032),roof,.444)
star(b,(box,5.922,22.47),.836,c.gold)

for piece in (b,s,v):piece.finish()
export(MODELS/"northstar_furnishings"/"skywatch.glb")

# The roost occupant is a live regional actor. Link it for the fitting only.
import bpy
with bpy.data.libraries.load(str(MODELS/"northstar_species"/"owl-family.blend"),
                             link=True,relative=True) as (lib,targets):
    targets.objects=[name for name in lib.objects if name.startswith("owletch | ")]
pts=[v.co for ob in targets.objects for v in ob.data.vertices]
lo=Vector(tuple(min(p[i] for p in pts) for i in range(3)))
hi=Vector(tuple(max(p[i] for p in pts) for i in range(3)))
center=(lo+hi)*.5
center.z=lo.z
radius=max((p-center).xy.length for p in pts)
scale=min(7.604/(hi.z-lo.z),3.05/radius)
for ob in targets.objects:
    o=bpy.data.objects.new(ob.name,ob.data)
    studio.objects.link(o)
    o.location=Vector((box,3.198,14.001))-Matrix.Rotation(.188,3,"Z")@center*scale
    o.rotation_euler.z=.188
    o.scale=(scale,)*3

exhibit(scene,source,studio,c,"skywatch",camera=(75.,-110.,59.),focus=(31.,24.,20.),
        width=1312,height=1024,lens=59,samples=17,snow_camera=(-33.,-93.,81.),
        summer_only=("SkywatchBloom",))
