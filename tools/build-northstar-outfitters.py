"""Author a shop on the Duluth hillside or harbor. Pass -- hillgear, lakegear, dockgoods or pointshop."""
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export
from northstar_housewares import HousePaint
from northstar_market import Market
from northstar_yard import exhibit
import northstar_bluff_stores as bluff
import northstar_shore_stores as harbor


name=sys.argv[sys.argv.index("--")+1]
lots={
    "hillgear":("Hill supplies",bluff.hillgear,"storeRolls","storeLantern"),
    "lakegear":("Lake outfitter",bluff.lakegear,"storePack","storeFlasks"),
    "dockgoods":("Dock supplies",harbor.dockgoods,"storeFlasks","storeLantern"),
    "pointshop":("Point outfitter",harbor.pointshop,"storeLantern","storePack"),
}
title,architecture,left,right=lots[name]
scene,source,studio=begin("Duluth • "+title)
c=HousePaint()
m=Market(c)
m.rect=(3.491,15.646,92.509,59.792)
architecture(m)
m.finish()
export(MODELS/"northstar_furnishings"/(name+".glb"))
goods=[(left,66.863,8.276,5.431,-.114,.857),(right,79.285,8.393,5.431,.163,.816)]
exhibit(scene,source,studio,c,name,camera=(112.,-154.,87.),focus=(48.,27.,29.489),
        lens=51,snow_camera=(-28.,-144.,94.),width=1144,height=858,samples=16,
        summer_only=("Garden",),references={"drygoods":goods})
