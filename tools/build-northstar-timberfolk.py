"""Painted lumber camp monument for Bemidji with the original town's log sled and axe."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Bemidji • winter timber")
c=HousePaint()

from northstar_carving import Carving, cuff, curl, form, hobnail, oval
from northstar_farmstead import Farm, casting, star
from northstar_navigation import rotate
from northstar_yard import exhibit


f=Carving()
farm=Farm(c)
skin=f.skin
hair=f.hair
cloth=f.check
denim=f.jean
gold=c.gold
leather=f.hide
stone=f.granite
snow=farm.snow
slate=farm.tin
plant=Vector((30.753,-3.648,9.27))


def pants(b,ice):
    # The weight is over the right heel. The other boot rests farther
    # forward and six pixels higher, on a short stump.
    for s in (-1,1):
        p=Vector((-7.58,-4.79,5.87)) if s<0 else Vector((7.818,1.519,0))
        turn=.277*s
        for body in (b,ice):
            rotate(body,turn,plant+p)
        hobnail(b,f,c)
        oval(ice,(0,-6.374,4.193),(2.971,1.556,.576),snow[5],.082,14,5)
        for body in (b,ice):rotate(body,0,plant)
        # The jeans fold and turn with the bent knee. A broad cuff seats
        # the upper edge of each work boot inside the trouser leg.
        z=p.z+8.377
        ax=p.x
        ay=p.y
        knee=Vector((-7.66,-6.978,21.237)) if s<0 else Vector((7.005,.647,17.572))
        kx,ky,kz=knee
        leg=[(ax,ay,z-.433,3.531,3.426),(ax,ay,z+.397,3.972,3.841),
             (ax,ay,z+1.13,4.121,3.998),(ax,ay,z+2.172,3.862,3.668),
             (ax,ay-.216,kz-2.218,3.812,3.681),(kx,ky,kz-.85,4.185,4.236),
             (kx,ky,kz+.34,4.202,4.556),(kx*.971,ky*.947,kz+1.26,3.896,4.181),
             (kx*.931,ky*.731,kz+3.19,4.356,4.667),(s*5.418,ky*.322,26.102,4.887,5.211),
             (s*4.678,0,29.107,4.721,5.391),(s*4.108,.038,31.693,4.384,5.363)]
        form(b,leg,lambda i,j:denim[[1,3,4,3,2,3,3,2,3,3,3][j]],20,.863)
        form(b,[(ax,ay,z+.286,4.069,4.019),(ax,ay,z+.41,4.251,4.138),
                (ax,ay,z+1.981,4.301,4.236),(ax,ay,z+2.283,4.044,3.874)],denim[4],20,.873)
        b.bend([(x+s*(r+.018),y-.479,h) for x,y,h,r,_ in leg[3:-1]],.11,denim[5],5)
        b.bend([(kx-2.836,ky-3.36,kz-.056),(kx-.517,ky-4.357,kz+.087),
                (kx+2.308,ky-3.784,kz-.056)],.133,denim[2],6)
        b.bend([(s*8.763,-3.572,30.06),(s*7.179,-5.547,28.998),(s*5.831,-5.913,28.539)],
               .149,denim[4],6)
    form(b,[(0,.381,26.919,5.896,4.363),(0,0,29.756,9.343,6.181),
            (0,0,31.919,9.141,6.057)],denim[2],22,.831)
    for z,r,h,ink in [(29.917,9.964,3.726,f.boot[1]),(30.141,10.086,3.026,f.boot[3])]:
        form(b,[(0,0,z,r,6.439),(0,0,z+h,r,6.456)],ink,24,.821)
    for s in (-1,1):
        b.front((s*5.679,-5.606,31.841),(1.312,.743,4.615),.352,denim[3])
        b.bore((s*5.704,-5.639,30.371),(s*5.704,-6.143,30.371),.295,gold[3],7)
    b.front((0,-6.491,31.728),(6.458,1.019,4.036),.863,gold[2])
    b.front((0,-7.019,31.752),(5.941,.399,3.493),.754,gold[5])
    b.front((0,-7.246,31.761),(5.042,.207,2.787),.436,f.boot[2])
    star(b,(0,-7.365,31.757),1.718,gold)


def plaid(i,j):
    dark=(i//2)%2
    cross=(j//2)%2
    index=5-2*dark-2*cross
    if i%4==0 and j%4==0:
        index+=1
    return cloth[index]


def shirt(b):
    # A continuous buffalo check turns round the back. Shoulder pleats
    # and the folded collar are independent raised cuts.
    profile=[(9.017,5.806),(9.874,6.378),(10.13,6.818),(10.288,7.06),
             (10.464,7.165),(10.794,7.343),(11.133,7.526),(11.827,7.629),
             (12.442,7.481),(13.118,7.107),(12.617,6.911),(10.631,6.398),
             (7.449,5.432),(5.494,4.071)]
    form(b,[(0,.063+j*.041,32.615+j*1.537,w,d) for j,(w,d) in enumerate(profile)],plaid,32,.868)
    b.front((0,-6.859,41.736),(1.813,.731,16.371),.361,cloth[2])
    for j in range(5):
        z=35.107+j*3.114
        p=Vector((0,-7.208,z))
        b.bore(p,p-Y*.416,.464,c.iron[1],10,.379)
        b.bore(p-Y*.379,p-Y*.544,.206,gold[4],8)
    for s in (-1,1):
        x=s*6.612
        # Quilt the two breast pockets into the same cloth.
        b.relief([(x-2.641,45.793),(x-2.456,41.753),(x,40.639),(x+2.456,41.753),(x+2.641,45.793)],
                 -5.283,1.037,cloth[3])
        b.relief([(x-2.527,46.096),(x+2.527,46.096),(x+2.227,44.861),(x,44.119),(x-2.227,44.861)],
                 -6.183,.461,cloth[1])
        b.bore((x,-6.619,45.156),(x,-6.927,45.156),.378,gold[4],8)
        curl(b,[(s*7.117,-6.033,33.223,.631),(s*8.076,-5.651,38.892,.661),
                (s*9.038,-5.347,44.311,.681),(s*9.426,-5.219,48.186,.752),
                (s*8.937,-3.961,50.409,.802),(s*8.061,.327,51.569,.794),
                (s*8.054,5.562,48.118,.731),(s*5.574,6.611,42.498,.626),
                (s*4.294,6.289,32.479,.746)],f.boot[2],9)
        b.front((s*8.419,-6.09,39.949),(2.376,.874,2.996),.371,gold[3],2)
        b.front((s*8.412,-6.545,39.946),(1.599,.366,2.123),.261,f.boot[1],2)
        b.box(s*8.418,-6.704,40.115,1.914,.343,.363,gold[5])
        b.relief([(s*.471,48.884),(s*2.631,44.903),(s*7.811,49.291),(s*5.788,52.578)],
                 -5.51,1.948,cloth[5])
        brace=[(s*.471,-7.553,48.884),(s*2.631,-7.553,44.903),(s*7.811,-7.553,49.291)]
        b.bend(brace,.206,cloth[1])
    form(b,[(0,.191,48.184,4.563,4.657),(0,.111,51.118,5.274,4.962),
            (0,0,57.064,5.191,5.221)],skin[2],16)


def gloves(b,s,grip):
    # The haft runs through the fist. Fold each finger round to the
    # inner palm and wrap the thumb back across the index finger.
    rotate(b,-.142*s,plant+grip)
    oval(b,(.15*s,.646,0),(3.402,2.347,3.521),leather[3],-.142*s,16,8,power=.783)
    if s>0:
        for i in range(4):
            h=2.419-i*1.438
            curl(b,[(2.24,.19,h+.121,.829),(2.557,-1.211,h,.948),
                    (1.446,-2.632,h-.082,.974),(-.665,-2.726,h-.217,.836),
                    (-1.486,-2.049,h-.341,.648)],leather[4-i%2],9)
        curl(b,[(-2.419,.017,1.578,1.217),(-2.742,-1.031,2.951,1.171),
                (-1.787,-2.442,3.167,1.142),(-.652,-3.093,2.816,.914),
                (.171,-3.113,2.296,.632)],leather[5],10)
    else:
        for i in range(4):
            x=-2.222+i*1.391
            curl(b,[(x,-.811,1.763,.903),(x,-2.229,1.049,.924),
                    (x+.074,-2.472,-.372,.858),(x+.081,-1.714,-1.972,.882),
                    (x+.128,-.531,-2.319,.657)],leather[4-i%2],9)
        curl(b,[(2.474,.084,-.871,1.154),(2.803,-1.496,-.713,1.249),
                (2.442,-2.767,.55,1.073),(1.873,-3.149,1.273,.864),
                (1.376,-3.124,1.418,.426)],leather[5],9)
    rotate(b,0,plant)


left=Vector((-17.628,-10.193,31.267))
right=Vector((19.922,-10.688,39.472))


def arms(b,ice):
    for s in (-1,1):
        shoulder=Vector((10.083*s,1.019,47.922))
        elbow=Vector((16.881*s,-.183,37.449 if s>0 else 36.189))
        hand=right if s>0 else left
        upper=(elbow-shoulder).normalized()
        lower=(hand-elbow).normalized()
        cuff(b,shoulder,elbow,[(-.211,2.186),(-.134,3.741),(.0,4.813),
             (.171,5.046),(.313,4.914),(.491,4.684),(.643,4.086),(.726,4.113),(.84,3.782)],
             plaid,20)
        cuff(b,shoulder,elbow,[(.527,4.736),(.571,4.896),(.697,4.832),(.807,4.672),(.838,4.011)],
             lambda i,j:[cloth[1],cloth[2],cloth[4],cloth[1]][j])
        cuff(b,shoulder,elbow,[(.695,4.85),(.789,4.784)],lambda i,j:cloth[3+i//2%2],20)
        oval(b,elbow-upper*.872,(3.589,3.865,4.096),skin[3],n=16)
        cuff(b,elbow,hand,[(-.17,2.793),(-.024,3.445),(.196,3.877),(.393,3.413),
             (.584,2.813),(.794,2.639)],skin[4],18)
        cuff(b,elbow,hand,[(.483,3.936),(.528,4.107),(.64,3.811),(.83,3.143)],
             lambda i,j:[leather[2],leather[4],leather[3]][j],16)
        cuff(b,elbow,hand,[(.69,3.797),(.777,3.653)],f.boot[3])
        gloves(b,s,hand)
        p=shoulder+upper*.854+Z*4.099
        oval(ice,p,(4.319,4.283,1.607),snow[6],s*.39,16,6)
        oval(ice,p+Vector((s*2.481,-1.109,-1.117)),(3.341,2.621,1.447),snow[5],s*.58,12,5)


def axe(b,ice):
    rotate(b,-.143,plant+right)
    rotate(ice,-.143,plant+right)
    curl(b,[(-.884,1.146,-28.294,1.572),(-1.328,1.311,-27.164,1.398),
            (-1.754,1.39,-22.016,1.137),(-1.343,.684,-14.432,1.197),
            (0,0,-3.624,1.116),(.0,0,7.016,1.141),(.194,0,19.914,1.232),
            (.193,.0,23.882,1.056)],c.oak[3],12)
    b.lathe((-1.017,1.233,-28.914),[(0,1.164,f.boot[2]),(.467,1.638,f.boot[3]),
        (1.326,1.674,f.boot[4]),(1.712,1.596,gold[3]),(1.973,1.299,gold[4])],12)
    b.lathe((0,0,8.711),[(0,1.232,leather[1]),(.239,1.399,leather[2]),(5.037,1.402,leather[2]),
            (5.596,1.366,gold[2]),(6.038,1.184,gold[4])],12)
    for i in range(5):
        b.hoop((0,0,9.611+i*.845),1.446,.188,f.boot[3],n=12,sides=5)
    # Forged poll, rounded throat and a widening bit with a bright grind.
    b.eased((-.639,0,19.69),(6.253,4.238,6.617),.752,c.iron[2])
    b.eased((-3.587,0,19.762),(1.29,4.831,7.081),.237,c.iron[3])
    profile=[(1.303,16.596),(3.713,16.493),(6.1,15.598),(8.803,13.519),
             (9.619,16.184),(9.893,19.84),(9.536,23.169),(8.697,25.528),
             (5.213,24.113),(2.054,23.143),(.877,23.126)]
    b.relief(profile,1.793,3.586,c.iron[3])
    blade=[(6.701,15.179),(8.803,13.519),(9.619,16.184),(9.893,19.84),
           (9.536,23.169),(8.697,25.528),(6.742,24.728),(7.881,21.228),(7.943,17.847)]
    b.relief(blade,1.872,3.754,c.iron[6])
    b.relief([(1.09,22.671),(6.271,24.137),(7.193,21.133),(5.931,22.065)],
             -1.793,.071,c.iron[4])
    b.bore((-.417,-2.028,19.744),(-.417,-2.636,19.744),.747,gold[4],10)
    oval(ice,(2.86,0,23.954),(7.153,2.833,1.361),snow[5],-.203,16,6)
    rotate(b,0,plant)
    rotate(ice,0,plant)


def lamp(b):
    rotate(b,-.139,plant+left)
    b.bend([(-4.141,0,-9.143),(-4.141,0,-2.931),(-3.658,0,-1.417),
            (-2.863,0,-.939),(2.867,0,-.939),(3.679,0,-1.527),(4.118,0,-2.899),
            (4.118,0,-9.144)],.324,c.iron[2],7)
    b.lathe((0,0,-18.773),[(0,3.431,c.iron[1]),(.362,3.984,c.iron[2]),(.997,4.039,c.iron[3]),
        (1.686,3.414,gold[2]),(2.453,3.087,gold[4]),(2.843,3.191,c.iron[1]),
        (3.174,2.637,c.iron[2]),(4.384,2.816,c.lit),(7.866,2.546,c.cream),
        (9.281,2.361,c.lit),(9.643,3.464,gold[4]),(10.083,3.796,c.iron[1]),
        (10.633,3.843,c.iron[3]),(11.417,2.586,c.iron[2]),(12.362,2.481,c.iron[1]),
        (12.871,2.866,gold[4]),(13.128,2.167,c.iron[1]),(13.514,.732,c.iron[2])],16)
    for i in range(6):
        a=i*tau/6+.238
        v=ray(a)
        b.bend([v*3.174-Z*16.116,v*3.311-Z*14.167,v*3.178-Z*9.291],.232,c.iron[2],6)
    for s in (-1,1):
        b.bend([(s*3.216,0,-17.782),(s*4.473,0,-16.341),(s*4.483,0,-10.716),
                (s*3.416,0,-8.523)],.485,c.iron[2])
        b.bore((s*3.791,0,-9.47),(s*4.667,0,-9.47),.742,gold[3],8)
    rotate(b,0,plant)


def portrait(b,ice):
    for part in (b,ice):
        rotate(part,-.101,plant+Vector((-.349,.46,59.965)))
    # Chin, cheeks, temples and crown of the carved head. A slight
    # turn toward the sled also reveals the ear and rolled cap band.
    form(b,[(0,-.466,-8.216,3.874,4.01),(0,-.317,-6.682,6.279,5.444),
         (0,-.131,-4.713,7.327,6.396),(0,0,-1.971,8.047,6.884),
         (0,.021,.986,8.236,6.961),(0,.211,4.786,7.981,6.939),
         (0,.38,6.129,7.412,6.64),(0,.429,8.167,6.291,5.441),
         (0,.621,9.341,4.597,4.992)],skin[4],24,.923)
    oval(b,(0,2.211,.469),(8.776,6.279,9.679),hair[2],n=20,rows=12)
    for s in (-1,1):
        oval(b,(s*8.136,.381,-.155),(1.606,1.913,2.623),skin[3],s*.153)
        oval(b,(s*8.608,-.718,-.192),(.918,.73,1.644),skin[2])
        oval(b,(s*8.622,-1.248,-.599),(.641,.451,.884),skin[4])
        oval(b,(s*7.294,-2.654,1.513),(1.216,1.034,4.527),hair[2],s*.116)
        oval(b,(s*4.742,-5.321,-1.628),(2.694,1.874,2.337),skin[4],s*.08,n=16)
        oval(b,(s*5.491,-6.978,-1.692),(1.244,.211,.592),skin[3],-s*.113)
        # Recess each eye under the brow, with a narrow cream crescent
        # around a dark inset pupil and a pinprick of varnish.
        x=s*3.497
        oval(b,(x,-6.416,.883),(1.709,.728,1.847),hair[2],s*.04,n=16)
        oval(b,(x,-6.665,.693),(1.598,.728,1.617),c.ivory[4],s*.04,n=16)
        oval(b,(x+.116,-7.172,.672),(.992,.518,1.29),hair[1],n=16)
        oval(b,(x+.172,-7.44,.856),(.686,.32,.896),hair[0])
        oval(b,(x-.214,-7.717,1.284),(.341,.119,.349),c.ivory[6],n=10,rows=6)
        curl(b,[(s*1.399,-6.971,3.101,.246),(s*2.424,-7.081,3.528,.742),
                (s*4.134,-6.641,3.743,.821),(s*5.473,-5.934,3.368,.573),
                (s*6.177,-5.527,2.734,.105)],hair[1],10)
        curl(b,[(s*4.523,-7.114,3.898,.11),(s*3.771,-7.453,4.111,.212),
                (s*2.184,-7.647,3.647,.074)],hair[4],7)
    # A rounded nose, a parted moustache with curled ends, and a smile
    # recessed behind it. Individual locks flow into the beard point.
    oval(b,(0,-6.776,.226),(1.448,1.363,2.318),skin[4],n=16)
    oval(b,(0,-3.783,-6.913),(7.138,5.311,6.661),hair[2],n=22,rows=11,power=.942)
    for j in range(-4,5):
        x=1.518*j
        z=-13.613+.343*j*j
        y=-7.923+.164*j*j
        curl(b,[(x*1.031,y+1.762,-3.798,1.826),(x,y+.747,-6.972+.119*j*j,1.699),
                (x*.989,y+.391,-9.414+.231*j*j,1.551),(x*.797,y+1.111,z+.973,.846),
                (x*.639,y+2.391,z,.157)],hair[2+j%2],10)
        curl(b,[(x*.856,y-.741,-8.16+.212*j*j,.251),
                (x*.919,y-.867,-9.413+.212*j*j,.326),
                (x*.801,y+.272,z+1.418,.077)],hair[4],7)
    oval(b,(0,-8.883,-5.059),(3.425,1.011,1.995),hair[0],n=18)
    curl(b,[(-2.896,-9.434,-4.643,.152),(-1.443,-9.879,-5.203,.38),
            (.091,-9.984,-5.126,.411),(1.922,-9.819,-4.98,.355),
            (2.914,-9.294,-4.378,.217)],c.ivory[5],8)
    for s in (-1,1):
        curl(b,[(.197*s,-8.243,-2.08,1.113),(1.593*s,-8.746,-2.463,1.576),
                (3.706*s,-8.617,-3.138,1.723),(5.24*s,-8.152,-3.444,1.314),
                (6.81*s,-7.354,-3.023,.83),(7.695*s,-6.514,-1.889,.196)],hair[2],12)
        curl(b,[(.946*s,-9.819,-1.935,.183),(2.231*s,-10.062,-2.366,.326),
                (4.581*s,-9.927,-3.29,.299),(6.357*s,-8.148,-3.139,.114)],hair[4],7)
    oval(b,(0,-8.396,-1.219),(2.121,1.986,1.607),skin[4],n=18,rows=10)
    oval(b,(-.439,-10.256,-.756),(.921,.211,.559),skin[5],-.216,n=12,rows=7)
    hat(b,ice)
    rotate(b,0,plant)
    rotate(ice,0,plant)


def hat(b,ice):
    form(b,[(0,0,4.664,8.78,7.524),(0,0,5.039,9.463,8.017),
            (0,0,6.833,9.596,8.181),(0,.352,8.921,9.131,8.146),
            (-.432,.838,10.378,8.038,7.196),(-1.167,1.216,11.902,6.023,5.869),
            (-1.931,1.261,12.726,3.162,3.016),(-2.214,1.386,13.319,.727,1.221)],cloth[4],24,.928)
    form(b,[(0,-.051,4.994,9.351,8.129),(0,-.027,5.227,9.916,8.735),
            (0,0,7.63,9.814,8.688),(0,0,8.312,9.482,8.181)],
         lambda i,j:cloth[[1,2+i%2,5][j]],48,.941)
    for s in (-1,1):
        curl(b,[(s*8.093,-4.673,8.061,.176),(s*6.943,-4.806,9.567,.163),
                (s*4.952-.581,-4.152,11.461,.204),(-2.031,.266,13.073,.106)],cloth[2],6)
    oval(b,(0,-6.23,5.061),(8.139,4.813,.566),f.boot[1],-.113,22,7,X,.798)
    oval(b,(-.068,-6.72,5.352),(8.076,4.447,.496),cloth[3],-.113,22,7,X,.793)
    b.lathe((.0,-8.389,7.311),[(-.029,2.138,f.boot[2]),(.494,2.112,gold[3]),(.6,1.884,
            gold[5]),(.672,1.641,c.iron[2])],16,-Y)
    star(b,(0,-9.079,7.292),1.621,gold)
    oval(ice,(-1.17,.652,11.843),(7.262,6.092,1.916),snow[6],.085,n=20)
    oval(ice,(3.967,-8.061,5.847),(2.814,2.144,.617),snow[5],.143,n=14)


def nameplate(b):
    # Raised casting on a slanted reader's rail in front of the carver.
    rotate(b,0,(30.131,-32.738,4.511))
    b.eased((0,0,.934),(41.636,8.566,1.885),1.672,stone[1])
    b.eased((0,.847,2.971),(39.234,4.221,4.537),.517,stone[3])
    a=.645
    u=Matrix.Rotation(a,3,"X")
    p=Vector((0,-.17,4.436))
    b.eased(p,(41.99,9.56,1.28),1.315,gold[3],turn=u)
    b.eased(p+u@Z*.672,(40.947,8.762,.671),1.234,slate[1],turn=u)
    b.eased(p+u@Z*.98,(39.988,7.734,.254),1.18,slate[2],turn=u)
    def at(x,y,h=1.264):
        return p+u@Vector((x,y,h))
    for s in (-1,1):
        for k in (-1,1):
            b.bore(at(s*18.51,k*2.849,1.093),at(s*18.51,k*2.849,1.48),.438,gold[4],8,.356)
        for j in range(3):
            y=.713*j-.713
            b.bore(at(s*14.994,y),at(s*(18.314-abs(j-1)),y),.169,gold[3],6)
    casting(b,"BEMIDJI",at,gold[5])
    rotate(b)


def plinth(b,ice):
    # Two courses of split granite and a pitched cap. The top of the
    # cap is the common 4.5px bearing for the sled and monument.
    for z,w,d,h,r,ink in [(.612,123.297,81.257,1.367,5.776,stone[2]),
            (2.411,121.773,79.491,2.647,5.24,stone[3]),
            (3.629,122.638,80.521,1.015,5.733,stone[4]),
            (4.107,121.874,79.792,.786,5.621,stone[5])]:
        b.eased((0,.93,z),(w,d,h),r,ink)
    for s in (-1,1):
        for j in range(12):
            b.eased(((j-5.5)*9.213,.93+s*39.836,2.31),(9.17,.61,1.816),.214,stone[2+j%3],n=2)
        for j in range(8):
            b.eased((s*60.962,.93+(j-3.5)*8.758,2.343),(.571,8.662,1.852),.221,stone[3+j%2],n=2)
    ice.eased((0,.934,4.595),(122.719,80.213,1.097),5.947,snow[5],edge=.523,n=5)
    for z,w,d,h,ink in [(5.33,53.129,45.496,1.732,stone[1]),
            (6.642,51.387,43.918,1.447,stone[2]),(7.479,50.48,43.041,.66,gold[3]),
            (8.476,49.634,42.156,1.588,stone[3])]:
        b.eased((plant.x,plant.y,z),(w,d,h),5.292,ink)
    ice.eased((plant.x,plant.y,9.164),(49.613,41.723,.918),5.414,snow[5])
    rotate(b,0,plant)
    rotate(ice,0,plant)
    foot=Vector((-7.891,-6.858,0))
    b.lathe(foot,[(-.037,7.931,farm.ledge[2]),(1.313,7.125,c.walnut[2]),
              (5.342,6.863,c.walnut[3]),(5.87,6.355,c.oak[4])],18,smooth=False)
    for j in range(14):
        a=j*tau/14
        b.bore(foot+ray(a)*7.792,foot+ray(a)*6.923+Z*(4.941+.468*sin(j)),.523,c.walnut[2+j%3],6,.12)
    b.hoop(foot+Z*5.894,5.459,.103,c.walnut[3],n=20,sides=5)
    for x,y,z,w in [(18.83,11.577,9.457,3.338),(-15.513,-12.232,9.269,3.333),(-8.672,9.218,9.471,3.661)]:
        oval(ice,(x,y,z-plant.z),(w,2.462,1.684),snow[6],n=12,rows=6)
    rotate(b)
    rotate(ice)
    nameplate(b)


def monument():
    b=Joinery("Monument",c)
    ice=Joinery("MonumentSnow",c)
    plinth(b,ice)
    pants(b,ice)
    shirt(b)
    arms(b,ice)
    portrait(b,ice)
    lamp(b)
    axe(b,ice)
    b.finish()
    ice.finish()


monument()
export(MODELS/"northstar_furnishings"/"timberfolk.glb")
exhibit(scene,source,studio,c,"timberfolk",camera=(91,-239,114),snow_camera=(-71,-242,133),
        focus=(0,-1,33.623),lens=56,width=1512,height=1056,samples=18,
        references={"logsled":[("Sled",-27.5,1.5,4.5),("SledSnow",-27.5,1.5,4.5)]})
