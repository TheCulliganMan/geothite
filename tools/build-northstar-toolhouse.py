"""Prairie Farm Tool Shed. A wheelwright bench and a rack of field tools behind the three real bays."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Grinding day • Route 2")
c=HousePaint()

from northstar_art import blade, ramp
from northstar_farmstead import Farm, brace
from northstar_marine import wheel
from northstar_navigation import panes, rotate
from northstar_yard import exhibit


f=Farm(c)
oak=c.oak
dusk=c.walnut
ash=c.ash
trim=f.milk
t=f.tin
ice=f.snow
copper=ramp("Fired ochre","552021 732a13 9b381c bb5221 d56b24 e58338 f4a447 f8c667",.671,.15)
pane=ramp("Reflected fields","0c1925 132b39 133e4b 1f5464 1a6c79 2d9096 63b6b8 b4e6d3",.245,.162)
face=-23.377
entry=-8.
bottom=3.272


def planes(b):
    # Three bays with real depth below the glazed transoms. The first
    # course of clapboard stops either side of the working threshold.
    b.eased((0,0,1.537),(87.236,48.677,3.147),.623,f.ledge[2],n=2)
    b.eased((0,0,2.964),(88.137,49.462,.846),.449,f.ledge[4],n=2)
    b.box(0,1.826,18.042,84.671,42.876,29.623,dusk[1])
    for j in range(4):
        w=85.118 if j%2==0 else 46.811
        d=46.811 if j%2==0 else 85.118
        a=j*pi/2
        origin=ray(a-pi/2)*(d*.5)
        rotate(b,a,origin)
        for i in range(12):
            z=4.586+i*2.471
            # Recessed display frames stay open right through the siding.
            spans=([(-42.548,-39.688),(-20.242,-16.936),(.911,3.373),(18.573,20.439),
                   (39.994,42.548)] if j==0 and 2<=i<=9 else [(-w/2,w/2)])
            for start,end in spans:
                b.box((start+end)*.5,.019,z,end-start,1.436,2.353,oak[2+i%3//2])
                b.box((start+end)*.5,-.734,z-1.016,end-start,.296,.327,oak[3])
        for s in (-1,1):
            b.box(s*(w/2-.384),-.61,18.172,2.058,1.764,30.434,dusk[2])
            b.eased((s*(w/2-.38),-.736,5.061),(2.431,2.095,3.567),.178,dusk[3],n=1)
        if j:
            for x in ((-26.821,0,26.821) if j==2 else (-10.915,10.915)):
                panes(b,x,-1.046,12.424,13.438 if j==2 else 10.326,11.885,oak,False,False)
        if j%2==1:
            b.relief([(-23.583,32.372),(0,47.742),(23.583,32.372)],.719,1.644,dusk[2])
            for i in range(-8,9):
                x=i*2.677
                h=14.795-abs(x)*.638
                b.box(x,-1.019,32.489+h/2,2.544,.476,h,oak[2+i%2])
            for s in (-1,1):
                brace(b,(s*19.211,-1.43,33.361),(0,-1.426,45.287),1.115,1.083,dusk[1])
            b.box(0,-1.491,39.281,1.493,1.019,13.124,dusk[1])
        b.box(0,-1.206,32.029,w+1.862,1.569,1.625,dusk[1])
        b.box(0,-1.441,31.049,w+1.776,.874,.512,oak[4])
    rotate(b)


def display(b,index,x,w):
    rotate(b,0,(x,face,0))
    # Blue shadow behind the rack and an oblique reflection in each
    # top light leave the outlines of individual tools easy to read.
    b.box(0,3.413,18.334,w+1.835,.504,18.651,pane[1])
    b.box(0,2.973,18.137,w,.371,16.979,pane[3-index%2])
    for s in (-1,1):
        b.box(s*(w+.573)/2,.217,18.291,1.432,6.327,19.291,dusk[1])
        b.box(s*(w+.594)/2,-2.943,18.492,1.178,.782,18.567,oak[5])
        b.box(s*w*.249,-1.908,24.236,w*.416,.474,4.368,pane[4])
        a=w*.202
        u=s*w*.249
        b.relief([(u-a,25.591),(u-a,26.243),(u+a,26.243),(u+a,24.551),(u-a*.138,23.994)],
                 -2.188,.063,pane[5])
    b.box(0,-2.086,24.179,.671,1.821,4.978,dusk[2])
    for j,z in enumerate([9.367,21.548,27.102]):
        b.box(0,.041,z,w+2.214,6.089,.971,dusk[1])
        b.box(0,-2.98,z,w+2.044,.891,.596,oak[5 if j==0 else 4])
    b.eased((0,-1.124,8.571),(w+3.462,6.157,1.016),.308,oak[4],n=2)
    b.eased((0,-1.381,27.994),(w+3.422,4.316,.918),.243,dusk[2],n=2)
    if index==0:
        # Assorted hand tools hanging from a peg rail.
        b.box(0,2.324,18.68,w-.761,.581,.971,oak[3])
        for i in range(4):
            mx=(i-1.5)*4.41
            b.bore((mx,2.328,18.864),(mx,.471,18.864),.183,c.gold[3],7)
            b.bore((mx+.348,.269,10.917),(mx,.333,19.041),.438,oak[5],8,.313)
            b.eased((mx+.277,.246,12.46),(1.173,1.181,3.327),.48,c.juniper[5-i%2],n=2)
            if i==0:
                b.front((mx,0,19.266),(3.688,1.38,1.661),.279,c.iron[5])
            elif i==1:
                b.relief([(mx-1.46,17.706),(mx-1.632,20.291),(mx-.234,20.061),
                          (mx+1.746,19.623),(mx+1.376,18.672),(mx,18.567)],.72,1.12,t[4])
            elif i==2:
                b.relief([(mx-1.49,19.717),(mx+1.49,19.717),(mx+1.339,18.448),
                          (mx,16.854),(mx-1.329,18.426)],.736,1.33,c.iron[5])
            else:
                b.bore((mx-1.311,.237,17.829),(mx+1.311,.237,17.829),.287,t[5],6)
                for j in (-1,0,1):
                    b.bore((mx+j*1.221,.237,17.849),(mx+j*1.396,.116,20.528),.194,t[6],6,.066)
    elif index==1:
        # The store's grinding wheel sits above a little wooden trestle.
        for s in (-1,1):
            brace(b,(s*3.784,-.761,10.161),(s*1.339,-.761,15.693),1.027,1.032,oak[4])
        b.lathe((0,.814,15.824),[(0,4.467,c.iron[3]),(.964,4.796,c.iron[4]),
            (1.617,4.598,c.iron[5]),(1.778,4.232,c.iron[6]),(1.853,2.89,c.iron[5]),
            (2.034,1.271,c.iron[3])],22,-Y)
        b.bore((0,-1.031,15.824),(0,-1.689,15.824),.977,c.gold[4],10)
        b.bore((0,-1.689,15.824),(2.914,-1.688,14.615),.248,c.iron[2],6)
        b.bore((2.914,-1.69,14.615),(2.914,-2.816,14.615),.46,oak[5],7)
    else:
        # Turned handles, a mallet and three painted tins.
        b.eased((0,.663,15.113),(w-.83,3.539,.759),.19,oak[3],n=1)
        for i in range(3):
            mx=(i-1)*5.374
            b.lathe((mx,.239,9.886),[(0,1.679,c.iron[1]),(.58,1.836,c.iron[4]),
                    (4.128,1.835,[c.juniper[4],c.sun[4],c.red[4]][i]),(4.396,1.969,c.iron[5])],12)
            b.box(mx,-1.633,12.38,1.927,.121,1.321,trim[4])
        for i in range(5):
            b.bore((-6.198+i*.58,-.451,15.506),(-7.11+i*1.219,.01,18.718+i%3*.996),
                   .316,oak[3+i%3],6,.396)
        b.front((-4.718,-.911,16.371),(4.873,2.887,2.238),.344,oak[2])
        b.bore((4.024,.386,16.079),(1.219,.218,19.678),.586,oak[5],8)
        b.bore((-.391,0,18.749),(3.052,0,20.709),1.131,c.iron[2],10)
    for s in (-1,1):
        b.box(s*w*.254,-2.283,15.576,.269,.517,10.879,pane[3])
        b.bore((s*w*.354,-2.063,26.184),(s*w*.144,-2.034,23.041),.119,pane[6],5)
    rotate(b)


def threshold(b):
    rotate(b,0,(entry,face,0))
    b.front((0,.571,16.21),(17.835,4.277,26.693),.342,dusk[1])
    b.front((0,-1.393,16.016),(15.853,1.617,25.873),.396,dusk[3])
    b.front((0,-2.28,16.158),(13.968,1.316,24.849),.231,c.juniper[2])
    for s in (-1,1):
        b.box(s*7.911,-2.526,16.062,1.616,2.114,26.398,oak[4])
        b.box(s*8.016,-2.745,28.498,2.284,2.473,1.816,oak[5])
        b.box(s*7.984,-2.825,4.656,2.262,2.696,3.257,dusk[2])
        b.front((s*2.883,-3.049,9.117),(5.027,.411,8.783),.297,c.juniper[1])
        b.front((s*2.883,-3.278,9.117),(4.115,.321,7.967),.311,c.juniper[4])
        for j in range(2):
            x=s*2.474
            z=17.169+j*5.792
            b.box(x,-3.114,z,4.518,.369,5.359,pane[3+j])
            b.relief([(x-2.193,z+2.53),(x+2.207,z+2.53),(x+2.207,z-.421),(x-2.193,z+1.812)],
                     -3.341,.042,pane[5+j])
    for z in (14.044,25.913):
        b.box(0,-3.121,z,11.089,.829,.547,c.juniper[6])
    b.box(0,-3.339,20.087,.473,.381,11.547,c.juniper[5])
    b.box(0,-3.326,20.018,9.956,.413,.474,c.juniper[5])
    b.front((5.094,-3.541,12.141),(1.573,.46,3.601),.511,c.iron[1])
    b.knob((5.063,-3.583,12.429),.738)
    b.eased((0,-3.528,.687),(20.044,9.221,1.416),.317,f.ledge[4],n=2)
    b.eased((0,-2.684,2.143),(18.491,6.241,1.783),.312,oak[4],n=2)
    b.box(0,-5.733,2.628,18.821,.697,.573,oak[5])
    b.eased((0,-1.651,29.881),(19.208,5.148,1.299),.309,dusk[2],n=2)
    for s in (-1,1):
        b.box(s*9.617,-1.388,20.069,1.378,2.211,23.453,dusk[2])
        b.box(s*9.606,-2.224,17.057,1.03,1.281,27.551,oak[3])
        b.bend([(s*9.619,-2.782,27.112),(s*9.619,-3.11,27.824),
                (s*9.619,-5.756,27.819),(s*9.619,-5.756,26.653)],.254,c.iron[2])
        b.lathe((s*9.619,-5.661,21.702),[(.023,.962,t[1]),(.443,1.239,t[2]),(.948,.971,c.gold[3]),
                (3.31,1.262,c.lit),(3.713,1.471,t[3]),(4.029,1.566,t[1]),
                (4.731,.792,t[3]),(5.242,.241,c.gold[3])],8,smooth=False)
    rotate(b)


def tiles(b,s):
    a=Vector((0,0,49.356))
    end=Vector((0,s*29.316,32.014))
    slope=end-a
    n=X.cross(slope).normalized()*s
    loop=[a-X*46.122,a+X*46.122,end+X*46.122,end-X*46.122]
    b.prism([p-n*2.096 for p in (loop if s>0 else loop[::-1])],n*2.236,dusk[2])
    for j in range(8):
        # Short courses with chamfered corners, staggered by half a tile.
        edges=[-46.169]+[-46.169+6.595*(i+.5*(j%2)) for i in range(1-j%2,14)]+[46.169]
        for i,(x,y) in enumerate(zip(edges,edges[1:])):
            root=a+slope*max(0,(j-.281)/8)+n*.073
            end=a+slope*((j+1)/8)+n*.263
            l=x+.044
            r=y-.044
            c1=root+X*l
            c2=root+X*r
            c3=end+X*r
            c4=end+X*l
            lip=.347
            q=[c1,c2,c3-slope*.014,c3-X*lip,c4+X*lip,c4-slope*.014]
            tone=3+int((5*i+7*j)%11>3)+int((i+7*j)%13>10)
            b.prism(q if s>0 else q[::-1],n*.649,copper[tone])
        b.bore(a-X*46.049+slope*((j+1)/8)+n*.404,a+X*46.049+slope*((j+1)/8)+n*.404,
               .354,copper[2],6)


def roofline(b,snow):
    for s in (-1,1):
        tiles(b,s)
        b.eased((0,s*28.739,31.807),(93.116,2.748,1.636),.385,dusk[2])
        b.box(0,s*29.753,32.084,92.421,1.437,.591,copper[5])
        for k in range(13):
            x=(k-6)*7.18
            b.box(x,s*25.351,31.868,1.066,5.413,1.931,oak[4])
        for i in (-1,1):
            a=Vector((i*46.191,0,49.362))
            b.bore(a,a+Vector((0,s*29.814,-17.528)),1.117,copper[3],8)
            b.bore(a-Z*1.756,a+Vector((0,s*29.251,-18.939)),.714,trim[3],7)
        last=None
        for j in range(55):
            x=46.35*(j/27-1)
            depth=27.277+.877*cos(1.199*j)+.533*sin(.77*j)+.261*cos(2.248*j)
            if s<0 and abs(x-entry)<12.943:
                depth=min(depth,25.903)
            band=snow.verts((x,s*d,49.434-d*.591+h) for d,h in
                 [(0,-.127),(0,2.461),(3.141,2.946),(15.287,3.214+.287*cos(j)),
                  (depth-1.154,2.597),(depth-.139,2.187),(depth+.129,1.719),(depth,.412)])
            if last:
                for k in range(7):
                    q=[last[k],band[k],band[k+1],last[k+1]]
                    snow.face(q if s>0 else q[::-1],ice[[3,6,6,5,5,4,3][k]])
            else:snow.face(band if s<0 else band[::-1],ice[4])
            last=band
        snow.face(last if s>0 else last[::-1],ice[4])
    b.bore((-46.748,0,49.896),(46.748,0,49.896),1.273,copper[3],12)
    for j in range(16):
        x=(j-7.5)*5.956
        b.bore((x-2.917,0,50.214),(x+2.917,0,50.214),1.376,copper[4+j%2],10,1.434)
    for s in (-1,1):
        for j in (-1,1):
            b.bend([(s*43.751,27.831*j,31.262),(s*43.728,25.424*j,28.287),
                    (s*43.728,23.678*j,26.373),(s*43.728,23.678*j,4.173),
                    (s*45.581,23.717*j,1.631)],.691,t[3],9)
            for h in (6.836,23.321):
                b.bore((s*43.731,j*23.676,h),(s*43.731,j*23.676,h+.967),.867,c.gold[3],9)


def peak(b,snow):
    rotate(b,0,(entry,-29.781,0))
    rotate(snow,0,(entry,-29.781,0))
    # Each valley returns to the same pitch as the long main roof.
    b.relief([(-13.258,31.917),(0,45.614),(13.258,31.917)],5.231,5.913,dusk[1])
    b.relief([(-12.664,32.449),(0,44.886),(12.664,32.449)],-.722,.43,oak[3])
    for i in range(-5,6):
        x=i*2.101
        h=11.991-abs(x)*.982
        b.box(x,-1.104,32.292+h/2,1.972,.435,h,oak[3+i%2])
    for s in (-1,1):
        eave=Vector((13.696*s,-.983,32.229))
        crest=Vector((0,-.976,46.166))
        back=Vector((0,24.223,46.166))
        tri=[eave,crest,back]
        if s>0:tri.reverse()
        b.prism(tri,Z*1.048,copper[3])
        snow.prism([p+Z*1.016 for p in tri],Z*2.164,ice[6])
        brace(b,(0,-1.209,46.368),(13.884*s,-1.209,32.138),1.861,1.513,dusk[1])
        brace(b,(0,-1.706,45.237),(12.681*s,-1.706,32.174),.809,.976,trim[4])
        for j in range(1,6):
            mid=eave.lerp(crest,j/6)+Z*1.079
            b.bore(mid,eave.lerp(back,j/6)+Z*1.079,.319,copper[5],6)
    b.bore((0,-1.221,47.022),(0,24.752,47.022),.878,copper[4],8)
    b.bore((0,-1.486,46.285),(0,-2.137,46.285),1.236,copper[3],8)
    b.lathe((0,-1.221,37.756),[(0,5.282,dusk[2]),(.533,5.416,c.gold[2]),
            (.777,5.039,c.gold[4]),(.842,4.579,c.juniper[2])],26,-Y)
    wheel(b,(0,-2.13,37.758),3.749,10,spokes=5)
    rotate(b)
    rotate(snow)
    # An open firebrick flue above the back slope.
    for i in range(7):
        for s in (-1,1):
            b.eased((29.338+s*1.938*(i%2),13.748+s*1.96*(1-i%2),39.421+2.069*i),
                    ((3.797,7.731,1.987) if i%2 else (7.731,3.799,1.987)),.214,f.red[2+(i+s)%3],n=1)
    b.eased((29.338,13.748,52.677),(8.812,8.813,1.126),.284,dusk[1])
    for k in range(4):
        a=k*pi/2
        p=Vector((29.338,13.748,53.669))+ray(a)*3.312
        turn=Matrix.Rotation(a,3,"Z")
        b.eased(p,(2.548,9.119 if k%2 else 3.986,1.671),.266,f.ledge[4],turn=turn)
        snow.eased(p+Z*.976,(2.517,8.936 if k%2 else 4.117,1.031),.444,ice[5],turn=turn)
    b.box(29.338,13.748,53.377,4.136,4.116,.114,c.iron[0])


def seasonal(b,bloom,snow):
    for k,x in enumerate([-30.234,10.858,30.414]):
        w=[18.491,13.341,17.291][k]
        b.eased((x,-27.368,6.878),(w,4.721,3.141),.389,dusk[2],n=2)
        b.eased((x,-27.341,8.113),(w+.63,5.152,.858),.246,oak[4],n=2)
        b.box(x,-27.573,8.586,w-.776,3.662,.267,dusk[1])
        for s in (-1,1):
            b.eased((x+s*w*.366,-27.391,6.456),(1.043,5.076,4.196),.243,c.iron[2],n=1)
        for j in range(6):
            p=Vector((x+(j-2.5)*w*.141,-28.084+.778*cos(j*2.994),8.571))
            for i in range(6):
                v=ray(i*tau/6+j*.491)
                blade(bloom,p,v*1.813+Z*(1.121+.234*(i%4)),Z.cross(v)*.744,
                      Z*1.057,[c.leaf[1],c.leaf[3],c.leaf[4+i%2]],True)
            stem=p+Vector((.491*sin(j),-.591,2.231+(j%3)*.611))
            bloom.bore(p,stem,.133,c.leaf[2],5)
            for h in range(5):
                v=ray(h*tau/5)
                bead(bloom,stem,v*.977+Z*.731,.394,
                     (c.red if k!=1 else c.sun)[4:6],6)
            bead(bloom,stem+Z*.296,Z*.423,.364,c.sun[6:8],6)
        snow.eased((x,-27.421,9.138),(w+.741,5.254,1.539),1.039,ice[6])
        snow.eased((x,-25.06,28.513),(w+3.211,4.429,1.129),.476,ice[6])


b=Joinery("ToolShed",c)
snow=Joinery("ToolShedSnow",c)
bloom=Joinery("Planters",c)
planes(b)
for j,(x,w) in enumerate([(-29.963,18.632),(10.973,14.393),(30.078,18.738)]):
    display(b,j,x,w)
threshold(b)
roofline(b,snow)
peak(b,snow)
seasonal(b,bloom,snow)
b.finish()
snow.finish()
bloom.finish()
export(MODELS/"northstar_furnishings"/"toolhouse.glb")
exhibit(scene,source,studio,c,"toolhouse",camera=(76,-178,79.126),snow_camera=(-82,-173,92),
        focus=(0,-3.116,22.819),lens=55,width=1402,height=945,samples=17,plinth=(96,64),summer_only=("Planters",))
