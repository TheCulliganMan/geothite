"""Two authentic Brainerd signal/lock teaching displays, source footprints."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
p=json.loads((root/"planning/minnesota/towns/world-city-north/room-art.json").read_text())
pal=p["palettes"]["WcnBrainerdPalette"]
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];vals=v[int(c)*3:int(c)*3+3]
            a.putpixel((x,y),tuple((c<<3)|(c>>2) for c in vals))
    return a
signal=Image.new("L",(64,32),1);d=ImageDraw.Draw(signal)
d.rectangle((1,1,62,30),fill=3,outline=2)
d.rectangle((3,2,60,24),fill=2,outline=3)
d.line((4,3,59,3),fill=0)
# Real mounted demonstration lamps facing the visitor, two routes and
# mechanical interlocking lever labels. Steel housing and visible base.
for x in (4,20,36,52):
    d.rectangle((x-3,5,x+3,17),fill=3,outline=0)
    d.ellipse((x-2,6,x+2,9),fill=2,outline=3)
    d.ellipse((x-2,11,x+2,15),fill=1,outline=3)
    d.line((x,18,x,21),fill=0)
d.line((7,22,23,22,32,18,40,22,56,22),fill=0,width=1)
d.rectangle((3,25,60,28),fill=1,outline=3)
for x in (8,24,40,56):d.line((x,25,x,28),fill=0)
lock=Image.new("L",(64,32),1);d=ImageDraw.Draw(lock)
# Lower pool left, narrow chamber, higher pool right. Lock gates in
# real top-down V pairs, retaining the original right side exhibit.
d.rectangle((1,2,62,30),fill=3,outline=2)
d.rectangle((3,3,60,23),fill=0,outline=3)
d.rectangle((5,6,58,20),fill=2,outline=3)
d.rectangle((5,8,17,18),fill=1)
d.rectangle((18,8,44,18),fill=2)
d.rectangle((45,8,58,18),fill=1)
for x in (18,44):
    d.line((x,7,x+3,13,x,19),fill=3,width=2)
    d.point((x+2,13),fill=0)
    d.rectangle((x-1,6,x+1,8),fill=0,outline=3)
    d.rectangle((x-1,18,x+1,20),fill=0,outline=3)
for x in (9,13,48,53):
    d.line((x,11,x+3,11),fill=0)
    d.line((x,15,x+2,15),fill=0)
d.line((5,5,58,5),fill=1)
d.line((5,21,58,21),fill=1)
d.rectangle((4,24,59,28),fill=2,outline=3)
d.line((10,26,25,26,31,25,51,25),fill=0)
new={}
for name,a,inks in [("signalPanel",signal,[["1131","1121","1131","1121"],["1111"]*4]),("lockModel",lock,[["4444"]*4,["4411"]*4])]:
    for y in range(2):
     for x in range(4):
        c=a.crop((x*16,y*16,x*16+16,y*16+16))
        new[f"craft_Brainerd_{name}{x}_{y}"]={"inks":inks[y][x],"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(256,192);after=before.copy()
    for name,ox in [("signalPanel",2),("lockModel",10)]:
     for y in range(2):
      for x in range(4):
        pos=((ox+x)*16,(2+y)*16)
        original=p["tiles"][f"WcnBrainerd{name}{x}_{y}"]
        assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(original).tobytes(),(name,x,y)
        after.paste(render(new[f"craft_Brainerd_{name}{x}_{y}"]),pos)
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    sheet=Image.new("RGB",(1050,430),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((532,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((512,384),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((512,384),Image.Resampling.NEAREST),(532,30));sheet.save(out/"lockworks-before-source-after.png")
    print("Verified all 16 native signal/lock tiles.")
