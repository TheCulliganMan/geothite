//! Bind the shared ground cover to authored pigments before the field and
//! building cutouts sample them. Stay out of water, ice and priority masks.
use super::landscape::{Light, Surface};
use super::{
    BattleTransitionTile, CEDAR, DAWN, DAY, GREEN, Ground, LEAVES, MAPLE, NIGHT_GREEN, ORCHARD,
    PINE, Palette, Pattern, Sheet, pattern, seasonal_palette, winter,
};

pub(super) const PINES: Palette = [
    [181, 239, 132],
    [135, 202, 103],
    [52, 137, 87],
    [24, 75, 66],
];
const FROST: Palette = [
    winter::POWDER,
    [195, 224, 239],
    [78, 137, 145],
    [35, 72, 94],
];
const POWDER: Palette = [
    winter::POWDER,
    [226, 240, 251],
    [193, 218, 237],
    [82, 122, 148],
];
const LAWN: Palette = [PINES[0], [165, 222, 115], [115, 198, 99], PINES[3]];

pub(super) fn apply(
    scene: &mut Sheet<'_>,
    source: &[BattleTransitionTile],
    bank: &str,
    ground: Ground,
    light: Light,
) {
    let seasonal = seasonal_palette::is_winter(bank);
    if ground == Ground::Green && !seasonal {
        return;
    }
    for (i, tile) in source.iter().enumerate() {
        let surface = scene
            .landscape
            .as_ref()
            .map_or(Surface::Native, |s| s.surfaces[i]);
        if matches!(surface, Surface::Lake | Surface::Ice) {
            continue;
        }
        // Connection forest glyphs can use the neutral clock background
        // while retaining all three original foliage inks. Match this exact
        // alternate ramp too; a borrowed palette slot is not itself proof of
        // vegetation. The Fen/Northwoods seam used to stay vivid green in snow.
        let native_green = matches!(tile.palette, GREEN | NIGHT_GREEN)
            || (tile.palette[1..] == GREEN[1..] && matches!(tile.palette[0], DAY | DAWN));
        // The old inland seam uses another complete native conifer ramp.
        // Exact inspected day/night colors, including the neutral backing,
        // avoid turning green signage, roof trim or other props white.
        let seam_fir_day = [DAY, [99, 173, 115], [57, 107, 74], [41, 74, 66]];
        let seam_fir = tile.palette == seam_fir_day
            || tile.palette == seam_fir_day.map(|c| seasonal_palette::light_color(c, DAWN, DAY))
            || tile.palette == [[123, 115, 198], [55, 78, 102], [31, 48, 66], [23, 33, 59]];
        // Seven exposed transition-ground glyphs beside the Bemidji
        // northwestern forest use neutral clock ink in a snow/stone drawing.
        // Match all visible inks, not all numbers assigned to that palette.
        if scene.snow && bank == "mn_winter_bemidji_northwoods" {
            let clock = match light {
                Light::Day => DAY,
                Light::Morning => DAWN,
                Light::Night => [123, 115, 198],
            };
            let pale = seasonal_palette::light_color([239, 255, 255], clock, DAY);
            let grey = seasonal_palette::light_color([173, 173, 173], clock, DAY);
            let used = |color| {
                tile.indices
                    .iter()
                    .any(|&i| tile.palette[usize::from(i)] == color)
            };
            if used(clock)
                && used(pale)
                && used(grey)
                && tile
                    .indices
                    .iter()
                    .all(|&i| [clock, pale, grey].contains(&tile.palette[usize::from(i)]))
            {
                let powder = light.illuminate(POWDER);
                scene.tiles.to_mut()[i].palette = tile.palette.map(|c| {
                    if c == clock {
                        powder[0]
                    } else if c == pale {
                        powder[1]
                    } else if c == grey {
                        powder[2]
                    } else {
                        c
                    }
                });
                continue;
            }
        }
        let [_, a, b, c] = tile.palette;
        let crown = matches!([a, b, c], PINE | CEDAR | LEAVES | ORCHARD | MAPLE);
        let colors = if scene.snow {
            let motif = pattern(bank, &[], i, tile);
            match surface {
                Surface::Snow => POWDER,
                // The original text-bank gold fields have duplicated background
                // inks. Keep the low straw and standing seedheads visible but
                // carry the settled snow right through the harvest texture.
                _ if motif == Pattern::Harvest => [
                    winter::POWDER,
                    [220, 233, 238],
                    [157, 151, 136],
                    [100, 111, 128],
                ],
                _ if native_green && motif == Pattern::Meadow => POWDER,
                _ if native_green
                    || crown
                    || seam_fir
                    || surface.tree()
                    || surface == Surface::Rush =>
                {
                    FROST
                }
                _ if motif == Pattern::Trail || surface == Surface::Trail => [
                    [208, 225, 237],
                    [177, 201, 222],
                    [152, 181, 208],
                    [79, 107, 138],
                ],
                _ if motif == Pattern::Gravel || surface == Surface::Rock => winter::ROCK,
                _ if motif == Pattern::Flower && scene.ground_ink[i].is_some() => {
                    // A dormant plant protrudes through the snow, not summer-red
                    // flowers. The animation still uses the original clear mask.
                    [
                        winter::POWDER,
                        [220, 230, 227],
                        [161, 150, 126],
                        [91, 115, 126],
                    ]
                }
                _ => continue,
            }
        } else {
            match surface {
                Surface::Snow => LAWN,
                _ if seasonal && native_green && pattern(bank, &[], i, tile) == Pattern::Meadow => {
                    LAWN
                }
                Surface::Rush
                | Surface::Fir
                | Surface::Spruce
                | Surface::Orchard
                | Surface::Maple => PINES,
                Surface::Trail => [
                    [255, 247, 206],
                    [231, 214, 173],
                    [148, 123, 107],
                    [74, 57, 66],
                ],
                Surface::Rock | Surface::Gravel => [
                    [255, 222, 148],
                    [222, 165, 82],
                    [173, 107, 66],
                    [82, 57, 57],
                ],
                _ if native_green && ground != Ground::Green => {
                    tint(&mut scene.tiles.to_mut()[i].palette, ground, i, light);
                    continue;
                }
                _ => continue,
            }
        };
        scene.tiles.to_mut()[i].palette = light.illuminate(colors);
    }
}

fn tint(palette: &mut Palette, ground: Ground, glyph: usize, light: Light) {
    let strength: u16 = match ground {
        Ground::Spring => 22,
        Ground::EarlyFall => 40,
        Ground::LateFall => 78,
        _ => return,
    };
    let swatch: [[u8; 3]; 3] = match ground {
        Ground::Spring => [[239, 251, 174], [138, 221, 123], [48, 122, 84]],
        _ if glyph.is_multiple_of(3) => [[253, 211, 119], [232, 103, 46], [126, 45, 55]],
        _ => [[255, 225, 141], [225, 155, 60], [117, 74, 50]],
    };
    for (slot, color) in palette.iter_mut().zip(swatch) {
        for (v, target) in slot.iter_mut().zip(color) {
            let target = u16::from(target)
                * (if matches!(light, Light::Night) {
                    52
                } else {
                    100
                })
                / 100;
            *v = ((u16::from(*v) * (100 - strength) + target * strength) / 100) as u8;
        }
    }
}
