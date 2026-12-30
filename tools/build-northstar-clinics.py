"""Author a clinic lot by city, e.g. blender -b -P tools/build-northstar-clinics.py -- winona."""
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
import bpy

from northstar_art import MODELS, SOURCE, begin, export
from northstar_storefronts import Clinic
from northstar_housewares import HousePaint
import northstar_clinic_styles as shore
import northstar_clinic_city as urban
import northstar_clinic_north as north
import northstar_clinic_branches as branches

LOTS={
    "breakwater":("Duluth Field Station",branches.breakwater),
    "mill":("Minneapolis Mill District",branches.mill),
    "east":("St Paul East Side",branches.east),
    "falls":("International Falls",north.falls),
    "rapids":("Grand Rapids",north.rapids),
    "ely":("Ely",north.ely),
    "bemidji":("Bemidji",north.bemidji),
    "leech":("Leech Lake",north.leech),
    "rochester":("Rochester",urban.rochester),
    "mankato":("Mankato",urban.mankato),
    "stcloud":("St Cloud",urban.stcloud),
    "moorhead":("Moorhead",urban.moorhead),
    "minneapolis":("Minneapolis",urban.minneapolis),
    "stpaul":("St Paul",urban.stpaul),
    "duluth":("Duluth",shore.duluth),
    "marais":("Grand Marais",shore.marais),
    "split":("Split Rock",shore.split),
    "detroit":("Detroit Lakes",shore.detroit),
    "brainerd":("Brainerd",shore.brainerd),
    "winona":("Winona",shore.winona),
}
city=sys.argv[sys.argv.index("--")+1]
name=city+"clinic"
title,architecture=LOTS[city]
scene,source,studio=begin(title+" • Clinic")
c=HousePaint()
m=Clinic(c)
architecture(m)
m.finish()
export(MODELS/"northstar_furnishings"/(name+".glb"))
for part in source.objects:
    part.hide_viewport=part.name.endswith("Snow")
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/(name+".blend")),compress=True)
