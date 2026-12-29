"""Small-scale joinery and ceramics for the Minnesota interiors.

Dimensions are source pixels. The local origin sits at the foot of a piece
or on the supporting worktop. Its carved front looks toward -Y in Blender.
"""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector
import bpy

from northstar_art import Botanical, Work, aim, bead, light, paint, preview, ramp, ray, reference_meshes, stalk
from northstar_karst import X, Y, Z


class HousePaint:
    def __init__(self):
        self.walnut = ramp("Black walnut","23131a 3c1d1d 542821 753a27 965333 b47045 d39059 e9b675")
        self.oak = ramp("Quartersawn oak","492719 69351c 985524 bb7835 d99954 f5b868 fbd58e fce5a4")
        self.ash = ramp("Oiled ash","2b1920 49262a 734033 99604b b88360 dba274 edc599 fde5b6")
        self.wool = ramp("Wool","48333a 715645 997861 c6a479 e6cca2 f6e6c1 fff1d2 fff8ec",.93)
        self.paper = ramp("Notebook","886143 b19165 cab082 ebd2a2 f9e7bf fff4d6 fff9e4",.85)
        self.sun = ramp("Butternut","99452b c46624 d67d1e f4981a f9b62f ffce61 ffe692 fff7bf",.58)
        self.red = ramp("Sumac","491328 731928 9f2331 c43834 de4a3a ee7151 f1986e ffc795",.66)
        self.juniper = ramp("Juniper","09202a 0f3542 164850 176462 1e7e75 42a38a 7abf9e add9bb",.42)
        self.sky = ramp("Lake light","16223c 1b324b 2e4661 375f82 4683a1 73b7c6 9ed9dc d1f3e0",.57)
        self.iris = ramp("Wood violet","211c3b 31274b 443355 68517d 966898 bd87af e2b8cc f9ddeb")
        self.leaf = ramp("Plants","153729 255337 347045 58944a 8db54b b8cf58 d9e883")
        self.iron = ramp("Black enamel","121220 181d2d 252f42 3a4856 58616a 838c8f b9b6a6 eae4ce",.29,.35)
        self.teal = ramp("Lake enamel","0b2231 153951 175377 166e88 1f96aa 50b9bd 77d1c6 bbe7d5",.27,.24)
        self.gold = ramp("Brushed brass","713520 9c521e be732b dd9538 edb559 fdd885 ffeeab fff4ca",.27,.63)
        self.ivory = ramp("Ironstone","767475 918d80 bab1a1 dbcdb2 eadfca f8efd9 fff5df fffbf2",.25,.11)
        self.plum = ramp("Plum glaze","421229 661a32 90314b c1424c e86668 f28673 ffa796",.28,.19)
        self.lit = paint("Reading lamp","ffb54a",.28,0,1.75)
        self.cream = paint("Inner glass","ffe2aa",.28,0,1.01)
        self.cool = paint("Pilot light","93fff1",.22,0,.89)
        self.berry = paint("Tally light","ff4321",.26,0,1.25)


def outline(width, depth, radius, n):
    radius = min(radius, width*.49, depth*.49)
    for corner in range(4):
        a = (corner+.5)*pi/2
        x = (width*.5-radius)*(1 if cos(a)>0 else -1)
        y = (depth*.5-radius)*(1 if sin(a)>0 else -1)
        for i in range(n+1):
            phi = (corner+i/n)*pi/2
            yield Vector((x+radius*cos(phi),y+radius*sin(phi),0))


class Joinery(Botanical):
    def __init__(self,name,c):
        super().__init__(name)
        self.c = c

    def eased(self, p, size, r, ink, edge=None, n=3, turn=None):
        w,d,h = size
        e = min(r*.46, h*.39, w*.23, d*.23) if edge is None else edge
        turn = Matrix.Identity(3) if turn is None else turn
        last = None
        for z,cut in ((-h/2,e),(-h/2+e,0),(h/2-e,0),(h/2,e)):
            top = self.verts(Vector(p) + turn @ (v + Z*z)
                             for v in outline(w-2*cut,d-2*cut,max(.001,r-cut),n))
            if not last:
                self.face(top[::-1],ink)
            else:
                self.connect(last,top,ink)
            last = top
        self.face(last,ink)

    def front(self,p,size,r,ink,n=3):
        w,d,h=size
        self.eased(p,(w,h,d),r,ink,n=n,turn=Matrix.Rotation(pi/2,3,"X"))

    def lathe(self,p,profile,n=16,axis=Z,smooth=True):
        # Each triple gives (height, radius, material up to this ring).
        q = Z.rotation_difference(Vector(axis).normalized())
        last = None
        for z,r,ink in profile:
            ring = self.verts(Vector(p)+q@(ray(i*tau/n)*r+Z*z) for i in range(n))
            if not last:
                self.face(ring[::-1],ink)
            else:
                offset=len(self.polys)
                self.connect(last,ring,ink)
                if smooth:
                    self.polished.extend(range(offset,len(self.polys)))
            last=ring
        self.face(last,ink)

    def bend(self, pts, radius, ink, sides=7):
        stalk(self,list(map(Vector,pts)),[radius]*len(pts),ink,sides)

    def hoop(self, p, r, width, ink, axis=Z, n=18, sides=7):
        # A closed, round wire without the flat caps of a bent stalk.
        turn=Z.rotation_difference(Vector(axis).normalized())
        loops=[]
        for j in range(n):
            radial=ray(tau*j/n)
            loop=self.verts(Vector(p)+turn@(radial*(r+width*cos(tau*i/sides))
                            +Z*(width*sin(tau*i/sides))) for i in range(sides))
            loops.append(loop)
        start=len(self.polys)
        for a,b in zip(loops[-1:]+loops[:-1],loops):
            self.connect(b,a,ink)
        self.polished.extend(range(start,len(self.polys)))

    def relief(self, path, y, depth, ink):
        # Outline in x,z. Extrude from the back toward the viewer.
        area=sum(x*q-z*u for (x,z),(u,q) in zip(path,path[1:]+path[:1]))
        if area<0:
            path=path[::-1]
        self.prism([(x,y,z) for x,z in path],(0,-depth,0),ink)

    def knob(self, p, r, ink=None):
        g = self.c.gold if ink is None else ink
        self.lathe(p,[(0,r,g[1]),(.27*r,r,g[3]),(.38*r,r*.46,g[4]),
                      (.8*r,r*.46,g[2]),(.97*r,r*.81,g[4]),(1.43*r,r*.79,g[4]),
                      (1.66*r,.58*r,g[6])],10,-Y)

    def drawer(self,x,y,z,w,h,wood,pulls=1):
        self.box(x,y+.23,z,w,.53,h,wood[2])
        self.eased((x,y-.097,z),(w-.22,.34,h-.24),.074,wood[4],n=1)
        self.box(x,y-.31,z,w-.83,.17,h-.76,wood[3])
        self.box(x,y-.409,z+h*.5-.49,w-.95,.058,.105,wood[5])
        for j in range(pulls):
            self.knob((x+(j-(pulls-1)*.5)*w*.43,y-.397,z),min(.555,h*.149))

    def book(self, p, size, ink, angle=0):
        x,y,z=p
        w,d,h=size
        # The bottom centre remains on the shelf as the cover leans.
        m=Matrix.Rotation(angle,3,"Y")
        def part(a,b,c,w,d,h,color):
            t=Vector((x,y,z+abs(sin(angle))*size[0]*.5))+m@Vector((a,b,c))
            lo=self.verts(t+m@Vector((u*w*.5,v*d*.5,-h*.5))
                          for u,v in ((-1,-1),(1,-1),(1,1),(-1,1)))
            hi=self.verts(t+m@Vector((u*w*.5,v*d*.5,h*.5))
                          for u,v in ((-1,-1),(1,-1),(1,1),(-1,1)))
            self.face(lo[::-1],color)
            self.face(hi,color)
            self.connect(lo,hi,color)
        part(0,0,h*.5,w,d,h,ink[2])
        part(0,.13,h*.5+.046,w*.8,d-.13,h,self.c.paper[3])
        part(0,-d*.5,h*.5,w,.248,h,ink[4])
        for offset in (.162,.833):
            part(0,-d*.5-.136,h*offset,w*.935,.047,h*.049,self.c.gold[4])
        part(0,-d*.5-.134,h*.6,w*.51,.048,h*.163,ink[6])

    def folio(self,p,w,d,h,ink,a=0):
        x,y,z=p
        self.box(x,y,z+h*.5,w,d,h*.744,self.c.paper[3],a)
        for level in (.079,.921):
            self.box(x,y,z+h*level,w+.221,d+.17,h*.158,ink[3],a)
        t=Vector(p)-ray(a+pi/2)*(d*.5)
        self.box(t.x,t.y,z+h*.5,w,.294,h*.94,ink[4],a)
        for i in (-1,1):
            q=t+ray(a)*i*w*.365-ray(a+pi/2)*.16
            self.box(q.x,q.y,z+h*.5,w*.038,.09,h*.88,self.c.gold[4],a)

    def cushion(self,center,w,d,h,ink,cord,rotation=None):
        # A stitched welt around four softer rings. Make a real underside
        # for a cushion propped up on the back of a sofa or a headboard.
        rotation=Matrix.Identity(3) if rotation is None else rotation
        def point(r,a,t):
            u,v=cos(a),sin(a)
            x=.5*w*r*abs(u)**.47*(1 if u>=0 else -1)
            y=.5*d*r*abs(v)**.47*(1 if v>=0 else -1)
            z=.5*h*(t+.082*sin(7*a)*r**3)
            return Vector(center)+rotation@Vector((x,y,z))
        last=None
        for r,t in ((.53,-.915),(.817,-.692),(.94,-.287),(1.,-.075),
                    (1.,.075),(.94,.287),(.817,.692),(.536,.918),(.201,1.)):
            ring=self.verts(point(r,j*tau/28,t) for j in range(28))
            if last:
                first=len(self.polys)
                self.connect(last,ring,cord if r==1. else ink)
                self.polished.extend(range(first,len(self.polys)))
            else:
                self.face(ring[::-1],ink)
            last=ring
        self.face(last,ink)

    def sprig(self,p,r,ink):
        self.lathe(p,[(0,r*.61,ink[2]),(.19*r,.7*r,ink[3]),(1.14*r,.89*r,ink[4]),
                      (1.28*r,r,ink[5]),(1.45*r,r,ink[4]),(1.47*r,r*.84,ink[6]),
                      (1.349*r,.8*r,self.c.walnut[0])],12)
        for i in range(13):
            u=ray(i*2.4)
            t=Vector(p)+Z*1.332*r+u*(.23*r)
            d=Z*(.745+i*.097)+u*(1.237-i*.09)
            k=i%3
            bead(self,t,r*d,.325*r,[self.c.leaf[k+1],self.c.leaf[k+3]],6)


def cup(b, x, y, z, ink, scale=1., s=1, filled=True, angle=0):
    c=b.c
    r=scale
    b.lathe((x,y,z),[(0,1.292*r,ink[2]),(.16*r,1.349*r,ink[3]),
            (.341*r,1.591*r,ink[3]),(2.593*r,1.794*r,ink[4]),
            (2.732*r,1.83*r,c.ivory[5]),(2.76*r,1.582*r,c.ivory[6]),
            (2.441*r,1.545*r,c.ivory[3]),
            (2.332*r,1.536*r,c.walnut[2]) if filled else (.367*r,1.41*r,c.ivory[2])],14)
    b.bend([Vector((x,y,z+r*(1.521+.722*sin(t*pi/8))))+ray(angle)*(s*r*(1.563+.972*cos(t*pi/8)))
            for t in range(-4,5)],.214*r,ink[5],6)


def jars(b,x,y,z,h,r,ink):
    c=b.c
    b.lathe((x,y,z),[(0,.826*r,ink[2]),(.053*h,.961*r,ink[3]),
            (.771*h,.966*r,ink[4]),(.884*h,.826*r,ink[5]),
            (.935*h,.824*r,c.walnut[2]),(h,.878*r,c.oak[4]),(1.021*h,.739*r,c.oak[5])],12)
    b.front((x,y-r*.936,z+h*.452),(r*1.259,.135,h*.301),.194,c.ivory[4],2)
    b.box(x,y-r*.938-.073,z+h*.453,r*.726,.068,.15,c.walnut[2])


def panel(b,wood,ink):
    c=b.c
    b.box(0,4.562,15.192,15.994,6.423,30.382,c.wool[4])
    b.box(0,1.416,6.264,15.962,1.569,12.474,wood[3])
    b.box(0,.357,6.131,12.373,.651,9.298,wood[2])
    b.front((0,-.083,6.131),(11.68,.326,8.724),.443,ink[3])
    b.front((0,-.299,6.131),(10.641,.241,7.281),.529,ink[4])
    for x in (-7.041,7.041):
        b.eased((x,.776,15.476),(1.896,2.893,30.59),.219,wood[3],n=1)
        b.box(x,-.71,15.132,.638,.199,29.288,wood[4])
        for z in (2.219,10.304,27.906):
            b.bore((x,-.799,z),(x,-1.036,z),.262,c.gold[4],8)
    for z,d,h,mat in [(.789,5.236,1.544,wood[2]),(1.716,5.471,.442,wood[5]),
                       (11.681,4.262,.767,wood[3]),(12.331,5.151,.644,wood[4]),
                       (12.93,4.331,.596,ink[3]),(28.829,4.976,.902,wood[3]),
                       (29.524,6.229,.478,c.gold[4]),(30.448,6.81,1.577,wood[4])]:
        b.box(0,3.516-d*.5,z,15.996,d,h,mat)
    b.box(0,4.043,30.696,15.962,7.419,1.176,wood[4])


def room_studio(scene,source,studio,c,name,pieces,*,camera,focus,lens=48,
                depth=36,wall=41,back=10,width=1440,height=812,samples=14,references=None):
    source.hide_render = True
    source.hide_viewport = True
    refs={}
    for library,names in (references or {}).items():
        refs.update(reference_meshes(library,names))
    for label, x,y,z,*angle in pieces:
        if label in refs:
            obj=bpy.data.objects.new(label+" in position",refs[label])
        else:
            obj=source.objects[label].copy()
        studio.objects.link(obj)
        obj.location=(x,y,z)
        if angle:
            obj.rotation_euler.z=angle[0]
        if len(angle)>1:
            obj.scale=angle[1] if isinstance(angle[1],tuple) else (angle[1],)*3
    b=Work("Wood floor and plaster")
    for j in range(int(depth/4)+1):
        b.box(0,back-4*j-2,-.27,310,3.995,.51,c.oak[3+j%2])
    b.box(0,back+1,wall/2,310,1.989,wall,c.wool[4])
    for z in (1.48,10.73,wall-1):
        b.box(0,back-.498,z,310,1.453,1.22,c.walnut[4])
        b.box(0,back-1.18,z+.516,310,.49,.35,c.oak[5])
    for j in range(-21,22):
        b.box(j*8,back-.165,5.72,7.877,.543,9.2,c.ash[4+j%2])
    obj=b.finish(.076)
    source.objects.unlink(obj)
    studio.objects.link(obj)
    cam=bpy.data.objects.new("Room",bpy.data.cameras.new("Room"))
    studio.objects.link(cam)
    cam.location=camera
    aim(cam,focus)
    cam.data.lens=lens
    scene.camera=cam
    scene.world=bpy.data.worlds.new("Home")
    scene.world.color=(.213,.24,.298)
    size=(Vector(camera)-Vector(focus)).length*.51
    f=Vector(focus)
    light("Window",f+Vector((-.74,-.52,.82))*size,f,(1,.821,.61),size*size*5.88,size*.67)
    light("Sky",f+Vector((.76,-.36,.64))*size,f,(.558,.777,1.),size*size*3.27,size*.78)
    light("Floor reflection",f+Vector((-.1,-.95,-.134))*size,f,(1,.689,.48),size*size*1.21,size*.84)
    preview(name,width,height,samples)


def willow(b,xr,yr,h):
    # Woven willow splits rising in alternate laps. The trough is open on top.
    c=b.c
    o=c.oak
    b.eased((0,0,.267),(xr*1.728,yr*1.724,.534),yr*.718,c.oak[3])
    for i in range(16):
        a=i*tau/16
        b.bore((xr*.844*cos(a),yr*.844*sin(a),.243),(xr*cos(a),yr*sin(a),h),.227,o[3],6)
    for i in range(5):
        t=i/4
        pts=[]
        for j in range(33):
            a=j*tau/32
            s=.846+.155*t
            weave=.21*cos(8*a+i*pi)
            pts.append(((xr*s+weave)*cos(a),(yr*s+weave)*sin(a),.353+t*(h-.456)))
        b.bend(pts,.403 if i==4 else .353,o[5 if i==4 else 3+i%2],6)


# Hand bent channels. Every turn and open join is in local sign space.
LETTER={
    "A":[[(-2,-3),(-2,1),(-1,3),(1,3),(2,1),(2,-3)],[(-2,-.48),(2,-.48)]],
    "C":[[(2,2.25),(1,3),(-1,3),(-2,2),(-2,-2),(-1,-3),(1,-3),(2,-2)]],
    "D":[[(-2,-3),(-2,3),(.47,3),(2,1.687),(2,-1.687),(.47,-3),(-2,-3)]],
    "E":[[(2,3),(-2,3),(-2,-3),(2,-3)],[(-2,0),(1.25,0)]],
    "F":[[(2,3),(-2,3),(-2,-3)],[(-2,0),(1.25,0)]],
    "G":[[(2,2.124),(1,3),(-1,3),(-2,2),(-2,-2),(-1,-3),(1,-3),(2,-2),(2,0),(.13,0)]],
    "I":[[(-2,3),(2,3)],[(0,3),(0,-3)],[(-2,-3),(2,-3)]],
    "M":[[(-2,-3),(-2,3),(0,.393),(2,3),(2,-3)]],
    "N":[[(-2,-3),(-2,3),(2,-3),(2,3)]],
    "O":[[(-1,3),(1,3),(2,2),(2,-2),(1,-3),(-1,-3),(-2,-2),(-2,2),(-1,3)]],
    "R":[[(-2,-3),(-2,3),(1,3),(2,2),(2,.991),(1,0),(-2,0)],[(0,0),(2,-3)]],
    "S":[[(2,2.53),(1,3),(-1,3),(-2,2),(-2,1),(-1,0),(1,0),(2,-1),
          (2,-2),(1,-3),(-1,-3),(-2,-2.31)]],
    "U":[[(-2,3),(-2,-2),(-1,-3),(1,-3),(2,-2),(2,3)]],
    "K":[[(-2,-3),(-2,3)],[(2,3),(-2,-.391)],[(-.252,1.094),(2,-3)]],
    "L":[[(-2,3),(-2,-3),(2,-3)]],
    "P":[[(-2,-3),(-2,3),(1,3),(2,2),(2,.86),(1,0),(-2,0)]],
    "T":[[(-2,3),(2,3)],[(0,3),(0,-3)]],
    "W":[[(-2,3),(-1.479,-3),(0,-.614),(1.479,-3),(2,3)]],
    " ":[],
}


def channels(b,label,w,z,height,layers):
    from mathutils.geometry import delaunay_2d_cdt

    for j,char in enumerate(label):
        if char==" ":
            continue
        x=(j-(len(label)-1)*.5)*w
        for y,r,col in layers:
            # Unite strokes before extrusion. All the front triangles
            # share a plane, with side faces only on the outer boundary
            # and around the enclosed counters of letters such as R.
            points=[]
            regions=[]
            def fill(p):
                start=len(points)
                points.extend(p)
                regions.append(list(range(start,len(points))))

            for path in LETTER[char]:
                pts=[Vector((x+i*w*.15,z+h*height/6)) for i,h in path]
                for a,d in zip(pts,pts[1:]):
                    cross=(d-a).normalized().orthogonal()*r
                    fill([a-cross,d-cross,d+cross,a+cross])
                for p in pts[:-1] if path[0]==path[-1] else pts:
                    fill([p+Vector((cos(i*pi/6),sin(i*pi/6)))*r for i in range(12)])
            vertices,_,faces,_,_,inside=delaunay_2d_cdt(points,[],regions,0,.0001)
            front=b.verts((u,y-.397,v) for u,v in vertices)
            back=b.verts((u,y,v) for u,v in vertices)
            edges=set()
            for face,tags in zip(faces,inside):
                if not tags:
                    continue
                b.face([front[i] for i in face],col)
                b.face([back[i] for i in reversed(face)],col)
                for a,d in zip(face,face[1:]+face[:1]):
                    if (d,a) in edges:
                        edges.remove((d,a))
                    else:
                        edges.add((a,d))
            for a,d in sorted(edges):
                b.face([front[d],front[a],back[a],back[d]],col)
