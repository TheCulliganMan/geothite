"""Brushed metal, baked enamel and a track-level studio for the Glacier Line."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector
import bpy

from northstar_art import Work, aim, light, paint, preview, ramp, reference_meshes
from northstar_housewares import Joinery, X, Y, Z


def enamel(c):
    c.claret=ramp("Oxblood","290e1c 5c1122 871e26 b62829 d83e2c f56842 ff9b6c",.261,.224)
    c.tin=ramp("Glacier green","071723 0b2c33 103e45 185255 22716f 359088 75bda6",.235,.28)
    c.pan=ramp("Eggshell","76472c 9b6440 ba8351 e7b36f f3cd8f ffe4b1 fff3d9",.247,.122)
    c.pane=ramp("Sundown","060f20 0c2131 123144 21475c 31617b 589694 9bcabe",.184,.261)
    c.glaze=paint("Last light","fff9d2",.249,.023,2.321)
    c.brown=paint("Sill","523329",.941)
    c.ballast=paint("Ballast","43414b",.911)


def compass(b,p,r,tone,axis=Y):
    axis=Vector(axis)
    turn=Y.rotation_difference(axis)
    outline=[]
    for n in range(16):
        a=n*tau/16
        size=r*(.292 if n%2 else (.568 if n%4 else 1))
        outline.append(Vector(p)+turn@Vector((sin(a)*size,0,cos(a)*size)))
    for j in range(16):
        first,second=outline[j],outline[(j+1)%16]
        v=Vector(p)-axis*r*.143
        b.panel([v,second,first],tone[4 if j%2 else 6])


def rails(b,x0,x1,y,c):
    b.box((x0+x1)/2,y,-1.41,x1-x0,32,2.782,c.ballast)
    for j in range(int((x1-x0)/7)):
        x=x0+(j+.5)*7
        b.box(x,y,.112,2.614,22.116,.517,c.brown)
        for s in (-1,1):
            b.box(x,y+s*8,.429,3.273,2.818,.114,c.iron[3])
    for s in (-1,1):
        for h,w,q,ink in [(.476,1.417,.088,c.iron[2]),(.68,.56,.4,c.iron[4]),
                          (1.,1.04,.24,c.iron[6])]:
            b.box((x0+x1)/2,y+s*8,h,x1-x0,w,q,ink)


def studio_view(scene,source,studio,c,name,objects,camera,focus,lens=52,width=1712,
                height=872,samples=15,references=None,ground=True,lamps=(),floor=-3.547):
    source.hide_render=True
    source.hide_viewport=True
    refs={}
    for k,v in (references or {}).items():
        refs.update(reference_meshes(k,v.split() if isinstance(v,str) else v))
    for label,x,y,z,*rotation in objects:
        if label in refs:
            obj=bpy.data.objects.new(label+" in station",refs[label])
        else:
            obj=source.objects[label].copy()
        studio.objects.link(obj)
        obj.location=x,y,z
        if rotation:
            obj.rotation_euler.z=rotation[0]
        if len(rotation)>1:
            obj.scale=(rotation[1],)*3
    b=Work("Yard")
    if ground:
        rails(b,-316,316,0,c)
    b.box(0,0,floor-.83,1160,1220,1.66,c.iron[1])
    block=b.finish(.049)
    for coll in list(block.users_collection):
        coll.objects.unlink(block)
    studio.objects.link(block)
    cam=bpy.data.objects.new("Rail camera",bpy.data.cameras.new("Rail camera"))
    studio.objects.link(cam)
    cam.location=camera
    cam.data.lens=lens
    cam.data.clip_end=2200
    aim(cam,focus)
    scene.camera=cam
    scene.world=bpy.data.worlds.new("Copper hour")
    scene.world.color=(.237,.3,.362)
    f=Vector(focus)
    r=(Vector(camera)-f).length*.5
    light("Break in the clouds",f+Vector((-.784,-.681,1.111))*r,f,(1,.804,.596),r*r*6.414,r*.696)
    light("Sky",f+Vector((.74,.197,.768))*r,f,(.594,.808,1.),r*r*4.563,r*.855)
    light("Platform",f+Vector((.173,-.923,.231))*r,f,(1.,.64,.478),r*r*.799,r*.511)
    for x,y,z,power in lamps:
        data=bpy.data.lights.new("Platform light","POINT")
        data.color=(1.,.746,.442)
        data.energy=power
        data.shadow_soft_size=2.137
        obj=bpy.data.objects.new("Platform light",data)
        studio.objects.link(obj)
        obj.location=x,y,z
    preview(name,width,height,samples)


def platform_set(c,name,bays,train_x):
    """Link the player-facing hall at its source scale with open carriage doors."""
    w=bays*32
    scene=[("Masonry",x,-64,0) for x in range(16,w,32)]
    scene.extend(("Bay",x,-64,0) for x in range(16,w,32))
    scene.append((name,w/2,-64,0))
    bulbs=[]
    for j in range(bays):
        if abs(2*j+1-bays)>3 and min(j+1,bays-j)%3==0:
            scene.append(("Pendant",16+32*j,-64,0))
            bulbs.append((16+32*j,-75,44,1514))
    scene.append(("Glacier",train_x,-80,0))
    scene.extend(("Bogie",train_x+x,-80,0) for x in (-59,-21,21,59))
    for x in (-40,40):
        for label,s in [("West",-1),("East",1)]:
            scene.append((label,train_x+x+s*12.619,-95.481,0))
        bulbs.append((train_x+x,-89,22,1536))
    b=Joinery("Paving",c)
    rails(b,32,w-32,-80,c)
    end=w-32
    b.box(w/2,-128,-1.647,w-64,64,3.213,c.iron[3])
    paving=ramp("Grey ballast","927f72 a7907d ad9f93 b3a598 b6ab9a c2b8a4 b7ab9f",.792)
    for j in range(4):
        for x in range(32,end,16):
            b.box(x+8,-104-j*16,-.171,15.33,15.364,.342,paving[2+(x//16+5*j+x*j)%5])
    for z in [104,128]:
        b.box(w/2,-z,.012,w-64,2.112,.012,c.pan[4])
    for j in range((end-32)//3):
        b.bore((33.5+j*3,-100.923,.007),(33.5+j*3,-100.923,.074),.646,c.gold[4],8)
    refs={"streamliner":"Glacier Bogie West East","canopies":["Masonry","Bay","Pendant",name],
          "boarding":"Rail Scanner Seat","waybills":"Cloakroom SmallDial ShortHands Stops Departures Post Envelope",
          "passenger":"Switch IceLog SignalLog Paddle Portage",
          "concourse":"Laurel BayTree Iris2 Iris3 Iris4 Fares"}
    scene.append(("Paving",0,0,0))
    return scene,bulbs,refs,b


def winged_inlay(b,x,y,c):
    """Make a thin, flush, front-facing locomotive with three bars either side."""
    for s in (-1,1):
        for j in range(3):
            d=y+3.631-j*3.091
            start=x+s*8.317
            end=x+s*(29.444-j*5.907)
            pts=[(start,d-.938,.03),(end-s*2.039,d-.938,.03),
                 (end,d+.931,.03),(start,d+.931,.03)]
            b.panel(pts if s==1 else pts[::-1],c.tin[2])
            b.box((start+end)*.5-s*.571,d+.167,.043,abs(start-end)-1.187,.719,.02,c.gold[4])
        b.bore((x+s*3.115,y-3.664,.001),(x+s*5.668,y-7.332,.001),.489,c.tin[2],6)
    b.eased((x,y+1.217,-.034),(12.402,10.829,.154),2.392,c.tin[2])
    b.eased((x,y+1.217,.031),(10.504,8.928,.135),1.627,c.pan[4])
    for s in (-1,1):
        b.box(x+s*2.51,y+1.697,.121,4.187,3.321,.061,c.tin[2])
    b.bore((x,y-2.437,.01),(x,y-2.437,.143),1.834,c.tin[2],14)
    b.bore((x,y-2.437,.102),(x,y-2.437,.204),.921,c.pan[6],14)


def clock_face(c,name,z,front,radius,double=False,studio=False):
    """Separate dial surfaces carry local coordinates for the player clock.

    The studio hands illustrate 10:13. Only the plain porcelain is exported.
    """
    b=Joinery(name,c)
    for s in ((1,-1) if double else (1,)):
        b.rotation=Matrix.Rotation(pi if s<0 else 0.,3,"Z")
        point=Vector((0,-front,z))
        if not studio:
            b.panel([point+Vector((cos(j*tau/40)*radius,0,sin(j*tau/40)*radius))
                     for j in range(40)],c.pan[6])
            continue
        point-=Y*.113
        for j,l,w in [(10.217,.581,.048),(2.6,.784,.032)]:
            v=Vector((sin(j*tau/12),0,cos(j*tau/12)))
            b.bore(point-v*.146*radius,point+v*l*radius,w*radius,c.tin[1],9,w*radius*.525)
    b.finish()
