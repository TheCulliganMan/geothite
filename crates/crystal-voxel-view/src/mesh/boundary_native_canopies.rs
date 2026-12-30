//! Each Boundary Waters half-plot owns its evergreen species and short or
//! tall stature. Vary age within that class in small, persistent stands.

use crystal_core::northstar::tree_seasons::{WindbreakTree, boundary};
use crystal_render_api::VisualTileSource;

use crate::foliage::{GroveFamily, Tree};

fn age(x: i32, z: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x8933_8759) ^ (z as u32).wrapping_mul(0x3193_f859);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^= n >> 15;
    (n >> 16) as f32 / 65535.
}

pub(super) fn screen(
    map: &str,
    [x, z]: [i32; 2],
    source: &VisualTileSource,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    if height != 4
        || source.tileset_id.as_ref() != "johto"
        || source.metatile_id != 5
        || source.tile_index != 0x1e
        || source.subtile_row != 0
        || source.subtile_column != x.rem_euclid(4) as u8
    {
        return None;
    }
    let half = boundary::half_at(map, x, z)?;
    // A few tall leaders break up the skyline. A short native crown always
    // stays below its neighbors. All thresholds are independent of season,
    // streaming order, and whichever map currently owns the camera.
    let individual = age(x + 21, z + 41);
    let cohort = age((x + 2) / 9, (z + 5) / 11);
    let growth = cohort * 0.44 + individual * 0.56;
    let mature = !half.short && growth > 0.365;
    let (clear, scale) = match (half.tree, mature) {
        (WindbreakTree::Spruce, true) if growth > 0.715 => (Tree::Spruce, 0.89 + growth * 0.11),
        (WindbreakTree::Spruce, true) => (Tree::AtlasSpruce, 0.82 + growth * 0.38),
        (WindbreakTree::Cedar, true) => (Tree::AtlasCedar, 0.86 + growth * 0.42),
        (WindbreakTree::Spruce, false) => (Tree::ScreenSpruce, 0.94 + individual * 0.11),
        (WindbreakTree::Cedar, false) => (Tree::ScreenCedar, 0.95 + individual * 0.13),
        _ => return None,
    };
    let tree = if snow { clear.winter_form() } else { clear };
    let scale = if half.short { 0.66 + 0.18 * growth } else { scale };
    Some((GroveFamily::Minnesota { tree, kanto: false }, scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_bwca_902_physical_halves_remain_evergreen_year_round() {
        let mut n = 0;
        let mut mature = 0;
        for y in (0..96).step_by(4) {
            for x in (0..128).step_by(2) {
                let p = [x, y];
                let Some(half) = boundary::half_at("MnBoundaryWaters", x, y) else {
                    continue;
                };
                let mut s = VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 5,
                    tile_index: 0x1e,
                    subtile_column: (x % 4) as u8,
                    subtile_row: 0,
                };
                let Some((GroveFamily::Minnesota { tree, kanto: false }, scale)) =
                    screen("MnBoundaryWaters", p, &s, 4, false)
                else {
                    panic!("native evergreen at {p:?}");
                };
                assert!(matches!((half.tree, tree),
                    (WindbreakTree::Spruce, Tree::ScreenSpruce | Tree::Spruce | Tree::AtlasSpruce)
                    | (WindbreakTree::Cedar, Tree::ScreenCedar | Tree::AtlasCedar)
                ));
                assert_eq!(scale < 0.85, half.short);
                if !matches!(tree, Tree::ScreenSpruce | Tree::ScreenCedar) {
                    mature += 1;
                }
                assert_eq!(
                    screen("MnBoundaryWaters", p, &s, 4, true),
                    Some((GroveFamily::Minnesota { tree: tree.winter_form(), kanto: false }, scale))
                );
                assert!(screen("MnBoundarySafariC00R00", p, &s, 4, true).is_none());
                assert!(screen("MnBoundaryWaters", p, &s, 2, true).is_none());
                s.metatile_id = 0x90;
                assert!(screen("MnBoundaryWaters", p, &s, 4, true).is_none());
                n += 1;
            }
        }
        assert_eq!(n, 902);
        assert!(mature > 0 && mature < n);
    }
}
