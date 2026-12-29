"""Midway cabinets. Reel enamel comes from the same hand-drawn Minnesota portraits."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_arcade import body, edge
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Last four seats at the midway")
c=HousePaint()



def enamel():
    from ast import literal_eval
    import re
    from northstar_art import paint
    root=Path(__file__).resolve().parents[1]/"crates/crystal-bevy/src/bevy_shell/casino"
    # Read the two small, original drawings directly from their owners.
    def inks(s):
        fixed={key:literal_eval(value) for key,value in
               re.findall(r"b'(.)' => (\[[0-9, ]+\])",s)}
        for key,value in re.findall(r"b'(.)' => \[([0-9]+); 3\]",s):
            fixed[key]=[int(value)]*3
        return fixed
    palette={}
    def make(rows,colours):
        parts=[]
        for j,row in enumerate(rows):
            for run in re.finditer(r"([^.])\1*",row):
                col=tuple(colours[run.group(1)])
                if col not in palette:
                    value="%02x%02x%02x"%col
                    palette[col]=paint("Midway "+value,value,.37,0,.19)
                parts.append((run.start()/len(row),run.end()/len(row),j/len(rows),
                              (j+1)/len(rows),palette[col]))
        return parts
    art={}
    data=(root/"portraits.rs").read_text(encoding="utf-8")
    for name in ("CRISPIP","RICELING","BERRYBOO"):
        section=data.split('name: "'+name+'"',1)[1].split("},",1)[0]
        tones=literal_eval(section.split("enamel:",1)[1].split(",\n",1)[0].strip())
        image=re.findall(r'b"([^"]+)"',section)
        art[name]=make(image,{**inks(data),**{str(i+1):t for i,t in enumerate(tones)}})
    signs=(root/"floor/midway/signs.rs").read_text(encoding="utf-8").split("const LOOBIT:",1)[1]
    art["LOOBIT"]=make(re.findall(r'"([^"]+)"',signs.split("];",1)[0]),inks(signs.split("fn flippers",1)[0]))
    return art


def reels(label,portraits,pigments):
    b=Joinery(label,c)
    lock=label=="LoobitLock"
    edge(b,c.iris,c.cream if lock else c.cool)
    ink=c.plum if lock else c.teal
    b.eased((0,1.374,.601),(14.875,11.304,1.202),.744,ink[2])
    b.eased((0,1.374,1.196),(14.496,10.776,.581),.682,ink[4])
    for s in (-1,1):
        b.eased((s*6.887,1.213,2.181),(1.147,9.539,3.677),.454,c.iris[2])
        b.eased((s*6.896,1.214,4.197),(1.321,9.833,.478),.217,c.gold[4])
        for j in range(3):
            b.bore((s*6.896,-2.64+2.21*j,4.382),(s*6.896,-2.64+2.21*j,4.633),.417,
                   c.cool if j==1 else c.lit,8)
    for j,name in enumerate(portraits):
        x=(j-1)*4.129
        b.bore((x-1.934,1.376,.582),(x+1.934,1.376,.582),4.344,c.ivory[6],24)
        for s in (-1,1):
            b.bore((x+s*1.892,1.376,.582),(x+s*2.042,1.376,.582),4.427,c.gold[4],24)
        def point(u,v):
            angle=(.5-v)*.837-.281
            return (x+3.694*(u-.5),1.376+4.406*sin(angle),.582+4.406*cos(angle))
        for w,e,n,s,colour in pigments[name]:
            b.face(b.verts([point(w,s),point(e,s),point(e,n),point(w,n)]),colour)
    b.eased((0,5.117,3.432),(13.226,3.293,5.027),.593,c.iris[2])
    b.front((0,4.909,5.841),(13.418,2.924,3.382),.723,ink[3])
    b.front((0,3.447,5.838),(12.484,.674,2.471),.471,c.gold[4])
    b.front((0,3.101,5.838),(11.976,.392,2.069),.286,ink[1])
    for j in range(3):
        x=3.884*(j-1)
        if lock:
            b.arch(x,2.843,6.091,.567,.19,.123,c.gold[5],0,pi,8)
            b.front((x,2.657,5.613),(1.669,.441,1.132),.194,c.sun[5])
            b.bore((x,2.584,5.618),(x,2.295,5.618),.236,c.walnut[2],8)
        else:
            b.bend([(x-.751,2.695,5.225),(x+.431,2.695,5.826),(x-.751,2.695,6.443)],.28,c.cool)
    b.finish()



def table(label):
    b=Joinery(label,c)
    ball=label=="Pinball"
    ink=c.teal if ball else c.iris
    edge(b,ink,c.cool if ball else c.lit)
    b.eased((0,1.357,.521),(14.783,11.533,1.051),1.278,ink[2],n=3)
    b.eased((0,1.357,1.134),(13.522,10.422,.329),1.059,ink[3])
    for s in (-1,1):
        b.eased((6.771*s,1.188,1.313),(1.012,10.673,1.016),.262,c.gold[4],n=2)
        b.eased((6.824*s,1.188,1.939),(.483,9.627,.396),.235,ink[6],n=2)
        if ball:
            b.bend([(s*5.049,5.651,1.742),(s*5.651,4.079,1.742),(s*5.662,.696,1.742),
                    (s*3.74,-1.493,1.742)],.269,c.ivory[5],6)
            b.bore((s*3.428,-1.902,1.871),(s*.899,-2.896,1.841),.614,c.cream,9,.362)
            b.bore((s*3.428,-1.902,1.328),(s*3.428,-1.902,2.436),.566,c.red[4],10)
            b.bore((s*3.428,-1.902,2.351),(s*3.428,-1.902,2.572),.231,c.gold[4],8)
    if ball:
        for i,(x,y) in enumerate([(-3.408,3.328),(.581,1.013),(2.899,4.242)]):
            b.lathe((x,y,1.297),[(0,1.379,c.iron[2]),(.327,1.276,c.iron[4]),(.724,1.334,c.gold[4]),
                                  (1.273,1.148,c.red[4] if i%2 else c.sun[4]),(1.419,.75,c.cream)],12)
        b.lathe((-1.366,-.679,1.302),[(0,.162,c.iron[2]),(.294,.651,c.iron[4]),(.861,.836,c.iron[5]),
                                       (1.351,.682,c.iron[6]),(1.681,.311,c.iron[7])],14)
        b.front((0,5.881,3.749),(13.596,2.406,6.496),.812,c.teal[2])
        b.front((0,4.776,4.368),(12.669,.517,4.187),.461,c.gold[3])
        b.front((0,4.521,4.368),(11.928,.327,3.571),.351,c.sky[1])
        b.bend([(-4.885,4.218,3.166),(-3.297,4.218,3.847),(-1.78,4.218,3.624),(.249,4.218,4.913),
                (1.218,4.218,4.114),(2.756,4.218,4.343),(4.553,4.218,3.003)],.226,c.cool,6)
        b.bore((-1.099,4.307,5.301),(-1.099,3.939,5.301),.636,c.lit,12)
    else:
        # Two crossed tracks and a front pocket under the three bell heads.
        for j in range(5):
            for i in range(6-j%2):
                x=(i-2.5+.5*(j%2))*1.958
                y=-1.712+j*1.551
                b.bore((x,y,1.282),(x,y,2.028),.199,c.gold[3],7)
                b.bore((x,y,1.874),(x,y,2.189),.308,c.iron[6],8)
        for s in (-1,1):
            b.bend([(s*5.748,4.679,1.72),(s*5.764,-.894,1.79),(s*4.697,-2.922,1.823),
                    (s*1.052,-3.521,1.817)],.254,c.plum[5],7)
        b.eased((0,-3.174,1.383),(3.462,1.341,.854),.284,c.iron[1])
        b.front((0,5.914,3.747),(13.848,2.381,6.826),1.018,c.iris[2])
        b.front((0,4.868,4.578),(12.827,.958,4.863),.611,c.iris[4])
        for j in range(3):
            x=(j-1)*4.091
            b.lathe((x,3.616,2.943),[(0,1.466,c.gold[2]),(.247,1.613,c.gold[4]),(.697,1.176,c.gold[4]),
                                     (1.92,1.024,c.sun[5]),(2.238,.761,c.gold[5]),(2.416,.468,c.gold[4])],12)
            b.bore((x,3.616,5.093),(x,3.616,6.143),.316,c.lit,8)
            b.bore((x,3.556,2.977),(x,3.556,2.621),.417,c.cream,10)
        for x,y in ((-2.916,-.381),(2.928,1.527),(1.083,-1.918)):
            bead(b,Vector((x,y,1.29)),Z*1.236,.645,[c.iron[5],c.ivory[6]],9)
    b.finish()


pigments=enamel()
body(c,"Midway",c.iris,c.plum,c.cool)
reels("LoobitLock",("LOOBIT",)*3,pigments)
reels("PartyRush",("RICELING","CRISPIP","BERRYBOO"),pigments)
table("Pinball")
table("Pachinko")
export(MODELS/"northstar_furnishings"/"midway.glb")
items=[]
for i,label in enumerate(["LoobitLock","PartyRush","Pinball","Pachinko"]):
    x=(i%2-.5)*16
    y=9-19*(i//2)
    items.extend([("Midway",x,y,0),(label,x,y,8.519)])
room_studio(scene,source,studio,c,"midway",items,camera=(9,-53,80),focus=(0,-1.42,7.326),
            lens=62,wall=44,depth=57,back=18,width=1224,height=1000,samples=17)
