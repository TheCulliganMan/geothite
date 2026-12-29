"""Shallow stage scenery behind the open casements.

Each window has 16 source pixels per column. The horizon sits inside a
7.5 pixel recess. Its relief casts a shadow on the next layer from either
side and leaves the room-facing side of the sill unoccupied.
"""
from math import cos, pi, sin, tau
import json
from pathlib import Path

from mathutils import Vector

from northstar_art import MODELS, ROOT, begin, export, paint
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


def ramp(name,swatches,light):
    return [paint(name+" "+str(i),rgb,emission=light)
            for i,rgb in enumerate(swatches.split())]


class WindowPaint(HousePaint):
    def __init__(self):
        super().__init__()
        self.day=ramp("Beyond the sash","4182b2 4a96c9 62b3d7 74c2e2 93d7ec b5e7ee d0eee8 eef6df",.79)
        self.far=ramp("Hills","252543 344667 42698a 5387a0 69a3ae 8cbdb8 b1d1bb d5e9c7",.32)
        self.water=ramp("Inland water","0e2b51 164571 1a6589 257fa1 2f9fb1 41b4b5 79d4cb b6e8d7",.379)
        self.peach=ramp("Apricot","633f78 865381 b7718f db8791 f6a18a ffc297 fbd999 f2edb9",.61)
        self.sun_disk=paint("Over the ridge","ffe7a1",.81,0,1.507)
        self.glint=paint("Ripple","c0f6e9",.5,0,.319)


class View(Joinery):
    def __init__(self,label,c):
        super().__init__(label,c)
        self.kind,which=label.split("View")
        n,variant=which.split("x")
        self.n=int(n)
        self.v=int(variant)
        self.width=16*self.n
        self.r=self.width*.5
        self.mid=-self.r+8+16*(self.n//2)
        self.dusk=self.v==2

    def scene(self,path,y,ink,t=.17):
        self.relief(path,y,t,ink)

    def band(self,pts,y,ink,low=9.61):
        self.scene([(pts[0][0],low)]+pts+[(pts[-1][0],low)],y,ink)

    def disk(self,x,z,r,ink,y=5.31):
        self.bore((x,y,z),(x,y-.243,z),r,ink,19)

    def horizon(self,sun=None,*,elevation=20.92,radius=2.35):
        r=self.r
        c=self.c
        pal=c.peach if self.dusk else c.day
        for i in range(8):
            self.box(0,6.724,10.184+i*2.412,r*2,.483,2.427,pal[7-i])
        x=-r+8+16*min(self.n-1,self.v) if sun is None else sun
        if self.kind=="lift":
            self.disk(x,19.371,1.93,c.sun_disk)
        else:
            self.disk(x,elevation+.421*self.v,radius,c.sun_disk)
        if self.n>1:
            target=r-8 if x<0 else -r+8
            for z,w,h in [(23.61,9.831,.891),(22.833,12.513,.397),(24.412,6.249,.871)]:
                self.front((target+w*.051,5.926,z),(w,.263,h),h*.45,c.ivory[6],n=2)
        self.cloud=x

    def hills(self,top=18.413,low=14.151):
        r=self.r
        c=self.c
        for j in range(2):
            pts=[]
            count=6*self.n
            for i in range(count+1):
                x=r*(2*i/count-1)
                q=sin(x*.265+self.v*1.456+j*3.414)
                d=cos(x*.089+self.v*.273+j)
                pts.append((x,top-1.62*j+1.04*q+.969*d))
            ink=c.peach[2-j] if self.dusk else c.far[4-j]
            self.band(pts,5.007-.546*j,ink,low)

    def waves(self,h=15.741,frozen=False):
        c=self.c
        for j,ink in enumerate([c.water[5],c.water[4],c.water[3]]):
            self.box(0,3.531-j*.264,(9.421+h)*.5-j*.759,
                     self.width,.291,h-9.421-j*1.519,c.day[6-j] if frozen else ink)
        for i in range(self.n*5):
            u=sin(23.141*i+self.v+.671)
            px=(self.r-2.283)*u
            pz=10.711+(.5+.5*cos(i*3.752))*(h-1.082-10.711)
            self.front((px,2.729-i*.006,pz),(2.667+sin(i*2.961),.082,.146+.121*(i%2)),.079,
                       c.glint if abs(px-self.cloud)<2.622 else c.water[5+i%3],n=1)

    def pine(self,x,y,z,h,ink):
        w=h*.169
        self.box(x,y,z+.303*h,w*.276,.429,h*.612,ink[1])
        for j in range(3):
            tip=z+h*(.584+j*.208)
            a=w*(1-.206*j)
            self.scene([(x-a,tip-.424*h),(x,tip),(x+a,tip-.424*h)],y-.171-.046*j,ink[2+j])
            self.scene([(x-a,tip-.424*h),(x,tip),(x+.061,tip-.424*h)],y-.381-.046*j,ink[3+j])


def openings(scene_name,subjects,draw,layout,filename):
    scene,source,studio=begin(scene_name)
    c=WindowPaint()
    homes=ROOT/"planning"/"minnesota"/"revisions"/"rooms-v01"/"homes.json"
    windows=set()
    for key in json.loads(homes.read_text(encoding="utf-8"))["tiles"]:
        if "View" not in key or key.split("View")[0] not in subjects:
            continue
        windows.add(key[:-1] if key[-1].isupper() else key)
    for label in sorted(windows):
        b=View(label,c)
        draw(b)
        b.finish()
    export(MODELS/"northstar_furnishings"/(filename+".glb"))
    parts=[]
    refs=set()
    widest=0
    for j,row in enumerate(layout):
        width=sum(int(label.split("View")[1][0])*16 for label,_ in row)
        widest=max(widest,width)
        left=-width/2
        z=31.427*(len(layout)-j-1)
        for label,style in row:
            n=int(label.split("View")[1][0])
            parts.append((label,left+n*8,0,z))
            for i in range(n):
                parts.append((style,left+8+16*i,0,z))
                refs.add(style)
            if n>1:
                parts.append((style+"West",left+8,0,z))
                parts.append((style+"East",left+n*16-8,0,z))
                refs.update([style+"West",style+"East"])
            left+=16*n
    focus=15.714*len(layout)
    dist=max(widest*1.405,151)
    room_studio(scene,source,studio,c,filename,parts,camera=(.085*dist,-dist,focus+.272*dist),
                focus=(0,0,focus),lens=45,back=10,depth=96,wall=focus*2+22,
                references={"casements":sorted(refs)},width=1560,height=867,samples=13)
