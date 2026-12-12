//! A trainer's field outfit, shared by character creation, the card and the world.
//!
//! Choice indices are persisted. Append new choices instead of reordering them.
//! Pose and portrait art are rendered on demand and never enter a save.

use serde::{Deserialize, Serialize};

#[cfg(test)]
use crate::world::map::Direction;

/// Compact cosmetic selections, independent of the story's trainer identity.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlayerAppearance {
    /// Complexion shared by the face, ears and hands.
    pub skin: u8,
    /// Hair silhouette, worn both with and without headwear.
    pub hair_style: u8,
    /// Hair and eyebrow color.
    pub hair_color: u8,
    /// Hat style, with zero indicating no headwear.
    pub headwear: u8,
    /// Main coat color.
    pub outfit: u8,
    /// Highlight color shared by the hat, scarf and trim.
    pub accent: u8,
    /// Eye shape and gaze.
    pub eyes: u8,
    /// Eye color.
    pub iris: u8,
    /// Cheek details and face paint.
    pub marks: u8,
    /// Eyewear silhouette.
    pub glasses: u8,
    /// Facial expression.
    pub expression: u8,
    /// Body proportions.
    pub build: u8,
    /// Outerwear shape.
    pub jacket: u8,
    /// Lower garment.
    pub bottoms: u8,
    /// Lower garment color.
    pub pants: u8,
    /// Footwear color.
    pub boots: u8,
    /// Bag shape, or no bag.
    pub bag: u8,
    /// Embroidered motif.
    pub emblem: u8,
}

impl PlayerAppearance {
    /// Rows in the appearance editor.
    pub const LABELS: [&'static str; 18] = [
        "SKIN", "HAIR", "COLOR", "HAT", "COAT", "TRIM", "EYES", "IRIS", "MARKS", "SPECS", "MOOD",
        "BUILD", "TOP", "LEGS", "DYE", "BOOTS", "BAG", "PATCH",
    ];

    /// Display names in save-file order, sized for the native menu.
    pub const CHOICES: [&'static [&'static str]; 18] = [
        &["WARM", "LIGHT", "GOLD", "TAN", "BROWN", "DEEP"],
        &["SWEEP", "CURLS", "BOB", "CROP", "PONY", "BRAIDS"],
        &[
            "BROWN", "BLACK", "HONEY", "RED", "SILVER", "PLUM", "BLUE", "PINK",
        ],
        &["NONE", "CAP", "BEANIE", "BAND"],
        &[
            "LAKE", "PINE", "BERRY", "GOLD", "PLUM", "INK", "MINT", "SNOW",
        ],
        &[
            "RUST", "SUN", "ICE", "LIME", "ROSE", "NAVY", "WHITE", "LILAC",
        ],
        &["OPEN", "SOFT", "BOLD", "WINK", "HAPPY"],
        &["HAZEL", "BLUE", "GREEN", "GRAY", "AMBER", "VIOLET"],
        &["NONE", "SPECKS", "BLUSH", "STRIPE", "STAR"],
        &["NONE", "ROUND", "SQUARE", "SHADES", "VISOR"],
        &["SMILE", "GRIN", "CALM", "FOCUS", "WOW"],
        &["MEDIUM", "SLIM", "BROAD"],
        &["PARKA", "HOODIE", "VEST", "FLEECE", "CAPE", "SHELL"],
        &["PANTS", "SHORTS", "SKIRT", "CARGO"],
        &[
            "DENIM", "BROWN", "INK", "OLIVE", "SAND", "PLUM", "SNOW", "RUST",
        ],
        &[
            "BROWN", "DENIM", "INK", "OLIVE", "SAND", "PLUM", "SNOW", "RUST",
        ],
        &["PACK", "SLING", "POUCH", "NONE"],
        &["STAR", "HEART", "PINE", "MOON", "BOLT", "NONE"],
    ];

    /// Selected index for a menu row. Returns zero for non-appearance rows.
    pub fn value(&self, index: usize) -> u8 {
        match index {
            0 => self.skin,
            1 => self.hair_style,
            2 => self.hair_color,
            3 => self.headwear,
            4 => self.outfit,
            5 => self.accent,
            6 => self.eyes,
            7 => self.iris,
            8 => self.marks,
            9 => self.glasses,
            10 => self.expression,
            11 => self.build,
            12 => self.jacket,
            13 => self.bottoms,
            14 => self.pants,
            15 => self.boots,
            16 => self.bag,
            17 => self.emblem,
            _ => 0,
        }
    }

    /// Display the current selection, or an empty label for an invalid row or choice.
    pub fn choice(&self, index: usize) -> &'static str {
        Self::CHOICES
            .get(index)
            .and_then(|choices| choices.get(usize::from(self.value(index))))
            .copied()
            .unwrap_or_default()
    }

    /// Advance a single row, wrapping in either direction. Other rows are ignored.
    pub fn cycle(&mut self, index: usize, delta: i8) {
        let slot = match index {
            0 => &mut self.skin,
            1 => &mut self.hair_style,
            2 => &mut self.hair_color,
            3 => &mut self.headwear,
            4 => &mut self.outfit,
            5 => &mut self.accent,
            6 => &mut self.eyes,
            7 => &mut self.iris,
            8 => &mut self.marks,
            9 => &mut self.glasses,
            10 => &mut self.expression,
            11 => &mut self.build,
            12 => &mut self.jacket,
            13 => &mut self.bottoms,
            14 => &mut self.pants,
            15 => &mut self.boots,
            16 => &mut self.bag,
            17 => &mut self.emblem,
            _ => return,
        };
        let count = Self::CHOICES[index].len() as i16;
        *slot = (i16::from(*slot) + i16::from(delta)).rem_euclid(count) as u8;
    }

    /// Whether every field names a supported option.
    pub fn is_valid(&self) -> bool {
        Self::CHOICES
            .iter()
            .enumerate()
            .all(|(index, choices)| usize::from(self.value(index)) < choices.len())
    }

    /// Primary sRGB ink used by a row. The hat and scarf use the same trim.
    /// Non-appearance rows return black.
    pub fn swatch(&self, index: usize) -> [u8; 3] {
        let palette = Palette::from(*self);
        let color = match index {
            0 => palette.skin[1],
            1 | 2 => palette.hair[1],
            3 | 5 => palette.trim[1],
            4 => palette.coat[1],
            7 => palette.iris[1],
            14 => palette.pants[1],
            15 => palette.boots[1],
            _ => 0,
        };
        let [_, r, g, b] = color.to_be_bytes();
        [r, g, b]
    }

    /// Battle introduction, facing the opponent, as 48×48 RGBA8.
    pub fn back_portrait(&self) -> [u8; 48 * 48 * 4] {
        let mut canvas = Canvas::<48, 48>::new();
        canvas.draw_back(self);
        canvas.rgba(self, true)
    }

    /// Centered, full-figure 48×56 card illustration in row-major RGBA8.
    pub fn portrait(&self) -> [u8; 48 * 56 * 4] {
        let mut canvas = Canvas::<48, 56>::new();
        canvas.draw_portrait(self);
        canvas.rgba(self, false)
    }
}

// Three inks per material, from shadow to highlight. Darks are shifted toward
// violet so the coat, boots and warm skin stay distinct even in a tiny pose.
type Ramp = [u32; 3];
const SKIN: [Ramp; 6] = [
    [0xc2694e, 0xffbe88, 0xffe3bf],
    [0xde8b77, 0xffcfac, 0xffebce],
    [0xb85b38, 0xe6984e, 0xffc373],
    [0x94442f, 0xc77649, 0xf3a56a],
    [0x6d352b, 0x9f5337, 0xd78254],
    [0x482435, 0x733a31, 0xa35c44],
];
const HAIR: [Ramp; 8] = [
    [0x3b202f, 0x713532, 0xbc6342],
    [0x29223a, 0x393554, 0x645a7b],
    [0x9d502e, 0xe99a42, 0xffdf82],
    [0x773033, 0xc74b31, 0xff8a40],
    [0x706685, 0xb9bbd0, 0xf5f6ea],
    [0x472953, 0x824087, 0xcd77bd],
    [0x283976, 0x3c68b5, 0x7bc6ec],
    [0x88295c, 0xe25a87, 0xffacc0],
];
const COAT: [Ramp; 8] = [
    [0x172579, 0x3151c8, 0x88acef],
    [0x19494c, 0x20784f, 0x79c374],
    [0x762448, 0xbf3658, 0xf87871],
    [0xad4c2c, 0xf39221, 0xffdf59],
    [0x4a2f76, 0x8252ba, 0xce95ec],
    [0x251e39, 0x394565, 0x777fa0],
    [0x176675, 0x4ac1aa, 0xaef7cb],
    [0x7a84a3, 0xd1d8dd, 0xfffeee],
];
const TRIM: [Ramp; 8] = [
    [0xa02438, 0xf33631, 0xff9456],
    [0xc2691f, 0xffc22b, 0xfff495],
    [0x2166a1, 0x60c9f6, 0xd5f7ff],
    [0x53762e, 0xb5d644, 0xeafa90],
    [0xa32f66, 0xf76291, 0xffbbca],
    [0x232247, 0x3f4582, 0x737ed8],
    [0x968aa4, 0xf8ecd9, 0xffffff],
    [0x594596, 0xab87e4, 0xecd2f9],
];

#[path = "player_battle_art.rs"]
mod player_battle_art;
#[path = "player_field_art.rs"]
mod player_field_art;
#[path = "player_trainer_art.rs"]
mod player_trainer_art;

const IRIS: [Ramp; 6] = [
    [0x392139, 0x754637, 0xcc9056],
    [0x184889, 0x238fda, 0x8be8ff],
    [0x165944, 0x229e62, 0x77eeac],
    [0x3d4961, 0x7989a1, 0xbdcada],
    [0x7e3d20, 0xd88a26, 0xffdb63],
    [0x58318f, 0x9a50cd, 0xe29cff],
];
const PANTS: [Ramp; 8] = [
    [0x2a2942, 0x4b526f, 0x858fb1],
    [0x6a3536, 0xbe683e, 0xec9758],
    [0x211d2e, 0x333040, 0x64607c],
    [0x344336, 0x687946, 0xa6bd6f],
    [0x916149, 0xdab77e, 0xffe9ac],
    [0x442452, 0x733c71, 0xc076aa],
    [0x9085a0, 0xe4e4e0, 0xfff9f0],
    [0x782c3d, 0xc95035, 0xff9355],
];
const BOOTS: [Ramp; 8] = [
    PANTS[1], PANTS[0], PANTS[2], PANTS[3], PANTS[4], PANTS[5], PANTS[6], PANTS[7],
];

struct Palette {
    skin: Ramp,
    iris: Ramp,
    pants: Ramp,
    boots: Ramp,
    hair: Ramp,
    coat: Ramp,
    trim: Ramp,
}

impl From<PlayerAppearance> for Palette {
    fn from(look: PlayerAppearance) -> Self {
        let ramp = |colors: &[Ramp], index: u8| {
            colors.get(usize::from(index)).copied().unwrap_or(colors[0])
        };
        Self {
            skin: ramp(&SKIN, look.skin),
            iris: ramp(&IRIS, look.iris),
            pants: ramp(&PANTS, look.pants),
            boots: ramp(&BOOTS, look.boots),
            hair: ramp(&HAIR, look.hair_color),
            coat: ramp(&COAT, look.outfit),
            trim: ramp(&TRIM, look.accent),
        }
    }
}

impl Palette {
    fn pixel(&self, ink: u8) -> [u8; 4] {
        let color = match ink {
            b'S' => self.skin[0],
            b's' => self.skin[1],
            b'l' => self.skin[2],
            b'H' => self.hair[0],
            b'h' => self.hair[1],
            b'i' => self.hair[2],
            b'C' => self.coat[0],
            b'c' => self.coat[1],
            b'v' => self.coat[2],
            b'A' => self.trim[0],
            b'a' => self.trim[1],
            b't' => self.trim[2],
            b'#' => 0x130e2b,
            b'w' => 0xf7f5f7,
            b'k' => 0xe5cca2,
            b'e' => self.iris[1],
            b'E' => self.iris[0],
            b'f' => 0xf53537,
            b'p' => 0xeb7165,
            b'd' => self.pants[1],
            b'D' => self.pants[0],
            b'u' => self.pants[2],
            b'r' => self.boots[1],
            b'R' => self.boots[0],
            b'n' => 0x283352,
            b'm' => 0x79d5f2,
            b'b' => 0xbe683e,
            b'B' => 0x6a3536,
            b'g' => 0xffc24f,
            b'.' => return [0; 4],
            _ => unreachable!("unknown player sprite ink"),
        };
        let [_, r, g, b] = color.to_be_bytes();
        [r, g, b, 255]
    }
}

struct Canvas<const W: usize, const H: usize>([[u8; W]; H]);

impl<const W: usize, const H: usize> Canvas<W, H> {
    fn new() -> Self {
        Self([[b'.'; W]; H])
    }

    // Dots let earlier layers show through. Fixed coordinates anchor hair and
    // hats to the head across all the field poses.
    fn layer(&mut self, x: usize, y: usize, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ink) in row.bytes().enumerate() {
                if ink != b'.' {
                    self.0[y + dy][x + dx] = ink;
                }
            }
        }
    }

    fn rgba<const N: usize>(&self, look: &PlayerAppearance, mirror: bool) -> [u8; N] {
        let palette = Palette::from(*look);
        debug_assert_eq!(N, W * H * 4);
        let mut rgba = [0; N];
        for (y, row) in self.0.iter().enumerate() {
            for (x, &ink) in row.iter().enumerate() {
                let offset = (y * W + if mirror { W - 1 - x } else { x }) * 4;
                rgba[offset..offset + 4].copy_from_slice(&palette.pixel(ink));
            }
        }
        rgba
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, PlayerAppearance};

    #[test]
    fn appearance_choices_wrap_and_each_changes_the_preview() {
        let start = PlayerAppearance::default();
        for (row, choices) in PlayerAppearance::CHOICES.iter().enumerate() {
            let mut look = start;
            for choice in *choices {
                assert!(look.is_valid());
                assert_eq!(look.choice(row), *choice);
                let before = look.portrait();
                let back = look.back_portrait();
                let sprite = look.sprite(Direction::Down, false);
                look.cycle(row, 1);
                assert!(
                    look.portrait() != before || look.back_portrait() != back,
                    "portrait row {row}, {choice}"
                );
                assert!(
                    row >= 6 || look.sprite(Direction::Down, false) != sprite,
                    "field row {row}, {choice}"
                );
            }
            assert_eq!(look, start);
            look.cycle(row, -1);
            assert_eq!(look.choice(row), choices[choices.len() - 1]);
        }
        let invalid = PlayerAppearance {
            headwear: 255,
            ..start
        };
        assert!(!invalid.is_valid());
    }

    #[test]
    fn each_jacket_shows_the_build_trim_and_bag_patch() {
        let mut look = PlayerAppearance::default();
        for _ in PlayerAppearance::CHOICES[12] {
            for row in [11, 5, 17] {
                for _ in PlayerAppearance::CHOICES[row] {
                    let before = look.portrait();
                    look.cycle(row, 1);
                    assert!(before != look.portrait(), "invisible row {row} on {look:?}");
                }
            }
            assert!((13..=34).contains(&look.portrait_face_x()));
            look.cycle(12, 1);
        }
    }

    #[test]
    fn every_hat_and_hairstyle_fits_all_poses() {
        let mut look = PlayerAppearance::default();
        for _ in PlayerAppearance::CHOICES[1] {
            for _ in PlayerAppearance::CHOICES[3] {
                for pose in [
                    PlayerAppearance::sprite,
                    PlayerAppearance::bike_sprite,
                    PlayerAppearance::canoe_sprite,
                ] {
                    for facing in [
                        Direction::Down,
                        Direction::Up,
                        Direction::Left,
                        Direction::Right,
                    ] {
                        let idle = pose(&look, facing, false);
                        let step = pose(&look, facing, true);
                        assert!(idle != step, "no movement for {look:?} facing {facing:?}");
                    }
                }
                for pixels in [&look.portrait()[..], &look.back_portrait()[..]] {
                    assert!(
                        pixels
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .any(|pixel| pixel[3] == 255)
                    );
                    assert_eq!(pixels[3], 0);
                }
                look.cycle(3, 1);
            }
            look.cycle(1, 1);
        }
    }
}
