"""Civic, mill and conservatory clinics of the metropolitan rivers."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip, seal
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


def sunburst(b,m,x,y,z,r,h,ink):
    """Fanlight with amber border and rising sun behind a leaded frame."""
    o=Vector((x,y,z))
    def p(a,t):
        return o+X*(r*cos(a)*t)+Z*(h*sin(a)*t)
    for i in range(13):
        l,rhs=i*pi/13,(i+1)*pi/13
        for j,(a,d) in enumerate(((.0,.325),(.325,.803),(.803,1.))):
            pts=[p(l,a),p(l,d),p(rhs,d)]
            if a>0.:pts.append(p(rhs,a))
            b.panel(pts,[m.hot,m.pane[3+i%3],m.hot if i%2 else m.sea][j])
            b.bore(p(l,d)-Y*.165,p(rhs,d)-Y*.165,.163,ink[3],6)
        b.bore(p(l,.303)-Y*.163,p(l,1.)-Y*.163,.153,ink[4],6)
    b.box(x,y-.045,z,2.*r+.84,.982,.721,ink[4])


def stpaul(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.lime,m.grey,m.pale,seed=71,crown=m.sage)
    m.door(m.sage,light=True)
    m.arcade((3.336,13.073,34.927,47.623,60.664),m.pale,m.lime,
             depth=4.513,base=21.071,rise=8.423)
    m.bay(8.153,7.337,m.sage,n=2,bow=1.213)
    m.bay(41.326,10.226,m.sage,n=3,bow=1.734,lit=False)
    m.bay(54.011,10.682,m.sage,n=3,bow=1.357)
    for x,w in ((8.137,5.526),(41.397,8.137),(54.2,8.384)):
        m.planter(x,4.113,w,m.sage)
    sunburst(b,m,24.,7.812,23.472,8.026,5.986,c.gold)
    for x,r in ((8.113,1.621),(41.367,2.056),(54.212,2.186)):
        b.box(x,10.647,26.342,r*4.121,5.447,8.347,m.sage[2])
        star(b,(x,7.824,24.456),r,c.gold)
    # Green copper French roof. A narrow clerestory runs along the central deck.
    metal_hip(b,s,m,(1.136,1.214,62.864,62.786),m.eave,11.12,13.2,18.8,m.sage,
              badge=seal,bays=14,seed=391)
    base=m.eave+18.912
    rect=(18.256,23.366,45.744,40.634)
    outline(b,s,rect,base,1.383,c.gold[3],over=.614)
    outline(b,s,rect,base+1.29,4.022,m.tin[2],over=0.)
    for i,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        count=6 if i%2==0 else 4
        for j in range(count):
            w=span/count
            b.front(((j+.5)*w,-.148,base+3.263),(w-.616,.433,3.244),.817,
                    m.hot if (j+i)%5!=1 else m.pane[4])
        rotate(b)
    metal_hip(b,s,m,(17.172,22.135,46.828,41.865),base+5.33,6.358,8.262,4.444,m.sage,bays=8)
    for x in (19.016,44.984):
        for y in (23.631,40.369):
            b.lathe((x,y,base+4.287),[(0.,.926,m.sage[3]),(1.743,.711,m.sage[4]),
                (2.676,1.014,c.gold[4]),(3.334,.39,c.gold[3]),(5.614,.104,c.gold[5])],10)


def attic(m,block,cap,trim,*,rise=14.56,lit=True):
    """Rooftop ribbon of clerestory glass behind a projecting stone coping."""
    b,s,c=m.body,m.s,m.c
    h=m.eave-.682
    top=m.eave+rise
    rect=(3.767,5.442,60.233,60.233)
    outline(b,s,(1.264,1.364,62.736,62.636),h,1.611,trim[3],over=.361,r=.714)
    courses(b,m,rect,h+1.227,top-2.491,block,step=8.268,row=2.537,seed=m.seed+60)
    outline(b,s,(3.132,4.988,60.868,60.868),h+2.017,.806,trim[4],over=.427,r=.271)
    for i,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        n=6
        for j in range(n):
            w=span/n
            x=w*(j+.5)
            b.front((x,-.641,h+7.217),(w-1.233,1.617,6.745),.571,cap[1])
            for col in (-1,1):
                b.front((x+col*(w*.25-.414),-1.398,h+7.239),(w*.5-1.523,.433,5.214),
                        .337,m.hot if lit and (i*j+j+col)%5 in (1,3,4) else m.cold)
            b.box(x,-1.548,h+9.052,w-1.696,.38,.379,cap[4])
            b.eased((x,-1.304,h+3.818),(w-.718,1.623,.681),.139,trim[5],n=2)
        rotate(b)
    outline(b,s,rect,top-3.485,1.394,cap[2],over=1.275,r=.422)
    outline(b,s,rect,top-2.096,1.479,cap[4],over=1.997,r=.603)
    outline(b,s,rect,top-.635,.635,cap[3],over=1.754,r=.362,snow=m.snow[5])
    for index,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        rotate(s,a,p)
        b.box(span*.5,.774,top+.47+(index%2)*.057,span,1.817,1.17,trim[3])
        s.eased((span*.5,.754,top+1.284+(index%2)*.082),(span+.216,1.843,.745),.37,m.snow[5])
        rotate(b)
        rotate(s)
    return top


def minneapolis(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.grey,m.grey,seed=18,crown=m.red,arched=False)
    m.door(m.grey,lanterns=False)
    m.bay(8.367,8.024,m.tin,n=2,z=5.682,h=18.227)
    m.bay(47.412,24.533,m.tin,n=6,bow=3.551,z=5.682,h=21.746)
    # A curved stainless waiting room front with a projecting rib at each mullion.
    for i in range(7):
        a=i/6
        x=35.1455+24.533*a
        y=9.314-3.551*sin(a*pi)
        b.eased((x,y-.726,16.689),(.579,1.252,23.146),.186,m.zinc[4],n=2)
        b.eased((x,y-1.21,24.668),(.416,.524,6.643),.156,m.red[4],n=2)
    m.planter(48.911,2.962,15.232,m.grey)
    m.planter(7.668,3.384,8.626,m.red)
    top=attic(m,m.brick,m.tin,m.pale)
    # Stepped stone pylons at the entrance continue above the parapet.
    for x in (3.314,13.733,34.267,60.686):
        tall=x in (13.733,34.267)
        high=top+(4.143 if tall else .0)
        b.eased((x,8.191,high*.5),(3.476,7.931,high),.633,m.grey[3])
        for i in (-1,1):
            b.eased((x+.883*i,4.196,high*.5),(.528,1.094,high-1.918),.232,m.pale[5])
        b.front((x,3.568,high*.5),(.621,1.268,high-6.463),.27,m.red[4])
        b.eased((x,7.923,high-.138),(4.394,9.315,1.86),.31,m.pale[5])
        s.eased((x,7.921,high+.911),(4.381,9.336,.987),.454,m.snow[5])
    # Port cochere, with a narrow light strip traced around both returns.
    b.eased((24.,6.491,25.77),(25.846,11.461,1.662),1.962,m.tin[2])
    b.eased((24.,6.387,26.476),(26.276,11.973,.545),2.081,m.hot)
    b.eased((24.,6.483,27.493),(26.541,12.431,1.781),2.142,m.red[4])
    s.eased((24.,6.478,28.522),(26.556,12.414,1.056),2.148,m.snow[5])
    for x in (15.618,32.382):
        m.hanging(x,4.373,25.24,4.158)
    for x,w in ((8.143,6.086),(47.428,22.613)):
        b.front((x,8.94,29.193),(w+1.692,7.422,3.782),.576,m.tin[2])
        b.front((x,5.114,29.374),(w,.554,1.714),.289,m.sage[4])
    for i in range(3):
        w=18.972-i*4.381
        z=top+1.729+i*2.016
        b.front((24.,8.221-i*.337,z-11.222),(w,7.917,22.444),.891,
                [m.grey[4],m.pale[5],m.red[4]][i])
        s.eased((24.,8.221-i*.337,z+.367),(w,7.917,.97),.411,m.snow[5])
    m.escutcheon(24.,3.417,41.373,9.263,pulse=True)
    # Inset glass monitor on the quiet side of the roof.
    for x in (16.561,35.287):
        b.eased((x,32.18,top+.774),(14.218,28.184,1.562),.641,m.grey[3])
        for side in (-1,1):
            hi=Vector((x,32.18,top+5.79))
            d=Y*12.937*side
            lo=Vector((x+side*6.374,32.18,top+1.625))
            folded(b,s,m,(lo-d,lo+d,hi-d,hi+d),m.pane,6,seed=53)
        for y in (19.234,45.119):
            b.relief([(x-6.31,top+1.572),(x+6.31,top+1.572),(x,top+5.736)],y+.293,.685,m.tin[3])
    for i in range(2):
        x,y=51.367,22.416+i*16.614
        b.eased((x,y,top+1.886),(10.467,11.422,4.212),.571,m.tin[3])
        b.eased((x,y,top+3.662),(11.026,12.334,.754),.718,m.zinc[4])
        b.lathe((x,y,top+4.121),[(0.,4.321,m.tin[1]),(.241,4.121,m.tin[2])],20)
        for t in range(5):
            b.hoop((x,y,top+4.48),1.22+t*.71,.131,m.zinc[3],n=18,sides=5)
        s.eased((x,y,top+4.964),(10.796,11.778,.866),1.147,m.snow[5])


def barrel(m,x,h):
    """Cream rolled metal, copper ribs and a glazed half-round on each end."""
    b,s,c=m.body,m.s,m.c
    near,far=2.646,45.824
    r=6.56
    z=h+8.16
    def point(j,y):
        a=j*pi/14
        return Vector((x-r*cos(a),y,z+r*sin(a)))
    b.eased((x,24.235,h+3.956),(13.12,43.182,8.462),.316,m.pale[5])
    for y in (near,far):
        for j in range(14):
            a,bp=point(j,y),point(j+1,y)
            b.relief([(x,z-.043),(bp.x,bp.z),(a.x,a.z)],
                     y+.236,.472,m.hot if j%5 in (0,1,4) else m.cold)
            if j%2==0:
                b.bore((x,y-.337,z),a-Y*.337,.135,m.tin[2],7)
        for i in range(3):
            u=x+(i-1)*3.816
            b.front((u,y,h+3.814),(3.225,.787,5.771),.726,c.walnut[2])
            b.front((u,y-.391,h+3.817),(2.526,.292,4.624),.558,m.cold if i==1 else m.hot)
        b.box(x,y,z,13.216,1.341,.781,c.walnut[4])
    for d in (-1,1):
        u=x+d*r
        b.eased((u,24.231,z),(.841,44.227,1.584),.257,c.walnut[4])
        b.bore((u,2.321,z+.811),(u,45.937,z+.811),.243,c.gold[4],7)
    for j in range(14):
        l,q=point(j,near),point(j+1,near)
        p,t=point(j,far),point(j+1,far)
        b.prism([l,q,t,p],Z*.193,m.pale[5+int(j%6==1)])
        if 3<=j<11:
            s.prism([u+Z*.116 for u in (l,q,t,p)],Z*(.867+sin(j)*.14),m.snow[5])
    for i in range(6):
        y=near+(far-near)*i/5.
        b.bend([point(j,y)+Z*.204 for j in range(15)],.318,c.walnut[3],sides=7)
        b.bend([point(j,y)+Z*.457 for j in range(1,14)],.159,c.gold[3],sides=6)
    b.bore((x,near-.417,z+r+.413),(x,far+.417,z+r+.413),.341,c.gold[4],8)


def moorhead(m):
    b,s,c=m.body,m.s,m.c
    m.eave=32.447
    m.house(m.brick,m.lime,m.sage,seed=46,crown=m.red)
    m.door(m.pale,light=True)
    m.bay(8.241,7.864,m.sage,n=2)
    m.bay(47.205,23.812,m.sage,n=6,bow=1.824)
    for x in (3.612,13.083,34.917,60.226):
        b.eased((x,8.672,15.52),(2.873,8.332,30.995),.293,m.lime[3])
        for j in range(3):
            b.box(x,4.37,3.112+j*8.923,1.936,.637,7.881,m.lime[5])
        b.front((x,3.773,24.658),(3.662,2.443,2.164),.774,c.gold[3])
    m.planter(8.278,3.889,6.85,m.sage)
    for x in (40.226,53.973):
        m.planter(x,3.391,10.522,m.sage,4.676)
        b.eased((x,3.423,.814),(9.774,3.931,1.597),.361,m.lime[3])
        b.eased((x,3.398,1.251),(10.37,4.231,.659),.262,m.lime[4])
    m.hood(47.642,9.295,25.515,24.476,7.641,4.036,m.sage,m.milk,11)
    m.hood(8.289,9.245,25.525,9.432,7.657,4.014,m.sage,m.milk,5)
    b.front((32.,8.223,27.268),(56.367,9.621,6.173),1.937,m.sage[2])
    for j in range(14):
        x=5.947+j*4.002
        b.front((x,3.282,27.471),(3.294,.678,3.537),.477,m.hot if j%3==0 else m.cold)
        b.bore((x-1.323,2.893,26.107),(x+1.298,2.893,28.732),.133,m.sage[5],6)
    m.hood(24.,7.791,27.571,23.858,6.381,3.338,m.red,m.port,9)
    # Preserve both native roof rolls to the right of the red tower.
    h=33.2
    outline(b,s,(1.379,1.347,62.621,62.653),31.146,1.264,m.red[4],over=.436)
    outline(b,s,(1.433,1.616,62.567,62.384),32.31,.89,m.pale[5],over=.382,snow=m.snow[5])
    for x in (39.28,54.32):
        barrel(m,x,h)
    b.eased((16.72,21.911,41.871),(29.427,36.237,17.371),.963,m.red[3])
    b.front((16.702,3.505,41.69),(27.712,1.274,15.088),.921,m.red[4])
    b.eased((16.642,21.238,50.614),(31.31,39.116,1.621),.816,m.red[5])
    b.eased((16.692,21.217,51.877),(30.682,38.486,1.132),.746,c.walnut[3])
    s.eased((16.644,21.342,52.782),(30.841,38.651,1.266),.808,m.snow[5])
    m.escutcheon(16.64,2.739,41.718,8.093)
    for x in (5.487,27.793):
        for z in (36.216,47.157):
            b.knob((x,2.769,z),.424,c.gold)
    m.plate(54.08,15.947,2.188,post=False)
    for z in (13.296,18.137):
        b.bore((54.08,2.408,z),(54.08,8.983,z),.476,m.tin[2],7)


def stcloud(m):
    from northstar_clinic_roofs import hall
    b,s,c=m.body,m.s,m.c
    m.house(m.grey,m.grey,m.pale,seed=21,crown=m.tin,arched=False)
    m.door(m.tin,lanterns=False)
    m.bay(8.327,8.336,m.tin,n=2,h=15.427)
    m.bay(42.247,15.851,m.tin,n=4,h=15.427)
    m.planter(8.336,4.214,7.145,m.grey)
    m.planter(42.246,4.206,13.624,m.grey)
    for x in (3.331,13.331,34.669,50.772):
        b.eased((x,7.362,15.76),(2.894,5.264,31.376),.291,m.tin[2])
        for j in range(7):
            b.eased((x,5.434,2.386+j*4.426),(3.631,4.372,4.244),.423,m.grey[3+(j*3)%4])
            for d in (-1,1):
                b.front((x+.862*d,3.283,2.406+j*4.426),(.302,.276,3.866),.11,m.grey[2])
    b.eased((27.016,7.641,26.841),(50.794,10.326,4.946),1.267,m.tin[2])
    for i in range(12):
        x=4.694+i*4.037
        b.front((x,2.271,27.482),(3.512,.486,2.973),.741,m.hot if i%4 in (1,2) else m.pane[4])
    b.eased((26.711,6.238,24.28),(51.284,11.529,1.831),.816,m.red[4])
    b.eased((26.689,6.246,23.264),(51.121,11.233,.465),.473,c.gold[4])
    s.eased((26.692,6.316,25.626),(51.412,11.669,1.112),.718,m.snow[5])
    for x in (13.006,34.994):
        m.hanging(x,2.772,23.513,4.914)
    hall(m,12.48,m.red,m.grey,m.tin,valley=True,bays=10)
    m.escutcheon(25.816,2.387,39.073,7.491,pulse=True)
    # Quarry-finished lantern pier marks the east hip. The dressed side
    # returns run deep enough to read against both pitches at street level.
    h=m.eave+32.88
    x=56.813
    b.eased((x,7.853,h*.5),(11.273,13.128,h),.772,m.tin[1])
    for j in range(13):
        for i in (-1,1):
            u=x+i*4.818
            z=2.636+j*5.003
            b.eased((u,7.326,z),(2.422,13.432,4.896),.273,m.grey[3+(j+i)%3])
    for z,w in ((1.712,3.066),(30.971,2.662),(65.374,2.447)):
        b.eased((x,7.446,z),(13.397,14.048,w),.287,m.pale[4])
        b.eased((x,7.523,z+w*.5+.272),(12.761,13.286,.642),.34,c.gold[3])
    for i in range(6):
        z=5.144+9.873*i
        b.front((x,1.249,z+3.142),(6.271,.387,8.876),.484,m.hot if i in (0,3,5) else m.pane[3])
        b.box(x,.986,z+3.164,.733,.643,9.737,m.tin[4])
    for z in (14.957,48.396):
        b.front((x,.976,z),(5.437,.585,5.437),.919,m.tin[3])
        star(b,(x,.612,z),2.263,c.gold)
    b.eased((x,7.555,h+.511),(9.472,10.433,1.878),.517,m.sage[4])
    s.eased((x,7.655,h+1.992),(9.331,10.446,1.718),.713,m.snow[5])


def mankato(m):
    b,s,c=m.body,m.s,m.c
    m.eave=29.143
    m.house(m.lime,m.brick,m.pale,seed=93,crown=c.gold,arched=False)
    m.door(m.pale,door=m.port)
    m.bay(9.956,7.517,c.walnut,n=2,z=6.621,h=13.721,bow=1.719)
    m.bay(46.952,22.942,c.walnut,n=5,z=6.621,h=13.721,bow=2.487)
    m.planter(9.588,3.612,6.641,m.brick)
    m.planter(43.514,3.662,11.861,m.brick)
    for x in (4.738,59.262):
        b.eased((x,6.802,12.667),(4.011,9.177,25.281),.537,m.brick[3])
        b.front((x,2.311,13.681),(2.276,1.156,22.484),.877,c.gold[3])
        for z in (2.831,23.96):
            b.eased((x,6.626,z),(5.076,10.386,2.174),.439,m.pale[5])
    for x,w in ((9.571,7.617),(46.914,23.596)):
        b.eased((x,8.272,23.729),(w,9.246,3.836),.443,m.pale[5])
        for i in range(round(w/2.6)):
            b.front((x-w*.5+1.268+i*2.614,3.462,23.893),(1.743,.637,1.963),.421,m.grey[2])
    b.eased((24.,5.942,23.853),(20.862,9.637,1.446),.91,m.red[4])
    b.eased((24.,5.83,24.781),(21.487,10.588,.662),.817,m.pale[5])
    s.eased((24.,5.887,25.527),(21.333,10.591,.951),.94,m.snow[5])
    # Three diminishing tiers follow the southern clinic's low club cornice.
    outline(b,s,(1.463,1.838,62.537,61.582),25.597,1.783,c.gold[4],over=.317,snow=m.snow[5])
    for index,(rect,z,t,wall,trim) in enumerate((
        ((4.174,7.037,59.826,57.211),27.361,39.628,m.brick,m.pale),
        ((17.837,11.523,46.163,53.516),41.203,47.512,m.red,m.port))):
        if not index:
            courses(b,m,rect,z,t,wall,step=6.372,row=2.412,seed=148)
        else:
            outline(b,s,rect,z,t-z,wall[4],over=.0,r=1.238)
        for side,(a,p,span) in enumerate(faces(rect)):
            rotate(b,a,p)
            count=(3 if side%2==0 else 5) if index else (6 if side==0 else 5)
            for j in range(count):
                w=span/count
                x=(j+.5)*w
                if not side and not index and j not in (1,4):continue
                pane_height=t-z-2.66
                b.front((x,-.768,(t+z)*.5),(w*.786,1.531,pane_height+.873),
                        .847,wall[1])
                b.front((x,-1.532,(t+z)*.5),(w*.683,.42,pane_height),.525,
                        m.hot if (j+side+index)%3 else m.cold)
                b.box(x,-1.819,(t+z)*.5,.385,.439,pane_height,c.gold[4])
                if not index:
                    b.box(x,-1.845,t-3.781,w*.687,.428,.478,c.gold[4])
                    b.eased((x,-1.369,t-.434),(w*.864,2.571,1.417),.369,m.red[4])
            rotate(b)
        outline(b,s,rect,t-.418,.647,c.gold[2],over=1.321)
        outline(b,s,rect,t+.178,1.687,trim[5],over=1.739,r=.856,snow=m.snow[5])
    for x in (8.64,55.36):
        b.front((x,5.887,33.088),(4.228,4.182,11.696),.417,m.pale[5])
        for j in range(3):
            b.front((x+1.152*(j-1),3.716,33.177),(.476,.416,9.995),.147,c.gold[4])
    b.front((30.4,6.488,35.27),(18.221,6.243,15.664),2.232,m.port[2])
    m.escutcheon(30.4,2.867,35.521,8.136)
    m.plate(55.36,12.054,2.671,post=False)
    for z in (8.844,15.263):
        b.bore((55.36,3.211,z),(55.36,8.327,z),.424,m.tin[2],7)


def rochester(m):
    b,s,c=m.body,m.s,m.c
    m.eave=28.334
    m.house(m.pale,m.brick,m.pale,seed=98,crown=m.port,arched=False)
    m.door(m.port,light=True)
    m.bay(8.97,8.443,c.walnut,h=14.698,n=2,bow=.854,z=6.313)
    m.bay(47.128,23.681,c.walnut,h=14.698,n=5,bow=1.672,z=6.313)
    for x,w in ((8.638,7.334),(41.818,10.783)):
        m.planter(x,3.451,w,m.pale)
    for x in (3.73,13.266,34.734,60.27):
        b.eased((x,7.248,12.779),(3.577,7.471,25.495),.334,m.lime[5])
        b.eased((x,3.351,12.373),(1.762,1.121,23.633),.289,c.gold[4])
        b.eased((x,6.545,2.841),(4.086,8.678,5.634),.364,m.brick[3])
        b.eased((x,6.553,5.646),(4.453,8.857,.614),.221,m.red[4])
    b.eased((32.,6.531,23.428),(59.321,7.691,2.445),.632,m.port[3])
    # Rounded drop canopy below the trace with three narrow illuminated returns.
    for z,w,d,ink in ((22.748,24.081,9.822,m.port[2]),(23.224,24.329,10.451,m.hot),
                       (24.287,24.712,11.341,m.red[4])):
        b.eased((24.,6.218,z),(w,d,1.667 if z>24. else .835),2.197,ink)
    s.eased((24.,6.226,25.366),(24.677,11.366,.871),2.187,m.snow[5])
    m.plate(53.648,14.193,2.688,post=False)
    for z in (11.331,17.214):
        b.bore((53.648,3.465,z),(53.648,8.717,z),.331,c.gold[3],8)
    # Superelliptic red roof with a continuous front and rear reveal.
    z=27.2
    def p(i,y):
        t=i/24.
        return Vector((1.76+60.48*t,y,z+13.84*max(.0,sin(t*pi))**.5))
    for y in (4.24,59.76):
        for i in range(24):
            a,u=p(i,y),p(i+1,y)
            b.relief([(a.x,z-1.46),(u.x,z-1.46),(u.x,u.z),(a.x,a.z)],
                     y+.82,1.64,m.port[4])
        b.bend([p(j,y)+Z*.224 for j in range(25)],.817,m.red[4],sides=8)
        b.bend([p(j,y)+Y*(-.716 if y<32 else .716) for j in range(25)],.183,c.gold[4],sides=7)
    for j in range(9):
        near=4.24+j*6.169
        far=near+6.169
        for i in range(24):
            a,u,v,t=p(i,near),p(i+1,near),p(i+1,far),p(i,far)
            b.prism([a-Z*.447,u-Z*.447,v-Z*.447,t-Z*.447],Z*.612,
                    m.red[3+int((i+j)%5 in (1,2))])
            if 0<i<23:
                s.prism([q+Z*.15 for q in (a,u,v,t)],Z*(.622+.1*sin(j*8.3+i)),m.snow[5])
        b.bend([p(i,near)+Z*.22 for i in range(25)],.266,m.port[5],sides=7)
    for side in (-1,1):
        x=32.+side*17.892
        b.front((x,3.461,30.721),(16.734,1.211,4.981),1.734,m.port[2])
        for i in range(6):
            b.front((x+(i-2.5)*2.469,2.838,30.707),(1.973,.431,2.254),.443,m.sea)
    m.escutcheon(32.,2.961,33.733,8.396,pulse=True)

