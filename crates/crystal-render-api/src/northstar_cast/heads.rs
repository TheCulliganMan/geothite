//! The crown ends at row three so brims and headbands can sit over the
//! bangs without covering either eye.

use super::{Canvas, Design, Facing, Hair, Hat, Mark};

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing) {
    let hair = match design.source {
        "mn_portrait_ice_enforcer" => Hair::Crop,
        _ => design.hair,
    };
    if matches!(design.hat, Hat::None | Hat::Goggles | Hat::Band) {
        crown(canvas, hair, facing);
    }
    locks(canvas, hair, facing);
    if facing == Facing::Front {
        fringe(canvas, hair);
    }
    headwear(canvas, design, facing);
    signature(canvas, design, facing);
    if facing != Facing::Back {
        face(canvas, design, facing);
    }
}

fn signature(canvas: &mut Canvas, design: &Design, facing: Facing) {
    use Facing::{Back, Front, Profile};

    match (design.source, facing) {
        // Cole wears his short curls uncovered at the fair.
        ("mn_portrait_juggler", _) => canvas.layer(
            0,
            0,
            &[
                ".....##.###.....",
                "...##ih#ihh##...",
                "..#iihihhhhih#..",
                "..##hhHHhhhHH#..",
                "...HhH....HHH...",
            ],
        ),
        // Varel's swept bob and the lock that curls around her ear.
        ("mn_leader_varel", Front) => {
            canvas.layer(2, 1, &["...iij", ".ijjh", "ihhiH", "hiH", "iH", "hS", "H"]);
            canvas.layer(11, 4, &["hih#", ".ih#", ".hH#", ".hH#", "#H#"]);
        }
        ("mn_leader_varel", Back) => canvas.layer(4, 4, &["iihhhHHh", "hhhiHHhi", "ihHHHhiH"]),
        ("mn_leader_torven", Front | Back) => {
            canvas.layer(4, 1, &["..qwwq", ".wqwwq", ".wqwwq", "wwwwwwqq"]);
        }
        ("mn_leader_avrin", Front) => canvas.layer(10, 0, &[".###", "#jih#", "#ihH#", ".#a#"]),
        ("mn_leader_avrin", Profile | Back) => {
            canvas.layer(3, 0, &[".###", "#jih#", "#ihH#", ".#a#"]);
        }
        ("mn_leader_brannic", Front) => {
            canvas.layer(2, 3, &[".ij......ih", "#jh......ih#", "#h........H#"]);
        }
        ("mn_leader_sivren", Front | Profile) => {
            canvas.layer(11, 2, &[".tA", "taA", ".A"]);
        }
        ("mn_leader_sivren", Back) => canvas.layer(6, 4, &["taAa", "A..A"]),
        ("mn_leader_norek", Front) => {
            canvas.layer(3, 3, &["qnnnggnnnq", "gggggggggg", "#nnnnnnnn#"]);
        }
        ("mn_elite_fern", Front) => canvas.layer(7, 1, &["iH", "iH", "hi", "ss"]),
        ("mn_elite_halden", Front | Profile) => {
            canvas.layer(4, 2, &["jjihhi", "ihHHhij", "HssHhi"]);
        }
        ("mn_rival_reed", Front | Profile) => {
            canvas.layer(4, 1, &[".i...ih", "ijjhiihH", "ihihhhH", "hHHihH", "H..H"]);
        }
        ("mn_resident_mom", Front) => {
            canvas.layer(10, 2, &[".ta", "tga", ".A"]);
            canvas.layer(4, 3, &["ijhhhi", "hHihH", "H.H"]);
        }
        ("mn_resident_mom", Back | Profile) => canvas.layer(4, 2, &[".ta", "tga", ".A"]),
        ("mn_resident_teacher", Front | Profile) => {
            // A pair of gilt pins through a high bun.
            canvas.layer(8, 0, &["...#g", "..gh", ".ghH", "iH"]);
            canvas.layer(3, 3, &["ijhh", "iHH", "h"]);
        }
        ("mn_resident_clerk", Front | Profile) => {
            canvas.layer(3, 1, &["..ihH", ".ijhhH", "ihhHiih", "hHH...H"]);
        }
        ("mn_resident_cooltrainer_m", Front | Profile) => {
            canvas.layer(4, 1, &["..hiH..ij#", ".hjhH.iih#", "ijhhHihH", "hH.hHH"]);
        }
        ("mn_resident_youngster", Front) => canvas.layer(6, 1, &[".ww", "wggw", ".zz"]),
        ("mn_resident_youngster", Profile) => canvas.layer(3, 2, &[".ww", "wgg"]),
        ("mn_resident_lass", Back | Front) => {
            canvas.layer(1, 5, &[".ti........it", "#ag........ga#", ".A..........A"]);
        }
        ("mn_resident_granny", Back | Profile) => {
            canvas.layer(5, 1, &["..ji", ".iHih", "hhHhhH", ".aatta"]);
        }
        ("mn_resident_kimono_girl", Front | Profile) => {
            canvas.layer(9, 1, &[".t.a", "atgtg", ".a.t", "...z"]);
        }
        _ => {}
    }
}

fn crown(canvas: &mut Canvas, hair: Hair, facing: Facing) {
    let rows = match hair {
        Hair::Bob => [
            ".....######.....",
            "...##ihhhih##...",
            "..#ijjhhiiihH#..",
            "..#ihhihhhihH#..",
        ],
        Hair::Crop => [
            ".....#..##......",
            "....#h##hh##....",
            "...#ijiihhih#...",
            "..#iihhhhhhhH#..",
        ],
        Hair::Wave => [
            "......#####.....",
            "...###iihhh##...",
            "..#iijhhHiihh#..",
            ".#jhhhiHhhihHh#.",
        ],
        Hair::Fringe => [
            ".....######.....",
            "....#llssss#....",
            "...#lwllsssS#...",
            "..#illlssssSh#..",
        ],
        Hair::Windswept => [
            "......##..#..##.",
            "....##ih##h##h#.",
            "..##ijhhhihih#..",
            ".#ijhhhiihhhhH##",
        ],
        Hair::Pony if facing == Facing::Back => [
            ".....######.....",
            "...##iihhih##...",
            "..#ijhhhHhihH#..",
            "..#ihhhHHhhhH#..",
        ],
        Hair::Pony => [
            ".....######.....",
            "...##iihhhH###..",
            "..#ijhhHiihhaH#.",
            "..#iihhhiihh#ih#",
        ],
        Hair::Mane => [
            ".....###.##.....",
            "...##iih#hh##...",
            "..#ijhhHhiiih#..",
            ".#jihiHihhhihH#.",
        ],
        Hair::Braids => [
            ".....######.....",
            "...##iihHih##...",
            "..#iijhHhiihH#..",
            "..#ijhhHhhihH#..",
        ],
        Hair::Hawk if facing == Facing::Profile => [
            "...##.###.##....",
            "...#h#ijh#ih###.",
            "..#ijhhhihhhih#.",
            "..#hihhhHHHhh#..",
        ],
        Hair::Hawk => [
            ".......##.#.....",
            "......#ijh#.....",
            "....##jihi##....",
            "...#hHihhhHh#...",
        ],
        Hair::Bun if facing == Facing::Profile => [
            ".....######.....",
            "....#iihhhh#....",
            "...#ijhhhiih##..",
            "..#ijiiihhhhah#.",
        ],
        Hair::Bun => [
            "......####......",
            ".....#ijhh#.....",
            ".....#hhaA#.....",
            "...##ijhHiih#...",
        ],
        Hair::Shag => [
            "....#..###......",
            "...#h##ihh###...",
            "..#jihhhiihih#..",
            ".#hhijhhhihhhH#.",
        ],
        Hair::Puffs if facing == Facing::Profile => [
            ".....######.###.",
            "...##iihhhH#iih#",
            "..#ijhhhiha#jhH#",
            "..#iihhhiha#hhH#",
        ],
        Hair::Puffs => [
            ".###.######.###.",
            "#ijh#ijhhih#iih#",
            "#ihHaiihhihaHhh#",
            "#hhHaiihhhhaHhH#",
        ],
    };
    canvas.layer(0, 0, &rows);
}

// The front view opens a window in the back silhouette. Side views have
// their own ears, parting and nape, with the nose projecting to the left.
fn locks(canvas: &mut Canvas, hair: Hair, facing: Facing) {
    let side = facing == Facing::Profile;
    let rows = match (hair, side) {
        (Hair::Bob, false) => [
            "..#ihhiihhhhH#..",
            "..#hhhhihhhhH#..",
            "..#ihhhhhhhhH#..",
            "..#ihhhhhhhhH#..",
            ".#ihhhhhhhhhhH#.",
            "..#HHHHHHHHHH#..",
        ],
        (Hair::Bob, true) => [
            "..#ihhiihhhhH#..",
            "..#hHsshhihhH#..",
            "...#lssHhihhH#..",
            "..#llssHhhhhH#..",
            "...#llssHhhhhH#.",
            "....#sss#HHHH#..",
        ],
        (Hair::Crop, false) => [
            "..#hhhihhihhH#..",
            "..#HhhhhhhhhH#..",
            "..#shhHhhHHHs#..",
            "..#sSHHHHHHSs#..",
            "...#HHHHHHHH#...",
            "....##HSSH##....",
        ],
        (Hair::Crop, true) => [
            "..#hhhihhhihH#..",
            "..#hSssHhhhhH#..",
            "...#lssHhlsHH#..",
            "..#llsssSsSHH#..",
            "...#lssssHHH#...",
            "....#sssS###....",
        ],
        (Hair::Wave, false) => [
            ".#ihiHhhhiihhH#.",
            "..#hhhiHhhhhhH#.",
            ".#ihHhhhHHiih#..",
            ".#hHhHhhhhhHhH#.",
            "..#HHhhHhHHHH#..",
            "...##H#HH#H##...",
        ],
        (Hair::Wave, true) => [
            ".#iiHhhhiihhhH#.",
            "..#hhssHhhiihH#.",
            "..#HlssHhlsHh#..",
            "..#llssHsSShhH#.",
            "...#llssSHHhH#..",
            "....#sssS#H##...",
        ],
        (Hair::Fringe, false) => [
            "..#ihhsssshhH#..",
            "..#hihhhhhhhH#..",
            "..#shhhihhhhS#..",
            "..#sSHhhhhHSs#..",
            "...#HHHHHHHH#...",
            "....##HSSH##....",
        ],
        (Hair::Fringe, true) => [
            "..#llsssshiih#..",
            "...#lssshhhhH#..",
            "...#lssHhlsHH#..",
            "..#llssSsSSHh#..",
            "...#lssssHHH#...",
            "....#sssS###....",
        ],
        (Hair::Windswept, false) => [
            "#ihhiihhHiihhHH#",
            ".#hhhHhiihhhH##.",
            "..#ihhhHhHHhhH#.",
            ".#hHHhHhhhHHH#..",
            "..#HHhhHHhHHHh#.",
            "...##H#HH#H###..",
        ],
        (Hair::Windswept, true) => [
            "#ihhiihhHiihhHH#",
            ".#hhHssihhhHH##.",
            "..#hlssHhlsHhH#.",
            "..#llssHsSSHH#..",
            "...#llsssHHHHh#.",
            "....#sssS#H###..",
        ],
        (Hair::Pony, false) if facing == Facing::Back => [
            "..#ihH#taa#hH#..",
            "..#hh#ijhhh#H#..",
            "..#Hh#ihhHh#H#..",
            "...#H#ihhhH#H#..",
            "....##hhhH#HH#..",
            ".....#HhhH###...",
        ],
        (Hair::Pony, false) => [
            "..#ihhiHhiih#ah#",
            ".#ihHhhHhhhH#ih#",
            ".#hhHhhhhhhh#ih#",
            "..#hHhhhhhhH#hH#",
            "..#HHHHHHHHH#H#.",
            "...##H#HH#H###..",
        ],
        (Hair::Pony, true) => [
            "..#ihhiHhiha#ih#",
            "..#hHsshhihH#ih#",
            "...#lssHhlsH#hh#",
            "..#llssHsSSH#hH#",
            "...#llssSHHH#H#.",
            "....#sssS###.#..",
        ],
        (Hair::Mane, false) => [
            ".#ihihhhHhiihH#.",
            ".#ihhhhihhhhhH#.",
            "#ihHihhhHhhHhhH#",
            "#ihhhhhhhhhhHhH#",
            ".#hhHihhHhihhH#.",
            ".#ihhhhhhhhHhH#.",
        ],
        (Hair::Mane, true) => [
            ".#ihhiihhhihhH#.",
            ".#hhHsshhihhhH#.",
            "..#ilssHhhihhhH#",
            "..#llssHhhhhHhH#",
            "...#llssHhihhH#.",
            "....#sssHhhHhH#.",
        ],
        (Hair::Braids, false) => [
            "..#hhhiHhiihH#..",
            ".#hhHhhHhhhHhH#.",
            ".#ihHhhHhhhHhH#.",
            "..#hHHHHHHHHh#..",
            ".#ih#HHHHHH#hH#.",
            ".#hi##HSSH##hh#.",
        ],
        (Hair::Braids, true) => [
            "..#ihhhihhhhH#..",
            "..#hHssHhhihH#..",
            "...#lssHhlsHH#..",
            "..#llssHsShHh#..",
            "...#llssS#ihH#..",
            "...##sssS#hi#...",
        ],
        (Hair::Hawk, false) => [
            "..#hHHhihhHHh#..",
            "..#HH#hhhH#HH#..",
            "..#sH#ihhH#Hs#..",
            "..#sSH#hh#HSs#..",
            "...#HH#hH#HH#...",
            "...####H#####...",
        ],
        (Hair::Hawk, true) => [
            "..#ihhHHHHhiih#.",
            "...#lssHHHHhhH#.",
            "...#lssHslsHhH#.",
            "..#llssSsSS#h#..",
            "...#llsssSHHh#..",
            "....#sssS###H#..",
        ],
        (Hair::Bun, false) => [
            "..#ihhihhiihH#..",
            "..#hhihhHhhhH#..",
            "..#shhhhhhhHs#..",
            "..#sSHHHHHHSs#..",
            "...#HHhhhhHH#...",
            "....##HSSH##....",
        ],
        (Hair::Bun, true) => [
            "..#ihhhhhihHaiH#",
            "..#hHsshhhHa#hH#",
            "...#lssHhls#hhH#",
            "..#llssHsSSH###.",
            "...#llsssHHH#...",
            "....#sssS###....",
        ],
        (Hair::Shag, false) => [
            ".#ihhihhhhHhhH#.",
            "..#hhhihhihhh#..",
            ".#ihHhhHhhHhHh#.",
            "..#HHhhHhhHHH#..",
            "..#hHHHHHHHHh#..",
            "...###H##H###...",
        ],
        (Hair::Shag, true) => [
            ".#ihhihhhhHhhH#.",
            "..#hHsshhihhh#..",
            "..#HlssHhlsHhh#.",
            "..#llssHsSSHH#..",
            "...#llssSHHHh#..",
            "....#sssS#H##...",
        ],
        (Hair::Puffs, false) => [
            ".##HhhihhihhH##.",
            "..#ihhhHhhhih#..",
            "..#hHhhHhhhHh#..",
            "..#hHhhhHhhHh#..",
            "...#HHHHHHHH#...",
            "....##HSSH##....",
        ],
        (Hair::Puffs, true) => [
            "..#ihhihhhH#HH#.",
            "..#hHsshhihh##..",
            "...#lssHhlsHH#..",
            "..#llssHsSSHH#..",
            "...#llsssHHH#...",
            "....#sssS###....",
        ],
    };
    canvas.layer(0, 4, &rows);
    if side {
        canvas.layer(4, 9, &["##ssS#"]);
    }
    match (hair, facing) {
        (Hair::Mane, Facing::Back) => canvas.layer(2, 10, &["#HhHHhhHHhH#", ".##..##..##"]),
        (Hair::Mane, Facing::Profile) => canvas.layer(8, 10, &["#HhhH#", ".###"]),
        (Hair::Mane, Facing::Front) => canvas.layer(2, 10, &["#H#......#H#", ".#........#"]),
        (Hair::Braids, Facing::Profile) => canvas.layer(9, 10, &["#ta#", ".#H#"]),
        (Hair::Braids, _) => canvas.layer(2, 10, &["#ta#....#ta#", "#H#......#H#"]),
        _ => (),
    }
}

fn fringe(canvas: &mut Canvas, hair: Hair) {
    let [forelock, temples] = match hair {
        Hair::Bob => ["hhhHhihi", "HssHsssh"],
        Hair::Crop => ["HSsSssSH", "SllssssS"],
        Hair::Wave => ["hihHhhhi", "HHssHssh"],
        Hair::Fringe => ["lsssssss", "SllssssS"],
        Hair::Windswept => ["hhhhiHhi", "HshHHssH"],
        Hair::Pony => ["ihhHhiih", "HssHhssH"],
        Hair::Mane => ["ihHssHih", "hHssssHh"],
        Hair::Braids => ["hhHssHhh", "HSssssSH"],
        Hair::Hawk => ["HSihhHSH", "SlsHsssS"],
        Hair::Bun => ["hiHshiih", "HsssHssH"],
        Hair::Shag => ["hihhhiih", "HhshHshH"],
        Hair::Puffs => ["hhhiihhh", "HshsshsH"],
    };
    canvas.layer(
        4,
        4,
        &[
            forelock, temples, "lssssssl", "lssssssl", "sllsslls", "##S##S##",
        ],
    );
}

// The brim is drawn with the cap, so the backward cap can turn as a unit.
fn headwear(canvas: &mut Canvas, design: &Design, facing: Facing) {
    let side = facing == Facing::Profile;
    let front = facing == Facing::Front;
    let rows = match design.hat {
        Hat::None if design.mark == Mark::Spark => {
            // Avrin's violet streak sweeps back over the temple.
            let x = if front { 3 } else { 10 };
            canvas.layer(x, 2, &[".vc", "vc", "c"]);
            None
        }
        // The Juggler's hat belongs only to his 3D model.
        Hat::None | Hat::Goggles | Hat::Turban => None,
        Hat::Hardhat if side && design.mark != Mark::Lamp => Some([
            ".....######.....",
            "...##taaaaa##...",
            "..#wwwwwwwwqq#..",
            ".#wwwwwwwwwqq#..",
            "#qqqqqqqqqqqn#..",
        ]),
        Hat::Hardhat if design.mark == Mark::Lamp => Some([
            ".....######.....",
            "...##vvcccc##...",
            "..#vvcCccCccC#..",
            ".#vcccCccCcccC#.",
            ".#cCCCCCCCCCCC#.",
        ]),
        Hat::Hardhat => Some([
            ".....######.....",
            "...##wwaaww##...",
            "..#wwwwaawwqq#..",
            ".#wwwwwaawwwqq#.",
            ".#qqqqqqqqqqqn#.",
        ]),
        Hat::Visor | Hat::Sailor => {
            peaked_cap(canvas, design, facing);
            None
        }
        Hat::Hood => {
            hood(canvas, facing);
            None
        }
        Hat::Band => {
            if design.mark == Mark::Wrap {
                canvas.layer(2, 3, &["#wwwwwwwwwq#", ".qqq"]);
            } else {
                canvas.layer(2, 3, &["#ttaaaaaaaA#", ".AAA"]);
            }
            if !front && design.hair != Hair::Pony {
                if design.mark == Mark::Wrap {
                    canvas.layer(11, 3, &["qw##", "#wwq#", ".#q#", "..#"]);
                } else {
                    canvas.layer(11, 3, &["ta##", "#ata#", ".#A#", "..#"]);
                }
            }
            None
        }
        Hat::Straw => Some([
            ".....######.....",
            "...##wkgkgk##...",
            "..#kgkgkgkgge#..",
            ".#nnnnnnnnnnnp#.",
            "#ykkggkggkgggee#",
        ]),
        Hat::Cap | Hat::Backcap => {
            baseball_cap(canvas, facing, design.hat == Hat::Backcap);
            None
        }
        Hat::Alpine => Some([
            ".....###.##..##.",
            "....#www#ww##a#.",
            "...#wwwwwqq#a#..",
            "..#ccccccccCC#..",
            ".#wwwwwwwwwwqq#.",
        ]),
        Hat::Bucket => Some([
            ".....######.....",
            "...##yZzZzz##...",
            "...#ZzZzzTzT#...",
            "..#nnnnnngppn#..",
            ".#yZZzzzzzzTTT#.",
        ]),
        Hat::Swim => Some([
            ".....######.....",
            "...##vvcccc##...",
            "..#vvcccccccC#..",
            "..#vccccccccC#..",
            "..#ccccccccCC#..",
        ]),
        Hat::Top => Some([
            "...##########...",
            "...#vccccccC#...",
            "...#vccccccC#...",
            "...#gggggggg#...",
            ".#vvccccccccCC#.",
        ]),
        Hat::Knit => Some([
            "......#wt#......",
            "....##vaaA##....",
            "...#vcvccCcC#...",
            "..#taawawaaAA#..",
            "..#yZzZzZzTTT#..",
        ]),
        Hat::Cycle if side => Some([
            ".....#######....",
            "...##ttaaaaC##..",
            "..#vvnccnccccc#.",
            ".#vcnccnccccCC#.",
            "#vcCCCCCCCnnn#..",
        ]),
        Hat::Cycle => Some([
            ".....######.....",
            "...##vvaacc##...",
            "..#vvncaacncC#..",
            "..#vncctacCnC#..",
            "..#CCCCCCCCCC#..",
        ]),
        Hat::Nurse => Some([
            "....########....",
            "...#wwwwwwww#...",
            "...#wwwwwwwq#...",
            "..#h#wwwwwq#h#..",
            "..#hi######hH#..",
        ]),
    };
    if let Some(rows) = rows {
        canvas.layer(0, 0, &rows);
    }
    match design.hat {
        Hat::Hardhat if design.mark == Mark::Lamp && front => {
            canvas.layer(6, 1, &[".##", "#ww#", "#gg#", ".##"]);
        }
        Hat::Hardhat if design.mark == Mark::Lamp && side => {
            canvas.layer(1, 1, &[".##", "#w#", "#g#", ".##"]);
        }
        Hat::Bucket => canvas.layer(0, 5, &["#TTT########TTT#"]),
        Hat::Straw => canvas.layer(0, 5, &[".##############."]),
        Hat::Nurse if front => canvas.layer(6, 1, &[".a", "aaa", ".a"]),
        Hat::Nurse if side => canvas.layer(4, 1, &[".a", "aaa", ".a"]),
        Hat::Cycle if side => canvas.layer(7, 5, &["n..n", "n.n", ".n"]),
        _ => (),
    }
    if design.hat == Hat::Goggles || design.mark == Mark::Goggles {
        match facing {
            Facing::Front => canvas.layer(2, 2, &[".####..####", "n#wm####wm#n", ".#mm#..#mm#"]),
            Facing::Profile => canvas.layer(1, 2, &[".###", "#wm#nnnnnnnn", "#mm#"]),
            Facing::Back => canvas.layer(2, 3, &["#nnnnqqnnnn#"]),
        }
    }
}

fn baseball_cap(canvas: &mut Canvas, facing: Facing, reversed: bool) {
    let rows = match (facing, reversed) {
        (Facing::Front, false) | (Facing::Back, true) => [
            "......####......",
            "....##vaac##....",
            "...#vvzaazcc#...",
            "..#vcczaazccC#..",
            "..#ttaaaaaaAA#..",
        ],
        (Facing::Back, false) | (Facing::Front, true) => [
            "......####......",
            "....##vaac##....",
            "...#vvcccccc#...",
            "..#vcc####ccC#..",
            "..#ccaahhaaCC#..",
        ],
        (Facing::Profile, false) => [
            "......####......",
            "....##vaac##....",
            "...#avvccccc#...",
            "..#azvccccccC#..",
            "#ttaaaaACCCCH#..",
        ],
        (Facing::Profile, true) => [
            "......####......",
            "....##vaac##....",
            "...#vvcccccc#...",
            "..#vvcccccccC#..",
            "..#hhazCCCaaaaA#",
        ],
    };
    canvas.layer(0, 0, &rows);
    match (facing, reversed) {
        (Facing::Front, false) | (Facing::Back, true) => canvas.layer(4, 5, &["HHHHHHHH"]),
        (Facing::Profile, false) => canvas.layer(1, 5, &["####"]),
        (Facing::Profile, true) => canvas.layer(12, 5, &["###"]),
        _ => (),
    }
}

fn peaked_cap(canvas: &mut Canvas, design: &Design, facing: Facing) {
    let sailor = design.hat == Hat::Sailor;
    let rows = if sailor {
        [
            "....########....",
            "..##qqnnnnnn##..",
            ".#qnnnnnnnnnnn#.",
            "..#nnnnnnnnnn#..",
            "..#ggnnnnnngg#..",
        ]
    } else {
        [
            "....########....",
            "..##vvcccccc##..",
            ".#vvccccccccCC#.",
            "..#vccccccccC#..",
            "..#gnnnnnnnng#..",
        ]
    };
    canvas.layer(0, 0, &rows);
    let anchor = sailor || design.mark == Mark::Beard;
    if anchor {
        canvas.layer(3, 4, &["gggggggggg"]);
    }
    if design.source == "mn_portrait_ice_agent" {
        canvas.layer(3, 4, &["wwwwwwwwww"]);
    }
    match facing {
        Facing::Front => {
            if anchor {
                canvas.layer(6, 1, &[".g", "ggg", ".g"]);
            } else {
                canvas.layer(7, 1, &["gg", "ga", ".g"]);
            }
            canvas.layer(4, 5, &["#nnnnnn#"]);
        }
        Facing::Profile => canvas.layer(0, 4, &["#qnnnn#", ".####"]),
        Facing::Back => (),
    }
}

fn hood(canvas: &mut Canvas, facing: Facing) {
    let rows = match facing {
        Facing::Front => [
            "......####......",
            "....##vvcc##....",
            "...#vvgaggcC#...",
            "..#vgghhhhggC#..",
            "..#ghhiHihhHg#..",
            ".#vgHssHhssHgC#.",
            ".#vgssssssssgC#.",
            ".#vgssssssssgC#.",
            ".#cgSssssssSgC#.",
            ".#Ccg##ss##gCC#.",
        ],
        Facing::Profile => [
            "......####......",
            "....##vvcc##....",
            "...#vgvccccc#...",
            "..#vghvcccccC#..",
            ".#vghHgvccccCC#.",
            ".#gHsssgvcccCC#.",
            ".#glsssgccccCC#.",
            "..#llsssgcccCC#.",
            "...#llssgcccCC#.",
            "....#sssgccCCC#.",
        ],
        Facing::Back => [
            "......####......",
            "....##vvcc##....",
            "...#vvvccccc#...",
            "..#vvvccccccC#..",
            "..#vvcccccccC#..",
            ".#vvccccccccCC#.",
            ".#vcccccccccCC#.",
            ".#cccccccccCCC#.",
            ".#ccCCccccCCCC#.",
            ".#CCCCCCCCCCCC#.",
        ],
    };
    canvas.layer(0, 0, &rows);
}

fn face(canvas: &mut Canvas, design: &Design, facing: Facing) {
    let side = facing == Facing::Profile;
    // Keep the gaze towards the left edge on every profile. The opposing
    // diagonals on the front view distinguish a grin from a lowered brow.
    let (front, profile) = match design.source {
        "mn_duty_lake_a" | "mn_local_runner" | "mn_local_fairgoer" | "mn_local_baker" => {
            ([".ff..ff.", ".w#ll#w.", "bm#ww#mb"], [".ff.", ".#wl", "w#mb"])
        }
        "mn_duty_city_b" | "mn_duty_rail_a" | "mn_local_painter" | "mn_local_innkeeper" => {
            ([".f....f.", "fw#ls#wf", "be#ll#eb"], [".f..", "f#w.", "l#eb"])
        }
        "mn_duty_patrol_b" | "mn_duty_ice_c" | "mn_local_millwright" => {
            (["fff..fff", "Sw#..#wS", ".n#ll#n."], ["fff.", ".#ws", "l#nS"])
        }
        "mn_duty_trail_b" | "mn_local_gardener" | "mn_local_camper" | "mn_local_nature_kid" => {
            ([".ff..ff.", ".w#..#w.", "bS#ll#Sb"], [".ff.", ".#w.", "l#Sb"])
        }
        "mn_resident_nurse" | "mn_resident_twin" => {
            ([".##..##.", "#......#", "bllwwllb"], [".##.", "#..s", "wslb"])
        }
        "mn_resident_mom"
        | "mn_resident_receptionist"
        | "mn_resident_clerk"
        | "mn_portrait_juggler" => {
            ([".ff..ff.", ".w#..#w.", "be#ww#eb"], [".ff.", ".#w.", "w#eb"])
        }
        "mn_leader_varel" | "mn_leader_sivren" | "mn_elite_fern" => {
            ([".ff..ff.", ".w#ls#w.", "bm#ls#mb"], [".ff.", ".#w.", "l#mb"])
        }
        "mn_leader_norek" => {
            ([".qq..qq.", "Sw#ls#wS", ".s#ss#s."], [".qq.", ".#ws", "S#ss"])
        }
        "mn_elite_halden" | "mn_leader_brannic" => {
            (["fff..fff", "Sw#ls#wS", ".n#ss#n."], ["fff.", ".#wS", "S#nS"])
        }
        "mn_elite_veil" => {
            ([".TT..TT.", "qw#..#wq", ".z#ls#z."], [".TT.", ".#wq", ".#z."])
        }
        "mn_leader_orlis" => {
            ([".hh..hh.", "Sw#ls#wS", ".ebllbe."], [".hh.", ".#w.", "lSeb"])
        }
        "mn_leader_torven" | "mn_resident_fishing_guru" => {
            ([".hh..hh.", "Sw#ls#wS", ".e#ll#e."], [".hh.", ".#w.", "l#e."])
        }
        "mn_elite_flint" => {
            (["ff....ff", "S#lss#wS", ".eSllSe."], ["ff..", ".#ws", "Sles"])
        }
        "mn_duty_ice_a"
        | "mn_duty_ice_b"
        | "mn_portrait_ice_agent"
        | "mn_portrait_ice_enforcer"
        | "mn_portrait_ice_operative"
        | "mn_portrait_executive_m"
        | "mn_portrait_blackbelt_t" => {
            (["ff....ff", "Sw#..#wS", "Sn#SS#nS"], ["ff..", ".#ws", "S#nS"])
        }
        "mn_rival_reed" | "mn_casey" | "mn_leader_avrin" | "mn_trail_photographer" => {
            (["fff..ff.", ".w#ls#w.", ".e#ww#e."], [".fff", ".#ws", "w#es"])
        }
        _ if design.small_frame() => {
            ([".ff..ff.", ".w#ls#w.", "bm#Sl#mb"], [".ffs", ".#ws", "S#mb"])
        }
        _ if matches!(design.mark, Mark::Whistle | Mark::Scarf | Mark::Watch) => {
            ([".##..##.", ".w#..#w.", ".m#ls#m."], [".##.", ".#w.", ".#m."])
        }
        _ if design.female => (["ff....ff", ".w#ls#w.", "be#ls#eb"], ["..ff", ".#ws", "l#eb"]),
        _ => ([".ff..ff.", ".w#ls#w.", ".e#ls#e."], [".ff.", ".#w.", ".#e."]),
    };
    if side {
        canvas.layer(4, 6, &profile);
    } else {
        canvas.layer(4, 6, &front);
        let chin = match design.source {
            "mn_rival_reed" | "mn_leader_avrin" => "#SlfS#",
            "mn_resident_mom" | "mn_resident_nurse" | "mn_resident_receptionist" => "#SbbS#",
            "mn_portrait_ice_agent" | "mn_portrait_ice_operative" | "mn_elite_flint"
            | "mn_duty_ice_a" | "mn_duty_ice_b" | "mn_duty_ice_c" => "#SffS#",
            _ => "#SssS#",
        };
        canvas.layer(5, 9, &[chin]);
        if design.hair == Hair::Fringe && design.hat == Hat::None {
            canvas.layer(5, 5, &["hh..hh"]);
        }
    }
    match design.mark {
        Mark::Beard if side => canvas.layer(3, 8, &["#h..ihH", ".#ihhhH#", "..#HH#"]),
        Mark::Beard => canvas.layer(3, 8, &["hH..ll..Hh", "#hih##hih#", "..#HhhH#"]),
        Mark::Mustache | Mark::Case if side => canvas.layer(3, 8, &["#h..H", ".#ihH"]),
        Mark::Mustache | Mark::Case => canvas.layer(4, 8, &["h..ss..h", "#ihHhhi#"]),
        Mark::Spectacles if side => canvas.layer(4, 5, &[".nn", "n#wnnn", "q#mn", ".nn"]),
        Mark::Spectacles => {
            canvas.layer(4, 5, &[".nn..nn.", "nw#nn#wn", "qm#..#mq", ".nn..nn."])
        }
        Mark::Earrings | Mark::Spark | Mark::Monarch => {
            if side {
                canvas.layer(9, 8, &["g", "a"]);
            } else {
                canvas.layer(3, 8, &["g........g", "a........a"]);
            }
        }
        _ => (),
    }
}
