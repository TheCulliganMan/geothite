"""Keeper log exhibits. The cliff tram and white steel beacon on the breakwater."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Two journeys")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent
from northstar_marine import compass


def lift():
    b=Joinery("Tram",c)
    bench(b,31.437,27.284,6.799,ink=c.walnut,wood=c.ash,top=c.ash,count=2)
    b.eased((0,0,6.931),(28.971,25.035,.265),.786,c.gold[3])
    b.eased((0,0,7.096),(28.193,24.213,.316),.788,c.teal[3])
    # Exposed basalt faces, with the high ground at the far end.
    b.relief([(-12.91,7.097),(-12.126,14.923),(-8.923,14.717),(-6.627,13.96),
              (-4.273,12.627),(-2.689,11.84),(.955,10.912),(3.872,9.318),
              (8.553,8.621),(10.91,7.14)],10.769,8.616,c.iron[3])
    for i in range(4):
        x=-11.882+4.449*i
        top=[14.416,12.728,10.711,9.364][i]
        b.relief([(x,7.162),(x+.377,top),(x+2.637,top+.219),
                  (x+3.656,top-.472),(x+4.33,7.264)],2.816,1.977,c.ash[2+i%2])
        b.relief([(x,7.267),(x+.411,top),(x+1.706,top-.06),(x+1.283,7.418)],.819,.292,c.ash[4])
        b.eased((x+1.894,1.959,top+.193),(4.431,2.331,.533),.368,c.juniper[3])
    p=Vector((-9.888,6.932,16.672))
    q=Vector((11.863,-5.683,8.189))
    v=(q-p).normalized()
    u=Z.cross(v).normalized()
    w=v.cross(u)
    ends=p-v*.663+Z*.856
    for s in (-1,1):
        side=ends+u*s*1.491
        b.bore((side.x,side.y,14.541),side,.313,c.iron[2],8)
        b.bore(side-u*.25,side+u*.25,1.124,c.gold[3],14)
    b.bore(ends-u*1.35,ends+u*1.35,.718,c.iron[2],16)
    for j in range(8):
        b.hoop(ends+u*((j-3.5)*.273),.756,.139,c.oak[4],u,14,6)
    for i in range(15):
        a=p.lerp(q,(i+.5)/15)
        b.bore(a-u*2.567,a+u*2.567,.291,c.walnut[3],6)
        if i%4==0:
            for side in (-1,1):
                t=a+u*1.537*side
                b.bore((t.x,t.y,7.153),t,.293,c.iron[2],6)
    for s in (-1,1):
        b.bore(p+u*s*1.583+Z*.312,q+u*s*1.583+Z*.312,.19,c.gold[5],8)
    a=p.lerp(q,.562)
    for s in (-1,1):
        for d in (-1,1):
            j=a+v*s*1.758+w*.829
            b.bore(j+u*d*1.276,j+u*d*1.948,.669,c.iron[1],12)
            b.bore(j+u*d*1.949,j+u*d*2.071,.319,c.gold[5],8)
    rot=Matrix((v,u,w)).transposed()
    b.eased(a+w*1.678,(5.353,4.578,.618),.305,c.iron[3],turn=rot)
    b.eased(a+w*2.854,(4.976,4.359,1.827),.221,c.red[3],turn=rot)
    b.eased(a+w*3.758,(5.232,4.537,.434),.236,c.gold[4],turn=rot)
    for i in (-1,1):
        b.eased(a+w*4.118+v*i*1.13,(2.108,2.973,1.236),.172,c.oak[3+i],turn=rot)
    b.bore(a+w*2.071-v*2.534,ends+Z*.766,.113,c.iron[2],6)
    b.eased((11.443,-5.441,7.533),(4.322,5.226,.791),.274,c.iron[3])
    journal(b,-6.426,-5.778,7.269,.877,-.115,c.walnut)
    b.finish()


def pier():
    b=Joinery("ClimbDeck",c)
    bench(b,30.339,25.156,6.843,ink=c.teal,wood=c.teal,top=c.ivory,count=2)
    b.eased((0,0,6.993),(27.163,22.327,.31),.714,c.teal[2])
    journal(b,-6.544,-2.212,7.163,.891,-.048,c.plum)
    pen(b,(-10.15,6.533,7.222),(7.226,.164,.016),c.ivory)
    b.eased((6.541,1.762,7.554),(11.463,16.839,.805),.756,c.iron[2])
    b.eased((6.541,1.878,7.951),(10.941,16.122,.347),.538,c.teal[4])
    b.eased((6.501,4.071,8.327),(8.511,10.486,.428),.287,c.iron[3])
    p=Vector((6.444,3.072,8.553))
    for j in range(4):
        a=ray((j+.5)*pi*.5)
        q=ray((j+1.5)*pi*.5)
        b.bore(p+a*3.739,p+a*1.891+Z*3.617,.186,c.ivory[6],6)
        b.bore(p+a*3.739,p+q*1.891+Z*3.617,.113,c.ivory[5],6)
        b.bore(p+q*3.739,p+a*1.891+Z*3.617,.113,c.ivory[5],6)
    b.lathe(p,[(3.417,2.389,c.iron[1]),(3.768,2.389,c.ivory[6]),
               (3.82,1.416,c.iron[2]),(4.672,1.397,c.ivory[6]),
               (4.78,1.51,c.red[3]),(5.577,1.484,c.lit),(5.668,1.797,c.red[4]),
               (5.954,1.523,c.red[3]),(6.191,.483,c.red[4])],16)
    for s in (-1,1):
        for k in (0,1):b.eased((6.476+s*(2.622+k),-3.487-.711*k,8.21),
                                (2.64,.367,.227),.174,c.cream)
    b.finish()


lift()
pier()
export(MODELS/"northstar_furnishings"/"pilotage.glb")
room_studio(scene,source,studio,c,"pilotage",[
    ("Tram",-17,0,0),("ClimbDeck",17,0,0)],camera=(18,-75,62),focus=(0,0,7.276),
    lens=46,depth=66,wall=48,back=19,width=1286,height=763,samples=16)
