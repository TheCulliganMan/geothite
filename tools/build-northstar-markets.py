"""Author a trading house, e.g. blender -b -P tools/build-northstar-markets.py -- mankato."""
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export
from northstar_housewares import HousePaint
from northstar_market import Market, display
from northstar_townclock import set_time
from northstar_yard import exhibit
import northstar_market_lake as lakes
import northstar_market_north as north
import northstar_market_town as town
import northstar_market_river as river

LOTS={
    "marais":("Grand Marais",lakes.marais,("Preserves","Bread")),
    "duluth":("Duluth",lakes.duluth,("Lantern","Letters")),
    "detroit":("Detroit Lakes",lakes.detroit,("Pack","Flasks")),
    "brainerd":("Brainerd",lakes.brainerd,("Flasks","Chest")),
    "falls":("International Falls",north.falls,("Rolls","Flasks")),
    "rapids":("Grand Rapids",north.rapids,("Pack","Lantern")),
    "ely":("Ely",north.ely,("Rolls","Pack")),
    "bemidji":("Bemidji",north.bemidji,("Lantern","Pack")),
    "stpaul":("St Paul",town.stpaul,("Chest","Letters")),
    "minneapolis":("Minneapolis",town.minneapolis,("mplsMist","mplsBallPair")),
    "stcloud":("St Cloud",river.stcloud,("Letters","Preserves")),
    "rochester":("Rochester",river.rochester,("Flasks","Preserves")),
    "moorhead":("Moorhead",river.moorhead,("Harvest","Flowers")),
    "mankato":("Mankato",river.mankato,("Bread","Harvest")),
}
city=sys.argv[sys.argv.index("--")+1]
name=city+"mart"
title,architecture,stock=LOTS[city]
scene,source,studio=begin(title+" • Mart")
c=HousePaint()
m=Market(c)
architecture(m)
m.finish()
export(MODELS/"northstar_furnishings"/(name+".glb"))
if m.dial:
    set_time(c,*m.dial,10,13)
tall=city in ("detroit","stcloud","rapids","falls","stpaul","duluth","ely","bemidji","minneapolis")
focus=(32.,24.,30.645 if tall else 24.34)
camera=(86.,-118.,78.)
snow_camera=(-41.,-115.,88.)
lens=51 if tall else 56
if city in ("moorhead","stpaul","falls","duluth"):
    focus=(32.,22.,40.187)
    lens=41
    if city in ("stpaul","falls"):
        focus=(32.,22.,43.)
        lens=39
exhibit(scene,source,studio,c,name,camera=camera,focus=focus,lens=lens,
        width=1096,height=884,samples=15,snow_camera=snow_camera,
        summer_only=("Garden",),references=display(stock))
