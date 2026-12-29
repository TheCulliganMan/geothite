"""Two fitted supply kits, drawer labels and a sterile prep tray."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Counter dispensary")
c=HousePaint()

from northstar_care import cabinet, heart


def bottle(b,x,y,z,h,r,ink):
    b.lathe((x,y,z),[(0,.721*r,c.iron[2]),(.07*h,.953*r,ink[3]),
            (.619*h,.946*r,ink[4]),(.696*h,.889*r,ink[5]),
            (.748*h,.533*r,ink[5]),(.825*h,.513*r,c.ivory[4]),
            (.853*h,.714*r,ink[3]),(.973*h,.713*r,ink[3]),
            (h,.591*r,ink[5])],12)
    b.lathe((x,y,z+.164*h),[(0,.973*r,c.ivory[4]),(.412*h,.973*r,c.ivory[6])],12)
    b.front((x,y-.97*r,z+h*.438),(1.093*r,.135,.108*h),.125,ink[3],2)
    b.box(x,y-.973*r,z+h*.298,.727*r,.162,.183,c.iron[4])


def alcove(b,dye):
    cabinet(b,dye)
    b.eased((0,4.647,11.327),(29.733,18.375,2.522),1.247,dye[2])
    b.front((0,12.858,21.642),(30.556,2.524,19.281),1.291,dye[2])
    for s in (-1,1):
        b.eased((s*14.563,4.732,21.491),(1.658,19.444,19.047),.631,c.ivory[4])
    b.eased((0,4.687,30.914),(31.369,19.949,1.782),1.572,dye[3])
    b.eased((0,4.819,31.748),(30.497,19.138,.646),1.31,dye[4])
    b.front((0,-5.219,30.447),(21.381,.351,.487),.197,c.cool)


def locker():
    b=Joinery("Supplies",c)
    t=c.teal
    i=c.ivory
    alcove(b,t)
    b.front((0,11.343,21.318),(27.817,1.541,17.832),1.637,c.sky[2])
    for s in (-1,1):
        x=s*6.785
        # Moulded instrument cases. The handle and clasps have clear air
        # behind them so the cases can be lifted straight out of the cubby.
        b.eased((x,1.438,20.788),(12.483,9.918,15.947),1.587,t[3])
        b.eased((x,1.602,21.107),(12.737,8.852,15.706),1.488,i[5])
        b.front((x,-3.344,20.357),(11.837,2.133,13.538),1.387,i[6])
        b.front((x,-4.314,20.525),(9.833,.638,10.615),1.051,t[4])
        b.front((x,-4.633,20.593),(9.414,.279,10.172),.986,i[5])
        b.bend([(x-2.776,1.197,28.093),(x-2.776,1.197,28.848),(x-2.326,1.197,29.416),
                (x+2.326,1.197,29.416),(x+2.776,1.197,28.848),(x+2.776,1.197,28.093)],
               .446,t[2],8)
        for q in (-1,1):
            b.front((x+q*3.147,-4.459,26.798),(1.958,.577,1.931),.416,c.iron[4])
            b.front((x+q*3.147,-4.791,26.842),(1.431,.263,.722),.219,c.iron[6])
        b.front((x,-4.792,16.916),(5.974,.241,.594),.228,t[4])
        heart(b,(x,-4.744,21.149),3.641,c.plum[3],c.plum[5])
    b.eased((0,-3.977,12.923),(28.447,1.477,.876),.41,t[4])
    b.eased((-5.61,-9.394,10.552),(15.581,8.311,1.148),1.164,c.iron[4])
    b.eased((-5.61,-9.396,11.115),(14.728,7.496,.411),.917,c.teal[5])
    for j,ink in enumerate([c.sky,t,c.plum]):
        bottle(b,-10.168+j*4.637,-9.488,11.277,[6.894,5.277,4.621][j],1.964,ink)
    for j in range(3):
        b.eased((8.091,-9.071,10.822+1.511*j),(9.524,7.282,1.573),.839,i[5-j%2])
        b.front((8.982,-12.764,10.842+1.511*j),(5.226,.217,.678),.178,t[3])
    b.finish()


def storage():
    b=Joinery("Lockers",c)
    t=c.sky
    alcove(b,t)
    for s in (-1,1):
        x=s*6.814
        for j in range(3):
            z=15.538+j*5.712
            dye=c.teal if j==1 else c.iron
            b.eased((x,3.002,z),(13.462,16.183,5.471),.689,c.ivory[4])
            b.front((x,-4.763,z),(12.778,.973,4.805),.628,c.ivory[6])
            b.front((x,-5.322,z+.756),(6.456,.671,1.823),.521,dye[3])
            b.front((x,-5.723,z+.852),(5.517,.194,1.294),.272,c.paper[5])
            b.front((x,-5.846,z+.851),(3.882,.152,.289),.115,dye[2])
            b.front((x,-5.491,z-1.049),(7.497,1.238,1.416),.427,dye[4])
    for j in range(2):
        x=-6.974+j*14.011
        b.eased((x,-9.691,10.383),(13.683,7.989,1.136),1.216,t[3])
        b.eased((x,-9.712,10.913),(12.701,7.361,.546),1.093,c.iron[5])
        for a in range(3):
            u=x-3.741+3.741*a
            if j:
                bottle(b,u,-9.719,11.184,5.314,1.622,c.sky)
            else:
                b.lathe((u,-9.407,12.914),[(-2.741,1.507,c.ivory[4]),
                    (-1.726,1.64,c.ivory[5]),(2.614,1.626,c.ivory[6])],12,Y)
                b.hoop((u,-12.103,12.914),.918,.346,c.ivory[5],Y,12,6)
                b.bore((u,-11.979,12.914),(u,-12.187,12.914),.646,c.oak[2],10)
    b.finish()


locker()
storage()
export(MODELS/"northstar_furnishings"/"pharmacy.glb")
room_studio(scene,source,studio,c,"pharmacy",[("Lockers",-16,0,0),("Supplies",16,0,0)],
            camera=(12,-103,58),focus=(0,-1.582,15.743),lens=54,depth=57,back=18,wall=31,
            width=1320,height=864)
