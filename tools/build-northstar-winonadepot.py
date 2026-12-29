"""Winona Station at scale with the platform, passenger wing and Last Post."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • Winona")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


from northstar_art import ramp
from northstar_rail import platform_set, winged_inlay


pose,lamps,refs,b=platform_set(c,"WINONA",10,144)
refs["callcounter"]="Bell"
refs["headhouse"]="Tunnel Glass Return Porch Sidelight"
for s in (-1,1):
    x=160+128*s
    pose.append(("Tunnel",x,-80,0,-s*pi/2))
    for y in (112,144,176,208,240):
        pose.append(("Glass",x,-y,0,-s*pi/2))
    x=176+16*s
    pose.append(("Porch",x,-272,0,-s*pi/2))
    pose.append(("Sidelight",x+s*3.25,-284,0))
    lamps.append((x+s*2,-284,18,1521))
for x in range(48,288,32):
    if x!=176:
        pose.append(("Return",x,-256,0,pi))
for x in range(40,288,16):
    if x==168:
        pose.append(("Scanner",x,-144,0))
    elif x!=184:
        pose.append(("Rail",x,-152,0))
stone=ramp("Winona limestone","735040 a07158 b68c6a c79971 caa384 d1a987 d8af8b",.732)
for j in range(16):
    z=160+j*8
    x0=32 if j<12 else 160
    x1=288 if j<12 else 192
    b.box((x0+x1)*.5,-z-4,-1.627,x1-x0,8,3.12,stone[1])
    for x in range(x0-8*(j%2),x1,16):
        left=max(x,x0)
        right=min(x+16,x1)
        b.box((left+right)*.5,-z-4,-.16,right-left-.534,7.445,.32,stone[3+(j+x//16+j*x)%4])
winged_inlay(b,176,-232,c)
b.eased((176,-279.917,.021),(31.713,12.916,.13),.776,t[3])
for y in (-284,-276):
    b.box(176,y,.112,30.144,.701,.067,a[4])
b.finish()
pose.extend([("Cloakroom",48,-168,0),("Stops",72,-168,0),("IceLog",88,-168,0),
             ("Post",112,-168,0),("Envelope",112,-168,0),("Paddle",224,-206.71,0),
             ("Iris4",264,-176,0),("Iris4",264,-208,0),("Bell",272,-240,0,-pi/2)])
pose.extend(("Seat",x,-200,0) for x in (200,216,232,248))
pose.extend((name,48,-168,0) for name in ("SmallDial","ShortHands"))
studio_view(scene,source,studio,c,"winonadepot",pose,(246,-513,318),(160,-146,13),
            lens=40,width=1968,height=1256,samples=20,references=refs,ground=False,lamps=lamps)
