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
    legs(canvas, design, facing, step, raise_right);
    garment(canvas, design.cut, facing);
    arms(canvas, design, facing, step, raise_right);
    gear(canvas, design, facing);
}

fn legs(canvas: &mut Canvas, design: &Design, facing: Facing, step: bool, raise_right: bool) {
    // Round the toe in front and leave the heel flat in back. Only the
    // planted boot reaches the baseline on a contact frame.
    let rows = match (facing, step) {
        (Facing::Profile, true) if design.small_frame() => {
            [".....#ud#rR#", "....#or###", ".....##"]
        }
        (Facing::Profile, false) if design.small_frame() => {
            [".....#udD#", ".....#or#", "......##"]
        }
        (_, true) if design.small_frame() => [".....#r#ud#", "......##or#", "........##"],
        (_, false) if design.small_frame() => [".....#uddD#", "....#or##or#", ".....##..##"],
        (Facing::Profile, true) => ["....#udD#DrR#", "...#orR#..##", "....###"],
        (Facing::Profile, false) => ["....#uddDD#", "....#orR##", ".....###"],
        (Facing::Front, true) => ["....#rR#udD#", ".....###orR#", "........###"],
        (Facing::Back, true) => ["....#rR#ddD#", ".....###rrR#", "........###"],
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
        let hem = match (profile, design.small_frame()) {
            (true, _) => "#uddudD#",
            (false, true) => ".#ududD#",
            (false, false) => "#ududuDdD#",
        };
        canvas.layer(3, 13, &[hem]);
    }
    if matches!(design.cut, Cut::Coat | Cut::Peacoat) {
        canvas.layer(3, 13, &[if profile { ".C..ccC#" } else { "#vC....cC#" }]);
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
        canvas.layer(x + 1, y - 1, &[if raised { sleeve } else { cuff }, hand]);
    }
}

fn gear(canvas: &mut Canvas, d: &Design, facing: Facing) {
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
        Mark::Cape | Mark::Scarf => {
            if back || d.mark == Mark::Cape {
                canvas.layer(10, 9, &[".##", ".ta##", "..aat#", "..#aA#", "..###"]);
                if back {
                    canvas.layer(
                        3,
                        10,
                        &["#taaaaaaA#", "#aaAaaaAA#", "#aAaaaAAA#", ".########"],
                    );
                }
            }
            canvas.layer(if side { 5 } else { 6 }, 10, &["taaA"]);
        }
        Mark::Pack => match facing {
            Facing::Profile => canvas.layer(9, 10, &[".#tt#", "z#zaA#", ".#agA#", ".#AA#"]),
            Facing::Back => {
                canvas.layer(4, 10, &[".#ZZzz#.", "#taaaaA#", "#AaggaA#", ".######"]);
            }
            Facing::Front => canvas.layer(5, 10, &["Z....z", "z....T", "A....A"]),
        },
        Mark::Satchel | Mark::Bag | Mark::Tackle | Mark::Basket | Mark::Case => {
            carry(canvas, d.mark, facing);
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
        Mark::Net => canvas.layer(
            11,
            5,
            &[".###", "#wmw#", "#mqw#", ".#m#", "..##", "..#z#", ".#z#", ".#z#", ".##"],
        ),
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
        Mark::Juggle | Mark::Ball if !back => {
            canvas.layer(2, 11, &[".pp", "#wn#", ".qq", ".##"]);
        }
        Mark::Cage if !side => canvas.layer(11, 11, &[".##", "#ggg#", "#znz#", ".###"]),
        _ => (),
    }
}

fn carry(canvas: &mut Canvas, mark: Mark, facing: Facing) {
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
        Mark::Case => [".#ss#", "#aaaA#", "#AgAg#", "######"],
        Mark::Satchel => ["..ta", "#taaA#", "#AgaA#", ".####"],
        Mark::Bag => [".#aA#", "#tatA#", "#aaAA#", ".###"],
        _ => return,
    };
    canvas.layer(x, if sling { 10 } else { 11 }, &rows);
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
