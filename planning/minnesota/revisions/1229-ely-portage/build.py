"""Actual Ely outfitters: distinctive BWCA gear and lake/portage charts."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
p=json.loads((root/"planning/minnesota/towns/world-city-north/room-art.json").read_text())
pal=p["palettes"]["WcnElyPalette"]
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];vals=v[int(c)*3:int(c)*3+3]
            a.putpixel((x,y),tuple((c<<3)|(c>>2) for c in vals))
    return a
def case(w):
    a=Image.new("L",(w,32),1);d=ImageDraw.Draw(a)
    d.rectangle((1,1,w-2,30),fill=2,outline=3)
    d.line((2,2,w-3,2),fill=0)
    d.rectangle((3,4,w-4,22),fill=1,outline=3)
    d.line((3,23,w-4,23),fill=0)
    return a,d
chart,d=case(64)
# Two continuous folded paper maps, linked lakes and dotted portage route.
d.rectangle((4,5,59,21),fill=0,outline=3)
d.line((31,5,31,21),fill=2)
for p2 in [[(7,10),(11,7),(19,9),(21,14),(16,19),(9,17)],
           [(23,7),(27,6),(34,10),(34,14),(28,16),(24,12)],
           [(42,9),(49,6),(56,10),(54,16),(46,17),(42,14)]]:
    d.polygon(p2,fill=2,outline=3)
for x,y in [(20,15),(22,14),(24,13),(34,11),(36,11),(38,10),(40,10),(42,10)]:
    d.point((x,y),fill=3)
d.line((6,6,6,9),fill=3);d.point((5,7),fill=3);d.point((7,7),fill=3)
for x in (4,30,56):d.line((x,6,x,20),fill=1)
# Low drawer bank beneath the broad map.
for x in (5,24,43):
    d.rectangle((x,25,x+15,28),fill=2,outline=3);d.line((x+5,26,x+9,26),fill=0)
tools,d=case(64)
# Three real carved paddles and a clamp for repair/fitting.
d.rectangle((4,4,59,22),fill=2,outline=3)
for x in (9,23,37):
    d.line((x,5,x,16),fill=0,width=2)
    d.polygon([(x-1,15),(x+2,15),(x+4,20),(x+1,22),(x-3,21)],fill=1,outline=3)
    d.line((x,16,x,20),fill=0)
    d.line((x-2,5,x+2,5),fill=1)
d.rectangle((47,8,55,15),fill=1,outline=3)
d.line((48,9,48,20,56,20),fill=3,width=2)
d.line((53,12,56,12),fill=0,width=1)
d.rectangle((5,25,58,28),fill=1,outline=3)
def pack(d,x,y,w,h):
    d.polygon([(x,y+3),(x+3,y),(x+w-4,y),(x+w-1,y+3),(x+w-1,y+h-2),(x+w-4,y+h),(x+3,y+h),(x,y+h-2)],fill=2,outline=3)
    d.rectangle((x+2,y+2,x+w-3,y+6),fill=1,outline=3)
    d.line((x+4,y+7,x+4,y+h-2),fill=1,width=2)
    d.line((x+w-5,y+7,x+w-5,y+h-2),fill=1,width=2)
    d.line((x+3,y+h-5,x+w-4,y+h-5),fill=0)
    d.rectangle((x+3,y+9,x+w-4,y+h-6),fill=1,outline=3)
harness,d=case(64)
# Pack fitting bench, one open harness with visibly padded shoulder
# straps and two compact canvas packs. Not repeated rope circles.
d.rectangle((4,5,59,22),fill=1,outline=3)
pack(d,5,5,17,16)
d.polygon([(27,5),(35,5),(38,8),(36,20),(26,20),(24,8)],fill=2,outline=3)
d.line((27,7,27,15,29,18),fill=0,width=2)
d.line((34,7,34,15,32,18),fill=0,width=2)
d.line((25,17,37,17),fill=3,width=2)
d.rectangle((29,16,32,18),fill=0,outline=3)
pack(d,42,5,17,16)
for x in (5,24,43):d.rectangle((x,25,x+15,28),fill=2,outline=3)
packs,d=case(32)
pack(d,4,4,12,18);pack(d,17,4,11,18)
d.rectangle((5,25,27,28),fill=1,outline=3)
desk,d=case(32)
# Small equipment counter: compass, field notebook and tie-down strap.
d.ellipse((4,5,15,16),fill=2,outline=3);d.ellipse((6,7,13,14),fill=0,outline=3)
d.line((9,12,11,8),fill=3,width=2)
d.rectangle((18,5,27,16),fill=0,outline=3)
for y in (8,11,14):d.line((20,y,26,y),fill=2)
d.line((5,19,13,19,16,17,26,19),fill=3,width=2)
d.rectangle((5,25,27,28),fill=2,outline=3)
specs=[("portageCharts",chart,2,2,4,[["4444","4444","4444","4444"],["4411"]*4]),
       ("outfitterTools",tools,10,2,4,[["1111"]*4,["1111"]*4]),
       ("packHarness",harness,2,6,4,[["2222","2111","1111","2222"],["2211","1111","1111","2211"]]),
       ("expeditionPacks",packs,12,6,2,[["2222","2222"],["2211","2211"]]),
       ("equipmentCounter",desk,12,8,2,[["1111","1111"],["1111","1111"]])]
new={}
for name,a,ox,oy,w,inks in specs:
    for y in range(2):
     for x in range(w):
        c=a.crop((x*16,y*16,x*16+16,y*16+16))
        new[f"craft_Ely_{name}{x}_{y}"]={"inks":inks[y][x],"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(256,192);after=before.copy()
    for name,a,ox,oy,w,inks in specs:
     for y in range(2):
      for x in range(w):
        pos=((ox+x)*16,(oy+y)*16)
        orig=p["tiles"][f"WcnEly{name}{x}_{y}"]
        assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(orig).tobytes(),(name,x,y)
        after.paste(render(new[f"craft_Ely_{name}{x}_{y}"]),pos)
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    sheet=Image.new("RGB",(1050,430),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((532,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((512,384),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((512,384),Image.Resampling.NEAREST),(532,30));sheet.save(out/"ely-before-source-after.png")
    print("Verified all 32 native outfitter tiles.")
