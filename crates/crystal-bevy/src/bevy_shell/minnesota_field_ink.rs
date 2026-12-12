//! Four-colour ramps for Minnesota's classic outdoor tiles. The packed 8×8
//! drawings, including all dithering and animation frames, stay intact.

use std::borrow::Cow;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Palette, ResolvedRenderSource, seasonal_palette,
};

type Color = [u8; 3];

// These are the shared native RGB555 banks after expansion. Match whole
// ramps, so a private tree, sign or cliff that borrows the same palette slot
// keeps its own art.
const GREEN: Palette = [[181, 255, 82], [99, 206, 8], [41, 115, 0], [57; 3]];
const DAY: Color = [222, 255, 222];
const DAWN: Color = [231, 255, 132];
const PINE: [Color; 3] = [[148, 196, 108], [54, 127, 82], [25, 69, 58]];
const WATER: Palette = [[255; 3], [66, 99, 255], [8, 33, 255], [57; 3]];
const NIGHT_GREEN: Palette = [[123, 115, 198], [66, 107, 156], [0, 90, 107], [0; 3]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pattern {
    Meadow,
    Trail,
    Gravel,
    Forest,
    Flower,
    Harvest,
    Other,
}

// The same atlas address can be part of a cliff on a different sheet.
// Check the ink coverage of the three repeating ground patterns as well
// as their addresses. Do this once per sheet, never per map placement.
fn pattern(bank: &str, forest: &[u8], glyph: usize, tile: &BattleTransitionTile) -> Pattern {
    if forest.contains(&(glyph as u8)) {
        return Pattern::Forest;
    }
    if glyph == 3 {
        return Pattern::Flower;
    }
    if matches!(
        (bank, glyph),
        ("mn_prairie_kanto", 0x80..=0x82) | ("mn_prairie_headwaters", 0x35 | 0x5b)
    ) {
        return Pattern::Harvest;
    }
    let mut counts = [0_u8; 4];
    for &ink in &tile.indices {
        counts[usize::from(ink)] += 1;
    }
    match (glyph, counts) {
        (0x01 | 0x05 | 0x2c | 0x35, [37, 24, 3, 0] | [30, 30, 4, 0]) => Pattern::Meadow,
        (0x06 | 0x39 | 0x41, [58, 6, 0, 0]) => Pattern::Trail,
        (0x11 | 0x3c | 0x48, [7, 47, 10, 0]) => Pattern::Gravel,
        _ => Pattern::Other,
    }
}

fn palette(pattern: Pattern, source: Palette, morning: bool) -> Option<Palette> {
    let lawn = [181, 239, 132];
    let ink = match source {
        // Short steps for the checkerboard on open ground. Reserve the
        // strong green silhouettes for encounter grass and tree outlines.
        GREEN => match pattern {
            Pattern::Meadow => [lawn, [165, 222, 115], [115, 198, 99], [33, 74, 57]],
            Pattern::Forest => [[140, 214, 115], [107, 189, 90], [49, 132, 74], [24, 74, 57]],
            _ => [lawn, [115, 206, 82], [49, 132, 74], [24, 66, 57]],
        },
        [DAY | DAWN, [255, 156, 198], [247, 82, 49], [57, 57, 57]]
            if pattern == Pattern::Flower =>
        {
            [lawn, [255, 198, 165], [247, 82, 82], [123, 49, 66]]
        }
        [DAY | DAWN, [173, 173, 173], [107, 107, 107], [57, 57, 57]] => {
            let fleck = if pattern == Pattern::Trail {
                [231, 214, 173]
            } else {
                [214, 189, 148]
            };
            [[255, 247, 206], fleck, [148, 123, 107], [74, 57, 66]]
        }
        [DAY | DAWN, [198, 148, 57], [165, 123, 24], [57, 57, 57]] => {
            if pattern == Pattern::Gravel {
                [
                    [239, 198, 115],
                    [222, 165, 82],
                    [198, 140, 74],
                    [82, 57, 57],
                ]
            } else {
                [
                    [255, 222, 148],
                    [222, 165, 82],
                    [173, 107, 66],
                    [82, 57, 57],
                ]
            }
        }
        _ => return None,
    };
    // Warm the morning light in RGB555, one step per channel.
    Some(if morning {
        ink.map(|[r, g, b]: Color| {
            [((r >> 3) + 1).min(31), (g >> 3) - 1, (b >> 3) - 1].map(|v| (v << 3) | (v >> 2))
        })
    } else {
        ink
    })
}

fn field_palette(pattern: Pattern, source: Palette, time: &str) -> Option<Palette> {
    if source[1..] == PINE {
        // Private evergreen inks don't inherit the shared clock palette.
        return Some(match time {
            "morn" | "morning" => [source[0], [189, 222, 99], [74, 156, 74], [33, 82, 57]],
            "nite" | "night" => [source[0], [107, 156, 181], [57, 90, 140], [24, 41, 82]],
            _ => [source[0], [148, 214, 107], [57, 148, 90], [24, 82, 66]],
        });
    }
    if matches!(time, "nite" | "night") {
        return match source {
            NIGHT_GREEN => Some(match pattern {
                Pattern::Meadow => [
                    [115, 156, 189],
                    [99, 140, 181],
                    [74, 115, 156],
                    [24, 33, 74],
                ],
                Pattern::Forest => [[99, 140, 181], [82, 115, 156], [41, 74, 123], [24, 41, 82]],
                _ => [[115, 156, 189], [74, 123, 165], [33, 74, 115], [16, 33, 66]],
            }),
            [[123, 115, 198], [90, 90, 156], [57, 57, 99], [0, 0, 0]] => Some([
                [165, 156, 214],
                [123, 115, 173],
                [82, 74, 132],
                [33, 33, 66],
            ]),
            _ => None,
        };
    }
    if source == WATER {
        return Some([
            [115, 198, 247],
            [90, 189, 239],
            [49, 148, 222],
            [41, 66, 132],
        ]);
    }
    // Harvest grass borrows the text bank, whose first two inks are
    // identical. Separate the straw and grain only on those field tiles.
    if pattern == Pattern::Harvest && source[0] == source[1] {
        return Some([[255, 239, 132], [239, 189, 74], [148, 90, 33], [82, 49, 49]]);
    }
    palette(pattern, source, matches!(time, "morn" | "morning"))
}

// Preserve the snowline, ice and seasonal clock lighting. Mixed banks
// have both snow and thawed grass along the North Shore.
fn winter_palette(pattern: Pattern, source: Palette) -> Option<Palette> {
    match source {
        [base, [239, 255, 255], [90, 140, 132], [41, 74, 66]] => {
            Some([base, [173, 222, 222], [82, 148, 148], [41, 82, 90]])
        }
        [
            [239, 255, 255],
            [173, 173, 173],
            [107, 107, 107],
            [57, 57, 57],
        ] if pattern == Pattern::Trail => Some([source[0], [173, 198, 222], source[2], source[3]]),
        [
            [239, 255, 255] | DAY,
            [198, 148, 57],
            [165, 123, 24],
            [57, 57, 57],
        ] if pattern == Pattern::Gravel => Some([
            [247, 214, 156],
            [206, 165, 107],
            [181, 132, 82],
            [82, 57, 57],
        ]),
        WATER => Some([
            [148, 222, 247],
            [99, 198, 239],
            [57, 140, 206],
            [41, 66, 123],
        ]),
        GREEN if pattern == Pattern::Meadow => Some([
            [165, 222, 173],
            [148, 206, 165],
            [107, 181, 140],
            [33, 82, 82],
        ]),
        GREEN => Some([[165, 222, 173], [99, 181, 132], [41, 115, 99], [24, 66, 74]]),
        _ => None,
    }
}

fn outdoors(map: &str, environment: Option<&str>) -> bool {
    map.starts_with("Mn") && matches!(environment, Some("TOWN" | "ROUTE" | "FOREST"))
}

/// Buildings sample this same sheet for the grass and stone between roofs.
pub(super) struct Sheet<'a> {
    pub(super) tiles: Cow<'a, [BattleTransitionTile]>,
}

pub(super) fn sheet<'a>(
    source: &ResolvedRenderSource<'_>,
    tiles: &'a [BattleTransitionTile],
    layout: &[u8],
) -> Sheet<'a> {
    if !outdoors(
        &source.map.map_name,
        source.map.attributes.environment.as_deref(),
    ) {
        return Sheet {
            tiles: Cow::Borrowed(tiles),
        };
    }
    outdoor_sheet(
        &source.tileset.tileset_id,
        &source.art_key.time_of_day,
        tiles,
        layout,
    )
}

fn outdoor_sheet<'a>(
    bank: &str,
    time: &str,
    tiles: &'a [BattleTransitionTile],
    layout: &[u8],
) -> Sheet<'a> {
    let mut classic = Sheet {
        tiles: Cow::Borrowed(tiles),
    };
    if time == "dark" {
        return classic;
    }
    let winter = seasonal_palette::is_winter(bank);
    // Block 05 uses the lightest ink between the trees on the shared
    // forest sheets. Other sheets reuse those slots for different objects.
    let forest = layout
        .get(80..96)
        .filter(|block| {
            block.starts_with(&[0x1e, 0x1f, 0x1e, 0x1f]) && block.ends_with(&[0x3e, 0x3f])
        })
        .unwrap_or_default();
    for (i, tile) in tiles.iter().enumerate() {
        let pattern = pattern(bank, forest, i, tile);
        let colors = if winter {
            winter_palette(pattern, tile.palette)
        } else {
            field_palette(pattern, tile.palette, time)
        };
        if let Some(colors) = colors {
            classic.tiles.to_mut()[i].palette = colors;
        }
    }
    classic
}

impl Sheet<'_> {
    /// Bind colour after resolving the animation, leaving the frame and its
    /// priority mask alone. A borrowed atlas may have custom room drawings.
    pub(super) fn apply(&self, glyph: u8, frame: &mut BattleTransitionTile) -> bool {
        let Cow::Owned(tiles) = &self.tiles else {
            return false;
        };
        let palette = tiles[usize::from(glyph)].palette;
        if palette == frame.palette {
            return false;
        }
        frame.palette = palette;
        true
    }
}

/// The base and priority layers use identical inks. Keep the clipped alpha
/// mask in the latter, including the holes between individual grass blades.
pub(super) fn blit(slots: &[usize], tiles: &[BattleTransitionTile], data: &mut [u8]) {
    let width = CLASSIC_SCROLL_TILES_X as usize;
    for &slot in slots {
        let tile = &tiles[slot];
        let left = slot % width * 8;
        let top = slot / width * 8;
        for (y, row) in tile.indices.as_chunks::<8>().0.iter().enumerate() {
            let start = ((top + y) * width * 8 + left) * 4;
            let (pixels, _) = data[start..start + 32].as_chunks_mut::<4>();
            for (&ink, dst) in row.iter().zip(pixels) {
                if dst[3] != 0 {
                    dst[..3].copy_from_slice(&tile.palette[usize::from(ink)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bevy::asset::Assets;
    use bevy::image::Image;
    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    use super::super::load_tileset_art;
    use super::{
        BattleTransitionTile, CLASSIC_SCROLL_TILES_X, GREEN, PINE, Pattern, WATER, blit,
        field_palette, outdoor_sheet, outdoors, palette, pattern, winter_palette,
    };

    #[test]
    fn colour_binding_preserves_the_current_wave_and_priority_mask() {
        let tile = BattleTransitionTile {
            indices: [2; 64],
            palette: WATER,
            priority_from_row: Some(4),
        };
        let atlas = [tile.clone()];
        let mut animated = tile;
        animated.indices = std::array::from_fn(|i| (i % 4) as u8);
        let wave = animated.indices;
        let sheet = outdoor_sheet("johto", "day", &atlas, &[]);
        assert!(sheet.apply(0, &mut animated));
        assert_ne!(animated.palette, WATER);
        assert_eq!(animated.indices, wave);
        assert_eq!(animated.priority_from_row, Some(4));
        let palette = animated.palette;
        let dark = outdoor_sheet("johto", "dark", &atlas, &[]);
        assert!(!dark.apply(0, &mut animated));
        assert_eq!(animated.palette, palette);
    }

    #[test]
    fn reused_ground_slots_keep_their_own_design() {
        let mut drawing = BattleTransitionTile {
            indices: [0; 64],
            palette: GREEN,
            priority_from_row: None,
        };
        drawing.indices[37..61].fill(1);
        drawing.indices[61..].fill(2);
        assert_eq!(pattern("johto", &[], 5, &drawing), Pattern::Meadow);
        drawing.indices[0] = 3;
        assert_eq!(
            pattern("mn_mothlight_exterior", &[], 5, &drawing),
            Pattern::Other
        );
    }

    #[test]
    fn pine_outlines_follow_the_clock() {
        let original = [super::DAY, PINE[0], PINE[1], PINE[2]];
        let day = field_palette(Pattern::Other, original, "day").expect("lit pine");
        let night = field_palette(Pattern::Other, original, "nite").expect("moonlit pine");
        for i in 1..=3 {
            assert!(day[i][1] > night[i][1]);
        }
    }

    #[test]
    fn quiet_ground_meets_the_blades_without_masking_their_shape() {
        let low = palette(Pattern::Meadow, GREEN, false).expect("ground");
        let tall = palette(Pattern::Other, GREEN, false).expect("encounters");
        assert_eq!(low[0], tall[0]);
        assert!(low[0][1] - low[1][1] < 20);
        assert!(low[1][1] - tall[2][1] > 60);
        assert_ne!(palette(Pattern::Other, GREEN, true), Some(tall));
        let tile = BattleTransitionTile {
            indices: std::array::from_fn(|i| (i % 4) as u8),
            palette: tall,
            priority_from_row: Some(0),
        };
        let mut data = vec![255; CLASSIC_SCROLL_TILES_X as usize * 64 * 4];
        data[32..36].fill(0);
        blit(&[1], &[tile.clone(), tile], &mut data);
        assert_eq!(&data[28..36], &[255, 255, 255, 255, 0, 0, 0, 0]);
        assert_eq!(&data[36..39], &tall[1]);
        assert_eq!(data[39], 255);
    }

    #[test]
    fn shared_sheets_retain_other_regions_indoor_and_private_art() {
        assert!(outdoors("MnR01C00R00", Some("ROUTE")));
        assert!(outdoors("MnWinona", Some("TOWN")));
        assert!(!outdoors("NewBarkTown", Some("TOWN")));
        assert!(!outdoors("MnWinonaHome1F", Some("INDOOR")));
        assert_ne!(
            winter_palette(Pattern::Meadow, GREEN),
            palette(Pattern::Meadow, GREEN, false)
        );
        let mut private = GREEN;
        private[1] = [152, 205, 89];
        assert!(palette(Pattern::Meadow, private, false).is_none());
        assert!(palette(Pattern::Meadow, [[0; 3]; 4], false).is_none());
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing MnR01C00R00"]
    fn route_one_daylight_matches_the_grass_below_the_barn() -> anyhow::Result<()> {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("pack path"));
        let assets = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &assets,
            read_loaded_verified_compiled_game_pack(&path)?,
        )?;
        let root = runtime.materialize_runtime_files()?;
        let map = &runtime.data().maps["MnR01C00R00"];
        let bank = &map.attributes.tileset_name;
        let definition = &runtime.data().tilesets[bank];
        assert!(outdoors(
            "MnR01C00R00",
            map.attributes.environment.as_deref()
        ));
        // Walking square (40, 22) is the northwest corner of its metatile.
        let block = map.blocks[11 * usize::from(map.attributes.width) + 20];
        let start = 16 * usize::from(block);
        let mut images = Assets::<Image>::default();
        for time in ["day", "morn", "nite", "dark"] {
            let art = load_tileset_art(&root, bank, time, &definition.palette_map, &mut images)?;
            let classic = outdoor_sheet(bank, time, &art.transition_tiles, &art.metatile_layout);
            for (i, tile) in art.transition_tiles.iter().enumerate() {
                let mut rendered = tile.clone();
                classic.apply(u8::try_from(i)?, &mut rendered);
                assert_eq!(rendered.indices, tile.indices, "{time} tile {i:#04x}");
                assert_eq!(rendered.priority_from_row, tile.priority_from_row);
                assert_eq!(classic.tiles[i].indices, tile.indices);
            }
            let grass = [0, 1, 4, 5].map(|offset| usize::from(art.metatile_layout[start + offset]));
            assert_eq!(grass, [5, 4, 4, 4]);
            let ink = |i: usize| {
                let tile = &art.transition_tiles[i];
                palette(pattern(bank, &[], i, tile), tile.palette, time == "morn")
            };
            for glyph in grass {
                assert_eq!(
                    ink(glyph).is_some(),
                    matches!(time, "day" | "morn"),
                    "{time}"
                );
            }
            assert!(
                ink(0x14).is_none(),
                "water should use its own frame palette"
            );
        }
        Ok(())
    }
}
