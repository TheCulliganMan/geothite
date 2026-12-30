"""Mill District flour house, undershot paddle wheel and limestone race."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_housewares import Joinery, Y
from northstar_navigation import panes


def power(m):
    b,c=m.b,m.c
    # The wheel shares its axis with the in-game material clock.
    spin=Joinery("WaterWheel",c)
    for y in (5.13,13.571):
        spin.hoop((30.,y,22.),18.376,1.682,c.oak[2],axis=Y,n=60,sides=8)
        spin.hoop((30.,y-.782,22.),18.565,.752,c.oak[5],axis=Y,n=60,sides=6)
        spin.hoop((30.,y-.026,22.),19.743,.461,m.jet[4],axis=Y,n=60,sides=6)
        for j in range(12):
            a=j*tau/12
            x,z=cos(a),sin(a)
            spin.bore((30.+2.6*x,y,22.+2.6*z),(30.+18.66*x,y,22.+18.66*z),
                      1.485,c.oak[3+j%2],6,.971)
            spin.bore((30.+16.962*x,y,22.+16.962*z),
                      (30.+16.962*x,y-1.716,22.+16.962*z),.584,c.gold[5],7)
    for j in range(24):
        a=j*tau/24
        x,z=cos(a),sin(a)
        u,v=30.+15.735*x+1.959*z,22.+15.735*z-1.959*x
        p,q=30.+20.574*x,22.+20.574*z
        spin.prism([(u,5.584,v),(p,5.584,q),(p,13.231,q),(u,13.231,v)],
                   (-.665*z,0,.665*x),c.oak[3+j%3])
        spin.bore((p,5.154,q),(p,13.766,q),.453,m.jet[3],6)
    spin.lathe((30.,15.218,22.),[(0,3.047,m.jet[2]),(8.956,3.047,c.oak[2]),
              (9.211,4.917,c.oak[4]),(11.838,4.917,m.jet[2]),
              (12.172,4.388,c.gold[3]),(12.585,3.891,c.gold[6]),
              (12.921,3.634,c.gold[3]),(13.161,2.074,m.jet[3]),
              (14.162,2.074,c.gold[5])],12,-Y)
    spin.finish()
    b.bore((30.,19.886,22.),(30.,14.916,22.),3.124,m.jet[1],12)
    b.box(30.,10.214,.785,50.71,16.648,1.571,m.glaze[4])
    for dx in range(12):
        x=6.697+4.247*dx
        b.bore((x,3.048,1.279),(x,4.712+dx%3,1.41),.58,m.glaze[6+dx%2],7)
        b.eased((x,1.38,1.238),(4.214,2.644,2.452),.336,m.ledge[3+dx%2])
    for x in (4.145,55.855):
        b.eased((x,9.976,2.324),(3.568,19.686,4.623),.429,m.ledge[3])
        b.eased((x,9.976,4.868),(4.268,19.899,1.438),.356,m.lime[5])


def flour():
    m=Lot("flourmill","The stone dresser's wheel",96,128,72,town="Minneapolis")
    b,c,s=m.b,m.c,m.cap
    rect=(4.065,18.682,91.935,122.628)
    m.shell(rect,68.444,m.brick,trim=m.lime,step=8.044,row=3.591)
    m.returns(rect,[7.348,29.981,49.684],m.jet,spacing=20.173,w=11.096,h=14.657)
    for z in (25.078,45.148,65.217):
        outline(b,s,rect,z,1.867,m.lime[4],over=1.184)
    for k in range(6):
        x=5.478+17.014*k
        b.box(x,18.145,45.234,3.212,2.787,37.461,m.brick[2])
        for z in (27.259,47.661,63.264):
            b.eased((x,17.427,z),(4.562,3.114,2.137),.28,m.lime[4])
        if k==5:
            continue
        for i,z in enumerate((28.023,48.682)):
            u=x+8.507
            panes(b,u,18.218,z,10.433,13.714,m.jet,(k+3*i)%5==1,True)
            b.eased((u,16.821,z-.184),(12.497,3.453,1.22),.23,m.lime[5])
    for x in (6.,54.,89.711):
        b.eased((x,17.127,12.255),(4.,4.,24.496),.342,m.brick[2])
        b.eased((x,16.662,2.677),(5.261,4.477,5.237),.36,m.ledge[3])
    for i in range(7):
        x=10.851+6.383*i
        b.box(x,18.349,12.244,5.321,1.835,19.652,m.jet[2])
        b.box(x,17.334,12.226,4.412,.462,18.676,m.glaze[2+i%2])
    m.door_at(15.5,paint=m.sage,trim=m.lime,double=True,glass=m.warm)
    for x in (59.31,84.69):
        lamp(b,m,x,16.033,18.106,m.jet)
    b.eased((72.,12.718,23.568),(29.351,10.613,1.925),.413,m.sage[3])
    s.eased((72.,12.718,24.646),(29.44,10.714,1.733),.58,m.snow[5])
    power(m)
    m.cornice(rect,68.017,m.jet)
    m.hip((1.873,15.246,94.127,125.342),70.14,14.369,m.glaze,
          trim=m.jet,ridge=(.083,.559),seams=6.17)
    # Glazed ridge lantern and turned copper ridge cap.
    b.eased((48.,69.977,84.833),(14.681,68.583,6.818),.29,m.jet[3])
    for i in range(13):
        for x in (40.496,55.504):
            b.box(x,39.143+5.067*i,85.332,.722,4.066,3.71,m.pane[3+i%2])
    m.hip((38.753,34.332,57.247,105.962),88.236,4.143,m.sage,trim=m.jet,
          ridge=(.07,.81),seams=4.318)
    m.stack(14.299,89.16,70.364,98.535,r=4.056)
    b.relief([(26.,67.),(70.,67.),(70.,79.),(48.,86.459),(26.,79.)],
             33.,15.921,m.brick[3])
    for x in (25.,71.):
        b.bore((x,16.867,79.626),(48.,16.867,87.159),1.22,m.sage[4],7)
        s.bore((x,16.867,80.748),(48.,16.867,88.281),1.011,m.snow[5],8)
    nameboard(b,m,"FLOUR",48.,15.615,74.562,1.592,c.plum[2])
    m.finish()


flour()
