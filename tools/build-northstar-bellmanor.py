"""Duluth's abandoned manor, assembled at the exact 224 by 128 source scale."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • the manor above the ore ship")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_gothic import Stone, arch_points, lancet, leaves, stonework
from northstar_navigation import rotate
from northstar_yard import exhibit


m=Stone(c)
stone=m.mauve
trim=m.trim
green=m.green
slate=m.slate
snow=m.snow



# These casts use one mesh. The bases sit on the two stone consoles
# and on the little garden plinth behind the eastern flower boxes.
ledges=[(54.59,8.124,82.81,.337),(146.,13.54,108.123,-.26),(200.614,8.166,8.754,-.414)]
parts={"gables":[("Gallery",0,0,0),("GallerySnow",0,0,0)],
       "turret":[("Spires",0,0,0),("SpiresSnow",0,0,0)],
       "quatrefoil":[("Organ",0,0,0),("OrganSnow",0,0,0)],
       "finials":[(part,*at) for at in ledges for part in ("OwletchFinial","FinialSnow")]}
exhibit(scene,source,studio,c,"bellmanor",camera=(-21,-331,151),focus=(112,52,60),
        snow_camera=(242,-315,226),references=parts,width=1580,height=1128,lens=51,samples=19)
