"""Exposed beds of Winona dolostone with persistent joints and ledge flora."""
from math import cos, pi, sin, tau
from random import Random

from mathutils import Vector

from northstar_art import bead, blade, ramp, ray
from northstar_housewares import X, Y, Z


class Ledge:
    def __init__(self,c,seed):
        self.rng=Random(seed)
        self.c=c
        self.gilt=ramp("Winona buff","4a3030 704137 935c44 b5794f c79262 e0ae76 efca92 f7dba8",.92)
        self.pink=ramp("Iron wash","402b2b 673730 894a35 a85f40 bf7a55 d39468 e8b47b f7d598",.9)
        self.chalk=ramp("Chert","453436 6e4d3c 8f6b53 af8769 c29e78 d9b286 f4d5a1 fde6b9",.86)
        self.rind=ramp("Crust","423c29 5e592b 868034 a9a230 b8bd61 cad183 c1cb9b",.99)
        self.sod=ramp("Goat prairie","3a402b 48562a 686f29 929735 bcc23d e9d766 f1e694",.91)
        self.snow=ramp("North face","8490ab 91a4bd b6c8dd cfdce8 e8edf5 f3f7fb fffdfa",.94)

    def bed(self,b,cap,center,radii,foot,h,*,n=13,lean=(0.,0.),tilt=(.013,.006),
            band=0,wear=.105,angle=0,power=.534,rings=None,cleft=(),top=None,drift=.48):
        """Cut one outcrop with an offset winter skin. Heights are measured above foot."""
        rng=self.rng
        face=(self.gilt,self.pink,self.chalk,self.gilt)[band]
        at=Vector((*center,foot))
        ax=ray(angle)
        across=Z.cross(ax)
        dx=Vector((*lean,h))
        rays=[]
        def rounded(s):
            return abs(s)**power*(-1. if s<0. else 1.)
        for i in range(n):
            phase=tau*(i+rng.uniform(-.16,.16))/n
            direction=(ax*(rounded(cos(phase))*radii[0])
                       +across*(rounded(sin(phase))*radii[1]))
            rays.append(direction*(1.-wear*rng.random()))
        # Adjacent lips follow the same fault, including its stagger across strata.
        shadow=set()
        for index in sorted(cleft,reverse=True):
            p,q=rays[index],rays[(index+1)%n]
            shadow={k+3 if k>index else k for k in shadow}
            centerline=rng.uniform(.35,.61)
            rays[index+1:index+1]=[p.lerp(q,centerline-.128),
                                    p.lerp(q,centerline)*.784,
                                    p.lerp(q,centerline+.127)]
            shadow.update((index+1,index+2))
        if rings is None:
            rings=((0.,.941,1),(.126,.984,2),(.621,.959,4),(.693,.922,2),
                   (.712,.942,3),(.879,1.,4),(1.,.892,5))
        count=len(rays)
        marks=[rng.choice((0,0,0,1,-1,0,0)) for _ in rays]
        k=rng.uniform(-pi,pi)
        def grade(p):
            return Vector((p.x,p.y,p.x*tilt[0]+p.y*tilt[1]))
        def connect(obj,low,high,palette,shade):
            inks=[]
            for i in range(count):
                value=shade+marks[i]
                if i in shadow:value-=2
                if shade>2 and rng.random()<.164:value+=rng.choice((-1,1))
                inks.append(palette[min(len(palette)-1,max(0,value))])
            obj.connect(low,high,inks)
        for j,(t,w,shade) in enumerate(rings):
            loop=[]
            for i,side in enumerate(rays):
                shift=(.019*cos(2.31*i+5.42*t+k)+.024*sin(i*1.843+6.123*t))
                p=grade(side*(w+shift*(1. if t<1. else .5)))
                z=(p.z+.023*h*sin(i*.63+k))*sin(pi*t)
                p.z=p.z*t+z*.572
                # The top stays planar so all of its flora and flakes have a stable seat.
                loop.append(at+dx*t+p)
            curve=b.verts(loop)
            if j:
                connect(b,last,curve,face,shade)
            else:
                b.face(curve[::-1],face[0])
            last=curve
        peak=at+dx
        p0,=b.verts([peak])
        for j,pt in enumerate(last):
            b.face([p0,pt,last[(j+1)%count]],top or face[5+(marks[j]>0)])
        if cap is not None and drift:
            edge=[v-peak for v in loop]
            skew=rng.uniform(-pi,pi)
            deposits=[.81+.115*sin(i*1.89+skew)+.05*cos(i*.67) for i in range(count)]
            for j,(z,scale,depth) in enumerate(((-.12,.86,1),(.19,1.,3),(.78,.94,4),(1.,.79,5))):
                layer=cap.verts(peak+v*d*scale+Z*drift*z*(1.+.115*cos(i*2.1+skew))
                                for i,(v,d) in enumerate(zip(edge,deposits)))
                if j:
                    connect(cap,base,layer,self.snow,depth)
                else:
                    cap.face(layer[::-1],self.snow[1])
                base=layer
            crest,=cap.verts([peak+Z*1.18*drift])
            for i,index in enumerate(base):
                cap.face([crest,index,base[(i+1)%count]],self.snow[5+i%2])
        return peak,grade

    def patches(self,b,seat,r,count=4,moss=True):
        p,plane=seat
        rng=self.rng
        for i in range(count):
            rr=r*rng.uniform(.07,.223)
            at=p+plane(ray(i*2.402)*r*rng.uniform(.19,.64))+Z*(.018+i*.007)
            ink=(self.rind if moss and i%3 else self.chalk)
            loop=b.verts(at+plane(ray(i+j*tau/8.)*rr*rng.uniform(.61,1.24))
                         for j in range(8))
            heart,=b.verts([at+Z*rr*.13])
            for j,index in enumerate(loop):
                b.face([index,loop[(j+1)%8],heart],ink[3+(j+i)%3])

    def saxifrage(self,b,p,size,theta,petals=True):
        p=Vector(p)
        for j in range(9):
            d=ray(theta+j*2.4)
            blade(b,p,(d*(1.15-.078*j)+Z*(.14+.105*j))*size,
                  Z.cross(d)*size*(.115+.014*j),Z*.24*size,
                  self.sod[1+j%2:4+j%2],j%3==0)
        if not petals:return
        for j in range(3):
            branch=(ray(theta+j*2.14)*(.51-.12*j)+Z*(1.27+.27*j))*size
            b.bore(p,p+branch,.043*size,self.sod[2],5,.026*size)
            stem=p+branch
            axis=(Z+ray(theta+j*2.31)*.66).normalized()
            side=axis.orthogonal().normalized()
            cross=axis.cross(side)
            for i in range(5):
                a=i*tau/5+j
                v=side*cos(a)+cross*sin(a)
                bead(b,stem-axis*size*.03,(v*.27+axis*.137)*size,.106*size,
                     self.c.ivory[4:6],4)
            bead(b,stem,axis*size*.182,size*.094,self.c.gold[3:5],5)


    def cascade(self,b,edge,normal,width,length):
        """Virginia creeper falls over the lip and turns up to the daylight."""
        p=Vector(edge)
        n=Vector((*normal,0.)).normalized()
        across=Z.cross(n)
        for i in range(5):
            x=(i-2)*width*.21
            d=length*(.71+.29*cos(2.58*i+.45))
            trail=[p+across*x-n*width*.44-Z*.32,
                   p+across*x-n*width*.25+Z*.27,
                   p+across*x+Z*.25,
                   p+across*x+n*.304-Z*.66]
            for j in range(1,6):
                t=j/5.
                trail.append(p+across*(x+sin(t*4.32+i)*.718)
                             +n*(.34+.318*sin(t*pi))-Z*(.65+t*d))
            b.bend(trail,.069,self.sod[1],5)
            for j,tip in enumerate(trail[1:]):
                direction=n*.338-Z*.542
                if j<2:direction=Z*.18-n*.51
                for k in (-1,1):
                    sz=(.85+.29*sin(j*1.92+i*2.118+k))*(1.-.046*j)
                    axis=direction+across*(.948*k)
                    blade(b,tip,axis*sz,n.cross(axis).normalized()*.374*sz,
                          n*.32*sz+Z*.21*sz,self.c.leaf[1+(i+j)%2:4+(i+j)%2],True)
                if j==2 and i%2==0:
                    for k in range(3):
                        base=tip+across*(k-1)*.198-Z*(.17 if k==1 else 0.)+n*.17
                        bead(b,base,-Z*.353,.174,self.c.plum[1:3],5)


def bank(pieces,width,depth,height):
    """Seat adjoining cliff, plants and snow on the same surveyed lot."""
    for axis,extent in enumerate((width,depth,height)):
        low=min(0.,min(p[axis] for piece in pieces for p in piece.points))
        high=max(extent,max(p[axis] for piece in pieces for p in piece.points))
        scale=(extent-.064)/(high-low)
        for piece in pieces:
            for p in piece.points:
                p[axis]=(p[axis]-low)*scale+.032
    for piece in pieces:piece.finish()
