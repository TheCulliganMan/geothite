"""Scenes across the workshop windows. Units are source pixels."""

from math import sin

from northstar_housewares import Y, Joinery
from northstar_navigation import rotate
from northstar_shop_trim import boardwall, woodwork


def horizon(b, span, kind):
    c=b.c
    orchard=kind=="ciderpress"
    harbor=kind=="splicebench"
    highrise=kind in ("goingtrain","flameroom","coatcheck")
    # A single sky shared by the entire bay, with city haze under the sun.
    b.box(span/2.,9.173,23.221,span-7.471,.717,19.271,c.sky[6])
    b.box(span/2.,8.667,19.576,span-7.456,.432,11.286,c.teal[7])
    b.box(span/2.,8.332,17.511,span-7.462,.326,7.388,
          c.sun[4] if orchard else c.teal[4])
    sun=span*.273 if span>32. else 11.246
    b.bore((sun,8.391,28.182),(sun,8.123,28.182),2.834,c.cream,18)
    for i in range(3):
        x=span*(.38+i*.204)
        b.front((x,8.131,30.453-2.32*(i%2)),(6.347,.264,.961),.391,c.ivory[6])
        b.front((x+.517,8.147,30.997-2.32*(i%2)),(2.96,.256,.762),.302,c.ivory[6])
    for i in range(round(span/2.632)-3):
        x=5.287+i*2.632
        h=3.322+1.313*sin(i*1.88)+1.195*sin(i*.72)
        if highrise or not (orchard or harbor):
            h*=1.62 if highrise else .83
            b.box(x,8.044,20.377+h*.5,2.647,.428,h,c.sky[2+(i*3)%4])
            for j in range(int(h/1.657)):
                b.box(x,7.747,21.256+1.457*j,1.522,.221,.493,c.sky[6])
        else:
            b.relief([(x-1.418,20.167),(x+1.763,20.167),(x,20.331+h)],
                     8.347-.273*(i%2),.615,c.leaf[2+i%3])
        b.box(x,7.617,14.989+i%3,1.867,.426,.443,
              c.sun[6] if orchard or i<5 else c.teal[6])
    if orchard:
        for i in range(8):
            x=7.721+i*11.319
            z=20.137+1.528*sin(i*3.841)
            b.box(x,7.369,z-1.845,.886,.649,5.631,c.walnut[3])
            for j in range(3):
                u=x+2.184*(j-1)
                h=z+(2.077 if j==1 else 0.)
                b.bore((u,7.88,h),(u,7.365,h),2.887,c.leaf[2+(i+j)%3],9)
                for k in (-1.,1.):
                    b.bore((u+1.231*k,7.328,h+.939*k),(u+1.231*k,7.116,h+.939*k),
                           .687,c.red[4+(j+i)%2],8)
    elif harbor:
        # A raised span between two pale towers. A tug is already through.
        for x in (29.174,65.928):
            for side in (-1.,1.):
                b.bore((x+side*3.446,7.471,18.517),(x+side*1.941,7.471,31.156),
                       .571,c.iron[5],6)
            for j in range(3):
                u=2.682-j*.343
                z=18.911+j*3.909
                for side in (-1.,1.):
                    b.bore((x-side*u,7.441,z),(x+side*u,7.441,z+3.991),.278,c.iron[4],6)
            b.box(x,7.476,31.,5.399,.924,1.762,c.iron[2])
        b.box(47.52,7.436,26.978,36.913,.812,1.37,c.iron[4])
        b.box(47.52,7.301,27.584,36.95,.749,.424,c.ivory[6])
        b.relief([(39.241,17.052),(50.439,17.052),(52.863,19.281),(38.867,19.281)],
                 7.589,.621,c.red[4])
        b.box(44.82,7.422,20.546,6.486,.751,2.693,c.ivory[6])
        b.box(44.82,7.191,21.04,4.751,.737,1.064,c.iron[2])
        b.box(41.979,7.073,23.334,1.486,.679,2.476,c.iron[3])
    elif not highrise and span>32.:
        # The Stone Arch crossing becomes a foreground silhouette.
        for i in range(4):
            x=11.221+i*13.826
            b.arch(x,7.491,17.426,7.176,1.232,.669,c.ash[3+i%2],count=12)
            b.box(x-6.923,7.522,17.66,1.424,.819,3.416,c.ash[3])
        b.box(31.914,7.482,24.716,55.691,.854,1.591,c.ash[3])
        b.box(31.914,7.267,25.617,55.765,.572,.411,c.sun[5])


def view(c,kind):
    width=96 if kind in ("splicebench","ciderpress") else 32 if kind=="millinery" else 64
    b=Joinery("Window",c)
    _,wood,accent=woodwork(c,kind)
    for x in range(0,width,32):
        rotate(b,0.,(x,0.,0.))
        boardwall(b,kind,16.)
    rotate(b)
    b.front((width/2.,10.652,23.078),(width-4.441,1.783,21.574),1.441,wood[2])
    b.front((width/2.,9.484,23.018),(width-5.654,.873,20.474),1.026,c.ivory[4])
    horizon(b,width,kind)
    lights=width//8-1
    for j in range(lights+1):
        x=3.864+(width-7.728)*j/lights
        b.box(x,6.256,23.177,.751 if j%2 else 1.329,1.247,19.644,c.ivory[5])
        if j%2==0:
            b.box(x,5.643,23.172,.471,.349,19.735,wood[3])
    for z in (13.454,24.164,32.715):
        b.box(width/2.,6.175,z,width-6.364,1.322,.736,c.ivory[5])
    b.eased((width/2.,7.816,12.675),(width-3.168,8.231,1.197),.429,wood[4])
    # Pulled curtains make one opening even when the room spans three bays.
    b.bore((2.21,5.152,34.221),(width-2.21,5.152,34.221),.402,c.gold[3],9)
    for off in (3.736,6.246,8.756):
        for x in (off,width-off):
            h=16.161-off*1.147
            b.front((x,4.561,34.14-.5*h),(2.761,1.473,h),1.11,accent[int(x)%2+3])
            b.front((x+.394,3.813,33.881-.5*h),(.613,.523,h-1.353),.28,accent[5])
            b.hoop((x,5.043,34.372),.736,.212,c.gold[4],axis=Y,n=9,sides=5)
    b.finish()
