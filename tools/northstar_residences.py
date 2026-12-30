"""Street front dimensions for the 4 by 4 movement-square houses.

The hinge line is centered 24 source pixels east of the west wall. All summer
planting and winter caps use the same origin as the year-round house.
"""
from math import atan2, hypot

import bpy
from mathutils import Matrix, Vector

from northstar_art import MODELS, SOURCE, begin, export
from northstar_districts import courses, lamp, outline, shopdoor
from northstar_housewares import HousePaint, Z
from northstar_storefronts import Storefront


class Home(Storefront):
    def __init__(self, name, title, *, eave=32., back=59.36, face=12.66, width=64.):
        begin(title)
        super().__init__(HousePaint(), "Dwelling")
        self.filename = name
        self.eave = eave
        self.rect = (3.214, face, width - 3.214, back)
        self.roof = (1.57, 2.47, width - 1.57, back + 3.67)

    def save(self):
        self.finish()
        export(MODELS / "northstar_furnishings" / (self.filename + ".glb"))
        for obj in bpy.context.scene.objects:
            if obj.name == "DwellingSnow":
                obj.hide_set(True)
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / (self.filename + ".blend")), compress=True)

    def entrance(self,x,door,trim):
        """A recessed pair of doors, with the steps centered on the actual warp."""
        b=self.body
        shopdoor(b,self,x,8.62,door,trim,z=1.947,double=True,glass=self.hot)
        b.box(x,10.932,14.917,20.891,4.461,27.651,door[2])
        for i in range(2):
            b.eased((x,5.907+i*1.611,.469+i*.975),(21.672-i*.913,10.229-i*2.631,.966),
                    .427,self.lime[4+i],n=2)
        for side in (-1.,1.):
            lamp(b,self,x+8.22*side,6.554,15.32,self.tin)

    def porch_post(self, x, y, z, paint, stone):
        b = self.body
        rect = (x-2.15, y-2.15, x+2.15, y+2.15)
        courses(b, self, rect, .06, 6.52, stone, row=2.23, step=3.41, seed=round(x))
        outline(b, self.s, rect, 6., 1.17, stone[5], over=.48, r=.254)
        b.eased((x,y,(z+7.)*.5), (2.64,2.64,z-7.), .24, paint[4], n=2)
        for level in (7.88,z-1.1):
            b.eased((x,y,level), (3.37,3.37,1.86), .27, paint[3], n=2)
            b.eased((x,y,level+.72), (4.12,4.12,.74), .17, paint[5], n=2)

    def sloping_hood(self, x, near, far, z, width, rise, roof, trim, bays=8):
        """A little standing-seam porch or dormer cap, pitched to the street."""
        b, s = self.body, self.s
        pitch = Matrix.Rotation(atan2(rise, far-near), 3, 'X')
        normal = pitch @ Z
        mid = Vector((x,(near+far)*.5,z+rise*.5))
        depth = hypot(far-near,rise)
        b.eased(mid,(width,depth,1.54),.26,roof[3],n=2,turn=pitch)
        for i in range(bays+1):
            off = Vector(((i/bays-.5)*(width-.64),0.,0.))
            b.eased(mid+off+normal*.76,(.39,depth,.48),.12,roof[5],n=1,turn=pitch)
        b.eased((x,near,z-.69),(width+.42,1.22,1.36),.24,trim[5],n=2)
        s.eased(mid+normal*1.39,(width-.1,depth-.26,1.63),.58,self.snow[6],n=3,turn=pitch)

    def floorboards(self, left, right, near, far, z=1.82):
        mid = (left+right)*.5
        n = round((right-left)/2.28)
        pitch = (right-left)/n
        self.body.box(mid,(near+far)*.5,z*.45,right-left,far-near,z*.88,self.c.walnut[2])
        for i in range(n):
            x = left+pitch*(i+.5)
            self.body.eased((x,(near+far)*.5,z-.21),(pitch-.043,far-near,.431),
                            .097,self.c.ash[3+(i*5%3)],n=1)
