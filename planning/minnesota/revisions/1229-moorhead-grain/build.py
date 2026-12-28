"""Exact Moorhead grain displays; wet seed story remains native."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
p=json.loads((root/"planning/minnesota/towns/world-city-north/room-art.json").read_text())
pal=p["palettes"]["WcnMoorPalette"]
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];vals=v[int(c)*3:int(c)*3+3]
            a.putpixel((x,y),tuple((c<<3)|(c>>2) for c in vals))
    return a
def table(w):
    a=Image.new("L",(w,32),1);d=ImageDraw.Draw(a)
    d.rectangle((1,1,w-2,30),fill=2,outline=3);d.line((2,2,w-3,2),fill=0)
    d.rectangle((3,4,w-4,22),fill=1,outline=3)
    d.line((3,23,w-4,23),fill=0)
    return a,d
sorter,d=table(64)
# Paired source hoppers: west loose grain, east damp clumps, in separate
# trays under visible feed chutes. Exact existing exhibit (5,3).
for x in (5,35):
    d.polygon([(x,4),(x+23,4),(x+19,12),(x+14,16),(x+9,16),(x+4,12)],fill=2,outline=3)
    d.ellipse((x,2,x+23,9),fill=0,outline=3)
    d.ellipse((x+3,4,x+20,7),fill=1,outline=2)
    d.rectangle((x+9,15,x+14,18),fill=3)
    d.rectangle((x+2,19,x+21,24),fill=0,outline=3)
    d.line((x+3,23,x+20,23),fill=2)
for x,y in [(9,20),(12,22),(14,20),(18,21),(21,22),(23,20)]:d.point((x,y),fill=2)
for x,y in [(40,20),(45,21),(51,20)]:d.ellipse((x,y,x+3,y+2),fill=3)
d.line((31,5,31,28),fill=0,width=1)
d.rectangle((4,26,59,28),fill=1,outline=3)
soil,d=table(64)
# Red River soil cutaway, seedling roots and actual stratified soil,
# replacing sacks at the original soil sign.
for x in (4,34):
    d.rectangle((x,6,x+25,22),fill=2,outline=3)
    d.rectangle((x+2,9,x+23,14),fill=3)
    d.rectangle((x+2,15,x+23,19),fill=1)
    d.rectangle((x+2,20,x+23,21),fill=2)
    for i in (5,10,17,21): d.point((x+i,17),fill=3)
    for i in (7,18):
        u=x+i
        d.line((u,10,u,5),fill=3)
        d.line((u,8,u-3,6),fill=2);d.line((u,7,u+3,4),fill=2)
        d.line((u,10,u-1,13,u+1,16),fill=0)
        d.line((u,11,u+3,13),fill=0)
d.line((5,25,59,25),fill=0)
desk,d=table(32)
# Mechanical grain scale and written order ticket.
d.ellipse((4,5,18,15),fill=0,outline=3)
d.line((11,5,11,13),fill=2);d.line((11,9,14,7),fill=3)
d.rectangle((6,15,16,20),fill=2,outline=3)
d.rectangle((19,5,27,20),fill=0,outline=3)
for y in (8,12,16):d.line((21,y,25,y),fill=2)
cabinet,d=table(32)
# Small specimen cabinet with one transparent jar per grain variety.
for x,y in [(4,4),(17,4),(4,14),(17,14)]:
    d.rectangle((x,y,x+10,y+9),fill=0,outline=3)
    d.rectangle((x+2,y+3,x+8,y+7),fill=1,outline=2)
    d.line((x+1,y,x+9,y),fill=3)
    for zz in (3,6):d.point((x+zz,y+6),fill=3)
sacks,d=table(64)
# Two full sacks and one open grain sample, not repeated identical icons.
for x,w in [(5,17),(24,15),(42,16)]:
    d.polygon([(x+2,6),(x+w-3,6),(x+w-1,11),(x+w-1,21),(x+w-4,24),(x+3,24),(x,21),(x,11)],fill=1,outline=3)
    d.ellipse((x+2,3,x+w-3,9),fill=0,outline=3)
    d.line((x+2,10,x+w-3,10),fill=2)
    d.line((x+3,17,x+w-4,17),fill=2)
    for xx in (x+4,x+8,x+11): d.point((xx,6),fill=2)
    d.rectangle((x+5,13,x+w-6,16),fill=0,outline=3)
prairie,d=table(64)
# Four measured seed trays on the lower source station, actual samples.
for i in range(4):
    x=4+i*14;d.rectangle((x,5,x+12,21),fill=0,outline=3)
    d.rectangle((x+1,7,x+11,17),fill=2,outline=3)
    for yy in (9,12,15):
      for xx in (x+3,x+7,x+10):
        d.point((xx+(yy%2),yy),fill=3 if i%2 else 0)
    d.line((x+2,19,x+10,19),fill=2)
specs=[
("grainHoppers",sorter,2,2,4,[["5555"]*4,["5511"]*4]),
("grainSacks",soil,10,2,4,[["2221","1111","2221","1111"],["1111"]*4]),
("orderDesk",desk,2,4,2,[["1111","1111"],["1111","1111"]]),
("grainCabinet",cabinet,14,4,2,[["5555","5555"],["5511","5511"]]),
("sampleSacks",sacks,2,8,4,[["5555"]*4,["5511"]*4]),
("prairieSamples",prairie,12,8,4,[["5555"]*4,["5511"]*4])]
new={}
for name,a,ox,oy,w,inks in specs:
    for y in range(2):
     for x in range(w):
        c=a.crop((x*16,y*16,x*16+16,y*16+16))
        new[f"craft_Moor_{name}{x}_{y}"]={"inks":inks[y][x],"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(288,224);after=before.copy()
    for name,a,ox,oy,w,inks in specs:
     for y in range(2):
      for x in range(w):
        pos=((ox+x)*16,(oy+y)*16)
        orig=p["tiles"][f"WcnMoor{name}{x}_{y}"]
        assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(orig).tobytes(),(name,x,y)
        after.paste(render(new[f"craft_Moor_{name}{x}_{y}"]),pos)
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    sheet=Image.new("RGB",(1180,494),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((596,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((576,448),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((576,448),Image.Resampling.NEAREST),(596,30));sheet.save(out/"moorhead-before-source-after.png")
    print("Verified all 40 native grain exchange tiles.")
