//! Five rows for a collar, two swinging arms, a hem and a planted heel.
//! The sixth is the sole. Profiles stride forward with the far shoe raised.
use super::{Canvas, Cut, Design, Facing, Hat, Mark};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stride {
    Idle,
    First,
    Second,
}

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing, stride: Stride) {
    if design.hat == Hat::Cycle {
        rider(canvas, facing, stride);
        return;
    }
    let step = stride != Stride::Idle;
    let raise_right = (facing == Facing::Back) != (stride == Stride::Second);
    if design.mark == Mark::Juggle {
        juggler(canvas, facing, step, raise_right);
        return;
    }
    legs(canvas, design, facing, step, raise_right);
    garment(canvas, design.cut, facing);
    arms(canvas, design, facing, step, raise_right);
    gear(canvas, design, facing, step, raise_right);
    signature(canvas, design, facing, step);
}

fn legs(canvas: &mut Canvas, design: &Design, facing: Facing, step: bool, raise_right: bool) {
    // Round the toe in front and leave the heel flat in back. Only the
    // planted boot reaches the baseline on a contact frame.
    let rows = match (facing, step) {
        (Facing::Profile, true) if design.small_frame() => {
            ["....#udD#ro#", "...#kr#..##", "....##"]
        }
        (Facing::Profile, false) if design.small_frame() => {
            [".....#udD#", ".....#or#", "......##"]
        }
        (_, true) if design.small_frame() => [".....#r#ud#", "......##kr#", "........##"],
        (_, false) if design.small_frame() => [".....#uddD#", "....#or##or#", ".....##..##"],
        (Facing::Profile, true) => ["...#udD##DroR#", "..#koR#...###", "...###"],
        (Facing::Profile, false) => ["....#uddDD#", "....#orR##", ".....###"],
        (Facing::Front, true) => ["....#rR#udD#", ".....###koR#", "........###"],
        (Facing::Back, true) => ["....#oR#ddD#", ".....###roR#", "........###"],
        (Facing::Front, false) => ["....#udDDdd#", "...#orR##orR#", "....###..###"],
        (Facing::Back, false) => ["....#ddDDdd#", "...#rrR##rrR#", "....###..###"],
    };
    canvas.layer(0, 13, &rows);
    let profile = facing == Facing::Profile;
    if !profile && step && raise_right {
        for row in &mut canvas.0[13..] {
            row.reverse();
        }
    }
    if matches!(design.cut, Cut::Shorts | Cut::Race) {
        for ink in &mut canvas.0[13] {
            *ink = match *ink {
                b'D' => b'S',
                b'd' | b'u' => b's',
                _ => *ink,
            };
        }
    }
    if matches!(design.cut, Cut::Dress | Cut::Skirt | Cut::Robe) {
        let hem = match (profile, step, raise_right) {
            (true, true, _) => "#duuddDuD#",
            (true, false, _) => "#uddudD#",
            (false, true, true) => ".#uudduDD#",
            (false, true, false) => "#DuudduD#",
            (false, false, _) if design.small_frame() => ".#ududD#",
            (false, false, _) => "#ududuDdD#",
        };
        canvas.layer(3, 13, &[hem]);
    }
    if matches!(design.cut, Cut::Coat | Cut::Peacoat) {
        let tails = match (profile, step, raise_right) {
            (true, true, _) => ".C...vcCC#",
            (true, false, _) => ".C..ccC#",
            (false, true, true) => ".#vC...ccC#",
            (false, true, false) => "#vcC....C#",
            (false, false, _) => "#vC....cC#",
        };
        canvas.layer(3, 13, &[tails]);
    }
}

fn garment(canvas: &mut Canvas, cut: Cut, facing: Facing) {
    // Keep each uniform's neckline and fastening distinct, even when the
    // rest of the costume is hidden behind a bag or a swinging arm.
    let front = match cut {
        Cut::Vest => ["vzwwzc", "czwwzC", "CzwwzC"],
        Cut::Work => ["vzcczc", "zgccgz", "CccccC"],
        Cut::Track => ["vtzacC", "vcaacC", "zzzzzz"],
        Cut::Formal => ["CzwwzC", "cCaaCc", "cCzaCc"],
        Cut::Jacket => ["vtaaaC", "vczCcC", "CczCcC"],
        Cut::Tunic => ["vvzzcc", "ccgzcc", "aaAAaa"],
        Cut::Peacoat => ["zzcczz", "vcgcgc", "ccgcgC"],
        Cut::Skirt => ["vzaazc", "ccAccC", "Dddddd"],
        Cut::Robe => ["zvczCc", "cvzCcC", "aaaaAa"],
        Cut::Coat => ["vzddzc", "vczzcC", "ccddcC"],
        Cut::Shirt => ["vzsszc", "cczzcC", "cccccC"],
        Cut::Jersey => ["czzzzc", "aaaaaa", "ccccCC"],
        Cut::Shorts => ["vtaacc", "vccacC", "dDdDdD"],
        Cut::Race => ["csllsc", "sczzcs", "accccA"],
        Cut::Dress => ["zzsszz", "vczzcC", "zaaaaz"],
        Cut::Blazer => ["CzwwzC", "ccaaCc", "vccgCC"],
        Cut::Gi => ["zcwczC", "ccwzCc", "nnnann"],
        Cut::Police => ["czwwzc", "vgnncC", "nnngnn"],
    };
    match facing {
        Facing::Front => canvas.layer(5, 10, &front),
        Facing::Back => {
            let back = match cut {
                Cut::Vest | Cut::Work => ["vzcczc", "czcczC", "cccccC"],
                Cut::Jersey | Cut::Track => ["vzZZzc", "aaaaaa", "cccccC"],
                Cut::Gi | Cut::Police => ["vzzzzc", "cccccC", "nnnnnn"],
                Cut::Robe | Cut::Dress | Cut::Skirt => ["vzZZzc", "vaAAac", "aaaaaa"],
                Cut::Race => ["sccccs", "sscCss", "cccccC"],
                Cut::Jacket | Cut::Peacoat => ["taaaaA", "CvvvvC", "ccccCC"],
                _ => ["vzzzzc", "vccccC", "cccccC"],
            };
            canvas.layer(5, 10, &back);
        }
        Facing::Profile => {
            canvas.layer(4, 10, &["#vcccC#", "#cccCC#", "#CddDC#"]);
            canvas.layer(5, 10, &[&front[0][1..5], &front[1][1..5], &front[2][1..5]]);
        }
    }
}

fn arms(canvas: &mut Canvas, d: &Design, facing: Facing, step: bool, raise_right: bool) {
    let bare = matches!(d.cut, Cut::Race | Cut::Vest | Cut::Shorts);
    let glove = matches!(
        d.mark,
        Mark::Mittens | Mark::Armor | Mark::Cuffs | Mark::Wrap
    );
    let (sleeve, cuff, hand) = if glove {
        ("cc", "ta", "aA")
    } else if bare {
        ("zs", "ls", "sS")
    } else {
        ("vc", "cC", "ls")
    };
    if facing == Facing::Profile {
        if step {
            // The far fist reaches over the leading knee. The near arm
            // swings back to reveal the fastening on the jacket.
            canvas.layer(2, 11, &[".#cc..#ccC#", "#ss#...#ss#", ".##"]);
            canvas.layer(7, 10, &[sleeve]);
            canvas.layer(9, 11, &[cuff]);
            canvas.layer(10, 12, &[hand]);
            canvas.layer(3, 12, &[hand]);
        } else {
            canvas.layer(6, 10, &["#vcC", "#ccC", "#ss#", ".##"]);
            canvas.layer(7, 10, &[sleeve, cuff, hand]);
        }
        return;
    }
    let left = if d.small_frame() {
        3
    } else if d.width >= 1.075 {
        1
    } else {
        2
    };
    for right in [false, true] {
        let x = if right { 12 - left } else { left };
        let raised = step && right == raise_right;
        let y = if raised { 11 } else { 12 };
        canvas.layer(x, 10, &[if right { "cc#" } else { ".#vc" }]);
        canvas.layer(x, y - 1, &["#cc#", "#ss#", ".##"]);
        let fist = if !raised || glove { hand } else if right { "sl" } else { "ls" };
        canvas.layer(x + 1, y - 1, &[if raised { sleeve } else { cuff }, fist]);
        if raised && !bare && !glove {
            canvas.0[y - 1][x + if right { 2 } else { 1 }] = b'v';
        }
    }
}

fn gear(canvas: &mut Canvas, d: &Design, facing: Facing, step: bool, raise_right: bool) {
    // These bags and packs reach above the collar. Draw them with the
    // matching hands and straps in route_looks after the head is in place.
    if matches!(
        d.source,
        "mn_portrait_camper" | "mn_portrait_fisher" | "mn_portrait_schoolboy"
    ) {
        return;
    }
    let side = facing == Facing::Profile;
    let back = facing == Facing::Back;
    if d.source == "mn_trail_photographer" && facing == Facing::Front {
        canvas.layer(4, 10, &[".z....z", "#nqmmmnn#", "snnmqnns", ".######"]);
        return;
    }
    if d.source == "mn_prof_tamarack" {
        // Field notes against the coat, shoulder strap crossing to the satchel.
        match facing {
            Facing::Front => canvas.layer(
                3,
                10,
                &[".a....#zz#", "..a...#ww#", "...a..#ww#", "....a.#ss#"],
            ),
            Facing::Back => canvas.layer(3, 10, &["......a", "....aa", "##aa", "#taA#", "#AAA#"]),
            Facing::Profile => canvas.layer(
                2,
                10,
                &["#ww#....a", "#ww#....#ta#", "#ls#....#aA#", ".##......##"],
            ),
        }
        return;
    }
    match d.mark {
        Mark::Monarch => {
            canvas.layer(
                0,
                9,
                &[
                    "#a#..........#a#",
                    "#gt#........#tg#",
                    ".#ag#......#ga#",
                    "#ga#........#ag#",
                    ".##.........###",
                ],
            );
        }
        Mark::Scarf => {
            if back || side {
                let tails = if step {
                    [".##", ".ta###", "..aat#", "...#A#", "....#"]
                } else {
                    [".##", ".ta##", "..aat#", "..#aA#", "..###"]
                };
                canvas.layer(10, 9, &tails);
            }
            canvas.layer(if side { 4 } else { 5 }, 10, &["#ttaaA#"]);
        }
        Mark::Cape => {
            let train: &[&str] = if step {
                &["#Zz#", ".#zT##", "..#zZ#", "...#z#", "....#"]
            } else {
                &["#Zz#", ".#zT#", "..#zT#", "..#zT#", "..#T#", "..##"]
            };
            canvas.layer(10, 9, train);
            if back {
                canvas.layer(
                    2,
                    10,
                    &["#ZZzzzzzzTT#", "#zzZzzTzzTT#", "#zZzzzzTzTT#", ".##########"],
                );
            } else if !side {
                canvas.layer(
                    1,
                    10,
                    &[".##ZzzggzzT#", "#zT#......#z#", "#z#........#T#", ".#..........#"],
                );
            }
            canvas.layer(if side { 4 } else { 6 }, 10, &["zgaz"]);
        }
        Mark::Pack => match facing {
            Facing::Profile => canvas.layer(8, 10, &["z.#yZz#", ".T#taA#", "..#agAn#", "..#AAT#"]),
            Facing::Back => {
                let flap = if d.small_frame() { "#taagaaA#" } else { "#tAataAa#" };
                canvas.layer(3, 10, &[".#yZzZzT#", flap, "n#ggAgg#n", ".#AAAAA#"]);
            }
            Facing::Front => canvas.layer(4, 10, &[".Z....z", ".a....A", ".g....g", "A......A"]),
        },
        Mark::Satchel | Mark::Bag | Mark::Tackle | Mark::Basket | Mark::Case => {
            carry(canvas, d.mark, facing, step && (side || raise_right == back));
        }
        Mark::Guitar => {
            canvas.layer(
                8,
                8,
                &[
                    ".....#g#", ".....#a#", "...##a#", "...#a#", ".##a#", "#acA#", "#aaA#", ".###",
                ],
            );
        }
        Mark::Ski => canvas.layer(
            11,
            7,
            &["..##", "..#z#", "..#a#", ".#az#", ".#za#", ".#az#", ".#za#", ".##"],
        ),
        Mark::Rescue | Mark::Sash => canvas.layer(5, 10, &["....ta", "..ta", "ta"]),
        Mark::Armor => canvas.layer(2, 10, &["#zz#....#zz#", "zzT......Tzz"]),
        Mark::Game if !back => canvas.layer(
            if side { 2 } else { 5 },
            11,
            &["#qmmq#", "sqnpps", ".####"],
        ),
        Mark::Map if side => canvas.layer(1, 10, &["#wz#", "#mmw#", "#szls#", ".###"]),
        Mark::Map if !back => {
            // Reed's two paper folds meet along the river, below a red pin.
            canvas.layer(3, 10, &[".##..##", "#wZzmwpw#", "lsmmzZmsS", ".#######"]);
        }
        Mark::Medic | Mark::Pin | Mark::Badge | Mark::Lamp | Mark::Spark | Mark::Star if !back => {
            canvas.layer(if side { 5 } else { 9 }, 11, &["g"])
        }
        Mark::Amulet | Mark::Whistle if !back => {
            canvas.layer(if side { 5 } else { 7 }, 11, &["gZ"])
        }
        Mark::Bow if !side => {
            canvas.layer(6, if d.small_frame() { 11 } else { 10 }, &["atta", "a..a"])
        }
        Mark::Radio => {
            canvas.layer(if side { 9 } else { 10 }, 10, &["..n", "#nm#", "#nn#", ".##"])
        }
        Mark::Watch if !side => canvas.layer(3, 11, &[".A", "awa", ".A"]),
        Mark::Ball if !back => {
            canvas.layer(2, 11, &[".pp", "#wn#", ".qq", ".##"]);
        }
        _ => (),
    }
}

// Keep the identifying shapes from the trainer portraits at field scale.
// The captain and Flint unfold their arms as soon as they take a step.
fn signature(canvas: &mut Canvas, design: &Design, facing: Facing, step: bool) {
    use Facing::{Back, Front, Profile};

    match (design.source, facing) {
        ("mn_leader_varel", Front) => {
            canvas.layer(5, 10, &["zwccwz", "cZggZC", "Ccaacc", "udduDD"]);
            if !step {
                canvas.layer(4, 13, &[".z....z"]);
            }
        }
        ("mn_leader_torven", Front) => {
            canvas.layer(3, 10, &[".zy", ".CwZ..zz", ".CcyZ.zz", "....TT"]);
            canvas.layer(10, 12, &[".s#zz#", "..#T#"]);
        }
        ("mn_leader_torven", Back) => canvas.layer(5, 10, &["...yZ", "..yZ", ".yZ"]),
        ("mn_leader_avrin", Front) => {
            canvas.layer(5, 10, &["vwzzwc", "vCwzCc", "zzzTzz"]);
            if !step {
                canvas.layer(2, 11, &["#nq#", "#nn#", ".##"]);
            }
        }
        ("mn_leader_brannic", Profile) => {
            // Plant the cane ahead of the toe. The far sleeve connects the
            // grip to the jacket while the near hand swings past it.
            canvas.layer(0, 10, &["..###", "#tgzvc", "#sScC#", ".e###", ".q#"]);
        }
        ("mn_leader_brannic", Front | Back) => {
            // A broad knob and a narrow, silver-tipped cane.
            let x = if facing == Back { 0 } else { 12 };
            canvas.layer(x, 11, &["#tg#", "#sS#", ".e#", ".q#"]);
            if facing == Front {
                canvas.layer(4, 11, &["vZzw#zZC", "Cczw#zcC", "#C....C#"]);
            }
        }
        ("mn_leader_sivren", Back) => {
            canvas.layer(5, 10, &["#zppz#", "#zwwz#", "#pppp#", ".####"]);
        }
        ("mn_leader_sivren", Front) => {
            canvas.layer(4, 10, &[".z.c.cz", ".vcacC", ".cTggC"]);
            canvas.layer(1, 11, &[".#w#", "#wpw#", "#zpp#", ".###"]);
        }
        ("mn_leader_orlis", Front | Profile) => {
            canvas.layer(5, 11, &["zggggz", "cCzzCc"]);
            canvas.layer(11, 11, &["..g", ".sT#", "#vcc#", "#c#C#"]);
        }
        ("mn_leader_orlis", Back) => {
            // Shearling cape: irregular hem and central clasp seam, not a bare tunic.
            canvas.layer(3, 10, &["vvwwwwvwwv", "cvwvwvwvvc", "CvvcvcvvCC"]);
        }
        ("mn_leader_norek", Back) => {
            // Blue wool coat and the white storm collar around the neck.
            canvas.layer(3, 10, &["qwwwwwwwwq", "vvccccccvv", ".CccccccC."]);
        }
        ("mn_leader_norek", Front) if !step => {
            canvas.layer(2, 11, &["#vccssccvvC#", ".#vccCCccC#", "...g....g"]);
        }
        ("mn_elite_flint", Back | Profile) => {
            // The actual armor has independent pauldrons with lower dark edges.
            canvas.layer(3, 10, &["vwq....qwv", "zq......qz"]);
        }
        ("mn_elite_flint", Front) if !step => {
            canvas.layer(2, 11, &["#llss#ssssl#", ".#qzsslzq#", "..##DD##"]);
        }
        ("mn_elite_veil", Front) => canvas.layer(5, 10, &["Zz..zZ", "cztgcC", ".CaaC"]),
        ("mn_elite_halden", Front) => {
            canvas.layer(4, 10, &["ZzZzzzTT", "vcztgzcC", "ccCzzCcC", "CC....CC"]);
        }
        ("mn_elite_halden", Back) => {
            canvas.layer(4, 10, &["ZzzzzzzT", "cczzzzcC", "ccC..CcC", "CC....CC"]);
        }
        ("mn_rival_reed", Back) => canvas.layer(4, 10, &["#vccccC#", "Cvvccccc", "CccCCCcC"]),
        ("mn_rival_reed", Profile) => canvas.layer(5, 10, &["zwv", "wwC", "zC"]),
        ("mn_timekeeper", Front) => canvas.layer(6, 11, &["zwcz", "czzC", "d..d"]),
        ("mn_resident_mom", Front) => canvas.layer(5, 10, &["tzssza", "ctgzac", "CaAAaC"]),
        ("mn_resident_mom", Back) => canvas.layer(5, 11, &[".aTTa", "aattaa", ".a..A"]),
        ("mn_resident_clerk" | "mn_resident_receptionist", Front) => {
            canvas.layer(5, 10, &["czwwzc", "vcaCyy", "CcACcC"]);
        }
        ("mn_resident_nurse", Front) => canvas.layer(5, 10, &["zwwwwz", "cwggwC", "zwwwwz"]),
        ("mn_portrait_ice_agent" | "mn_portrait_ice_operative", Back) => {
            canvas.layer(6, 10, &[".mq", "mwwm", ".qm"]);
        }
        _ => {}
    }
}

fn carry(canvas: &mut Canvas, mark: Mark, facing: Facing, lifted: bool) {
    // Sling bags sit high against the back hip. The basket, briefcase
    // and tackle box hang from one hand, ahead of the profile.
    let sling = matches!(mark, Mark::Satchel | Mark::Bag);
    if sling {
        match facing {
            Facing::Front => canvas.layer(5, 10, &["....t", "..aa", "aA"]),
            Facing::Back => canvas.layer(6, 10, &["t", ".aa", "...aA"]),
            Facing::Profile => canvas.layer(6, 10, &["t", ".aa", "...aA"]),
        }
    }
    let x = match facing {
        Facing::Front if sling => 1,
        Facing::Back if sling => 9,
        Facing::Back => 10,
        Facing::Profile if sling => 10,
        Facing::Front | Facing::Profile => 0,
    };
    let rows = match mark {
        Mark::Tackle => [".#ss#", "#ZZzz#", "#AqqA#", ".####"],
        Mark::Basket => [".#ss#", "#wpwp#", "#gege#", ".#ee#"],
        Mark::Case => [".#ss#", "#oerR#", "#rggr#", ".####"],
        Mark::Satchel => ["..ta", "#taaA#", "#AgaA#", ".####"],
        Mark::Bag => [".#aA#", "#tatA#", "#aaAA#", ".###"],
        _ => return,
    };
    canvas.layer(x, if sling || lifted { 10 } else { 11 }, &rows);
}

// Cole carries the red ball in his right hand. Keep the patch and ball on
// the same sides of the jacket as the hands swing through each footfall.
fn juggler(canvas: &mut Canvas, facing: Facing, step: bool, raise_right: bool) {
    if facing == Facing::Profile {
        let rows = if step {
            [
                "...##gcwwcC#",
                "..#wppcvwwg#",
                "..#pp#Cgg#ls#",
                "...#lsnn##cc#",
                "..#wcC#...##",
                "...###",
            ]
        } else {
            [
                "....#gcwwcC#",
                "...#wpcwqcC#",
                "...#pp#ggnC#",
                "....#ls#nn#",
                "....#wcC##",
                ".....###",
            ]
        };
        canvas.layer(0, 10, &rows);
        return;
    }
    let back = facing == Facing::Back;
    let jacket = if back {
        ["vcggcC", "ccvccC", "cggggC"]
    } else {
        ["vgwwgc", "ccwwgc", "cgqqgC"]
    };
    canvas.layer(5, 10, &jacket);
    let feet = if step {
        ["....#cC#nnn#", ".....###wcC#", "........###"]
    } else {
        ["....#nn##nn#", "...#wcC##Ccw#", "....###..###"]
    };
    canvas.layer(0, 13, &feet);
    if step && raise_right {
        for row in &mut canvas.0[13..] {
            row.reverse();
        }
    }
    for right in [false, true] {
        let x = if right { 11 } else { 2 };
        let y = if step && right == raise_right { 10 } else { 11 };
        canvas.layer(x, 10, &[if right { "wq#" } else { "#ww" }]);
        if right == back {
            canvas.layer(x, y, &["#wp#", "#pp#", "#ls#"]);
        } else {
            canvas.layer(x, y, &["#wq#", "#ls#", ".##"]);
        }
    }
}

fn rider(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    if facing == Facing::Profile {
        canvas.layer(
            0,
            10,
            &[
                "..#sszcccC##",
                "..#n#dddc#nn#",
                ".##a#dD#a####",
                "#.wa##daA#.mw#",
                "#..#aaAA##..##",
                ".##.......##",
            ],
        );
        if stride != Stride::Idle {
            canvas.layer(5, 12, &["dD", "RR", "##"]);
        } else {
            canvas.layer(7, 13, &["dD", "RR", "##"]);
        }
    } else {
        canvas.layer(
            2,
            10,
            &[
                ".#vtaaaacC#",
                "#ss######ss#",
                ".#dd#mm#dd#",
                "..###nn###",
                "....#nn#",
                ".....##",
            ],
        );
        if facing == Facing::Back {
            canvas.layer(4, 11, &["ccaaaaCC"]);
        }
        canvas.layer(
            4,
            13,
            match stride {
                Stride::First => &["RR....dd", "##....RR", "......##"],
                Stride::Second => &["dd....RR", "RR....##", "##"],
                Stride::Idle => &["dd....dd", "RR....RR", "##....##"],
            },
        );
    }
}
