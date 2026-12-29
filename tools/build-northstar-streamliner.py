"""The Glacier Line interurban, platform scale. Two real plug doors clear the boarding lane."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Lake Superior • Glacier Line")
c=HousePaint()

from northstar_housewares import outline
from northstar_rail import compass, enamel, studio_view


enamel(c)
iron=c.iron
cream=c.pan
red=c.claret
teal=c.tin
brass=c.gold


def taper(b,s):
    # A rolled nose from the jamb to the lamps. The window band leans
    # back above its cream waist. Its center mullion meets the roof peak.
    last=None
    for h,d,tip,ink in [(5.991,11.691,75.104,iron[2]),(6.881,13.37,77.215,iron[3]),
                         (7.338,13.715,77.612,red[1]),(8.483,14.039,78.537,red[2]),
                         (8.894,14.08,78.783,brass[4]),(13.92,14.122,79.672,red[3]),
                         (14.761,14.125,79.758,red[4]),(15.116,14.127,79.747,brass[5]),
                         (16.557,14.113,79.302,cream[4]),(17.878,14.104,78.867,cream[5]),
                         (18.437,14.097,78.682,iron[1]),(24.665,13.911,75.532,c.pane[2]),
                         (25.322,13.864,75.221,c.pane[1]),(26.695,13.827,74.79,cream[5]),
                         (27.107,13.862,74.745,brass[4])]:
        path=[Vector((s*48.327,-d,h))]
        angles=[j*pi/20 for j in range(21)]
        for j,a in enumerate(angles):
            path.append(Vector((s*(62.21+(tip-62.21)*sin(a)), -d*cos(a), h)))
        path.append(Vector((s*48.327,d,h)))
        top=b.verts(path)
        if last is None:
            b.face(top[::-1] if s>0 else top,ink)
        else:
            for j in range(len(path)):
                k=(j+1)%len(path)
                panel=[last[j],last[k],top[k],top[j]]
                mat=ink
                if 18.437<=h<=25.322:
                    if j in (0,1,2,19,20,21):
                        mat=cream[5]
                    elif j in (3,18):
                        mat=c.pane[0]
                    elif j in (7,14) and h<25.322:
                        mat=c.pane[3]
                b.face(panel if s>0 else panel[::-1],mat)
        last=top
    b.face(last if s>0 else last[::-1],iron[3])
    for j in (4,10,16):
        a=j*pi/20
        b.bore((s*(62.21+16.741*sin(a)),-14.196*cos(a),18.043),
               (s*(62.21+13.113*sin(a)),-14.118*cos(a),25.294),
               .452 if j==10 else .338,cream[5] if j==10 else iron[3],8)
    # Brow strips, marker lights and the turned central headlamp.
    axis=s*X
    b.lathe((s*79.213,0,13.349),[(-.536,2.217,red[1]),(.238,2.34,brass[2]),
            (.471,2.223,brass[5]),(.535,1.702,iron[1]),(.768,1.598,c.glaze)],16,axis)
    for j in (-1,1):
        v=Vector((s*.616,j*.798,0))
        b.lathe((s*73.714,j*10.318,12.471),[(-.857,1.264,red[2]),(.527,1.312,brass[4]),
                (.788,1.005,iron[1]),(1.147,.821,c.cream if s>0 else c.berry)],12,v)
        for k in range(3):
            b.bore((s*55.664,j*14.121,10.352+1.112*k),(s*(62.716+.649*k),j*14.096,10.352+1.112*k),
                   .192,brass[5],6)
        for k in range(4):
            b.front((s*(59.661+.829*k),j*14.069,21.518),(.396,.262,4.616),.156,iron[3],2)
    b.lathe((s*77.281,0,6.512),[(-1.26,1.739,iron[2]),(.579,2.076,iron[3]),
            (1.285,1.738,iron[1])],10,axis)


def roof(b):
    last=None
    for z,w,d,r,dye in [(26.931,149.68,27.429,11.417,iron[2]),(27.242,150.118,28.468,11.974,teal[1]),
                        (27.654,149.719,28.552,11.933,brass[4]),(28.181,149.235,28.684,12.035,iron[3]),
                        (29.179,148.581,28.163,11.812,teal[2]),(30.327,147.41,26.213,10.662,teal[3]),
                        (31.438,145.732,22.337,9.847,teal[3]),(32.45,143.427,16.902,8.156,teal[4]),
                        (33.018,140.704,11.321,5.437,teal[4]),(33.213,138.475,6.116,2.935,teal[4])]:
        row=b.verts(v+Vector((0,0,z)) for v in outline(w,d,r,7))
        if not last:
            b.face(row[::-1],dye)
        else:
            b.connect(last,row,dye)
        last=row
    b.face(last,teal[4])
    for s in (-1,1):
        for j in range(3):
            x=s*(23.374+j*3.783)
            b.eased((x,0,33.638),(2.629,12.254,1.917),.842,teal[2])
            b.eased((x,0,34.564),(2.512,11.812,.459),.714,teal[5])
        for x in (12.571,38.764,54.708):
            b.bend([(s*x,y,z) for y,z in [(-13.861,29.248),(-12.841,30.528),(-10.753,31.673),
                    (-8.046,32.568),(-4.863,33.11),(-2.951,33.305),(2.951,33.305),
                    (4.863,33.11),(8.046,32.568),(10.753,31.673),(12.841,30.528),
                    (13.861,29.248)]],.149,teal[3],6)
    b.eased((0,.279,33.48),(16.224,10.633,1.581),1.671,teal[3])
    for j in range(13):
        b.eased(((j-6)*1.013,.279,34.294),(.533,7.654,.336),.211,teal[2],n=2)


def vestibule(b,x):
    # The north half is behind the live boarding corridor. Leave the
    # southern 16x16 square free right up to the underside of the roof.
    b.box(x,11.093,16.611,16.792,5.818,20.906,cream[4])
    b.front((x,8.494,14.321),(14.391,1.882,24.822),1.567,iron[1])
    b.front((x,7.77,14.368),(13.484,1.707,23.573),1.351,teal[2])
    b.front((x,6.781,18.563),(9.444,1.147,9.284),1.536,brass[3])
    b.front((x,6.231,18.644),(8.621,.517,8.357),1.285,c.pane[1])
    b.front((x,6.008,20.401),(8.217,.241,4.251),1.148,c.pane[3])
    b.front((x,5.896,21.842),(6.163,.143,.531),.237,c.cream)
    b.front((x,6.572,24.724),(10.584,.281,.683),.271,c.glaze)
    for j in range(2):
        b.eased((x,4.491+1.362*j,2.636+1.029*j),(13.198,5.798-2.329*j,1.237),.436,teal[3])
        b.front((x,1.546+2.532*j,3.098+1.029*j),(12.434,.196,.259),.076,c.cream)
    b.eased((x,6.813,1.028),(16.462,12.992,1.873),.951,iron[4])
    b.eased((x,6.848,1.974),(16.489,13.052,.316),.349,brass[4])
    b.front((x,.279,1.703),(14.527,.319,.489),.181,c.cream)
    for s in (-1,1):
        x0=x+s*6.873
        b.bore((x0,3.067,1.918),(x0,3.067,26.964),.428,brass[5],8)
        for h in (4.534,23.477):
            b.bore((x0,2.991,h),(x+s*8.741,2.991,h),.426,iron[4],8)
        for y in (-7.952,3.441):
            b.eased((x+s*8.691,y,16.412),(1.032,11.542,20.937),.294,iron[2])
        b.eased((x+s*8.473,-12.785,14.008),(.716,1.972,25.817),.264,brass[5])
    b.eased((x,-6.449,26.82),(16.982,15.21,.498),.196,iron[1])
    b.front((x,-14.185,27.261),(12.087,.594,.721),.286,red[2])
    b.front((x,-14.563,27.281),(7.213,.165,.411),.163,c.cream,2)


def center(b):
    for z,h,d,dye in [(5.918,1.657,25.743,iron[2]),(7.125,1.358,26.923,iron[3]),
                      (8.064,1.316,27.736,red[2]),(8.707,.494,28.198,brass[5]),
                      (11.941,6.171,28.242,red[3]),(15.079,.537,28.31,brass[5]),
                      (21.148,11.816,28.213,cream[5])]:
        b.box(0,0,z,63.127,d,h,dye)
    for s in (-1,1):
        for j in (-1,1):
            x=52.839*s
            b.front((x,j*13.976,21.121),(7.513,.641,9.428),1.276,iron[2],4)
            b.front((x,j*14.31,21.165),(6.464,.269,8.513),.986,c.pane[2],4)
            b.front((x,j*14.459,23.464),(6.313,.111,3.647),.753,c.pane[4],4)
        for a in range(4):
            x=(a-1.5)*14.838
            for y,w,h,q,r,dye in [(14.143,14.167,10.223,.671,1.675,brass[3]),
                                  (14.381,13.657,9.659,.633,1.465,iron[1]),
                                  (14.688,12.836,8.938,.213,1.137,c.pane[2])]:
                b.front((x,s*y,21.048),(w,q,h),r,dye,n=5)
            b.front((x,s*14.746,22.627),(12.377,.189,5.249),1.018,c.pane[3],4)
            b.front((x,s*14.866,23.745),(11.822,.187,2.081),.87,c.pane[4],4)
            for v in (-3.194,3.194):
                b.front((x+v,s*14.817,18.125),(4.851,.244,2.496),.712,c.pane[1])
            b.front((x,s*14.936,23.362),(12.723,.322,.427),.213,iron[2],2)
            b.front((x+.271,s*15.044,24.376),(10.846,.187,.274),.113,cream[4],2)
        b.lathe((0,s*14.07,11.896),[(0,3.655,red[2]),(.317,3.784,brass[4]),
                (.564,3.317,brass[5]),(.681,3.087,teal[1])],24,s*Y)
        compass(b,(0,s*14.736,11.896),2.783,brass,-s*Y)
        for k in range(3):
            w=22.446-k*2.181
            for side in (-1,1):
                b.front((side*(w/2+4.04),s*14.122,13.103-1.167*k),(w,.338,.396),.15,cream[4],2)
        for j in range(3):
            u=(j-1)*9.696
            b.front((u,s*10.379,4.591),(8.77,3.921,4.733),.743,iron[3])
            for i in range(4):
                b.front((u,s*12.276,3.657+i*.614),(6.734,.398,.349),.148,iron[1])


def truck():
    b=Joinery("Bogie",c)
    b.eased((0,0,3.91),(17.35,17.394,3.491),1.023,iron[2])
    for a in (-1,1):
        x=5.541*a
        b.bore((x,-12.15,4.488),(x,12.15,4.488),1.094,iron[2],10)
        for s in (-1,1):
            # The station rails lie 8px to either side of centre and
            # their crowns rise 1.12px above the source plane.
            b.lathe((x,6.491*s,4.487),[(0,3.538,iron[1]),(.612,3.538,iron[3]),(.686,3.367,iron[3]),
                    (1.888,3.367,iron[4]),(2.383,3.155,iron[5]),(2.493,2.686,iron[2]),
                    (2.712,2.387,iron[3]),(2.837,1.648,iron[1]),(3.084,1.432,iron[4]),
                    (3.257,.827,brass[3])],16,Y*s)
            b.lathe((x,10.124*s,4.488),[(0,1.437,iron[2]),(1.752,1.556,iron[4]),
                    (2.531,1.361,iron[3]),(2.812,1.11,brass[3]),(2.944,.661,brass[4])],12,Y*s)
            b.front((x,s*12.154,6.284),(3.577,1.157,1.218),.449,iron[3])
        b.front((0,12.454*a,6.025),(17.169,1.229,1.966),.688,iron[2])
        for j in range(3):
            b.front((0,a*12.532,3.356+j*.847),(6.066+j*1.109,.87,.706),.283,iron[4])
        for j in (-1,1):
            b.lathe((j*2.111,13.176*a,5.871),[(0,.459,iron[2]),(.357,.349,iron[6])],8,Y*a)
    b.finish()


def leaf(s,name):
    b=Joinery(name,c)
    b.front((0,0,13.787),(8.052,.342,25.368),.294,iron[1])
    for z,h,ink in [(4.816,7.112,red[2]),(8.676,.711,brass[4]),(11.753,5.694,red[3]),
                    (14.975,.783,brass[5]),(20.633,10.715,cream[5])]:
        b.front((0,-.119,z),(7.704,.166,h),.072,ink,n=2)
    b.front((0,-.192,20.853),(6.674,.135,8.976),1.336,iron[2],n=5)
    b.front((0,-.231,20.893),(5.921,.138,8.337),.924,c.pane[2],n=4)
    b.front((0,-.269,22.668),(5.614,.144,4.312),.771,c.pane[4])
    b.front((0,-.324,23.719),(3.572,.126,.475),.177,c.pane[6])
    b.front((-s*2.422,-.266,11.826),(.893,.252,4.121),.363,brass[4])
    b.front((-s*2.421,-.396,11.79),(.571,.114,3.415),.241,iron[1])
    for i in range(3):
        b.front((0,-.211,3.072+.837*i),(5.144,.187,.441),.207,iron[2])
    b.finish()


cab=Joinery("Glacier",c)
center(cab)
for side in (-1,1):
    taper(cab,side)
    vestibule(cab,40*side)
roof(cab)
cab.finish()
truck()
leaf(-1,"West")
leaf(1,"East")
export(MODELS/"northstar_rail"/"streamliner.glb")

# One open and one closed entrance in the modelling file for comparison.
pose=[("Glacier",0,0,0)]
for x in (-59,-21,21,59):
    pose.append(("Bogie",x,0,0))
for x in (-40,40):
    for name,s in [("West",-1),("East",1)]:
        pose.append((name,x+s*(12.619 if x<0 else 4.021),-15.481 if x<0 else -14.143,0))
studio_view(scene,source,studio,c,"streamliner",pose,(89,-211,78),(2,0,15.131),
            lens=48,width=1912,height=768,samples=16,lamps=[(-40,-6.5,23.49,1238)])
