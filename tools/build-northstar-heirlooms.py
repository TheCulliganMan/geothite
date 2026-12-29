"""Turned maple bedsteads with five Minnesota patchwork patterns."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


scene,source,studio=begin("Five patchworks")
c=HousePaint()


def frame():
    b=Joinery("Maple",c)
    for x in (-6.826,6.826):
        for y,h in [(14.842,11.964),(-14.842,6.881)]:
            b.lathe((x,y,0),[(0,.692,c.ash[2]),(.644,.817,c.ash[4]),(.975,.68,c.walnut[3]),
                    (1.294,.51,c.walnut[3]),(2.014,.83,c.oak[4]),(2.369,.761,c.ash[4]),
                    (h-.435,.799,c.ash[3]),(h-.27,.858,c.oak[4]),(h+.231,.867,c.oak[5]),
                    (h+.456,.552,c.walnut[4]),(h+.721,.729,c.ash[5]),(h+.977,.837,c.ash[4]),
                    (h+1.431,.583,c.oak[4]),(h+1.648,.233,c.gold[5])],10)
        b.eased((x,0,2.853),(1.041,29.183,3.161),.26,c.ash[3])
        b.box(x*1.073,0,1.897,.16,29.637,.332,c.oak[4])
    for y,h in ((14.88,9.87),(-14.89,4.648)):
        b.eased((0,y,1.611+h*.5),(13.433,1.078,h),.374,c.walnut[2])
        for j in range(7):
            x=(j-3)*1.786
            top=1.415+h+.679*cos(j*1.047-pi)
            b.front((x,y,(1.729+top)*.5),(1.709,1.354,top-1.729),.252,c.ash[j%2+3],2)
        b.bend([(i*.866,y,1.415+h+.679*cos(i*.454)) for i in range(-8,9)],.54,c.oak[4],8)
        for sign in (-1,1):
            b.bore((sign*5.937,y,3.393),(sign*5.937,y-.749,3.393),.203,c.gold[5],8)
        if y>0:
            for x in (0,-4.457,4.457):
                p=Vector((x,y-.724,10.437-abs(x)*.231))
                for i in range(6):
                    a=i*tau/6
                    bead(b,p,X*1.442*cos(a)+Z*1.275*sin(a),.265,
                         [c.red[4],c.red[5]] if x==0 else [c.wool[4],c.ivory[5]],6)
                b.bore(p,p-Y*.32,.389,c.sun[5],8)
    b.eased((0,0,3.84),(14.19,28.827,1.231),.712,c.wool[3])
    b.eased((0,0,5.361),(13.578,28.294,2.163),1.037,c.wool[5])
    b.cushion((0,9.386,7.569),12.662,8.247,3.264,c.wool[6],c.oak[5],
              Matrix.Rotation(.037,3,"Z")@Matrix.Rotation(.103,3,"X"))
    b.finish()


def quilt(name,ink,piping,style):
    b=Joinery(name,c)
    # Uniform distance along the overhang keeps the tape the same
    # thickness on either side of the turn. Loft the sewn squares
    # separately from the large fold at the foot of the pillow.
    def pt(u,v,s=0):
        x=u*.522
        y=v*.508-4.569
        over=max(abs(x)-6.366,0)
        foot=max(-y-13.52,0)
        z=7.079+.316*abs(sin(pi*u/6)*sin(pi*v/6))+.108*sin(.715*v+.27*u)
        z+=.796*max(0,1-.229*(v-16)**2)+.127*sin(.346*u)
        x-=.593*over*(1 if u>0 else -1)
        y+=.568*foot
        z-=max(over,foot)**1.179+.22*min(over,foot)
        return Vector((x,y,z+s))
    def pattern(u,v):
        a,d=abs(u),abs(v)
        if v>17:
            return c.wool[6]
        if v>14:
            return piping if v<15 else c.wool[5]
        if a>=14 or v<-18:
            return ink[2]
        if a>12 or v<-16:
            return c.wool[6] if v>=-17 and a<=13 else piping
        if v<-13:
            return ink[4] if int((u+12)/3)%2 else c.wool[5]
        # Alternate stitched log cabins, sawtooth stars, prairie
        # diamonds, half square triangles and Nordic crosses.
        if style==0:
            q=abs((u+12)%12-6)
            r=abs((v+12)%12-6)
            m=max(q,r)
            if m<2:
                return piping
            if (m<4) ^ (u*v<0):
                return ink[3] if q>r else ink[4]
            return c.wool[4] if q>r else c.wool[6]
        if style==1:
            if a+d<=3:
                return piping
            if max(a,d)+1.683*min(a,d)<11.7 or max(a,d)<6 and abs(a-d)<2.69:
                return c.wool[6] if u*v>0 else c.wool[4]
            return piping if a>8 and d>8 and a+d<21 else ink[3 if u*v<0 else 4]
        if style==2:
            if abs(a-6)+abs(d-6)<5.44:
                return ink[2] if abs(a-6)+abs(d-6)<2.99 else c.wool[5]
            return piping if a+d<4 or a+d>20 else ink[4]
        if style==3:
            if abs(u)%6+abs(v)%6<5.35:
                return ink[4] if u*v>=0 else ink[3]
            return piping if max(a,d)<6 else c.wool[5]
        if a+d<4:
            return piping
        if min(a,d)<2 or abs(a-d)<1.309 or (a>8 and d>8 and min(a,d)<10):
            return c.wool[6]
        return ink[3] if a+d>10 else ink[4]

    rows=[b.verts(pt(u,v) for u in range(-17,18)) for v in range(-21,20)]
    for j in range(40):
        for i in range(34):
            b.polished.append(len(b.polys))
            b.face((rows[j][i],rows[j][i+1],rows[j+1][i+1],rows[j+1][i]),
                   pattern(i-16.5,j-20.5))
    for sign in (-1,1):
        b.bend([pt(17*sign,v) for v in range(-21,20)],.117,piping,5)
    for v in (-21,19):
        b.bend([pt(u,v) for u in range(-17,18)],.132,ink[4],6)
    b.bend([pt(u,16,.048) for u in range(-17,18)],.117,piping,5)
    for v in (-12.72,13.428):
        for u in range(-14,15,2):
            b.bend([pt(u-.64,v,.073),pt(u+.631,v,.073)],.053,c.wool[5],4)
    b.finish()


def chest():
    b=Joinery("Dower",c)
    for x in (-5.948,5.948):
        for y in (-4.589,4.589):
            b.lathe((x,y,0),[(0,.881,c.ash[2]),(.61,1.091,c.ash[4]),
                              (1.324,.648,c.walnut[3]),(1.722,.921,c.oak[5])],8)
    b.eased((0,0,4.292),(14.748,11.929,6.367),.583,c.ash[3])
    b.eased((0,0,1.827),(15.127,12.274,.834),.352,c.walnut[4])
    b.eased((0,0,7.708),(15.367,12.609,1.726),.783,c.oak[4])
    b.front((0,-6.042,4.362),(9.683,.471,3.777),.438,c.juniper[3])
    for x in (-5.673,5.673):
        b.eased((x,0,5.528),(1.139,12.908,6.264),.313,c.walnut[2],n=2)
        for z in (3.758,7.401):
            b.bore((x,-6.432,z),(x,-6.732,z),.258,c.gold[5],8)
    for i in (-1,1):
        p=Vector((1.182*i,-6.298,3.429))
        for j in range(3):
            bead(b,p+X*i*.93*j,Vector((.875*i,0,1.092+j*.37)),.368,
                 [c.leaf[4],c.wool[5]],5)
    b.front((0,-6.441,5.622),(2.481,.531,3.942),.527,c.gold[3])
    b.bore((0,-6.709,5.447),(0,-6.914,5.447),.376,c.iron[1])
    b.box(0,-6.874,4.954,.336,.097,.74,c.iron[1])
    b.finish()


frame()
chest()
cloths=("Pine","Rose","Lake","Wheat","Heather")
for j,(name,ink,piping) in enumerate(zip(cloths,(c.juniper,c.red,c.teal,c.sun,c.iris),
                                       (c.sun[4],c.sun[5],c.red[4],c.juniper[4],c.sun[4]))):
    quilt(name,ink,piping,j)

export(MODELS/"northstar_furnishings"/"heirlooms.glb")
layout=[(node,19*(i-2),0,0) for i,name in enumerate(cloths) for node in ("Maple",name)]
layout.extend([("Dower",-26,-24,0,.081),("Dower",28,-24,0,-.081)])
room_studio(scene,source,studio,c,"heirlooms",layout,camera=(26,-101,91),
            focus=(.3,-3,4.36),lens=43,depth=91,wall=59,back=18,width=1420,height=890)
