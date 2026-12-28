"""Distinct river exhibits on the exact original archive cabinet footprints."""
from pathlib import Path
from PIL import Image, ImageDraw
import json
ROOT=Path(__file__).resolve().parents[4]
src=json.loads((ROOT/"planning/minnesota/revisions/world-city-south/art.json").read_text())
pal=json.loads((ROOT/"planning/minnesota/revisions/rooms-v01/northern-districts.json").read_text())["palettes"]["northGallery"]
rooms=json.loads((ROOT/"planning/minnesota/revisions/world-city-south/rooms.json").read_text())
room=next(r for r in rooms if r["name"]=="MnStPaulRiverArchive")
def panel(w):
    a=Image.new("L",(w,32),3); d=ImageDraw.Draw(a)
    d.rectangle((1,1,w-2,28),fill=2)
    d.rectangle((2,2,w-3,25),fill=0,outline=1)
    d.line((3,26,w-4,26),fill=3)
    d.rectangle((1,28,w-2,29),fill=1)
    for x in (3,w-4):
        d.point((x,3),fill=3);d.point((x,24),fill=3)
    return a,d
def frame(d,x0,x1,y0=5,y1=23):
    d.rectangle((x0,y0,x1,y1),fill=1,outline=3)
    d.line((x0+2,y0+2,x1-2,y0+2),fill=0)
# Original flood record filing cabinet: actual stacked books and tagged charts.
records,d=panel(64);frame(d,5,25);frame(d,29,58)
for x,w,h in [(7,4,13),(12,3,11),(16,6,12),(23,1,10)]:
    d.rectangle((x,22-h,x+w,21),fill=2,outline=3)
    d.line((x+1,22-h+2,x+w-1,22-h+2),fill=0)
for y in [8,14,20]:
    d.rectangle((31,y,56,y+3),fill=2,outline=3)
    d.line((33,y+1,47,y+1),fill=0);d.rectangle((49,y+1,53,y+1),fill=1)
# Blueprints: open architectural folio, overlay scale drawing of two spans.
plans,d=panel(64)
d.polygon([(6,6),(29,8),(32,10),(36,8),(57,6),(57,22),(36,24),(32,23),(5,22)],fill=0,outline=3)
d.line((32,10,32,23),fill=2)
for x in range(8,58,5):
    d.line((x,10,x,20),fill=1)
d.line((8,17,55,17),fill=3,width=2)
for x in [10,25,39,53]:
    d.line((x,10,x,21),fill=3)
for x in [10,25,39]:
    d.arc((x,10,x+15,21),180,360,fill=2)
d.line((7,21,27,21),fill=2);d.line((37,22,55,20),fill=2)
# Center hydrograph model: curving river basin, actual tributaries, contour
# edges, road/bridge crossings and scale key, no letters too tiny to read.
mapa,d=panel(96)
d.rectangle((5,4,90,24),fill=1,outline=3)
for pts in [
 [(7,9),(18,10),(28,8),(37,9)],
 [(10,13),(21,14),(29,12),(34,12)],
 [(51,8),(62,9),(71,7),(83,8),(89,7)],
 [(54,14),(65,14),(75,12),(87,13)],
 [(7,21),(21,20),(28,22)],[(57,22),(67,20),(77,22),(88,21)]
]:d.line(pts,fill=2)
r=[(8,6),(20,8),(28,17),(39,21),(50,18),(56,10),(66,8),(75,17),(86,22)]
d.line(r,fill=3,width=7,joint="curve")
d.line(r,fill=0,width=3,joint="curve")
d.line([(25,5),(27,10),(28,17)],fill=3,width=3);d.line([(25,5),(27,10),(28,17)],fill=0)
d.line([(66,5),(66,8)],fill=0,width=2)
for x,y in [(32,18),(59,10),(80,19)]:
    d.line((x-2,y+3,x+3,y-3),fill=2,width=2)
    d.point((x+2,y-3),fill=3)
d.line((10,23,21,23),fill=3);d.line((10,22,10,24),fill=3);d.line((21,22,21,24),fill=3)
# Historic stone-pier steel truss bridge model, individual braced bays.
bridge,d=panel(64)
d.rectangle((5,20,58,23),fill=2)
for x,w in [(11,5),(30,5),(49,5)]:
    d.rectangle((x,17,x+w,24),fill=1,outline=3)
    d.line((x,20,x+w,20),fill=2)
d.line((5,17,58,17),fill=3,width=2)
d.line((7,8,56,8),fill=3,width=2)
for x in [7,17,27,37,47,56]:
    d.line((x,8,x,17),fill=2,width=2)
for a,b in zip([7,17,27,37,47],[17,27,37,47,56]):
    d.line((a,8,b,17),fill=3);d.line((a,17,b,8),fill=3)
d.line((6,18,57,18),fill=0)
# Port ledger display: distinct open ruled book, mooring hook and seal stamp.
ledger,d=panel(64)
d.polygon([(5,7),(24,5),(32,8),(40,5),(58,7),(58,21),(40,23),(32,22),(24,23),(5,21)],fill=0,outline=3)
d.line((32,8,32,21),fill=2)
for y in [10,13,16,19]:
    d.line((8,y,26,y),fill=2);d.line((37,y,54,y),fill=2)
d.line((20,8,20,20),fill=1);d.line((45,8,45,20),fill=1)
d.ellipse((46,18,53,24),fill=2,outline=3);d.ellipse((48,20,51,22),outline=0)
d.line((8,23,14,19),fill=3,width=1)
art={}
for prefix,a,ink in [("SouthRiverFiles",records,1),("SouthBridgeFiles",plans,1),("SouthFloodMap",mapa,2),("SouthBridgeModel",bridge,6),("SouthPortLedger",ledger,1)]:
    for y in range(2):
        for x in range(a.width//16):
            name=f"archive_{prefix}_{x}_{y}";crop=a.crop((x*16,y*16,x*16+16,y*16+16))
            art[name]={"inks":str(ink)*4,"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
# Two understated limestone mosaic gallery runners replace tile-sized squares.
# Their border curves echo the actual river table, without mimicking encounter
# or interaction markers. Same tile-resolution walkable source cells.
for band in range(2):
    strip=Image.new("L",(160,32),0); sd=ImageDraw.Draw(strip)
    sd.rectangle((0,0,159,31),fill=1)
    sd.rectangle((2,2,157,29),fill=0)
    sd.line((2,4,157,4),fill=2);sd.line((2,27,157,27),fill=2)
    sd.line((2,6,157,6),fill=1);sd.line((2,25,157,25),fill=1)
    for y in (9,17,23):
        sd.line((2,y,157,y),fill=1)
        for x in range(10+(y*5+band*3)%13,158,18):sd.line((x,y,x,max(7,y-7)),fill=1)
    # Sparse little alternating stone flecks, deliberately low contrast.
    for x in range(8,155,9):
        y=10+(x*7+band*2)%13
        sd.point((x,y),fill=1)
    for y in range(2):
        for x in range(10):
            crop=strip.crop((x*16,y*16,x*16+16,y*16+16))
            art[f"archive_walk_{band}_{x}_{y}"]={"inks":"0000","rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":art,"rooms":{}},indent=2)+"\n")
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,v in enumerate(row):
            c=pal[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3]
            a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
    return a
if __name__=="__main__":
    import sys
    old=Image.open(sys.argv[1]).convert("RGB");new=old.copy()
    assert old.size==(256,224)
    count=0
    for y,row in enumerate(room["rows"]):
        for x,name in enumerate(row.split()):
            replacement="archive_"+name
            if name.startswith(".SouthRiverWalk") and 3<=x<=12 and y in (4,5,8,9):
                replacement=f"archive_walk_{int(y>=8)}_{x-3}_{y%2}"
                name=name[1:]
            if replacement not in art:continue
            assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(src["tiles"][name]).tobytes(),name
            new.paste(render(art[replacement]),(x*16,y*16));count+=1
    assert count==84
    out=Image.new("RGB",(1048,480),"#101c2e");d=ImageDraw.Draw(out)
    d.text((8,7),"Historical native terrain",fill="white");d.text((528,7),"Exact source projection",fill="white")
    out.paste(old.resize((512,448),Image.Resampling.NEAREST),(8,24));out.paste(new.resize((512,448),Image.Resampling.NEAREST),(528,24))
    out.save(ROOT/"target-river-archive-comparison.png")
    print("84 exact old full native 16px matches")
