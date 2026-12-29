"""Rainy River • Darning egg."""
from pathlib import Path
import sys
from math import cos, pi, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_farmstead import star
from northstar_housewares import HousePaint, X, Y, Z
from northstar_storefronts import Storefront
from northstar_navigation import panes
from northstar_ranger_huts import lodge, stack
from northstar_bank_house import split_logs
from northstar_carving import oval
from northstar_copper import rolled
from northstar_knitting import ball
from northstar_wintercraft import mitten, scarf
from northstar_yard import exhibit


scene,source,studio=begin("Rainy River • Darning egg")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



lodge(m,c.oak,m.red,m.blue,2719,eave=37.349)
m.bay(47.451,21.667,m.milk,z=11.777,h=15.968,n=3,bow=1.263,y=17.961)
m.bay(75.471,20.979,m.milk,z=12.271,h=15.376,n=3,bow=1.211,y=18.071)
rolled(m,48.,45.413,37.255,3.268,26.673,(2.324,94.784),m.red,
       n=18,bays=10,front=7.736,wood=m.milk)
stack(m,74.731,56.883,49.627,72.141,m.ledge)
# An ice-blue circular light, mended like the snowflake on the winter cuffs.
p=Vector((48.,6.155,50.493))
b.lathe(p,[(0.,13.208,c.walnut[2]),(.566,13.448,c.walnut[3]),
          (1.423,13.081,c.gold[4]),(1.878,12.813,c.gold[5]),
          (1.995,12.102,m.tin[3]),(2.181,11.762,c.sky[2]),
          (2.225,10.31,m.pane[3])],40,-Y)
for j in range(6):
    a=j*pi/3
    d=X*sin(a)+Z*cos(a)
    h=X*cos(a)-Z*sin(a)
    q=p-Y*2.323
    b.bore(q,q+d*9.771,.441,c.ivory[5],8)
    for sign in (-1,1):
        for v in (5.134,7.333):
            b.bore(q+d*v,q+d*(v+1.844)+h*sign*1.943,.334,m.milk[5],7)
    b.bore(q+d*10.114,q+d*10.114-Y*.618,.832,c.cream,9)
b.hoop(p-Y*2.371,3.487,.461,c.ivory[6],axis=Y)
b.bore(p-Y*2.196,p-Y*2.915,2.671,m.warm,16)
for j in range(28):
    a=j*tau/28
    v=Vector((sin(a),0.,cos(a)))
    b.bore(p+v*11.738-Y*2.397,p+v*13.015-Y*2.397,.193,c.red[4],6)
for sign in (-1,1):
    x=48.+sign*23.382
    panes(b,x,6.421,40.395,11.912,10.969,m.blue,True,True)
    b.eased((x,5.867,39.866),(14.863,3.639,1.626),.526,m.red[4])
    s.eased((x,5.211,40.912),(14.885,3.89,1.31),.613,m.snow[5])
# Mending corner. The egg is tucked into the left mitten and an
# actual length of golden yarn passes through the eye of the needle.
for x in (39.161,55.432):
    for y in (7.916,15.419):
        b.eased((x,y,7.987),(1.781,1.954,5.937),.187,c.walnut[3])
b.eased((47.261,11.651,11.627),(21.74,11.94,1.517),.919,c.ash[4])
b.origin=Vector((47.661,11.167,12.406))
mitten(b,(0.,0.,.996),m.red,.782,-.074,side=1,flat=True,thumb=m.blue)
b.origin=Vector()
oval(b,(46.848,9.799,13.861),(1.106,2.094,1.108),c.oak[5],angle=.31)
ball(b,(40.481,10.417,15.216),2.635,c.sun)
b.bore((52.646,11.427,12.689),(55.613,10.431,21.134),.146,c.iron[6],8)
b.hoop((55.644,10.452,21.329),.477,.119,c.iron[6],axis=Y,n=10,sides=5)
b.bend([(40.751,8.296,15.269),(43.241,7.314,14.572),(46.118,7.063,14.389),
        (50.313,7.738,15.717),(53.641,9.779,18.452),(55.589,10.471,21.392),
        (55.717,11.685,21.38),(55.925,12.232,19.387)],.147,c.sun[5],6)
# Checked wool hangs on the stove rail in the lee of the porch.
split_logs(m,76.229,11.991,18.013,z=5.068,n=6)
b.bore((62.811,8.143,27.622),(88.589,8.143,27.622),.563,c.oak[5],9)
for j,pal in enumerate((m.red,c.sun,m.blue)):
    scarf(b,(68.522+j*7.19,8.133,27.661),12.419-j*1.157,pal,c.ivory,
          width=4.157,lean=(-.181,.021,.358)[j],seed=71+j)
b.eased((24.,6.214,31.899),(20.183,3.447,5.241),.462,m.blue[2])
for j in range(5):
    star(b,(16.161+j*3.907,4.303,31.657),1.624,c.ivory)

m.finish()
export(MODELS/"northstar_furnishings"/"icewatch.glb")
exhibit(scene,source,studio,c,"icewatch",camera=(132.,-177.,123.),focus=(48.,43.,35.172),
        lens=50,snow_camera=(-51.,-172.,128.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
