//! Field-scale details from the trainer portraits. Layer these over the shared
//! walk cycle so props can overlap the hair and hands without hiding the feet.

use super::outfits::Stride;
use super::{Canvas, Design, Facing};

const TEAM_BALL: &[&str] = &[".cc", "#wn#", ".qq", ".##"];
const RED_BALL: &[&str] = &[".pp", "#wn#", ".qq", ".##"];

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing, stride: Stride) {
    match design.source {
        "mn_portrait_fisher" => fisher(canvas, facing),
        "mn_portrait_hiker" => hiker(canvas, facing),
        "mn_portrait_bird_keeper" => bird_keeper(canvas, facing, stride),
        "mn_portrait_swimmer_f" => swimmer_f(canvas, facing),
        "mn_portrait_camper" => camper(canvas, facing, stride),
        "mn_portrait_schoolboy" => schoolboy(canvas, facing, stride),
        "mn_portrait_picnicker" => picnicker(canvas, facing),
        "mn_portrait_sailor" => sailor(canvas, facing),
        "mn_portrait_youngster" => youngster(canvas, facing),
        "mn_portrait_lass" => lass(canvas, facing),
        "mn_portrait_boarder" => boarder(canvas, facing),
        "mn_portrait_skier" => skier(canvas, facing),
        "mn_portrait_cooltrainer_f" => cooltrainer_f(canvas, facing),
        "mn_portrait_cooltrainer_m" => cooltrainer_m(canvas, facing),
        "mn_portrait_beauty" => beauty(canvas, facing),
        "mn_portrait_blackbelt_t" => blackbelt_t(canvas, facing),
        "mn_portrait_firebreather" => firebreather(canvas, facing),
        "mn_portrait_gentleman" => gentleman(canvas, facing),
        "mn_portrait_guitarist" => guitarist(canvas, facing),
        "mn_portrait_pokefan_f" => pokefan_f(canvas, facing),
        "mn_portrait_pokefan_m" => pokefan_m(canvas, facing),
        "mn_portrait_pokemaniac" => pokemaniac(canvas, facing),
        "mn_portrait_teacher" => teacher(canvas, facing),
        "mn_portrait_scientist" => scientist(canvas, facing),
        "mn_portrait_super_nerd" => super_nerd(canvas, facing),
        "mn_portrait_officer" => officer(canvas, facing),
        "mn_portrait_lode" => lode(canvas, facing),
        "mn_portrait_executive_m" => executive_m(canvas, facing),
        "mn_portrait_ice_agent" => ice_agent(canvas, facing),
        "mn_portrait_ice_operative" => ice_operative(canvas, facing),
        "mn_portrait_ice_enforcer" => ice_enforcer(canvas, facing),
        _ => {}
    }
}

// The fly on the bucket hat sits above the tackle hand in profile.
fn fisher(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..6].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....######", "....#vvvccc#", "...#vvcccccC#", "..#yzzzzzzzTT#", ".#vccccccccccC#",
            "#CCCCCCCCCCCCCC#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(9, 2, &[".#p#", ".#gp#", "..#g#"]);
            canvas.layer(3, 6, &["hsffssffhH", "slw#ll#wsS", "#he#ww#eH#", ".#hhSSHh#"]);
            canvas.layer(5, 10, &["cvzzcv", "Ca##aC", "CczzcC"]);
        }
        Facing::Back => {
            canvas.layer(3, 6, &["hihhhHhhhH", "sHhhHhhhHS", "#HhhhhHHH#", ".#H####H#"]);
            canvas.layer(5, 10, &["ZzvvzT", "ccggcc", "CvCCvC"]);
            canvas.layer(10, 10, &[".#sl#", "#zZZz#", "#CCgC#", ".####"]);
        }
        Facing::Profile => {
            canvas.layer(0, 4, &["#vvcccccccccCC#", "#########CCCC##"]);
            canvas.layer(5, 1, &["...#p#", "..#gp#", "...#g#"]);
            canvas.layer(3, 6, &["#lffshhhH", "ll#wlshHH", "#s#ehHHH#"]);
            canvas.layer(6, 10, &["cvzC", "czC", "cC"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(0, 10, &[".#ls#", "#zZZz#", "#CCgC#", ".####"]);
    }
}

// The walking stick and the tall pack bracket the hiker's beard.
fn hiker(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..5].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....#####", "....#wyyyz#", "...#yyzzzzT#", "..#cccccccCC#", ".#wyyzzzzzzTTT#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(10, 1, &["..#a#", ".#g#", ".#a#"]);
            canvas.layer(
                3,
                6,
                &[
                    "HffssssffH", "lsw#ll#wsl", "Hhn#ww#nhH", "#hHhhhhHh#", ".#HhhhhH#",
                ],
            );
            canvas.layer(
                0,
                6,
                &[
                    ".##", ".#g#", ".#e#", ".#e#", "#ls#", "#sS#", ".#e#", ".#e#", ".#R#",
                ],
            );
            canvas.layer(11, 7, &["..##", ".#aa#", ".#rR#", "g#AA#", "s#cc#", "S#AA#", ".###"]);
            canvas.layer(4, 11, &["#cgwwgc#", "#CzzzzC"]);
        }
        Facing::Back => {
            canvas.layer(
                12,
                6,
                &[
                    ".##", ".#g#", ".#e#", ".#e#", "#ls#", "#sS#", ".#e#", ".#e#", ".#R#",
                ],
            );
            canvas.layer(
                2,
                8,
                &[
                    ".##########", "#uaaaaaaaaaA#", "#rRrdrrrdrrR#", "#uRd#gg#dRdD#",
                    ".#ddrrrrddD#", "..########",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(0, 4, &["#wyyzzzzzzTTT#", ".##########T#"]);
            canvas.layer(4, 6, &["sfflhhH", "l#wshHH", "h#nhhH#"]);
            canvas.layer(
                0,
                7,
                &[
                    ".#g#", ".#e#", ".#e#", "#ls#", "#sS#", ".#e#", ".#e#", ".#R#",
                ],
            );
            canvas.layer(
                10,
                7,
                &[
                    ".####", "#uaaA#", "#rrrR#", "#ddDD#", "#dggD#", "#rddR#", ".###",
                ],
            );
        }
    }
    if facing != Facing::Profile {
        canvas.layer(1, 5, &["#TT########TT#"]);
    }
}

// The glove leads in profile, with the barred cage hanging behind.
fn bird_keeper(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    canvas.layer(2, 1, &[".....i..jhi", "...ijhihihh", "..jjihhhhhh", "..ihH.hhhH"]);
    match facing {
        Facing::Front => {
            canvas.layer(3, 5, &["HSlssHhhHH", "ssffslffHS", "lsw#ll#wss", "sbe#ll#eb#"]);
            canvas.layer(5, 10, &["cTwzTc", "TgzzgT", "TTzzzT"]);
            canvas.layer(0, 9, &["..###", ".#ore#", ".#rer#", ".#RrR#", "..###"]);
            if stride == Stride::First {
                canvas.layer(0, 10, &["#roe#", "#rer#", ".#R##", "..#ls"]);
            }
        }
        Facing::Back => {
            canvas.layer(5, 10, &["zwwwTz", "TzzzzT", "TTzzTT"]);
            canvas.layer(0, 9, &[".#sl#", ".####", "#nmnm#", "##m#m#", "#zggz#", ".####"]);
            canvas.layer(11, 9, &[".#e#", "#roe#", "#rer#", "#RrR#", ".###"]);
        }
        Facing::Profile => {
            canvas.layer(2, 2, &["#jiihiH", "#iihH", ".#ihH", "..sHH"]);
            canvas.layer(0, 9, &[".#e#", "#ore#", "#rer#", "#RrR#", ".###"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(10, 9, &[".#ls#", ".####", "#nmnm#", "#m#m##", "#zggz#", ".####"]);
    }
}

// The striped ball stays on the swimmer's right as she turns.
fn swimmer_f(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 1, &["...avvvc", "..a..v", "..a."]);
    canvas.layer(10, 5, &[".#hh#", "..#ih#", "..#hH#", "..#HH#", "...##"]);
    match facing {
        Facing::Front => {
            canvas.layer(3, 6, &["Ssffslffsh", "slw#ll#wls", "#bm#ww#mb#"]);
            canvas.layer(5, 10, &["zcwwcz", "czcczc", "CccccC"]);
        }
        Facing::Back => {
            canvas.layer(4, 3, &["nqnnnnnn", "ccccccCC"]);
            canvas.layer(5, 10, &["czcczc", "cczzcc", "CccccC"]);
        }
        Facing::Profile => {
            canvas.layer(4, 6, &["ffslh", "l#wsl", "s#ml"]);
        }
    }
    let x = if facing == Facing::Back { 10 } else { 0 };
    canvas.layer(x, 9, &[".####", "#wwcc#", "#wycc#", "#ccww#", ".####"]);
}

// The rolled flap reaches the shoulders. Swing the free hand over the strap.
fn camper(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    canvas.layer(3, 5, &["ihH...HhhH"]);
    canvas.layer(2, 6, &["hH........Hh"]);
    match facing {
        Facing::Front => {
            canvas.layer(2, 2, &[".#avvtaaaaa#", ".#azcc##cca#", "##hhhaaaahH#"]);
            canvas.layer(4, 6, &[".ffllff.", "lw#ll#ws", "bm#ww#mb"]);
            canvas.layer(1, 8, &["#c#........#c#", "#C#........#C#"]);
            canvas.layer(2, 11, &["#lsCzwwzCsl#", ".#C#cggc#C#"]);
            match stride {
                Stride::Idle => {}
                Stride::First => canvas.layer(3, 11, &["wss", "sl#"]),
                Stride::Second => canvas.layer(10, 11, &["ssw", "#ls"]),
            }
        }
        Facing::Back => {
            canvas.layer(2, 2, &[".#attzzzaa#", ".#vvazzzaa#", "#vtaaaaaaaaA#"]);
            canvas.layer(
                2,
                8,
                &[
                    ".##########", "#vccCccCcCc#", "#cvvcccccCC#", "#CzzzzzzzzC#", "#CcCgggCcCC#",
                    ".##CCCCCC##",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(4, 3, &["#vaaaaaaaaA#", ".ahhcccccaA#", ".........##"]);
            canvas.layer(10, 8, &[".####", "#vccC#", "#vccC#", "#zzzz#", "#cgAC#", ".###"]);
            canvas.layer(4, 11, &["#zcssc#", "#CccC"]);
        }
    }
}

// Hang the case from one hand, leaving both shoes clear on a short frame.
fn schoolboy(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    canvas.layer(4, 0, &["..##.###", ".##hiihh#", "ijhhhihhH#", "hhhHhhhhhH"]);
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                4,
                &[
                    "HhhHhHssHH", "hHlslslsHH", "s.ffllff.s", "sbw#ll#wbs", "sbm#ww#mSs",
                ],
            );
            canvas.layer(4, 11, &["#cZggZcc", "CccaacCC"]);
            canvas.layer(3, 11, &["#cv", "#ls"]);
            if stride == Stride::First {
                canvas.layer(2, 11, &["#ls#", ".##"]);
            }
        }
        Facing::Back => {
            canvas.layer(4, 11, &["CccczzcC", "CzzccccC"]);
            canvas.layer(0, 11, &[".#sl##", "#oerR#", "#rggr#", ".####"]);
            canvas.layer(10, 11, &["cC#", "ls#"]);
            if stride == Stride::Second {
                canvas.layer(10, 11, &["#sl#", ".##"]);
            }
        }
        Facing::Profile => {
            canvas.layer(3, 3, &["ijhhh", "hiHHh", "Hhls"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(10, 11, &["#ls##", "#oerR#", "#rggr#", ".####"]);
    }
}

fn picnicker(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..5].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....######", "...##vvcccc##", "..#vvcvcgcccC#", "..#vcccgzgccC#", "..#cccccccccC#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(2, 4, &["#vvcccccccc#", "##HhhhhhHH##"]);
            canvas.layer(4, 6, &["sf#ll#fs", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 11, &["cwzzwc", "dCCcCd"]);
            canvas.layer(10, 4, &["..#ih#", "..#jh#", "..#ih#", "..#hH#", "...##"]);
        }
        Facing::Back => {
            canvas.layer(
                4,
                3,
                &[
                    "cccccaac", ".cc###c", "..#ijhH#", "..#hhHh#", "..#ihhH#", "...#hh#", "....##",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(0, 4, &["#vvvcccccccC##", ".#####"]);
            canvas.layer(9, 3, &[".#jhh#", ".#ihhH#", "..#ihH#", "..#hhH#", "...#H#"]);
        }
    }
}

fn sailor(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                5,
                &[
                    "#nnnnnnnn#", "H#fssssf#H", "slw#ll#wls", "hHe#ww#eHh", "#hhhHHhhh#",
                ],
            );
            canvas.layer(5, 10, &["wzppzw", "czzzzc", "cqzzqc"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["cTzzTc", "czzzzc", "cqzzqc"]);
        }
        Facing::Profile => {
            canvas.layer(3, 4, &["#nnnnggggg"]);
            canvas.layer(5, 6, &["ffll", "#wls", "#ewh#", "#hhh#"]);
            canvas.layer(5, 10, &["czzw", "czww", "cqzq"]);
        }
    }
}

fn youngster(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(3, 4, &["aahHHhaaaa", "iihhhHhhhH"]);
            canvas.layer(4, 6, &[".ffss.f.", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 11, &["caZZac", "cgwzgc"]);
        }
        Facing::Back => {
            canvas.layer(5, 2, &["caagac", "caggac", "aaaaaa"]);
            canvas.layer(5, 11, &["ccggcc", "zccCCz"]);
        }
        Facing::Profile => {
            canvas.layer(6, 2, &["..avvv", "#ttaaAA#", "hhaaaaaaA#", "..###"]);
        }
    }
}

fn lass(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(1, 2, &["ji..ijjii...ih", "ih..........ih", "hh..........hH"]);
    match facing {
        Facing::Front => {
            canvas.layer(3, 5, &["HhssShhshH", "H.ffllff.H", "slw#ll#wls", "sbe#ww#ebs"]);
            canvas.layer(5, 11, &["zaggaz", "ddZZdd"]);
        }
        Facing::Back => {
            canvas.layer(5, 11, &["cZzzZc", "cczzcc"]);
        }
        Facing::Profile => {
            canvas.layer(9, 1, &["..#ih#", "..#ijh#", "..#hhH#", "...#h#", "....#"]);
            canvas.layer(4, 6, &["ffl#", "l#wS", "s#el"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(1, 11, TEAM_BALL);
    }
}

// The board stands on edge with a mitten wrapped around its center.
fn boarder(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 1, &["..zz.zz", "..g....g"]);
    match facing {
        Facing::Front => {
            canvas.layer(3, 3, &["ngggnngggn", "#tgA##tgA#"]);
            canvas.layer(4, 6, &["fffssfff", "Sw#ll#wS", "bn#ss#nb"]);
        }
        Facing::Back => {
            canvas.layer(
                0,
                5,
                &[
                    ".##", "#gt#", "#gg#", "#gc#", "#cc#", "#gg#", "#gt##", "#gnsl", "#gg#", ".##",
                ],
            );
            canvas.layer(5, 10, &["vcZZcC", "vczzcC", "CzzzzC"]);
        }
        Facing::Profile => {
            canvas.layer(1, 2, &[".###", "#tgA#", "#ggA#"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(
            11,
            5,
            &[
                "..##", ".#tg#", ".#gg#", ".#cg#", ".#cc#", ".#gg#", "##tg#", "slng#", ".#gg#",
                "..##",
            ],
        );
    }
}

fn skier(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..5].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....####", "....#wwqq##", "...#wwwwwwq#", "..#wcccccccq#", "..#wwwwwqqqqq#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &["sffllffs", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["czwwzc", "vczzcC", "cczzcc"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["czzzzc", "cCzzCc", "cccccc"]);
        }
        Facing::Profile => {
            canvas.layer(1, 4, &["#wwwwwwwwq#", ".####"]);
            canvas.layer(12, 7, &[".##", ".#z#", ".#z#", ".#z#", ".#z#", ".#z#", "#gz#", "##"]);
            canvas.layer(9, 10, &["vc###", "#vcCnq#", "#C#nqn#", "..###"]);
        }
    }
}

fn cooltrainer_f(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 3, &["gggttaaaaA"]);
    match facing {
        Facing::Front => {
            canvas.layer(4, 5, &["HHsslshH", "ffssssff", "lw#ll#ws", "be#ll#eb"]);
            canvas.layer(4, 10, &["vzwwwwzc", "cvzwwzcC", "CcwwwwcC"]);
        }
        Facing::Back => {
            canvas.layer(4, 10, &["vzwwwwzc", "vccccccC", "cczzzzcC"]);
        }
        Facing::Profile => {
            canvas.layer(4, 6, &["ffss", "l#wS", "l#el"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(1, 10, RED_BALL);
    }
}

fn cooltrainer_m(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(4, 1, &["..jihhij", "ijjjjiiih", "iihHHiiHH"]);
    match facing {
        Facing::Front => {
            canvas.layer(4, 5, &["HHisllhH", "#ffssff#", "Sw#ll#wS", "be#ll#eb"]);
            canvas.layer(4, 10, &["wccwwccw", "cccccccc", "zzzzzzzz"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["cwwwwc", "cczzcc", "cccccc"]);
        }
        Facing::Profile => {
            canvas.layer(2, 2, &["#jiiih", "#ijjHh", ".ihHH"]);
            canvas.layer(4, 6, &["ffss", "l#wS", "l#el"]);
        }
    }
    if facing != Facing::Back {
        canvas.layer(1, 9, &[".pp", "#wn#", ".qq", "#ls#", ".##"]);
    }
}

fn beauty(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(3, 2, &["..ijhhhhi.", ".jhHhhihi.", "ihHshhHHhH", "HslshHssSH"]);
            canvas.layer(4, 6, &["ffssssff", "lw#ll#ws", "bn#ll#nb"]);
            canvas.layer(5, 10, &["cgaagc", "ccggcc", "ccvccC"]);
        }
        Facing::Profile => {
            canvas.layer(4, 6, &[".ffs", "l#wS", "l#nl"]);
        }
        Facing::Back => {}
    }
    if facing != Facing::Back {
        canvas.layer(1, 8, &[".###", "#wwg#", "#ggA#", "#ss#", ".##"]);
    }
}

fn blackbelt_t(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(4, 0, &["#..#..#.", "h##h##h#", "hihhhhih"]);
    match facing {
        Facing::Front => {
            canvas.layer(5, 10, &["zvccvz", "czvvzc", "nnnann"]);
            canvas.layer(4, 6, &["ffssssff", "sw#ll#ws", "bn#ll#nb"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["vzzzzv", "cvvvvc", "nnnann"]);
        }
        Facing::Profile => {
            canvas.layer(4, 10, &["#vczzc#", "#vvccC#", "#nnnnn#"]);
        }
    }
}

fn firebreather(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(6, 1, &["..iH", ".ihH", ".aaa"]);
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &["#fssssf#", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["vczzcc", "vgzzgc", "TzzzzT"]);
            canvas.layer(
                11,
                5,
                &[
                    "..p", "..gp", ".#gpg", ".#ggp", "..ga#", "..##", "..ss#", ".#aa#", ".###",
                ],
            );
        }
        Facing::Back => {
            canvas.layer(
                0,
                5,
                &[
                    "..p", ".pgp", "#gggp", "#pgp#", ".#g#", "..#", ".#sl#", ".#aa#", "..##",
                ],
            );
            canvas.layer(5, 10, &["cggggc", "ccggcc", "cccccc"]);
        }
        Facing::Profile => {
            canvas.layer(
                0,
                5,
                &[
                    "..p", ".pgp", "#gggp", "#pgp#", ".#g#", "..#", ".#ls#", ".#aa#", "..##",
                ],
            );
            canvas.layer(4, 6, &[".ff.", "l#wS", "l#el"]);
        }
    }
}

fn gentleman(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 1, &["#vvcvccCC#", "#vccccccc#", "#gggggggg#"]);
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &["fffssfff", "Sw#ll#wS"]);
            canvas.layer(5, 10, &["czggzc", "ccZZcc", "vcggcC"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["vcZZcc", "cccCcc", "CggggC"]);
        }
        Facing::Profile => {
            canvas.layer(1, 4, &["#vcccccccc", "#nnnn"]);
            canvas.layer(4, 6, &["ffss", "l#wS"]);
        }
    }
}

fn guitarist(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..4].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            "......##..##", "...###hi##ih#", "..#ijijjjjihh#", "..#hhhHhiHHHhh#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(3, 4, &["jjihhHhhHi", "jHiHssllSi"]);
            canvas.layer(4, 6, &[".ffllff.", "sw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["zczzcz", "zczccC", "czc"]);
        }
        Facing::Back => {
            canvas.layer(4, 10, &["cvvccacc", "cccaaccc", "caaccccC"]);
        }
        Facing::Profile => {
            canvas.layer(3, 3, &["#jjihh", "#HiHhH"]);
            canvas.layer(4, 6, &["fff.", "l#ws", "l#eb"]);
            canvas.layer(5, 10, &["zcz", "zc"]);
        }
    }
}

fn pokefan_f(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..4].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....###.##", "...##ijh#ih##", "..#iiihhhhhhH#", ".#jhhhiHHhhhiH#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(2, 4, &["#ijhhHshHHhhH#", "#HihHsssshHiH#"]);
            canvas.layer(4, 6, &["sffs.ffs", "sw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["zccccz", "cczzcc", "CcgccC"]);
            canvas.layer(11, 10, TEAM_BALL);
        }
        Facing::Back => {
            canvas.layer(2, 4, &["#ihhHhhiihhH#", "#hHhHhhhhHhH#"]);
            canvas.layer(6, 9, &["taA", "ata"]);
        }
        Facing::Profile => {
            canvas.layer(2, 3, &["#jihhH", ".#ihhh"]);
            canvas.layer(4, 6, &["ffss", "l#wS", "b#el"]);
            canvas.layer(1, 10, TEAM_BALL);
        }
    }
}

fn pokefan_m(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &["ffssssff", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["cTzzTc", "czwwzc", "cTqqTc"]);
            canvas.layer(10, 10, RED_BALL);
        }
        Facing::Back => {
            canvas.layer(4, 10, &["ccCvvCcc", "ccggggcc", "vcccccCC"]);
        }
        Facing::Profile => {}
    }
}

fn pokemaniac(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 1, &[".#hijhhhh#", "iijhhHHihh", "iiHihHhhHH"]);
    match facing {
        Facing::Front => {
            canvas.layer(3, 4, &["ihhhHHssHh", "hHssHslssH"]);
            canvas.layer(4, 6, &["ffssssff", "lw#ll#ws", "be#ww#eb"]);
            canvas.layer(4, 10, &["vczzzzcc", "vczzggcc", "CzzzzzzC"]);
            canvas.layer(11, 10, TEAM_BALL);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["CZzzZC", "ccggcc", "vccccC"]);
        }
        Facing::Profile => {
            canvas.layer(3, 3, &["ihhHi", "hHhHh"]);
            canvas.layer(4, 6, &["ffss", "l#wS", "s#el"]);
            canvas.layer(10, 10, TEAM_BALL);
        }
    }
}

// Carry the book just under the red frames, with the page edge facing out.
fn teacher(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..4].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....######", "...##ijjjii##", "..#iijhiihhih#", ".#ijhhHhhhhihH#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                4,
                &[
                    "iihhHssHHhi", "HpppsspppH", "Spw#pp#wpS", "Spm#ll#mpS", "SbppwwppbS",
                ],
            );
            canvas.layer(5, 10, &["cgzwgc", "ccggcc", "dddddd"]);
            canvas.layer(1, 10, &[".#ppp#", "#swgw#", "#pppp#", ".####"]);
        }
        Facing::Back => {
            canvas.layer(4, 8, &["HHhhHhHH", "##gggg##"]);
            canvas.layer(10, 10, &[".#ppp#", "#wgws#", "#pppp#", ".####"]);
        }
        Facing::Profile => {
            canvas.layer(3, 4, &["ihhHH", "Hpppp", "#p#wppppp", "#p#mps", "#spph"]);
            canvas.layer(0, 10, &[".#ppp#", "#swgw#", "#pppp#", ".####"]);
        }
    }
}

fn scientist(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 3, &["ii......ii", "ih......ih"]);
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                5,
                &[
                    "fnnnssnnnf", "Snw#nn#wnS", "Snm#sl#mnS", "hHnnllnnHh", "#hihiHhih#",
                ],
            );
            canvas.layer(5, 10, &["wZzzZw", "cwzzwc", "cczzcc"]);
        }
        Facing::Back => {
            canvas.layer(4, 4, &["ihhhhhhi", "hhihhihh"]);
            canvas.layer(5, 10, &["cvccvC", "cczzcc", "cvvvvC"]);
        }
        Facing::Profile => {
            canvas.layer(3, 5, &["hnnnn", "hn#wnnnnn", "hn#mn", "hhnhH", "#HijhH#"]);
        }
    }
}

fn super_nerd(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..4].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            "....##.####", "..##ii#hihh##", ".#ijhhhhiihhh#", ".#ihhHiHhhhiH#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(4, 4, &["hiHhhhHH", "nnnssnnn", "nw#nn#wn", "nm#ll#mn", "snnwwnns"]);
            canvas.layer(5, 10, &["wappaw", "ccpccc", "zzzggz"]);
            canvas.layer(11, 8, &[".###", "#wwq#", "#mmn#", "#npn#", "#ls#", ".##"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["cczzcc", "ccvccc", "zggzzz"]);
            canvas.layer(0, 8, &[".###", "#qqn#", "#qnn#", "#nnn#", ".#sl#", "..##"]);
        }
        Facing::Profile => {
            canvas.layer(3, 3, &["hhihh", "ihHHh", "Hnnnn", "#n#wnnnnn", "#n#mn", "#snn"]);
            canvas.layer(1, 9, &[".###", "#wwq#", "#mmn#", "#npn#", "#ls#", ".##"]);
        }
    }
}

fn officer(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &["ffssssff", "Sw#ll#wS", "sn#ll#ns"]);
            canvas.layer(5, 10, &["czwwgc", "cczzcc", "zzggzz"]);
            canvas.layer(11, 10, &[".#sl#", ".#gg#", ".#Zn#", ".#ga#", "..##"]);
        }
        Facing::Back => {
            canvas.layer(5, 10, &["zCZZCz", "CccccC", "zzggzz"]);
            canvas.layer(0, 10, &[".#ls#", ".#gg#", ".#Zn#", ".#ga#", "..##"]);
        }
        Facing::Profile => {
            canvas.layer(4, 6, &["ffss", "l#wS", "s#el"]);
            canvas.layer(10, 10, &[".#sl#", ".#gg#", ".#Zn#", ".#ga#", "..##"]);
        }
    }
}

fn lode(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(4, 6, &[".ffllff.", "sw#ll#ws", "be#ww#eb"]);
            canvas.layer(5, 10, &["czwwzc", "cvcCvc", "rrggrr"]);
        }
        Facing::Back => {
            canvas.layer(0, 10, &[".#sl#", "#qwwq#", "#nqqn#", ".####"]);
            canvas.layer(5, 10, &["cczzcc", "vcgacC", "rrggrr"]);
        }
        Facing::Profile => {}
    }
    if facing != Facing::Back {
        canvas.layer(10, 10, &[".#ls#", "#qwwq#", "#nqqn#", ".####"]);
    }
}

fn executive_m(canvas: &mut Canvas, facing: Facing) {
    canvas.layer(3, 1, &["zgggggggzz", "vcccccccCC"]);
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                5,
                &[
                    "HnnnnnnnnH", "HffllllffH", "lsw#ll#wls", "ihn#ll#nhi", "#hhiHHihh#",
                ],
            );
            canvas.layer(3, 10, &["ggcczzccgg", "atczzgCcta", "CCzzCggCCc"]);
        }
        Facing::Back => {
            canvas.layer(3, 10, &["ggczzzzcgg", "atccccCcta", "ccggggggcc"]);
        }
        Facing::Profile => {
            canvas.layer(3, 6, &["#ffss", "ll#wS", "hH#nhH", "#Hhih#"]);
            canvas.layer(6, 10, &["atgg", "#agC"]);
        }
    }
}

fn ice_agent(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(3, 2, &["vvcccwwcCc", "ccCwwCccCC", "#wwwwwwww#"]);
            canvas.layer(4, 6, &["fffssfff", "sw#ll#ws", "bn#ll#nb"]);
        }
        Facing::Back => {
            canvas.layer(4, 3, &["ccwwwwcc"]);
        }
        Facing::Profile => {
            canvas.layer(4, 6, &[".ffl", "l#wS", "l#es"]);
            canvas.layer(6, 10, &["wvcC", "#wcC"]);
        }
    }
    if facing != Facing::Profile {
        canvas.layer(3, 10, &["wv......vw", "Cv......vC", "zc......cz"]);
    }
}

fn ice_operative(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => {
            canvas.layer(3, 4, &["gzzzzzzzzg"]);
            canvas.layer(3, 6, &["HffssssffH", "hsw#ll#wsh", "Hs#slls#sH"]);
        }
        Facing::Back => {
            canvas.layer(4, 4, &["zzzzzzzz"]);
        }
        Facing::Profile => {
            canvas.layer(3, 6, &["#fss", "sl#wS", "sl#eh"]);
            canvas.layer(10, 10, &[".#mn#", "#qnq#", ".###"]);
        }
    }
    if facing != Facing::Profile {
        canvas.layer(3, 10, &["zC......Cz"]);
    }
}

// Voss: dark swept-back hair, silver temple, lowered brows and a high
// charcoal collar. The frost-blue diamond is the fictional Team ICE device.
fn ice_enforcer(canvas: &mut Canvas, facing: Facing) {
    canvas.0[..4].fill([b'.'; 16]);
    canvas.layer(
        0,
        0,
        &[
            ".....######", "...##ihhhih##", "..#iihhhhhihH#", "..#hiHhhhhHiH#",
        ],
    );
    match facing {
        Facing::Front => {
            canvas.layer(
                3,
                3,
                &[
                    "hiHsssshHH", "hHssssssHh", "hHsllllsHh", "hff#ss#ffh",
                    "lsw#ll#wsS", "hs#hllh#hh",
                ],
            );
            canvas.layer(3, 10, &["zzccCczczz", "vcCccCcCcC", "CczccCCcCC"]);
            canvas.layer(10, 10, &[".m.", "mtm", ".m."]);
        }
        Facing::Back => {
            canvas.layer(3, 4, &["ihhhhhhhhh", "ihHhhhhHhh", "hhHhhhhHhH"]);
            canvas.layer(3, 10, &["zzcccccczz", "cczzzzzzcc", "ccCCCCCCcc"]);
            canvas.layer(7, 10, &[".m.", "mtm", ".m."]);
        }
        Facing::Profile => {
            canvas.layer(3, 3, &["hiHshhh", "HsssHhh", "ssslHhh", "#ff#", "sl#wS", "sS#eh"]);
            canvas.layer(6, 10, &["azcc", "#cCc"]);
            canvas.layer(9, 10, &[".m.", "mtm", ".m."]);
        }
    }
}
