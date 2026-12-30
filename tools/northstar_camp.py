"""Birch frames, mortised worktables and quilted linen at Pine Camp."""
from math import cos, pi, sin, tau

from mathutils import Matrix, Vector
from northstar_art import ray
from northstar_housewares import Joinery, X, Y, Z


def table(b,width,depth,height,trim,wood,drawer=True):
    c=b.c
    w=width*.5-1.782
    d=depth*.5-1.825
    b.eased((0,0,height-1.328),(width-1.212,depth-1.21,.948),.418,trim[2])
    b.eased((0,0,height-.674),(width,depth,.826),.869,wood[3])
    count=max(3,int(depth/4))
    run=(depth-.486)/count
    for j in range(count):
        b.eased((0,run*(j-(count-1)*.5),height-.174),
                (width-.43,run-.027,.348),.131,wood[4+(j%3==1)],n=2)
    rail=min(2.062,height*.263)
    for s in (-1,1):
        b.box(s*w,0,height-2.622,1.298,depth-3.34,2.327,trim[3])
        b.box(0,s*d,height-2.571,2*w,1.168,2.301,trim[2])
        b.bore((s*w,-d,rail),(s*w,d,rail),.411,wood[3],8)
        for z in (-d,d):
            b.lathe((s*w,z,0),[(0,.73,trim[0]),(.3,.94,trim[2]),(.73,.932,trim[4]),
                    (1.16,.746,trim[3]),(rail,.793,trim[3]),(max(rail+.077,height-4.01),1.025,trim[4]),
                    (max(rail+.156,height-3.779),1.131,c.gold[4]),(height-1.671,1.11,trim[3])],10)
    if drawer:
        count=2 if width>41 else 1
        for i in range(count):
            b.drawer((width-.938)*(i-(count-1)*.5)/count,-d-.849,height-2.71,
                     (width-6.48)/count,2.283,wood,2 if width/count>24 else 1)
    b.bore((-w,0,rail),(w,0,rail),.469,trim[2],8)


def bed(c):
    b=Joinery("Bunk",c)
    for s in (-1,1):
        h=16.572 if s==1 else 6.017
        b.eased((0,s*14.49,h*.5+1.636),(29.086,1.531,h-3.271),.542,c.walnut[3])
        for x in (-14.17,14.17):
            b.lathe((x,14.36*s,0),[(0,.94,c.walnut[2]),(.45,1.15,c.ash[4]),(1.677,.88,c.ash[3]),
                (2.325,1.136,c.ash[4]),(h-.34,1.082,c.ash[4]),(h,.96,c.gold[5]),(h+.315,.7,c.ash[2]),
                (h+.856,1.076,c.ash[4]),(h+1.423,.673,c.ash[5]),(h+1.497,.321,c.gold[4])],11)
        b.eased((s*13.956,0,3.937),(1.53,28.64,3.462),.286,c.walnut[4])
        b.box(s*14.758,0,4.72,.093,27.68,.329,c.oak[5])
        b.drawer(s*6.598,-15.293,3.607,12.441,3.539,c.walnut)
        b.front((s*6.42,13.711,12.054),(12.211,.519,6.314),.83,c.oak[4])
        b.front((s*6.42,13.371,12.054),(10.592,.326,4.891),.66,c.ash[4])
        b.front((s*6.42,13.149,12.054),(9.804,.159,4.04),.524,c.oak[5])
    b.eased((0,14.481,16.438),(28.338,2.119,1.105),.38,c.walnut[4])
    b.eased((0,0,5.62),(27.714,27.682,2.207),1.096,c.ash[3])
    b.eased((0,-.089,7.435),(26.682,27.239,3.274),1.045,c.wool[5],edge=.632)
    b.cushion((-4.229,9.3,10.294),15.696,7.139,3.655,c.wool[7],c.wool[4],
              Matrix.Rotation(.198,3,'X')@Matrix.Rotation(.036,3,'Z'))
    b.cushion((6.7,9.272,10.026),9.232,6.936,3.131,c.wool[5],c.wool[2],
              Matrix.Rotation(.322,3,'X')@Matrix.Rotation(-.068,3,'Z'))
    b.finish()


def tucked(u,v):
    """Cloth turns over the corners of the mattress, with a piped hem."""
    x=abs(u)
    edge=max(0.,x-12.148)
    angle=min(edge*.612,pi/2)
    tail=max(0.,edge-2.566)
    x=min(x,12.148)+1.634*sin(angle)+tail*(.198+.065*sin(v*1.562))
    end=max(0.,v-17.901)
    a=min(end*.634,pi/2)
    foot=max(0.,end-2.476)
    y=min(v,17.901)+1.577*sin(a)+foot*.217
    drop=max(edge, end)
    h=10.014-1.64*(1.-cos(min(pi/2,.619*drop)))-max(0.,drop-2.528)
    h+=.129*cos(1.492*u)*cos(.753*v)+.144*sin(.462*v+.136*u)
    h+=.247*max(0.,1.-abs(u)/13.)+.287*max(0.,1.-v/2.)
    return Vector((x if u>=0 else -x,5.569-y,h))


def ribbon(b,x,y,h):
    c=b.c
    q=Vector((x,y,h))
    for s in (-1,1):
        loop=[(s*u,v,.05) for u,v in ((.016,0),(.528,-4.55),(1.196,-3.65),(2.18,-4.595),(1.452,.16))]
        b.prism([q+Vector(t) for t in loop[::s]],Z*.176,c.sky[4 if s==1 else 5])
    b.lathe(q,[(.167,1.728,c.sky[1]),(.319,2.0,c.sky[3]),(.517,1.518,c.sky[5]),
               (.68,1.414,c.ivory[3]),(.734,1.311,c.ivory[6])],18)
    for j in range(11):
        p=q+ray(j*tau/11)*1.73
        b.bore(p+Z*.241,p+Z*.505,.546,c.sky[3+j%2],8)
    points=[(-.549,.414),(-.369,.745),(.358,.761),(.554,.497),(.494,.136),
            (-.481,-.613),(-.47,-.709),(.642,-.691)]
    b.bend([q+Vector((u,v,.792)) for u,v in points],.169,c.sky[2],7)


def print_mark(b,x0,y0,a,s):
    # Three toes and the broad web of the Dartduck field sculpt.
    c=b.c
    cast=Matrix.Rotation(a,3,'Z')
    def pt(x,y):
        p=Vector((x0,y0,0))+cast@Vector((x,y,0))*s
        return tucked(p.x,5.569-p.y)+Z*.061
    rim=[(-.326,-.87),(-1.339,.678),(-1.257,.858),(-.479,.581),(-.114,1.533),
         (.146,1.457),(.476,.623),(1.32,.93),(1.479,.714),(.461,-.844),(.201,-1.141)]
    # Conform the center to the cloth too, so the print reads as a stain.
    for a,d in zip(rim,rim[1:]+rim[:1]):
        b.panel([pt(*d),pt(*a),pt(0.,0.)],c.walnut[2])
    for x,y,r in ((.416,-1.393,.152),(-1.44,-.271,.113),(-1.096,-.856,.107),(1.421,.14,.208)):
        b.bore(pt(x,y),pt(x,y)+Z*.033,r*s,c.walnut[2],7)


def cover(c,name,cloth,contrast,kind):
    b=Joinery(name,c)
    # Warp and weft share a grid across the two folded corners. Assign
    # contrast colors to the individual sewn triangles along each bias.
    w,h=32,22
    rows=[]
    for j in range(h+1):
        rows.append(b.verts(tucked(18.37*(i*2/w-1),23.51*j/h) for i in range(w+1)))
    for i in range(w):
        for j in range(h):
            a,p,q,d=rows[j][i],rows[j][i+1],rows[j+1][i+1],rows[j+1][i]
            u,v=(i//4),(j//4)
            tone=(u+v)%2
            dark=cloth[2+tone]
            high=contrast[4+tone]
            if kind==0:
                dark,high=(cloth[3],cloth[5]) if not tone else (contrast[4],c.wool[5])
            elif kind==1:
                dark,high=(contrast[4],cloth[5]) if v%2 else (cloth[2],cloth[3])
            elif kind==2:
                dark,high=(cloth[3+tone],c.wool[5]) if v in (0,3) else (cloth[4],cloth[5])
            if min(i,w-1-i,j,h-1-j)==0:
                dark=high=cloth[1]
            elif j in (1,2):
                dark=high=c.wool[5] if j==1 else contrast[4]
            if (i//2+j//2)%2:
                b.face([a,d,q],dark)
                b.face([a,q,p],high if i%2==j%2 else dark)
            else:
                b.face([a,d,p],high)
                b.face([p,d,q],dark if i%2!=j%2 else high)
    for side in (-1,1):
        b.bend([tucked(side*18.37,v*23.51/h) for v in range(h+1)],.141,cloth[3],6)
    for v in (0,23.51):
        b.bend([tucked(18.37*(i*2/w-1),v) for i in range(w+1)],.194,cloth[4],6)
    for v in (1.595,16.187):
        for i in range(27):
            u=i-13
            b.bore(tucked(u,v)+Z*.115,tucked(u+.458,v)+Z*.115,.061,c.wool[6],5)
    if name=="RaceCover":
        ribbon(b,6.39,-3.014,10.36)
        print_mark(b,.697,-6.04,-.426,1.253)
    b.finish()
