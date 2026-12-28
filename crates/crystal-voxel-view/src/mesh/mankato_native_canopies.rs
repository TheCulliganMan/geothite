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
// Decoded exact mn_headwaters ALL-WALL native broadleaf halves, paired
// with the already-reviewed pine halves above. The northern linked source
// has an additional eight-block-deep approach; no walkable grass, floor,
// bank decoration or rails are included. Coordinates are 8px source glyphs.
const ROUTE3_HARDWOOD: &[[i32; 2]] = &[
    [12, 0], // raw block be
    [16, 0], // raw block bb
    [28, 0], // raw block be
    [36, 0], // raw block ba
    [64, 0], // raw block bb
    [68, 0], // raw block ae
    [20, 4], // raw block be
    [0, 8], // raw block ae
    [0, 12], // raw block ae
    [0, 16], // raw block bb
    [76, 24], // raw block ba
    [0, 28], // raw block ae
    [4, 28], // raw block be
    [12, 28], // raw block be
    [40, 28], // raw block be
];
const ROUTE3_NORTH_PINE: &[[i32; 2]] = &[
    [0, 64], // raw block c5
    [2, 64], // raw block c5
    [6, 64], // raw block e8
    [90, 64], // raw block e7
    [92, 64], // raw block ef
    [94, 64], // raw block ef
    [0, 68], // raw block c5
    [2, 68], // raw block c5
    [4, 68], // raw block f4
    [6, 68], // raw block f4
    [34, 68], // raw block e7
    [88, 68], // raw block ec
    [90, 68], // raw block ec
    [92, 68], // raw block f4
    [94, 68], // raw block f4
    [0, 72], // raw block ea
    [2, 72], // raw block ea
    [32, 72], // raw block f0
    [34, 72], // raw block f0
    [88, 72], // raw block ea
    [90, 72], // raw block ea
    [92, 72], // raw block f0
    [94, 72], // raw block f0
    [2, 76], // raw block e6
    [32, 76], // raw block ea
    [34, 76], // raw block ea
    [88, 76], // raw block ef
    [90, 76], // raw block ef
    [94, 76], // raw block e6
    [2, 80], // raw block e6
    [34, 80], // raw block e7
    [90, 80], // raw block c6
    [92, 80], // raw block f4
    [94, 80], // raw block f4
    [2, 84], // raw block c6
    [32, 84], // raw block ee
    [34, 84], // raw block ee
    [84, 84], // raw block c5
    [86, 84], // raw block c5
    [88, 84], // raw block c5
    [90, 84], // raw block c5
    [92, 84], // raw block ef
    [94, 84], // raw block ef
    [0, 88], // raw block f0
    [2, 88], // raw block f0
    [4, 88], // raw block f4
    [6, 88], // raw block f4
    [34, 88], // raw block e8
    [86, 88], // raw block e6
    [88, 88], // raw block ea
    [90, 88], // raw block ea
    [92, 88], // raw block ec
    [94, 88], // raw block ec
    [0, 92], // raw block ec
    [2, 92], // raw block ec
    [4, 92], // raw block ec
    [6, 92], // raw block ec
    [8, 92], // raw block ef
    [10, 92], // raw block ef
    [12, 92], // raw block c4
    [14, 92], // raw block c4
    [16, 92], // raw block c4
    [18, 92], // raw block c4
    [22, 92], // raw block e6
    [26, 92], // raw block c6
    [30, 92], // raw block e7
    [34, 92], // raw block c6
    [38, 92], // raw block e6
    [64, 92], // raw block f0
    [66, 92], // raw block f0
    [68, 92], // raw block c4
    [70, 92], // raw block c4
    [84, 92], // raw block c5
    [86, 92], // raw block c5
    [88, 92], // raw block ef
    [90, 92], // raw block ef
    [94, 92], // raw block e6
];
const ROUTE3_NORTH_HARDWOOD: &[[i32; 2]] = &[
    [4, 64], // raw block e8
    [88, 64], // raw block e7
    [32, 68], // raw block e7
    [0, 76], // raw block e6
    [92, 76], // raw block e6
    [0, 80], // raw block e6
    [32, 80], // raw block e7
    [88, 80], // raw block c6
    [0, 84], // raw block c6
    [32, 88], // raw block e8
    [84, 88], // raw block e6
    [20, 92], // raw block e6
    [24, 92], // raw block c6
    [28, 92], // raw block e7
    [32, 92], // raw block c6
    [36, 92], // raw block e6
    [92, 92], // raw block e6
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
    let (sites, hardwood) = match map {
        "MnMankato" => (MANKATO, &[][..]),
        "MnR03C00R01" => (ROUTE3, ROUTE3_HARDWOOD),
        "MnR03C00R00" => (ROUTE3_NORTH_PINE, ROUTE3_NORTH_HARDWOOD),
        _ => return None,
    };
    if hardwood.contains(&p) {
        // Use the actual native sculpture of overlapping closed boughs,
        // not the tall riparian leaf-strip mesh selected by regional
        // fallback. Winter uses the matching real frosted branching oak.
        let maple = (p[0] / 2 + p[1] / 4) % 3 == 0;
        let clear=if maple {Tree::Maple}else{Tree::Oak};
        let tree=if snow{clear.winter_form()}else{clear};
        return Some((GroveFamily::Minnesota { tree, kanto: false }, 0.79));
    }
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
    fn connected_route_keeps_open_grass_and_distinct_hardwood_seasons() {
        let source = |p: [i32; 2], tile_index| VisualTileSource {
            tileset_id: "johto".into(), metatile_id: 5,
            subtile_column: p[0].rem_euclid(4) as u8, subtile_row: 0, tile_index,
        };
        for (map, sites) in [("MnR03C00R01", ROUTE3_HARDWOOD),
            ("MnR03C00R00", ROUTE3_NORTH_HARDWOOD)] {
            for &p in sites {
                let s = source(p, 0x1e);
                assert!(matches!(screen(map, p, &s, 4, false),
                    Some((GroveFamily::Minnesota { tree: Tree::Maple | Tree::Oak, .. }, _))));
                assert!(matches!(screen(map, p, &s, 4, true),
                    Some((GroveFamily::Minnesota { tree: Tree::WinterOak | Tree::WinterMaple, .. }, _))));
                assert!(screen(map, p, &source(p, 0x05), 4, false).is_none());
            }
        }
        // Actual R01 raw C9 encounter grass and adjacent floor.
        for p in [[36,12], [24,20], [40,20]] {
            assert!(screen("MnR03C00R01", p, &source(p,0x1e), 4, false).is_none());
        }
    }

    #[test]
    fn exact_native_gate_and_route_pine_receipts() {
        assert_eq!(MANKATO.len(), 48);
        assert_eq!(ROUTE3.len(), 69);
        assert_eq!(ROUTE3_HARDWOOD.len(), 15);
        assert_eq!(ROUTE3_NORTH_PINE.len(), 77);
        assert_eq!(ROUTE3_NORTH_HARDWOOD.len(), 17);
        for (map, sites) in [("MnMankato", MANKATO), ("MnR03C00R01", ROUTE3),
            ("MnR03C00R01", ROUTE3_HARDWOOD), ("MnR03C00R00", ROUTE3_NORTH_PINE),
            ("MnR03C00R00", ROUTE3_NORTH_HARDWOOD)] {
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
