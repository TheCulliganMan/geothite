"""Bluff, Iron Range and North Shore steps. Positive Y leads up the flight."""
from math import tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, preview, reference_meshes
from northstar_karst import Z, RockPaint, crag

scene,source,studio = begin("Northstar · trail steps")
rng = Random(8384)
c = RockPaint()
# One unit deep and one high, spanning a two-cell path. The rim is exactly
# at the origin in elevation. Fitting changes the rise and run independently.
def cut(b,x,w,ink,top):
    edge = min(w*.102,.053)
    left = x+edge
    right = x+w-edge
    depth = -.492
    plan = [(left,depth),(left+.228*w,depth+rng.uniform(.004,.039)),
            (right-.186*w,depth-.006),(right,depth),(x+w,depth+.112),
            (x+w,.458),(right,.5),(left,.5),(x,.401),(x,depth+.123)]
    def ring(f,z):
        p = Vector((x+w*.5,0,0))
        return b.verts([p+(Vector((u,v,0))-p)*f+Z*z for u,v in plan])
    foot = ring(.991,-1.022)
    centre = ring(1.,-.336)
    lip = ring(1.007,-.102)
    cap = ring(.912,.0)
    b.face(foot[::-1],ink[0])
    b.connect(foot,centre,ink[2])
    b.connect(centre,lip,ink[3])
    b.connect(lip,cap,[ink[4+rng.randrange(3)] for a in cap])
    b.face(cap,ink[top])
    for i in range(5):
        u = rng.uniform(left,right)
        dx = min(rng.uniform(.016,.064),.46*(right-u))
        h = -.821+rng.random()*.431
        b.panel([(u-dx*.59,-.497,h),(u,-.503,h-.059),
                 (u+dx,-.5,h+.006),(u+.44*dx,-.5,h+.027)],ink[3+i%2])


def tread(name,material,alternate,joint):
    b = Work(name)
    # Broken bedding, backed with darker mortar to seat the noses.
    b.box(0,.031,-.547,1.987,.846,.898,material[1])
    for i,(l,r) in enumerate(zip(joint,joint[1:])):
        paint = material if i%2==0 else alternate
        cut(b,l+.009,r-l-.018,paint,4+i%2)
    b.finish()


def sleeper():
    b = Work("Sleeper")
    b.box(0.,.02,-.564,1.976,.954,.842,c.iron[2])
    b.box(0.,-.375,-.474,1.98,.17,.886,c.wood[2])
    for j in range(2):
        y = (j-.5)*.5
        b.box(0.,y,-.168,1.981,.483,.336,c.wood[4+j])
        for i in range(3):
            x = rng.uniform(-.7,.7)
            b.box(x,y+(i-1)*.106,.004,rng.uniform(.112,.428),
                  .012,.008,c.wood[3+j])
    for sign in [-1,1]:
        x = .771*sign
        b.box(x,-.468,-.396,.138,.077,.71,c.steel[2])
        for z in [-.148,-.529]:
            b.bore((x,-.478,z),(x,-.533,z),.054,c.gold[3],6,.041)
        for y in [-.26,.26]:
            b.bore((x,y,0.),(x,y,.019),.049,c.steel[2],6)
    b.finish(.014)


def stanchion(grid):
    b = Work("Standard" if grid else "OakPost")
    mat = c.steel if grid else c.wood
    if grid:
        b.bore((0,0,-.072),(0,0,1.304),.064,mat[3],8)
    else:
        b.box(0.,0.,.605,.144,.144,1.38,mat[4])
        for j in range(3):
            b.box((j-1)*.037,-.071,.644,.014,.006,.84,mat[3+j%2])
    for z,r,h,ink in [(.056,.13,.142,c.steel[2]),(.15,.097,.042,c.gold[3]),
                      (1.142,.093,.038,c.steel[1]),(1.296,.105,.144,c.steel[2]),
                      (1.378,.113,.04,c.gold[4])]:
        b.bore((0,0,z-h*.5),(0,0,z+h*.5),r,ink,8)
    b.bore((0,0,1.395),(0,0,1.441),.091,c.gold[3] if grid else mat[3],8,.039)
    for sign in (-1,1):
        b.bore((0,0,.07),(0,.138*sign,.07),.023,c.gold[4],6)
    b.finish()


def rail(name,material,diameter):
    b = Work(name)
    # Unit-length handrail running up local Z, centered exactly at the joint.
    b.bore((0,0,-.5),(0,0,.5),diameter*.5,material[3],10)
    b.bore((0,0,-.463),(0,0,-.443),diameter*.57,c.gold[2],10)
    b.bore((0,0,.443),(0,0,.463),diameter*.57,c.gold[2],10)
    b.finish()


def study():
    source.hide_render = True
    source.hide_viewport = True
    refs = reference_meshes("strata",["LimestoneBench","JasperFold","SplitBasalt"])
    refs.update(reference_meshes("trail-plants",["Fiddlehead","Lupine","Columbine","Switchgrass"]))
    refs.update(reference_meshes("windfall",["ForestCap","WhiteSpruce"]))
    def instance(name,p,scale=1.,yaw=0.):
        o = bpy.data.objects.new(name,refs[name]) if name in refs else source.objects[name].copy()
        studio.objects.link(o)
        o.location = p
        o.scale = (scale,)*3 if type(scale) is float else scale
        o.rotation_euler.z = yaw
        return o

    path = Work("Outcrops")
    path.box(0,0,-.15,80.,80.,.285,c.bluff[2])
    for n,(x,rock,ink,step) in enumerate([(-3.352,"LimestoneBench",c.bluff,"Buff"),
             (0.,"JasperFold",c.iron,"Sleeper"),(3.352,"SplitBasalt",c.slate,"Trap")]):
        h = (1.481,1.991,1.689)[n]
        length = (2.312,2.568,2.127)[n]
        count = (6,8,7)[n]
        d = length/count
        path.box(x,4.5,h*.5,3.352,9.-length,h,ink[4])
        for j in range(count):
            y = -.5*length+(j+.5)*d
            top = h*(j+1)/count
            course = step+"Inset" if j%2 and n!=1 else step
            instance(course,(x,y,top),(1.,d,h/count))
            path.box(x,y,(top-h/count)*.5-.06,1.947,d+.007,max(.015,top-h/count+.11),ink[1])
        for sign in (-1,1):
            p = Vector((x+.859*sign,d*.5-.5*length,h/count))
            q = Vector((x+.859*sign,-d*.5+.5*length,h))
            for a in [p,q]:
                instance("Standard" if n else "OakPost",a)
            for height in ([.64,1.276] if n else [1.276]):
                rail = instance(("Grip" if height>1 else "Bar") if n else "OakGrip",
                                (p+q)*.5+Z*height,(1.,1.,(q-p).length))
                rail.rotation_euler = (q-p).to_track_quat("Z","X").to_euler()
            for j in range(4):
                y = -1.1+j*.88
                r = (y+1.95)*.32
                crag(path,rng,(x+sign*1.64,y,-.08),(.581,.701,r*h+.153),ink,
                     rng.uniform(-.23,.24),8,(-.024,.19))
                instance(rock,(x+sign*rng.uniform(1.61,1.73),y,r*h-.231),.506,.36*j)
            for j in range(17):
                pos = (x+sign*rng.uniform(1.092,1.934),rng.uniform(-2.87,-1.14),.007)
                instance(rng.choice(["ForestCap","Lupine","Columbine","Switchgrass","Fiddlehead"]),
                         pos,rng.uniform(.217,.699),j*1.311)
        for j in range(13):
            u = x+rng.uniform(-1.48,1.48)
            v = rng.uniform(1.991,5.5)
            if v>3.1 or abs(u-x)>1.31:
                instance("WhiteSpruce",(u,v,h-.217),rng.uniform(.473,2.3),u*2.7)
        for j in range(231):
            u = x+rng.uniform(-1.69,1.69)
            v = rng.uniform(-4.24,-1.072)
            radius = rng.uniform(.04,.211)
            crag(path,rng,(u,v,-.058),(radius,radius*.863,rng.uniform(.054,.086)),
                 ink,j*.864,6,(.08,.03))
    for sign in [-1.,1.]:
        for k in range(32):
            x = sign*rng.uniform(5.191,7.326)
            y = rng.uniform(-.846,5.131)
            size = rng.uniform(.571,1.042)
            instance("LimestoneBench" if sign < 0 else "SplitBasalt",(x,y,-.039),size,x)
            instance("WhiteSpruce",(x,y,.246),rng.uniform(.68,1.843),y)
    for k in range(35):
        instance("WhiteSpruce",(rng.uniform(-8.,8.),rng.uniform(3.08,6.),1.37),
                 rng.uniform(.94,2.92),k*.417)
    terrain = path.finish()
    source.objects.unlink(terrain)
    studio.objects.link(terrain)
    cam_data = bpy.data.cameras.new("Flights")
    cam = bpy.data.objects.new("Flights",cam_data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (3.91,-16.76,9.845)
    focus = Vector((0.,.081,1.194))
    aim(cam,focus)
    cam_data.lens = 62
    scene.world = bpy.data.worlds.new("Pine shade")
    scene.world.color = (.243,.322,.427)
    light("Key",(-6,-4,7),focus,(1.,.721,.473),1411,1.516)
    light("Cool fill",(5,-6,6),focus,(.652,.765,1.),911,6.361)
    light("Canopy",(3,5,9),focus,(1.,.866,.568),1287,2.221)
    preview("trail-steps",1412,756,12)


tread("Buff",c.drift,c.bluff,[-1.,-.221,1.])
tread("BuffInset",c.bluff,c.drift,[-1.,.332,1.])
tread("Trap",c.slate,c.slate,[-1.,-.476,.329,1.])
tread("TrapInset",c.slate,c.slate,[-1.,-.162,.571,1.])
sleeper()
stanchion(True)
stanchion(False)
rail("Grip",c.steel,.112)
rail("Bar",c.steel,.051)
rail("OakGrip",c.wood,.136)
export(MODELS / "northstar_geology" / "trail-steps.glb")
study()
