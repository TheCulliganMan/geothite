//! Additional hand drawings for the daily routine of the outdoor cast.
//! The five-pixel props sit on the same shoulder and wrist as the local and
//! duty poses. Draw the profile once, then mirror it with the character.
use crystal_render_api::northstar_cast::{Facing, Gesture, Outerwear};

use super::{Period, Street};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell::field_life) enum Prop {
    None,
    Checklist(u8),
    Parcel(u8),
    Mug(u8),
    Dish(u8),
    Lantern(u8),
    Pennant(u8),
    Score(u8),
    Book(u8),
}

fn lift(tick: u64) -> u8 {
    match tick % 26 {
        3..=4 | 18..=20 => 1,
        5..=17 => 2,
        _ => 0,
    }
}

impl Street {
    /// Action follows the original actor's occupation and local starting
    /// offset. A duty officer can go on rounds while a neighbor eats.
    pub(in crate::bevy_shell::field_life) fn routine(
        self,
        source: &str,
        slot: usize,
        tick: u64,
        work: Gesture,
        coat: Outerwear,
    ) -> (Gesture, Prop) {
        let duty = source.starts_with("mn_duty_");
        let worker = source.starts_with("mn_local_");
        let regular = source.starts_with("mn_resident_");
        if !duty && !worker && !regular {
            return (work, Prop::None);
        }
        let on_water = matches!(
            source,
            "mn_local_angler"
                | "mn_local_lake_fisher"
                | "mn_local_fly_fisher"
                | "mn_resident_fisher"
                | "mn_resident_fishing_guru"
        );
        let vendor = matches!(
            source,
            "mn_local_baker"
                | "mn_local_cook"
                | "mn_local_snack_vendor"
                | "mn_local_innkeeper"
                | "mn_local_pharmacist"
                | "mn_local_ball_clerk"
                | "mn_local_tm_clerk"
                | "mn_resident_clerk"
        );
        let reader = matches!(
            source,
            "mn_local_school_kid"
                | "mn_local_reader"
                | "mn_local_archivist"
                | "mn_resident_teacher"
                | "mn_resident_scientist"
        );
        let crew = matches!(
            source,
            "mn_local_courier"
                | "mn_local_porter"
                | "mn_local_millwright"
                | "mn_local_deckhand"
                | "mn_local_artisan"
                | "mn_local_shipwright"
        );
        let musician =
            source.contains("music") || source.contains("dancer") || source.contains("juggler");
        let variant = slot + self.town;
        let t = tick % (66 + 3 * (variant as u64 % 6));
        let phase = lift(t);
        let pulse = ((tick / 3) % 4) as u8;
        let waiting = matches!(work, Gesture::Rest);
        let rest = if matches!(work, Gesture::Blink) {
            work
        } else {
            Gesture::Rest
        };
        let prop = match self.period {
            Period::Setup if worker || duty || vendor => {
                if t >= 26 {
                    return (work, Prop::None);
                }
                if crew {
                    Prop::Parcel(phase)
                } else if vendor || duty {
                    Prop::Checklist(phase)
                } else if !on_water && variant % 3 == 1 {
                    return (Gesture::Sweep([0, 1, 2, 1][pulse as usize]), Prop::None);
                } else {
                    Prop::Mug(phase)
                }
            }
            Period::Setup if !on_water && t < 26 => Prop::Mug(phase),
            Period::Work if waiting && t < 26 && reader => Prop::Book(phase),
            Period::Work if waiting && t < 26 && vendor => Prop::Checklist(phase),
            Period::Work if waiting && t < 26 && !worker && !on_water && !duty => {
                if variant % 3 == 0 {
                    Prop::Mug(phase)
                } else {
                    Prop::Book(phase)
                }
            }
            Period::Lunch if duty && t > 25 => return (work, Prop::None),
            Period::Lunch if t < 51 => {
                if variant % 3 == 0 || duty || coat == Outerwear::Snow {
                    Prop::Mug(phase)
                } else {
                    Prop::Dish(phase)
                }
            }
            Period::Lunch if !vendor => return (rest, Prop::None),
            Period::Trade if t < 26 && !duty && !on_water && (crew || vendor || regular) => {
                if reader {
                    Prop::Book(phase)
                } else {
                    Prop::Parcel(phase)
                }
            }
            Period::Show if t < 30 && (crew || vendor) => Prop::Checklist(phase),
            Period::Show if duty || (worker && coat != Outerwear::Fair) => Prop::Lantern(pulse),
            Period::Show if musician || t < 40 && variant % 4 == 0 => Prop::Score(pulse),
            Period::Show if t < 47 => Prop::Pennant(pulse),
            Period::Show if !worker => return (rest, Prop::None),
            Period::Late if duty || crew || on_water => Prop::Lantern(pulse),
            Period::Late if vendor && t < 26 => Prop::Parcel(phase),
            Period::Late if t < 46 && (reader || variant % 3 == 0) => Prop::Book(phase),
            Period::Late if t < 46 => Prop::Mug(phase),
            Period::Late => return (rest, Prop::None),
            _ => return (work, Prop::None),
        };
        (rest, prop)
    }
}

impl Prop {
    pub(in crate::bevy_shell::field_life) fn paint(
        self,
        pixels: &mut [[u8; 4]],
        facing: Facing,
        mirror: bool,
        skin: u32,
    ) {
        let x = if facing == Facing::Front { 11 } else { 0 };
        let mut draw = |top: usize, rows: &[&str]| {
            for (dy, row) in rows.iter().enumerate() {
                for (dx, c) in row.bytes().enumerate() {
                    let color = match c {
                        b'#' => 0x26203d,
                        b'+' => 0xffefc0,
                        b'w' => 0xfffcf2,
                        b'a' => 0xffb340,
                        b'p' => 0xe9506a,
                        b'e' => 0x915144,
                        b't' => 0x47dda9,
                        b'b' => 0x2d70ad,
                        b'o' => 0xee8246,
                        b's' => skin,
                        _ => continue,
                    };
                    let [_, r, g, b] = color.to_be_bytes();
                    let col = if mirror { 15 - x - dx } else { x + dx };
                    pixels[(top + dy) * 16 + col] = [r, g, b, 255];
                }
            }
        };
        let lift = match self {
            Self::Checklist(p) | Self::Parcel(p) | Self::Mug(p) | Self::Dish(p) | Self::Book(p) => {
                p as usize
            }
            Self::None => return,
            _ => 0,
        };
        let y = 12 - lift;
        draw(y, &[".#ss#", "..##."]);
        match self {
            Self::None => {}
            Self::Checklist(_) => {
                draw(
                    y - 5,
                    &[".###.", "#+e+#", "#wb+#", "#+bb#", "#+++#", ".###."],
                );
                if lift == 2 {
                    draw(y - 4, &["....a", "...a."]);
                }
            }
            Self::Parcel(_) => draw(y - 4, &[".###.", "#a+a#", "#+++#", "#e+e#", ".###."]),
            Self::Mug(_) => {
                let steam = if lift == 2 { "..w.." } else { ".+..." };
                draw(y - 6, &[steam, "..+..", "####.", "#aww#", "#pb##", ".##.."]);
            }
            Self::Dish(_) => draw(
                y - 5,
                &["..+..", ".+...", ".tat.", "#pop#", "#+w+#", ".###."],
            ),
            Self::Book(_) => draw(y - 4, &[".+.+.", "#+#+#", "#wbw#", "#bbb#", ".###."]),
            Self::Lantern(p) => {
                let glow = if p == 0 { "#+a+#" } else { "#awa#" };
                draw(
                    6,
                    &["..#..", ".#.#.", ".#e#.", "#a+a#", glow, "#oao#", ".###."],
                );
                if p == 1 {
                    draw(5, &["w...+"]);
                }
            }
            Self::Pennant(p) => {
                let flag = match p {
                    0 => ["....#", ".ppp#", "attt#", "...e#"],
                    1 => ["..pp#", "patp#", "..tt#", "...e#"],
                    2 => ["pppp#", ".att#", "...t#", "...e#"],
                    _ => [".ppp#", "aatt#", "..tt#", "...e#"],
                };
                draw(5, &flag);
                draw(9, &["...e#", "...e#", "...e#", "..#s#"]);
            }
            Self::Score(p) => {
                draw(9, &["..###", ".#aa#", "###s#", "aa#s#"]);
                draw(4 - usize::from(p), &[".ppt.", ".p...", "pp..."]);
            }
        }
    }
}
