"""Dry goods on the Minnesota, Mississippi and Red rivers."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate

from northstar_clinic_city import sunburst
from northstar_winona import flue


def mankato(m):
    b,s,c=m.body,m.s,m.c
    ink=m.enamel
    m.eave=29.349
    m.house(m.sand,m.pale,ink,seed=431,arched=False,cornice=False)
    m.door(ink,c.oak,light=True)
    m.corner(ink,h=14.426,n=3)
    m.window(ink,c.oak,n=4,slats=True)
    # Cobalt frieze with bas-relief columns and a pair of lit insets.
    outline(b,s,(2.476,5.761,61.524,59.674),25.366,13.129,ink[3])
    for z,h,k in ((24.831,.859,ink[1]),(26.282,1.251,c.gold[4]),
                  (36.152,1.083,ink[1]),(37.148,.675,ink[5]),(37.824,.617,c.gold[4])):
        outline(b,s,(1.976,4.879,62.024,61.524),z,h,k,over=.727)
    for side in (-1,1):
        x=32.+side*25.624
        b.front((x,4.611,32.612),(5.044,2.789,12.174),.526,ink[1])
        b.front((x,3.167,32.612),(3.73,.876,10.764),.412,ink[4])
        b.front((x,2.671,32.641),(2.259,.771,5.65),.998,c.gold[3])
        b.front((x,2.253,32.641),(1.574,.291,4.883),.709,m.hot)
        b.box(x,3.681,38.019,5.77,3.927,1.431,c.gold[4])
        for j in range(3):
            b.box(32.+side*(13.337+3.186*j),4.796,31.992,2.071,.893,6.753,ink[4])
        star(b,(32.+side*16.548,4.037,32.317),2.233,c.gold)
    # Raised edge around the ribbed membrane and the small roof hatch.
    for i in range(14):
        x=4.272+i*4.264
        b.box(x,33.981,38.675,4.119,50.881,.478,ink[2+i%2])
        b.box(x+2.043,33.981,39.052,.241,50.937,.296,ink[5])
    s.eased((32.,33.457,39.448),(57.351,53.55,.734),1.266,m.snow[6])
    for i,(w,z,h) in enumerate(((28.752,38.311,3.281),(22.916,41.574,2.836),
                                (15.743,44.266,2.047))):
        rect=(32.-w*.5,5.658+i*.521,32.+w*.5,21.161-i*1.596)
        outline(b,s,rect,z,h,ink[2+i],over=.407)
        outline(b,s,rect,z+h-.22,.571,c.gold[4] if i==1 else ink[5],snow=m.snow[6])
    rect=(45.611,41.412,57.318,55.572)
    outline(b,s,rect,38.806,1.38,ink[1])
    for i in range(4):
        y=43.268+i*3.401
        b.box(51.381,y,40.399,10.689,3.116,.429,m.pane[2+i%2])
    s.eased((51.526,48.491,40.945),(11.731,14.092,.813),.522,m.snow[6])
    m.hood(32.,9.642,26.346,60.648,7.722,3.887,ink,c.gold,15)
    m.sign(32.,36.479,y=5.471,sides=32,scale=1.141)


def windmill(m):
    from northstar_housewares import Joinery
    b,s,c=m.body,m.s,m.c
    x,y=32.,20.61
    z=64.
    roof=m.red
    wood=c.ash
    b.lathe((x,y,0.),[(33.,12.576,wood[2]),(39.481,12.538,wood[3]),
            (40.734,12.784,c.gold[3]),(41.833,11.966,m.pale[3]),
            (66.921,8.275,m.milk[5]),(68.211,8.943,wood[2]),
            (69.183,10.162,c.gold[4]),(69.741,10.223,roof[1]),
            (73.784,7.946,roof[3]),(76.863,4.816,roof[4]),
            (78.025,.863,roof[4])],n=16,smooth=False)
    for i in range(16):
        a=i*tau/16
        d=Vector((sin(a),-cos(a),0.))
        p=Vector((x,y,0.))
        b.bore(p+d*11.967+Z*41.472,p+d*8.157+Z*67.326,.342,m.pale[3],7)
        b.bend([p+d*10.162+Z*69.611,p+d*7.928+Z*73.797,
                p+d*4.812+Z*76.935,p+d*.766+Z*78.176],.257,roof[5],6)
        if i%2:continue
        t=a+pi/16
        e=Vector((sin(t),-cos(t),0.))
        window=p+e*10.31+Z*54.875
        rotate(b,t,window)
        b.front((0.,.718,0.),(3.883,2.683,8.321),1.543,wood[2])
        b.front((0.,-.641,0.),(2.871,.352,7.046),1.232,m.hot if i%6 else m.cold)
        b.box(0.,-.925,.03,3.016,.347,.397,c.gold[5])
        b.box(0.,-.682,-4.253,4.251,1.728,.928,wood[3])
        rotate(b)
    s.lathe((x,y,0.),[(71.748,9.6,m.snow[4]),(74.731,8.314,m.snow[5]),
             (77.548,5.361,m.snow[6]),(78.991,.764,m.snow[6])],n=16)
    b.bore((x,y,77.397),(x,y,81.071),.462,m.tin[2])
    b.knob((x,y,80.618),1.169,c.gold)
    # The four lattices and their stretched linen rotate as one around the
    # steel journal. The shaft is long enough for the full arc over the roof.
    hub=Vector((x,5.918,z))
    b.bore(hub+Y*8.253,hub,1.253,m.tin[2],12)
    rotor=Joinery("Sails",c)
    for j in range(4):
        r=.59+j*pi/2
        def point(t,u=0.,depth=0.):
            return hub+Vector((cos(r)*t-sin(r)*u,depth,sin(r)*t+cos(r)*u))
        rotor.bore(point(.0),point(20.193),.638,wood[2],8,.38)
        for k in range(6):
            l=5.616+k*2.826
            q=l+2.813
            tint=roof[4] if k==5 else m.milk[5+k%2]
            rotor.prism([point(l,-3.732,.342),point(q,-3.863,.316),
                         point(q,.031,.172),point(l,.031,.172)],-Y*.295,tint)
            rotor.bore(point(l,-4.133,-.064),point(l,1.743,-.064),.173,wood[4],6)
        for u in (-3.884,1.563):
            rotor.bore(point(5.527,u),point(22.631,u),.199,wood[2],7)
        rotor.bore(point(22.499,-4.037),point(22.499,1.723),.263,roof[3],7)
    rotor.lathe(hub,[(-1.336,2.187,wood[2]),(.61,2.995,wood[3]),
        (1.037,3.054,c.gold[4]),(1.632,2.451,roof[4]),(1.707,1.65,m.tin[1]),
        (2.138,1.191,c.gold[4]),(2.316,.794,c.gold[6])],axis=-Y)
    rotor.finish()


def moorhead(m):
    from northstar_districts import seamed_roof
    b,s,c=m.body,m.s,m.c
    m.eave=33.63
    m.house(m.milk,m.grey,c.walnut,mode="wood",seed=382,crown=m.sage)
    m.door(m.sage,c.walnut,light=True)
    m.corner(c.walnut,flowers=False,lit=False)
    m.window(m.sage,c.ash,n=4,bow=1.462,slats=True)
    m.hood(24.,9.864,26.649,21.001,7.136,3.657,m.sage,m.milk,9)
    for i in range(4):
        p=39.754+i*5.097
        b.box(p,10.674,27.164,4.591,4.061,6.213,m.sage[3+i%2])
        b.bore((p,8.579,25.962),(p,8.579,28.397),.132,c.gold[4],6)
    m.fascia(26.888,paint=m.sage)
    m.sign(47.712,40.81,y=5.166,paint=m.sage,scale=.828)
    b.eased((31.98,8.734,27.446),(57.238,4.641,4.618),.398,m.sage[2])
    h=m.eave
    outline(b,s,(2.227,2.53,61.773,61.537),h-1.,1.619,m.sage[4],snow=m.snow[6])
    # A paired clerestory above the seed bins at each end of the roof.
    for x in (7.377,56.623):
        deck=(x-4.875,9.953,x+4.875,59.519)
        outline(b,s,deck,h+.538,17.222,m.milk[4],over=.149)
        for i in range(5):
            y=14.896+i*9.69
            b.box(x,y,h+11.176,10.432,8.372,10.684,c.walnut[2])
            for j in (-1,1):
                b.box(x,y+j*1.9,h+11.26,10.683,3.361,8.922,m.hot if (i+j)%3 else m.cold)
            b.box(x,y,h+11.496,10.842,8.462,.431,c.oak[4])
        b.front((x,9.637,h+10.878),(7.823,1.274,10.591),.336,m.sage[2])
        b.front((x,9.033,h+11.657),(6.414,.391,8.456),.221,m.hot)
        b.box(x,8.719,h+11.521,.422,.452,8.421,m.sage[3])
        b.box(x,8.657,h+11.516,6.919,.381,.713,m.sage[3])
        b.box(x,9.327,h+5.986,8.972,2.367,.746,c.gold[4])
        seamed_roof(b,s,m,(x-5.871,7.301,x+5.871,61.182),
                    h+17.587,5.186,m.sage,c.walnut,bays=9)
    for i in range(12):
        x=15.763+2.944*i
        b.box(x,39.454,h+.966,1.713,42.765,.847,m.sage[3])
    windmill(m)


def rochester(m):
    b,s,c=m.body,m.s,m.c
    roof=m.sage
    trim=m.pale
    m.eave=32.631
    m.house(m.lime,m.grey,trim,seed=105,crown=roof,arched=False)
    m.door(roof,c.walnut,light=True,lanterns=False)
    m.corner(roof,n=3,bow=2.137,h=15.141)
    m.window(roof,n=6,bow=2.94)
    # Rounded marquee with four fluted bands and a continuous edge light.
    for z,w,d,h,ink in ((23.134,60.439,10.473,1.236,roof[2]),
                         (24.164,60.187,10.351,.814,m.hot),
                         (25.377,61.133,11.597,1.532,roof[4]),
                         (26.396,60.426,10.584,.723,c.gold[4])):
        b.eased((32.,7.527,z),(w,d,h),d*.446,ink,n=6)
    s.eased((32.,7.527,27.082),(60.716,10.846,.985),4.916,m.snow[6],n=7)
    for x in (13.473,34.527):
        m.hanging(x,4.188,23.312,4.968)
    m.fascia(25.371,y=2.023,paint=roof)
    # The two roof wings fold down to a flat bearing. Matching illuminated
    # ribs turn the corner and recede along the flanks.
    h=m.eave
    profile=[(1.234,20.861),(21.724,10.479),(42.276,10.479),(62.766,20.861)]
    for j,((x,a),(u,t)) in enumerate(zip(profile,profile[1:])):
        near=6.383 if j==1 else 1.649
        low=(x,near,h+a),(u,near,h+t)
        high=(x,62.351,h+a),(u,62.351,h+t)
        folded(b,s,m,(*low,*high),roof,5,seed=62+j,apron=.759)
        for y in (near+4.062,62.331):
            b.relief([(x,h-1.164),(u,h-1.164),(u,h+t-.39),(x,h+a-.39)],y,2.571,roof[2])
            for dz in (5.49,9.929):
                for k,r,ink in ((-.677,.734,roof[1]),(.327,.446,c.gold[3]),
                                (-.228,.447,m.hot)):
                    d=y-2.669-k*.372
                    brace(b,(x,d,h+a-dz+k),(u,d,h+t-dz+k),r*2,1.414,ink)
    for x in (1.997,62.003):
        b.box(x,32.796,h+9.612,1.322,59.134,20.891,roof[2])
        for j in range(8):
            y=7.179+j*7.261
            b.box(x,y,h+7.334,1.633,6.468,11.841,roof[3])
            b.box(x,y,h+7.46,1.887,5.433,10.376,m.hot if j%3 else m.cold)
            b.box(x,y,h+7.345,2.146,.664,11.457,c.gold[4])
        for dz in (15.377,10.93):
            b.box(x,32.621,h+dz,2.217,59.221,.939,c.gold[4])
    # Recessed center bay and returns behind the projecting crest.
    for x in (21.724,42.276):
        b.eased((x,6.628,37.527),(.83,7.343,9.767),.27,roof[2])
        b.eased((x,4.024,42.791),(.911,4.931,.917),.218,roof[4])
    m.sign(32.,41.912,y=5.212,paint=roof,sides=32,scale=1.038)
    for x in (6.991,57.009):
        star(b,(x,2.241,36.381),1.859,c.gold)
    for x in (24.3,39.7):
        # Two small exhaust cowls protrude above the planted roof valley.
        b.lathe((x,46.312,43.021),[(0.,2.743,m.tin[1]),(1.57,2.851,m.tin[3]),
                (1.84,2.014,c.gold[4]),(4.416,2.148,m.tin[2]),(4.715,3.138,roof[4]),
                (5.426,3.241,roof[3]),(6.788,.443,roof[4])],12)
        s.bore((x,46.312,48.729),(x,46.312,50.189),3.214,m.snow[6],12,.681)


def stcloud(m):
    b,s,c=m.body,m.s,m.c
    m.eave=33.97
    m.house(m.grey,m.grey,m.pale,seed=206,arched=False,crown=m.tin)
    m.door(c.walnut,m.port,lanterns=False)
    m.corner(m.tin,n=2,bow=.337,h=14.443)
    m.window(m.tin,m.port,n=4,lit=True,slats=True)
    m.arcade((3.268,13.51,34.552,60.731),m.grey,m.pale,depth=4.647,base=21.341,rise=7.667)
    for x in (13.422,34.61):
        m.hanging(x,2.481,24.316,5.245)
    m.fascia(28.881,y=2.611,paint=m.tin,scale=.681)
    h=m.eave
    outline(b,s,(1.784,2.283,62.216,61.711),h-.997,1.634,m.tin[3],snow=m.snow[6])
    # West headhouse and a pair of narrow concrete grain bins to the east.
    rect=(7.748,10.648,35.676,42.861)
    outline(b,s,rect,h+.321,26.963,m.port[3],over=.242)
    outline(b,s,rect,h+20.186,1.079,m.tin[3],over=.882)
    for j,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        for i in range(5):
            x=span*(i+.5)/5
            b.box(x,-.568,h+11.454,4.187,.946,18.561,m.red[2+i%2])
            b.box(x,-.426,h+23.116,4.266,1.286,4.886,c.walnut[2])
            b.box(x,-1.064,h+23.116,3.626,.421,4.034,m.hot if (i+j)%3!=1 else m.cold)
            b.box(x,-1.295,h+23.75,3.748,.431,.331,c.gold[4])
        rotate(b)
    for z,k,r in ((26.261,m.tin[2],.926),(27.326,c.gold[3],1.376),(28.451,m.sage[4],2.083)):
        outline(b,s,rect,h+z,1.313,k,over=r,snow=m.snow[6] if z>28. else None)
    for i,x in enumerate((42.714,55.756)):
        y=28.417-i*3.785
        b.lathe((x,y,h),[(.311,6.328,m.grey[3]),(5.17,6.328,m.pale[4]),
               (5.871,6.449,m.grey[4]),(6.421,6.419,m.lime[4]),
               (12.52,6.328,m.pale[4]),(13.324,6.449,m.grey[4]),(13.978,6.419,m.lime[4]),
               (19.234,6.344,m.pale[4]),(19.678,6.841,m.tin[1]),(20.337,6.879,m.sage[4]),
               (24.613,.842,m.sage[3])],16,smooth=False)
        s.bore((x,y,h+20.642),(x,y,h+25.163),6.664,m.snow[6],16,.948)
        b.bore((x,y,h+23.89),(x,y,h+26.174),1.094,c.gold[4],12)
    for i in range(5):
        b.eased((32.,47.313+2.866*i,h+1.171),(51.361,1.523,1.163),.215,m.tin[3])
    # Granite piers, smooth inside faces with flush copper caps.
    for x in (7.129,56.871):
        for j in range(6):
            b.eased((x,8.69,h+2.431+j*4.279),(11.752,11.317,4.176),.371,
                    m.grey[3+(j+1)%3])
        for side in (-1,1):
            b.eased((x+side*4.968,3.43,h+13.24),(2.211,2.667,26.781),.376,m.tin[3])
        b.front((x,2.963,h+13.786),(7.972,1.491,21.921),.641,m.tin[2])
        for j in range(4):
            b.box(x,2.138,h+5.984+j*5.26,6.991,.471,4.788,m.hot if j>0 else m.cold)
        b.box(x,1.914,h+13.832,.661,.642,21.272,c.gold[4])
        for z,w,k in ((25.429,12.997,m.milk[4]),(26.893,11.739,c.gold[4]),(28.469,9.362,m.sage[4])):
            b.eased((x,7.772,h+z),(w,w+.217,1.783),.476,k)
        s.eased((x,7.772,h+29.774),(9.684,9.82,1.163),.617,m.snow[5])
    m.sign(24.321,45.369,y=6.333,paint=m.port,sides=12,scale=1.193)
