"""Shallow glazing and metal beds on a two-cell (one step) square."""
from math import cos, sin, tau
from mathutils import Vector
from northstar_art import Work, paint
from northstar_karst import X, Y, Z


def glaze():
    # Four named enamels. Recolored to the owning print's actual palette
    # in the dimensional view. Do not bake room or weather tints here.
    return [paint("Pearl","fff399",.24,.17),paint("Ochre","f8a63a",.32,.25),
            paint("Copper oxide","27848f",.32,.22),paint("Deep enamel","143045",.42,.31)]


class Enamel(Work):
    def __init__(self,name,inks):
        super().__init__(name)
        self.inks = inks

    def inlay(self,path,h,ink,low=.002,lip=.05):
        path = [Vector((x,y,0.)) for x,y in path]
        if sum(path[i-1].cross(p).z for i,p in enumerate(path))<0.:
            path.reverse()
        pivot = sum(path,Vector((0,0,0)))/len(path)
        for j,(z,k) in enumerate([(low,1.),(h-.011,1.),(h,1.-lip)]):
            ring = self.verts(pivot+(p-pivot)*k+Z*z for p in path)
            if j:
                self.connect(last,ring,self.inks[3 if j==1 else min(ink+1,3)])
            else:
                self.face(ring[::-1],self.inks[3])
            last = ring
        self.face(last,self.inks[ink])

    def pin(self,x,y,z,r,ink):
        self.bore((x,y,.005),(x,y,z-.015),r,self.inks[3],10)
        self.bore((x,y,z-.016),(x,y,z),r,self.inks[ink],10,r*.83)

    def line(self,pts,z,r,ink):
        for a,b in zip(pts,pts[1:]):
            self.bore((*a,z),(*b,z),r,self.inks[ink],8)
        for x,y in pts[1:-1]:
            self.bore((x,y,z-r),(x,y,z+r),r,self.inks[ink],8,r*.68)

    def ring(self,x,y,z,r,w,ink,n=28):
        for j in range(n):
            self.inlay([(x+q*cos(a*tau/n),y+q*sin(a*tau/n))
                        for q,a in ((r,j),(r,j+1),(r-w,j+1),(r-w,j))],z,ink,lip=.014)

    def bed(self,w,d,h,ink,chamfer=.13):
        a,b,c = w*.5,d*.5,chamfer
        self.inlay([(-a+c,-b),(a-c,-b),(a,-b+c),(a,b-c),
                    (a-c,b),(-a+c,b),(-a,b-c),(-a,-b+c)],h,ink)
