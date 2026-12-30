"""Split gneiss, pink feldspar and glacial scars on the island and route erratics."""

from math import cos, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, blade, export, ramp, ray
from northstar_districts import District
from northstar_housewares import HousePaint, Joinery, Z


def patches(b, center, x, y, size, rng, inks):
    # Small colonies attach to the face on its tangent plane.
    for j in range(6):
        r = size*rng.uniform(.31,.92)
        p = center + size*(x*rng.uniform(-.84,.84)+y*rng.uniform(-.61,.61))
        q = [p+(x*cos(k*tau/7)+y*sin(k*tau/7))*(r*rng.uniform(.71,1.13))
             for k in range(7)]
        b.prism(q,x.cross(y)*(.036+j*.013),inks[j%len(inks)])


def erratic(b, cap, m, rng, base, size, ink, angle, lean, belt=False):
    w,d,h=size
    x,y,z=base
    u,v=ray(angle),ray(angle+tau/4)
    o=Vector((x,y,z))
    n=11 if w>5. else 7
    # Split-face slabs have two longer shear planes and a chipped toe.
    angles=[tau*(j+rng.uniform(-.17,.17))/n for j in range(n)]
    shape=[u*w*max(-.8,min(.89,cos(a)))*rng.uniform(.88,1.05)
           +v*d*max(-.86,min(.904,sin(a)))*rng.uniform(.88,1.07) for a in angles]
    rings=[]
    for row,(f,r) in enumerate(((0.,.841),(.19,1.),(.72,.897),(.932,.687))):
        edge=[]
        for j,p in enumerate(shape):
            height = f*(1.+.072*sin(angles[j]*2.417))+rng.uniform(-.037,.029)
            step = p*rng.uniform(.92,1.039)*r+u*lean*w*f
            edge.append(o+step+Z*h*(0 if not row else height))
        rings.append(edge)
    a,p,q,t=rings
    b.panel(a[::-1],ink[0])
    b.connect(b.verts(a),b.verts(p),[ink[rng.choice([0,1,1,2])] for _ in a])
    last=p
    tilt=rng.uniform(.066,.168)
    for row,f in enumerate([.311,.388,.527,.558,1.] if belt else [1.]):
        stripe=[]
        for j,(c,s) in enumerate(zip(p,q)):
            at = f+tilt*cos(angles[j]+angle) if f<1. else f
            stripe.append(c.lerp(s,at))
        colors=[]
        for j in range(n):
            if belt and row in (1,3):
                color = m.lime[rng.choice((3,4,5))] if row==1 else ink[1]
            else:
                color = ink[2+(j+2)%2+(row%2)]
            colors.append(color)
        b.connect(b.verts(last),b.verts(stripe),colors)
        last=stripe
    b.connect(b.verts(q),b.verts(t),[ink[rng.choice([3,4,4,5])] for _ in a])
    peak=o+Z*h*1.022+u*lean*w*.86
    for j,k in enumerate(t):
        other=t[(j+1)%n]
        b.panel([k,other,peak],ink[rng.choice([4,4,5,5,6])])
        if w<5.:
            continue
        if rng.random()<.46:
            first=(other-k).normalized()
            normal=(other-k).cross(peak-k).normalized()
            side=normal.cross(first)
            center=k.lerp(other,.49).lerp(peak,.389)+normal*.068
            patches(b,center,first,side,rng.uniform(.42,1.091),rng,
                    [m.moss[3],m.moss[4],m.moss[5]])
        if j in (1,6,9):
            # Thin shadow in the fracture down from the upper shear line.
            b.bend([peak.lerp(k,.412)+Z*.082,k+Z*.072,q[j]],
                   rng.uniform(.057,.107),ink[0],sides=5)
    if w<2.:
        return
    # Every snow cap follows the high facets. The granite silhouette and
    # its bearing points stay fixed over a seasonal change.
    l=[s.lerp(k,.41)+Z*.061 for s,k in zip(q,t)]
    r=[k.lerp(peak,.058)+Z*.689 for k in t]
    cap.connect(cap.verts(l),cap.verts(r),[m.snow[(j%2)+4] for j in range(n)])
    for j,k in enumerate(r):
        cap.panel([k,r[(j+1)%n],peak+Z*.749],m.snow[5+j%2])


def ice_seam(b):
    # Old ice wedged between the two halves on the Tamarack Loop.
    # A broken, low crest stays visible from either end of the split.
    ice = ramp("Fracture ice", "18364c 215671 328499 63b4cb 99d7e4 c3e7ec e2f5f7", .28)
    u, v = ray(-.23), ray(tau/4-.23)
    origin = Vector((16.04, 15.84, 0.))
    sections = [
        (-11.6, -.82, 1.25, 3.2),
        (-9.7, -.29, 2.42, 6.7),
        (-5.1, .13, 2.21, 8.6),
        (-2.4, -.48, 2.46, 8.1),
        (-1.2, -.19, 2.17, 9.7),
        (3.2, .34, 2.48, 10.3),
        (6.4, -.08, 2.44, 8.5),
        (8.7, .61, 1.93, 7.8),
        (10.9, .76, 1.27, 4.5),
    ]
    last = None
    for j, (depth, offset, width, height) in enumerate(sections):
        base = origin + v * depth + u * offset
        ridge = base + Z * height
        # The light line is a narrow bevel in the ice, never a lamp.
        face = b.verts([
            base - u * width,
            ridge - u * width - Z * 1.7,
            ridge - u * .64 - Z * .32,
            ridge + u * .23,
            ridge + u * .64 - Z * .14,
            ridge + u * width - Z * 1.34,
            base + u * width,
        ])
        if last is None:
            b.face(face[::-1], ice[2])
        else:
            b.connect(last, face, [ice[i] for i in (1, 2 + j%2, 4, 5 + j%2, 3, 1, 0)])
        last = face
    b.face(last, ice[2])


def island(m, name, seed, slabs, detail=None):
    rng=Random(seed)
    b=Joinery(name,m.c)
    cap=Joinery(name+"Snow",m.c)
    for pos,dims,ink,a,lean in slabs:
        erratic(b,cap,m,rng,pos,dims,ink,a,lean,dims[0]>6.)
    if detail:
        detail(b)
    for j in range(16):
        # Small wave-washed fragments remain close to the boulder.
        q=Vector((16.,16.,0.))+ray(tau*(j+rng.random()*.611)/16)*rng.uniform(11.583,14.)
        r=rng.uniform(.57,1.894)
        erratic(b,cap,m,rng,q,(r,r*.816,r*.78),m.ledge,rng.random()*tau,.064)
        if j%4:
            continue
        root=q-ray(j*tau/16)*1.133
        for i in range(8):
            d=ray(tau*i/8)
            blade(b,root,d*rng.uniform(.916,2.25)+Z*rng.uniform(1.433,3.516),
                  Z.cross(d)*rng.uniform(.203,.367),Z*.684,m.moss[2:5])
    b.finish()
    cap.finish()


def build():
    begin("Northern Minnesota | Glacial erratics")
    m=District(HousePaint())
    m.moss=ramp("Lichen","142620 233720 395730 62742d 8b9238 a6a34d c6bf61 e0cd72",.93)
    gneiss=ramp("Grey gneiss","292938 393749 494b5f 656372 827b85 958b8a b9a995 cfc1ac",.83)
    red=ramp("Feldspar","3d2426 522e30 774744 94534c a86c5d c38d72 d5ad92 e7bfa1",.92)
    slate=ramp("Greenstone","202630 253338 33474b 495a57 63736a 839387 adb297 cfc795",.92)
    island(m,"Island",101,[
        ((15.,16.,0.),(12.382,11.318,11.911),gneiss,.303,.069),
        ((21.,7.,0.),(6.718,4.284,6.913),slate,.374,-.195),
        ((6.62,14.,0.),(5.743,6.712,4.473),m.ledge,.226,.137)])
    island(m,"West",307,[
        ((17.651,17.523,0.),(11.248,10.323,12.221),red,.469,-.142),
        ((8.277,11.631,0.),(5.749,7.972,7.931),gneiss,-.339,.068),
        ((21.728,8.272,0.),(6.124,4.356,3.489),red,.777,.094)])
    island(m,"East",501,[
        ((11.61,16.621,0.),(9.239,12.342,10.471),slate,-.163,.033),
        ((21.724,18.927,0.),(7.824,9.047,8.033),gneiss,.164,.054),
        ((20.137,7.483,0.),(6.671,3.907,5.283),m.ledge,.261,-.077)])
    island(m,"South",877,[
        ((14.677,14.189,0.),(10.948,10.923,8.691),gneiss,-.656,-.237),
        ((20.718,21.811,0.),(8.911,6.862,12.224),m.ledge,-.576,.031),
        ((24.724,10.618,0.),(5.232,5.627,5.641),red,.333,.064)])
    # The trail stones are independent of the lake island silhouettes. A
    # dark red seam on Mille Lacs' east shoulder identifies the Hard Stone.
    ochre=ramp("Sandy quartzite","493531 5f443c 86634a a57e5c c09b70 dcb881 e6ce9a f6e3bb",.88)
    iron=ramp("Banded iron","292335 3d303b 663f3a 8c4734 a9603e cd8364 dba085 ebbea4",.79)
    island(m,"Mille",331,[
        ((14.2,15.4,0.),(14.,13.,15.38),ochre,.412,.127),
        ((22.6,21.6,0.),(6.639,5.699,11.833),red,.412,-.047),
        ((6.677,9.621,0.),(5.118,4.174,3.656),m.ledge,.347,.141)])
    island(m,"Sawtooth",234,[
        ((15.81,17.966,0.),(13.5,10.663,14.554),gneiss,-.374,.019),
        ((12.424,9.974,0.),(10.277,6.276,8.165),slate,-.283,-.037),
        ((24.106,11.173,0.),(4.417,6.269,4.441),m.ledge,-.231,.105)])
    island(m,"Agate",1103,[
        ((12.092,14.186,0.),(11.924,11.712,14.811),red,-.714,.108),
        ((22.956,17.889,0.),(7.494,11.003,9.187),m.ledge,-.51,.037),
        ((21.515,7.689,0.),(7.983,3.955,4.677),slate,.344,-.069)])
    island(m,"Range",516,[
        ((13.778,18.223,0.),(13.02,11.717,16.362),iron,.316,.058),
        ((20.536,11.037,0.),(10.289,8.307,11.342),gneiss,.144,.115),
        ((8.112,11.204,0.),(6.333,7.421,7.839),iron,.061,-.034)])
    island(m,"Granite",172,[
        ((16.417,15.336,0.),(13.831,12.803,13.133),m.ledge,.224,-.113),
        ((6.367,19.648,0.),(4.241,8.312,5.634),red,-.271,.075),
        ((9.652,8.196,0.),(6.777,4.886,3.967),gneiss,.311,-.108)])
    island(m,"Greenstone",587,[
        ((17.277,13.676,0.),(12.992,11.644,11.435),slate,.426,.158),
        ((10.711,19.921,0.),(8.277,9.186,13.421),gneiss,.409,.072),
        ((7.543,9.117,0.),(5.384,4.844,7.417),slate,-.268,-.052)])
    island(m,"Tamarack",718,[
        ((9.32,17.72,0.),(7.68,11.42,14.11),gneiss,-.23,-.08),
        ((22.71,14.43,0.),(7.11,11.77,11.13),slate,-.23,.05),
        ((7.02,8.21,0.),(4.58,4.77,5.67),slate,.24,-.04),
        ((25.67,22.47,0.),(3.97,5.34,4.02),gneiss,-.52,.04)],ice_seam)
    export(MODELS / "northstar_furnishings" / "erratics.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "erratics.blend"),compress=True)


if __name__=="__main__":
    build()
