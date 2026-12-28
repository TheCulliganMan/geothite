//! Native Route19 northern compact evergreen Headbutt crown. Both clear
//! and snow LCD renders retain this same dark pointed 16px canopy; it is
//! exactly the top and bottom of the Johto evergreen drawing. Do not use
//! the tall habitat-random birch/aspen model on these already-authenticated
//! complete 2x2 source plots, or change the physical Headbutt collision.
use crate::foliage::{GroveFamily, Tree};
use crystal_render_api::VisualTileSource;

fn receipt([x, y]: [i32; 2], block: u16, phase: [u8; 2], glyph: u16) -> bool {
    if x < 0 || y < 0 || glyph != 0x1e || phase != [x.rem_euclid(4) as u8, y.rem_euclid(4) as u8] {
        return false;
    }
    let at = (x.div_euclid(4), y.div_euclid(4));
    match block {
        // Full raw HEADBUTT_TREE blocks and exact small exposed edge halves.
        0x61 => {
            matches!(
                at,
                (11..=16, 10..=11)
                    | (16 | 18 | 19, 12)
                    | (18 | 19, 13 | 15)
                    | (12..=14 | 18 | 19, 16..=17)
                    | (18, 18)
                    | (11, 19..=20)
                    | (14, 21..=22)
                    | (13 | 14, 23)
            ) && matches!(phase, [0 | 2, 0 | 2])
        }
        0x5d => matches!(at, (11..=15, 12) | (11 | 12, 21)) && matches!(phase, [0 | 2, 0]),
        0x62 => at == (7, 19) && matches!(phase, [2, 0 | 2]),
        0x3d => at == (27, 10) && phase == [2, 0],
        _ => false,
    }
}

pub(super) fn screen(
    map: &str,
    p: [i32; 2],
    s: &VisualTileSource,
    width: usize,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    if map != "MnR19C00R00"
        || width != 2
        || height != 2
        || s.tileset_id.as_ref() != "johto"
        || !receipt(
            p,
            s.metatile_id,
            [s.subtile_column, s.subtile_row],
            s.tile_index,
        )
    {
        return None;
    }
    // One consistent compact dark cedar-like evergreen family, with the
    // same model height in snow; the per-plot natural variation remains.
    let clear = Tree::ScreenCedar;
    let tree = if snow { clear.winter_form() } else { clear };
    Some((GroveFamily::Minnesota { tree, kanto: false }, 0.74))
}

// Separate full native WALL crowns: the original north packed art differs
// from the south forest and from the tiny interactive Headbutt drawing.
pub(super) fn tall(
    map: &str,
    p: [i32; 2],
    s: &VisualTileSource,
    width: usize,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    if width != 2
        || height != 4
        || s.tileset_id.as_ref() != "johto"
        || s.metatile_id != 5
        || s.tile_index != 0x1e
        || s.subtile_row != 0
        || s.subtile_column != p[0].rem_euclid(4) as u8
    {
        return None;
    }
    use crystal_core::northstar::tree_seasons::route19::{Crown, crown_at};
    let clear = match crown_at(map, p[0], p[1])? {
        Crown::Cedar => Tree::ScreenCedar,
        Crown::Spruce => Tree::ScreenSpruce,
    };
    Some((
        GroveFamily::Minnesota {
            tree: if snow { clear.winter_form() } else { clear },
            kanto: false,
        },
        1.,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_packed_evergreens_keep_the_two_native_forms_and_original_scale() {
        let mut count = [0; 2];
        use crystal_core::northstar::tree_seasons::route19::{Crown, crown_at};
        for y in (0i32..96).step_by(4) {
            for x in (0i32..128).step_by(2) {
                let p = [x, y];
                let Some(kind) = crown_at("MnR19C00R00", x, y) else {
                    continue;
                };
                let mut s = VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 5,
                    tile_index: 0x1e,
                    subtile_column: (x % 4) as u8,
                    subtile_row: 0,
                };
                let clear = match kind {
                    Crown::Cedar => Tree::ScreenCedar,
                    Crown::Spruce => Tree::ScreenSpruce,
                };
                count[usize::from(kind == Crown::Spruce)] += 1;
                assert_eq!(
                    tall("MnR19C00R00", p, &s, 2, 4, false),
                    Some((
                        GroveFamily::Minnesota {
                            tree: clear,
                            kanto: false
                        },
                        1.
                    ))
                );
                assert_eq!(
                    tall("MnR19C00R00", p, &s, 2, 4, true),
                    Some((
                        GroveFamily::Minnesota {
                            tree: clear.winter_form(),
                            kanto: false
                        },
                        1.
                    ))
                );
                assert!(tall("MnR19C00R01", p, &s, 2, 4, true).is_none());
                assert!(tall("MnR19C00R00", p, &s, 2, 2, false).is_none());
                s.tile_index = 0x1f;
                assert!(tall("MnR19C00R00", p, &s, 2, 4, false).is_none());
            }
        }
        assert_eq!(count, [298, 298]);
    }
    #[test]
    fn actual_161_crown_origins_exclude_tall_forest_and_south_chunk() {
        let mut count = 0;
        let mut blocks = [0; 4];
        for y in 0i32..96 {
            for x in 0i32..128 {
                let p = [x, y];
                let phase = p.map(|v| v.rem_euclid(4) as u8);
                for (i, b) in [0x61, 0x5d, 0x62, 0x3d].into_iter().enumerate() {
                    if !receipt(p, b, phase, 0x1e) {
                        continue;
                    }
                    count += 1;
                    blocks[i] += 1;
                    let s = VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: b,
                        subtile_column: phase[0],
                        subtile_row: phase[1],
                        tile_index: 0x1e,
                    };
                    assert_eq!(
                        screen("MnR19C00R00", p, &s, 2, 2, false),
                        Some((
                            GroveFamily::Minnesota {
                                tree: Tree::ScreenCedar,
                                kanto: false
                            },
                            0.74
                        ))
                    );
                    assert_eq!(
                        screen("MnR19C00R00", p, &s, 2, 2, true),
                        Some((
                            GroveFamily::Minnesota {
                                tree: Tree::ScreenSnowCedar,
                                kanto: false
                            },
                            0.74
                        ))
                    );
                    assert!(screen("MnR19C00R01", p, &s, 2, 2, true).is_none());
                    assert!(screen("MnR19C00R00", p, &s, 2, 4, false).is_none());
                    assert!(!receipt(p, 5, phase, 0x1e));
                    assert!(!receipt(p, b, phase, 0x1f));
                }
            }
        }
        assert_eq!(count, 161);
        assert_eq!(blocks, [144, 14, 2, 1]);
    }
}
