//! Exact original north gate windbreak and linked Route3 pine-half plots.
//! Receipts from fresh base624 raw WALL source recipes; the live projection
//! folds complete private crowns into Johto stock 05, so owner and local
//! coordinates are used only *after* that exact complete plot is verified.
use crate::foliage::{GroveFamily, Tree};
use crystal_render_api::VisualTileSource;
const MANKATO: &[[i32; 2]] = &[
    [16, 0], // raw block 05
    [18, 0], // raw block 05
    [20, 0], // raw block 05
    [22, 0], // raw block 05
    [24, 0], // raw block 05
    [26, 0], // raw block 05
    [28, 0], // raw block 05
    [30, 0], // raw block 05
    [32, 0], // raw block 05
    [34, 0], // raw block 05
    [36, 0], // raw block 05
    [38, 0], // raw block 05
    [40, 0], // raw block 05
    [42, 0], // raw block 05
    [44, 0], // raw block 05
    [46, 0], // raw block 05
    [52, 0], // raw block 05
    [54, 0], // raw block 05
    [56, 0], // raw block 05
    [58, 0], // raw block 05
    [60, 0], // raw block 05
    [62, 0], // raw block 05
    [64, 0], // raw block 05
    [66, 0], // raw block 05
    [68, 0], // raw block 05
    [70, 0], // raw block 05
    [72, 0], // raw block 05
    [74, 0], // raw block 05
    [76, 0], // raw block 05
    [78, 0], // raw block 05
    [80, 0], // raw block 05
    [82, 0], // raw block 05
    [24, 4], // raw block 05
    [26, 4], // raw block 05
    [28, 4], // raw block 05
    [30, 4], // raw block 05
    [40, 4], // raw block 05
    [42, 4], // raw block 05
    [44, 4], // raw block 05
    [46, 4], // raw block 05
    [52, 4], // raw block 05
    [54, 4], // raw block 05
    [80, 4], // raw block 05
    [82, 4], // raw block 05
    [44, 8], // raw block 05
    [46, 8], // raw block 05
    [80, 8], // raw block 05
    [82, 8], // raw block 05
];
const ROUTE3: &[[i32; 2]] = &[
    [0, 0],   // raw block c1
    [2, 0],   // raw block c1
    [4, 0],   // raw block ac
    [6, 0],   // raw block ac
    [8, 0],   // raw block c4
    [10, 0],  // raw block c4
    [14, 0],  // raw block be
    [18, 0],  // raw block bb
    [20, 0],  // raw block ac
    [22, 0],  // raw block ac
    [24, 0],  // raw block bc
    [26, 0],  // raw block bc
    [30, 0],  // raw block be
    [38, 0],  // raw block ba
    [66, 0],  // raw block bb
    [70, 0],  // raw block ae
    [0, 4],   // raw block bc
    [2, 4],   // raw block bc
    [4, 4],   // raw block c4
    [6, 4],   // raw block c4
    [8, 4],   // raw block c1
    [10, 4],  // raw block c1
    [22, 4],  // raw block be
    [24, 4],  // raw block c5
    [26, 4],  // raw block c5
    [2, 8],   // raw block ae
    [2, 12],  // raw block ae
    [2, 16],  // raw block bb
    [0, 20],  // raw block bc
    [2, 20],  // raw block bc
    [76, 20], // raw block c5
    [78, 20], // raw block c5
    [80, 20], // raw block c2
    [82, 20], // raw block c2
    [0, 24],  // raw block c1
    [2, 24],  // raw block c1
    [48, 24], // raw block bc
    [50, 24], // raw block bc
    [78, 24], // raw block ba
    [80, 24], // raw block c2
    [82, 24], // raw block c2
    [2, 28],  // raw block ae
    [6, 28],  // raw block be
    [8, 28],  // raw block c8
    [10, 28], // raw block c8
    [14, 28], // raw block be
    [16, 28], // raw block c2
    [18, 28], // raw block c2
    [20, 28], // raw block ac
    [22, 28], // raw block ac
    [24, 28], // raw block c1
    [26, 28], // raw block c1
    [28, 28], // raw block ac
    [30, 28], // raw block ac
    [32, 28], // raw block c2
    [34, 28], // raw block c2
    [42, 28], // raw block be
    [44, 28], // raw block c1
    [46, 28], // raw block c1
    [48, 28], // raw block bc
    [50, 28], // raw block bc
    [52, 28], // raw block ad
    [54, 28], // raw block ad
    [72, 28], // raw block ac
    [74, 28], // raw block ac
    [76, 28], // raw block c5
    [78, 28], // raw block c5
    [80, 28], // raw block c2
    [82, 28], // raw block c2
];
pub(super) fn screen(
    map: &str,
    p: [i32; 2],
    s: &VisualTileSource,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    if height != 4
        || s.tileset_id.as_ref() != "johto"
        || s.metatile_id != 5
        || s.tile_index != 0x1e
        || s.subtile_row != 0
        || s.subtile_column != p[0].rem_euclid(4) as u8
        || !matches!(s.subtile_column, 0 | 2)
    {
        return None;
    }
    let sites = match map {
        "MnMankato" => MANKATO,
        "MnR03C00R01" => ROUTE3,
        _ => return None,
    };
    if !sites.contains(&p) {
        return None;
    }
    let cedar = (p[0].div_euclid(2) + p[1].div_euclid(4) * 7).rem_euclid(5) == 0;
    let tree = match (cedar, snow) {
        (true, true) => Tree::ScreenSnowCedar,
        (true, false) => Tree::ScreenCedar,
        (false, true) => Tree::ScreenSnowSpruce,
        (false, false) => Tree::ScreenSpruce,
    };
    Some((GroveFamily::Minnesota { tree, kanto: false }, 1.0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_gate_and_route_pine_receipts() {
        assert_eq!(MANKATO.len(), 48);
        assert_eq!(ROUTE3.len(), 69);
        for (map, sites) in [("MnMankato", MANKATO), ("MnR03C00R01", ROUTE3)] {
            for &p in sites {
                let s = VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 5,
                    subtile_column: p[0].rem_euclid(4) as u8,
                    subtile_row: 0,
                    tile_index: 0x1e,
                };
                assert!(screen(map, p, &s, 4, false).is_some());
                assert!(screen(map, p, &s, 4, true).is_some());
                assert!(screen("MnR20C00R00", p, &s, 4, true).is_none());
                assert!(screen(map, p, &s, 2, false).is_none());
            }
        }
    }
}
