# Hand-authored pixel furniture and collision-aware plans for the seven public
# northern destinations. Regenerate the native JSON assets (not runtime art)
# with Python + Pillow. Every illustration is drawn at actual 16px scale.
from PIL import Image, ImageDraw
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[4]
P=ROOT/'planning/minnesota/revisions/rooms-v01'
OUT=Path(__file__).resolve().parent
existing=json.load(open(P/'northern-districts.json'))
ramps={
'stone':['#f1e6ce','#adaba1','#787b83','#343246'],
'wood':['#ffe1a3','#d69a61','#9a5943','#432f42'],
'green':['#d3e7a6','#71ab88','#366e6c','#1d3c4b'],
'red':['#ffdeb7','#e18b56','#b7554d','#542d40'],
'glass':['#dbf7f4','#93cddb','#4c86aa','#263b57'],
'gold':['#fff4b8','#e8ba67','#bd804b','#503441'],
'steel':['#e1e7df','#a5b7bc','#627e89','#34444f'],
'dark':['#eacdc2','#ac8d91','#715b7a','#3b304b']}
rnames=list(ramps)
def rgb(h):return tuple(int(h[i:i+2],16) for i in (1,3,5))
def color(k,v):return rgb(ramps[k][v])
def shade(k,v):return color(k,v)
def palette(keys):
    return [[round(v*31/255) for h in ramps[k] for v in rgb(h)] for k in keys]
art={'palettes':{},'tiles':{},'rooms':{}}
rooms=[]
def rect(d,xy,k,n):d.rectangle(xy,fill=shade(k,n))
def stripe(d,x,y,w,h,k='steel'):
    rect(d,(x,y,x+w-1,y+h-1),k,3)
    rect(d,(x+1,y+1,x+w-2,y+h-2),k,1)
    rect(d,(x+2,y+2,x+w-3,y+h-3),k,2)
    d.line((x+2,y+1,x+w-3,y+1),fill=shade(k,0))
def basin(d,x,y,w,h):
    stripe(d,x,y,w,h,'steel')
    rect(d,(x+3,y+3,x+w-4,y+h-4),'glass',2)
    d.line((x+4,y+4,x+w-5,y+4),fill=shade('glass',0))
    d.line((x+4,y+h-5,x+w-5,y+h-5),fill=shade('glass',1))
    for a in range(x+6,x+w-8,10):
        d.line((a,y+8,a+4,y+8),fill=shade('glass',1))
        d.line((a+2,y+12,a+6,y+12),fill=shade('glass',0))
def fish(d,x,y,k='gold',scale=1):
    d.polygon([(x,y+2*scale),(x+5*scale,y),(x+9*scale,y+2*scale),(x+12*scale,y),(x+12*scale,y+5*scale),(x+9*scale,y+3*scale),(x+5*scale,y+5*scale)],fill=shade(k,2),outline=shade(k,3))
    d.line((x+3*scale,y+2*scale,x+7*scale,y+2*scale),fill=shade(k,0))
    d.point((x+2*scale,y+2*scale),fill=shade(k,3))
def drum(d,x,y,w,h,k='steel'):
    rect(d,(x,y+4,x+w-1,y+h-5),k,3)
    rect(d,(x+1,y+3,x+w-2,y+h-4),k,1)
    rect(d,(x+3,y+4,x+w-4,y+h-5),k,2)
    for a in range(x+4,x+w-3,5):d.line((a,y+4,a,y+h-5),fill=shade(k,1))
    d.ellipse((x,y,x+w-1,y+9),fill=shade(k,2),outline=shade(k,3))
    d.ellipse((x+2,y+2,x+w-3,y+7),fill=shade(k,1))
    d.line((x+4,y+3,x+w-5,y+3),fill=shade(k,0))
    d.ellipse((x,y+h-9,x+w-1,y+h-1),fill=shade(k,2),outline=shade(k,3))
    d.line((x+3,y+h-6,x+w-4,y+h-6),fill=shade(k,1))
def gauge(d,x,y,k='steel'):
    d.ellipse((x,y,x+11,y+11),fill=shade(k,0),outline=shade(k,3))
    d.ellipse((x+2,y+2,x+9,y+9),outline=shade(k,2))
    d.line((x+6,y+5,x+8,y+3),fill=shade('red',2),width=1)
    d.point((x+5,y+5),fill=shade(k,3))
def crate(d,x,y,w,h,k='wood'):
    stripe(d,x,y,w,h,k)
    d.line((x+3,y+3,x+w-4,y+h-4),fill=shade(k,3))
    d.line((x+w-4,y+3,x+3,y+h-4),fill=shade(k,3))
def bench(d,x,y,w,h,k='wood'):
    rect(d,(x,y,x+w-1,y+h-1),k,3)
    rect(d,(x+1,y+1,x+w-2,y+h-4),k,1)
    d.line((x+1,y+1,x+w-2,y+1),fill=shade(k,0))
    for a in range(x+8,x+w-2,12):d.line((a,y+2,a,y+h-5),fill=shade(k,2))
    rect(d,(x+3,y+h-4,x+6,y+h-1),k,2);rect(d,(x+w-7,y+h-4,x+w-4,y+h-1),k,2)
# One foreground palette per 8×8 native quadrant; choose exact/nearest ramp.
def split_image(prefix,img,keys):
    names=[];pal=[list(map(rgb,ramps[k])) for k in keys]
    for ty in range(0,img.height,16):
        row=[]
        for tx in range(0,img.width,16):
            name=f'Wcn{prefix}{tx//16}_{ty//16}'
            shades=[['0']*16 for _ in range(16)];inks=''
            for q in range(4):
                ox=(q%2)*8;oy=(q//2)*8
                pixels=[img.getpixel((tx+ox+x,ty+oy+y)) for y in range(8) for x in range(8)]
                def dist(a,b):return sum((a[i]-b[i])**2 for i in range(3))
                error=[];indices=[]
                for r in pal:
                    vals=[min(range(4),key=lambda i:dist(c,r[i])) for c in pixels]
                    error.append(sum(dist(c,r[v]) for c,v in zip(pixels,vals)));indices.append(vals)
                i=min(range(8),key=lambda i:error[i]);inks+=str(i)
                for z,v in enumerate(indices[i]):shades[oy+z//8][ox+z%8]=str(v)
            art['tiles'][name]={'inks':inks,'rows':[''.join(r) for r in shades]};row.append(name)
        names.append(row)
    return names
def motif(prefix,w,h,keys,fn,bg='stone'):
    im=Image.new('RGB',(w*16,h*16),shade(bg,1));d=ImageDraw.Draw(im)
    # floor underneath an industrial display, one pixel rim around furniture.
    fn(d,im.width,im.height)
    return split_image(prefix,im,keys),im
def grain(d,w,h):
    # A connected processing line: intake chutes, sorter windows, recessed
    # belt, feed outlet and three physically different sample bins.
    stripe(d,1,1,w-2,h-2,'steel')
    for x in (3,24,45):
        drum(d,x,2,16,20,'gold')
        d.polygon([(x+1,20),(x+14,20),(x+10,26),(x+5,26)],fill=shade('gold',2),outline=shade('gold',3))
        d.line((x+3,21,x+7,24),fill=shade('gold',0))
        # Feed pipe continues visibly into the enclosure below.
        rect(d,(x+6,23,x+9,26),'steel',1)
    rect(d,(3,26,w-4,h-3),'steel',3)
    for x in range(6,w-6,7):
        d.line((x,27,x+3,27),fill=shade('steel',1))
        d.point((x+1,28),fill=shade('gold',1))
    rect(d,(2,h-3,w-3,h-1),'steel',2)
def grain_bags(d,w,h):
    # Low open sampling counter, alternating full cotton sacks and tagged
    # trays, with a shadowed apron below instead of an orange rectangle.
    bench(d,1,6,w-2,h-6,'wood')
    rect(d,(2,h-7,w-3,h-4),'wood',3)
    for i,x in enumerate(range(3,w-7,10)):
        if i%3==2:
            rect(d,(x,7,x+8,18),'gold',3)
            rect(d,(x+1,8,x+7,15),'gold',1)
            for q in (2,4,6): d.point((x+q,10+i%2),fill=shade('gold',0))
        else:
            d.polygon([(x+2,3),(x+6,3),(x+8,9),(x+8,16),(x+6,19),(x+1,19),(x,16),(x,9)],fill=shade('gold',1),outline=shade('gold',3))
            d.line((x+2,5,x+5,5),fill=shade('gold',0))
            d.line((x+2,12,x+2,16),fill=shade('gold',0))
            rect(d,(x+3,11,x+6,13),'gold',0)
            d.point((x+4,12),fill=shade('gold',3))
        d.line((x,h-3,x+8,h-3),fill=shade('wood',2))
def press(d,w,h):
    stripe(d,1,2,w-2,h-4,'steel')
    for x in range(4,w-12,17):
        d.rounded_rectangle((x,6,x+12,h-6),radius=3,fill=shade('stone',1),outline=shade('steel',3))
        d.line((x+2,8,x+10,8),fill=shade('stone',0));d.line((x+10,10,x+10,h-8),fill=shade('steel',2))
    # fresh sheet feeding the roller through slats
    rect(d,(7,h-12,w-9,h-7),'stone',0)
    for x in range(9,w-9,7):d.point((x,h-9),fill=shade('stone',2))
    gauge(d,w-14,3,'steel')
def rolls(d,w,h):
    bench(d,0,7,w,h-7)
    for x in range(3,w-8,11):
        rect(d,(x,2,x+8,17),'stone',1);d.ellipse((x,1,x+8,6),fill=shade('stone',0),outline=shade('stone',3))
        d.ellipse((x+2,2,x+6,4),fill=shade('stone',2));d.line((x+1,6,x+1,15),fill=shade('stone',0))
def signals(d,w,h):
    stripe(d,1,2,w-2,h-4,'steel')
    rect(d,(5,6,w-7,h-11),'dark',3)
    # Actual route signal schematic: two tracks, switches and block lights
    for y in [10,19]:
        d.line((8,y,w-10,y),fill=shade('gold',1),width=2)
        for x in (12,w//2,w-16):d.ellipse((x-2,y-2,x+2,y+2),fill=shade('green' if y==10 else 'red',1),outline=shade('dark',3))
    d.line((w//2-8,10,w//2+5,19),fill=shade('gold',0))
    for x in range(8,w-8,8):rect(d,(x,h-8,x+3,h-6),'glass',1)
def lockmodel(d,w,h):
    basin(d,1,1,w-2,h-2)
    for x in [12,w-18]:
        rect(d,(x,6,x+6,h-6),'wood',2)
        for y in range(8,h-6,4):d.line((x,y,x+5,y),fill=shade('wood',1))
    rect(d,(w//2-3,10,w//2+3,20),'steel',1)
    fish(d,6,9,'green')
def harbor(d,w,h):
    # Fish packing rails, cold water trays and a weight scale.
    bench(d,0,1,w,h-1)
    for x in (3,25,47):
        basin(d,x,3,18,20);fish(d,x+4,11,'green')
    gauge(d,w-14,h-14,'steel')
def gear(d,w,h):
    stripe(d,1,1,w-2,h-2,'wood')
    rect(d,(3,3,w-4,h-5),'wood',3)
    for i,x in enumerate(range(5,w-6,11)):
        if i%2==0:
            d.ellipse((x,4,x+7,11),fill=shade('wood',1),outline=shade('wood',2))
            d.ellipse((x+2,6,x+5,9),outline=shade('wood',3))
            d.line((x+4,11,x+5,18),fill=shade('wood',0))
        else:
            d.line((x+2,3,x+2,17),fill=shade('wood',0))
            d.ellipse((x,13,x+6,20),outline=shade('wood',1),width=1)
            d.line((x+2,16,x+4,19),fill=shade('wood',2))
    d.line((3,h-6,w-4,h-6),fill=shade('wood',0))
    rect(d,(3,h-5,w-4,h-3),'wood',2)
def tanks(d,w,h):
    # Raised aquaculture tank: thick galvanised curb, glass sidewall,
    # water surface with broken ripple highlights, connected filter ports.
    stripe(d,1,1,w-2,h-2,'steel')
    rect(d,(4,4,w-5,h-6),'glass',2)
    for y in range(8,h-9,8):
        for x in range(7+(y%3),w-7,15):
            d.line((x,y,x+4,y),fill=shade('glass',1))
            d.point((x+1,y-1),fill=shade('glass',0))
    # Intake pipe and separated dark reed substrate make the tank read
    # as working hatchery equipment, not a flat aquarium poster.
    rect(d,(5,5,w-6,7),'glass',1)
    for x in (8,w-13):
        rect(d,(x,1,x+6,5),'steel',3)
        rect(d,(x+1,2,x+5,4),'steel',1)
        rect(d,(x+2,5,x+4,10),'glass',1)
        d.point((x+3,7),fill=shade('glass',0))
    fish(d,10,12,'gold',1)
    fish(d,w-24,18,'green',1)
    if h>40:
        fish(d,w//2-12,h//2+3,'gold',2)
        fish(d,12,h-21,'green',1)
        for x in (9,w-14,w//2):
            for dx in (-2,0,2):
                d.line((x,h-9,x+dx,h-19-(dx*dx)%5),fill=shade('green',2))
                d.point((x+dx,h-18-(dx*dx)%5),fill=shade('green',1))
        # Bubble chains below the oxygen manifold.
        for x in (15,w-22):
            for y in range(11,h-12,6):d.ellipse((x,y,x+2,y+2),outline=shade('glass',0))
    d.line((w//2,8,w//2,h-8),fill=shade('glass',1))
    rect(d,(2,h-6,w-3,h-3),'steel',2)
    for x in range(6,w-6,12):
        d.line((x,h-5,x+3,h-5),fill=shade('steel',0))
        d.point((x,h-4),fill=shade('steel',3))
def eggs(d,w,h):
    # Incubator with separate trays, thermostat and lamp strip.
    stripe(d,1,1,w-2,h-2,'steel')
    rect(d,(4,4,w-5,7),'gold',1)
    for x in range(5,w-7,11):d.line((x,5,x+5,5),fill=shade('gold',0))
    for y in (9,18):
        rect(d,(4,y,w-5,y+9),'glass',3)
        for x in range(6,w-5,7):
            d.ellipse((x,y+1,x+4,y+7),fill=shade('stone',0),outline=shade('gold',2))
            d.point((x+1,y+3),fill=shade('gold',1))
    rect(d,(5,h-3,w-6,h-1),'steel',2)
def lake_model(d,w,h):
    # Actual hand sculpted topographic model: broad basin with shallow marsh
    # bays, emergent islands, graded depth contour lines and access pin.
    stripe(d,1,1,w-2,h-2,'wood')
    rect(d,(4,4,w-5,h-5),'green',1)
    coast=[(10,8),(21,6),(35,7),(41,11),(55,8),(68,9),(w-10,17),(w-12,25),(w-9,36),(w-17,h-6),(51,h-8),(40,h-12),(27,h-9),(18,h-13),(11,h-10),(7,h//2),(11,h//3)]
    d.polygon(coast,fill=shade('glass',2),outline=shade('glass',3))
    # depth shelf and deep-water central basin follow lake morphology.
    shelf=[(14,10),(28,9),(38,10),(43,15),(57,11),(69,13),(w-14,19),(w-16,30),(w-14,37),(w-20,h-11),(52,h-13),(41,h-16),(28,h-13),(19,h-17),(13,h-14),(11,h//2),(15,h//3)]
    d.line(shelf+[shelf[0]],fill=shade('glass',0),width=1)
    deep=[(24,20),(40,17),(57,19),(69,26),(66,38),(54,45),(38,42),(27,35)]
    d.polygon(deep,fill=shade('glass',3))
    d.line(deep+[deep[0]],fill=shade('glass',1),width=1)
    for x,y in [(w//3,h//3),(w//2+8,h//2),(w//2-4,2*h//3)]:
        d.ellipse((x,y,x+6,y+4),fill=shade('green',0),outline=shade('green',3))
    for x,y in [(12,8),(8,h-8),(w-14,10),(w-10,h-8)]:
        d.ellipse((x-2,y-2,x+2,y+2),fill=shade('green',2),outline=shade('green',3))
    for x,y in [(17,16),(21,h-18)]:
        d.line((x,y,x,y-5),fill=shade('gold',3))
        rect(d,(x,y-5,x+4,y-3),'red',2)
    # Tiny native scale on the lower edge.
    d.line((w-27,h-4,w-8,h-4),fill=shade('wood',0))
    for x in (w-27,w-17,w-8):d.point((x,h-5),fill=shade('wood',0))
def sonar(d,w,h):
    bench(d,0,h-8,w,8,'steel')
    stripe(d,4,1,w-8,h-9,'steel')
    rect(d,(7,4,w-8,h-13),'glass',3)
    cx=w//2
    for rr in (4,8,12):d.arc((cx-rr,6,cx+rr,6+rr*2),0,180,fill=shade('green',1))
    d.line((cx,7,cx+8,18),fill=shade('glass',0))
def canoe(d,w,h):
    # Long, shallow hull under restoration, resting on wooden trestles. This
    # is a boat work bay, not a decorative house seating area.
    cy=h//2
    d.rectangle((1,1,w-2,h-2),outline=shade('steel',3),width=1)
    d.rectangle((3,3,w-4,h-4),outline=shade('steel',1),width=1)
    for x in range(4,w-5,8):
        d.line((x,2,x+3,2),fill=shade('gold',1))
        d.line((x,h-3,x+3,h-3),fill=shade('gold',1))
    for x in [w//4,w*3//4]:
        rect(d,(x-7,cy+6,x+7,cy+20),'wood',3)
        rect(d,(x-5,cy+7,x+5,cy+18),'wood',2)
        d.line((x-5,cy+8,x+5,cy+17),fill=shade('wood',0))
        d.line((x+5,cy+8,x-5,cy+17),fill=shade('wood',1))
    d.ellipse((5,cy-5,w-5,cy+15),fill=shade('stone',3))
    hull=[(3,cy),(11,cy-8),(22,cy-13),(w-23,cy-13),(w-12,cy-8),(w-4,cy),(w-12,cy+8),(w-23,cy+13),(22,cy+13),(11,cy+8)]
    d.polygon(hull,fill=shade('red',2),outline=shade('wood',3))
    inner=[(9,cy),(19,cy-7),(25,cy-10),(w-25,cy-10),(w-19,cy-7),(w-10,cy),(w-19,cy+7),(w-25,cy+9),(25,cy+9),(19,cy+7)]
    d.polygon(inner,fill=shade('wood',1),outline=shade('wood',3))
    for x in range(26,w-25,9):
        d.line((x,cy-9,x,cy+8),fill=shade('wood',3),width=2)
        d.line((x+2,cy-8,x+2,cy+7),fill=shade('wood',0))
    for x in (w//3,w*2//3):
        rect(d,(x-3,cy-9,x+3,cy+9),'wood',2)
        d.line((x-2,cy-8,x+2,cy-8),fill=shade('wood',0))
    d.line((24,cy-12,w-24,cy-12),fill=shade('red',0),width=1)
def ropes(d,w,h):
    # Deep wood-framed bench with recessed coils and hanging free ends.
    stripe(d,1,4,w-2,h-5,'wood')
    rect(d,(3,6,w-4,h-9),'wood',3)
    for i,x in enumerate(range(4,w-12,17)):
        for r in (0,2,4):
            d.ellipse((x+r,7+r,x+11-r,19-r),outline=shade('gold',1 if r%4==0 else 0))
        d.line((x+5,18,x+8,h-10),fill=shade('gold',1),width=2)
        d.point((x+8,h-10),fill=shade('gold',0))
    d.line((2,h-7,w-3,h-7),fill=shade('wood',0))
    rect(d,(2,h-6,w-3,h-3),'wood',2)
    for x in range(3,w-4,14):d.line((x,h-6,x,h-3),fill=shade('wood',3))
def cable_cabinet(d,w,h):
    stripe(d,2,2,w-4,h-2,'steel')
    for x in range(5,w-6,11):
        stripe(d,x,5,9,h-12,'steel')
        rect(d,(x+2,7,x+6,11),'dark',3)
        for j in (0,2):d.point((x+3+j,9),fill=shade('green',1))
        rect(d,(x+2,h-10,x+3,h-7),'gold',1)
    d.line((4,h-3,w-5,h-3),fill=shade('steel',3))
def storage(d,w,h):
    stripe(d,1,1,w-2,h-2,'wood')
    for y in [4,h//2]:
        d.line((3,y,w-4,y),fill=shade('wood',0))
        for x in range(4,w-6,11):
            crate(d,x,y+2,8,9,'wood')
def ice_bins(d,w,h):
    for x in range(2,w-10,16):
        stripe(d,x,5,14,h-8,'glass')
        rect(d,(x+2,7,x+11,13),'steel',0)
        d.line((x+2,8,x+10,8),fill=shade('glass',1))
        d.line((x+4,h-8,x+9,h-8),fill=shade('glass',3))
def worktable(d,w,h):
    # Shadowed steel/wood repair worktop, a vice and individually placed
    # tools. The dark apron beneath provides depth beyond the bare tabletop.
    bench(d,1,3,w-2,h-3,'wood')
    rect(d,(2,h-8,w-3,h-4),'wood',3)
    stripe(d,5,4,14,10,'steel')
    rect(d,(7,7,16,11),'steel',3)
    d.line((8,8,15,8),fill=shade('steel',1))
    d.line((10,13,10,17),fill=shade('steel',2),width=2)
    d.line((6,17,14,17),fill=shade('steel',1))
    for i,x in enumerate(range(22,w-7,11)):
        if i%2:
            d.line((x,5,x+5,13),fill=shade('steel',3),width=2)
            d.line((x+1,6,x+4,11),fill=shade('steel',1))
            d.ellipse((x+2,11,x+7,16),outline=shade('steel',3))
        else:
            rect(d,(x,4,x+6,8),'steel',3)
            d.line((x+3,8,x+3,17),fill=shade('gold',3),width=3)
            d.line((x+2,9,x+2,16),fill=shade('gold',1))
    rect(d,(w-18,h-15,w-8,h-10),'gold',2)
    d.line((w-17,h-14,w-9,h-14),fill=shade('gold',0))
    for x in range(6,w-5,14):d.line((x,h-6,x+6,h-6),fill=shade('wood',1))
def pack_shelves(d,w,h):
    stripe(d,1,1,w-2,h-2,'wood')
    for y in [3,16]:
        d.line((3,y+11,w-4,y+11),fill=shade('wood',3))
        for x in range(4,w-8,11):
            d.rounded_rectangle((x,y,x+8,y+10),radius=2,fill=shade('green',2),outline=shade('green',3))
            d.line((x+2,y+2,x+6,y+2),fill=shade('green',0))
            d.line((x+3,y,x+5,y),fill=shade('gold',1))
            d.line((x+2,y+7,x+6,y+7),fill=shade('wood',1))
def public_counter(d,w,h):
    # Cash register, counter with oak apron and invoice/display on its top.
    bench(d,0,7,w,h-7,'wood')
    stripe(d,6,2,16,15,'steel')
    rect(d,(9,4,18,9),'glass',3)
    d.line((10,5,17,5),fill=shade('glass',1))
    rect(d,(10,10,18,12),'steel',0)
    for x in range(11,18,2):d.point((x,11),fill=shade('steel',3))
    for x in range(24,w-8,11):
        rect(d,(x,3,x+7,13),'stone',0)
        for y in (5,8,11):d.line((x+2,y,x+5,y),fill=shade('steel',2))
    for x in range(4,w-4,12):d.line((x,h-6,x+7,h-6),fill=shade('wood',2))
def map_rack(d,w,h):
    # Each chart depicts a different route, not copies of the same squiggle.
    stripe(d,1,1,w-2,h-2,'wood')
    rect(d,(3,4,w-4,h-4),'wood',3)
    for i,x in enumerate(range(4,w-8,12)):
        rect(d,(x,5,x+9,h-6),'stone',0)
        if i%3==0:
            track=[(x+2,7),(x+7,10),(x+3,13),(x+6,16)]
        elif i%3==1:
            track=[(x+7,7),(x+3,10),(x+5,14),(x+2,17)]
        else:
            track=[(x+2,9),(x+4,8),(x+7,13),(x+5,17)]
        d.line(track,fill=shade('glass',2))
        d.point(track[0],fill=shade('stone',3))
        d.point(track[-1],fill=shade('stone',3))
        d.line((x+1,h-9,x+8,h-9),fill=shade('green',2))
    d.line((3,h-5,w-4,h-5),fill=shade('wood',1))
def paddle_rack(d,w,h):
    # Rack with a dark recess behind different paddle shapes and shaft
    # lengths. Blades are visibly flat and elongated, not round pegs.
    stripe(d,1,1,w-2,h-2,'wood')
    rect(d,(3,3,w-4,h-4),'wood',3)
    for i,x in enumerate(range(6,w-7,10)):
        y=4+i%2*3
        d.line((x+2,y,x+2,h-10),fill=shade('wood',0),width=2)
        d.line((x,y,x+5,y),fill=shade('gold',1))
        if i%2:
            blade=[(x+1,h-13),(x+4,h-13),(x+6,h-7),(x+4,h-4),(x,h-4),(x-1,h-7)]
        else:
            blade=[(x+1,h-12),(x+4,h-12),(x+5,h-7),(x+3,h-4),(x,h-4),(x-1,h-7)]
        d.polygon(blade,fill=shade('wood',1),outline=shade('wood',2))
        d.line((x+1,h-11,x+1,h-6),fill=shade('wood',0))
    d.line((3,h-3,w-4,h-3),fill=shade('wood',0))

# Public-facing palettes and exact collision-aware layouts. Each main exhibit
# uses a custom 32–64px panorama assembled from independent native tiles.
specs=[
 dict(key='Moor',name='MnWcnMoorheadGrainExchange',constant='MN_WCN_MOOR_GRAIN_EXCHANGE',town='MnMoorhead',door=[19,31],frontage=10,depth=6,offset=5,W=18,H=14,pal='northWorkshop',keys=['stone','wood','green','red','glass','gold','steel','dark'], objects=[(2,2,4,2,grain,'grainHoppers'),(10,2,4,2,grain_bags,'grainSacks'),(2,8,4,2,grain_bags,'sampleSacks'),(12,8,4,2,map_rack,'prairieSamples'),(14,4,2,2,storage,'grainCabinet'),(2,4,2,2,public_counter,'orderDesk')], reads=[(5,3,['GRAIN SORTER','Grain is sorted.','The light seeds','move to the top.']), (11,3,['RED RIVER SOIL','Dark river soil','feeds the roots.','The crop grows','on the prairie.'])], staff=[('SPRITE_MN_VAR_RICE_HARVESTER',8,6,'DOWN',['Welcome to the','OATLET EXCHANGE!','We stock stones','for crop POKEMON.']),('SPRITE_SCIENTIST',8,9,'LEFT',['A CROWSCARE keeps','the seed yard','clear of pests.'])],shop=['LEAF_STONE','SUN_STONE','GOLD_BERRY','HEAL_POWDER']),
 dict(key='Brainerd',name='MnWcnBrainerdLockworks',constant='MN_WCN_BRAINERD_LOCKWORKS',town='MnBrainerd',door=[35,19],frontage=6,depth=4,offset=1,W=16,H=12,pal='northStation',keys=['stone','steel','green','red','glass','gold','wood','dark'],objects=[(2,2,4,2,signals,'signalPanel'),(10,2,4,2,lockmodel,'lockModel'),(2,6,4,2,worktable,'relayBench'),(12,6,2,2,cable_cabinet,'relayCabinet'),(12,8,2,2,public_counter,'partsDesk')],reads=[(3,3,['RAIL SIGNALS','Green means the','next block is','clear. Red means','the track is held.']), (11,3,['LOCK MODEL','The gate closes.','Water rises to','the next level.'])],staff=[('SPRITE_MN_VAR_TUNNEL_ENGINEER',8,5,'DOWN',['We fix signal','lamps and locks.','A healthy crew','is a safe crew.']),('SPRITE_SUPER_NERD',11,8,'LEFT',['The same relay','can switch a gate','or a track.'])],shop=['PARLYZ_HEAL','X_ACCURACY','X_SPEED','ESCAPE_ROPE']),
 dict(key='Marais',name='MnWcnGrandMaraisHarborCooperative',constant='MN_WCN_MARAIS_HARBOR_COOP',town='MnGrandMarais',door=[31,5],frontage=6,depth=4,offset=1,W=16,H=12,pal='northTackle',keys=['stone','wood','green','red','glass','gold','steel','dark'],objects=[(2,2,4,2,harbor,'packingRail'),(10,2,4,2,gear,'netRack'),(2,6,4,2,ice_bins,'coldBins'),(12,6,2,2,storage,'shippingCrates'),(2,8,2,2,public_counter,'buyingDesk')],reads=[(3,3,['CATCH TABLE','Cold trays keep','the catch fresh.','The small ones','go back alive.']), (11,3,['HARBOR BUOYS','Red markers warn','boats away from','rocks. Fog makes','them hard to see.'])],staff=[('SPRITE_MN_VAR_HARBOR_MECHANIC',8,5,'DOWN',['Harbor co-op!','The crews share','gear and supplies.']),('SPRITE_MN_VAR_ICE_ANGLER_F',11,8,'LEFT',['A lake gale can','rise in minutes.','Pack before you','leave the shore.'])],shop=['HEAVY_BALL','ULTRA_BALL','HYPER_POTION','FULL_HEAL']),
 dict(key='Leech',name='MnWcnLeechLakeHatcheryLab',constant='MN_WCN_LEECH_HATCHERY_LAB',town='MnLeechLake',door=[19,13],frontage=8,depth=6,offset=3,W=18,H=14,pal='northGallery',keys=['stone','glass','green','red','steel','gold','wood','dark'],objects=[(2,2,6,4,tanks,'broodTank'),(10,2,4,2,eggs,'eggIncubator'),(2,8,4,2,tanks,'fryTank'),(12,8,4,2,sonar,'waterBench'),(14,4,2,2,cable_cabinet,'filterControls'),(2,10,2,2,public_counter,'sampleDesk')],reads=[(7,5,['BROOD TANK','Fish POKEMON can','lay eggs here.','Clear, cool water','helps them thrive.']), (11,3,['INCUBATOR','The trays let','water circulate','around each egg.'])],staff=[('SPRITE_MN_VAR_FOSSIL_RESEARCHER',8,6,'DOWN',['The hatchery','cares for young','fish POKEMON.','Need field gear?']),('SPRITE_MN_VAR_WILDLIFE_RANGER',8,9,'LEFT',['We release the','young in reeds,','away from large','predators.'])],shop=['WATER_STONE','LURE_BALL','SUPER_REPEL']),
 dict(key='Mille',name='MnWcnMilleLacsObservatory',constant='MN_WCN_MILLE_LAKE_OBSERVATORY',town='MnMilleLacs',door=[17,7],frontage=8,depth=6,offset=3,W=16,H=12,pal='northGallery',keys=['stone','glass','green','red','wood','gold','steel','dark'],objects=[(4,2,6,4,lake_model,'lakeRelief'),(12,2,2,2,sonar,'sonarDesk'),(2,6,2,2,map_rack,'depthCharts'),(12,6,2,2,public_counter,'surveyConsole')],reads=[(6,5,['LAKE MODEL','This shallow bay','freezes first.','The deeper middle','stays warm longer.']), (12,3,['SONAR','A pulse returns','from the lake bed.','The delay reveals','the water depth.'])],staff=[('SPRITE_MN_VAR_WEATHER_WATCHER',8,7,'DOWN',['The observatory','maps deep water.','We sell gear for','safe field work.']),('SPRITE_MN_VAR_PARK_RANGER',11,8,'LEFT',['Look for fishing','holes in winter.','The birds visit','the island too.'])],shop=['LURE_BALL','SUPER_REPEL','ICE_HEAL','FULL_HEAL']),
 dict(key='Detroit',name='MnWcnDetroitShorecraftExchange',constant='MN_WCN_DETROIT_SHORECRAFT',town='MnDetroitLakes',door=[7,17],frontage=6,depth=4,offset=5,W=16,H=12,pal='northWorkshop',keys=['stone','wood','green','red','glass','gold','steel','dark'],objects=[(2,2,6,4,canoe,'repairCanoe'),(10,2,4,2,paddle_rack,'paddleRack'),(2,6,4,2,worktable,'repairBench'),(12,6,2,2,ropes,'dryRopeBench'),(12,8,2,2,public_counter,'repairCounter')],reads=[(7,5,['CANOE RIBS','Curved ribs hold','the hull in shape.','Wet wood bends','without cracking.']), (11,3,['PADDLE RACK','A broad blade','moves more water.','A narrow blade','is easier to use.'])],staff=[('SPRITE_MN_VAR_CANOE_GUIDE',8,5,'DOWN',['Shorecraft!','We repair canoes','and carry field','supplies.']),('SPRITE_FISHER',11,8,'LEFT',['A dry line and','good knot keep','your gear safe.'])],shop=['ESCAPE_ROPE','CLEANSE_TAG','GREAT_BALL','REVIVE']),
 dict(key='Ely',name='MnWcnElyPortageWorkshop',constant='MN_WCN_ELY_PORTAGE_WORKSHOP',town='MnEly',door=[21,27],frontage=6,depth=4,offset=1,W=16,H=12,pal='northTackle',keys=['stone','wood','green','red','glass','gold','steel','dark'],objects=[(2,2,4,2,map_rack,'portageCharts'),(10,2,4,2,paddle_rack,'outfitterTools'),(2,6,4,2,ropes,'packHarness'),(12,6,2,2,pack_shelves,'expeditionPacks'),(12,8,2,2,public_counter,'equipmentCounter')],reads=[(3,3,['PORTAGE MAPS','Carry paths join','the small lakes.','Follow the marked','trails between.']), (11,3,['PACK HARNESS','Keep heavy gear','close to the back.','Tie loose straps','before you walk.'])],staff=[('SPRITE_MN_VAR_BACKCOUNTRY_GUIDE',8,5,'DOWN',['The portage shop','packs for long','northwood trips.','Stock up here.']),('SPRITE_MN_VAR_FIELD_RANGER',11,8,'LEFT',['Winter ice can','hide the shore.','Never run onto','a fishing hole.'])],shop=['MAX_REPEL','FULL_RESTORE','ULTRA_BALL','ESCAPE_ROPE'])
]

# 3x5 original pixel font. Native title boards are walk-map wall art.
fonts={
'A':['010','101','111','101','101'],'B':['110','101','110','101','110'],'C':['011','100','100','100','011'],'D':['110','101','101','101','110'],'E':['111','100','110','100','111'],'F':['111','100','110','100','100'],'G':['011','100','101','101','011'],'H':['101','101','111','101','101'],'I':['111','010','010','010','111'],'J':['001','001','001','101','010'],'K':['101','101','110','101','101'],'L':['100','100','100','100','111'],'M':['101','111','111','101','101'],'N':['101','111','111','111','101'],'O':['010','101','101','101','010'],'P':['110','101','110','100','100'],'Q':['010','101','101','110','011'],'R':['110','101','110','101','101'],'S':['011','100','010','001','110'],'T':['111','010','010','010','010'],'U':['101','101','101','101','111'],'V':['101','101','101','101','010'],'W':['101','101','111','111','101'],'X':['101','101','010','101','101'],'Y':['101','101','010','010','010'],'Z':['111','001','010','100','111'],' ':['000']*5}
titles={'Moor':'OATLET EXCHANGE','Brainerd':'SIGNAL LOCKWORKS','Marais':'HARBOR CO-OP','Leech':'LAKE HATCHERY','Mille':'LAKE OBSERVATORY','Detroit':'SHORECRAFT','Ely':'PORTAGE WORKS'}
def title_art(d,w,h,txt,k='steel'):
    stripe(d,1,2,w-2,h-4,k)
    # centred original native lettering, gold highlight on the frame
    txt=txt.replace('-',' ');x=(w-len(txt)*4+1)//2
    for a,letter in enumerate(txt):
        for y,row in enumerate(fonts.get(letter,fonts[' '])):
            for z,b in enumerate(row):
                if b=='1':d.point((x+a*4+z,6+y),fill=shade(k,0))
def walls(d,w,h,k='stone',side='back'):
    # Quiet wall panels, thin crown bead and crisp dark skirting. Real
    # vertical trim left/right breaks the formerly endless bright bricks.
    rect(d,(0,0,w-1,h-1),k,2)
    if side=='back':
        rect(d,(0,0,w-1,2),k,3)
        d.line((0,3,w-1,3),fill=shade(k,1))
        rect(d,(1,5,w-2,11),k,2)
        d.line((1,5,w-2,5),fill=shade(k,1))
        d.line((1,6,1,10),fill=shade(k,1))
        d.line((0,12,w-1,12),fill=shade(k,3))
        d.line((0,13,w-1,13),fill=shade(k,1))
        rect(d,(0,14,w-1,15),k,3)
    elif side=='front':
        rect(d,(0,0,w-1,3),k,3)
        d.line((0,4,w-1,4),fill=shade(k,1))
        rect(d,(0,5,w-1,11),k,2)
        d.line((0,11,w-1,11),fill=shade(k,3))
        d.line((0,13,w-1,13),fill=shade(k,1))
        rect(d,(0,14,w-1,15),k,3)
    else:
        edge=0 if side=='left' else w-1
        inner=w-2 if side=='left' else 1
        d.line((edge,0,edge,h-1),fill=shade(k,3))
        d.line((inner,0,inner,h-1),fill=shade(k,3))
        d.line((inner-1 if side=='left' else inner+1,0,inner-1 if side=='left' else inner+1,h-1),fill=shade(k,1))
        for y in (0,8):d.line((2,y,w-3,y),fill=shade(k,3))
def window(d,w,h,k='wood',lake=False):
    rect(d,(0,0,w-1,h-1),k,2)
    rect(d,(1,0,w-2,h-3),k,3)
    rect(d,(2,1,w-3,h-4),'glass',2)
    d.line((3,2,w-4,2),fill=shade('glass',0));d.line((3,3,w-4,3),fill=shade('glass',1))
    if lake:
        d.line((3,9,w-4,9),fill=shade('glass',1));d.line((4,10,w-5,10),fill=shade('glass',0))
    else:
        d.polygon([(3,11),(6,5),(9,11)],fill=shade('green',2))
        d.polygon([(8,11),(11,6),(w-4,11)],fill=shade('green',3))
    d.line((w//2,1,w//2,h-4),fill=shade(k,3));d.line((3,h-3,w-4,h-3),fill=shade(k,0))
    rect(d,(0,h-2,w-1,h-1),k,3)

def wall_display(d,w,h,k,side):
    # Wall finish only: tiny diagram/cubby artwork on the same solid
    # wall course, not additional furniture or interactive objects.
    theme={'Moor':'gold','Brainerd':'steel','Marais':'glass','Leech':'green','Mille':'glass','Detroit':'wood','Ely':'green'}[k]
    stripe(d,1,1,w-2,h-2,theme)
    if k in ('Brainerd','Marais','Mille','Ely'):
        for i,x in enumerate(range(5,w-5,16)):
            rect(d,(x,4,x+12,11),theme,3)
            if k=='Brainerd':
                d.line((x+1,6,x+11,6),fill=shade('steel',1))
                d.line((x+1,10,x+7,10,x+10,7),fill=shade('steel',0))
                d.point((x+4,5),fill=shade('green',0))
            elif k=='Marais':
                d.line((x+1,5,x+4,7,x+7,5,x+11,8),fill=shade('glass',1))
                d.line((x+1,10,x+11,10),fill=shade('glass',0))
            elif k=='Mille':
                d.ellipse((x+1,5,x+10,10),outline=shade('glass',1))
                d.ellipse((x+3,6,x+8,9),outline=shade('glass',0))
            else:
                d.line((x+1,6,x+5,9,x+9,5,x+11,6),fill=shade('green',0))
                d.point((x+5,9),fill=shade('green',1))
    elif k=='Moor':
        for x in range(5,w-5,14):
            if side==0:
                for xx,yy in [(0,5),(3,6),(6,5),(1,9),(5,9)]:
                    d.ellipse((x+xx,yy,x+xx+2,yy+2),fill=shade(theme,0),outline=shade(theme,2))
            else:
                rect(d,(x,4,x+9,11),theme,0)
                for yy in (6,8,10):d.line((x+2,yy,x+7,yy),fill=shade(theme,2))
    elif k=='Leech':
        for x in range(5,w-7,12):
            rect(d,(x,4,x+8,11),theme,3)
            d.line((x+2,5,x+2,9,x+6,9),fill=shade(theme,1))
            d.point((x+6,5),fill=shade(theme,0))
    else:
        for i,x in enumerate(range(5,w-5,10)):
            if side:
                d.line((x,4,x+5,11),fill=shade(theme,0),width=2)
                d.line((x+1,4,x+3,7),fill=shade(theme,3))
            else:
                d.arc((x,4,x+8,11),0,180,fill=shade(theme,0),width=1)
                d.line((x+4,5,x+4,10),fill=shade(theme,1))

def rug(d,w,h,k='green',mode=0,base='stone',style='slab'):
    # Grounded painted circulation strip: native floor still visible,
    # just two inlaid lane edges and tiny direction marks. Tile across
    # connected walking cells rather than creating a rectangular "table".
    rect(d,(0,0,w-1,h-1),base,1)
    for y in range(0,h,16):
        for x in range(0,w,16):
            d.line((x,y,x+15,y),fill=shade(base,2))
            if style=='plank':
                d.line((x,y+8,x+15,y+8),fill=shade(base,2))
            else:d.line((x,y,x,y+15),fill=shade(base,2))
    for x in (1,w-2):
        d.line((x,0,x,h-1),fill=shade(base,2),width=1)
        for y in range(4,h-3,12):d.line((x,y,x,y+2),fill=shade(base,0))
    for x in (w//2-8,w//2+8):
        y=h//2
        d.line((x-2,y+2,x,y-2,x+2,y+2),fill=shade(base,2))
    # A few safety-colored studs, placed where the aisle meets equipment.
    if k!=base:
        for x in (5,w-6):
            d.rectangle((x-1,12,x+1,15),fill=shade(k,1))
def floor(d,w,h,k='stone',variant=0,style='slab'):
    # Larger quiet surfaces; contrast reserved for exhibit edges and wear.
    rect(d,(0,0,w-1,h-1),k,1)
    if style=='plank':
        # Long, narrow floorboards. No bright repetitive checker or
        # dashed floor-wide highlights; occasional fine grain only.
        for y in (0,8):
            d.line((0,y,w-1,y),fill=shade(k,2))
            x=(variant*9+y*3)%16
            d.line((x,y+1,x,y+7),fill=shade(k,2))
            if (x+3)%16<w-2:d.line(((x+3)%16,y+3,(x+3)%16+1,y+3),fill=shade(k,0))
        return
    if style=='lab':
        # Pale epoxy panels on wide square bays; the fine edge is washed
        # out at room scale while the tank and wet aisle stand out.
        d.line((0,0,w-1,0),fill=shade(k,2))
        d.line((0,1,0,h-1),fill=shade(k,2))
        d.line((1,1,w-2,1),fill=shade(k,0))
        if variant:d.point((12,12),fill=shade(k,0))
        else:d.point((4,10),fill=shade(k,2))
        return
    if style=='gallery':
        # Honed stone squares with restrained inset edge, no checkerboard.
        d.line((0,0,w-1,0),fill=shade(k,2));d.line((0,0,0,h-1),fill=shade(k,2))
        d.line((1,1,w-2,1),fill=shade(k,0))
        d.point((13 if variant else 5,12),fill=shade(k,2))
        return
    # Concrete slabs, lightly worn. Brainerd/Moorhead retain distinct
    # colors and have real warning stripes only at their visitor zone.
    d.line((0,0,w-1,0),fill=shade(k,2))
    x=0 if not variant else 8
    d.line((x,1,x,h-1),fill=shade(k,2))
    for a,b in ((3,7),(10,12)):
        d.point(((a+variant*5)%16,b),fill=shade(k,2))

def flush_detail(d,w,h,k,base):
    # Recessed utility detail completely flush with the walking floor:
    # drainage grilles at work bays or surveying plate at the observatory.
    rect(d,(0,0,w-1,h-1),base,1)
    d.line((0,0,w-1,0),fill=shade(base,2))
    d.line((0,0,0,h-1),fill=shade(base,2))
    if k=='Mille':
        d.ellipse((3,3,12,12),outline=shade(base,2))
        d.line((7,3,7,12),fill=shade(base,2))
        d.line((3,7,12,7),fill=shade(base,2))
        d.polygon([(7,4),(6,8),(8,7)],fill=shade(base,0))
    elif k in ('Moor','Brainerd','Leech','Marais'):
        rect(d,(3,3,12,12),base,2)
        d.line((3,3,12,3),fill=shade(base,0))
        for y in range(5,12,2):d.line((5,y,10,y),fill=shade(base,3))
    else:
        # Flush brass workshop utility cover in the cedar floor.
        d.rectangle((3,4,12,11),outline=shade(base,2))
        d.line((4,5,11,5),fill=shade(base,0))
        d.point((5,9),fill=shade(base,3));d.point((10,9),fill=shade(base,3))
for s in specs:
    keys=s['keys'];k=s['key'];p='Wcn'+k+'Palette';art['palettes'][p]=palette(keys)
    W,H=s['W'],s['H']
    motif_tiles={}
    def asset(label,w,h,fn,bg='stone'):
        a,im=motif(k+label,w,h,keys,fn,bg)
        motif_tiles[label]=(a,im);return a
    wallkey={'Moor':'red','Brainerd':'steel','Marais':'glass','Leech':'green','Mille':'steel','Detroit':'wood','Ely':'green'}[k]
    floorkey={'Moor':'stone','Brainerd':'steel','Marais':'wood','Leech':'steel','Mille':'stone','Detroit':'wood','Ely':'wood'}[k]
    floorstyle={'Moor':'slab','Brainerd':'slab','Marais':'plank','Leech':'lab','Mille':'gallery','Detroit':'plank','Ely':'plank'}[k]
    for side in ('back','front','left','right'):
        asset(side,1,1,lambda d,w,h,side=side:walls(d,w,h,wallkey,side))
    for v in (0,1):asset('floor'+str(v),1,1,lambda d,w,h,v=v:floor(d,w,h,floorkey,v,floorstyle))
    back=motif_tiles['back'][0][0][0];left=motif_tiles['left'][0][0][0];right=motif_tiles['right'][0][0][0];front=motif_tiles['front'][0][0][0]
    rows=[['.' for _ in range(W)]for _ in range(H)]
    for x in range(W):rows[0][x]=rows[1][x]=back;rows[H-2][x]=rows[H-1][x]=front
    for y in range(2,H-2):rows[y][0]=left;rows[y][-1]=right
    door=(W//2)&~1
    for y in (H-2,H-1):
        rows[y][door]=rows[y][door+1]='.'
    # Native title board is 4–5 tiles and spans centre of back wall.
    tit=asset('title',5,1,lambda d,w,h:title_art(d,w,h,titles[k],'wood' if k in ('Moor','Detroit','Ely','Marais') else 'steel'))
    for i,t in enumerate(tit[0]):rows[0][(W-5)//2+i]=t
    # Glazed rear wall bays, each uses real native wall (never pretend doors).
    windows=asset('rearWindow',1,1,lambda d,w,h:window(d,w,h,'wood' if k in ('Moor','Detroit','Ely','Marais') else 'steel',k in ('Marais','Leech','Mille')))
    for x in (2,3,W-4,W-3):rows[0][x]=windows[0][0]
    # Theme-specific wall diagrams are on the existing solid back
    # wall row. Native collision, role, and standing fixtures do not move.
    for side,x in enumerate((2,W-6)):
        panel=asset('backDisplay'+str(side),4,1,lambda d,w,h,side=side:wall_display(d,w,h,k,side))
        for i,t in enumerate(panel[0]):rows[1][x+i]=t
    # Room identity in the entrance: navigation strips and big walkable floor
    # rugs beneath the public viewing lanes, not an undifferentiated empty hall.
    rugkey={'Moor':'gold','Leech':'glass','Mille':'glass','Brainerd':'steel','Marais':'wood','Detroit':'wood','Ely':'green'}[k]
    r=asset('visitorRug',4,2,lambda d,w,h:rug(d,w,h,rugkey,1 if k in ('Moor','Leech','Brainerd') else 2 if k in ('Marais','Detroit') else 0,floorkey,floorstyle))
    # Continuous marked floor lane from the public entrance to the
    # principal display. Existing exhibits overwrite their own tiles below.
    for y in range(6 if k in ('Leech','Mille','Detroit') else 4,H-2):
        for xx in range(4):rows[y][W//2-2+xx]='.'+r[y%2][xx]
    for x,y,w,h,fn,name in s['objects']:
        cells=asset(name,w,h,fn,floorkey)
        for yy,r in enumerate(cells):
            for xx,t in enumerate(r):rows[y+yy][x+xx]=t
    # Small floor fixtures mark working areas without adding obstruction.
    # Only existing walkable, non-staff positions are altered visually.
    flush=asset('floorFlush',1,1,lambda d,w,h:flush_detail(d,w,h,k,floorkey),floorkey)[0][0]
    fittings={
        'Moor':[(5,6),(13,10)],'Brainerd':[(3,5),(11,9)],
        'Marais':[(5,5),(10,8)],'Leech':[(3,6),(14,6)],
        'Mille':[(3,5),(11,5)],'Detroit':[(4,8),(10,5)],
        'Ely':[(5,8),(10,7)]
    }[k]
    staffspots={(x,y) for _,x,y,_,_ in s['staff']}
    for x,y in fittings:
        assert rows[y][x].startswith('.') and (x,y) not in staffspots,(k,x,y)
        rows[y][x]='.'+flush
    # high quality floor shading, one step toward doorway, exact FLOOR.
    # Walkable teal entry mat using native row appearance rather than a block.
    mat=asset('entry',2,2,lambda d,w,h:(rect(d,(0,0,w-1,h-1),'green',3),rect(d,(1,1,w-2,h-2),'green',1),d.rectangle((3,3,w-4,h-4),outline=shade('green',0)),d.line((6,h-4,w-6,h-4),fill=shade('green',2))))
    for yy in range(2):
        for xx in range(2):rows[H-2+yy][door+xx]='.'+mat[yy][xx]
    # Explicit native mask preflight, all published resident/readahead cells valid.
    permitted={0,1,2,3,4,5,8,10,11,15}
    for y in range(0,H,2):
        for x in range(0,W,2):
            mask=sum((not rows[y+q//2][x+q%2].startswith('.'))<<q for q in range(4))
            assert mask in permitted,(k,x,y,mask)
    staff=[dict(sprite=sprite,at=[x,y],facing=facing,pages=[text[i:i+2] for i in range(0,len(text),2)]) for sprite,x,y,facing,text in s['staff']]
    signs=[dict(at=[x,y],pages=[text[i:i+2] for i in range(0,len(text),2)])for x,y,text in s['reads']]
    for r in staff:assert rows[r['at'][1]][r['at'][0]].startswith('.'),(k,r)
    for r in signs:assert not rows[r['at'][1]][r['at'][0]].startswith('.'),(k,r)
    rooms.append(dict(name=s['name'],constant=s['constant'],town=s['town'],door=s['door'],frontage=s['frontage'],depth=s['depth'],offset=s['offset'],palette=p,floor=[motif_tiles['floor0'][0][0][0],motif_tiles['floor1'][0][0][0]],rows=[' '.join(r) for r in rows],residents=staff,signs=signs,quest=None,shop=dict(id='MART_WCN_'+k.upper(),stock=s['shop'])))
    # Preview from the exact native tile/palette format, not a concept art mock.
    im=Image.new('RGB',(W*16,H*16));pal=[list(map(rgb,ramps[z])) for z in keys]
    for y,row in enumerate(rows):
        for x,raw in enumerate(row):
            name=rooms[-1]['floor'][(x+y)%2] if raw=='.' else raw.lstrip('.')
            tile=art['tiles'][name]
            for v in range(16):
                for u in range(16):im.putpixel((x*16+u,y*16+v),pal[int(tile['inks'][v//8*2+u//8])][int(tile['rows'][v][u])])
    im.save(OUT/f'.preview-{k}.png')
(OUT/'room-plans.json').write_text(json.dumps(rooms,indent=2)+'\n')
(OUT/'room-art.json').write_text(json.dumps(art,separators=(',',':'))+'\n')
