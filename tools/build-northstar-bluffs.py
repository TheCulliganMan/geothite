"""Sugar Loaf and Winona’s two southern prairie terraces."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Sugar Loaf")
c=HousePaint()

from northstar_limestone import Ledge, bank
from northstar_yard import exhibit

m=Ledge(c,4719)
b=Joinery("SugarLoaf",c)
s=Joinery("SugarLoafSnow",c)
v=Joinery("Prairie",c)

# Long bedrock ribs, pinching out into tumbled blocks at the south end.
beds=((0.,.976,0),(.124,.968,1),(.16,.952,3),(.193,.951,2),(.23,.959,1),
      (.46,.998,3),(.493,.99,5),(.586,.954,4),(.634,.946,2),(.67,.938,1),
      (.71,.957,3),(.842,.96,4),(.865,.979,5),(.926,.969,5),(1.,.893,6))
for j,(x,y,w,d,h) in enumerate(((15.7,18.52,14.87,17.96,6.52),
                              (16.34,42.46,14.73,18.82,9.93),
                              (15.75,68.8,14.94,19.42,14.85),
                              (16.,92.51,14.84,19.4,14.02),
                              (15.97,111.02,15.13,16.36,8.87))):
    seat=m.bed(b,s,(x,y),(w,d),.029,h,rings=beds,band=j%2,n=18,wear=.067,
               cleft=(0,4,9,13,16),tilt=(.049,-.027),power=.448,drift=.65)
    if j==0:
        m.patches(b,seat,10.)
        m.saxifrage(v,(20.,15.,6.42),1.91,.8)
    if j==4:
        m.patches(b,seat,9.,9)
        m.saxifrage(v,(10.8,114.,8.33),2.92,.342)

# The quarried bench steps back in plan. Individual strata overhang the ochre beds.
for j,(x,y,w,d,z,roof,a) in enumerate(((13.,36.,10.89,16.74,3.2,11.38,-.16),
                                        (18.86,50.,10.12,14.64,5.51,16.,.08),
                                        (15.96,72.,12.33,26.62,8.2,21.32,-.073),
                                        (14.,96.1,11.64,16.77,7.,15.73,.055),
                                        (17.32,85.26,11.43,16.08,11.31,22.,.11),
                                        (15.37,68.87,11.65,18.85,17.95,26.82,.068),
                                        (17.,90.,8.497,12.38,19.23,24.3,.18))):
    seat=m.bed(b,s,(x,y),(w,d),z,roof-z,rings=beds,band=(j+2)%3,
               lean=(.325*(-1)**j,1.73),n=17,angle=a,cleft=(1,8,11,15),
               tilt=(.056,.013),drift=.782)
    m.patches(b,seat,min(w,d)*.84,6)
    if j in (0,5,6):
        m.saxifrage(v,seat[0]+seat[1](Vector((-3.,-4.7,0.))),1.886,.134*j)
# Narrow remnant of the high spine. Two stubborn flakes sit proud of the east face.
spine=((0.,.986,1),(.094,.951,3),(.18,.932,2),(.24,.988,3),(.29,.997,5),
       (.538,.956,4),(.583,.94,5),(.645,.926,4),(.71,.934,3),(.749,.952,2),
       (.825,.997,4),(.863,.989,5),(.933,1.,5),(1.,.88,6))
for j,(x,y,r,d,base,crown,slip) in enumerate(((18.,85.4,8.793,13.92,20.77,30.42,-.92),
                                              (16.3,89.6,7.989,10.74,27.68,39.481,.17),
                                              (17.2,91.21,7.374,9.732,36.1,44.16,-.63),
                                              (22.74,82.46,3.857,4.17,25.26,35.89,-.578),
                                              (10.86,92.29,3.09,6.544,21.45,34.1,-.897))):
    seat=m.bed(b,s,(x,y),(r,d),base,crown-base,angle=-.121,
               rings=spine,n=15,cleft=(1,7,11,13),lean=(slip,.85),band=(1,0,2,2,1)[j],
               tilt=(.063,.016),drift=.63)
    m.patches(b,seat,r*.83,5,j!=2)

# The joints at the quarry face shed angled, limestone slabs. Keep every point
# within the four-cell wide native rock strip beside the firs.
for i,(x,y,w,d,z,h) in enumerate(((16.7,6.71,6.791,4.99,.128,6.78),
                                 (22.61,27.7,6.86,8.7,.071,10.468),
                                 (27.07,43.83,3.98,9.24,.14,12.88),
                                 (26.54,61.1,4.07,9.15,2.16,15.99),
                                 (23.26,73.41,6.59,9.56,9.45,14.74),
                                 (26.88,91.66,3.63,8.62,.15,16.81),
                                 (25.32,106.32,5.583,8.146,.15,13.52),
                                 (8.73,117.63,6.8,7.81,.12,7.43),
                                 (8.07,103.5,6.545,10.12,.1,14.67),
                                 (7.224,85.23,5.67,11.188,.2,18.92),
                                 (8.,65.73,6.03,11.623,.12,17.66),
                                 (6.96,48.24,5.51,9.102,.1,14.65),
                                 (6.41,19.4,4.426,8.733,.17,6.881))):
    seat=m.bed(b,s,(x,y),(w,d),z,h,n=11,cleft=(0,5,8),band=i%3,
               rings=beds,angle=.084,lean=(.41 if x<12 else -.51,.73),drift=.43)
    m.patches(b,seat,w*.836,4)
    if i%3!=1:
        m.saxifrage(v,seat[0]-Z*.07,1.381+.401*(i%2),i,i%4==0)

for j,(x,y,z,r) in enumerate(((19.,12.,5.99,2.31),(9.,29.,10.93,2.43),(15.,39.,11.1,1.947),
                               (19.,59.,26.423,2.44),(11.,60.,26.113,1.576),
                               (13.,72.,26.4,2.15),(16.,100.,23.91,1.5),
                               (10.6,106.,15.15,1.983),(24.08,112.27,12.85,1.278))):
    for i in range(3):
        a=1.9472*i+.78*j
        m.saxifrage(v,Vector((x,y,z))+ray(a)*1.342,r*(1.-.176*i),a,i==1)

# The foot of the quarry is plugged with talus below the isolated east flake.
for i,(x,y,r,d,top) in enumerate(((27.03,75.29,4.61,10.87,10.36),
                                  (27.482,66.29,3.87,7.67,7.87),
                                  (27.26,80.1,4.37,5.96,6.88),
                                  (28.14,73.22,3.32,6.91,4.1),
                                  (6.88,72.83,5.36,9.51,8.49))):
    seat=m.bed(b,s,(x,y),(r,d),.015,top,n=10,cleft=(1,6,8),band=i%3,
               angle=.062,lean=(-.29,.3),drift=.29,tilt=(-.12,-.018))
    m.patches(b,seat,r*.62,4)
m.cascade(v,(30.26,60.932,18.55),(1.,0.),6.313,7.27)
m.cascade(v,(29.858,103.94,14.34),(1.,.06),4.641,5.621)
m.cascade(v,(22.09,73.105,30.853),(.272,-1.),5.64,3.873)
m.cascade(v,(1.735,47.742,14.984),(-1.,0.),5.923,7.465)

bank((b,s,v),32.,128.,46.31)


def terrace(name,length,turn):
    b=Joinery(name,c)
    s=Joinery(name+"Snow",c)
    v=Joinery(name+"Verge",c)
    for i in range(length//32):
        off=i*32.
        m.bed(b,s,(16.,off+15.98),(15.52,15.23),.023,4.81-.21*i,n=20,
              band=(i+turn)%3,cleft=(1,4,9,14,18),power=.383,wear=.061,
              rings=beds,drift=.54,tilt=(.03,.035))
        for j,(x,y,r,d,h) in enumerate(((10.,11.043,8.887,10.621,7.64),
                                        (22.,9.62,8.725,8.413,6.37),
                                        (14.99,20.6,13.48,9.126,8.341),
                                        (6.77,24.6,5.8,6.233,6.19),
                                        (26.,19.9,4.857,9.524,6.82))):
            if (turn+i)%2:x=32.-x
            yaw=(j*.064-.137)*(.685 if j>2 else 1.)
            peak=m.bed(b,s,(x,off+y),(r,d),1.69,h-1.69+.364*((i+j+turn)%4),
                       band=(i+j+turn)%3,n=14,angle=yaw,cleft=(0,2,9),
                       tilt=(.035,-.016),drift=.46)
            m.patches(b,peak,r*.72,j+3)
            if (i+j+turn)%3!=1:
                m.saxifrage(v,peak[0]-Z*.09,1.12+j*.108,j*.694,j%3==0)
        for j in range(16):
            x=m.rng.uniform(3.28,28.73)
            y=off+(m.rng.uniform(2.58,4.84) if j%2 else m.rng.uniform(26.88,29.47))
            r=m.rng.uniform(.777,2.216)
            z=m.rng.uniform(3.,4.1)
            peak=m.bed(b,s,(x,y),(r,r*.714),z,1.61+.61*r,n=8,band=j%3,
                       tilt=(.063,.165),angle=.536*j,drift=.163)
            if j%6==2:m.saxifrage(v,peak[0],.767,.7*j,False)
    bank((b,s,v),32.,length,10.71)


terrace("Rim",32,1)
terrace("Shelf",64,2)
export(MODELS/"northstar_geology"/"bluffs.glb")
for obj in source.objects:
    if obj.name.startswith("Rim"):obj.location=(49.43,77.,0.)
    if obj.name.startswith("Shelf"):obj.location=(44.16,4.,0.)
exhibit(scene,source,studio,c,"bluffs",camera=(217.,-42.,119.),focus=(30.,62.,11.436),
        width=1536,height=1000,lens=54,samples=19,snow_camera=(179.,200.,125.),
        summer_only=("Prairie","RimVerge","ShelfVerge"))
