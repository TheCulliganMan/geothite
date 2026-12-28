//! Native Headwaters lake forest taxonomy after complete source proof.
use crate::foliage::{GroveFamily, Tree};
use crystal_core::northstar::lake_groves::{self, Crown};
use crystal_render_api::VisualTileSource;
pub(super) fn family(crown: Crown, snow: bool) -> (GroveFamily, f32) {
    let (clear, scale) = match crown {
        Crown::Birch => (Tree::Birch, 0.84),
        Crown::Maple => (Tree::Maple, 0.86),
        Crown::WhitePine => (Tree::WhitePine, 0.88),
        Crown::Spruce => (Tree::ScreenSpruce, 1.),
        Crown::Cedar => (Tree::ScreenCedar, 1.),
    };
    let tree = if snow { clear.winter_form() } else { clear };
    (GroveFamily::Minnesota { tree, kanto: false }, scale)
}
pub(super) fn screen(
    map: &str,
    p: [i32; 2],
    s: &VisualTileSource,
    width: usize,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    // The native resolver has already validated the full two-by-four crown
    // and actual ground donor. The normalized stock crown is accepted only
    // when the original raw source owner appears in the shared ledger.
    let source_bank = match map {
        "MnLeechLake" | "MnLakeItasca" | "MnMilleLacs" => "mn_headwaters",
        "MnBrainerd" => "mn_outdoor_johto_stairs",
        "MnGrandRapids" => "mn_winter_grand_rapids",
        "MnGrandMarais" => "mn_marais_shore",
        "MnDetroitLakes" => "mn_detroit_lakes_glacier_rail",
        "MnR14C00R00" => "mn_itasca_thaw",
        _ => return None,
    };
    if width != 2
        || height != 4
        || (if map=="MnGrandRapids" {
            // Its private native e3 forest source is canonically projected
            // to modern stock 05. Accept only this complete crown donor.
            s.tileset_id.as_ref()!="johto_modern" || s.tile_index!=0x1e
        } else {
            !(s.tileset_id.as_ref()=="johto" || s.tileset_id.as_ref()==source_bank)
                || s.tile_index!=0x1e
        })
        || s.metatile_id != 5
        || s.subtile_row != 0
        || s.subtile_column != p[0].rem_euclid(4) as u8
        || !matches!(s.subtile_column, 0 | 2)
    {
        return None;
    }
    Some(family(lake_groves::half(map, p)?, snow))
}
pub(super) fn mixed(map: &str, p: [i32; 2], donor: u16, snow: bool) -> Option<(GroveFamily, f32)> {
    Some(family(lake_groves::mixed_half(map, p, donor)?, snow))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_stock_northwoods_maps_keep_original_front_crown_in_every_season() {
        for (map,bank,w,h,blocks) in [
            ("MnLakeItasca","mn_headwaters",24,24,184),
            ("MnBrainerd","mn_outdoor_johto_stairs",32,24,330),
            ("MnGrandMarais","mn_marais_shore",20,19,62),
            ("MnDetroitLakes","mn_detroit_lakes_glacier_rail",24,18,162),
            ("MnR14C00R00","mn_itasca_thaw",32,24,54),
        ] {
            let mut count=0;
            for y in 0..h {for x in 0..w {for side in [0,2] {
                let p=[x*4+side,y*4];
                let Some(crown)=lake_groves::half(map,p) else {continue;};
                let mut s=VisualTileSource {
                    tileset_id:bank.into(), metatile_id:5,
                    subtile_column:side as u8,subtile_row:0,tile_index:0x1e
                };
                for snow in [false,true] {
                    assert_eq!(screen(map,p,&s,2,4,snow),Some(family(crown,snow)));
                    s.tileset_id="johto".into();
                    assert_eq!(screen(map,p,&s,2,4,snow),Some(family(crown,snow)));
                    s.tileset_id=bank.into();
                }
                s.tile_index=0x1f;
                assert!(screen(map,p,&s,2,4,false).is_none());
                count+=1;
            }}}
            assert_eq!(count,blocks*2,"{map}");
        }
    }
    #[test]
    fn rapids_private_civic_forest_uses_its_actual_modern_donor_and_mixed_front_tree(){
        let mut count=0;
        for y in (0..96).step_by(4){for x in (0..96).step_by(2){
            let p=[x,y];
            let Some(crown)=lake_groves::half("MnGrandRapids",p)else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:5,subtile_column:(x%4)as u8,
                subtile_row:0,tile_index:0x1e};
            for snow in [false,true]{assert_eq!(screen("MnGrandRapids",p,&s,2,4,snow),Some(family(crown,snow)));}
            s.tileset_id="johto".into();
            assert!(screen("MnGrandRapids",p,&s,2,4,true).is_none());
            count+=1;
        }}
        assert_eq!(count,658);
    }
    #[test]
    fn source_guard_and_season_forms_follow_native_lake_families() {
        let mut actual = [0; 2];
        for (map, w, h) in [("MnLeechLake", 32, 24), ("MnMilleLacs", 24, 28)] {
            for y in 0..h {
                for x in 0..w {
                    for half in [0, 2] {
                        let p = [x * 4 + half, y * 4];
                        let Some(crown) = lake_groves::half(map, p) else {
                            continue;
                        };
                        let mut s = VisualTileSource {
                            tileset_id: "johto".into(),
                            metatile_id: 5,
                            subtile_column: half as u8,
                            subtile_row: 0,
                            tile_index: 0x1e,
                        };
                        for snow in [false, true] {
                            assert_eq!(screen(map, p, &s, 2, 4, snow), Some(family(crown, snow)));
                        }
                        assert!(screen(map, p, &s, 4, 4, true).is_none());
                        s.tile_index = 0x1f;
                        assert!(screen(map, p, &s, 2, 4, true).is_none());
                        actual[usize::from(matches!(crown, Crown::Birch | Crown::Maple))] += 1;
                    }
                }
            }
        }
        assert_eq!(
            actual,
            [857, 477],
            "exact existing front stems and private source families"
        );
    }
}
