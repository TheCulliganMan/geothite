"""Assembly for the complete ore carrier. The game instantiates the same linked pieces."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North Bell • Duluth harbor")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_navigation import rotate
from northstar_shipyard import (CTR, DECK, STATIONS, Laker, bollard, cable, deck, half, letter_band,
                                life_ring, plate_frame, plate_point, porthole, rail)
from northstar_yard import exhibit


m=Laker(c)
red=m.paint
cream=m.enamel
blue=m.iron
ice=m.snow
brass=c.gold
spar=m.spar



# The west end of the pier extends eight movement squares past the stern.
libraries={
    "oreboat":[("Shell",0,0,0),("ShellSnow",0,0,0)],
    "deckhouse":[("Houses",0,0,0),("HousesSnow",0,0,0),("Pennant",0,0,0)],
    "deckgear":[("Unloader",0,0,0),("UnloaderSnow",0,0,0)],
    "boatworks":[("Pier",-32,-16,0),("PierSnow",-32,-16,0)],
}
exhibit(scene,source,studio,c,"northbell",camera=(-64,-592,364),focus=(157,40,33),
        snow_camera=(465,-636,417),water=(-1.947,m.lake[2]),
        width=1760,height=940,lens=39.5,samples=19,references=libraries)
