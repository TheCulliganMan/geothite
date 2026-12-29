"""Carving patterns shared by the Mothlight hall, eaves and gallery."""
from math import cos, sin, pi, tau
from mathutils import Matrix, Vector

from northstar_art import bead, ray
from northstar_housewares import X, Y, Z


def crest(b,center,span,*,flat=False,lit=False):
    # Mothosaic's tall leading planes, two lower tiles and ivory mask.
    # Keep the same silhouette in the gable and the two interior inlays.
    c=b.c
    pos,turn=b.origin,b.rotation
    b.origin=pos+turn@Vector(center)
    r=span/64
    b.rotation=turn@Matrix.Diagonal((r,.098 if flat else r,r))
    if flat:
        b.rotation=turn@Matrix.Rotation(-pi/2,3,"X")@b.rotation
    rim=c.cream if lit else c.ivory[5]
    honey=c.lit if lit else c.gold[5]
    ink=c.iron[0]

    def facet(path,y,mat,depth=.623):
        b.relief(path,y,depth,mat)

    def oval(x,z,rx,rz,y,mat):
        facet([(x+rx*cos(i*tau/18),z+rz*sin(i*tau/18)) for i in range(18)],y,mat,.393)

    oval(0,-2.11,10.73,11.29,0,ink)
    oval(0,-2.11,9.86,10.589,-.311,c.iris[3])
    for side in (-1,1):
        def tile(path,y,mat,k=.847):
            path=[(side*x,z) for x,z in path]
            x=sum(p[0] for p in path)/len(path)
            z=sum(p[1] for p in path)/len(path)
            def inset(r):
                return [(x+(u-x)*r,z+(v-z)*r) for u,v in path]
            facet(path,y,ink)
            facet(inset(.928),y-.476,rim)
            facet(inset(k),y-.887,mat)

        tile([(6.5,-5.721),(13,7.177),(23,6.577),(29.34,.113),(32,-10.734),
              (30.678,-12.676),(18.433,-9.791)],-.314,c.juniper[4],.76)
        tile([(14.878,-6.278),(25.986,-9.59),(31.818,-11.121),
              (31.152,-13.646),(25.1,-12.71),(12.319,-8.614)],-1.523,c.sun[4],.554)
        tile([(4.614,.872),(5.592,13.937),(7.521,16.457),(10.276,15.821),
              (18.944,2.384),(19.367,-.209),(11.67,1.942)],-1.838,honey,.739)
        tile([(5.079,1.628),(11.71,2.672),(10.387,-4.915),
              (4.167,-3.742)],-2.447,c.plum[4],.688)
        tile([(11.482,2.666),(19.332,1.535),(21.022,-3.883),
              (13.716,-3.567)],-2.484,c.red[3],.689)
        for u,z in [(8.927,-11.754),(14.277,-9.36)]:
            facet([(side*(u-2.11),z+5.484),(side*u,z+5.117),
                   (side*(u+1.592),z+.438),(side*(u+1.28),z-4.234),
                   (side*(u-.529),z-2.734)],-1.918,c.iris[3])
            facet([(side*(u+.339),z+.346),(side*(u+1.088),z-.398),
                   (side*(u+1.038),z-2.953),(side*(u-.231),z-1.295)],-2.418,c.gold[4])
    oval(0,-5.281,8.117,8.316,-3.142,ink)
    oval(0,-5.437,7.436,7.381,-3.439,c.iris[2])
    oval(0,-6.661,6.856,5.482,-3.688,rim)
    for s in (-1,1):
        oval(4.345*s,-6.729,1.476,2.479,-3.968,ink)
        oval(4.345*s,-7.219,1.019,1.428,-4.171,c.sky[3])
        oval(4.139*s,-6.007,.672,.921,-4.375,rim)
        b.bend([(1.314*s,-4.346,-4.591),(3.74*s,-4.34,-1.431),
                (6.772*s,-4.335,3.558)],.412,c.iris[2],6)
        oval(6.86*s,3.653,.987,.981,-4.276,c.plum[3])
        oval(6.86*s,3.653,.617,.611,-4.438,rim)
    b.bend([(-1.457,-4.238,-8.294),(0,-4.238,-9.154),(1.457,-4.238,-8.294)],.29,ink,5)
    b.origin,b.rotation=pos,turn


def compass(b,x,y,z,r,lit=False):
    c=b.c
    for j,(w,color) in enumerate([(1,c.walnut[2]),(.917,c.gold[3]),
                        (.753,c.lit if lit else c.sun[5]),(.467,c.cream if lit else c.wool[5])]):
        b.relief([(x+cos(k*pi/8)*r*w*(.584 if k%2 else 1.18 if k%4==0 else .972),
                   z+sin(k*pi/8)*r*w*(.584 if k%2 else 1.18 if k%4==0 else .972))
                  for k in range(16)],y-j*.229,.311,color)
    b.bore((x,y-.891,z),(x,y-1.247,z),r*.164,c.gold[2],8)
