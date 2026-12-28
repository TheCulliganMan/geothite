//! Native Headwaters lake forest taxonomy after complete source proof.
use crate::foliage::{GroveFamily, Tree};
use crystal_core::northstar::lake_groves::{self, Crown};
use crystal_render_api::VisualTileSource;
fn family(crown: Crown, snow: bool) -> (GroveFamily, f32) {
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
    if width != 2
        || height != 4
        || !matches!(s.tileset_id.as_ref(), "johto" | "mn_headwaters")
        || s.metatile_id != 5
        || s.tile_index != 0x1e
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
