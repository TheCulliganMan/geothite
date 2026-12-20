//! Gym matchup card drawn on the same native canvas as the field transition.

use super::art::Canvas;
use crate::bevy_shell::{minnesota_badges, northstar_journal_art::glyph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Gym(u8);

struct Design {
    battle: &'static str,
    map: &'static str,
    name: &'static str,
    city: &'static str,
    dark: u32,
    middle: u32,
    light: u32,
}

const DESIGNS: [Design; 8] = [
    Design {
        battle: "MN_GYM_1",
        map: "MnRochesterGym",
        name: "VAREL",
        city: "ROCHESTER",
        dark: 0x243342,
        middle: 0x3e6a72,
        light: 0xf4c172,
    },
    Design {
        battle: "MN_GYM_2",
        map: "MnMankatoGym",
        name: "TORVEN",
        city: "MANKATO",
        dark: 0x44302e,
        middle: 0x915735,
        light: 0xf1c481,
    },
    Design {
        battle: "MN_GYM_3",
        map: "MnMinneapolisGym",
        name: "AVRIN",
        city: "MINNEAPOLIS",
        dark: 0x2d2945,
        middle: 0x535099,
        light: 0xf0df74,
    },
    Design {
        battle: "MN_GYM_4",
        map: "MnStPaulGym",
        name: "BRANNIC",
        city: "ST. PAUL",
        dark: 0x2d3140,
        middle: 0x546577,
        light: 0xe8be8b,
    },
    Design {
        battle: "MN_GYM_5",
        map: "MnStCloudGym",
        name: "SAVEN",
        city: "ST. CLOUD",
        dark: 0x2b3954,
        middle: 0x426e9a,
        light: 0xd2eff8,
    },
    Design {
        battle: "MN_GYM_6",
        map: "MnBrainerdGym",
        name: "SIVREN",
        city: "BRAINERD",
        dark: 0x213c48,
        middle: 0x336c8b,
        light: 0x96ede0,
    },
    Design {
        battle: "MN_GYM_7",
        map: "MnBemidjiGym",
        name: "ORLIS",
        city: "BEMIDJI",
        dark: 0x293e39,
        middle: 0x426f55,
        light: 0xd2e790,
    },
    Design {
        battle: "MN_GYM_8",
        map: "MnDuluthGym",
        name: "NOREK",
        city: "DULUTH",
        dark: 0x283a55,
        middle: 0x4d6999,
        light: 0xd5edff,
    },
];

impl Gym {
    pub(super) fn for_battle(battle: &str, map: &str) -> Option<Self> {
        DESIGNS
            .iter()
            .position(|d| d.battle == battle && d.map == map)
            .map(|index| Self(index as u8))
    }

    fn design(self) -> &'static Design {
        &DESIGNS[usize::from(self.0)]
    }
}

pub(super) struct Portrait {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) rgba: Vec<u8>,
}

pub(super) struct Matchup {
    pub(super) name: String,
    pub(super) player: Portrait,
    pub(super) leader: Portrait,
}

const INK: u32 = 0x141b30;
const CREAM: u32 = 0xfff1cd;
const LEFT: u32 = 0x2e5165;

pub(super) fn draw(canvas: &mut Canvas, gym: Gym, art: &Matchup) {
    let d = gym.design();
    let center = canvas.width / 2;
    let middle = canvas.height / 2;
    let half = ((canvas.width - 8) / 2).min(78);
    let top = middle - 56;
    let bottom = middle + 55;
    let portrait_offset = (half * 3 / 5).max(36);
    let (player_x, leader_x) = (center - portrait_offset, center + portrait_offset);
    // Center the 160px composition in every viewport; the extra space is just matte.
    for y in 0..canvas.height {
        canvas.span(0, y, canvas.width, INK);
    }
    for y in top..=bottom {
        canvas.span(center - half, y, 2 * half, d.dark);
    }
    for y in (top + 27)..(bottom - 17) {
        for x in (center - half + 3)..(center + half - 3) {
            let sx = x - center;
            let sy = y - middle;
            let split = -sy / 3;
            let right = sx >= split;
            let base = if right { d.middle } else { LEFT };
            let textured = if right {
                motif(gym.0, sx, sy)
            } else {
                (sx + sy * 2).rem_euclid(14) == 0 && sy.rem_euclid(3) == 0
            };
            let ink = if (sx - split).abs() <= 2 {
                d.light
            } else if textured {
                if right { d.dark } else { 0x3a6172 }
            } else {
                base
            };
            canvas.dot(x, y, ink);
        }
    }
    for y in [top, top + 25, bottom - 16, bottom] {
        canvas.span(center - half, y, 2 * half, d.light);
    }
    let header = format!("{} GYM", d.city);
    label(canvas, center - 8, top + 9, &header, 1, CREAM);
    let bx = center + (header.len() as i32 * 6) / 2 - 3;
    for y in -1..=20 {
        for x in -1..=20 {
            if let Some(ink) = minnesota_badges::challenge_pixel(usize::from(gym.0), x, y) {
                canvas.dot(bx + x, top + 3 + y, ink);
            }
        }
    }
    portrait(canvas, &art.player, player_x, bottom - 17);
    portrait(canvas, &art.leader, leader_x, bottom - 17);
    // The dark seam supports the lettering without covering faces.
    for dy in -15i32..=15 {
        let reach = 18 - dy.abs() / 2;
        canvas.span(
            center - reach,
            middle + dy,
            reach * 2 + 1,
            if dy.abs() == 15 { d.light } else { INK },
        );
    }
    label(canvas, center, middle - 7, "VS", 2, CREAM);
    label(canvas, player_x, bottom - 11, &art.name, 1, CREAM);
    label(canvas, leader_x, bottom - 11, d.name, 1, CREAM);
}

fn motif(slot: u8, x: i32, y: i32) -> bool {
    match slot {
        0 => y.rem_euclid(13) == 0 && x.rem_euclid(25) > 5, // pulse trace
        1 => (y + (x.rem_euclid(19) - 9).abs() / 3).rem_euclid(8) == 0, // quarry strata
        2 => (x - (y.rem_euclid(16) - 8).abs()).rem_euclid(20) == 0, // current
        3 => x.rem_euclid(14) <= 1 || (y.rem_euclid(11) == 0 && x.rem_euclid(14) == 4),
        4 => y.rem_euclid(9) <= 1 && (x + y).rem_euclid(26) > 9, // wind
        5 => (y + (x.rem_euclid(24) - 12).abs() / 3).rem_euclid(8) == 0, // waves
        6 => (y + (x.rem_euclid(18) - 9).abs()).rem_euclid(12) == 0, // pines
        _ => ((x + 2 * y).rem_euclid(22) == 0) || (x - 2 * y).rem_euclid(27) == 0,
    }
}

fn label(canvas: &mut Canvas, center: i32, y: i32, value: &str, scale: i32, ink: u32) {
    let count = value.chars().take(16).count() as i32;
    let start = center - (count * 6 - 1) * scale / 2;
    for (i, c) in value.chars().take(16).enumerate() {
        let c = if c.is_ascii() {
            c.to_ascii_uppercase() as u8
        } else {
            b'?'
        };
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    for line in 0..scale {
                        canvas.span(
                            start + (i as i32 * 6 + col) * scale,
                            y + row as i32 * scale + line,
                            scale,
                            ink,
                        );
                    }
                }
            }
        }
    }
}

fn portrait(canvas: &mut Canvas, source: &Portrait, cx: i32, bottom: i32) {
    let height = source.height.min(55);
    let width = (source.width * height / source.height).max(1);
    let left = cx - width / 2;
    let top = bottom - height;
    for y in 0..height {
        for x in 0..width {
            let pos = ((y * source.height / height * source.width + x * source.width / width) * 4)
                as usize;
            if source.rgba[pos + 3] >= 128 {
                let rgb = &source.rgba[pos..pos + 3];
                canvas.dot(
                    left + x,
                    top + y,
                    u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DESIGNS, Gym, Matchup, Portrait};
    use crate::bevy_shell::northstar_transition::{GYM_ENTRY_FRAMES, art};

    #[test]
    fn only_the_eight_matching_gym_challenges_get_cards() {
        let neutral_portrait = || Portrait {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
        let matchup = Matchup {
            name: "PLAYER".into(),
            player: neutral_portrait(),
            leader: neutral_portrait(),
        };
        for (i, design) in DESIGNS.iter().enumerate() {
            let gym = Gym::for_battle(design.battle, design.map).unwrap();
            assert_eq!(usize::from(gym.0), i);
            assert_eq!(Gym::for_battle(design.battle, "MnRoute1"), None);
            assert_eq!(Gym::for_battle("GENTLEMAN", design.map), None);
            assert_eq!(
                Gym::for_battle(&format!("{}_REMATCH", design.battle), design.map),
                None
            );
            for (w, h) in [(160, 144), (144, 312), (256, 144)] {
                for (still, reveal, expected_alpha) in [
                    (false, 0.0, 255),
                    (false, 1.0, 0),
                    (true, 0.5, 127),
                    (true, 1.0, 0),
                ] {
                    let pixels =
                        art::paint_gym(w, h, gym, &matchup, GYM_ENTRY_FRAMES, reveal, still);
                    assert!(pixels.chunks_exact(4).all(|p| p[3] == expected_alpha));
                }
            }
        }
    }
}
