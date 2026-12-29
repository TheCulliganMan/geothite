"""Four-sided masonry, shopfronts and mill tin for the northern town lots."""
from math import atan2, ceil, cos, pi, sin
from mathutils import Matrix, Vector

from northstar_art import paint, ramp
from northstar_farmstead import Farm, brace, casting, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


class District(Farm):
    def __init__(self,c):
        super().__init__(c)
        self.brick=ramp("Red River brick","402025 532126 732a24 8c3c2f a44932 b75b43 c77153 de8a67",.887)
        self.lime=ramp("Limestone","53484c 716153 938574 b19e83 cbb798 e1cfa9 f0ddbc ffecd4",.916)
        self.pane=ramp("Window","111831 182642 224561 276785 3893a7 52bfca 94dfdd d0f7e6",.191,.184)
        self.sage=ramp("Verdigris","122b34 123d43 145256 186863 298478 459e87 6ebb98 9bd1ae",.507,.219)
        self.sand=ramp("Sunwashed pine","69301d 8a4724 b46731 d08a43 df9e50 ebb366 f6c977 fedc98",.78)
        self.blue=ramp("Oil paint","171732 182946 24395b 2b5181 3a6da3 5896bc 82c2d6 b0e8eb",.518)
        self.warm=paint("Porch glow","ffca71",.34,0,.527)
        self.sea=paint("Fanlight","5be0da",.28,0,.438)


def outline(b,cap,rect,z,h,ink,over=.6,r=.333,snow=None):
    x,y,u,v=rect
    w=u-x+over*2
    d=v-y+over*2
    base=((x+u)*.5,(y+v)*.5)
    b.eased((*base,z+h*.5),(w,d,h),r,ink,n=2)
    if snow:
        cap.eased((*base,z+h+.554),(w+.231,d+.235,1.13),.925,snow,n=3)


def faces(rect):
    x,y,u,v=rect
    return ((0,(x,y,0),u-x),(pi/2,(u,y,0),v-y),
            (pi,(u,v,0),u-x),(-pi/2,(x,v,0),v-y))


def courses(b,m,rect,lo,hi,material=None,step=7.621,row=2.763,seed=1):
    x,y,u,v=rect
    color=material or m.brick
    b.box((x+u)*.5,(y+v)*.5,(lo+hi)*.5,u-x,v-y,hi-lo,color[2])
    rows=max(1,round((hi-lo)/row))
    pitch=(hi-lo)/rows
    for face,(a,p,width) in enumerate(faces(rect)):
        rotate(b,a,p)
        count=max(1,round(width/step))
        span=width/count
        for j in range(rows):
            left=-span*.5*((j+face)%2)
            z=lo+(j+.5)*pitch
            for i in range(count+1):
                x0=max(0.,left+i*span)
                x1=min(width,left+(i+1)*span)
                if x1-x0<.51:continue
                key=(j*257+i*61+i*j*31+face*791+seed*37)%113
                ix=3 if key<28 else 4 if key<91 else 5 if key<106 else 6
                b.box((x0+x1)*.5,-.052-key*.000274,z,x1-x0-.164,.298,pitch-.147,color[ix])
    rotate(b)


def lamp(b,m,x,y,z,ink=None):
    c=m.c
    case=ink or m.tin
    b.front((x,y,z+1.954),(1.896,1.152,3.218),.52,case[2],n=2)
    b.bend([(x,y,z+2.841),(x,y-1.545,z+3.625),(x,y-3.028,z+3.215),
            (x,y-3.028,z+1.717)],.324,case[4])
    q=Vector((x,y-3.028,z))
    b.lathe(q,[(-2.221,.263,case[2]),(-1.469,1.19,case[3]),(-1.19,1.07,case[2]),
               (1.149,1.407,c.cream),(1.192,1.897,case[1]),(1.476,1.891,case[3]),
               (2.421,.471,case[4]),(2.75,.307,c.gold[4])],n=8,smooth=False)
    for sign in (-1,1):
        b.bore(q+Vector((sign*.805,-.796,-1.308)),
               q+Vector((sign*1.043,-.988,1.292)),.116,case[2],6)


def shopdoor(b,m,x,y,painted,trim,*,z=1.35,double=False,glass=None):
    # Leaves fill the central movement cell. Handle, hinge straps, footplate
    # and transom stay on the same side of the datum as the facade.
    c=m.c
    w=16.742 if double else 13.638
    b.front((x,y,z+10.862),(w+3.124,2.024,22.368),.625,trim[2],n=2)
    b.front((x,y-.952,z+10.629),(w+1.036,1.133,21.374),.47,c.iron[0],2)
    b.box(x,y-1.53,z+19.974,w-.267,.211,2.621,glass or m.warm)
    for j in range(-2,3):
        b.box(x+j*w*.185,y-1.714,z+19.934,.299,.326,2.645,painted[2])
    b.box(x,y-1.541,z+18.43,w+.532,.931,.621,trim[5])
    b.eased((x,y-.861,z+21.954),(w+4.68,3.079,1.427),.472,trim[5],n=2)
    for s in (-1,1):
        at=x+s*(w*.5+1.153)
        b.eased((at,y-.903,z+10.82),(1.537,2.243,21.624),.193,trim[5],n=1)
        b.eased((at,y-.957,z+1.619),(2.244,2.573,3.477),.287,trim[3],n=2)
        b.box(at,y-1.135,z+20.31,2.136,2.31,.692,trim[4])
    for s in ((-1,1) if double else (0,)):
        cx=x+s*w*.25
        face=w*(.49 if double else 1.)-.39
        b.front((cx,y-1.57,z+9.151),(face,.953,17.485),.312,painted[2],2)
        b.front((cx,y-2.017,z+9.151),(face-.61,.363,16.91),.21,painted[4],2)
        b.front((cx,y-2.221,z+12.049),(face-1.986,.376,8.943),.461,painted[1],2)
        b.front((cx,y-2.397,z+12.061),(face-2.98,.164,7.819),.268,glass or m.pane[3],2)
        b.box(cx,y-2.501,z+12.067,face-2.392,.332,.454,painted[2])
        b.box(cx,y-2.486,z+12.054,.413,.324,8.317,painted[3])
        b.front((cx,y-2.293,z+4.224),(face-2.315,.28,4.618),.28,painted[2],1)
        b.front((cx,y-2.423,z+4.224),(face-3.173,.14,3.763),.19,painted[3],1)
        b.box(cx,y-2.183,z+.882,face-.812,.297,.797,c.gold[3])
        handle=cx+(-s if double else 1)*(face*.5-1.122)
        b.front((handle,y-2.628,z+7.554),(1.242,.237,3.412),.41,c.gold[3],2)
        b.bend([(handle,y-2.71,z+8.78),(handle,y-3.415,z+8.51),
                (handle,y-3.415,z+6.552),(handle,y-2.71,z+6.284)],.22,c.gold[5],8)
    for j in range(2):
        b.eased((x,y-2.431-j*1.559,z*(.72-j*.46)),
                (w+5.734+j*2.315,5.855+j*2.891,z*.54),.387,m.ledge[5-j],n=2)


def nameboard(b,m,text,x,y,z,s,ink,letters=None,frame=None):
    c=m.c
    width=s*(4.335*len(text)+4.866)
    b.front((x,y,z),(width,1.414,8.742*s),1.08*s,frame or c.gold[4],3)
    b.front((x,y-.743,z),(width-.946*s,.477,7.707*s),.683*s,ink,2)
    casting(b,text,lambda u,v:Vector((x+u*s,y-1.135,z+v*s)),letters or m.milk[6],s*.366)
    for sign in (-1,1):
        b.bore((x+sign*(width*.5-1.549*s),y-.925,z),
               (x+sign*(width*.5-1.549*s),y-1.279,z),.418*s,c.gold[5],8)


def seamed_roof(b,cap,m,rect,z,rise,roof,trim,bays=9):
    # Standing seams follow the slope, interrupted by a rolled ridge cap.
    x,y,u,v=rect
    h=(u-x)*.5
    d=v-y
    center=(u+x)*.5
    mid=(y+v)*.5
    midz=z+rise*.5
    slope=(h*h+rise*rise)**.5
    pitch=atan2(rise,h)
    b.relief([(x,z-.41),(center,z+rise),(u,z-.41)],v-.846,d-1.711,trim[3])
    for sign in (-1,1):
        turn=Matrix.Rotation(sign*pitch,3,"Y")
        p=Vector((center+sign*h*.5,mid,midz))
        normal=turn@Z
        b.eased(p,(slope+1.112,d,1.593),.295,roof[2],n=2,turn=turn)
        b.eased(p+normal*.741,(slope+.741,d-.293,.67),.132,roof[4],n=1,turn=turn)
        for j in range(bays+1):
            b.eased(p+normal*1.137+Y*(d-.523)*(j/bays-.5),
                    (slope+.577,.441,.483),.154,roof[5],n=1,turn=turn)
        for py in (y+.154,v-.154):
            b.eased((p.x,py,p.z),(slope+1.299,.891,2.244),.226,trim[5],n=2,turn=turn)
        cap.eased(p+normal*1.959,(slope+.269,d-.291,1.851),.743,m.snow[6],n=3,turn=turn)
    b.bore((center,y-.623,z+rise+.715),(center,v+.623,z+rise+.715),1.665,roof[3],10)
    for py in (y-.325,v+.325):
        b.front((center,py,z+rise+.183),(2.243,.333,2.934),.352,trim[5],2)
    cap.bore((center,y+.615,z+rise+1.819),(center,v-.615,z+rise+1.819),1.339,m.snow[6],10)


def clapboards(b,m,rect,z,h,wood,trim,width=2.867):
    x,y,u,v=rect
    b.box((x+u)/2,(y+v)/2,z+h/2,u-x,v-y,h,wood[1])
    rows=max(2,round(h/width))
    pitch=h/rows
    for f,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        for j in range(rows):
            ix=(j*7+f*13)%9
            k=3 if ix==3 else 5 if ix in (0,5) else 4
            b.eased((span/2,-.276,z+pitch*(j+.5)),(span-.52,.777,pitch+.112),.087,
                    wood[k],n=1,turn=Matrix.Rotation(-.113,3,"X"))
        for x in (.572,span-.572):
            b.box(x,-.222,z+h/2,1.937,1.241,h+.246,trim[4])
    rotate(b)


def shingled_pitch(b,cap,m,rect,z,rise,wood,roof,trim,*,seed=3,thaw=.31):
    from northstar_gothic import shingles
    left,y,right,v=rect
    m.slate=roof
    d=v-y
    x=(left+right)*.5
    w=right-left
    span=w*.5
    top=z+rise
    b.relief([(left+.912,z-.841),(x,top-.406),(right-.912,z-.841)],v-1.938,d-5.542,wood[2])
    count=round(w/3.23)
    for i in range(2,count-1):
        a=(i+.5)/count-.5
        h=rise*(1.-2*abs(a))-1.364
        if h<.7:continue
        b.box(x+a*w,y+3.444,z+(h-.813)*.5,w/count-.133,.844,h+.659,wood[3+i%2])
    for s in (-1,1):
        px=x+s*span
        shingles(b,cap,m,(px,y+1.436,z),(x,y+1.436,top),(0,d-1.922,0),
                 seed+int(s),max(5,round(span/4.391)),round(d/5.177),thaw=thaw)
        for py in (y+1.341,v-1.021):
            brace(b,(x,py,top-.972),(px,py,z-.922),2.521,2.428,wood[1])
            brace(b,(x,py-1.081,top-.997),(px,py-1.081,z-1.028),1.962,.756,trim[5])
            brace(b,(x,py-1.172,top-2.652),(px-s*3.147,py-1.172,z-1.953),.831,.566,trim[3])
        b.bore((px-s*.44,y+.712,z-1.713),(px-s*.44,v-.497,z-1.713),.916,roof[3],8)
    b.lathe((x,y+.641,top-1.621),[(0.,1.87,trim[3]),(.784,1.906,trim[5]),
                                   (1.103,1.463,roof[2]),(1.22,1.096,m.c.gold[3]),
                                   (1.632,.728,m.c.gold[5])],10,-Y)
    b.bore((x,y+.224,top-.087),(x,v-.284,top-.087),1.183,roof[4],10)
    cap.bore((x,y+.692,top+1.428),(x,v-.53,top+1.428),.984,m.snow[6],8)


def log_walls(b,m,rect,z,h,pine,row=2.793,seed=0):
    # Saddle notches overlap at the corners. Exposed log ends alternate by
    # half a course. The narrow dark core is chinking between the timbers.
    l,y,u,v=rect
    c=m.c
    rows=round(h/row)
    pitch=h/rows
    r=pitch*.547
    b.box((l+u)*.5,(y+v)*.5,z+h*.5,u-l+r*.561,v-y+r*.561,h,c.walnut[2])
    for f,(a,origin,span) in enumerate(faces(rect)):
        rotate(b,a,origin)
        end_axis=-X
        for j in range(rows):
            key=(f*11+j*31+j*f*5+seed*13)%61
            z0=z+pitch*(j+.434+.316*(f%2))
            color=pine[4 if key<35 else 3 if key<=54 else 5]
            start=-r*(1.762+.335*(j%2)+key*.00271)
            finish=span+r*(1.849+.223*((j+1)%2))
            b.bore((start,0,z0),(finish,0,z0),r,color,10,r*.996)
            for x,axis in ((start,end_axis),(finish,X)):
                b.lathe((x,0,z0),[(0.,r*.966,c.walnut[2]),(.158,r*.82,c.ash[5]),
                        (.172,r*.634,c.ash[4]),(.184,r*.471,c.ash[5]),
                        (.201,r*.231,c.ash[4])],10,axis,smooth=False)
            if key%4==0:
                x=span*(.284+key*.006)
                b.bore((x,-r*.89,z0),(x,-r*1.027,z0),.412,pine[1],8)
                b.bore((x,-r*1.027,z0),(x,-r*1.067,z0),.281,pine[3],8)
    rotate(b)


def lake_chair(b,x,y,z,a,paint,s=1.):
    # Reclined fan back with a pair of flat, wide arms.
    c=b.c
    rotate(b,a,(x,y,z))
    b.rotation=b.rotation@Matrix.Scale(s,3)
    for sign in (-1,1):
        x=sign*5.817
        b.eased((x,-3.361,4.555),(1.142,1.386,9.114),.243,paint[3],n=2)
        b.eased((x,.583,3.169),(1.221,12.851,1.197),.172,paint[2],
                n=2,turn=Matrix.Rotation(-.423,3,"X"))
        b.eased((x,3.944,6.818),(1.026,1.191,5.049),.211,paint[4],n=2)
        b.eased((x,-.776,9.292),(2.451,11.865,.924),.914,paint[5])
        for dy in (-3.387,3.938):
            b.bore((x,dy,9.327),(x,dy,9.814),.248,c.gold[3],7)
    for j in range(6):
        b.eased((0,j*1.511-4.465,6.121-j*.258),(11.369,1.372,.748),.213,
                paint[4+j%2],n=2,turn=Matrix.Rotation(-.169,3,"X"))
    for j in range(-2,3):
        h=14.219-.512*j*j
        pitch=Matrix.Rotation(-.274,3,"X")@Matrix.Rotation(.069*j,3,"Y")
        p=Vector((1.913*j,3.332-.132*j*j,4.398))+pitch@Z*(h*.5)
        b.eased(p,(1.831,1.045,h),.438,paint[3+abs(j)%2],n=2,turn=pitch)
    for y,z in ((4.479,5.896),(6.579,13.86)):
        b.eased((0,y,z),(12.456,1.176,1.423),.242,paint[2],n=2)
    rotate(b)


def awning(b,cap,m,x,y,z,w,depth,drop,count,cloth,trim,iron=None):
    """Retractable striped canvas, in source pixels from the center wall fixing."""
    case=iron or m.tin
    step=w/count
    left=x-w*.5

    def profile(k,a):
        t=k/8
        return Vector((a,y-depth*t,z-drop*(.366*t+.634*t*t)))

    for j in range(count):
        l=left+j*step
        r=l+step
        shade=cloth[4+int(j%3==2)] if j%2==0 else trim[5]
        for k in range(8):
            p=profile(k,l)
            q=profile(k+1,l)
            loop=[p,q,profile(k+1,r),profile(k,r)]
            b.prism(loop[::-1],-Z*.321,shade)
            if k<7:
                cap.prism([v+Z*.016 for v in loop],Z*.539,m.snow[6])
        middle=(l+r)*.5
        low=z-drop
        valance=[(l,low)]
        valance.extend((middle-.5*step*cos(a*pi/10),low-1.108-.836*sin(a*pi/10)) for a in range(11))
        valance.append((r,low))
        b.relief(valance,y-depth+.136,.368,shade)
        b.bend([(u,y-depth-.224,v) for u,v in valance[1:-1]],.096,
               trim[3] if j%2 else cloth[2],6)
    for s in (-1,1):
        xx=x+s*(w*.5-.587)
        k=profile(8,xx)
        pole=Vector((xx,y-.273,z-drop-4.746))
        b.bore(pole,k-Z*.381,.244,case[4],7)
        b.bore(pole,pole+Z*4.992,.387,case[2],7)
        b.bore(pole,k+Y*depth*.437+Z*.582,.213,case[3],7)
    b.bore((left-.367,y,z+.035),(left+w+.367,y,z+.035),.641,case[4],9)
    b.bore((left,y-depth+.344,z-drop-.538),(left+w,y-depth+.344,z-drop-.538),.427,case[3],9)
