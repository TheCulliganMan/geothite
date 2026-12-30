"""Export the six playable workshop interiors. No studio or preview scene."""

from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

import bpy

from northstar_art import MODELS, SOURCE, begin, export
from northstar_housewares import HousePaint, Y
from northstar_millwork import bottle, hoist, pit_lamp
from northstar_shop_trim import hutch, star, wainscot, worktop
from northstar_workshop_exhibits import display
from northstar_workshop_windows import view
from northstar_workbenches import (
    apple, basket, bell, chimes, flour_map, gear, lamp_test, loop,
    millstone, pop, press, splice,
)


def sack(b,x,y,z,s):
    c=b.c
    b.lathe((x,y,z),[(0.,.79*s,c.wool[2]),(.314*s,s,c.wool[3]),
         (1.491*s,.836*s,c.wool[4]),(1.889*s,.31*s,c.wool[3]),
         (2.229*s,.621*s,c.wool[5]),(2.169*s,.37*s,c.walnut[2])],10,smooth=False)
    b.hoop((x,y,z+s*1.896),.347*s,.138*s,c.red[4],n=11,sides=5)
    b.bore((x,y-.938*s,z+.923*s),(x,y-s,z+.923*s),.491*s,c.juniper[3],9)


def provisions(b,kind,tools):
    c=b.c
    if tools:
        for j in range(6):
            b.book((5.347+j*2.453,19.731,13.634),(2.167,7.118,7.434+j%2),
                   (c.juniper,c.red,c.ash,c.iris)[j%4],-.17 if j==5 else 0.)
        b.folio((24.119,19.834,13.634),8.373,7.274,1.573,c.sky,.15)
        b.folio((24.119,19.834,15.211),8.373,7.274,1.273,c.red,-.11)
    if kind=="fizzroom":
        for i in range(7):
            bottle(b,5.43+3.511*i,17.,23.71,1.341,(i%2==0)==tools,9)
            if not tools:
                bottle(b,5.43+3.511*i,17.,13.693,1.416,i%3==0,9)
        for i in range(3):
            bottle(b,8.61+3.287*i,7.327,12.497,1.306,tools,9)
        b.folio((22.896,7.446,12.498),9.972,6.983,1.543,c.red,.18)
    elif kind=="flameroom":
        if tools:
            for x in (8.,24.):
                pit_lamp(b,x,18.072,23.703,.654,x==8.)
            b.front((16.,18.,28.21),(8.142,1.329,8.227),.857,c.iris[1])
            star(b,16.,17.233,28.21,3.784,c.lit)
        else:
            for iz,z in enumerate((13.687,23.693)):
                for j in range(5):
                    pit_lamp(b,5.927+j*5.067,17.562,z,.641,(j+iz)%4==0)
        pit_lamp(b,8.977 if tools else 22.132,7.,12.498,1.147,not tools)
        b.folio((21.36 if tools else 10.45,6.817,12.498),11.116,7.143,1.752,c.ash,.197)
    elif kind=="dressingfloor":
        for x in (7.86,16.,24.14):
            sack(b,x,18.827,23.741,3.417)
            if not tools:
                sack(b,x,18.827,13.681,3.349)
        sack(b,9.347,7.269,12.498,4.873)
        b.folio((21.789,7.469,12.498),11.383,8.145,1.539,c.juniper,-.161)
    elif kind=="splicebench":
        for i,x in enumerate((7.956,16.,24.044)):
            hoist(b,x,18.916,28.161,1.223)
            if not tools:
                loop(b,x,17.223,18.047,3.36,c.oak[4+i%2],.497,4,Y)
        loop(b,9.69,7.628,13.241,4.692,c.wool[4],.73,5)
        loop(b,21.66,7.628,13.241,4.697,c.oak[4],.686,4)
        b.bend([(23.,3.,16.),(26.,3.,15.6),(28.,5.,14.),(28.,11.,13.027)],
               .534,c.oak[5],6)
    elif kind=="goingtrain":
        for i,x in enumerate((7.918,16.,24.082)):
            gear(b,x,16.,28.23,3.373,12,c.gold if i%2==0 else c.iron)
            if not tools:
                bell(b,x,17.98,13.667,3.567)
        bell(b,9.321,7.538,12.476,4.936)
        b.folio((21.751,7.332,12.493),10.671,7.763,1.531,c.iris,-.143)
    elif kind=="ciderpress":
        for i in range(6):
            bottle(b,6.124+3.934*i,18.521,23.76,1.43,True,9)
        if not tools:
            for x in (7.834,16.,24.166):
                basket(b,x,18.122,13.66,3.693)
        for i in range(2):
            basket(b,9.421+12.171*i,7.513,12.512,5.431)
        apple(b,15.634,4.243,13.887,1.483,True)
    b.finish()


def build(kind,title,craft):
    begin(title)
    c=HousePaint()
    display(c,kind)
    view(c,kind)
    wainscot(c,kind)
    for tools in (False,True):
        provisions(hutch(c,kind,tools),kind,tools)
    b=worktop(c,kind)
    craft(b)
    b.finish()
    if kind=="dressingfloor":
        b=worktop(c,kind,stone=True)
        millstone(b)
        b.finish()
    export(MODELS/"northstar_furnishings"/(kind+".glb"))
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/(kind+".blend")),compress=True)


ROOMS=[
    ("fizzroom","Edie and Kit | The last bubble",pop),
    ("flameroom","Nell and Ari | Under the lamp",lamp_test),
    ("dressingfloor","Bea and Sol | A fistful of flour",flour_map),
    ("splicebench","Min and Len | The lesson",splice),
    ("goingtrain","Gus and Vee | Winding the chimes",chimes),
    ("ciderpress","Lou and Al | A second pressing",press),
]
for recipe in ROOMS:
    build(*recipe)
