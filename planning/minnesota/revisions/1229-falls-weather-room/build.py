"""Four native weather station instruments, exact original 16px cells."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
folder=root/"planning/minnesota/revisions/rooms-v01"
district=json.loads((folder/"northern-districts.json").read_text())
homes=json.loads((folder/"brainerd-homes.json").read_text())
pal=district["palettes"]["northStation"]
def rgb(v):return tuple((c<<3)|(c>>2) for c in v)
def render(t):
    out=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            idx=int(t["inks"][(y//8)*2+x//8]);out.putpixel((x,y),rgb(pal[idx][int(c)*3:int(c)*3+3]))
    return out
def canvas(w):
    a=Image.new("L",(w,32),0);d=ImageDraw.Draw(a)
    # raised instrument cabinet, its front and top plane are visibly separate
    d.polygon([(1,5),(6,1),(w-4,1),(w-1,5),(w-1,27),(w-4,31),(2,31),(0,27),(0,6)],fill=2,outline=3)
    d.rectangle((3,5,w-4,16),fill=1,outline=3)
    d.line((4,6,w-5,6),fill=0)
    d.polygon([(3,17),(w-4,17),(w-2,23),(1,23)],fill=0,outline=3)
    d.rectangle((2,24,w-3,28),fill=2,outline=3)
    d.line((3,29,w-4,29),fill=1)
    for x in range(7,w-3,14):d.line((x,25,x+5,25),fill=1);d.point((x+2,26),fill=0)
    return a,d
gauge,d=canvas(64)
# Thermometer with calibrated ticks, actual round bulb and ruler. Wind
# speed instrument reads wind chill rather than generic unexplained buttons.
d.rectangle((6,3,20,16),fill=0,outline=3)
d.rounded_rectangle((10,4,14,13),radius=1,fill=1,outline=3)
d.ellipse((9,11,15,15),fill=2,outline=3)
d.line((12,8,12,13),fill=2)
for y in (5,7,9):d.line((15,y,18,y),fill=2)
d.rectangle((24,3,38,16),fill=0,outline=3)
d.ellipse((26,4,36,14),fill=1,outline=3)
for x,y in ((31,5),(35,9),(31,13),(27,9)):d.point((x,y),fill=3)
d.line((31,9,34,6),fill=3);d.point((31,9),fill=0)
d.rectangle((42,3,57,16),fill=0,outline=3)
d.line((49,6,49,14),fill=3);d.line((44,9,54,6),fill=3)
for x,y in ((43,8),(50,4),(54,7)):d.ellipse((x,y,x+2,y+2),fill=2,outline=3)
d.line((46,14,53,14),fill=2)
# Instruments on the upward worktop; pencil/card, switches, coil book.
d.polygon([(6,18),(15,18),(18,22),(4,22)],fill=1,outline=3)
d.line((7,19,13,19),fill=3);d.line((7,21,15,21),fill=2)
for x in (26,31,36):d.rectangle((x,19,x+2,21),fill=2,outline=3);d.point((x+1,19),fill=0)
d.rectangle((45,18,55,22),fill=1,outline=3);d.line((47,19,53,19),fill=0);d.line((47,21,53,21),fill=2)
ice,d=canvas(64)
# Left board is a clear ice thickness cross-section with blue water,
# white cap and cutaway ruler; right board has measured trend graph.
d.rectangle((5,3,31,16),fill=1,outline=3)
d.rectangle((7,5,29,14),fill=2)
d.polygon([(7,5),(29,5),(29,8),(25,9),(21,8),(17,9),(12,8),(7,9)],fill=0)
for x,y in ((10,11),(15,13),(21,11),(25,13)):d.line((x,y,x+3,y),fill=1)
d.line((27,5,27,14),fill=3)
for y in range(6,15,2):d.point((29,y),fill=3)
d.rectangle((34,3,58,16),fill=0,outline=3)
for y in (6,10,13):d.line((37,y,55,y),fill=1)
for x in (39,44,49,54):d.line((x,5,x,14),fill=1)
d.line((36,14,41,11,45,12,49,7,53,9,56,5),fill=2,width=1)
for x,y in ((41,11),(49,7),(56,5)):d.point((x,y),fill=3)
# Map sheet actually lies on the desk as an oblique rectangle rather
# than another wall graphic: shore contour and warning marks.
d.polygon([(7,18),(24,18),(29,22),(4,22)],fill=1,outline=3)
d.line((10,19,13,20,15,19,18,21,21,20),fill=2)
d.point((20,20),fill=3)
d.rectangle((37,18,47,22),fill=2,outline=3);d.line((39,19,45,19),fill=0);d.point((42,21),fill=1)
d.line((49,21,56,18),fill=3);d.point((55,18),fill=2)
radio,d=canvas(32)
# Low field radio base, visible top controls and a tiny vertical antenna.
d.polygon([(4,7),(9,3),(25,3),(28,7),(28,16),(4,16)],fill=2,outline=3)
d.rectangle((6,7,16,12),fill=0,outline=3);d.line((8,10,10,8,12,10,14,9),fill=2)
for x in (20,24):d.ellipse((x,8,x+3,11),fill=1,outline=3)
for x in range(7,27,3):d.point((x,14),fill=3)
d.line((25,3,29,0),fill=3);d.point((29,0),fill=1)
d.polygon([(7,17),(14,17),(13,21),(6,21)],fill=2,outline=3)
d.line((13,21,16,22,18,20,20,22,24,19),fill=3)
d.rectangle((23,18,27,21),fill=1,outline=3)
mapart,d=canvas(32)
# Two overlapping survey charts with folded corners and a lake outline.
d.polygon([(4,7),(24,4),(28,15),(22,21),(6,21)],fill=1,outline=3)
d.polygon([(7,6),(24,6),(26,14),(22,19),(6,19)],fill=0,outline=3)
d.polygon([(10,9),(13,8),(17,10),(21,9),(23,12),(19,15),(14,14),(10,16),(8,13)],fill=2,outline=3)
d.line((12,8,14,10,18,11,22,10),fill=1)
d.line((8,18,15,16,20,18),fill=2)
d.ellipse((20,15,25,20),fill=1,outline=3);d.line((24,19,28,22),fill=3,width=2)
d.line((4,20,12,22),fill=3);d.point((11,22),fill=2)
# Each 8px quadrant uses an authored actual northStation palette.
new={}
specs=[
    ("districtGaugeBench",gauge,2,2,4,"ABCDEFGH",["1113","1111","1117","1111","1111","1111","1111","1111"],district),
    ("districtChartBench",ice,6,2,4,"ABCDEFGH",["1144","1144","1114","1144","4411","4411","4111","1111"],district),
    ("lakeRadio",radio,2,6,2,"ABCD",["1111","1111","1111","1111"],homes),
    ("lakeMap",mapart,8,6,2,"ABCD",["1114","1444","4411","4411"],homes),
]
for name,a,x0,y0,w,suffixes,inks,old in specs:
    for i,suffix in enumerate(suffixes):
        x=i%w*16;y=i//w*16;crop=a.crop((x,y,x+16,y+16))
        new["craft_"+name+suffix]={"inks":inks[i],"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if __name__=="__main__" and len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(192,160)
    after=before.copy();matches=0
    for name,a,x0,y0,w,suffixes,inks,old in specs:
        for i,suffix in enumerate(suffixes):
            x=(x0+i%w)*16;y=(y0+i//w)*16
            original=render(old["tiles"][name+suffix])
            if before.crop((x,y,x+16,y+16)).tobytes()!=original.tobytes():
                raise AssertionError((name,suffix,"actual native original must match"))
            after.paste(render(new["craft_"+name+suffix]),(x,y));matches+=1
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    before.save(out/"falls-weather-original-native.png");after.save(out/"falls-weather-exact-source-projection.png")
    sheet=Image.new("RGB",(1176,536),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,12),"ACTUAL NATIVE 2801 BEFORE",fill="white");d.text((592,12),"EXACT NATIVE-TILE SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((576,480),Image.Resampling.NEAREST),(8,36));sheet.paste(after.resize((576,480),Image.Resampling.NEAREST),(592,36));sheet.save(out/"weather-room-before-source-after.png")
    print(f"Exact original native tiles matched: {matches}")
