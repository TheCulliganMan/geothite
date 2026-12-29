"""Opening-town siding, porch joinery, flower boxes and fanlights at the 64px lots."""
from math import cos, pi, sin

from mathutils import Vector

from northstar_art import bead, blade, ramp, ray
from northstar_districts import clapboards, courses, faces, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_pitched import pitch, ridge

FRONT=8.232
WALL=(3.22,FRONT,60.78,58.247)
ROOF=(.72,3.28,63.28,60.72)


def porch(b,s,m,wood,trim,z,half=None):
    c=b.c
    x,y,u,v=WALL
    courses(b,m,(2.46,5.59,61.54,59.468),.023,2.681,m.lime,row=1.462,seed=5)
    outline(b,s,(2.36,5.22,61.64,59.729),2.583,.934,m.ledge[4],over=.388)
    clapboards(b,m,WALL,3.42,(half or z)-3.42,wood,trim,2.537)
    if half:
        outline(b,s,WALL,half-.571,1.09,trim[1],over=1.54)
        outline(b,s,WALL,half+.31,.482,trim[4],over=1.257)
        outline(b,s,WALL,half+.725,z-half-.81,m.milk[4],over=.276)
        for a,p,span in faces(WALL):
            rotate(b,a,p)
            for i in range(5):
                spot=.69+(span-1.38)*i/4
                b.box(spot,-.588,(z+half)/2,1.472,1.382,z-half,trim[3])
                b.box(spot,-1.232,z-2.79,1.958,.37,.751,trim[4])
                if i==4:continue
                if a==0. and i in (1,2,3):continue
                brace(b,(spot,-.672,z-5.126),(spot+5.33,-.672,z-.456),.917,1.,trim[3])
                brace(b,(spot+span/4,-.672,z-5.126),
                      (spot+span/4-5.33,-.672,z-.456),.917,1.,trim[3])
            rotate(b)
    outline(b,s,WALL,z-1.921,1.301,trim[2],over=1.213)
    outline(b,s,ROOF,z-1.52,.557,trim[3],over=-.136)
    for j in range(12):
        x=3.81+j*5.12
        b.front((x,5.788,z-2.017),(1.052,4.08,1.15),.18,trim[4],2)
        b.front((x,4.122,z-2.195),(.517,.92,.556),.097,trim[5],2)
    for i,(a,p,span) in enumerate(faces(WALL)):
        if not i:continue
        rotate(b,a,p)
        for j in range(4 if half else 3):
            x=span*(j+.5)/(4 if half else 3)
            if half:panes(b,x,-.43,half+3.15,6.38,7.23,m.milk,j%3!=1,False)
            if (i+j)%4==1:continue
            panes(b,x,-.73,7.289,7.292,8.34,m.milk,(i+j)%3!=1,False)
            for sign in (-1,1):
                b.box(x+4.718*sign,-1.366,11.353,.823,1.233,10.1,trim[4])
        rotate(b)


def flue(b,s,m,x,y,z,top,block):
    rect=(x-2.863,y-3.143,x+2.863,y+3.143)
    courses(b,m,rect,z,top,block,row=1.743,step=3.146)
    outline(b,s,rect,top-.945,.744,block[2],over=.353,r=.098)
    outline(b,s,rect,top-.053,.849,m.ledge[4],over=.792,r=.237,snow=m.snow[5])
    b.eased((x,y,top+.886),(4.581,4.762,.24),.18,m.tin[0],n=2)
    for adj in (-1,1):
        b.lathe((x+adj*1.537,y,top+.986),[(0.,1.329,block[3]),(.72,1.231,block[4]),
                (1.38,1.016,block[5]),(1.467,1.231,block[4]),(1.848,1.231,block[5]),
                (1.855,.812,m.ledge[2]),(1.88,.802,m.tin[0])],10)


def fanlight(b,m,x,painted,trim,z=13.343):
    c=b.c
    y=FRONT-.885
    r=5.748
    rising=2.04
    # Broad radius arch at the warp, repeated over the recessed door.
    for offset,ra,wood in ((.56,7.186,trim[1]),(-.071,6.92,trim[4]),(-.341,5.986,c.iron[1]),
                           (-.641,r,painted[3])):
        arc=[(x+ra*cos(pi*j/24),z+ra*sin(pi*j/24)) for j in range(25)]
        b.relief([(x-ra,rising),(x+ra,rising)]+arc,y+offset,.761,wood)
    b.arch(x,y-1.01,z,7.011,.977,.588,trim[4])
    b.arch(x,y-1.626,z,6.662,.165,.133,trim[6])
    for sign in (-1,1):
        b.box(x+6.512*sign,y-1.178,(z+rising)*.5,1.09,1.09,z-rising,trim[4])
        b.front((x+6.512*sign,y-1.331,z),(1.542,1.236,.766),.146,trim[5],2)
        for j in range(2):
            px=x+2.657*sign
            h=(z-3.883)*.5
            for u,w,d,col in ((.0,4.732,h,painted[1]),(.123,4.113,h-.762,painted[4]),
                              (.219,3.688,h-1.293,painted[3])):
                b.front((px,y-1.411-u,3.135+(j+.5)*(h+.089)),
                        (w,.223,d),.19,col,n=2)
    radius=r-.823
    b.relief([(x+radius*cos(pi*i/20),z+.07+radius*sin(pi*i/20))
              for i in range(21)],y-1.422,.118,m.warm)
    b.arch(x,y-1.511,z,r-.55,.452,.256,painted[1],count=16)
    b.box(x,y-1.69,z,11.754,.317,.622,painted[2])
    for j in range(1,6):
        d=Vector((cos(pi*j/6),0,sin(pi*j/6)))
        p=Vector((x,y-1.717,z))
        b.bore(p,p+d*radius,.128,painted[1],6)
    b.arch(x,y-1.788,z,2.142,.311,.221,c.gold[4],count=14)
    b.front((x+4.597,y-1.781,8.674),(1.213,.242,2.349),.311,c.gold[2],2)
    b.knob((x+4.597,y-1.981,9.027),.651,c.gold)
    for j in range(3):
        b.eased((x,3.84+j*.781,.39+j*.729),(18.631-2.743*j,7.491-1.473*j,.813),
                .391,m.ledge[3+j],n=2)
        b.eased((x,3.734+j*.781,.781+j*.729),(18.692-2.743*j,7.466-1.473*j,.146),
                .272,m.lime[4+j],n=2)
    b.front((x,y-1.667,z+6.599),(1.39,1.062,1.93),.273,trim[5],2)
    star(b,(x,y-2.262,z+6.624),.563,c.gold)


def dormer(b,s,m,x,z,h,roof,trim,width=12.262):
    x0=x-width/2
    x1=x+width/2
    y=6.123
    t=z+h
    b.relief([(x0,z-.712),(x0,t),(x,t+3.23),(x1,t),(x1,z-.712)],y+11.767,12.099,trim[4])
    for j in range(3):
        for sign in (-1,1):
            b.box(x+sign*width*.5,y+5.521,z+1.627+j*1.804,.229,11.884,1.709,trim[3+j%2])
    a=(x0-1.,y-1.32,t)
    r=(x1+1.,y-1.32,t)
    peak=(x,y-1.32,t+3.612)
    far=y+12.
    for l,f,finish,end in [((a[0],far,t),a,(x,far,peak[2]),peak),
                           (r,(r[0],far,t),peak,(x,far,peak[2]))]:
        pitch(b,s,m,l,f,finish,end,roof,trim,w=3.893,h=2.41)
    ridge(b,s,m,peak,(x,far,peak[2]),roof,.453)
    for p in (a,r):
        brace(b,Vector(p)-Z*.377,Vector(peak)-Z*.377,.977,1.031,m.milk[4])
    panes(b,x,y-.532,z+1.181,width*.607,h-2.07,m.milk,False,False)


def flowers(b,s,v,m,x,y,z,w,painted,seed):
    c=b.c
    b.eased((x,y,z),(w,4.161,2.976),.439,painted[3])
    b.eased((x,y,z+1.248),(w+.516,4.323,.737),.287,painted[4])
    b.eased((x,y,z+1.624),(w-.559,3.341,.321),.25,c.walnut[1])
    for k in (-1,1):
        b.box(x+k*w*.342,y,z-.841,1.241,4.448,2.186,painted[1])
        b.knob((x+k*w*.342,y-2.271,z-.786),.313,c.gold)
    s.eased((x,y,z+1.794),(w+.089,4.283,1.312),.624,m.snow[5])
    n=max(3,round(w/2.047))
    for i in range(n):
        root=Vector((x+(.5+i-n*.5)*w/n,y+.366*sin(i*2.71),z+1.61))
        for j in range(7):
            d=ray(.63*i+2.3961*j)
            blade(v,root,d*(1.31+.488*cos(i+j))+Z*(1.855-.277*j),
                  Z.cross(d)*.401,Z*.807,c.leaf[1+j%2:4+j%2],True)
        p=root+Z*(2.51+.633*cos(2.61*i))+ray(i*2.398)*.809
        v.bore(root,p,.087,c.leaf[2],5)
        for j in range(6):
            a=j*pi/3
            bead(v,p,Vector((cos(a),.61*sin(a),.779*sin(a)))*.948,.298,
                 [c.red,c.sun,c.ivory,c.iris][(seed+i//2)%4][3:5],5)
        bead(v,p-Y*.27,(Z-Y)*.34,.334,c.gold[4:6],6)
