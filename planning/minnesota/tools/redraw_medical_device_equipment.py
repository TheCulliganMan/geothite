"""Original pixel assemblies for the two Minneapolis device rooms.
Every new art cell replaces the identical occupied plan cell; no floor,
event or collision moves. Keep shared old medical props available to other rooms.
"""
from pathlib import Path
import json
from PIL import Image, ImageDraw
BASE=Path(__file__).resolve().parents[1]
ART=BASE/'revisions/rooms-v01/medical-device-district.json'
PLAN=BASE/'towns/medical-device-district.json'
a=json.loads(ART.read_text()); plans=json.loads(PLAN.read_text())
def canv(w,h):
    im=Image.new('L',(w,h),3);return im,ImageDraw.Draw(im)
def rect(d,x,y,w,h,c):d.rectangle((x,y,x+w-1,y+h-1),fill=c)
def line(d,points,c,width=1):d.line(points,fill=c,width=width)
def ring(d,x,y,r,c):
    d.ellipse((x-r,y-r,x+r,y+r),outline=c)
def base(d,w,mode):
    # Body, bevel and continuous native counter footprint, different lower equipment.
    rect(d,1,1,w-2,29,2); rect(d,2,2,w-4,26,1)
    rect(d,2,2,w-4,1,0); rect(d,1,16,w-2,2,3)
    rect(d,2,18,w-4,1,0); rect(d,2,28,w-4,2,2)
    rect(d,3,20,w-6,7,2)
    if mode=='cabinet':
        for x in range(4,w-9,16):
            rect(d,x,20,13,7,3);rect(d,x+1,21,11,5,1);rect(d,x+4,22,5,1,3)
    elif mode=='electronics':
        for x in range(4,w-8,8):
            rect(d,x,20,6,6,3); rect(d,x+1,21,4,1,0);rect(d,x+1,23,4,2,2)
    elif mode=='roller':
        for x in range(4,w-4,5):
            rect(d,x,20,3,6,3);rect(d,x,20,1,5,0)
    elif mode=='vises':
        rect(d,4,20,w-8,6,3)
        for x in range(6,w-4,8):
            rect(d,x,21,5,4,1);line(d,[(x,21),(x+4,21)],0)
    elif mode=='mobile':
        for x in (4,w-10):
            rect(d,x,20,6,7,3);rect(d,x+1,20,4,4,1);ring(d,x+3,27,2,0)
        rect(d,13,20,w-26,6,2);rect(d,16,21,w-32,4,3)
        line(d,[(18,22),(w-19,22)],0)
def screen(d,x,y,w,h):
    rect(d,x,y,w,h,3);rect(d,x+1,y+1,w-2,h-2,2);rect(d,x+2,y+2,w-4,h-4,3)
    line(d,[(x+2,y+1),(x+w-3,y+1)],0)
def monitor():
    im,d=canv(64,32);base(d,64,'mobile')
    screen(d,3,2,33,13)
    line(d,[(6,10),(11,10),(14,8),(16,10),(20,10),(22,5),(25,12),(28,9),(31,10)],0)
    for x in (40,47,54):
        ring(d,x,7,2,0);rect(d,x-1,11,3,2,3)
    line(d,[(40,13),(40,15),(55,15),(55,12)],0)
    return im
def bench():
    im,d=canv(64,32);base(d,64,'electronics')
    for x in (10,27,44):
        ring(d,x,8,5,3);ring(d,x,8,4,0)
        line(d,[(x,8),(x+2,5)],3);rect(d,x-3,13,7,2,2)
    rect(d,53,3,7,12,3);rect(d,54,4,5,3,0)
    for y in (8,10,12):rect(d,54,y,3,1,0)
    return im
def cot():
    im,d=canv(96,32);base(d,96,'mobile')
    # Real articulated clinical bed: clean pillow, mattress rib, patient leads.
    rect(d,4,3,88,12,3);rect(d,6,4,84,10,0);rect(d,7,5,21,8,2)
    rect(d,9,5,17,7,1);rect(d,29,5,56,8,1)
    for x in (36,50,64,78):line(d,[(x,5),(x,12)],0)
    line(d,[(28,4),(28,12)],3);rect(d,7,13,81,1,2)
    # Mechanical headboard hinge, tucked sensor cord and treatment foot panel.
    rect(d,85,5,4,8,3);line(d,[(19,7),(20,5),(24,5),(30,8),(35,8)],3)
    rect(d,36,7,4,2,2)
    return im
def assembly(with_chamber=False):
    im,d=canv(64,32);base(d,64,'vises')
    rect(d,3,2,58,13,3);rect(d,4,3,56,11,2)
    if not with_chamber:
        rect(d,6,4,18,8,1);rect(d,7,5,16,6,3)
        for x in range(8,23,4):rect(d,x,7,2,2,0)
        # A compact pick-and-place head on overhead gantry above a carrier.
        line(d,[(28,4),(57,4)],0,2);rect(d,36,5,9,3,3)
        line(d,[(41,7),(48,11),(53,9)],0,2);rect(d,51,9,6,2,3)
        rect(d,33,12,21,2,1);rect(d,53,5,5,2,0)
    else:
        # Clear sealed pressure-test chamber and two distinct readouts.
        rect(d,6,4,33,9,3);rect(d,7,5,31,7,1)
        line(d,[(8,5),(15,5),(8,11)],0);rect(d,20,7,8,3,2)
        ring(d,45,8,4,0);line(d,[(45,8),(47,6)],3)
        rect(d,52,5,6,7,3);rect(d,53,6,4,2,0);rect(d,53,10,4,1,0)
    return im
def conveyor(packaging=False):
    im,d=canv(64,32);base(d,64,'roller')
    rect(d,3,3,58,10,3);rect(d,4,4,56,8,2)
    for x in range(6,60,5):rect(d,x,5,3,6,1);line(d,[(x,5),(x,10)],0)
    for x in (10,27,43):
        if packaging:
            rect(d,x,5,10,6,3);rect(d,x+1,6,8,4,0);line(d,[(x+2,8),(x+7,8)],2)
        else:
            rect(d,x,5,10,6,3);rect(d,x+1,6,8,4,0);rect(d,x+3,7,4,2,2)
            rect(d,x+7,6,1,4,1)
    return im
def pack():
    im,d=canv(64,32);base(d,64,'cabinet')
    for x in (4,19,34,49):
        rect(d,x,3,11,10,3);rect(d,x+1,4,9,8,1);line(d,[(x+1,4),(x+9,4)],0)
        for xx in range(x+2,x+9,2):line(d,[(xx,7),(xx,10)],3)
    return im
def scanner():
    im,d=canv(32,32);base(d,32,' electronics'.strip())
    rect(d,3,3,26,11,3);rect(d,4,4,24,9,2)
    rect(d,6,5,11,7,0)
    for x in (8,10,13,15):line(d,[(x,6),(x,10)],3)
    rect(d,20,5,6,4,3);rect(d,21,6,4,2,0)
    line(d,[(19,11),(27,11)],1)
    return im
def device_anatomy():
    im,d=canv(32,32);base(d,32,'cabinet')
    rect(d,3,3,26,11,3);rect(d,4,4,24,9,1)
    rect(d,5,5,7,7,2);rect(d,6,6,5,5,0)
    rect(d,15,5,11,7,2);rect(d,17,6,5,5,3)
    for x in (16,19,23):line(d,[(x,6),(x,4)],0)
    line(d,[(11,7),(13,7),(13,10),(17,10)],3)
    return im
def probe():
    im,d=canv(32,32);base(d,32,'electronics')
    screen(d,3,3,17,11)
    line(d,[(5,9),(8,9),(10,6),(12,12),(15,8),(17,9)],0)
    ring(d,24,8,4,0);line(d,[(23,8),(26,6)],3)
    return im
def storage(wide=True,parts=True):
    w=64 if wide else 32;im,d=canv(w,32);base(d,w,'cabinet')
    for x in range(4,w-8,14):
        rect(d,x,3,12,11,3);rect(d,x+1,4,10,9,1);rect(d,x+2,5,8,1,0)
        if parts:
            rect(d,x+3,7,6,4,2);line(d,[(x+4,8),(x+8,8)],3)
        else:
            for xx in range(x+2,x+10,3):rect(d,xx,7,2,5,0)
    return im
def coils():
    im,d=canv(32,32);base(d,32,'vises')
    for x in (8,23):
        ring(d,x,8,5,3);ring(d,x,8,4,0);ring(d,x,8,2,3);line(d,[(x+4,8),(x+6,12)],3)
    return im

def emit(prefix,im,upper,lower):
    names=[]
    for y in range(0,im.height,16):
        row=[]
        for x in range(0,im.width,16):
            key=prefix+chr(65+len(names)*im.width//16+x//16)
            g=im.crop((x,y,x+16,y+16))
            a['tiles'][key]={'inks':str(upper if y==0 else lower)*4,'rows':[''.join(str(g.getpixel((u,v))) for u in range(16)) for v in range(16)]}
            row.append(key)
        names.append(row)
    return names
def place(room,x,y,names):
    for dy,rr in enumerate(names):
        row=room['rows'][y+dy].split()
        assert all(not row[x+dx].startswith('.') for dx in range(len(rr)))
        row[x:x+len(rr)]=rr;room['rows'][y+dy]=' '.join(row)
pulse,fac=plans
for name,im,x,y,up,lo in [
 ('MedCardiacTelemetry',monitor(),2,2,4,6),
 ('MedCalibratedPulseTest',bench(),10,2,4,6),
 ('MedClinicalExamCot',cot(),2,6,4,6),
 ('MedPulseExplodedCase',device_anatomy(),12,6,4,6),
 ('MedPulseProbe',probe(),12,8,4,6),
 ('MedPulseElectrodeKit',storage(False,True),14,2,6,6),
 ('MedPulseConsumables',storage(False,False),14,6,5,6),
 ('MedPulseLeadKit',storage(False,True),14,8,7,6),
 ('MedPulseCabinet',storage(),2,10,6,6)]:
    place(pulse,x,y,emit(name,im,up,lo))
for name,im,x,y,up,lo in [
 ('MedFabPickPlace',assembly(),2,2,4,6),
 ('MedFabComponentBelt',conveyor(),6,2,4,6),
 ('MedFabSealedChamber',assembly(True),10,2,4,6),
 ('MedFabFinishedBelt',conveyor(True),14,2,7,6),
 ('MedFabTraceability',pack(),8,6,5,6),
 ('MedFabBarcode',scanner(),16,8,7,6),
 ('MedFabPartsTrays',storage(),2,6,5,6),
 ('MedFabWoundCoils',coils(),12,6,7,6),
 ('MedFabTestSpools',coils(),2,8,4,6),
 ('MedFabSampleCases',storage(False,True),4,8,5,6),
 ('MedFabFinishedInventory',storage(True,False),2,10,1,6)]:
    place(fac,x,y,emit(name,im,up,lo))
ART.write_text(json.dumps(a,indent=2)+'\n',encoding='utf8')
PLAN.write_text(json.dumps(plans,indent=2)+'\n',encoding='utf8')
