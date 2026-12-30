"""Nelson farmstead on Route 1, with a working loft above the cider press."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z


scene,source,studio=begin("Nelson farm • Route 1")
c=HousePaint()

from math import atan2
from northstar_farmstead import Farm, bale, brace, star, yard_grass
from northstar_navigation import rotate


farm=Farm(c)
board=farm.red
trim=farm.milk
tin=farm.tin
zinc=farm.zinc
snow=farm.snow
cx=-13.463
front=-32.67
rear=37.63
mid=(rear+front)*.5
depth=rear-front
span=56.942
hood=front-9.168
silo=Vector((31.426,11.836,0))
roof=[(-31.532,34.953),(-21.542,55.894),(0.,65.223),(21.542,55.894),(31.532,34.953)]


def sash(b,x,y,z,w,h):
    # The bottom sash slides behind the top. A patch of cool sky in the
    # top lights leaves the warm reflection of the lane on the lower row.
    b.front((x,y+.021,z),(w+1.547,1.949,h+1.639),.272,board[0],2)
    b.front((x,y-.847,z),(w+.868,.949,h+1.151),.291,trim[3],2)
    b.box(x,y-1.373,z,w,.492,h,c.sky[0])
    for s in (-1,1):
        for j in range(3):
            mx=x+s*w*.238
            mz=z+h*(j-1)*.313
            p=y-1.672-.166*(j>0)
            b.box(mx,p,mz,w*.409,.263,h*.255,c.sky[2+j])
            if j:
                a=w*.191
                l=h*.121
                slant=sin(1.23*x+j*.89)*.403
                b.relief([(mx-a,mz+l*(.317+slant)),(mx-a,mz+l),(mx+a*(.31+slant),mz+l),
                          (mx+a,mz+l*(slant-.458))],p-.143,.031,c.sky[4+j])
                if j==1:
                    b.relief([(mx-a,mz-l),(mx-a,mz-l*.423),(mx+a,mz-l*.924)],
                             p-.16,.039,c.sky[2])
            else:
                b.box(mx,p-.143,mz-h*.087,w*.398,.042,h*.052,c.gold[3])
        b.box(x+s*(w+.587)*.5,y-1.513,z,.821,1.132,h+.563,trim[5])
    b.box(x,y-1.961,z,.461,.354,h,trim[4])
    for i in (-1,1):
        b.box(x,y-1.921,z+i*h*.152,w,.533,.537,trim[5])
    b.eased((x,y-1.568,z-h*.5-.426),(w+2.86,2.799,.864),.264,trim[4],n=2)
    b.eased((x,y-1.269,z+h*.5+.39),(w+2.441,2.01,.986),.192,trim[5],n=2)
    b.box(x,y-1.412,z+h*.5+1.049,w+2.88,2.23,.403,tin[2])


def sides(b,ice):
    for j in range(4):
        angle=j*pi/2
        w=depth if j%2 else span
        d=span if j%2 else depth
        o=Vector((cx,mid,0))-ray(angle+pi/2)*d*.5
        rotate(b,angle,o)
        rotate(ice,angle,o)
        b.box(0,.395,19.918,w,1.606,32.056,board[1])
        b.box(0,.37,2.352,w+.843,2.019,4.674,farm.ledge[0])
        for row in range(2):
            n=(13 if j%2 else 10)+row
            for i in range(n):
                x=w*((i+.5)/n-.5)
                b.front((x,-.718,1.147+row*2.148),(w/n-.102,1.037,2.121),.446,
                        farm.ledge[2+((3*i+row*2)%4)],2)
        b.eased((0,-.616,4.571),(w+1.547,2.033,.736),.241,farm.ledge[4],n=1)
        n=22 if j%2 else 18
        for i in range(n):
            x=w*((i+.5)/n-.5)
            b.box(x,-.411,20.491,w/n-.024,.449,31.411,board[3+(i*7+j)%5%2])
            if i:
                b.box(x-w/(2*n),-.774,20.491,.436,.442,31.412,board[4+i%2])
            if j==0 and i%3:
                z=6.843+2.247*sin(i*2.343)
                b.relief([(x-.91,z),(x-.793,z+.963),(x-.349,z+1.814),
                          (x-.526,z+.218)],-.64,.023,board[2 if i%2 else 5])
        for s in (-1,1):
            b.box(s*(w/2-.376),-.854,20.381,1.655,1.431,31.371,trim[4])
            b.box(s*(w/2-.379),-.912,6.047,1.961,1.621,2.553,trim[2])
        b.box(0,-1.072,35.269,w+1.263,1.342,1.775,trim[4])
        b.box(0,-1.266,34.123,w+.986,1.115,.526,board[0])
        if j%2:
            for x in (-23.872,-7.937,7.937,23.872):
                sash(b,x,-.407,21.143,7.916,10.912)
                ice.eased((x,-1.833,27.967),(10.816,2.719,1.011),.359,snow[5],n=2)
            for i in range(13):
                x=w*((i+.5)/13-.5)
                b.box(x,-1.62,35.124,.886,3.456,1.402,tin[1])
                b.box(x,-2.736,34.977,.844,.627,.732,trim[3])
        else:
            for x in (-17.777,0,17.777):
                if j == 0 and x > 0:
                    continue
                sash(b,x,-.447,20.833,10.133,12.117)
                ice.eased((x,-2.136,28.325),(13.272,2.898,.982),.433,snow[6],n=2)
                ice.eased((x,-2.981,14.637),(12.478,1.738,.632),.341,snow[5],n=2)
            for x in (-8.816,8.816):
                b.box(x,-.983,20.412,1.222,1.184,30.726,board[2])
                b.box(x,-1.302,20.46,.842,.843,30.632,trim[4])
    rotate(b)
    rotate(ice)


def ends(b):
    for side,y in ((0,front),(1,rear)):
        rotate(b,pi*side,(cx,y,0))
        # The gable is open at the loft. Shadow and the backs of the joists
        # are modelled inside; the bales sit on the projecting oak deck.
        arch=[(-29.013,35.596),(-20.821,55.396),(0,64.448),(20.821,55.396),(29.013,35.596)]
        if side:
            b.relief(arch,1.723,2.038,board[3])
        else:
            b.relief([(-11.186,35.6),(-11.186,54.633),(11.186,54.633),(11.186,35.6)],8.857,.735,c.walnut[0])
            for s in (-1,1):
                b.box(s*10.982,4.01,45.518,1.123,8.97,20.391,c.walnut[1])
                b.relief([(s*29.018,35.601),(s*20.821,55.396),(s*10.663,55.397),
                          (s*10.663,35.601)],1.126,1.458,board[3])
            b.relief([(-20.822,54.23),(-20.821,55.396),(0,64.45),(20.821,55.396),(20.822,54.23)],
                     1.126,1.458,board[3])
            b.box(0,3.441,37.497,22.721,11.749,3.411,board[2])
            b.box(0,3.249,54.786,22.18,9.606,1.868,c.walnut[1])
        for j in range(-8,9):
            x=3.177*j
            z0=35.638 if abs(x)>10.601 or side else 54.367
            z1=min(64.143-.431*abs(x),55.113+(20.464-abs(x))*2.282)
            b.box(x,-.509,(z0+z1)*.5,.372,.397,z1-z0,board[5])
        for k in range(4):
            x,z=roof[k]
            u,h=roof[k+1]
            brace(b,(x,-2.54,z),(u,-2.54,h),2.144,1.523,trim[5])
            brace(b,(x,-2.37,z-1.326),(u,-2.37,h-1.326),.542,1.019,board[1])
        for x,z in [roof[1],roof[3]]:
            b.bore((x,-2.886,z),(x,-3.533,z),1.281,trim[4],8)
            b.bore((x,-3.534,z),(x,-3.822,z),.492,tin[2],7)
        if side:
            star(b,(0,-2.611,48.046),8.949,c.gold)
    rotate(b)


def loft(b,ice):
    rotate(b,0,(cx,front,0))
    rotate(ice,0,(cx,front,0))
    for s in (-1,1):
        x=15.084*s
        b.front((x,-.909,46.559),(7.151,1.283,13.754),.215,board[0],1)
        for i in range(4):
            b.box(x+(i-1.5)*1.536,-1.412,46.598,1.453,.76,13.12,board[2+i%2])
        for j in (-1,1):
            b.box(x+j*3.209,-1.986,46.621,.701,.542,13.625,trim[4])
            b.box(x,-2.049,46.621+j*6.392,6.782,.589,.828,trim[5])
            brace(b,(x+j*2.987,-2.022,40.353),(x-j*2.987,-2.022,52.639),
                  .911,.427,trim[4+(j==1)])
            b.box(x-s*2.051,-2.381,46.621+j*5.567,2.292,.453,.695,c.iron[2])
            b.bore((x-s*1.189,-2.481,46.621+j*5.566),(x-s*1.189,-2.793,46.621+j*5.566),
                   .209,c.gold[2],7)
        ice.eased((x,-1.677,53.637),(7.146,2.394,.771),.296,snow[5])
        b.box(s*10.722,-1.473,46.478,1.309,2.076,16.237,trim[5])
        b.box(s*9.681,-1.071,45.929,.821,1.154,14.511,c.oak[2])
        b.eased((s*8.638,-2.727,36.638),(1.389,1.29,4.09),.121,c.oak[3],
                n=1,turn=Matrix.Rotation(.542,3,"X"))
        b.bore((s*9.194,-.818,35.357),(s*9.194,-3.818,38.661),.46,c.walnut[3],6)
    b.eased((0,1.991,38.893),(23.111,13.934,1.492),.18,c.oak[2],n=1)
    b.box(0,-4.653,39.164,23.792,1.181,1.122,c.oak[5])
    b.box(0,-1.983,54.549,23.864,1.464,1.465,trim[4])
    b.box(0,-2.192,55.527,25.114,1.487,.727,trim[5])
    for x in (-8.984,-6.563,6.563,8.984):
        b.bore((x,-5.133,39.166),(x,-5.424,39.166),.198,c.iron[2],7)
    for i in range(2):
        for j in range(2):
            bale(b,(cx+(4.944 if j else -5.082),front-.774+i*5.939,39.697),.982,
                 (.032 if j else -.063)+(.007*i),farm,2*i+j)
    bale(b,(cx-2.493,front+.325,44.592),.974,-.079,farm,3)
    bale(b,(cx+5.238,front-.324,44.594),.784,.134,farm,4)
    for i in range(16):
        x=9.343*sin(i*2.591)
        y=front-3.547+sin(i*1.094)*.713
        b.bore((cx+x,y,39.853),(cx+x+.733*cos(i),y-2.296,39.736-.691*(i%3==1)),
               .123,farm.wheat[4+i%3],5,.049)
    # A steel loft beam with a travelling block, two parted runs of
    # hemp rope and a curved hook hanging beyond the working platform.
    rotate(b,0,(cx,front,0))
    b.box(0,-4.239,58.919,2.927,12.937,1.879,c.oak[3])
    b.box(0,-4.116,57.746,1.129,13.346,.681,c.iron[1])
    b.box(0,-4.267,57.244,2.324,13.28,.461,c.iron[3])
    for s in (-1,1):
        b.bore((s*1.219,-9.966,58.728),(s*1.692,-9.966,58.728),.391,c.iron[3],8)
        b.bend([(s*.735,-9.499,57.597),(s*1.363,-9.499,56.914),(s*1.338,-9.486,55.336)],
               .343,c.iron[2])
        b.bore((s*1.188,-9.536,55.131),(s*1.122,-9.571,49.625),.155,c.ash[5],6)
    b.lathe((0,-9.456,55.339),[(-1.473,1.376,c.iron[1]),(-1.129,1.408,c.gold[3]),
        (-.813,.953,c.iron[3]),(.834,.953,c.iron[2]),(1.146,1.397,c.gold[3]),(1.479,1.362,c.iron[1])],14,Y)
    b.bore((0,-11.246,55.337),(0,-10.823,55.337),.462,c.gold[5],8)
    b.front((0,-9.516,49.66),(2.92,2.064,2.813),.896,c.oak[2])
    b.front((0,-10.594,49.65),(1.267,.322,2.826),.261,c.iron[2])
    b.bore((0,-10.97,49.661),(0,-10.66,49.661),.393,c.gold[4],8)
    b.bend([(0,-9.686,48.381),(0,-9.686,47.711),(.812,-9.686,47.236),
            (.971,-9.686,46.465),(.331,-9.686,45.836),(-.493,-9.686,45.934),
            (-.96,-9.686,46.647),(-.782,-9.686,47.012)],.334,c.iron[3],8)
    rotate(b)
    rotate(ice)


def gambrel(b,ice):
    rotate(b,0,(cx,0,0))
    rotate(ice,0,(cx,0,0))
    for j in range(4):
        a=Vector((roof[j][0],front-2.66,roof[j][1]))
        q=Vector((roof[j+1][0],front-2.66,roof[j+1][1]))
        v=q-a
        run=Y*(rear-front+5.322)
        n=v.normalized().cross(Y)
        b.prism([a-n*1.476,q-n*1.476,q+run-n*1.476,a+run-n*1.476],n*1.631,tin[1])
        # Long folded panels joined by a rolled standing seam. Hipped
        # corners use a separate cap so no daylight leaks at the fold.
        for i in range(14):
            p=a+run*(i/14)
            d=q+run*(i/14)
            u=run/14
            b.prism([p,d,d+u,p+u],n*.267,tin[2+(i*19+j*3)%7//5+(j in (1,2))])
            b.bore(p+n*.321,d+n*.321,.289,tin[4+(j in (1,2))],7)
            if j in (0,3) and i%3==2:
                z=(.862 if j==3 else .133)
                for k in range(2):
                    edge=p+u*(.3+.418*k)+v*z+n*.492
                    b.bore(edge,edge+n*.373,.227,zinc[3],7)
        b.bore(a+n*.094,a+n*.094+run,.736,tin[3],8)
        if j==3:
            b.bore(q+n*.094,q+n*.094+run,.736,tin[3],8)
        if j in (1,2):
            # Variable thickness along the ridge, with draped edges.
            last=None
            for k in range(17):
                t=k/16
                root=a+run*(.002+.996*t)
                h=1.642+.29*sin(27*t+j)+.186*sin(8*t)
                line=ice.verts(root+v*x+n*rise for x,rise in
                        [(.002,.168),(.0,h*.556),(.04,h),(.687,h*1.061),(.974,h),(.998,h*.51),(.997,.121)])
                if last:
                    for i in range(len(line)-1):
                        ice.face([last[i],last[i+1],line[i+1],line[i]],snow[[3,5,6,5,4,3][i]])
                else:
                    ice.face(line,snow[4])
                last=line
            ice.face(last[::-1],snow[4])
        else:
            start,end=(q,a) if j==0 else (a,q)
            last=None
            for k in range(71):
                t=k/70
                edge=.113+.082*(1+cos(27.611*t+j))+.082*(1+cos(8.51*t+j))
                edge+=.084*max(.0,cos(88*t))**2
                glaze=1.019+.282*sin(t*28+j)
                section=ice.verts(start.lerp(end,runoff)+run*t+n*h for runoff,h in
                        [(-.028,.159),(-.025,1.402),(.018,1.692),
                         (edge-.048,glaze+.137),(edge-.013,glaze),(edge,.65),(edge-.005,.018)])
                if last:
                    for h in range(len(section)-1):
                        face=[last[h],last[h+1],section[h+1],section[h]]
                        ice.face(face[::-1] if j==0 else face,snow[[4,6,6,5,4,3][h]])
                else:ice.face(section if j==3 else section[::-1],snow[4])
                last=section
            ice.face(last[::-1] if j==3 else last,snow[4])
            for k in range(14):
                if (k+j)%3==1:continue
                p=start+run*((k+.56)/14)+n*1.211
                length=1.398+.974*cos(k*2.11+.411*j)
                tip=p.lerp(p+end-start,.231)+Z*.68
                # Frost ridges between the folded seams.
                ice.bore(p,tip,.282,snow[5],6,.086)
                e=end+run*((k+.46)/14)+n*.341
                ice.bore(e,e-Z*length,.294,snow[4+k%3],6,.028)
    b.bore((0,front-2.891,65.236),(0,rear+3.203,65.236),1.171,tin[4],10)
    ice.bore((0,front-2.711,65.974),(0,rear+2.731,65.974),1.115,snow[6],12)
    # Timber-ended hay hood at the front of the peak.
    for s in (-1,1):
        low=Vector((s*10.456,hood,60.437))
        ridge=Vector((0,hood,65.578))
        loop=[low,ridge,ridge+Y*8.313,low+Y*8.313]
        b.prism(loop[::-1] if s>0 else loop,Z*1.092,tin[3])
        ice.prism([p+Z*1.001 for p in (loop[::-1] if s>0 else loop)],Z*1.143,snow[6])
        brace(b,low,ridge,1.797,1.226,trim[5])
        b.bore(low+Z*1.066,low+Y*7.396+Z*1.066,.396,tin[4],7)
        b.bore((s*8.631,front-1.617,55.224),(s*7.733,hood+.344,61.319),.684,trim[3],7)
    b.bore((0,hood-.353,66.312),(0,front-1.883,66.312),.543,tin[4],8)
    b.bore((0,hood-.534,65.612),(0,hood-1.197,65.612),1.32,trim[4],8)
    b.relief([(-5.016,62.448),(0,64.929),(5.016,62.448),(0,59.974)],hood+.381,.86,board[2])
    star(b,(0,hood-.59,62.449),2.294,c.gold)
    rotate(b)
    rotate(ice)


def vent(b,ice):
    # A slatted cupola and north star wind vane, aligned to the roof ridge.
    p=Vector((cx,4.616,0))
    b.eased(p+Z*65.482,(11.674,11.674,5.957),.234,board[1],n=1)
    b.eased(p+Z*66.814,(13.286,13.286,1.187),.331,trim[4],n=2)
    b.eased(p+Z*70.289,(10.622,10.622,6.281),.318,c.iron[0],n=1)
    for k in range(4):
        rotate(b,k*pi/2,p)
        for j in range(4):
            b.eased((0,-5.456,68.058+j*1.232),(9.346,1.39,.623),.117,board[4],
                    turn=Matrix.Rotation(.326,3,"X"),n=1)
        b.box(5.083,-5.031,70.331,1.198,1.196,6.105,trim[5])
        b.box(0,-5.413,73.364,11.841,1.886,.974,trim[4])
        b.bore((6.917,-6.917,74.354),(0,0,79.168),.441,tin[5],6)
    rotate(b)
    for model,z,r,h,pal in [(b,73.595,7.31,5.77,tin),(ice,74.479,7.11,5.899,snow)]:
        ring=model.verts(p+Vector((a*r,q*r,z)) for a,q in [(-1,-1),(1,-1),(1,1),(-1,1)])
        rim=model.verts(p+Vector((a*r,q*r,z+.613)) for a,q in [(-1,-1),(1,-1),(1,1),(-1,1)])
        apex=model.verts([p+Z*(z+h)])[0]
        model.face(ring[::-1],pal[1])
        model.connect(ring,rim,pal[3])
        for i in range(4):
            model.face([rim[i-1],rim[i],apex],pal[4+i%2])
    b.bore(p+Z*78.76,p+Z*88.427,.273,c.iron[2],8,.176)
    bead(b,p+Z*78.934,Z*2.331,1.084,c.gold[3:5],9)
    rotate(b,-.316,p)
    b.bore((-5.127,0,84.421),(4.793,0,84.421),.245,c.gold[3],7)
    b.relief([(-6.945,84.42),(-4.442,83.108),(-4.467,85.764)],.284,.533,c.gold[4])
    for s in (-1,1):
        b.relief([(2.117,84.421),(3.848,84.42+s*1.545),(6.116,84.42+s*1.545),
                  (4.86,84.42)],.228,.512,c.gold[4])
    star(b,(0,-.138,87.631),1.864,c.gold)
    rotate(b)


def tank(b,ice):
    rotate(b,0,silo)
    rotate(ice,0,silo)
    b.lathe((0,0,0),[(-.158,13.016,farm.ledge[1]),(2.476,13.016,farm.ledge[3]),
                        (3.112,12.583,farm.ledge[4]),(3.334,12.011,farm.ledge[2])],32)
    for j in range(32):
        a=tau*j/32
        t=ray(a)
        low=ray(a-pi/32)
        high=ray(a+pi/32)
        loop=[11.694*low,12.074*low,12.246*low.lerp(t,.14),12.246*high.lerp(t,.14),
              12.074*high,11.694*high]
        b.prism([p+Z*2.984 for p in loop],Z*63.624,trim[2+(j*7%9)//4])
        if j%3==2:
            b.bore(t*12.216+Z*4.174,t*12.216+Z*(18.011+j%8),.172,trim[2],5,.027)
    for i,z in enumerate([3.427,6.891,11.417,16.989,23.345,30.439,38.716,47.236,56.116,64.981,66.539]):
        b.lathe(Z*z,[(-.568,12.21,farm.ledge[1]),(-.358,12.58,zinc[1]),
             (.059,12.678,zinc[2]),(.326,12.478,zinc[5]),(.416,12.16,zinc[3])],32)
        for angle in (.634,-.867,-2.337):
            a=ray(angle)
            q=a*12.562+Z*z
            b.bore(q,q+a*.619,.478,c.iron[3],7,.352)
    # Standing seams in the dome run up to the fill cap.
    def dome(a,t):
        return ray(a)*(12.876*cos(t))+Z*(67.356+11.864*sin(t))
    b.lathe(Z*66.213,[(0,12.118,tin[1]),(.351,13.132,tin[2]),(1.247,13.186,tin[3]),
            (1.585,12.852,zinc[4])],32)
    shell=[(67.356+11.864*sin(j*pi/18),12.876*cos(j*pi/18),zinc[2+(j>2)]) for j in range(9)]
    b.lathe((0,0,0),shell,32)
    for j in range(16):
        a=j*tau/16
        b.bend([dome(a,i*pi/18) for i in range(9)],.237,zinc[5],6)
    ice.lathe((0,0,0),[(71.353,12.462,snow[3]),(72.693,12.259,snow[4]),(74.197,11.664,snow[5]),
                     (76.616,9.461,snow[5]),(78.412,7.014,snow[6]),(79.843,2.144,snow[6])],32)
    b.lathe(Z*78.453,[(-.243,2.97,tin[1]),(.527,3.236,zinc[2]),(1.426,3.04,tin[3]),
             (1.613,2.392,tin[2]),(3.066,2.392,zinc[2]),(3.321,3.146,zinc[4]),
             (3.886,3.226,zinc[5]),(4.647,1.411,tin[3]),(4.813,.674,tin[4])],18)
    ice.lathe(Z*81.991,[(.0,3.216,snow[4]),(.811,3.019,snow[6]),(1.737,.614,snow[6])],16)
    # A grain pipe dives over the north shoulder.
    b.bend([(-6.918,11.13,2.112),(-6.918,11.13,67.752),(-6.873,11.119,77.819),
            (-5.788,10.147,79.169),(-3.293,6.986,80.196),(0,1.4,80.363)],.868,tin[3],10)
    for z in (4,24,46,66):
        b.bore((-6.918,11.13,z),(-6.918,11.13,z+1.278),1.282,zinc[4],9)
    rotate(b)
    rotate(ice)


def ladder(b):
    a=-1.241
    p=silo+ray(a)*13.419
    rotate(b,a+pi/2,p)
    for s in (-1,1):
        x=2.076*s
        b.bend([(x,0,2.66),(x,0,68.141),(x,.258,69.857),(x,1.369,70.562),(x,2.2,70.297),
                (x,3.311,68.893)],.346,tin[2],8)
        for h in (5.091,16.452,31.211,47.427,64.512):
            b.bore((x,-.238,h),(x,1.984,h),.438,zinc[1],7)
    for j in range(22):
        z=3.43+2.974*j
        b.bore((-2.133,-.171,z),(2.133,-.171,z),.213,zinc[3],7)
    for i in range(6):
        z=25.436+8.477*i
        b.bend([(2.337*cos(k*pi/12),-.293-3.556*sin(k*pi/12),z) for k in range(13)],
               .204,tin[2],6)
    for k in (2,6,10):
        x=2.337*cos(k*pi/12)
        y=-.293-3.556*sin(k*pi/12)
        b.bore((x,y,25.434),(x,y,67.847),.16,zinc[1],6)
    rotate(b)


def cart(b,ice):
    o=Vector((29.221,-35.31,0))
    for s in (-1,1):
        x=o.x+9.131*s
        p=Vector((x,o.y,5.883))
        b.hoop(p,5.271,.517,c.iron[2],X,22)
        b.hoop(p,4.719,.61,c.oak[2],X,20,6)
        for j in range(10):
            a=tau*j/10
            radial=Y*cos(a)+Z*sin(a)
            b.bore(p+radial*.848,p+radial*4.624,.346,c.oak[4],6,.261)
        b.bore(p-X*1.461,p+X*1.469,1.277,c.oak[2],10)
        b.bore(p+X*1.452*s,p+X*1.711*s,.734,c.iron[2],7)
    b.bore(o-X*10.017+Z*5.874,o+X*10.017+Z*5.874,.648,c.iron[2],9)
    rotate(b,0,o)
    for i in range(5):
        b.eased(((i-2)*3.076,0,7.148),(3.028,20.575,1.012),.164,c.oak[3+i%2],n=1)
    for s in (-1,1):
        b.box(4.763*s,0,6.33,1.286,20.561,1.367,c.walnut[2])
        b.box(4.763*s,14.116,4.759,1.01,13.442,1.244,c.oak[2])
        b.bore((4.763*s,15,5.119),(4.763*s,16.159,.063),.592,c.walnut[2],6)
        for i in (-1,0,1):
            b.box(7.193*s,8.95*i,10.297,1.187,1.152,6.833,c.walnut[2])
        for i in range(2):
            b.box(7.558*s,0,8.711+i*2.686,.882,20.618,1.697,board[3+i])
            b.box(0,9.817*s,8.711+i*2.686,15.539,.814,1.697,c.oak[4-i])
    rotate(b)
    for i,(x,y,h,a) in enumerate([(-.67,-5.715,7.696,-.12),(1.612,1.741,7.699,.063),
                                   (.164,6.684,7.71,.034),(.694,-1.118,12.838,.429)]):
        bale(b,(o.x+x,o.y+y,h),1.03,a,farm,i)
    ice.eased(o+Z*18.128-Y*1.181,(10.652,6.259,1.066),.459,snow[5],turn=Matrix.Rotation(.429,3,"Z"))


def enclosure(b,ice):
    for i in range(8):
        if i == 4:
            continue
        x=-43.871+12.496*i
        z=9.752+.323*sin(i*4.472)
        b.eased((x,-51.714,z*.5),(2.084,2.127,z),.22,c.walnut[3+i%2],n=1)
        b.eased((x,-51.714,z-.011),(2.313,2.337,.837),.192,c.oak[4],n=2)
        ice.eased((x,-51.715,z+.591),(2.72,2.748,1.128),.587,snow[6],n=3)
        for j in range(2):
            zrail=3.341+4.117*j
            if i not in (3,7):
                b.eased((x+6.245,-52.861,zrail),(12.374,1.117,1.873),.132,c.oak[3+j],n=1)
                ice.eased((x+6.247,-52.856,zrail+1.036),(12.496,1.572,.882),.381,snow[6],n=2)
            for s in (-1,1):
                b.bore((x+.481*s,-53.268,zrail),(x+.481*s,-53.621,zrail),.166,c.iron[1],6)
    for j,(x,y) in enumerate([(-41.369,-46.16),(-36.814,-47.497),(-35.712,-36.044),
                (-21.845,-35.494),(-6.19,-34.317),(-12.667,-42.784),(20.938,-50.256),
                (43.11,-48.317),(32.439,-4.366),(-44.681,-22.991),(27.488,29.666)]):
        yard_grass(b,(x,y,.029),farm,j,.914 + .16*cos(j))
        ice.eased((x,y,.191),(6.471,3.618,1.452),1.447,snow[5],n=2)


def press_door(b,ice):
    # The press sits below the right-hand bay. Follow the hinge of tile
    # (47,11) through the paddock, with a full movement square between posts.
    x=8.
    y=front-1.909
    b.front((x,y,13.76),(17.452,2.224,27.42),.38,trim[5],2)
    b.front((x,y-1.341,12.876),(15.217,1.173,25.753),.26,c.iron[1],1)
    for sign in (-1,1):
        leaf=x+sign*3.625
        for j in range(4):
            b.box(leaf+(j-1.5)*1.773,y-2.031,12.146,1.69,.988,22.757,board[3+(j%2)])
        for z in (2.4,12.6,22.874):
            b.box(leaf,y-2.81,z,7.173,.754,.965,trim[4])
        for z in (2.67,12.83):
            b.bore((leaf-3.183*sign,y-2.904,z),(leaf+3.183*sign,y-2.904,z+9.762),.562,trim[4],6)
            b.bore((leaf+3.183*sign,y-2.903,z),(leaf-3.183*sign,y-2.903,z+9.762),.553,trim[3],6)
        b.bend([(x+sign*1.184,y-3.1,9.742),(x+sign*1.184,y-4.051,9.856),
                (x+sign*1.184,y-4.051,12.28),(x+sign*1.184,y-3.11,12.37)],.216,c.iron[2],6)
    b.eased((x,y-2.253,27.573),(19.361,6.461,1.324),.236,tin[4])
    ice.eased((x,y-2.301,28.264),(19.832,6.649,1.378),.642,snow[6])
    for j in range(9):
        y0=-39.913-j*2.737
        b.eased((x,y0,.397),(16.647,2.691,.787),.145,c.oak[2+j%3],1)
        for side in (-1,1):
            b.bore((x+6.82*side,y0,.704),(x+6.82*side,y0,.848),.136,c.iron[2],6)
    b.eased((x,-38.422,1.056),(17.673,3.176,.833),.237,farm.ledge[4])
    # The enamel orchard sign hangs in the center of the door head.
    b.bore((x,y-1.583,30.86),(x,y-3.063,30.86),3.817,trim[5],18)
    for side in (-1,1):
        b.bore((x+.834*side,y-3.057,30.571),(x+.834*side,y-3.581,30.571),1.614,c.red[4],10)
    b.bore((x,y-3.3,31.41),(x-.422,y-3.4,33.454),.28,c.walnut[2],6)
    b.bore((x,y-3.33,32.169),(x+1.644,y-3.24,33.243),.548,c.leaf[3],6,.088)


def farmyard():
    b=Joinery("Barn",c)
    ice=Joinery("BarnSnow",c)
    sides(b,ice)
    ends(b)
    loft(b,ice)
    gambrel(b,ice)
    vent(b,ice)
    tank(b,ice)
    ladder(b)
    cart(b,ice)
    enclosure(b,ice)
    press_door(b,ice)
    b.finish()
    ice.finish()


farmyard()
export(MODELS/"northstar_furnishings"/"nelson.glb")
bpy.context.preferences.filepaths.save_version=0
bpy.data.objects["BarnSnow"].hide_set(True)
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/"nelson.blend"),compress=True)
