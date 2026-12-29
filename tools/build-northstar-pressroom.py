"""Town broadsides and the matched hand-fed platen press."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The small hours of the print room")
c=HousePaint()



def sheet(b,x,y,z,ink):
    for i in range(3):
        b.box(x,y,z+.086+i*.163,9.227,9.819,.17,c.paper[3+i],(2-i)*.043)
    z+=.518
    b.box(x,y+3.771,z,7.887,.927,.099,ink[2])
    b.box(x,y+2.853,z,6.855,.206,.099,ink[3])
    b.box(x-1.954,y+.603,z,3.909,3.623,.067,ink[4])
    b.bore((x-1.744,y+.748,z+.033),(x-1.744,y+.748,z+.122),1.188,c.paper[6],14)
    for i in range(6):
        w=3.642-.647*(i%3)
        b.box(x+.478+.5*w,y+2.102-i*.599,z,w,.197,.067,c.sky[2])
    for i in range(4):
        b.box(x-.218,y-1.863-i*.683,z,7.199,.225,.086,c.juniper[2])


def press():
    b=Joinery("press",c)
    b.eased((0,0,.576),(31.641,15.267,1.152),.587,c.iron[2])
    b.eased((0,0,1.246),(31.388,15.478,.439),.218,c.gold[3])
    for s in (-1,1):
        x=s*7.748
        ink=c.juniper if s<0 else c.teal
        b.eased((x,0,3.461),(14.611,14.473,4.024),.682,ink[2])
        b.front((x,-7.088,3.481),(11.753,1.184,3.415),.751,ink[3])
        b.front((x,-7.551,3.481),(9.846,.496,2.173),.428,ink[1])
        b.front((x,-7.787,3.481),(4.157,.298,1.131),.467,c.gold[4])
        b.box(x,-7.923,3.461,2.997,.124,.29,c.walnut[2])
        b.eased((x,0,5.947),(15.021,14.627,1.091),.403,ink[3])
        b.eased((x,0,6.644),(13.889,14.831,.472),.232,c.gold[4])
        for d in (-1,1):
            u=x+6.086*d
            b.eased((u,1.432,12.882),(2.091,7.712,12.191),.587,ink[2])
            b.eased((u,1.291,8.184),(2.721,9.104,3.019),.394,ink[3])
            b.eased((u,1.291,9.537),(2.763,9.131,.477),.163,c.gold[3])
            b.eased((u,-2.447,13.386),(1.394,1.941,9.199),.347,ink[4])
            b.bore((u,-3.402,10.572),(u,-3.402,17.696),.231,c.gold[4],8)
        b.front((x,1.314,18.512),(14.827,9.042,3.341),.751,ink[3])
        b.front((x,-3.388,18.519),(12.829,1.209,2.439),.688,ink[1])
        for i in (-1,0,1):
            b.bore((x+i*4.851,-3.815,18.513),(x+i*4.851,-4.241,18.513),.778,c.gold[3],8)
            b.bore((x+i*4.851,-4.152,18.513),(x+i*4.851,-4.398,18.513),.424,c.gold[5],6)
        b.eased((x,1.352,20.192),(14.968,9.664,.649),.29,c.gold[4])
        b.eased((x,1.312,20.793),(14.47,9.247,.736),.312,ink[3])
        h=9.638 if s==1 else 12.337
        b.eased((x,0,h),(9.738,10.54,1.361),.423,c.iron[3])
        b.eased((x,0,h-.769),(9.532,10.184,.344),.156,c.gold[3])
        b.eased((x,0,h+.789),(9.028,8.189,.662),.298,ink[3])
        b.lathe((x,.587,h+.927),[(0,3.062,ink[2]),(.512,2.792,ink[4]),
                                (.789,1.752,c.gold[4]),(1.208,1.736,c.gold[3]),(1.593,1.317,c.iron[2])])
        sheet(b,x,-1.814,6.881,ink)
        top=24.981 if s==1 else 27.647
        b.bore((x,.587,h+1.891),(x,.587,top),.927,c.iron[4],12)
        for bottom,ceiling in ((h+2.202,17.103),(21.017,top-.677)):
            b.bend([(x+1.019*cos(i*tau/12),.587+1.019*sin(i*tau/12),bottom+i*.09)
                    for i in range(1+int((ceiling-bottom)/.09))],.229,c.iron[6],5)
        b.lathe((x,.587,20.984),[(0,2.371,ink[2]),(.483,2.326,ink[4]),(.821,1.683,c.gold[3]),
                                 (1.269,1.635,c.gold[5])])
        b.lathe((x,.587,top-1.471),[(0,1.306,c.gold[2]),(.361,1.634,c.gold[4]),(1.782,1.614,c.gold[3]),
                                   (2.171,1.191,c.gold[4]),(2.454,.862,c.iron[4])])
        for d in (-1,1):
            v=ray(s*.496)*d
            b.lathe((x,.587,top-.344),[(0,.429,c.iron[3]),(4.797,.436,c.iron[4]),
                                        (4.941,.714,c.gold[4]),(5.272,.709,c.gold[4]),(5.591,1.036,c.walnut[4]),
                                        (6.478,1.089,c.walnut[5]),(6.847,.646,c.walnut[4])],12,v)
    b.finish()



def delivery():
    b=Joinery("Feed",c)
    b.eased((0,.113,.511),(31.406,15.461,1.022),.365,c.iron[2])
    for s in (-1,1):
        x=s*7.748
        col=c.juniper if s<0 else c.teal
        b.eased((x,.021,2.764),(14.688,14.79,4.063),.619,col[3])
        b.drawer(x,-7.072,2.817,12.861,3.073,c.walnut,2)
        for d in (-1,1):
            b.eased((x+d*6.287,.207,5.41),(1.631,15.074,2.181),.322,col[4])
            b.box(x+d*6.287,.293,6.528,.757,14.994,.346,c.gold[3])
        for i in range(6):
            y=-5.57+i*2.237
            b.bore((x-6.387,y,5.661),(x+6.387,y,5.661),.997,c.iron[4+i%2],12)
        if s<0:
            sheet(b,x,0,6.631,col)
    b.finish()


def desk():
    b=Joinery("PressTable",c)
    for z,w,d,h,col in [(.719,30.289,25.211,1.438,c.walnut[2]),(1.644,30.527,25.801,.523,c.gold[3]),
                        (5.237,29.891,24.016,6.846,c.walnut[3]),(8.877,30.447,25.412,.452,c.walnut[4]),
                        (9.627,31.654,26.873,1.256,c.ash[4])]:
        b.eased((0,0,z),(w,d,h),.424,col,n=2)
    for s in (-1,1):
        x=7.019*s
        for z in (3.572,6.958):
            b.drawer(x,-12.243,z,13.376,3.253,c.walnut,2)
        for y in (-11.911,11.911):
            b.eased((14.337*s,y,5.123),(1.344,1.664,6.739),.291,c.ash[3])
            b.bore((14.337*s,y,10.213),(14.337*s,y,10.34),.418,c.gold[3],8)
        b.box(0,s*11.73,10.264,26.721,.236,.128,c.oak[6])
    b.finish()


def archives():
    b=Joinery("Archives",c)
    for s in (-1,1):
        x=7.223*s
        b.eased((x,1.249,5.437),(14.14,19.158,10.874),.379,c.walnut[2])
        b.eased((x,1.189,11.113),(14.324,19.217,.892),.339,c.ash[4])
        for j in range(3):
            z=2.129+j*3.355
            b.drawer(x,-8.539,z,13.129,3.241,c.ash,2)
            b.front((x,-9.026,z),(4.064,.342,1.872),.186,c.gold[4])
            b.box(x,-9.261,z,3.462,.152,1.312,c.paper[3])
            b.box(x,-9.387,z,2.361,.198,.38,c.sky[1])
        for j in range(2):
            b.folio((x+s*.427*j,.32+.577*j,11.548+1.613*j),10.193,12.789,1.619,
                    c.red if s<0 else c.juniper,j*.063)
    b.finish()


def rollers():
    b=Joinery("Colour",c)
    for i,ink in enumerate((c.teal,c.red,c.sun)):
        b.lathe((4.541*i-4.541,0,0),[(0,1.947,c.iron[2]),(.247,2.038,c.iron[5]),(.71,1.926,ink[3]),
                                     (1.131,1.912,ink[3]),(1.291,2.028,c.iron[4]),(1.363,1.832,c.iron[6]),
                                     (1.353,1.716,ink[2]),(.948,1.674,ink[4])])
    b.bore((-4.694,4.575,1.171),(4.694,4.575,1.171),1.171,c.iron[2],16)
    b.bore((-5.453,4.575,1.171),(5.453,4.575,1.171),.546,c.gold[4],10)
    b.bend([(-5.31,4.575,1.171),(-5.31,6.579,1.171),(-3.144,7.194,1.171),
            (3.144,7.194,1.171),(5.31,6.579,1.171),(5.31,4.575,1.171)],.274,c.iron[3])
    b.lathe((0,7.04,1.171),[(0,.698,c.iron[2]),(.851,.745,c.gold[3]),(1.151,.71,c.walnut[4]),
                             (3.523,1.019,c.walnut[5]),(4.304,.684,c.walnut[4])],12,Y)
    b.finish()


press()
delivery()
desk()
archives()
rollers()
export(MODELS/"northstar_furnishings"/"pressroom.glb")
items=[("press",-16,8,0),("Feed",-16,-8,0),("PressTable",16,0,0),("Archives",16,0,10.255)]
room_studio(scene,source,studio,c,"pressroom",items,camera=(19,-97,74),focus=(0,-.591,10.667),
            lens=52,wall=46,depth=57,back=18,width=1460,height=912)
