"""Assembly table for linked Northstar furniture in Blender.

The room studio uses a 16-pixel square and camera-facing cutaway. Only the
individual models go into the game. No collision, scripts or playspace are
exported from this table.
"""
from math import cos, pi, sin, sqrt
from mathutils import Vector
import bpy

from northstar_art import ROOT, Work, aim, begin, light, paint, preview, ramp, reference_meshes
from northstar_housewares import HousePaint


def service_palette():
    swatches=ROOT/"planning/minnesota/landmarks/service-interiors/service.pal"
    return [[int(value) for value in line.split(";")[0][4:].split(",")]
            for line in swatches.read_text(encoding="utf8").splitlines() if line.startswith("RGB ")]


class Room:
    def __init__(self,title,w,h,style):
        self.scene,self.set,self.studio=begin(title)
        self.c=HousePaint()
        self.parts={}
        self.w=w
        self.h=h
        self.style=style
        self.inhabited=set()
        self.entrance=set()
        self.trim={}
        self.base=Work(title+" plinth")
        self.courses=Work("Wood courses")
        self.threads=Work("Loom weave")
        self.pigments={}
        self.wood=ramp("Amber parquet","a25e39 b1683e b97547 c17a4a c57f4d cf8851 d38b54")
        self.clay=paint("Cut edge","342030")
        self.ground=paint("Ground","151324")

    def link(self,**libraries):
        for library,names in libraries.items():
            keys=names.split() if isinstance(names,str) else names
            self.parts.update(reference_meshes(library,keys))

    def pos(self,x,y):
        return (x-(self.w-1)*.5)*16,((self.h-1)*.5-y)*16

    def place(self,name,x,y,height=0,dx=0,dy=0,yaw=0,scale=1):
        obj=bpy.data.objects.new(name+" in room",self.parts[name])
        self.set.objects.link(obj)
        u,v=self.pos(x,y)
        obj.location=(u+dx,v+dy,height)
        obj.scale=(scale,)*3
        obj.rotation_euler.z=yaw
        return obj

    def section(self,x,y,wood="oak",edge=""):
        self.inhabited.add((x,y))
        u,v=self.pos(x,y)
        self.base.box(u,v,-2.739,16,16,4.98,self.clay)
        self.base.box(u,v,-.284,16,16,.232,self.c.walnut[3])
        if wood=="oak":
            for j in range(3):
                self.courses.box(u,v+(j-1)*16/3,-.135,15.948,5.24,.269,
                                 self.wood[(x+3*j+5*y)%4+3])
        for axis in edge:
            dx=axis=="W" or axis=="E"
            i=(-1 if axis=="W" else 1) if dx else 0
            k=-1 if axis=="S" else 0
            for d,w,ink in [(7.209,1.583,self.c.walnut[4]),(6.278,.216,self.c.gold[4]),
                            (6.02,.262,self.c.walnut[1])]:
                self.trim[(x,y,axis,d)]=(u+i*d,v+k*d,.038,w if dx else 16,16 if dx else w,.099,ink)

    def floorboards(self,x0,y0,x1,y1):
        left,north=self.pos(x0-.5,y0-.5)
        east,south=self.pos(x1+.5,y1+.5)
        depth=16/3
        for j in range((y1-y0+1)*3):
            v=north-depth*(j+.5)
            k=0
            x=left
            while x<east:
                end=min(east,x+(31+11*j%28 if k==0 else 40+7*(j+3*k)%22))
                if east-end<14:
                    end=east
                self.courses.box((x+end)/2,v,-.135,end-x-.052,depth-.085,.269,
                                 self.wood[3+(5*k+3*j+j//3)%4])
                for s in (-1,1):
                    self.courses.box(x+.71,v+s*1.481,.002,.179,.165,.033,self.c.walnut[4])
                x=end
                k+=1

    def chevrons(self,x0,y0,x1,y1):
        # Cut perpendicular 4:1 slats to the extent of the parquet panel.
        lo,hi=self.pos(x0-.5,y0-.5)
        east,south=self.pos(x1+.5,y1+.5)
        def cut(path,k,limit,sign):
            clipped=[]
            for a,b in zip(path[-1:]+path[:-1],path):
                ia=sign*(a[k]-limit)>=0
                ib=sign*(b[k]-limit)>=0
                if ia!=ib:
                    t=(limit-a[k])/(b[k]-a[k])
                    clipped.append(tuple(a[j]+(b[j]-a[j])*t for j in range(3)))
                if ib:
                    clipped.append(b)
            return clipped
        for j in range(-52,52):
            for i in range(-52,52):
                if (i+j)%4:
                    continue
                w,d=(4,1) if (i+j)%8==0 else (1,4)
                a,b=i+.013,j+.013
                p,q=i+w-.013,j+d-.013
                loop=[((x+y)*4.25/sqrt(2),(y-x)*4.25/sqrt(2),-.161)
                      for x,y in [(a,b),(p,b),(p,q),(a,q)]]
                for k,edge,sign in [(0,lo,1),(1,hi,-1),(0,east,-1),(1,south,1)]:
                    loop=cut(loop,k,edge,sign)
                if len(loop)>2:
                    ink=int(2+1.987*sin(i*91.237+j*1.421))+(1 if w==4 else 2)
                    self.courses.prism(loop,(0,0,.159),self.wood[ink])

    def ink(self,tile,palette,row,col):
        k=3*int(tile["rows"][row][col])
        rgb=palette[int(tile["inks"][row//8*2+col//8])][k:k+3]
        shade="".join(f"{round(n*255/31):02x}" for n in rgb)
        if shade not in self.pigments:
            self.pigments[shade]=paint("Thread "+shade,shade,.97)
        return self.pigments[shade]

    def weave(self,x,y,tile,palette,left=0,right=16):
        u,v=self.pos(x,y)
        self.courses.box(u-8+(left+right)*.5,v,.127,right-left,16,.236,self.c.walnut[1])
        for row,line in enumerate(tile["rows"]):
            for col in range(left,right):
                self.threads.box(u-7.5+col,v+7.5-row,.271,.976,.991,
                                 .136+.028*((col+row)%2),self.ink(tile,palette,row,col))

    def walls(self):
        panel=self.style
        self.link(panelling=" ".join(panel+s for s in ("","Post","Corner","Sill","Return")))
        for x,y in sorted(self.inhabited-self.entrance):
            north=(x,y-1) not in self.inhabited
            if north:
                self.place(panel,x,y,dy=8)
                if x%2 and (x-1,y) in self.inhabited and (x-1,y-1) not in self.inhabited:
                    self.place(panel+"Post",x,y,dx=-8,dy=8)
            for s in [-1,1]:
                if (x+s,y) in self.inhabited:
                    continue
                segment=panel+"Return" if (x+s,y-1) in self.inhabited else panel
                self.place(segment,x,y,dx=8*s,yaw=-pi*s/2)
                if north and (x+s,y-1) not in self.inhabited:
                    self.place(panel+"Corner",x,y,dx=s*9.96,dy=9.96)
                elif y%2 and (x+s,y-1) not in self.inhabited:
                    self.place(panel+"Post",x,y,dx=8*s,dy=8,yaw=-s*pi/2)
            if (x,y+1) not in self.inhabited:
                self.place(panel+"Sill",x,y,dy=-8,yaw=pi)
        for beam in self.trim.values():
            self.courses.box(*beam)

    def glow(self,name,x,y,z,color,strength,radius):
        u,v=self.pos(x,y)
        data=bpy.data.lights.new(name,"POINT")
        data.color=color
        data.energy=strength
        data.shadow_soft_size=radius
        light=bpy.data.objects.new(name,data)
        self.studio.objects.link(light)
        light.location=(u,v,z)

    def save(self,name,camera,focus,lens=49,width=1536,height=1080,samples=16):
        if self.style:
            self.walls()
        span=max(1206,120*max(self.w,self.h))
        self.base.box(0,0,-6.088,span,span,1.452,self.ground)
        self.base.finish()
        self.courses.finish(.022)
        if self.threads.points:
            self.threads.finish(.023)
        cam=bpy.data.objects.new("Interior",bpy.data.cameras.new("Interior"))
        self.studio.objects.link(cam)
        cam.location=camera
        cam.data.lens=lens
        cam.data.clip_end=span*2
        aim(cam,focus)
        self.scene.camera=cam
        self.scene.world=bpy.data.worlds.new("Atelier")
        self.scene.world.color=(.218,.254,.333)
        f=Vector(focus)
        r=(Vector(camera)-f).length*.5
        light("Softbox",f+Vector((-.56,-.65,.995))*r,f,(1,.831,.671),r*r*4.973,r*.79)
        light("Skylight",f+Vector((.72,.24,.39))*r,f,(.556,.717,1.),r*r*2.143,r*.649)
        light("Bounce",f+Vector((.114,-.692,.155))*r,f,(1,.633,.449),r*r*.735,r*.895)
        preview(name,width,height,samples)
