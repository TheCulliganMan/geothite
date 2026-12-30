"""Building trades for Duluth. All elevations use native source pixels."""

from math import cos, sin, tau

import bpy
from mathutils import Vector

from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District, clapboards, courses, faces, outline, shopdoor
from northstar_housewares import HousePaint, Joinery, X, Y, Z
from northstar_navigation import panes, rotate

class Lot(District):
    """An intact frontage with a fixed sill, paved lot and alternate snow load."""

    def __init__(self, name, title, width, depth, door=40, *, town="Duluth"):
        _, self.source, _ = begin(title + " | " + town)
        super().__init__(HousePaint())
        self.name = name
        self.w, self.d, self.door = width, depth, door
        self.b = Joinery("Street", self.c)
        self.cap = Joinery("StreetSnow", self.c)
        self.garden = Joinery("Garden", self.c)
        self.gold = self.c.gold
        self.paint = self.red
        self.enamel = self.milk
        self.cream = self.c.cream
        self.plum = ramp("Chester stone", "301d33 402337 663645 8c4852 a8625c b97261 cb936b edc585", .861)
        self.jet = ramp("Lake slate", "0e152a 162234 1d344a 25425e 395b70 577787 7ba2ab a6bdbe", .602, .166)
        self.glaze = ramp("Sea glass", "091e36 0b3454 135772 16848b 2fa294 50b591 8bd29d b4efb8", .349, .248)

    def finish(self):
        """Export exactly the in-game parts, including seasonal alternatives."""
        for group in (self.b, self.cap, self.garden):
            if group.polys:
                group.finish()
        export(MODELS / "northstar_furnishings" / (self.name + ".glb"))
        for part in self.source.objects:
            part.hide_viewport = part.name.endswith("Snow")
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / (self.name + ".blend")), compress=True)

    def shell(self, rect, wall, masonry=None, *, siding=None, trim=None, step=7.6, row=2.84):
        b, cap = self.b, self.cap
        frame = trim or self.milk
        courses(b, self, rect, .241, 5.14, self.ledge, 10.54, 2.421)
        outline(b, cap, rect, .006, .771, self.ledge[2], over=.49, r=.21)
        outline(b, cap, rect, 4.741, 1.037, self.lime[5], over=.74, r=.19)
        if siding is not None:
            clapboards(b, self, rect, 5.421, wall-5.417, siding, frame, width=row)
        else:
            courses(b, self, rect, 5.674, wall, masonry, step, row)
        outline(b, cap, rect, wall-.937, .882, frame[2], over=.436, r=.18)
        outline(b, cap, rect, wall-.224, 1.017, frame[5], over=1.084, r=.179)

    def door_at(self, y, door=None, paint=None, trim=None, *, double=False, glass=None):
        first = len(self.b.points)
        shopdoor(self.b, self, self.door if door is None else door,
                 y, paint or self.red, trim or self.lime, double=double, glass=glass)
        # The concrete bottom tread bears directly on the street plane.
        for point in self.b.points[first:]:
            point.z = max(0.,point.z)

    def returns(self, rect, levels, trim=None, *, spacing=15., w=8.75, h=11.21, arch=False):
        """Windows on the two end walls and the back street."""
        b = self.b
        for side, (a,p,span) in enumerate(faces(rect)[1:]):
            rotate(b,a,p)
            n = max(1, int((span-2.)/spacing))
            for j in range(n):
                x = span*(j+.5)/n
                for k,z in enumerate(levels):
                    panes(b,x,-.21,z,min(w,span/n-3.),h,trim or self.lime,
                          (j+k*3+side*5)%7 in (1,3),arch)
            rotate(b)

    def port(self, p, r, trim=None, *, lit=False, bars=True, rivets=6):
        b = self.b
        frame = trim or self.gold
        p = Vector(p)
        b.lathe(p,[(-.38,r*1.17,frame[0]),(.148,r*1.17,frame[2]),
                   (.566,r*1.06,frame[3]),(.691,r*.986,frame[4]),
                   (.71,r*.831,frame[2]),(.752,r*.782,self.jet[1]),
                   (.807,r*.742,self.warm if lit else self.pane[3])],
                n=24,axis=-Y)
        b.hoop(p-Y*.641,r*1.024,.054*r,frame[5],axis=Y,n=20,sides=5)
        if bars:
            for axis in (X,Z):
                b.bore(p-axis*.875*r-Y*.813,p+axis*.875*r-Y*.813,.076*r,frame[3],6)
        for j in range(rivets):
            a = j*tau/rivets+.411
            q = p+(X*cos(a)+Z*sin(a))*.908*r-Y*.658
            b.bore(q,q-Y*.179,r*.051,frame[6],6)

    def cornice(self, rect, z, trim=None, step=6.25):
        b = self.b
        trim = trim or self.lime
        for a,p,span in faces(rect):
            rotate(b,a,p)
            n = max(2,round(span/step))
            for j in range(n):
                x = span*(j+.5)/n
                b.box(x,-.534,z-1.557,1.616,1.528,2.528,trim[4])
                b.box(x,-.734,z-.721,2.187,1.894,1.211,trim[6])
            rotate(b)

    def rail(self, a, q, h=5.413, trim=None, pitch=5.73):
        """Welded tube railing on an exposed balcony edge."""
        b = self.b
        trim = trim or self.jet
        a, q = Vector(a), Vector(q)
        n = max(2, round((q-a).length/pitch))
        for i in range(n+1):
            p = a.lerp(q,i/n)
            b.bore(p,p+Z*h,.201,trim[3],6)
            if i in (0,n):
                b.bore(p,p+Z*.822,.489,trim[4],7)
                b.bore(p+Z*h,p+Z*(h+.53),.367,self.gold[4],7)
        for z,r,i in [(h*.43,.154,2),(h,.281,4)]:
            b.bore(a+Z*z,q+Z*z,r,trim[i],7)

    def stack(self, x, y, base, top, color=None, r=2.631):
        """The centre of the outlet is at top, for the shared chimney plume."""
        b, cap = self.b, self.cap
        color = color or self.brick
        rect = (x-r,y-r,x+r,y+r)
        courses(b,self,rect,base,top-1.521,color,4.311,2.463)
        for z in (top-4.142,top-2.58):
            outline(b,cap,rect,z,1.,color[2],over=.38)
        outline(b,cap,rect,top-1.593,1.435,self.lime[4],over=.82)
        b.box(x,y,top-.173,r*1.38,r*1.38,.342,self.tin[0])
        for sign in (-1,1):
            cap.eased((x,y+sign*r*.918,top+.096),(r*2.273,1.281,.91),.427,self.snow[6])

    def shed(self,rect,z,drop,roof,trim=None,count=8):
        """A shallow overdoor roof with a snow lip following the same pitch."""
        b, cap = self.b, self.cap
        l,f,r,a = rect
        trim = trim or self.milk
        for group,lift,ink in ((b,0.,roof[3]),(cap,.791,self.snow[6])):
            group.prism([(l,f,z-drop+lift),(r,f,z-drop+lift),(r,a,z+lift),(l,a,z+lift)],Z*.791,ink)
        for j in range(count+1):
            x = l+.186+(r-l-.372)*j/count
            b.bore((x,f,z-drop+.806),(x,a,z+.806),.19,roof[5],6)
        b.eased(((l+r)*.5,f,z-drop+.236),(r-l+.218,.713,1.228),.192,trim[4],n=1)
        for x in (l+1.561,r-1.561):
            b.bore((x,f+.188,z-drop),(x,a,z-drop-3.693),.353,trim[3],6)

    def hip(self, rect, z, rise, roof, *, ridge=(.426,.083), trim=None, seams=6.531):
        """Four pitched hips with turned flashing around the roof lantern."""
        b, cap = self.b, self.cap
        trim = trim or self.milk
        x,y,u,v = rect
        c = Vector(((x+u)*.5, (y+v)*.5, z))
        low = [Vector((a,k,z)) for a,k in ((x,y),(u,y),(u,v),(x,v))]
        high = [c+Vector(((p.x-c.x)*ridge[0], (p.y-c.y)*ridge[1], rise)) for p in low]
        b.prism([(p-Z*1.426) for p in low],Z*1.451,trim[2])
        for i,p in enumerate(low):
            j = (i+1)%4
            t, q, r = low[j], high[j], high[i]
            b.panel([p,t,q,r], roof[3 if i%2==0 else 4])
            cap.prism([k+Z*.271 for k in (p,t,q,r)],Z*1.43,self.snow[5+i%2])
            b.bore(p,t,.681,trim[5],8)
            b.bore(p,r,.683,roof[5],8)
            cap.bore(p+Z*1.651,r+Z*1.675,.695,self.snow[6],7)
            count = max(2,round((t-p).length/seams))
            for n in range(1,count):
                b.bore(p.lerp(t,n/count),r.lerp(q,n/count),.247,roof[5],6)
        b.prism(high,Z*.487,roof[2])
        cap.prism([h+Z*.451 for h in high],Z*1.372,self.snow[6])
        for j in range(4):
            b.bore(high[j],high[(j+1)%4],.782,roof[4],8)
