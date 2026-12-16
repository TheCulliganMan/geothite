//! Timing sheets measured in native portrait pixels. Draw into the original
//! picture bank so feet cannot drift off the platform or into the HUD.

use super::eyes::{Eye, Lid};
use super::{Element, Impact};

#[derive(Clone, Copy)]
pub(super) enum Motion {
    Breathe,
    Prowl,
    Flower,
    Bob,
    Spring,
    Hover,
    Float,
    Heavy,
}

#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
pub(super) struct Pose {
    rise: i8,
    lean: i8,
    airborne: bool,
    lid: Lid,
    light: Option<u32>,
}

impl Motion {
    pub(super) fn for_species(species: &str) -> Self {
        match species {
            "kindlit" | "rimepelt" | "borealynx" | "trailpup" | "pathfang" | "waywolf"
            | "velvawn" | "shedstag" | "burrbud" | "bristub" | "latchquill" => Self::Prowl,
            "pouchid" | "slipperina" | "cyprielle" | "pasquib" | "thawbonnet" | "vernacape"
            | "bluestip" | "stembolt" | "prairion" | "riceling" | "reedraft" | "zizalith"
            | "pinit" | "pitchwick" | "pyropine" | "podlet" | "bitterry" => Self::Flower,
            "birchit" | "portabeau" | "voyagear" | "loobit" | "yodeloon" | "reverloon"
            | "tapduck" | "dartduck" | "greytag" | "pipboom" | "boomruff" | "prairondo"
            | "owletch" | "hollowl" | "gloamowl" | "burrowbill" | "vanechick" => Self::Bob,
            "chorip" | "choirbog" | "clickit" | "windhopper" | "nibbin" | "flurrit"
            | "hareskift" | "tussnip" | "curdlet" | "squeakurd" | "pufflare" => Self::Spring,
            "rustlebee" | "patchebee" | "rivetqueen" | "mayquip" | "hatchrush" | "midgebit"
            | "skeeterex" | "dakotaskip" | "mothosaic" | "mosquitan" | "hushbat" | "deepulse"
            | "noctector" | "bankwing" | "flossail" | "parafloss" => Self::Hover,
            "jiglet" | "trollure" | "crappeller" | "rillbow" | "torrout" | "pikeling"
            | "pikeman" | "musketunge" | "cinderfin" | "brinebraze" | "sparkveil" | "aurorill"
            | "polarisma" | "kettlurk" | "flourgeist" | "berryboo" | "loomlet" | "inverveil"
            | "mitwist" | "mispair" | "shawlter" | "wickit" | "splitbeam" => Self::Float,
            "tugget" | "lakernaut" | "taconib" | "pelletank" | "taconarch" | "cindore"
            | "pelletor" | "mesablast" | "babehemoth" | "kensigard" | "castorock" | "castoroar"
            | "fortigard" | "cloisterra" | "verdigrim" | "goalossus" | "contrakett" => Self::Heavy,
            _ => Self::Breathe,
        }
    }

    pub(super) fn idle(self, millis: u64, back: bool, blinks: bool) -> Pose {
        // One slow inhale and a longer pause, two quick nods, or a gathering
        // crouch and hop. Positive lean points toward the other battler.
        let (tempo, heights, leans): (u64, &[i8], &[i8]) = match self {
            Self::Breathe => (215, &[0, 0, 1, 1, 2, 1, 1, 0, 0, -1], &[]),
            Self::Prowl => (
                180,
                &[0, 1, 1, 0, -1, -2, -2, -1, 0, 0, 0],
                &[0, 0, 0, 0, 1, 1, 1, 1],
            ),
            Self::Flower => (
                270,
                &[0, 1, 1, 0, -1, 0, 1, 1, 0, -1],
                &[0, 1, 1, 1, 0, -1, -1, -1],
            ),
            Self::Bob => (
                145,
                &[0, 1, 2, 1, 0, -1, 0, 1, 0, 0, 0, 0],
                &[0, 0, 0, 0, 1, 1],
            ),
            Self::Spring => (115, &[0, -1, -2, 0, 2, 3, 2, 0, -1, 0, 0, 0, 0, 0], &[]),
            Self::Hover => (118, &[0, 1, 2, 3, 3, 2, 1, 0, 1, 1], &[0, 0, 0, 1, 1, 1, 1]),
            Self::Float => (
                230,
                &[0, 1, 2, 2, 1, 0, -1, -1, 0],
                &[0, 1, 1, 1, 0, 0, -1, -1, -1],
            ),
            Self::Heavy => (320, &[0, 0, 1, 1, 1, 0, 0, -1, 0, 0], &[]),
        };
        let beat = ((millis / tempo) % heights.len() as u64) as usize;
        let rise = heights[beat];
        let lean = leans.get(beat).copied().unwrap_or_default();
        let lid = if blinks {
            // A quick double blink every other cycle.
            match millis % 8_570 {
                1_200..=1_244 | 1_335..=1_379 | 5_930..=5_969 | 6_270..=6_309 => Lid::Lowered,
                1_245..=1_334 | 5_970..=6_049 | 6_310..=6_389 => Lid::Closed,
                _ => Lid::Open,
            }
        } else {
            Lid::Open
        };
        Pose {
            rise,
            lean: if back { lean } else { -lean },
            airborne: rise > 0 && !back && matches!(self, Self::Hover | Self::Float | Self::Spring),
            lid,
            light: None,
        }
    }

    pub(super) fn flinch(self, hit: Impact, back: bool) -> Pose {
        let (mut rise, mut recoil, lid): (i8, i8, Lid) = match hit.age {
            0 => (-1, 1, Lid::Lowered),
            1..=3 => (-3, 2, Lid::Closed),
            4..=5 => (-2, 1, Lid::Closed),
            6..=7 => (-1, 0, Lid::Lowered),
            8..=10 => (1, -1, Lid::Open),
            _ => return Pose::default(),
        };
        if hit.age < 6 {
            match hit.element {
                Element::Electric if hit.age % 3 == 2 => recoil = -recoil,
                Element::Ice if hit.age > 1 => (rise, recoil) = (-1, 1),
                Element::Flying | Element::Water => (rise, recoil) = (rise / 2, recoil + 1),
                Element::Fighting | Element::Rock | Element::Ground => rise -= 1,
                Element::Ghost | Element::Psychic => rise = -rise,
                _ => {}
            }
            if hit.strong && hit.age < 4 {
                recoil += recoil.signum();
            }
        }
        let heavy = matches!(self, Self::Heavy);
        let lean = if heavy { recoil.clamp(0, 1) } else { recoil };
        Pose {
            rise: if heavy { rise.max(-1) } else { rise },
            lean: if back { -lean } else { lean },
            airborne: false,
            lid,
            light: (hit.age < 5).then(|| hit.element.colors()[if hit.age < 2 { 2 } else { 1 }]),
        }
    }
}

impl Pose {
    pub(super) fn draw(self, pixels: &mut [[u8; 4]], width: usize, eyes: &[Eye]) {
        // Eyelid masks verify the original ink count before the rim light
        // changes any outlines along a cheek.
        if self.lid != Lid::Open {
            for eye in eyes {
                eye.close(pixels, width, self.lid);
            }
        }
        if let Some(light) = self.light {
            // Light only the contour and the adjacent two pixels. Eyes and
            // identity colors survive even on a very pale partner.
            let [_, r, g, b] = light.to_be_bytes();
            for i in 0..pixels.len() {
                if pixels[i][3] == 0 {
                    continue;
                }
                let x = i % width;
                let edge = (1..=3).find(|&d| {
                    x < d || x + d >= width || i < d * width
                        || pixels[i - d][3] == 0 || pixels[i + d][3] == 0
                        || pixels[i - d * width][3] == 0
                });
                if let Some(d) = edge {
                    for (channel, target) in pixels[i].iter_mut().zip([r, g, b]) {
                        *channel = ((usize::from(*channel) * d + usize::from(target) * (4 - d)) / 4) as u8;
                    }
                }
            }
        }
        let Some(first) = pixels.iter().position(|p| p[3] != 0) else {
            return;
        };
        let top = first / width;
        let last = pixels.iter().rposition(|p| p[3] != 0).unwrap_or(first);
        let height = last / width + 1 - top;
        // Move head and shoulders as one drawing. Absorb the displacement in
        // the lower torso, keeping the final sixth (feet or cropped back) fixed.
        let rise = self.rise.min(top as i8);
        let start = top + height * 3 / 5;
        let end = top + height * 5 / 6;
        let torso = (end - start).max(1);
        // Limit the entire lean at once. Clamping individual rows can tear
        // a wing or an ear away from its outline at the edge of a picture.
        let mut lean = i32::from(self.lean);
        if lean != 0 {
            for row in pixels.chunks_exact(width) {
                if lean > 0 {
                    let room = row.iter().rev().take_while(|p| p[3] == 0).count();
                    lean = lean.min(room as i32);
                } else {
                    let room = row.iter().take_while(|p| p[3] == 0).count();
                    lean = lean.max(-(room as i32));
                }
            }
        }
        if rise == 0 && lean == 0 {
            return;
        }
        let original = pixels.to_vec();
        for (y, row) in pixels.chunks_exact_mut(width).enumerate() {
            let weight = if self.airborne {
                torso
            } else {
                end.saturating_sub(y).min(torso)
            };
            let offset = |distance: i32| {
                let n = (distance.unsigned_abs() as usize * weight + torso / 2) / torso;
                n as i32 * distance.signum()
            };
            let src = y as i32 + offset(i32::from(rise));
            if !(0..width as i32).contains(&src) {
                row.fill([0; 4]);
                continue;
            }
            let i = src as usize * width;
            row.copy_from_slice(&original[i..i + width]);
            let shift = offset(lean);
            if shift > 0 {
                row.rotate_right(shift as usize);
            } else if shift < 0 {
                row.rotate_left((-shift) as usize);
            }
        }
    }
}
