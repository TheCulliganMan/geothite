"""Wool blankets and personal desks of the two North Shore keepers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Off shift")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent
from northstar_marine import compass, table_lamp


def blankets(b,modern):
    # Turn the blanket over the edge of the mattress. Stripes follow the
    # folds around each corner. The rolled foot and sides meet at mitres.
    yarn=c.teal if modern else c.plum
    def drape(u,v):
        x=11.895*u
        y=2.286-14.303*v
        hem=max(abs(u),v)
        bend=min(1,max(0,(hem-.988)*5.8))
        wave=.115*sin(x*1.657+y*.38)+.059*cos(y*1.356-x*.421)
        if hem>1.19:
            x/=1+(hem-1.19)*.59
            y=2.286-(2.286-y)/(1+(hem-1.19)*.69)
        z=6.687-.137*v+.24*cos(pi*.511*u)+wave
        z+=-.594*bend*bend-max(0,hem-1.117)*13.66
        return Vector((x,y,z))
    a=[-1.29,-1.24,-1.168,-1.08,-1.011]+[i*.064 for i in range(-15,16)]
    a=a+[-v for v in reversed(a[:5])]
    rows=[0,.05,.127,.163,.189,.287,.396,.504,.612,.716,.802,.849,.91,
          .951,1.,1.074,1.097,1.163,1.242,1.289]
    prev=None
    for i,v in enumerate(rows):
        line=b.verts(drape(u,v) for u in a)
        if prev:
            for k in range(len(line)-1):
                ink=yarn[3+(i%5==3)]
                if i in (3,4,13,15,18):ink=c.wool[5]
                if modern and i in (6,8,10):ink=c.teal[5]
                if not modern and 5<=i<=11:
                    col=(k+1)//5
                    light=(col+i)//2
                    if light%2==0:ink=c.red[3]
                    if col%2==0 and i%2==0:ink=c.red[4]
                    if (k+1)%5==0:ink=c.ash[2]
                ids=[prev[k+1],prev[k],line[k],line[k+1]]
                b.face([ids[0],ids[1],ids[3]],ink)
                b.face(ids[1:],ink)
        prev=line
    for v in (.131,.179,.839,.909):
        b.bend([drape(u,v)+Z*.067 for u in a],.062,c.wool[6],5)
    b.cushion((0,1.494,6.954),28.574,3.219,1.327,c.wool[5],c.wool[6])


def bed(modern):
    b=Joinery("DutyCot" if modern else "CliffBed",c)
    rail=c.iron if modern else c.walnut
    trim=c.ivory if modern else c.ash
    for s in (-1,1):
        x=s*13.724
        for y in (-13.994,13.965):
            h=2.517 if y<0 else 10.982
            b.lathe((x,y,0),[(0,.912,rail[1]),(.489,1.004,rail[3]),(.698,.872,rail[4]),
                (h-.862,.806,rail[3]),(h-.633,1.009,trim[4]),(h-.202,1.036,trim[5]),
                (h,.833,c.gold[4])],12)
        b.eased((x*.894,0,2.48),(2.591,29.161,2.143),.394,rail[3])
    b.front((0,13.916,5.377),(27.671,1.296,6.895),.714,rail[2])
    b.front((0,13.173,6.218),(25.513,.861,3.929),.61,trim[4])
    for j in range(11):
        b.box((j-5)*2.181,12.716,6.926,.563,.192,3.348,rail[3])
    b.eased((0,13.942,9.232),(28.232,2.492,1.238),.514,trim[5])
    b.eased((0,-13.018,2.079),(27.383,2.122,2.657),.513,rail[3])
    b.eased((0,.371,4.187),(26.083,26.773,3.233),1.866,c.wool[5])
    if modern:
        b.cushion((0,8.463,7.017),21.378,8.104,3.56,c.ivory[5],c.teal[5])
    else:
        for s in (-1,1):
            b.cushion((s*6.376,8.226,7.014),12.343,8.331,3.433,c.wool[5],c.wool[3],
                      Matrix.Rotation(s*.081,3,"Z"))
    blankets(b,modern)
    b.finish()


def desk(modern):
    b=Joinery("WatchDesk" if modern else "Study",c)
    if modern:
        bench(b,30.714,24.776,7.872,ink=c.teal,top=c.ivory,wood=c.teal,count=2)
        b.eased((0,0,7.934),(27.737,21.486,.157),.917,c.teal[2])
        journal(b,4.776,-3.056,8.027,1.045,-.069,c.sky)
        pen(b,(12.633,-8.175,8.071),(.487,7.177,.082),c.plum)
        cup(b,-8.671,-3.544,8.024,c.ivory,.956,-1)
        for i in range(2):
            b.folio((-7.44,5.064,8.034+i*1.466),10.672,7.688,1.444,c.red if i else c.sun,.091-i*.122)
        compass(b,(6.571,7.284,8.027),2.865)
    else:
        bench(b,30.582,24.885,7.715,ink=c.walnut,top=c.ash,wood=c.ash,drawers=1,count=2)
        b.eased((0,0,7.798),(27.611,21.883,.163),.69,c.juniper[1])
        journal(b,-4.792,-2.813,7.91,1.131,.093,c.plum)
        table_lamp(b,(8.731,5.049,7.871),1.312)
        pen(b,(2.911,-9.856,7.961),(2.836,6.912,.053),c.iron)
        jars(b,9.625,-5.701,7.894,3.911,1.739,c.teal)
        b.folio((-5.041,7.585,7.911),14.313,4.767,1.08,c.ash,-.014)
    b.finish()


def bedside():
    b=Joinery("Bedside",c)
    bench(b,15.514,18.674,7.654,ink=c.teal,wood=c.teal,top=c.ivory,count=1)
    b.folio((-1.212,-4.323,7.674),8.813,6.351,1.169,c.walnut,.126)
    pen(b,(-3.219,-5.221,8.953),(5.671,2.136,.129),c.teal)
    b.finish()


for modern in (True,False):
    bed(modern)
    desk(modern)
bedside()
export(MODELS/"northstar_furnishings"/"keeper.glb")
room_studio(scene,source,studio,c,"keeper",[
    ("CliffBed",-32,5,0),("Study",0,7,0),("DutyCot",32,5,0),
    ("WatchDesk",-8,-22,0),("Bedside",17.674,-22,0),
    *[(node,17.674,-18.78,7.658,0,.719) for node in ("clock","AlarmDial","AlarmHands")]],
    camera=(19,-118,89),focus=(0,-4,5.077),lens=48,depth=84,wall=66,
    back=22,width=1508,height=920,samples=14,references={"study":["clock","AlarmDial","AlarmHands"]})
