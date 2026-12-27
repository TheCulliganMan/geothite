"""Read the installed native R04 pack and publish exact trim/boardwalk glyph
provenance, without changing the pack or launching the game. This documents
the actual source cells sampled by the 3D coping and shallow-water adapters."""
from pathlib import Path
import runpy, hashlib, json, sys

load=runpy.run_path(str(Path(__file__).with_name("check-park-scenery-source.py")))["load"]
path=Path(sys.argv[1])
pack=load(path)
m=pack["data"]["maps"]["MnR04C00R00"];ts=m["attributes"]["tileset_name"]
assert ts=="mn_river_park" and [m["attributes"]["width"],m["attributes"]["height"]]==[28,18]
layout=pack["runtime_files"][f"data/tilesets/{ts}_metatiles.bin"]
block=lambda x,y:m["blocks"][(y//4)*28+x//4]
tile=lambda x,y:layout[16*block(x,y)+4*(y%4)+x%4]
expected={
  3:[0x08,0x44,0x44,0x44,0x09],4:[0x41,7,7,7,0x42],5:[0x41,7,7,7,0x42],6:[0x41,7,7,7,0x42],7:[0x41,7,7,7,0x42],
  8:[0x40,0x46,0x46,0x46,0x40],9:[1]*5,10:[0x43,0x47,0x47,0x47,0x43],
  11:[0x41,7,7,7,0x42],12:[0x41,7,7,7,0x42],13:[0x0c,0x45,0x45,0x45,0x0d],
}
for row,cells in expected.items():assert [block(x*4,row*4) for x in range(12,17)]==cells
assert list(layout[16:32])==[0,0x16,0,0x16,6,0,6,0,0,0x16,0,0x16,6,0,6,0]
counts={"gold_block_40_43":0,"gold_block_46_47":0,"blue_outline":0,"real_water":0}
for y in list(range(12,36))+list(range(40,56)):
    for x in range(48,68):
        b=block(x,y);t=tile(x,y)
        if t in (0x23,0x24,0x33,0x34):
            assert b in (0x40,0x43,0x46,0x47)
            counts["gold_block_40_43" if b in (0x40,0x43) else "gold_block_46_47"]+=1
        elif t==0x15:
            assert b in (8,9,0x0c,0x0d,0x41,0x42,0x44,0x45)
            counts["blue_outline"]+=1
        elif t==0x14:
            counts["real_water"]+=1
assert counts["gold_block_40_43"]==32
assert counts["gold_block_46_47"]==48
receipt={"map":"MnR04C00R00","pack_sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"source_grid":"8px subtiles", "actual_block_rows":expected,"actual_path_16_glyphs":list(layout[16:32]),"trim_counts":counts}
print(json.dumps(receipt,indent=2))
