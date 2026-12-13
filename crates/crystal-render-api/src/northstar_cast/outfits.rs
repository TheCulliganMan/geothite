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
    let short = matches!(design.cut, Cut::Shorts | Cut::Race);
    let broad = design.width >= 1.075;
    let skirt = matches!(design.cut, Cut::Dress | Cut::Skirt | Cut::Robe);
    let profile = facing == Facing::Profile;
    let right_foot = (facing == Facing::Back) != (stride == Stride::Second);
    if profile {
        canvas.layer(
            0,
            10,
            if step {
                &[
                    "....#vcccC#",
                    "...#vcccCCc#",
                    "..#s#Dddd#sS#",
                    "..##dddD#dd#",
                    "....#RR###R#",
                    ".....##",
                ]
            } else {
                &[
                    "....#vcccC#",
                    "....#cccCC#",
                    "....#CddDC#",
                    "....#dddDd#",
                    ".....#RR##",
                    "......##",
                ]
            },
        );
    } else {
        canvas.layer(
            0,
            10,
            if step {
                &[
                    "...#vcccccC#",
                    "..#ccCccccCc#",
                    "..#cc#dddDccC#",
                    "...##Dd#udd##",
                    ".....###RR#",
                    "........##",
                ]
            } else {
                &[
                    "...#vccccccC#",
                    "..#vccccccCcC#",
                    "..#cc#dddD#cC#",
                    "...##udDDdd##",
                    "....#RR##RR#",
                    ".....##..##",
                ]
            },
        );
        if step && right_foot {
            for row in &mut canvas.0[10..] {
                row.reverse();
            }
        }
    }
    if short {
        for ink in &mut canvas.0[13] {
            *ink = match *ink {
                b'D' => b'S',
                b'd' | b'u' => b's',
                _ => *ink,
            };
        }
    }
    if skirt {
        canvas.layer(3, 13, &[if profile { "#uddudD#" } else { "#ududuDdD#" }]);
    }
    if matches!(design.cut, Cut::Coat | Cut::Peacoat) {
        canvas.layer(3, 13, &[if profile { ".C..ccC#" } else { "#vC....cC#" }]);
    }
    if broad && !profile {
        canvas.layer(2, 10, &["#v........c#", "cc........CC", "c#........#c"]);
    }
    garment(canvas, design.cut, facing);
    arms(canvas, design, facing, step, right_foot);
    gear(canvas, design, facing);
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
            canvas.layer(5, 10, &[&front[0][1..5], &front[1][1..5], &front[2][1..5]])
        }
    }
}

fn arms(canvas: &mut Canvas, d: &Design, facing: Facing, step: bool, right_foot: bool) {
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
            canvas.layer(3, 10, &["...cc", "..ccC", ".ccC#", "###"]);
            canvas.layer(6, 10, &[sleeve]);
            canvas.layer(5, 11, &[cuff]);
            canvas.layer(3, 12, &[hand]);
        } else {
            canvas.layer(6, 10, &["#vcC", "#ccC", "#ss#", ".##"]);
            canvas.layer(7, 10, &[sleeve, cuff, hand]);
        }
        return;
    }
    let left = if d.width >= 1.075 { 1 } else { 2 };
    for right in [false, true] {
        let x = if right { 13 - left } else { left };
        let y = if step && right == right_foot { 11 } else { 12 };
        canvas.layer(x, y - 1, &["#cc#", "#ss#", ".##"]);
        canvas.layer(
            x + 1,
            y - 1,
            &[if step && y == 11 { sleeve } else { cuff }, hand],
        );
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
        Mark::Pack | Mark::Satchel | Mark::Bag | Mark::Tackle | Mark::Basket | Mark::Case => {
            if side {
                canvas.layer(10, 9, &[".##", "#tz#", "#ag#", "#AA#", ".##"]);
            } else if back && d.mark == Mark::Pack {
                canvas.layer(5, 10, &["#taaa#", "#aZga#", "#AAAA#"]);
            } else if d.mark == Mark::Pack {
                canvas.layer(5, 10, &["z....z", "T....T"]);
            } else {
                canvas.layer(5, 10, &["....t", "..aa", "aA"]);
                canvas.layer(3, 12, &["#agt#", "#AAA#", ".###"]);
            }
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
        Mark::Net | Mark::Ski => canvas.layer(
            12,
            7,
            &[
                "..##",
                "..#a",
                ".#a#",
                if side { ".#a#" } else { "##a#" },
                "#a#",
                "#a#",
                "##",
            ],
        ),
        Mark::Rescue | Mark::Sash => canvas.layer(5, 10, &["....ta", "..ta", "ta"]),
        Mark::Armor => canvas.layer(2, 10, &["#zz#....#zz#", "zzT......Tzz"]),
        Mark::Game | Mark::Map if !back => {
            canvas.layer(if side { 3 } else { 5 }, 11, &["#wzz#", "szqzs", ".###"])
        }
        Mark::Medic | Mark::Pin | Mark::Badge | Mark::Lamp | Mark::Spark | Mark::Star if !back => {
            canvas.layer(if side { 5 } else { 9 }, 11, &["g"])
        }
        Mark::Amulet | Mark::Whistle if !back => {
            canvas.layer(if side { 5 } else { 7 }, 11, &["gZ"])
        }
        Mark::Bow if !side => canvas.layer(6, 10, &["atta", "a..a"]),
        Mark::Watch | Mark::Radio | Mark::Juggle | Mark::Ball if !side => {
            canvas.layer(3, 12, &["at", "A#"])
        }
        Mark::Cage if !side => canvas.layer(11, 11, &[".##", "#ggg#", "#znz#", ".###"]),
        _ => (),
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
