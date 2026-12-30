"""Split gneiss, pink feldspar and glacial scars on the four native erratics."""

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


def island(m, name, seed, slabs):
    rng=Random(seed)
    b=Joinery(name,m.c)
    cap=Joinery(name+"Snow",m.c)
    for pos,dims,ink,a,lean in slabs:
        erratic(b,cap,m,rng,pos,dims,ink,a,lean,dims[0]>6.)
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
    begin("Itasca and Leech Lake | Glacial erratics")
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
    export(MODELS / "northstar_furnishings" / "erratics.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "erratics.blend"),compress=True)


if __name__=="__main__":
    build()
