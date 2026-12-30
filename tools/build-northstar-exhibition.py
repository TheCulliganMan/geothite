"""Public fair entrances on the block between Union Depot and West Seventh."""

from math import cos, pi, sin
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_avenue import upper
from northstar_capitol_art import arch
from northstar_districts import nameboard, outline
from northstar_exhibition import crossboards, exhibition_base, rosette
from northstar_farmstead import star
from northstar_housewares import Y
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import disk, gable, pennants
from northstar_winona import dormer


def exhibit():
    m=Home("firstribbon","St Paul | My first casting",width=192.,back=91.428,eave=52.662)
    b,s,c=m.body,m.s,m.c
    exhibition_base(m,192,[14.472,48.42,75.231,116.769,143.58,177.528])
    # The roof lights step up at the wide central hall. Three prize
    # ribbons in the colours of the three flags over the fairway.
    for i,x in enumerate([32.,96.,160.]):
        z=52.461
        height=27.173 if i==1 else 19.218
        hip(b,s,m,(x-30.616,2.418,x+30.616,94.681),z,height,23.161,
            m.sage,m.sage,seed=641+i,run=26.432)
        cap=z+height
        b.bore((x,29.778,cap-.133),(x,29.778,cap+11.397),.632,c.gold[3],8)
        b.bore((x,29.778,cap+10.771),(x,29.778,cap+13.677),1.341,c.gold[5],10,.174)
        shade=m.red if i==1 else m.blue
        b.prism([(x,29.778,cap+11.),(x+12.77,29.664,cap+8.109),
                 (x,29.778,cap+5.346)],-Y*.314,shade[4])
        b.relief([(x-9.816,51.295),(x+9.816,51.295),(x+9.816,34.847),
                  (x,30.332),(x-9.816,34.847)],6.517,.792,shade[3])
        b.bore((x-11.452,5.631,51.204),(x+11.452,5.631,51.204),.582,c.gold[5],8)
        rosette(m,x,4.511,43.947,5.841,c.gold)
    for x in (5.761,64.,128.,186.239):
        b.eased((x,10.753,39.73),(4.152,5.991,22.928),.483,m.sage[2])
        b.eased((x,8.189,39.934),(1.142,1.632,22.244),.159,c.gold[4])
    nameboard(b,m,"EXHIBIT",40.,3.741,28.813,.858,m.blue[2])
    m.save()


def agriculture():
    m=Home("prizepumpkin","St Paul | The table that broke",width=160.,back=91.412,eave=54.173)
    b,s,c=m.body,m.s,m.c
    exhibition_base(m,160,[15.231,39.196,120.804,144.769],pumpkin=True)
    hip(b,s,m,m.roof,54.067,16.561,22.391,m.sage,m.milk,seed=429,run=28.658)
    gable(m,80.,54.113,25.242,21.571,m.red,m.red,c.ash,back=39.517)
    b.front((80.,8.739,42.447),(48.828,9.963,31.378),.996,m.red[3])
    for x in (68.871,91.129):
        crossboards(m,x,4.873,42.154,21.919,24.338,c.ash,m.milk)
    b.eased((80.,4.27,28.946),(49.187,5.821,2.277),.372,m.red[3])
    for x in (16.732,143.268):
        dormer(b,s,m,x,54.143,11.277,m.sage,m.milk,width=14.434)
        for k in range(4):
            b.box(x,4.816,56.576+k*2.141,10.779,1.296,1.513,m.sage[2+k%2])
    # A young ear of sweet corn in two folded green husks.
    disk(m,80.,3.643,61.092,7.193,m.red)
    for j in range(6):
        for i in range(3):
            b.eased((78.942+i*1.047,2.521,58.338+j*1.338),
                    (.962,.993,1.319),.328,c.sun[4+(i+j)%2],n=1)
    for side in (-1,1):
        b.relief([(80.,56.71),(80.+side*4.067,60.419),
                  (80.+side*4.163,62.133),(80.,58.889)],2.129,.556,c.leaf[5])
    nameboard(b,m,"GROWERS",40.,4.211,28.714,.794,m.sage[1])
    m.save()


def breeder():
    m=Home("brushbarn","St Paul | A seat by the gate",width=128.,back=91.572,eave=48.421)
    b,s,c=m.body,m.s,m.c
    m.house(m.red,m.lime,m.milk,mode="wood",seed=863,crown=c.ash,arched=False)
    upper(m,30.377,11.288,m.tin,arch=False)
    hip(b,s,m,m.roof,48.222,19.724,18.233,m.tin,m.milk,seed=651,run=24.621)
    outline(b,s,(3.121,8.377,124.879,91.441),25.686,2.391,m.milk[5])
    for i,x in enumerate((16.,40.,64.,88.,112.)):
        panes(b,x,10.711,29.919,11.514,12.38,m.tin,i==3,False)
        b.eased((x,10.493,29.372),(13.897,3.362,1.386),.249,m.red[2])
        if i!=1:
            crossboards(m,x,10.166,14.327,19.911,16.281,m.red,m.pale)
    m.entrance(40.,m.port,c.ash)
    m.sloping_hood(40.,1.423,11.937,23.137,27.991,2.675,m.tin,m.pale,5)
    m.bench(64.,18.337,4.596,c.oak)
    gable(m,64.,48.143,22.971,20.629,m.tin,m.red,m.pale,back=36.683)
    disk(m,64.,3.422,55.198,8.531,m.port)
    star(b,(64.,2.958,55.198),7.48,c.gold)
    # A raised vent and lantern, with a separate ridge cap.
    tower=(96.7,23.1,115.4,41.8)
    b.eased((106.05,32.45,65.879),(18.7,18.7,17.826),.788,m.sand[3])
    for side in (-1.,1.):
        for u in range(4):
            x=100.423+u*3.771
            b.box(x,32.45+side*9.147,70.413,2.982,.932,5.541,m.pane[3+u%2])
            b.box(106.05+side*9.147,26.819+u*3.771,70.413,.918,2.988,5.516,m.pane[3+u%2])
    outline(b,s,tower,74.844,1.789,m.milk[4],over=1.592)
    hip(b,s,m,(95.122,21.547,116.978,43.353),75.652,10.995,10.381,m.tin,m.milk)
    nameboard(b,m,"CARE",40.,2.412,25.377,1.05,m.red[1])
    for x in (87.2,103.7):
        b.eased((x,5.398,4.13),(14.851,8.425,8.235),1.297,m.sand[5])
        for side in (-1.,1.):
            b.eased((x+side*3.78,5.398,4.145),(.728,8.617,8.513),.198,c.ash[2],n=1)
    pennants(m,51.34,114.814,5.74,26.373,3.478,10)
    m.save()


def summit():
    m=Home("sunburstclub","St Paul | A new opponent for Bert",width=128.,back=91.411,eave=51.846)
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,m.port,seed=913)
    upper(m,30.571,13.629,m.lime)
    hip(b,s,m,m.roof,51.427,12.142,14.345,m.red,m.lime,seed=923,run=28.381)
    for x in (13.767,114.233):
        panes(b,x,11.314,29.626,10.129,15.643,m.brick,True,True)
    m.entrance(40.,m.blue,m.milk)
    for x in (15.979,63.881,87.937,111.993):
        arch(m,x,11.552,5.281,17.314,10.319,6.764,m.pale)
    # Vermilion stepped pilasters rise behind the central medallion.
    for j in range(-4,5):
        x=64.+j*9.532
        h=70.691-abs(j)*4.092
        width=10.052 if j==0 else 9.541
        b.front((x,10.294,(h+26.)*.5),(width,8.727,h-26.),.443,m.port[2+j%2])
        b.eased((x,9.412,h),(width+.264,10.192,1.417),.221,c.gold[4],n=1)
        b.box(x-2.461,5.848,(h+26.)*.5,.738,.641,h-27.114,c.gold[4])
        s.eased((x,9.422,h+1.129),(width+.437,10.252,1.274),.517,m.snow[5])
    # Keep only the upper half of the sunburst above the canopy.
    for i in range(17):
        a=pi*i/17.
        c2=pi*(i+1)/17.
        b.relief([(64.,26.27),(64.+26.94*cos(a),26.27+26.94*sin(a)),
                  (64.+26.94*cos(c2),26.27+26.94*sin(c2))],5.679,.881,m.red[2+2*(i%2)])
        b.bore((64.,4.213,26.27),(64.+26.94*cos(a),4.213,26.27+26.94*sin(a)),
               .314,c.gold[4],6)
    disk(m,64.,4.517,59.936,9.753,m.blue)
    star(b,(64.,3.886,59.936),7.361,c.gold)
    for z,ink,h in [(23.745,c.gold[3],1.132),(25.744,m.port[2],3.338),(27.974,c.gold[4],1.117)]:
        b.eased((64.,6.318,z),(88.313,11.229,h),.494,ink,n=2)
    for i in range(26):
        x=22.821+3.296*i
        b.bore((x,.982,25.538),(x,.397,25.538),.619,m.warm,8)
    nameboard(b,m,"SUMMIT",64.,2.578,32.991,1.191,m.port[1],c.gold[6])
    m.save()


exhibit()
agriculture()
breeder()
summit()
