"""The reading rooms. Separate bindings, page blocks and open sewn signatures."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Minnesota reading room")
c=HousePaint()


def volumes(b,z,k,tall,mixed,hymns=False):
    bank=[c.juniper,c.red,c.teal,c.walnut,c.iris,c.plum,c.sky,c.ash]
    x=-6.384
    if hymns:
        for j in range(6):
            x=-5.149+2.06*j
            b.book((x,.86,z),(1.942,7.438,7.128-.104*(j%3)),c.red if k else c.sky)
        return
    for j,w in enumerate((1.091,1.734,1.314,1.474,1.211,1.804,1.094)):
        if mixed and j==4:
            break
        h=6.989 if tall and j%3!=1 else 6.281
        if j==2 or (j+k)%4==2:
            h-=1.093
        b.book((x+w*.5,1.094+.282*cos(j*1.823),z),(w,6.774+.499*sin(j*4),h),
               bank[(3*j+5*k)%8])
        x+=w+.074
    if mixed:
        for j in range(3):
            b.folio((3.116+cos(7*j)*.254,-.621,z+1.447*j),5.736,6.314,1.444,
                    bank[(3*j+k+1)%8],.096-.074*j)
    else:
        b.book((x+.804,.759,z),(1.623,6.447,6.693),bank[(k+2)%8],.138)


def reading_box(label,wood,mixed):
    # An open-backed book bin where full shelves would cover a lamp or
    # window. The books sit high enough to read the bindings from the aisle.
    b=Joinery(label,c)
    for z,w,d,h,t in [(.752,14.994,10.991,1.504,2),(1.483,15.576,11.628,.818,4),
                      (2.222,15.949,12.064,.758,3)]:
        b.eased((0,0,z),(w,d,h),.287,wood[t],n=2)
    for s in (-1,1):
        b.front((7.153*s,.232,6.017),(1.399,10.484,7.163),.489,wood[4],n=2)
        b.box(7.142*s,-5.117,6.047,.671,.341,6.348,wood[2])
        for z in (3.583,8.613):
            b.bore((7.142*s,-5.241,z),(7.142*s,-5.588,z),.185,c.gold[4],8)
    b.eased((0,5.069,5.784),(13.22,.912,6.732),.239,wood[2],n=2)
    b.eased((0,-4.246,3.048),(13.319,.777,.919),.309,wood[4],n=2)
    b.box(0,-4.715,3.067,12.814,.194,.237,c.gold[4])
    volumes(b,2.602,int(mixed),True,mixed)
    b.finish()


def bookcase(label,wood,mode):
    b=Joinery(label,c)
    b.eased((0,0,1.366),(15.268,11.681,2.711),.428,wood[2])
    b.eased((0,0,.677),(15.584,11.948,.714),.268,wood[4])
    b.eased((0,0,2.531),(15.677,12.041,.896),.267,wood[4])
    b.box(0,5.209,11.357,14.319,1.504,17.395,wood[1])
    for x in (-7.087,7.087):
        b.eased((x,.046,11.212),(1.473,11.211,17.628),.207,wood[3],n=2)
        b.front((x,-5.687,11.467),(1.058,.346,16.626),.183,wood[4],2)
        for z in (3.379,18.798):
            b.bore((x,-5.862,z),(x,-6.091,z),.243,c.gold[4],9)
        b.box(x,-5.866,11.137,.43,.113,13.298,wood[3])
        b.box(x-.139,-5.933,11.126,.092,.039,13.284,wood[5])
    b.box(0,.23,11.113,13.757,10.531,1.068,wood[3])
    b.box(0,-5.118,11.126,13.469,.211,.386,wood[5])
    for z,d,w,h,ink in [(19.575,11.91,15.387,.731,wood[2]),(20.014,12.021,15.764,.256,c.gold[4]),
                        (20.573,12.596,15.959,.946,wood[4]),(21.119,12.182,15.416,.334,wood[5])]:
        b.eased((0,0,z),(w,d,h),.198,ink,n=2)
    b.eased((0,0,21.288),(13.713,10.571,.067),.367,wood[2],n=2)
    b.eased((0,0,21.319),(13.346,10.177,.073),.292,wood[4],n=2)
    for s in (-1,1):
        b.box(0,s*1.697,21.356,13.258,.047,.021,wood[3])
        for d in (-1,1):
            b.box(6.369*s,4.864*d,21.391,.756,.756,.066,wood[2],pi*.25)
            b.bore((6.369*s,4.864*d,21.412),(6.369*s,4.864*d,21.486),.213,c.gold[4],8)
    for k,z in enumerate((2.998,11.659)):
        if mode=="cards":
            for row in range(2):
                for col in range(3):
                    x=(col-1)*4.177
                    y=z+row*3.758+1.843
                    b.drawer(x,-5.089,y,4.133,3.679,wood)
                    b.front((x,-5.536,y+1.016),(2.518,.167,.81),.128,c.gold[4],1)
                    b.box(x,-5.64,y+1.001,2.114,.044,.531,c.paper[4])
                    b.box(x-.242,-5.671,y+.969,1.307,.043,.161,c.iron[3])
        elif mode=="files":
            for j in range(4):
                x=(-1.5+j)*3.06
                ink=[c.juniper,c.sky,c.walnut,c.red][(j+k)%4]
                b.box(x,0,z+3.436,2.907,8.854,6.854,ink[3])
                b.front((x,-4.467,z+4.533),(2.487,.236,3.212),.342,ink[2])
                b.front((x,-4.624,z+4.533),(2.155,.188,2.907),.285,c.paper[3])
                b.box(x,-4.742,z+5.016,1.387,.094,.316,ink[4])
                b.bore((x,-4.416,z+1.248),(x,-4.692,z+1.248),.46,c.gold[4],11)
                b.bore((x,-4.65,z+1.248),(x,-4.741,z+1.248),.277,c.iron[1],11)
        else:
            volumes(b,z,k,k==1,(mode=="mixed")==bool(k),mode=="hymns")
    b.finish()


def spread(label,ink,listed):
    b=Joinery(label,c)
    # Embedded leaves with a rounded fore edge and a V at the binding.
    # The bookmark threads through the centre of the hand-stitched spine.
    for side in (-1,1):
        b.eased((side*2.808,0,.223),(5.694,8.684,.436),.194,ink[3],n=2)
        def loc(x,y,z=0):
            f=x/5.424
            return (side*x,y,1.032+.753*sin(f*pi*.961)+.184*f+z)
        for j in range(9):
            a,d=.021+5.367*j/9,.021+5.367*(j+1)/9
            corners=[loc(a,-4.063),loc(d,-4.063),loc(d,4.063),loc(a,4.063)]
            if side<0:
                corners.reverse()
            high=b.verts(corners)
            foot=b.verts([(x,y,.374) for x,y,z in corners])
            b.connect(foot,high,c.paper[3])
            b.face(high,c.paper[5])
        for layer in (.516,.766):
            b.box(side*5.371,0,layer,.043,8.074,.058,c.paper[2])
            b.box(side*2.691,-4.069,layer,5.401,.044,.071,c.paper[2])
        def trace(x0,x1,y0,y1,mat,z=.041):
            n=max(1,int((x1-x0)*2))
            for j in range(n):
                a,d=x0+(x1-x0)*j/n,x0+(x1-x0)*(j+1)/n
                pts=[loc(a,y0,z),loc(d,y0,z),loc(d,y1,z),loc(a,y1,z)]
                b.panel(pts if side>0 else pts[::-1],mat)
        trace(.579,4.716,2.873,3.236,ink[3])
        if listed:
            for j in range(6):
                y=1.92-j*.859
                trace(.586,2.791+.483*sin(j),y,y+.193,c.ash[2])
                trace(3.982,4.738,y,y+.246,c.red[3] if j%4==3 else c.iron[2])
            trace(3.422,3.537,-2.969,2.676,c.red[4])
            trace(.586,4.726,-3.246,-3.137,c.sky[4])
        elif side==1:
            for j in range(5):
                y=1.999-j*1.034
                trace(.687,3.867+.631*cos(j*1.311),y,y+.194,c.ash[2])
                trace(.68,4.431,y-.382,y-.261,c.iron[4])
        else:
            trace(.687,4.648,-.812,2.428,c.sky[4])
            for j in range(7):
                x=.688+.564*j
                h=.385+.499*cos(j*1.192)
                trace(x,x+.559,h,2.434,c.teal[6],.071)
                trace(x,x+.563,-.814,h-.366,c.juniper[3],.087)
            for j in range(2):
                trace(1.232,4.337+.16*j,-1.831-.694*j,-1.649-.694*j,c.walnut[3])
    b.bore((0,-4.31,.461),(0,4.313,.461),.479,ink[3],10)
    b.bend([(0,4.017,1.236),(0,-4.011,1.246),(.28,-4.483,.786),
            (1.241,-4.917,.389)],.167,c.red[3],6)
    b.finish()


def papers():
    b=Joinery("stack",c)
    for j,(ink,x,t) in enumerate([(c.red,.11,-.168),(c.iris,-.509,.081),(c.teal,.056,.222)]):
        b.folio((x,0,j*1.622),8.871,6.731,1.625,ink,t)
    b.eased((.111,0,4.913),(4.963,3.207,.108),.249,c.iron[2],turn=Matrix.Rotation(.222,3,"Z"))
    b.box(.142,.141,4.986,4.219,2.64,.072,c.gold[4],.222)
    for j in range(2):
        b.box(.163*j,.63-j*.787,5.041,2.472+j*.678,.287,.083,c.walnut[2],.222)
    b.finish()
    b=Joinery("folio",c)
    b.folio((0,.169,0),8.439,9.845,1.671,c.red)
    b.eased((0,.162,1.676),(7.661,8.989,.222),.523,c.gold[4])
    b.eased((0,.163,1.832),(7.256,8.524,.153),.524,c.plum[2])
    b.box(0,.163,1.963,3.887,3.887,.153,c.gold[4],pi*.25)
    b.box(0,.163,2.114,3.166,3.166,.169,c.plum[3],pi*.25)
    for d in (-1,1):
        for s in (-1,1):
            b.prism([(0,.163,2.216),(1.827*d,.163,2.216),(.376*d,.163+.419*s,2.216)],
                    (0,0,.067),c.gold[4])
            b.prism([(0,.163,2.216),(0,.163+1.827*s,2.216),(.376*d,.163+.419*s,2.216)],
                    (0,0,.067),c.gold[5])
    b.bore((0,.163,2.134),(0,.163,2.413),.435,c.gold[5],8)
    b.finish()

    for label,count,ink in [("paper",3,c.sky),("letters",5,c.plum),("dispatch",7,c.juniper),
                           ("sheet",1,c.sky),("note",1,c.red)]:
        b=Joinery(label,c)
        width,depth=(7.848,9.372) if label in ("sheet","paper") else (8.497,5.875)
        for j in range(count):
            b.box(0,0,.127+.269*j,width,depth,.269,c.paper[3+(j+count)%2],
                  .167*cos(j*3.763) if j<count-1 else 0)
        z=.27*count+.041
        if label in ("letters","dispatch"):
            for d in (-1,1):
                b.bend([(0,-.839,z),(d*(width*.5-.126),depth*.5-.22,z)],.076,c.ash[2],5)
            b.box(0,0,.137*count,.294,depth+.424,count*.281+.131,c.walnut[4])
            b.box(0,0,.137*count,width+.242,.333,count*.283+.216,c.oak[3])
            b.lathe((0,-.549,z+.129),[(0,.962,ink[2]),(.321,.872,ink[4]),
                   (.467,.676,ink[5]),(.414,.506,ink[1])],10)
        else:
            b.box(.225,depth*.36,z,4.981,.419,.101,ink[2])
            for i in range(4):
                y=(.206-i*.106)*depth
                b.box(.096*cos(i*2.14),y,z,4.516+1.262*cos(i*1.542),.191,.086,c.ash[2])
            b.bore((width*.237,-depth*.313,z),(width*.237,-depth*.313,z+.195),.843,c.red[3],11)
            b.box(width*.237,-depth*.313,z+.22,.843,.26,.115,c.gold[4],-.245)
            b.bore((-4.544,-2.669,z+.274),(-2.778,3.635,z+.29),.186,ink[3],7)
            b.bore((-4.541,-2.674,z+.281),(-4.822,-3.616,z+.254),.193,c.gold[4],7,.051)
        b.finish()


for label,wood,mode in [("books",c.walnut,"books"),("mixedBooks",c.oak,"mixed"),
                        ("hymnals",c.ash,"hymns"),("cardFile",c.walnut,"cards"),
                        ("folders",c.ash,"files")]:
    bookcase(label,wood,mode)
spread("book",c.teal,False)
spread("ledger",c.red,True)
papers()
reading_box("LowBooks",c.walnut,False)
reading_box("LowMixed",c.oak,True)
export(MODELS/"northstar_furnishings"/"library.glb")
parts=[]
for j,label in enumerate(("folders","hymnals","books","mixedBooks","cardFile")):
    parts.append((label,(j-2)*16.011,6,0))
stands=("Counter","walnutDrawers","sideboard")
for j,label in enumerate(("letters","dispatch","stack","paper","sheet","folio","book","ledger","note")):
    x=-32.009+(j%5)*16.004+(8 if j>4 else 0)
    y=-12-16*(j//5)
    parts.extend([(stands[j%3],x,y,0),(label,x,y,10.024,.136*sin(j*3.425))])
room_studio(scene,source,studio,c,"library",parts,camera=(17,-103,75),
            focus=(0,-6.61,9.21),lens=43,wall=44,back=15,depth=78,
            references={"cabinetry":stands},width=1490,height=865)
