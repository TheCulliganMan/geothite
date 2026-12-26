//! Short pauses in a resident's work. The profile faces left and mirrors
//! with the character. All of the props use that character's own palette.

use super::{Canvas, Design, Facing};

enum Activity {
    Paint,
    Measure,
    SortMail,
    PickFlower,
    InspectQuartz,
    PolishBall,
    TurnDisc,
    CheckBottle,
    Carry(Load),
}

enum Load {
    Pot,
    Book,
    Parcel,
    Bun,
    Soup,
}

fn activity(d: &Design) -> Option<Activity> {
    Some(match d.semantic_source() {
        "mn_local_painter" => Activity::Paint,
        "mn_local_artisan" | "mn_local_shipwright" => Activity::Measure,
        "mn_local_potter" => Activity::Carry(Load::Pot),
        "mn_local_reader" | "mn_local_archivist" | "mn_local_school_kid" => Activity::Carry(Load::Book),
        "mn_local_courier" => Activity::SortMail,
        "mn_local_porter" | "mn_local_outfitter" => Activity::Carry(Load::Parcel),
        "mn_local_ball_clerk" => Activity::PolishBall,
        "mn_local_tm_clerk" => Activity::TurnDisc,
        "mn_local_pharmacist" => Activity::CheckBottle,
        "mn_local_botanist" => Activity::PickFlower,
        "mn_local_geologist" => Activity::InspectQuartz,
        "mn_local_baker" | "mn_local_snack_vendor" => Activity::Carry(Load::Bun),
        "mn_local_cook" => Activity::Carry(Load::Soup),
        _ => return None,
    })
}

pub(super) fn active(d: &Design) -> bool {
    activity(d).is_some()
}

pub(super) fn gesture(art: &mut Canvas, d: &Design, facing: Facing, phase: u8) {
    let Some(action) = activity(d) else { return };
    let lift = usize::from(phase.min(2));
    let front = facing == Facing::Front;
    let high = lift == 2;

    // Fold the sleeve over the resting hand. Carry a bag on the opposite
    // hip throughout the lift, including in the rear view.
    match facing {
        Facing::Front => art.layer(10, 10, &["vc#..", "ccv#.", "#Ccc#", ".###"]),
        Facing::Back => art.layer(1, 10, &["..#vc", ".#vcc", "#ccC#", ".###"]),
        Facing::Profile => art.layer(3, 10, &["..#vvcC", "#avccC#", "#ccCCC#"]),
    }
    let x = if front { 11 } else { 0 };
    let y = 11 - lift;
    match action {
        Activity::Paint => {
            // The handle pivots at the wrist as the bristles load with red.
            let brush = match lift {
                0 => [".....", ".....", "...p#", ".egq#"],
                1 => [".....", "...p#", "..qg#", ".e#.."],
                _ => [".p#..", ".pq#.", "..g#.", "..e#."],
            };
            art.layer(x, y - 4, &brush);
            if high {
                art.layer(x + 4, y - 3, &["p"]);
            }
        }
        Activity::Measure => {
            // The brass hinge stays at the hand as the second rule unfolds.
            let ruler = match lift {
                0 => [".....", ".....", "#ege#", "#gwg#"],
                1 => [".....", "...g#", "..e#.", "#gwg#"],
                _ => ["..g#.", "..e#.", "..g#.", "#gwge"],
            };
            art.layer(x, y - 4, &ruler);
        }
        Activity::SortMail => {
            let flap = if high { "#wpw#" } else { "#wqw#" };
            art.layer(x, y - 3, &["#www#", flap, "#qqq#"]);
            if high {
                art.layer(x + 1, y - 4, &[".q.", "qnq"]);
            }
        }
        Activity::PickFlower => {
            let blossom = if high { [".pwp", ".wgw", ".pwp"] } else { ["", "..p", ".pgp"] };
            art.layer(x, y - 5, &blossom);
            art.layer(x, y - 2, &["ZzT.Z", ".zTzT"]);
        }
        Activity::InspectQuartz => {
            let facet = if high { "#qwm#" } else { "#wmq#" };
            art.layer(x, y - 4, &["..#.", ".#wm#", facet, ".#mn#"]);
            if high {
                art.layer(x, y - 5, &[".m", "wmw", ".m"]);
            }
        }
        Activity::PolishBall => {
            let dome = if high { "#ppw#" } else { "#wpp#" };
            art.layer(x, y - 5, &[".###", dome, "##w##", "#wwq#", ".###"]);
            if high {
                art.layer(x, y - 6, &["...w", "..www", "...w"]);
            }
        }
        Activity::TurnDisc => {
            let disc = match lift {
                0 => ["..#", "..m#", "..q#", "..m#", "..#"],
                1 => [".##", ".wm#", ".qm#", ".mg#", ".##"],
                _ => [".###", "#wmm#", "#m#q#", "#ggm#", ".###"],
            };
            art.layer(x, y - 5, &disc);
        }
        Activity::CheckBottle => {
            let label = if high { "#wpw#" } else { "#mwq#" };
            art.layer(x, y - 5, &[".ppp", ".#w#", "#wmq#", label, ".###"]);
        }
        Activity::Carry(load) => {
            both_hands(art, d, facing, load, lift);
            return;
        }
    }
    let hand = if front { ["#ls#.", "#sSc#"] } else { [".#sl#", "#cSs#"] };
    art.layer(x, y, &hand);
}

fn both_hands(art: &mut Canvas, d: &Design, facing: Facing, load: Load, lift: usize) {
    let high = lift == 2;
    let x = match facing {
        Facing::Front => {
            art.layer(1, 10, &["..#vc", ".#vcc", "#ccC#", ".###"]);
            4
        }
        Facing::Profile => 0,
        Facing::Back => {
            // From behind only the elbows and cuffs clear the pack.
            let y = 11 - lift;
            art.layer(0, y, &[".##", "#avc#", ".#ccC"]);
            art.layer(11, y, &["..##", "#cca#", "Ccc#"]);
            art.layer(10, 12, &["#CcC#"]);
            return;
        }
    };
    let y = if lift == 0 || d.small_frame() { 10 } else { 9 };
    match load {
        Load::Book => {
            art.layer(x, y, &[".ww..ww.", "#wmnwwp#", "lsqnqwsS", ".######"]);
            if high {
                // A page rolls through the gutter between the reader's eyes.
                art.layer(x + 3, y - 1, &[".q", "qw", "ww", "nq"]);
            }
        }
        Load::Pot => {
            let glaze = if high { "#egwgge#" } else { "#ewggge#" };
            art.layer(x, y, &["..eeee", ".#egge#", glaze, "ls#ee#sS"]);
        }
        Load::Parcel => {
            art.layer(x, y, &[".##gg##", "#kkaake#", "#ggaagg#", "ls#ee#sS"]);
            if high {
                art.layer(x + 2, y, &["wp", "qw"]);
            }
        }
        Load::Bun | Load::Soup => {
            let food = if matches!(load, Load::Bun) {
                [".#gggg#", "#geggeg#", ".#eeee#"]
            } else {
                [".#pgpg#", "#wwwwww#", ".#qmmq#"]
            };
            art.layer(x, y, &food);
            art.layer(x, y + 3, &["ls#qq#sS"]);
            let steam = match lift {
                0 => ["", "", "w"],
                1 => ["", "w", ".q"],
                _ => [".q", "w", ".w"],
            };
            art.layer(if x == 0 { 1 } else { 3 }, y - 3, &steam);
        }
    }
}
