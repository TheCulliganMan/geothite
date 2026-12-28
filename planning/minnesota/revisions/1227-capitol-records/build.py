"""Original archival cabinet cases at both source-authenticated Capitol stack lists."""
import json, sys
from pathlib import Path
from PIL import Image, ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
src=json.loads((DATA/"capital-rooms.json").read_text());pal=src["palettes"]["capitalOak"]
annex=[(2,4),(6,4),(12,4),(14,4),(12,6),(14,6),(6,8),(14,8)]
capitol=[(6,4),(10,4),(14,4),(6,6),(10,6),(14,6),(14,8),(10,10),(12,10),(14,10)]
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,v in enumerate(row):
            c=pal[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3]
            a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
    return a
def cabinet(role,phase):
    a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
    d.line((0,0,31,0),fill=2);d.line((0,1,31,1),fill=0)
    d.rectangle((1,2,30,29),fill=2)
    d.rectangle((2,3,29,14),fill=3)
    d.line((1,15,30,15),fill=1);d.line((1,16,30,16),fill=0)
    d.rectangle((2,17,29,27),fill=3)
    d.line((1,28,30,28),fill=1);d.line((1,29,30,29),fill=2)
    d.rectangle((0,30,31,31),fill=3)
    d.line((0,2,0,29),fill=3);d.line((31,2,31,29),fill=3)
    def drawers(l,r,top,bottom,wide=False):
        d.rectangle((l,top,r,bottom),fill=1,outline=3)
        d.line((l+1,top+1,r-1,top+1),fill=0)
        h=(l+r)//2
        if role==0:
            d.line((l+1,top+3,min(l+3,r-1),top+3),fill=0)
            d.point((r-1,top+4),fill=3)
        else:
            d.line((h-1,top+3,h+1,top+3),fill=2)
            d.point((h,top+4),fill=3)
        if wide:d.line((l+2,bottom-1,min(l+5,r-1),bottom-1),fill=0)
    if phase==0: # Ledgers on upper shelf, alphabetic drawer bank below
        for i,(x,w,h) in enumerate([(4,3,7),(8,4,9),(13,3,8),(17,4,10),(22,3,7),(26,2,8)]):
            d.rectangle((x,14-h,x+w,13),fill=1 if i%2 else 2,outline=3)
            d.point((x+1,15-h),fill=0);d.line((x+1,12,x+w-1,12),fill=0)
        for x in [3,10,17,24]:drawers(x,x+5,18,26)
    elif phase==1: # Rolled drafting plans and long map-file drawers
        for i,y in enumerate([5,8,11]):
            d.rectangle((4,y,23-i*2,y+2),fill=0,outline=2)
            d.ellipse((21-i*2,y,25-i*2,y+2),fill=1,outline=3)
        d.rectangle((26,5,28,13),fill=2);d.point((27,5),fill=0)
        drawers(3,28,18,22,True);drawers(3,28,23,27,True)
    elif phase==2: # Packet boxes of civil records, brass tags and pulls
        for x in [3,12,21]:
            d.rectangle((x,4,x+7,13),fill=1,outline=3)
            d.line((x+1,5,x+6,5),fill=0)
            d.rectangle((x+2,7,x+5,8),fill=2);d.point((x+3,7),fill=0)
        drawers(3,15,18,26,True);drawers(17,28,18,26,True)
    else: # Open folios and precisely stacked older documents
        for x,y,w in [(4,5,12),(5,8,11),(3,11,13),(19,4,7),(18,7,10),(20,10,7)]:
            d.rectangle((x,y,x+w,y+2),fill=0,outline=2)
            d.line((x+1,y+1,x+w-1,y+1),fill=1)
        for x in [3,10,17,24]:drawers(x,x+5,18,26)
    return a
art={}
for role in range(2):
 for phase in range(4):
    a=cabinet(role,phase)
    for q in range(4):
        x=q%2*16;y=q//2*16;crop=a.crop((x,y,x+16,y+16))
        # Cabinet frames/plinth retain the established warm capitalOak.
        # The actual label/drawer shapes distinguish the two archives.
        ink="1111"
        art[f"capitol_archive_{role}_{phase}_{q}"]={"inks":ink,"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"tiles":art,"palettes":{},"rooms":{}},indent=2)+"\n")
if __name__=="__main__":
 base=Path(sys.argv[1]);proof=Image.new("RGB",(1048,824),"#101c2e");d=ImageDraw.Draw(proof);receipt={}
 for j,(mapid,stacks) in enumerate([("MnStPaulArchiveAnnex",annex),("MnStPaulCapitolArchive",capitol)]):
    oldim=Image.open(next(base.glob(f"room-{mapid.lower()}-day-*.png"))).convert("RGB");new=oldim.copy()
    assert oldim.size==(256,192);cells=[]
    for i,(x,y) in enumerate(stacks):
        # Exact records() original stock/base owners.
        names=["capitalFiles" if y==4 or x==14 else "capitalBoxes","capitalManuscripts" if y==4 else "capitalDrawers"]
        phase=(i+j)%4
        for q in range(4):
            xx=x+q%2;yy=y+q//2;name=names[q//2]+("R" if q%2 else "L")
            donor=render(src["tiles"][name]).tobytes()
            assert oldim.crop((xx*16,yy*16,xx*16+16,yy*16+16)).tobytes()==donor,(mapid,xx,yy,name)
            cells.append([xx,yy,phase,q,name])
            new.paste(render(art[f"capitol_archive_{j}_{phase}_{q}"]),(xx*16,yy*16))
    receipt[mapid]=cells
    d.text((8,j*412+5),mapid+" historical native",fill="white");d.text((528,j*412+5),"Exact candidate classic projection",fill="white")
    proof.paste(oldim.resize((512,384),Image.Resampling.NEAREST),(8,j*412+25));proof.paste(new.resize((512,384),Image.Resampling.NEAREST),(528,j*412+25))
 proof.save(ROOT/"target-capitol-records-comparison.png")
 print({k:len(v) for k,v in receipt.items()})
 Path(__file__).with_name("receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
