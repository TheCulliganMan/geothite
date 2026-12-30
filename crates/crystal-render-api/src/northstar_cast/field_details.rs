//! Layers for the regional 16×16 cast. All poses keep the eyes, feet and
//! carried gear registered to the same anchors as the original walking art.

mod chores;
mod locals;

use super::{Canvas, Design, Facing, Hair, Hat, Mark, duty, walking};

/// Additional outerwear for the current outdoor conditions.
#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
pub enum Outerwear {
    #[default]
    Fair,
    Rain,
    Snow,
}

/// An idle drawing selected on the presentation clock.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum Gesture {
    Rest,
    Blink,
    Reach,
    Hold,
    /// Move a straw broom from the hip to the outside of the foot.
    Sweep(u8),
    /// Raise the can, tip the spout, and let the last drops fall.
    Water(u8),
    /// Lift, flex and lower the rod.
    Reel(u8),
    /// Raise, use or lower a piece of the uniformed worker's equipment.
    Duty(u8),
    /// Handle an object specific to a resident's occupation.
    Local(u8),
}

// One short action with a longer rest between repeats. The prop reaches
// the hands before the moving detail (steam, page turn, glint) appears.
fn work_phase(tick: u64) -> Option<u8> {
    match tick {
        0..=2 | 16..=18 => Some(0),
        3..=6 | 12..=15 => Some(1),
        7..=11 => Some(2),
        _ => None,
    }
}

impl Design {
    /// Select an idle drawing for this actor at a staggered tenth of a second.
    pub fn gesture(&self, facing: Facing, tick: u64) -> Gesture {
        if self.source.starts_with("mn_duty_") {
            let period = if self.semantic_source().ends_with("_b") { 91 } else { 79 };
            if let Some(phase) = work_phase(tick % period) {
                return Gesture::Duty(phase);
            }
        } else if locals::active(self)
            && let Some(phase) = work_phase(tick % 71)
        {
            return Gesture::Local(phase);
        }
        let period = match self.semantic_source() {
            "mn_resident_fisher" | "mn_portrait_fisher" | "mn_resident_fishing_guru"
            | "mn_local_angler" | "mn_local_fly_fisher" => {
                match tick % 51 {
                    0..=2 | 17..=19 => return Gesture::Reel(0),
                    3..=5 | 14..=16 => return Gesture::Reel(1),
                    6..=8 | 11..=13 => return Gesture::Reel(2),
                    9..=10 => return Gesture::Reel(3),
                    _ => None,
                }
            }
            "mn_resident_clerk" | "mn_resident_receptionist" | "mn_resident_nurse" => Some(43),
            "mn_portrait_scientist" | "mn_resident_scientist" => Some(62),
            "mn_rival_reed" | "mn_trail_photographer" => Some(59),
            "mn_resident_mom" | "mn_leader_sivren" if facing != Facing::Back => Some(74),
            "mn_timekeeper" | "mn_resident_pokefan_m" if facing != Facing::Back => Some(58),
            _ => None,
        };
        if let Some(period) = period {
            match tick % period {
                0..=2 | 9..=11 => return Gesture::Reach,
                3..=8 => return Gesture::Hold,
                _ => {}
            }
        }
        if matches!(tick % 133, 31 | 74 | 77 | 117)
            && facing != Facing::Back
            && !matches!(self.semantic_source(), "mn_resident_nurse" | "mn_resident_twin")
        {
            Gesture::Blink
        } else {
            Gesture::Rest
        }
    }

    /// Paint a transparent detail layer for a field drawing, in row-major
    /// RGBA8. Mirror it with the source when displaying a right profile.
    pub fn field_details(
        &self,
        facing: Facing,
        outerwear: Outerwear,
        gesture: Gesture,
        skin: Option<[u32; 3]>,
    ) -> [u8; 1024] {
        let mut art = Canvas([[b'.'; 16]; 16]);
        clothing(&mut art, self, facing, outerwear);
        match gesture {
            Gesture::Blink => {
                let eyes = 6 + usize::from(self.small_frame());
                let beard = matches!(self.mark, Mark::Beard | Mark::Mustache | Mark::Case);
                if self.source == super::bug_catcher::ID {
                    // Keep the brow clear of the survey net's upright.
                    if facing == Facing::Front {
                        art.layer(5, eyes, &["lssssS", "##ss##"]);
                    } else if facing == Facing::Profile {
                        art.layer(5, eyes, &["ls", "##"]);
                    }
                } else if self.mark == Mark::Spectacles {
                    if facing == Facing::Front {
                        art.layer(5, eyes, &["wm..mw", "nn..nn"]);
                    } else if facing == Facing::Profile {
                        art.layer(5, eyes, &["wm", "nn"]);
                    }
                } else if facing == Facing::Front {
                    let cheeks = if beard { ".ss..ss." } else { "sss..sss" };
                    art.layer(4, eyes, &["lssssssS", "s##ss##s", cheeks]);
                } else if facing == Facing::Profile {
                    // The operative's profile sits a row higher, right above the mask.
                    if self.source == "mn_portrait_ice_operative" {
                        art.layer(5, eyes, &["ls", "##"]);
                    } else {
                        art.layer(4, eyes, &["lsss", "s##s", ".ss"]);
                    }
                }
            }
            Gesture::Reach | Gesture::Hold => {
                activity(&mut art, self, facing, gesture == Gesture::Hold);
            }
            Gesture::Sweep(stroke) => chores::sweep(&mut art, facing, stroke),
            Gesture::Water(tilt) => chores::water(&mut art, facing, tilt),
            Gesture::Reel(lift) => chores::fish(&mut art, facing, lift),
            Gesture::Duty(phase) => duty::gesture(&mut art, self, facing, phase),
            Gesture::Local(phase) => locals::gesture(&mut art, self, facing, phase),
            Gesture::Rest => {}
        }
        let inks = walking::palette(self, skin);
        let mut rgba = [0; 1024];
        for (pixel, &ink) in rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(art.0.as_flattened())
        {
            *pixel = inks[usize::from(ink)];
        }
        rgba
    }
}

fn clothing(art: &mut Canvas, d: &Design, facing: Facing, outerwear: Outerwear) {
    // A hood can go over short hair. Keep helmets, caps, braids and tall
    // hair visible and give those actors a shoulder cape instead.
    let hood = d.hat == Hat::None
        && matches!(d.hair, Hair::Crop | Hair::Fringe | Hair::Bob | Hair::Shag);
    let y = usize::from(d.small_frame());
    let side = facing == Facing::Profile;
    let back = facing == Facing::Back;
    match outerwear {
        Outerwear::Fair => {}
        Outerwear::Rain => {
            if hood {
                let rows = if side {
                    [
                        ".....######",
                        "...##ttaaaa##",
                        "..#wtaaaaaaaA#",
                        ".#taAA##aaaaAA#",
                        ".#a#....#aaaAA#",
                        "........#aaAaA#",
                        ".........#aaAA#",
                        ".........#aaAA#",
                        ".........#aAAA#",
                        "..........#AA#",
                    ]
                } else if back {
                    [
                        ".....######",
                        "...##ttaaaa##",
                        "..#wtaaaaaaaA#",
                        ".#taaaaAaaaaAA#",
                        ".#taaaaAaaaaAA#",
                        ".#aaaaaAaaaAAA#",
                        ".#aaaaaAaaaAAA#",
                        ".#aaaaaAaaAAAA#",
                        "..#AaaaaaAAAA#",
                        "...#AAAAAAAA#",
                    ]
                } else {
                    [
                        ".....######",
                        "...##ttaaaa##",
                        "..#wtaaaaaaaA#",
                        ".#taaAA##AAaAA#",
                        ".#ta#......#aA#",
                        ".#a#........#A#",
                        ".#a#........#A#",
                        ".#A#........#A#",
                        ".#AA........AA#",
                        "..#A........A#",
                    ]
                };
                art.layer(0, y, &rows);
            }
            if side {
                art.layer(5, 10 + y, &["ttaaaA#", "..#aaaA#", "....#zZ#"]);
            } else {
                let middle = if back { "#ttaaaaaaAA#" } else { "#ttaa##aaAA#" };
                art.layer(2, 10 + y, &[middle, "Zza......azZ"]);
            }
        }
        Outerwear::Snow => {
            // Quilted shoulder seams, a shearling collar and insulated
            // cuffs. Leave the centre of the back free for carried gear.
            if side {
                art.layer(4, 10, &["#wvvcC", "#vcCc#", "#CCvC#", ".#aA#"]);
            } else {
                art.layer(1, 10, &[".#wv......vq#.", "#vvc......ccC#", "#cCC......CcC#", ".#aA......aA#"]);
                if !back {
                    art.layer(6, 11, &["vggC", "cCCc", "CggC"]);
                }
            }
            if hood {
                if side {
                    art.layer(7, 3 + y, &["..a", "..a", ".##", "#ta#", "#aA#", ".##"]);
                } else {
                    art.layer(
                        0,
                        5 + y,
                        &[
                            ".##..........##",
                            "#ta#........#ta#",
                            "#aA#........#aA#",
                            ".##..........##",
                        ],
                    );
                }
            }
            if side {
                art.layer(5, 9 + y, &[".ttaaaA", "aazaaAA#", ".....#aZ#", "......##"]);
            } else {
                art.layer(4, 9 + y, &[".ttaaaA", "aazzaaAA"]);
                art.layer(if back { 9 } else { 4 }, 11 + y, &["zaA", "aaA", "z.z"]);
            }
        }
    }
}

fn activity(art: &mut Canvas, d: &Design, facing: Facing, high: bool) {
    let side = facing == Facing::Profile;
    let back = facing == Facing::Back;
    // Replace the lowered hands with folded sleeves before placing the
    // hand at the reel, around the flask, or beneath the parcel.
    if side {
        art.layer(5, 11, &["#vcC", "vcC#"]);
    } else {
        let two_hands = matches!(
            d.semantic_source(),
            "mn_resident_clerk" | "mn_resident_receptionist" | "mn_rival_reed"
                | "mn_trail_photographer"
        );
        let inset = if d.width >= 1.075 { 1 } else { 2 };
        if back || two_hands {
            art.layer(inset, 11, &["#vcc", "#ccC", ".##"]);
        }
        if !back || two_hands {
            art.layer(12 - inset, 11, &["vcc#", "ccC#", ".##"]);
        }
    }
    match d.semantic_source() {
        "mn_resident_mom" | "mn_leader_sivren" => {
            // Palm turns outward as it rises. The shoulders and chin stay put.
            let x = if side { 0 } else { 12 };
            if high {
                art.layer(x, 7, &[".##", "#ll#", "#ss#", "#sS#", "#zc#", ".#C#"]);
                if !side {
                    art.layer(4, 6, &[".##..##.", "#ssllss#", "bsswwssb"]);
                }
            } else {
                art.layer(x, 9, &[".##", "#ls#", "#sS#", "#zc#", ".##"]);
            }
        }
        "mn_timekeeper" | "mn_resident_pokefan_m" => {
            let x = if side { 2 } else { 4 };
            let y = if high { 10 } else { 11 };
            art.layer(x, y, &[".##a#", "#cswgls#", ".#CaCs#", "..###"]);
            if high {
                art.layer(x + 3, y, &["t", "m"]);
            }
        }
        "mn_resident_clerk" | "mn_resident_receptionist" => {
            let x = match facing {
                Facing::Profile => 1,
                Facing::Back => 10,
                Facing::Front => 5,
            };
            let y = if high { 9 } else { 10 };
            art.layer(x, y, &[".####", "#tgzt#", "#aaza#", "ls##sS"]);
        }
        "mn_resident_nurse" => {
            let x = if side || back { 0 } else { 12 };
            let y = if high { 7 } else { 9 };
            art.layer(x, y, &[".##", "#ls#", "#ss#", "#zZ#", ".cc"]);
        }
        "mn_resident_scientist" if matches!(
            d.source,
            "mn_resident_scientist_wardrobe_scrubs" | "mn_resident_scientist_wardrobe_young"
        ) => {
            // Clinical staff handle their patient chart, not a lab flask.
            let x = if back { 10 } else if side { 1 } else { 4 };
            let y = if high { 8 } else { 10 };
            art.layer(x, y, &[".####", "#qwqw#", "#wwqw#", "s####s"]);
        }
        "mn_resident_scientist" | "mn_portrait_scientist" => {
            let x = match facing {
                Facing::Profile => 0,
                Facing::Back => 1,
                Facing::Front => 11,
            };
            if high {
                art.layer(x, 6, &[".ww", ".qm", ".wm", "#wmq#", "#mmq#", "s##s"]);
            } else {
                art.layer(x, 8, &[".ww", ".qw", "#wmq#", "#mmq#", "s##s"]);
            }
        }
        "mn_trail_photographer" => {
            if back {
                art.layer(2, if high { 8 } else { 9 }, &["#cc#....#cc#", "cC#......#Cc"]);
            } else {
                let x = if side { 0 } else { 4 };
                art.layer(x, if high { 7 } else { 9 }, &["#nqmmnn#", "lsnwmnsS", ".#nmmn#"]);
                art.layer(if side { 4 } else { 5 }, 11, &["#vzzcC", ".zwwz"]);
            }
        }
        "mn_rival_reed" => {
            if back {
                art.layer(1, if high { 9 } else { 10 }, &["#wz#", "#sm#"]);
            } else {
                let x = if side { 0 } else { 3 };
                art.layer(
                    x,
                    if high { 9 } else { 10 },
                    &["#ww#zzw#", "#mwpzww#", "lsmmzmss", ".######"],
                );
            }
        }
        _ => {}
    }
}
