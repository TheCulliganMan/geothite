"""Original 64x32 exhibit dioramas, split into exact existing 16px ownership."""
from pathlib import Path
from PIL import Image, ImageDraw
import json
ROOT=Path(__file__).resolve().parents[4]
ART=ROOT/"planning/minnesota/revisions/rooms-v01/northern-districts.json"
source=json.loads(ART.read_text())
def canvas():
    a=Image.new("L",(64,32),3);d=ImageDraw.Draw(a)
    d.rectangle((1,1,62,27),fill=2)
    d.rectangle((2,2,61,25),fill=0,outline=1)
    d.line((3,26,60,26),fill=3)
    d.rectangle((1,27,62,29),fill=1)
    d.line((2,30,61,30),fill=2)
    for x in (3,60):d.point((x,3),fill=3);d.point((x,24),fill=3)
    return a,d
log,d=canvas()
# Two-man crosscut saw; riveted grips, bright elongated tapered blade,
# visible tooth line, and measured scale shadow beneath.
d.line((9,22,54,10),fill=2,width=1)
d.polygon([(10,13),(49,8),(54,9),(51,13),(13,18)],fill=1,outline=3)
d.line((13,14,50,9),fill=0)
for i in range(12,50,3):
    y=18-round((i-12)*5/38)
    d.line((i,y,i+1,y+2,i+2,y-1),fill=3)
for x,y in [(7,16),(53,8)]:
    d.line((x,y-3,x+1,y+4),fill=3,width=3)
    d.line((x,y-2,x+1,y+3),fill=2)
    d.point((x+1,y),fill=0)
# Mounted historical handwritten caption, timber cross section and caliper.
d.rectangle((6,21,23,24),fill=1,outline=2);d.line((8,22,20,22),fill=3)
d.ellipse((45,17,55,24),fill=2,outline=3);d.ellipse((47,19,53,23),outline=1)
d.ellipse((49,20,51,22),outline=3);d.point((50,21),fill=0)
d.line((28,22,40,20),fill=2);d.line((29,24,39,23),fill=3)
mill,d=canvas()
# Mill model cutaway: gabled timber building, sluice race, anchored waterwheel.
d.polygon([(5,14),(20,5),(37,14),(36,21),(6,21)],fill=1,outline=3)
d.polygon([(5,14),(20,5),(37,14),(34,14),(20,8),(9,14)],fill=2,outline=3)
for x in range(9,35,5):d.line((x,15,x,20),fill=2)
d.rectangle((19,15,25,20),fill=3);d.line((21,15,21,19),fill=1)
d.line((7,21,37,21),fill=3,width=2)
d.rectangle((5,23,58,25),fill=2);d.line((7,23,57,23),fill=0)
d.line((9,25,26,25),fill=1);d.line((33,24,52,24),fill=1)
d.ellipse((38,7,56,25),fill=2,outline=3,width=2)
d.ellipse((41,10,53,22),fill=0,outline=3)
for x,y in [(47,8),(54,11),(55,16),(53,21),(47,24),(40,21),(39,16),(41,11)]:
    d.line((47,16,x,y),fill=3,width=1);d.point((x,y),fill=1)
d.ellipse((44,13,50,19),fill=2,outline=3);d.point((47,15),fill=0)
d.line((33,16,45,16),fill=3,width=2)
# Foot supports with tiny bolts and shaded plinth.
for x in (8,31,55):
    d.line((x,26,x,28),fill=3);d.point((x,27),fill=0)
def rgb(v):return tuple((c<<3)|(c>>2) for c in v)
def render(tile, p):
    out=Image.new("RGB",(16,16))
    for y,row in enumerate(tile["rows"]):
        for x,c in enumerate(row):
            idx=int(tile["inks"][(y//8)*2+x//8]);raw=p[idx][int(c)*3:int(c)*3+3]
            out.putpixel((x,y),rgb(raw))
    return out
new={}
for name,a in [("districtLoggingCase",log),("districtMillCase",mill)]:
    for i,suffix in enumerate("ABCDEFGH"):
        x=i%4*16;y=i//4*16
        old=source["tiles"][name+suffix]
        crop=a.crop((x,y,x+16,y+16))
        # Same warm museum cabinet palette; water deliberately muted in a model case.
        new["craft_"+name+suffix]={"inks":("4411" if name=="districtMillCase" and suffix in "FG" else "1111"),"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
p=Path(__file__).with_name("art.json");p.write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if __name__=="__main__":
    import sys
    native=Path(sys.argv[1]);before=Image.open(native).convert("RGB");after=before.copy()
    assert before.size==(224,192)
    matches=0
    for name,start in [("districtLoggingCase",2),("districtMillCase",8)]:
        for i,suffix in enumerate("ABCDEFGH"):
            x=(start+i%4)*16;y=(2+i//4)*16
            original=render(source["tiles"][name+suffix],source["palettes"]["northGallery"])
            assert before.crop((x,y,x+16,y+16)).tobytes()==original.tobytes(),(name,suffix)
            matches+=1
            after.paste(render(new["craft_"+name+suffix],source["palettes"]["northGallery"]),(x,y))
    out=Image.new("RGB",(920,424),"#101c2e");od=ImageDraw.Draw(out)
    od.text((8,8),"Historical native terrain",fill="white");od.text((468,8),"Exact classic-source projection",fill="white")
    out.paste(before.resize((448,384),Image.Resampling.NEAREST),(8,32));out.paste(after.resize((448,384),Image.Resampling.NEAREST),(468,32))
    out.save(ROOT/"target-logging-museum-comparison.png")
    print("Exact old native 16px matches",matches)

