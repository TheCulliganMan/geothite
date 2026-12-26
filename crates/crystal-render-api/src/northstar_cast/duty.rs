//! Minnesota duty uniforms. Hat trim and shoulder patches stay on the same
//! side through both strides. Profiles face left before the final mirror.

use super::{Canvas, Design, Facing, Hat};

enum Duty {
    City,
    Patrol,
    Ranger,
    Lake,
    Harbor,
    Rail,
    Trail,
    Ice,
    Works,
}

impl Duty {
    fn for_design(d: &Design) -> Option<Self> {
        match d.semantic_source() {
            "mn_duty_city_a" | "mn_duty_city_b" => Some(Self::City),
            "mn_duty_patrol_a" | "mn_duty_patrol_b" => Some(Self::Patrol),
            "mn_duty_ranger_a" | "mn_duty_ranger_b" => Some(Self::Ranger),
            "mn_duty_lake_a" | "mn_duty_lake_b" => Some(Self::Lake),
            "mn_duty_harbor_a" | "mn_duty_harbor_b" => Some(Self::Harbor),
            "mn_duty_rail_a" | "mn_duty_rail_b" => Some(Self::Rail),
            "mn_duty_trail_a" | "mn_duty_trail_b" => Some(Self::Trail),
            "mn_duty_ice_a" | "mn_duty_ice_b" | "mn_duty_ice_c" => Some(Self::Ice),
            "mn_duty_works_a" | "mn_duty_works_b" => Some(Self::Works),
            _ => None,
        }
    }
}

pub(super) fn uniform(art: &mut Canvas, d: &Design, facing: Facing) {
    use Facing::{Back, Front, Profile};

    let Some(duty) = Duty::for_design(d) else {
        return;
    };
    match duty {
        Duty::City => {
            // Peaked cap with a gilt shield and a narrow cord above the bill.
            match facing {
                Front => {
                    if d.hat == Hat::Visor { art.layer(4, 1, &["...ww", "..gwwg", "zzzggaaz", "nnnnnnnn"]); }
                    art.layer(4, 10, &["gz.ww.zg", "..nn.g", ".nnggnn"]);
                }
                Profile => {
                    if d.hat == Hat::Visor { art.layer(2, 2, &["..gw", "zzggzzg"]); }
                    art.layer(5, 10, &["g.zg", "..zT", "n"]);
                }
                Back => {
                    if d.hat == Hat::Visor { art.layer(3, 3, &["zggggggggz"]); }
                    art.layer(4, 10, &["gzvccczg", ".nwwwqn", ".TnnnnT"]);
                }
            }
        }
        Duty::Patrol => {
            // Replace the alpine feather with a creased campaign crown.
            if d.hat == Hat::Alpine {
            art.0[..4].fill([b'.'; 16]);
            art.layer(
                0,
                0,
                &[
                    ".....##..##.....",
                    "....#ZZ##Zz#....",
                    "...#yZzzzzTT#...",
                    "..#ttaaaaaaAA#..",
                    "#yZZZzzzzzzzzTT#",
                    ".##############.",
                ],
            );
            }
            match facing {
                Front => {
                    if d.hat == Hat::Alpine { art.layer(7, 2, &["ww", "gg"]); }
                    art.layer(5, 10, &["zwgncz", "cganc", "nnagn"]);
                }
                Profile => {
                    if d.hat == Hat::Alpine { art.layer(4, 2, &["wg", "gA"]); }
                    art.layer(5, 10, &["g.Za", "..zT", "n"]);
                }
                Back => art.layer(5, 10, &["zzzza", "..aa", "naggn"]),
            }
        }
        Duty::Ranger => {
            // Rolled brim, pine pin, leather cross strap and map pouch.
            if d.hat == Hat::Straw { art.layer(2, 1, &["..#yZZzzT#", ".ZzzZZzzTT", "eeeeeAeeeeee"]); }
            if d.hat == Hat::Straw { art.layer(0, 4, &["#yZZZZzzzzzzTTT#"]); }
            match facing {
                Front => {
                    if d.hat == Hat::Straw { art.layer(6, 1, &[".c", "vcC", ".g"]); }
                    art.layer(5, 10, &["gz..ke", "..keg", "ke..c"]);
                }
                Profile => {
                    if d.hat == Hat::Straw { art.layer(3, 2, &[".c", "vCg"]); }
                    art.layer(9, 10, &["k.", ".#kge#", "..eeT#", "..###"]);
                }
                Back => art.layer(5, 10, &["ke..#Zz#", "..ke#egT#", "....#eeT#", ".....###"]),
            }
        }
        Duty::Lake => {
            // A turned-down canvas brim and two buoyant vest panels.
            if d.hat == Hat::Bucket { art.layer(3, 3, &["ttaaaaaaAA"]); }
            match facing {
                Front => {
                    if d.hat == Hat::Bucket { art.layer(10, 1, &[".p", "wp", "qn"]); }
                    art.layer(4, 10, &["ttn..naA", "awannawA", "aaaggaAA"]);
                }
                Profile => {
                    if d.hat == Hat::Bucket { art.layer(3, 1, &[".p", "wp", "qn"]); }
                    art.layer(5, 10, &["ta...tA#", "ww...wq#", "aa...AA#"]);
                }
                Back => art.layer(4, 10, &["ttaaaaaA", "wqaaaawq", "AanAAnAA"]),
            }
        }
        Duty::Harbor => {
            // White deck cap and a square collar edged with two red stripes.
            if d.hat == Hat::Sailor { art.layer(2, 1, &["##wwwwwwqq##", "wwwwwwwwwwqq", ".qnnnnnnnnq"]); }
            match facing {
                Front => {
                    if d.hat == Hat::Sailor { art.layer(5, 1, &["..nn", "n.nn.n", ".nggn"]); }
                    art.layer(5, 10, &["w.pp.w", "cwppwC", "..gg"]);
                }
                Profile => {
                    if d.hat == Hat::Sailor { art.layer(4, 2, &[".n", "ngn"]); }
                    art.layer(5, 10, &["p.wq", "p.qp"]);
                }
                Back => art.layer(5, 10, &["wwwwqq", "wppppq", ".wwwq"]),
            }
        }
        Duty::Rail => {
            // Flat conductor's cap with a brass ticket plate.
            if d.hat == Hat::Cap { art.layer(2, 0, &[".##########", ".#vvccccCC#", ".#vccccccC#", "#gggggggggg#"]); }
            match facing {
                Front => {
                    if d.hat == Hat::Cap { art.layer(3, 1, &["...gggg", "...gyyg", ".", "nnnnnnnnnn"]); }
                    art.layer(5, 10, &["vaaaac", ".g..g", ".g..g"]);
                }
                Profile => {
                    if d.hat == Hat::Cap { art.layer(3, 1, &[".gg", ".yg"]); }
                    if d.hat == Hat::Cap { art.layer(0, 4, &["#qnnnnngcccCC#"]); }
                    art.layer(5, 10, &["a.gT", "g", "g"]);
                }
                Back => {
                    if d.hat == Hat::Cap { art.layer(3, 4, &["cCCCCCCCCc"]); }
                    art.layer(5, 10, &["gzzzzg", "..cC", "gttttg"]);
                }
            }
        }
        Duty::Trail => {
            // Tinted goggles pushed up on the folded edge of the knit cap.
            match facing {
                Front => {
                    if d.hat == Hat::Knit { art.layer(2, 2, &[".####..####", "n#wm####wm#n", ".#mq#..#mq#"]); }
                    art.layer(4, 10, &["ttaaaaAA", ".zaA", ".aA"]);
                }
                Profile => {
                    if d.hat == Hat::Knit { art.layer(2, 2, &[".####", "#wmqn#nnnnnn", ".###"]); }
                    art.layer(5, 10, &["ttaaaaAA", ".....aA#", ".....z#"]);
                }
                Back => {
                    if d.hat == Hat::Knit { art.layer(3, 3, &["nnnnqqnnnn"]); }
                    art.layer(4, 10, &["ttaaaaAA", ".qwppwq", "...pp"]);
                }
            }
        }
        Duty::Ice => {
            // A low, asymmetric beret. The pin echoes the crystal on the back.
            art.0[..4].fill([b'.'; 16]);
            art.layer(
                0,
                0,
                &[
                    "......######....",
                    "...###ZZzZzz##..",
                    "..#yZZZzzzzzTT#.",
                    "..#zTTnnnnnnTTT#",
                    "...nnnnnnnnn###.",
                ],
            );
            match facing {
                Front => {
                    art.layer(9, 1, &[".m", "mwm", ".m"]);
                    art.layer(4, 10, &["zmmqqm", "..Tmm", "...q"]);
                }
                Profile => {
                    art.layer(3, 1, &[".m", "mwm", ".m"]);
                    art.layer(5, 10, &["mqqm", "mT"]);
                }
                Back => art.layer(6, 10, &[".mq", "mwwm", ".qm"]),
            }
        }
        Duty::Works => {
            // Hardhat ribs, reflective tape and a crossed survey vest.
            match facing {
                Front => {
                    art.layer(4, 1, &[".t.aa.t", ".a.gg.a", "zznwwnzz"]);
                    art.layer(4, 10, &[".t....a", ".w....q", "aawwwqAA"]);
                }
                Profile => {
                    art.layer(2, 1, &["...t", "...a", "nwwnzzzzzzT"]);
                    art.layer(5, 10, &["t....a", "w....q", "a....A"]);
                }
                Back => {
                    art.layer(3, 3, &["ZzzzzzzzTT"]);
                    art.layer(4, 10, &["tw....qA", "..twwA", "aawwwqAA"]);
                }
            }
        }
    }
}

// Keep the shoulders at row ten. Cover the resting fist with the sleeve
// before drawing its new position. A back view sees the opposite elbow.
pub(super) fn gesture(art: &mut Canvas, d: &Design, facing: Facing, phase: u8) {
    let Some(duty) = Duty::for_design(d) else {
        return;
    };
    let inset = if d.width >= 1.075 { 1 } else { 2 };
    let both = matches!(duty, Duty::Ranger | Duty::Works | Duty::Patrol);
    if facing == Facing::Profile {
        art.layer(6, 11, &["#vcC", "#cc#"]);
    } else {
        if both || facing == Facing::Front {
            art.layer(inset, 11, &["#vcc", "#ccC", ".##"]);
        }
        if both || facing == Facing::Back {
            art.layer(12 - inset, 11, &["vcc#", "ccC#", ".##"]);
        }
    }
    match duty {
        Duty::City => radio(art, facing, phase),
        Duty::Patrol => notebook(art, facing, phase),
        Duty::Ranger => binoculars(art, facing, phase),
        Duty::Lake => shade_eyes(art, facing, phase),
        Duty::Harbor => signal_flag(art, facing, phase),
        Duty::Rail => watch(art, facing, phase),
        Duty::Trail => thermos(art, facing, phase),
        Duty::Ice => scanner(art, facing, phase),
        Duty::Works => blueprint(art, facing, phase),
    }
}

fn radio(art: &mut Canvas, facing: Facing, phase: u8) {
    let x = match facing {
        Facing::Front => 2,
        Facing::Profile => 1,
        Facing::Back => 11,
    };
    let y = if phase == 0 { 7 } else { 5 };
    art.layer(x, y, &[".#", ".#", "#nqn#", "#nmn#", "#lsS#", ".#cc#"]);
    if phase != 0 {
        art.layer(x + 1, 11, &["#vc#", ".##"]);
    }
    if phase == 2 {
        art.layer(x + 3, y + 2, &["p", "g"]);
    }
    if facing == Facing::Profile {
        art.layer(4, 10, &[".vc", "vcCc", "cCC#"]);
    }
}

fn notebook(art: &mut Canvas, facing: Facing, phase: u8) {
    let y = if phase == 0 { 10 } else { 9 };
    if facing == Facing::Back {
        art.layer(1, y, &[".##", "#wq#", "#sc#", ".cC"]);
        art.layer(12, y, &["..g", ".e", "sc#", "Cc#"]);
        if phase == 2 {
            art.layer(13, y, &["g", "e"]);
        }
        return;
    }
    let x = if facing == Facing::Profile { 1 } else { 4 };
    art.layer(x, y, &[".#####", ".#wwwq#", ".#wqwq#", "ls#qqsS#", ".######"]);
    if phase == 2 {
        art.layer(x + 2, y, &["..g", ".e", "n"]);
    } else {
        art.layer(x + 4, y, &["..g", ".e", "n"]);
    }
}

fn binoculars(art: &mut Canvas, facing: Facing, phase: u8) {
    let y = match phase {
        0 => 10,
        1 => 8,
        _ => 6,
    };
    match facing {
        Facing::Front => {
            art.layer(2, y, &["..###..###", ".#wmn##wmn#", "#smnnnnmnnS#", ".#cc#..#cC#"]);
        }
        Facing::Profile => {
            art.layer(0, y, &[".#####", "#mnnnq#", "#mnlss#", ".##vcC#"]);
            art.layer(5, 10, &["cvc", "CcC"]);
        }
        Facing::Back => art.layer(1, y, &[".n#........#n", "#sn........ns#", ".vc........cC"]),
    }
    if y == 6 {
        if facing == Facing::Profile {
            art.layer(4, 9, &["vcC#", "#cC#"]);
        } else {
            art.layer(2, 9, &["#vcc....vcc#", ".ccC....ccC"]);
        }
    }
}

fn shade_eyes(art: &mut Canvas, facing: Facing, phase: u8) {
    // Sweep the palm up to the brim to look across the water.
    let y = match phase {
        0 => 8,
        1 => 6,
        _ => 5,
    };
    if facing == Facing::Back {
        art.layer(11, y, &[".##", ".ls#", ".sS#", ".#z#", "ccC#"]);
    } else {
        let x = if facing == Facing::Profile { 0 } else { 1 };
        art.layer(x, y, &[".##lls", "#lsS#", "#sa#", ".cc#", ".#C#"]);
    }
    if y < 8 {
        match facing {
            Facing::Front => art.layer(1, 9, &["#vc#", "#ccC", ".#CC"]),
            Facing::Back => art.layer(11, 9, &["vcc#", "ccC#", "CC#"]),
            Facing::Profile => art.layer(1, 9, &["#vc#", ".#ccC#", "..#ccC#"]),
        }
    }
}

fn signal_flag(art: &mut Canvas, facing: Facing, phase: u8) {
    let back = facing == Facing::Back;
    let x = if back { 11 } else { 0 };
    let y = if phase == 0 { 6 } else { 3 };
    let pennant = match (back, phase) {
        (true, 2) => ["epppw", "ewwwp", "eppp", "e"],
        (true, _) => ["epw", "epwp", "epwpp", "e..pp"],
        (false, 2) => ["wpppe", "pwwwe", ".pppe", "....e"],
        (false, _) => ["..wpe", ".pwpe", "ppwpe", "pp..e"],
    };
    art.layer(x, y, &pennant);
    let pole = if back { 11 } else { 4 };
    for row in y + 4..10 {
        art.0[row][pole] = b'e';
    }
    art.layer(pole - 1, 10, &["#ls#", "#se#", ".e"]);
}

fn watch(art: &mut Canvas, facing: Facing, phase: u8) {
    let x = match facing {
        Facing::Front => 2,
        Facing::Profile => 1,
        Facing::Back => 11,
    };
    let y = if phase == 0 { 10 } else { 8 };
    art.layer(x, y, &[".ggg", "gwwwg", "gwnwg", "#lgs#", ".#cC"]);
    if phase == 2 {
        art.layer(x + 2, y, &[".w", "n"]);
    }
    if facing != Facing::Back {
        art.layer(x + 4, 11, &["..g", "gg"]);
    }
}

fn thermos(art: &mut Canvas, facing: Facing, phase: u8) {
    let x = match facing {
        Facing::Front => 4,
        Facing::Profile => 1,
        Facing::Back => 11,
    };
    let y = if phase == 0 { 10 } else { 9 };
    art.layer(x, y, &[".wwq", "#ppp#", "#lst#", ".#cc#"]);
    if facing == Facing::Profile {
        art.layer(5, 11, &["vcC", "cC#"]);
    }
    if phase == 2 {
        let steam = if facing == Facing::Back { 14 } else { x - 1 };
        art.layer(steam, 5, &[".q", "w", ".q", ".w"]);
    }
}

fn scanner(art: &mut Canvas, facing: Facing, phase: u8) {
    let x = if facing == Facing::Back { 11 } else { 1 };
    let y = if phase == 0 { 9 } else { 7 };
    art.layer(x, y, &[".###", "#nmn#", "#mmm#", "#nnn#", "ls#sS"]);
    if phase == 2 {
        art.layer(x + 1, y + 1, &["www", "nnn"]);
    }
    if facing == Facing::Profile {
        art.layer(5, 11, &["vcC", "cC#"]);
    }
}

fn blueprint(art: &mut Canvas, facing: Facing, phase: u8) {
    let y = if phase == 0 { 10 } else { 9 };
    if facing == Facing::Back {
        let x = usize::from(phase != 2);
        art.layer(x, y, &[".##", "#wm", "#ms", ".#c"]);
        art.layer(13 - x, y, &["##", "mw#", "sm#", "c#"]);
    } else {
        let x = if facing == Facing::Profile { 0 } else { 3 };
        if phase == 2 {
            art.layer(x, y, &[".##.##.##", "#wmwmmwmw#", "#mmnwmnmq#", "lswwmmwwsS", ".########"]);
        } else {
            art.layer(x + 2, y, &[".####", "#wmwm#", "#mmnq#", "lsmwsS", ".####"]);
        }
    }
}
