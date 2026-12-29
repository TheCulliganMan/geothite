"""Minnesota storefronts. Local copper, masonry and painted window bays."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import paint, ramp
from northstar_copper import seal
from northstar_districts import District, clapboards, courses, faces, lamp, log_walls, outline, shopdoor
from northstar_farmstead import brace, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_winona import flowers


class Storefront(District):
    def __init__(self,c,name):
        super().__init__(c)
        self.red=ramp("Vermilion tin","501421 661627 8d1b29 b51e2f c83237 eb5953 f28b78",.387,.285)
        self.port=ramp("Enamel door","40101c 560e20 77142a 9f2030 b32c39 cd4c4d ed7562",.493)
        self.pale=ramp("Buff stone","51434a 87766d ac947b c9b292 ddc6a8 f0ddb6 fceecf",.92)
        self.grey=ramp("Granite","312631 4c3d4a 695463 806b76 9d8491 b09fa1 c7b2ad",.91)
        self.hot=paint("Lit pane","ffd098",.25,0,.395)
        self.cold=paint("Unlit pane","376c80",.214,.254)
        self.body=Joinery(name,c)
        self.s=Joinery(name+"Snow",c)
        self.v=Joinery("Garden",c)
        self.eave=34.88
        self.rect=(3.214,12.663,60.786,59.366)
        self.seed=0

    def finish(self):
        for piece in (self.body,self.s,self.v):
            if piece.points:piece.finish()

    def house(self,wall,sill,trim,*,mode="brick",seed=1,crown=None,arched=True,cornice=True):
        self.seed=seed
        b,s,rect,h=self.body,self.s,self.rect,self.eave
        back=rect[3]
        extra=rect[2]-60.786
        courses(b,self,(2.423,7.921,61.577+extra,back+1.247),.032,4.631,sill,step=7.218,row=2.303,seed=seed)
        outline(b,s,(2.339,7.629,61.661+extra,back+1.117),4.06,.993,sill[5],over=.357)
        if mode=="logs":
            log_walls(b,self,rect,4.799,h-5.611,wall,row=2.872,seed=seed)
        elif mode=="wood":
            clapboards(b,self,rect,4.761,h-5.537,wall,trim,width=2.482)
        else:
            courses(b,self,rect,4.687,h-.653,wall,step=7.131,row=2.295,seed=seed)
        for j,(a,p,span) in enumerate(faces(rect)):
            if not j:continue
            rotate(b,a,p)
            count=round(span/14.394) if j==2 else 2 if span<32. else 3
            for i in range(count):
                x=(i+.5)*span/count
                panes(b,x,-.843,9.281,7.802,12.246,trim,(seed+i+3*j)%5 in (0,1,4),arched)
                b.eased((x,-1.137,8.071),(9.551,2.11,1.776),.192,sill[4],n=1)
                if not arched:
                    b.eased((x,-1.414,22.56),(10.836,2.733,1.375),.212,trim[4],n=2)
                if mode=="brick":
                    u=x-span*.5/count
                    b.eased((u,-.397,(h+1.106)*.5),(2.145,1.874,h-8.146),.218,sill[4],n=2)
                    b.box(u,-.719,h-5.514,3.337,1.976,1.861,sill[5])
                    b.box(u,-.749,6.277,3.451,2.414,2.519,sill[3])
            rotate(b)
        if not cornice:return
        upper=crown or trim
        outline(b,s,(2.387,6.771,61.613+extra,back+1.544),h-3.752,1.214,upper[2],over=.697)
        outline(b,s,(2.178,4.136,61.822+extra,back+1.894),h-2.566,1.067,upper[4],over=.842)
        outline(b,s,(1.764,2.552,62.236+extra,back+2.87),h-1.566,.858,upper[5],over=.746)
        b.eased((32.+extra*.5,8.76,h-3.782),(58.826+extra,10.617,2.321),.294,wall[3],n=2)
        count=12+round(extra/5.061)
        for j in range(count):
            b.box(4.164+j*(55.671+extra)/(count-1),4.91,h-2.966,1.118,3.856,1.013,upper[5])

    def door(self,trim,door=None,*,light=False,step=1.976,lanterns=True):
        b=self.body
        shopdoor(b,self,24.,8.682,door or self.port,trim,z=step,double=True,
                 glass=self.hot if light else self.cold)
        if lanterns:
            for x in (15.886,32.114):
                lamp(b,self,x,6.846,14.912,self.tin)
        # A recessed riser behind the hinged leaves seats the frame.
        b.box(24.,10.91,14.861,21.129,4.37,27.538,trim[2])
        for i in range(2):
            b.box(24.,7.817,step*(i*.463+.284),21.211,4.771,.277,self.ledge[2])


    def planter(self,x,y,w,trim,level=3.361):
        b=self.body
        flowers(b,self.s,self.v,self,x,y,level,w,trim,self.seed+int(x))
        b.eased((x,y,level-1.766),(w-.632,3.664,1.982),.278,trim[2])
        b.eased((x,y,level-2.855),(w+.241,4.214,.768),.288,trim[3])

    def bay(self,x,w,trim,*,lit=True,y=9.314,z=7.516,h=13.572,n=2,bow=.0):
        # A run of vertical sashes. Each face follows the same segment of
        # the sill as the matching trim, mullions and projecting stone head.
        from math import atan2
        b=self.body
        def point(t):
            return Vector((x+w*(t-.5),y-bow*sin(t*pi),0.))
        for i in range(n):
            a=point(i/n)
            q=point((i+1)/n)
            u=(a+q)*.5
            turn=atan2(q.y-a.y,q.x-a.x)
            span=(q-a).length
            rotate(b,turn,u)
            for j in range(2):
                height=(h-.661)*(.726 if not j else .274)
                base=z+((h-.661)*.726+.661 if j else 0.)
                b.box(0.,0.,base+height*.5,span-.321,.234,height,
                      self.hot if lit and (j or i%2) else self.cold)
            b.box(0.,-.204,z+(h-.661)*.726+.333,span+.164,.521,.719,trim[3])
            for low in (z-.361,z+h+.315):
                b.box(0.,.421,low,span+.931,2.46,.793,trim[5])
            depth=self.rect[1]-y+bow+1.682
            b.box(0.,depth*.5+.095,z*.5,span+.431,depth,z-.065,trim[2])
            b.box(0.,depth*.5,z+h+1.342,span+.823,depth,1.577,trim[4])
            b.box(0.,depth*.5,z+h+2.314,span+.921,depth+.661,.643,trim[3])
            rotate(b)
        for i in range(n+1):
            a=point(i/n)
            b.eased(a+Z*(z+h*.5),(1.087,1.231,h+.196),.142,trim[4],n=2)
            b.front(a+Z*(z+h+.581),(1.526,1.853,1.686),.174,trim[5],n=2)
            if i in (0,n):
                d=self.rect[1]-a.y+.531
                b.box(a.x,a.y+d*.5,z+h*.5,1.09,d,h+2.987,trim[2])

    def arcade(self,piers,paint,trim,*,depth=4.464,base=21.605,rise=7.277):
        b=self.body
        for x in piers:
            b.eased((x,depth,base*.5+.951),(2.451,3.052,base+1.84),.213,paint[4],n=2)
            block=self.eave-base-2.88
            b.box(x,depth+.396,base+.5*block,1.026,4.112,block,paint[3])
            b.box(x,depth-1.551,base*.5+.663,1.313,.365,base-4.487,paint[3])
            b.box(x,depth-1.772,base*.5+1.671,.263,.22,base-7.163,trim[4])
            for z,h,w,ink in ((1.941,3.832,3.452,trim[3]),(3.998,.831,3.917,trim[5]),
                               (base-.517,1.358,3.286,trim[4]),(base+.291,.571,3.748,trim[5])):
                b.eased((x,depth,z),(w,3.712,h),.237,ink,n=2)
        for bay,(l,r) in enumerate(zip(piers,piers[1:])):
            x=(l+r)*.5
            radius=(r-l)*.5-1.063
            h=min(rise,radius*1.108)
            count=max(9,2*round(radius*.873)+1)
            def curve(j,u,extend):
                a=pi*(j+u)/count
                return (x+(radius+extend)*cos(a),base+(h+extend)*sin(a))
            for j in range(count):
                key=j==count//2
                p=curve(j,.0,1.218)
                q=curve(j,1.,1.218)
                b.relief([p,q,(q[0],self.eave-2.91),(p[0],self.eave-2.91)],
                         depth+2.652,4.032,paint[4])
                extra=1.641 if key else 1.256
                b.relief([curve(j,.04,-.44 if key else 0.),curve(j,.96,-.44 if key else 0.),
                          curve(j,.96,extra),curve(j,.04,extra)],
                         depth+2.142,4.046+.321*key,trim[5 if key else 3+j%2])
            if bay==1:
                b.knob((x,depth-2.269,base+h+.493),.498,self.c.gold)

    def truss(self,x1,x2,z,ink,trim,y=4.621,*,height=4.267,sections=6):
        b=self.body
        for h in (z,z+height):
            b.eased(((x1+x2)*.5,y,h),(x2-x1+1.362,2.138,1.187),.241,ink[3])
        for i in range(sections):
            x=x1+(x2-x1)*i/sections
            v=x1+(x2-x1)*(i+1)/sections
            brace(b,(x,y,z+height*(i%2)),(v,y,z+height*((i+1)%2)),.884,1.254,ink[4])
            b.knob((x,y-1.082,z+height*(i%2)),.364,self.c.gold)
        for x in (x1,x2):
            b.eased((x,y,z*.5),(2.128,2.259,z),.237,ink[4])
            b.eased((x,y,1.998),(2.991,2.997,3.977),.277,trim[3])
            b.eased((x,y,4.149),(3.274,3.261,.669),.233,trim[5])
            b.eased((x,y,z-.874),(2.891,2.797,1.237),.242,trim[4])
            b.box(x,y,z+height*.5,2.013,1.935,height,ink[4])

    def bench(self,x,w,y,wood):
        b,c=self.body,self.c
        for sign in (-1,1):
            u=x+sign*(w*.5-1.839)
            for v in (-1,1):
                b.eased((u,y+1.884*v,1.808),(1.157,1.203,3.688),.241,self.tin[3])
            b.box(u,y,3.669,1.723,5.842,.962,self.tin[2])
            b.bore((u,y+2.374,3.766),(u,y+3.149,10.769),.423,self.tin[2],8)
            for i in range(3):
                b.knob((u,y+1.945+.259*i,5.986+i*1.91),.181,c.gold)
        for j in range(4):
            b.eased((x,y+(j-1.5)*1.536,4.437),(w,1.393,.859),.169,wood[4+j%2])
        for i in range(3):
            b.eased((x,y+2.449+.249*i,5.99+i*1.91),(w,.854,1.682),.198,wood[4+i%2],
                    turn=Matrix.Rotation(-.134,3,"X"))


    def hood(self,x,y,z,w,d,drop,canvas,lining,n=9):
        from northstar_districts import awning
        awning(self.body,self.s,self,x,y,z,w,d,drop,n,canvas,lining,self.tin)
        for k in (-1,1):
            p=x+k*(w*.5-.481)
            self.body.bore((p,y-.732,z+1.212),(p,y-d+.554,z-drop),.126,self.c.gold[4],7)

    def hanging(self,x,y,top,drop):
        b=self.body
        z=top-drop
        b.bore((x,y,top+.068),(x,y,z+1.692),.237,self.tin[2],9)
        b.bore((x,y,top+.054),(x,y,top-.472),.661,self.c.gold[4],9)
        b.eased((x,y,z+1.684),(3.666,3.666,.675),.368,self.tin[2])
        b.eased((x,y,z-1.786),(3.376,3.376,.611),.267,self.tin[3])
        b.eased((x,y,z-2.291),(1.725,1.722,.586),.313,self.c.gold[4])
        b.box(x,y,z,2.614,2.614,3.164,self.hot)
        for i in (-1,1):
            for j in (-1,1):
                b.box(x+i*1.293,y+j*1.293,z,.267,.267,3.426,self.tin[3])


class Clinic(Storefront):
    def __init__(self,c):
        super().__init__(c,"Clinic")

    def plate(self,x=54.,z=17.,y=2.076,*,post=True,signal=None):
        b=self.body
        c=self.c
        if post:
            b.eased((x,y+1.024,(z+5.074)*.5),(1.493,1.71,z+4.984),.199,c.walnut[3])
            b.eased((x,y+1.028,1.222),(2.261,2.243,2.481),.219,self.tin[2])
            b.bore((x,y+1.141,z+3.188),(x,12.019,z+3.188),.438,self.tin[3],7)
        b.front((x,y,z),(10.23,1.663,10.23),.965,self.tin[1])
        b.front((x,y-.721,z),(9.618,.861,9.618),.751,c.gold[4])
        b.front((x,y-1.031,z),(8.822,.562,8.822),.583,self.milk[6])
        ink=signal or self.red[4]
        b.front((x,y-1.431,z),(2.791,.396,6.969),.33,ink)
        b.front((x,y-1.453,z),(6.969,.396,2.791),.33,ink)

    def escutcheon(self,x,y,z,r,*,pulse=False):
        b=self.body
        b.front((x,y+1.683,z),(2.336,3.593,2.*r),.418,self.tin[1])
        seal(b,self,Vector((x,y,z)),-Y,radius=r,pulse=pulse)


def signal(m,x,y,*,portage=False):
    b,c=m.body,m.c
    b.lathe((x,y,46.472),[(0.,1.541,m.tin[2]),(5.014,1.312,m.tin[3]),(8.743,1.31,c.gold[4]),
            (9.716,.713,m.milk[4]),(24.667,.457,m.milk[5]),(25.367,.611,c.gold[3])],12)
    b.knob((x,y,72.427),.947,c.gold)
    banner=Joinery("MerchantFlag" if portage else "ClinicFlag",c)
    def point(a,v):
        return Vector((x+.331+16.254*a,y+sin(a*7.23)*.686*cos(v*2.16)+.436*a,
                       70.634-v*(10.442-7.336*a)-3.371*a+.668*sin(7.12*a)))
    def strip(a,t,v,w,l,h,ink):
        pts=[point(a,v),point(t,l)]
        if l<h:pts.append(point(t,h))
        if v<w:pts.append(point(a,w))
        if len(pts)>2:
            banner.panel(pts,ink)
            banner.panel(pts[::-1],ink)
    for i in range(14):
        a=i/14.
        t=(i+1)/14.
        if portage:
            # Cut the white diagonal from the same cloth following its folds.
            def seams(u):
                center=1.421-1.926*u
                def v(z):return max(1./9.,min(8./9.,z))
                return (0.,1./9.,v(center-.116),v(center+.116),8./9.,1.)
            l,r=seams(a),seams(t)
            for j,ink in enumerate((m.port[3],m.red[5],m.milk[6],m.red[5],m.port[3])):
                strip(a,t,l[j],l[j+1],r[j],r[j+1],m.port[3] if not i else ink)
        else:
            for j in range(9):
                ink=m.red[5]
                if i==0 or j in (0,8):ink=m.port[3]
                elif (2<=i<=6 and j in (4,5)) or (i in (3,4) and 2<=j<=7):ink=m.milk[6]
                strip(a,t,j/9.,(j+1)/9.,j/9.,(j+1)/9.,ink)
    banner.finish()
    for z in (60.287,70.442):
        b.hoop((x,y,z),.78,.167,c.gold[4],n=12,sides=6)
