"""Exact 6x4 native bathymetry exhibit drawing, shown as a raised cutaway."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
p=json.loads((root/"planning/minnesota/towns/world-city-north/room-art.json").read_text())
pal=p["palettes"]["WcnMillePalette"]
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];vals=v[int(c)*3:int(c)*3+3]
            a.putpixel((x,y),tuple((c<<3)|(c>>2) for c in vals))
    return a
a=Image.new("L",(96,64),1);d=ImageDraw.Draw(a)
# Original footprint, actual table lip, four feet and real side thickness.
d.rectangle((1,1,94,62),fill=2,outline=3)
d.polygon([(3,5),(9,1),(89,1),(94,5),(94,49),(89,55),(3,55)],fill=0,outline=3)
d.rectangle((5,6,90,49),fill=1,outline=3)
d.polygon([(11,9),(30,8),(40,12),(57,9),(82,15),(87,27),(81,38),(70,45),(42,46),(29,39),(13,37),(8,24)],fill=2,outline=3)
d.polygon([(15,13),(30,12),(44,16),(58,13),(78,18),(83,27),(77,36),(67,41),(43,42),(30,35),(17,33),(13,24)],fill=1,outline=0)
d.polygon([(21,17),(32,16),(44,20),(58,17),(73,22),(77,27),(71,33),(66,37),(45,38),(33,31),(22,29),(19,24)],fill=2,outline=0)
d.polygon([(28,21),(36,20),(45,23),(58,21),(69,25),(70,29),(64,34),(48,34),(34,28),(27,27)],fill=3,outline=0)
# Original two visible island/marker points, and shallow shore shelf.
d.ellipse((34,19,39,22),fill=0,outline=2)
d.ellipse((64,30,68,33),fill=0,outline=2)
d.line((13,13,18,12,26,12),fill=0)
d.line((10,25,13,31,19,35),fill=0)
d.line((41,45,64,45,74,41),fill=0)
# Physical front fascia with cutaway horizontal depth legend.
d.rectangle((5,51,90,58),fill=2,outline=3)
for i in range(4):
    x=13+i*17
    d.rectangle((x,53,x+13,56),fill=i,outline=3)
for x in (6,85):d.rectangle((x,59,x+4,63),fill=3)
new={}
for y in range(4):
 for x in range(6):
    u=x*16;v=y*16;c=a.crop((u,v,u+16,v+16))
    # The actual cyan blue exhibit palette runs across the table, but
    # front fascia remains a steel-grey material.
    ink="1111" if y<3 else "1166"
    new[f"craft_MilleRelief{x}_{y}"]={"inks":ink,"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB"); assert before.size==(256,192);after=before.copy()
    for y in range(4):
     for x in range(6):
        pos=((4+x)*16,(2+y)*16)
        old=p["tiles"][f"WcnMillelakeRelief{x}_{y}"]
        assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(old).tobytes(),(x,y)
        after.paste(render(new[f"craft_MilleRelief{x}_{y}"]),pos)
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    sheet=Image.new("RGB",(1050,430),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((532,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((512,384),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((512,384),Image.Resampling.NEAREST),(532,30));sheet.save(out/"mille-before-source-after.png")
    print("Verified all 24 native bathymetry tiles.")
