"""Native warming-house hand pixel fixtures in the existing blocked slots."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
folder=root/"planning/minnesota/revisions/rooms-v01"
district=json.loads((folder/"northern-districts.json").read_text())
home=json.loads((folder/"homes.json").read_text())
brainerd=json.loads((folder/"brainerd-homes.json").read_text())
pal=district["palettes"]["northWarming"]
def rgb(v):return tuple((c<<3)|(c>>2) for c in v)
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];a.putpixel((x,y),rgb(v[int(c)*3:int(c)*3+3]))
    return a
def wood():return Image.new("L",(32,32),1)
bench=wood();d=ImageDraw.Draw(bench)
# Timbers and upholstered bench from above; a folded blanket drapes over
# the near edge, exposing both its weave and the oak seat beneath.
d.polygon([(2,5),(7,1),(29,1),(31,5),(31,25),(27,30),(3,30),(1,26)],fill=2,outline=3)
d.rectangle((4,3,28,8),fill=1,outline=3)
d.polygon([(4,9),(28,9),(29,21),(3,21)],fill=0,outline=3)
d.rectangle((4,22,28,27),fill=2,outline=3)
for x in (5,26):d.rectangle((x,28,x+2,30),fill=3)
# blanket in two overlapping folds, fringe, hand-stitched motif
d.polygon([(8,10),(24,10),(24,24),(10,24),(8,21)],fill=2,outline=3)
d.rectangle((10,11,22,17),fill=1,outline=3)
d.line((10,12,22,12),fill=0);d.line((10,16,22,16),fill=3)
for x in range(11,23,3):d.line((x,19,x+1,20,x,21),fill=0)
for x in range(10,24,2):d.line((x,24,x,25+(x%3==0)),fill=0)
hearth=wood();d=ImageDraw.Draw(hearth)
# A recessed metal heat-shield/fireproof niche behind the stove. This
# authentic border makes each gray quadrant an intentional surface.
d.rectangle((1,1,29,22),fill=2,outline=3)
d.line((2,2,28,2),fill=1)
d.line((2,3,2,19),fill=1)
# Stone hearth slab with a true visible top; tall cast-iron stove and
# flue, raised hinged burn door and stack of little split logs.
d.polygon([(2,19),(7,14),(30,14),(31,25),(27,30),(2,30)],fill=0,outline=3)
d.polygon([(4,21),(9,16),(28,16),(29,24),(3,24)],fill=1,outline=3)
d.rectangle((3,25,27,28),fill=2,outline=3)
d.polygon([(7,6),(11,3),(22,3),(26,7),(26,22),(22,25),(7,23)],fill=2,outline=3)
d.polygon([(7,6),(11,3),(22,3),(26,7),(22,9),(7,9)],fill=1,outline=3)
d.polygon([(22,9),(26,7),(26,22),(22,25)],fill=3,outline=3)
d.rectangle((8,10,21,21),fill=3,outline=3)
d.rectangle((9,16,20,21),fill=3,outline=1)
d.rectangle((10,17,19,20),fill=2)
d.polygon([(11,20),(13,18),(14,19),(16,17),(17,18),(18,20)],fill=0)
d.line((9,21,20,21),fill=1);d.point((20,17),fill=0)
d.rectangle((13,0,19,5),fill=2,outline=3)
d.line((14,0,14,4),fill=1)
for x in (8,19):d.rectangle((x,23,x+2,25),fill=3)
for y in (20,23,26):
    d.rectangle((27,y,30,y+2),fill=2,outline=3);d.point((27,y+1),fill=0)
sew=wood();d=ImageDraw.Draw(sew)
# Sewing table with an actual low sewing machine, small thread spindle
# and folded scarf laid in the reading position of the original sign.
d.polygon([(1,8),(6,3),(30,3),(31,9),(30,24),(26,29),(2,29)],fill=2,outline=3)
d.polygon([(3,8),(7,4),(28,4),(29,20),(3,21)],fill=0,outline=3)
d.rectangle((3,22,28,26),fill=2,outline=3)
for x in (5,26):d.rectangle((x,27,x+2,30),fill=3)
d.polygon([(6,10),(10,7),(18,7),(20,9),(20,16),(16,17),(6,17)],fill=3,outline=3)
d.polygon([(8,9),(11,7),(17,7),(18,9),(17,13),(12,13),(12,16),(8,16)],fill=1,outline=3)
d.line((11,13,11,16),fill=3);d.point((11,17),fill=0)
d.rectangle((16,6,17,8),fill=0,outline=3)
d.ellipse((18,10,21,14),fill=2,outline=3)
d.polygon([(21,9),(27,8),(29,19),(22,20)],fill=2,outline=3)
for y in (11,14,17):d.line((22,y,27,y-1),fill=0)
for x in range(22,28,2):d.line((x,19,x,21),fill=1)
d.rectangle((6,19,13,20),fill=1,outline=3)
shelf=wood();d=ImageDraw.Draw(shelf)
# Low supply cabinet visibly perched on the same four cells. Folded wool
# on the lower shelf, tea jar and cups up top, no new collision.
d.polygon([(1,6),(5,2),(29,2),(31,6),(31,26),(27,30),(2,30)],fill=2,outline=3)
d.polygon([(2,6),(5,3),(29,3),(29,8),(2,8)],fill=1,outline=3)
d.rectangle((3,9,29,27),fill=3,outline=3)
d.rectangle((4,10,28,15),fill=1,outline=3)
d.rectangle((4,18,28,24),fill=1,outline=3)
for x in (5,12,19):
    d.rectangle((x,18,x+6,23),fill=2,outline=3);d.line((x+1,19,x+5,19),fill=0)
d.rounded_rectangle((5,10,10,14),radius=1,fill=0,outline=3)
d.rectangle((6,9,9,10),fill=2,outline=3)
for x in (15,22):
    d.ellipse((x,10,x+4,12),fill=0,outline=3);d.rectangle((x,12,x+3,14),fill=2,outline=3)
d.line((3,16,29,16),fill=2);d.line((3,25,29,25),fill=2)
# Explicit distinct source names, because lakeShelfB appears twice in one
# cabinet but the old 3D/name/role identity must remain unchanged.
specs=[
 ("WarmBench",bench,2,2,["lakeCoverA","lakeCoverB","lakeCoverC","lakeCoverD"],["1111","1111","1711","7111"]),
 ("WarmStove",hearth,6,2,["districtHearthA","districtHearthB","districtHearthC","districtHearthD"],["6666","6666","6566","5161"]),
 ("WarmScarfTable",sew,2,6,["lakeSewA","lakeSewB","lakeSewC","lakeSewD"],["1166","1177","1611","7711"]),
 ("WarmSupply",shelf,6,4,["lakeShelfA","displayjar","lakeShelfB","lakeShelfB"],["1111","1111","1711","7111"]),
]
new={}
for name,a,x,y,old,inks in specs:
    for i,suffix in enumerate("ABCD"):
        u=i%2*16;v=i//2*16;crop=a.crop((u,v,u+16,v+16))
        new["craft_"+name+suffix]={"inks":inks[i],"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(160,160);after=before.copy()
    for name,a,x0,y0,old,inks in specs:
        for i,suffix in enumerate("ABCD"):
            x=(x0+i%2)*16;y=(y0+i//2)*16
            original=next(all_["tiles"][old[i]] for all_ in [district,brainerd,home] if old[i] in all_["tiles"])
            assert before.crop((x,y,x+16,y+16)).tobytes()==render(original).tobytes(),(name,old[i])
            after.paste(render(new["craft_"+name+suffix]),(x,y))
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True);before.save(out/"warming-native-before.png");after.save(out/"warming-source-after.png")
    sheet=Image.new("RGB",(984,532),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,10),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((500,10),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((480,480),Image.Resampling.NEAREST),(8,36));sheet.paste(after.resize((480,480),Image.Resampling.NEAREST),(500,36));sheet.save(out/"warming-before-source-after.png")
    print("Verified all 16 exact original native tiles.")
