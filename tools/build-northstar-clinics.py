"""Author a clinic lot by city, e.g. blender -b -P tools/build-northstar-clinics.py -- winona."""
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export
from northstar_storefronts import Clinic
from northstar_housewares import HousePaint
from northstar_yard import exhibit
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
# Frame the original lot, including its highest roof fitting, from both sides.
tall=city in ("stpaul","stcloud","east","mill","ely","rapids","falls","bemidji")
camera=(83.,-119.,77.)
snow_camera=(-43.,-118.,91.) if tall else (-38.,-104.,88.)
focus=(32.,25.,28.72 if tall else 25.024)
lens=54 if tall else 57
if city in ("rapids","falls"):
    focus=(32.,25.,33.67)
    lens=47
elif city in ("stcloud","east"):
    lens=51
elif city=="leech":
    focus=(32.,19.,18.346)
elif city=="breakwater":
    focus=(48.,26.,32.726)
    camera=(107.,-146.,85.)
    snow_camera=(-26.,-136.,93.)
    lens=51
exhibit(scene,source,studio,c,name,camera=camera,focus=focus,
        width=1192,height=957,lens=lens,samples=14,snow_camera=snow_camera,
        summer_only=("Garden",))
