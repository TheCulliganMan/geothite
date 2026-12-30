"""Public emblems and roof ornaments for the Saint Paul river wards."""

from math import cos, pi, sin

from mathutils import Vector

from northstar_capitol_art import arch
from northstar_districts import outline
from northstar_housewares import Z
from northstar_pitched import hip


def flood_gauge(m,x,y,z):
    """Open roof shutters straddle a level mounted on a brass trunnion."""
    b,s,c=m.body,m.s,m.c
    def ring(a,h,r):
        return (x+r*cos(a),y+r*sin(a),z+h)
    # A projecting drum above the eastern stairs, with matching sash bays.
    b.bore((x,y,z-25.854),(x,y,z),23.765,m.pale[4],32)
    for i in range(12):
        a=pi*(i+.5)/6
        u,v,_=ring(a,0,23.54)
        b.bore((u,v,z-21.647),(u,v,z-.683),1.269,c.juniper[4],8)
    for h,ink in [(-24.26,m.pale[5]),(-22.74,c.gold[4]),(-1.494,m.tin[2]),(-.196,c.juniper[4])]:
        b.bore((x,y,z+h-.71),(x,y,z+h+.716),24.951,ink,36)
    # Quarter circles in the outer shell leave a real opening along the axis.
    heading=-.846
    axis=Vector((cos(heading),sin(heading),.574)).normalized()
    cross=Z.cross(axis).normalized()
    centre=Vector((x,y,z))
    for side in (-1.,1.):
        def point(a,t,over=0.):
            r=24.431+over
            return centre+cross*(side*(3.682+r*sin(t)*.85))+(
                Vector((cos(heading),sin(heading),0.))*cos(a)+Z*sin(a))*(r*cos(t))
        for i in range(12):
            a=pi*i/12.
            f=pi*(i+1)/12.
            for j in range(9):
                t=pi*j/18.
                u=pi*(j+1)/18.
                points=[point(a,t),point(a,u),point(f,u),point(f,t)]
                if side<0:
                    points.reverse()
                b.prism(points,(centre-sum(points,Vector())*.25).normalized()*.643,
                        c.juniper[3+(i+int(j>5))%2])
                if 3<=i<=8 and j<6:
                    s.prism([p+Z*.526 for p in points],Z*.723,m.snow[5+i%2])
            b.bend([point(a,pi*j/18.,.363) for j in range(10)],.319,c.juniper[5],6)
        b.bend([point(pi*i/24.,0.,.143) for i in range(25)],.911,c.gold[3],8)
    b.bore(centre-Z*3.,centre+Z*3.,3.663,m.tin[3],12)
    b.bore(centre-cross*4.,centre+cross*4.,2.451,c.gold[4],16)
    b.lathe(centre,[(0.,1.999,c.gold[2]),(6.,2.191,c.gold[4]),
                    (6.3,2.621,c.gold[3]),(20.12,2.851,c.gold[5]),
                    (21.36,3.177,m.tin[3]),(28.74,3.431,c.gold[4]),
                    (29.556,4.229,c.gold[3]),(34.661,4.324,c.gold[5]),
                    (35.11,4.661,c.gold[2]),(36.231,4.661,c.gold[4]),
                    (36.458,3.928,m.tin[1]),(36.514,3.375,c.teal[4])],20,axis=axis)
    b.bore(centre+axis*36.357+Z,centre+axis*36.756+Z,1.064,c.cool,10)


def trophy(m,x,y,z):
    b,c=m.body,m.c
    b.lathe((x,y,z),[(0.,5.173,c.gold[1]),(.618,5.494,c.gold[4]),(1.392,5.294,c.gold[5]),
                     (2.515,2.019,c.gold[3]),(5.633,1.542,c.gold[4]),(6.332,2.734,c.gold[5]),
                     (7.703,4.386,c.gold[3]),(10.447,5.904,c.gold[4]),(14.433,6.465,c.gold[5]),
                     (15.317,6.966,c.gold[4]),(15.993,6.966,c.gold[6]),(15.722,6.21,c.gold[3]),
                     (14.536,6.045,c.gold[2])],20)
    for side in (-1.,1.):
        b.bend([(x+side*u,y,z+h) for u,h in [(6.27,14.),(8.71,14.752),(10.095,13.351),
                 (9.682,11.154),(7.681,9.248),(4.328,8.14)]],.865,c.gold[4],8)


def lamp_tower(m,x):
    b,s,c=m.body,m.s,m.c
    rect=(x-9.965,5.619,x+9.965,26.595)
    b.eased((x,16.107,44.731),(19.93,20.976,33.194),.813,m.pale[4])
    for h,ink in [(28.236,m.grey[4]),(30.311,m.pale[5]),(55.442,m.blue[2]),
                  (58.711,m.pale[6]),(61.391,m.red[2])]:
        outline(b,s,rect,h,1.7,ink,over=1.42)
    arch(m,x,5.478,33.172,13.362,12.497,6.481,m.pale,glass=False)
    b.bore((x,3.92,42.667),(x,3.92,51.647),.428,c.gold[4],8)
    b.lathe((x,3.849,36.29),[(.02,.193,c.gold[4]),(1.872,2.359,m.tin[2]),
              (2.668,3.354,c.gold[4]),(6.714,3.65,c.cream),(7.448,4.165,c.gold[3]),
              (10.051,.918,m.tin[3])],8)
    for side in (-1.,1.):
        b.bore((x+side*2.224,1.813,38.325),(x+side*2.44,1.621,43.894),.307,c.gold[3],6)
    hip(b,s,m,(x-11.52,3.695,x+11.52,28.52),62.143,14.522,11.477,m.tin,m.blue)
    b.bore((x,16.107,76.161),(x,16.107,83.672),.786,c.gold[3],9,.167)
    b.knob((x,16.107,78.506),1.736,c.gold)


def levee(m):
    """The sunset mural in the dining hall plaque continues across three spans."""
    b,c=m.body,m.c
    b.front((106.319,10.156,14.52),(84.856,5.424,21.884),.665,m.pale[6])
    b.box(106.319,7.32,14.53,81.475,.881,18.647,c.sun[4])
    b.bore((115.,6.964,17.607),(115.,6.665,17.607),5.746,c.sun[7],32)
    for i in range(2):
        y=6.411-.173*i
        path=[(65.821+4.052*j,17.512+sin(j*.654+i*.662)*2.344+.71*cos(j*2.946)-i*1.962)
              for j in range(21)]
        b.relief(path+[(146.861,8.),(65.821,8.)],y,.386,c.juniper[5-i*2])
    b.box(106.319,5.662,9.339,81.45,.582,8.918,c.teal[3])
    for i in range(3):
        for j in range(7):
            px=70.313+j*11.557+(i%2)*3.625
            b.eased((px,5.197,6.593+i*2.268),(5.117+j%2,.415,.676),.171,
                    c.sun[6] if j==4 and i else c.teal[5+i%2],n=1)
    for x in (79.231,106.319,133.407):
        path=[(x+13.62*cos(pi*i/20.),8.107+8.155*sin(pi*i/20.)) for i in range(21)]
        b.relief(path+[(x-13.62,17.76),(x+13.62,17.76)],5.118,.85,m.grey[1])
        b.bend([(u,4.254,v) for u,v in path],.516,c.gold[5],6)
    b.eased((106.319,4.792,18.004),(81.792,1.885,.944),.198,c.gold[5],n=1)
    for x in (65.735,92.778,119.863,146.917):
        b.eased((x,4.988,11.877),(2.841,1.319,7.341),.341,m.grey[2],n=1)
