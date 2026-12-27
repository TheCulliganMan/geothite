import importlib.util,collections,json,re,argparse,subprocess
from pathlib import Path
s=importlib.util.spec_from_file_location("p","tools/check-park-scenery-source.py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
parser=argparse.ArgumentParser(description="Audit native outdoor ground phases and regenerate exact Rust source masks")
parser.add_argument("--pack",type=Path,required=True)
p=m.load(parser.parse_args().pack)
raw=p["runtime_files"];maps=p["data"]["maps"]
# Exact native outdoor map domain, matching minnesota::outdoors.
names=set("Bemidji BoundaryWaters Brainerd DetroitLakes Mankato Duluth Ely GrandMarais GrandRapids InternationalFalls LeechLake Minneapolis Moorhead Rochester StCloud StPaul StateFairgrounds Winona BemidjiNorthwoods BoundarySafari DevilsKettle ElyShorePass FieldMargin FormerShores LakeItasca LayeredFen MaraisCedarApproach MilleLacs MississippiWinonaMouth PreservePineEntry RainyRiverIcefields StaplesRailJunction TallTaleTrail StillrootGrove".split())
owners=collections.defaultdict(list)
for n,a in maps.items():
 if n.startswith("Mn") and (n[2:] in names or re.fullmatch(r'MnR\d+C\d+R\d+',n) or re.fullmatch(r'MnBoundarySafariC\d+R\d+',n)):
  owners[a["attributes"]["tileset_name"]].append(n)

# Approved, visually checked plain donor tile signatures. The raw pack
# contains the actual runtime 2bpp art, not a path name heuristic.
donors={
 "Lawn":[("johto",5),("johto_modern",5),("forest",5),("kanto",0x2c),("park",1)],
 "Path":[("johto",6),("johto_modern",6),("kanto",0x23),("kanto",0x39),("kanto",0x30),("park",2)],
 "Pavers":[("johto_modern",0x2f),("kanto",0x5b)]
}
def glyph(ts,t):
 return tuple(raw[f"gfx/tilesets/{ts}.2bpp"][t*16:(t+1)*16])
patterns={k:{(t,glyph(ts,t)) for ts,t in v} for k,v in donors.items()}
# These named winter banks have re-authored ground pixels, confirmed by
# their exact native plain ground block. They need not match green tile art.
# The ground material uses actual live snow, not the source bank's old tint.
winter_lawn=[224,225,224,224,225,224,225,225,224,225,225,225,226,225,225,224]
winter_standard={"mn_winter_bemidji","mn_winter_bemidji_northwoods","mn_winter_grand_rapids",
 "mn_winter_headwaters_stairs","mn_winter_headwaters","mn_winter_iron_range",
 "mn_winter_itasca_trail","mn_winter_tamarack"}
winter_shore={"mn_winter_north_shore","mn_outdoor_winter_stairs","mn_international_falls"}
winter_border={"mn_winter_border_pines","mn_winter_border_pines_south"}
winter_lakes={"mn_winter_gunflint","mn_winter_outdoor"}
rows=[]
for bank,ns in sorted(owners.items()):
 if bank in ("johto","johto_modern","forest","park","kanto","mn_state_fair_native"): continue
 layout=raw[f"data/tilesets/{bank}_metatiles.bin"]
 collisions=json.loads(bytes(raw[f"data/tilesets/{bank}.json"]))
 # Exact phase layout of the native open field itself proves replacement
 # pixels are grass, even when the whole bank is a winter repaint.
 private={}
 if bank in winter_standard:
  assert layout[16:32]==[6]*16 and layout[32:48]==winter_lawn
  private.update({t:"Lawn" for t in set(winter_lawn)});private[6]="Path"
 elif bank in winter_shore:
  assert layout[16:32]==[6]*16 and layout[32:48]==[5]*16
  private.update({5:"Lawn",6:"Path"})
  if bank=="mn_international_falls":
   assert layout[0x80*16:0x81*16]==[96,97,96,96,97,96,97,97,96,97,97,97,98,97,97,96]
   private.update({96:"Lawn",97:"Lawn",98:"Lawn"})
 elif bank in winter_border:
  assert layout[16:32]==winter_lawn
  private.update({t:"Lawn" for t in set(winter_lawn)})
 elif bank in winter_lakes:
  assert layout[16:32]==[5]*16 and layout[0x3c*16:0x3d*16]==winter_lawn
  private[5]="Lawn"
  private.update({t:"Lawn" for t in set(winter_lawn)})
 elif bank=="mn_mothlight_exterior":
  assert layout[16:32]==[1]*16 and layout[32:48]==[0]*16
  private.update({1:"Path",0:"Lawn"})
 uses=collections.Counter(b for n in ns for b in maps[n]["blocks"])
 count=collections.Counter()
 for block in range(len(layout)//16):
  if block not in uses: continue
  flo=collisions.get(f'{block:02x}',collisions.get(f'{block:02X}',[]))
  if len(flo)!=4: continue
  tiles=layout[block*16:block*16+16]
  masks=[0,0,0]
  for i,t in enumerate(tiles):
   if flo[(i//8)*2+(i%4//2)]!="FLOOR":continue
   matches=[private[t]] if t in private else [k for k,p in patterns.items() if (t,glyph(bank,t)) in p]
   # R4 plaza block 1 is separately owned by the park boardwalk.
   if bank=="mn_river_park" and block==1:continue
   if len(matches)!=1: continue
   kind=matches[0]
   masks[list(patterns).index(kind)]|=1<<i;count[kind]+=uses[block]
  if any(masks):rows.append((bank,block,tiles,masks))
 print(bank,len(ns),dict(count))
path=Path("crates/crystal-voxel-view/src/mesh/northstar_native_ground.rs")
lines=["//! Exact, audited private outdoor source phases. Generated from the native", "//! released pack's raw 2bpp art, metatile drawing and FLOOR collision quadrants.", "//! Canonical exact glyphs and explicitly verified private winter fields only.", "//! No tree, path sign, trap, flower, surf, stairs, warp or scripted prop changed.", "use crystal_render_api::VisualTileSource;", "use super::GroundMaterial;", "", "pub(super) fn material(s: &VisualTileSource) -> Option<GroundMaterial> {", "    if s.subtile_column >= 4 || s.subtile_row >= 4 { return None; }", "    let key = (s.tileset_id.as_ref(), s.metatile_id);", "    let (drawing, masks) = ROWS.binary_search_by_key(&key, |r| (r.0,r.1)).ok().map(|i| (ROWS[i].2,ROWS[i].3))?;", "    let i = (s.subtile_row*4+s.subtile_column) as usize;", "    if u16::from(drawing[i]) != s.tile_index { return None; }", "    let bit = 1 << i;", "    if masks[0] & bit != 0 {Some(GroundMaterial::Lawn)} else if masks[1] & bit != 0 {Some(GroundMaterial::Path)} else if masks[2] & bit != 0 {Some(GroundMaterial::Pavers)} else {None}", "}", "", "#[rustfmt::skip]", "const ROWS: &[(&str,u16,[u8;16],[u16;3])] = &["]
for bank,b,tiles,masks in rows:
 lines.append(f'    ("{bank}",0x{b:02x},{str(tiles)},{str(masks)}),')
lines.append("];")
lines.extend("""
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticated_source_phase_masks_reject_non_ground_and_stale_glyphs() {
        assert!(ROWS.windows(2).all(|pair| (pair[0].0, pair[0].1) < (pair[1].0,pair[1].1)));
        for &(bank, metatile, drawing, masks) in ROWS {
            assert_eq!(masks[0] & masks[1] | masks[0] & masks[2] | masks[1] & masks[2],0);
            for i in 0..16 {
                let mut source=VisualTileSource {tileset_id:bank.into(),metatile_id:metatile,
                    subtile_column:(i%4) as u8,subtile_row:(i/4) as u8,tile_index:drawing[i] as u16};
                let expected=[GroundMaterial::Lawn,GroundMaterial::Path,GroundMaterial::Pavers]
                    .into_iter().zip(masks).find_map(|(m,mask)| (mask & (1<<i)!=0).then_some(m));
                assert_eq!(material(&source),expected,"{bank} {metatile:x} {i}");
                source.tile_index ^= 0x100;
                assert_eq!(material(&source),None);
                source.tileset_id="unrecognized_test_bank".into();
                source.tile_index=drawing[i] as u16;
                assert_eq!(material(&source),None);
            }
        }
    }
}
""".splitlines())
path.write_text(chr(10).join(lines)+chr(10))
subprocess.run(["rustfmt","--edition","2024",str(path)],check=True)
print("rows",len(rows))
