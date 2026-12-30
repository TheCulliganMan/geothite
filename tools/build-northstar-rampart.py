"""Street stairs and basalt shoulders. The full two-cell tread run stays open."""

from math import cos, sin
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, Work, bead, begin, blade, export, ray
from northstar_housewares import HousePaint, Joinery, Z
from northstar_karst import RockPaint, crag


def lightpost():
    # A light over the standard joining the two grips. The whole octagonal
    # lantern has a 0.29-cell radius above the closed cheek.
    b=Joinery("Newel",c)
    glass=Work("RailLight")
    cap=Joinery("NewelSnow",c)
    iron,gold=c.iron,c.gold
    b.lathe((0,0,0),[(-.045,.147,iron[1]),(.104,.144,iron[3]),(.227,.107,iron[4]),
                 (.274,.113,gold[4]),(.351,.081,iron[3]),(.616,.074,iron[4]),
                 (.658,.095,gold[4]),(.703,.073,iron[4]),(1.141,.068,iron[3]),
                 (1.178,.099,gold[4]),(1.373,.093,iron[2]),(1.432,.116,iron[4]),
                 (1.481,.106,gold[5]),(1.63,.064,iron[3]),(1.76,.178,iron[4]),
                 (1.808,.211,iron[2]),(1.839,.201,gold[4])],10)
    glass.box(0.,0.,2.046,.259,.259,.465,c.cream)
    for i in (-1,1):
        for j in (-1,1):
            b.bore((i*.112,j*.112,1.821),(i*.153,j*.153,2.246),.021,iron[2],6)
    b.lathe((0,0,2.251),[(0.,.243,gold[4]),(.057,.289,iron[3]),(.091,.281,iron[4]),
             (.18,.103,iron[2]),(.237,.077,iron[4]),(.278,.084,gold[4]),(.342,.023,gold[5])],8,
             smooth=False)
    cap.lathe((0,0,2.31),[(0.,.269,r.snow[5]),(.063,.288,r.snow[6]),
              (.142,.13,r.snow[6]),(.161,.078,r.snow[5])],8)
    for t in (b,glass,cap):
        t.finish()


def perennials(b,p,h,flower):
    # A few airy spikes below the stone's broken lip, mixed with broad leaves.
    for i in range(7):
        a=i*2.399
        v=ray(a)
        blade(b,p,v*h*(.371+.146*cos(i))+Z*h*(.17+.193*sin(2*i)),
              h*.107*Z.cross(v),Z*h*.313,c.leaf[1+i%2:4+i%2],True)
    for i in range(3):
        stem=p+Vector(((-.151+i*.159)*h,rng.uniform(-.14,.14)*h,h*(1.-.117*i)))
        b.bore(p,stem,.013*h,c.leaf[2],5,.007*h)
        for j in range(5):
            q=stem-(stem-p)*(.069*j)
            d=ray(i*2.21+j*1.77)*h*.089+Z*.053*h
            bead(b,q,d,.057*h,flower[2+j%2:4+j%2],5)


def shoulder(name,turn,arm):
    b=Joinery(name,c)
    f=Work(name+"Verge")
    s=Joinery(name+"Snow",c)
    for i in range(3):
        p=ray(turn+i*2.387)*(.099+.259*i)
        p.z=-.273
        h=arm*(1.-i*.227)
        p=crag(b,rng,p,(.589-i*.143,.423-i*.08,h+.163),
               r.slate if i!=1 else r.granite,turn+.33*i,7,(-.043,.077))
        crag(s,rng,p-Z*.088,(.476-i*.106,.386-i*.081,.219-.032*i),
             r.snow,turn+.363*i,8,(-.045,.077),cut=.29)
    for j in range(2):
        p=Vector((-.412+j*.791,-.217-.166*j,-.124))
        perennials(f,p,.666+.181*j,c.iris if j else c.ivory)
        crag(b,rng,p-Z*.039,(.232,.151,.267),r.slate,turn+j*.231,6)
    for t in (b,f,s):
        t.finish()


def parapet():
    b=Joinery("Coping",c)
    s=Joinery("CopingSnow",c)
    f=Joinery("CopingVerge",c)
    for i in range(3):
        z=-.454+.201*i
        b.eased((0.,0.,z),(1.073,.538,.217),.035,r.slate[1],n=1)
        u=(-.142,.162,-.061)[i]
        for j,(a,t) in enumerate(((-.558,u),(u,.558))):
            b.eased(((a+t)*.5,0.,z),(t-a-.014,.597+.014*j,.19),.033,
                    (r.slate if (i+j)%2==0 else r.granite)[3+i%2],n=1)
    b.eased((0.,0.,.107),(1.247,.761,.181),.056,r.slate[4],n=2)
    b.eased((0.,0.,.183),(1.173,.713,.099),.039,r.slate[5],n=2)
    s.eased((0.,0.,.247),(1.172,.731,.167),.076,r.snow[6])
    # Creeping stems turn over the lip. Each folded leaf has two short
    # shoulders and a long central point angled away from the masonry.
    for sign,base,count in [(-1,-.414,6),(1,.253,4)]:
        stem=[Vector((base,-.269,.229)), Vector((base+.046,-.403,.234))]
        for j in range(count):
            side=sign*(-1)**j
            a=Vector((base+.044*cos(j*1.826)+.024*j,-.427,.174-j*.093))
            stem.append(a)
            p=a+Vector((side*.086,-.054,-.022))
            f.bore(a,p,.011,c.leaf[2],5)
            scale=(1.-.41*j/count)*(.921+.214*sin(j*1.276))
            tip=p+Vector((side*.092,-.055,-.177))*scale
            vein=p.lerp(tip,.426)-Vector((0.,.036,0.))
            for k in (-1,1):
                lobe=p+Vector((k*.083,-.013,.026+k*side*.041))*scale
                flank=p+Vector((k*.098+side*.037,-.022,-.085+k*side*.038))*scale
                for u,v in [(p,lobe),(lobe,flank),(flank,tip)]:
                    f.panel([vein,u,v][::-k],c.leaf[2+(k>0)+(j==0)])
                    f.panel([vein,u,v][::k],c.leaf[1+(k>0)])
        f.bend(stem,.013,c.leaf[1],5)
    for t in (b,s,f):
        t.finish()

_, source, _ = begin("Duluth hill streets")
rng=Random(171751)
c,r=HousePaint(),RockPaint()
lightpost()
shoulder("Basalt",.186,.516)
shoulder("Jasper",1.311,.741)
parapet()
export(MODELS / "northstar_geology" / "rampart.glb")
for part in source.objects:
    part.hide_viewport = part.name.endswith("Snow")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "rampart.blend"), compress=True)
