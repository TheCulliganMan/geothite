"""Author native 96x32 visitor exhibits, preserving both complete old panels."""
from pathlib import Path
from PIL import Image,ImageDraw
import re,sys
ROOT=Path(__file__).resolve().parents[4]
SRC=ROOT/"crates/crystal-assets/src/timber_interiors/projection/visitor/panels.rs"
s=SRC.read_text();pal=[list(map(int,re.findall(r"\d+",line))) for line in re.findall(r"\[([\d, ]+)\]",s[s.index("const COLORS"):s.index("type Panel")])]
assert len(pal)==8 and all(len(x)==12 for x in pal)
def original(name):
 chunk=s[s.index("static "+name+":"):];chunk=chunk[:chunk.index("});")]
 seq=re.findall(r'"([0-7]+)"',chunk)
 assert len(seq)==36 and all(len(r)==12 for r in seq[:4]) and all(len(r)==96 for r in seq[4:])
 a=Image.new("L",(96,32));a.putdata([int(v) for row in seq[4:] for v in row])
 return a,seq[:4]
def panel():
 a=Image.new("L",(96,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,94,28),fill=2);d.line((2,1,93,1),fill=0)
 d.rectangle((3,3,92,24),fill=0,outline=1)
 d.line((4,25,91,25),fill=3);d.line((2,27,93,27),fill=1)
 d.rectangle((36,26,58,29),fill=2,outline=3);d.line((39,27,55,27),fill=0)
 for x in (2,93):d.point((x,3),fill=3);d.point((x,23),fill=3)
 return a,d
chart,d=panel()
# A genuine chain of lakes connected by narrow portages. Distinct water
# shapes, wooded peninsulas and sheltered islands, not a long generic icon.
lakes=[
 [(8,10),(13,7),(21,7),(23,10),(20,13),(26,15),(22,19),(15,18),(11,21),(7,18)],
 [(30,8),(38,7),(43,10),(40,13),(44,17),(39,20),(34,18),(29,20),(28,16),(31,13)],
 [(47,6),(56,6),(61,10),(58,13),(65,15),(60,20),(53,19),(49,22),(45,18),(48,14)],
 [(69,8),(76,6),(83,9),(81,13),(88,16),(81,20),(74,18),(68,21),(66,18),(71,13)],
]
for pts in lakes:
 d.polygon(pts,fill=1,outline=2)
 for x,y in [(pts[0][0]+4,pts[0][1]+3),(pts[0][0]+8,pts[0][1]+5)]:
  d.line((x,y,x+2,y),fill=0)
for x,y in [(16,12),(36,13),(54,12),(77,12)]:
 d.polygon([(x,y),(x+2,y-1),(x+3,y+1),(x+1,y+2)],fill=0,outline=2)
# Portage dashed lines across dry land, single north arrow and scale.
for pts in [[(25,14),(28,12),(30,12)],[(43,16),(45,14),(47,14)],[(64,13),(66,12),(69,11)]]:
 for x,y in pts:d.point((x,y),fill=3)
for x,y in [(9,5),(25,5),(45,4),(64,5),(87,5),(29,23),(44,23),(68,23)]:
 d.line((x,y,x-1,y+2),fill=2);d.point((x+1,y+2),fill=2)
d.line((88,5,88,11),fill=3);d.polygon([(88,4),(86,7),(90,7)],fill=3)
d.line((6,23,15,23),fill=3);d.point((6,22),fill=3);d.point((15,22),fill=3)
canoe,d=panel()
# Warm wooden mounting panel with actual suspended canoe, curved sheer,
# ribbing, gunwale, distinct seat and thwart. Canoe visible side-on.
d.rectangle((4,4,91,24),fill=1)
for x in (8,26,44,62,80):d.line((x,5,x,23),fill=2)
hull=[(7,8),(14,11),(25,12),(39,13),(57,13),(72,12),(83,11),(89,8),(85,17),(76,20),(61,22),(35,22),(20,20),(11,17)]
d.polygon(hull,fill=2,outline=3)
d.line([(7,8),(14,11),(25,12),(39,13),(57,13),(72,12),(83,11),(89,8)],fill=0,width=1)
d.line([(12,15),(23,17),(38,19),(58,19),(73,17),(84,15)],fill=1,width=2)
for x in range(24,77,6):
 d.line((x,13,x-1,18),fill=3);d.point((x,14),fill=0)
for x in (26,43,65):
 d.line((x,14,x,18),fill=0,width=2)
for x in (20,76):
 d.line((x,21,x,24),fill=3,width=2)
 d.point((x,23),fill=0)
# Real paddle shafts mounted in the free top/bottom space.
d.line((17,6,47,6),fill=3);d.polygon([(12,5),(17,4),(20,6),(17,8),(12,7)],fill=0,outline=3)
d.line((50,8,79,6),fill=3);d.polygon([(79,5),(84,4),(87,5),(85,7),(80,7)],fill=0,outline=3)
chart_inks=["166666666661","633333333336","633333333336","166666666661"]
canoe_inks=["111111111111","144444444441","144444444441","111111111111"]
def rows(a):return ["".join(str(a.getpixel((x,y))) for x in range(96)) for y in range(32)]
def render(a,inks):
 out=Image.new("RGB",a.size)
 for y in range(32):
  for x in range(96):
   k=int(inks[y//8][x//8]);v=a.getpixel((x,y));c=pal[k][v*3:v*3+3]
   out.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
 return out
rust=[]
for name,a,inks in [("CRAFT_LAKE_CHART",chart,chart_inks),("CRAFT_CANOE_RACK",canoe,canoe_inks)]:
 rust.append(f"pub(super) static {name}: LazyLock<Panel<6, 2>> = LazyLock::new(|| {{\n    panel(\n        &[\n")
 rust.extend(f'            "{r}",\n' for r in inks);rust.append("        ],\n        &[\n")
 rust.extend(f'            "{r}",\n' for r in rows(a));rust.append("        ],\n    )\n});\n")
Path(__file__).with_name("panels.generated.rs").write_text("".join(rust))
if __name__=="__main__":
 old=Image.open(sys.argv[1]).convert("RGB");new=old.copy()
 for name,x,a,inks in [("LAKE_CHART",2,chart,chart_inks),("CANOE_RACK",16,canoe,canoe_inks)]:
  before,p=original(name);assert old.crop((x*16,160,x*16+96,192)).tobytes()==render(before,p).tobytes(),name
  new.paste(render(a,inks),(x*16,160))
 proof=Image.new("RGB",(1560,604),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native visitor hall",fill="white");d.text((784,5),"Exact source projection",fill="white")
 proof.paste(old.resize((768,576),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((768,576),Image.Resampling.NEAREST),(784,24));proof.save(ROOT/"target-boundary-visitor-comparison.png");print("24 exact whole16 native preimages")
