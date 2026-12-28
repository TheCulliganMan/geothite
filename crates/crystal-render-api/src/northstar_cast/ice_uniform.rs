//! Original Team ICE field animation. Patrol grunts wear dark face coverings; the cold
//! weather kit, ochre frost crest and high collar are the faction identity, not
//! a stock Rocket suit or opaque sunglasses. The existing contact feet are
//! retained so all characters keep the native walking cadence.

use super::outfits::Stride;
use super::{Canvas, Design, Facing};

pub(crate) fn source(name: &str) -> Option<&'static str> {
    Some(match name {
        "mn_ice_agent" | "mn_portrait_ice_agent" => "mn_portrait_ice_agent",
        "mn_ice_operative" | "mn_portrait_ice_operative" => "mn_portrait_ice_operative",
        "mn_ice_enforcer" | "mn_portrait_ice_enforcer" => "mn_portrait_ice_enforcer",
        "mn_ice_dax" => "mn_ice_dax",
        "mn_ice_tova" => "mn_ice_tova",
        "mn_ice_bell" => "mn_ice_bell",
        _ => return None,
    })
}

// Original sprite drawings at the actual 16 x 16 field size. The silhouettes,
// face/hat, coat hem, shoulders and pockets are separate for every identity
// and direction. The front, back and left frames are not recolored donor art.
// Field portraits use the same wardrobe and hair as their battle sprite.
const AGENT: [[&str; 13]; 3] = [
    [
        "....###.....",
        "...#ihh#....",
        "..#ihhhH#...",
        "..#hhhhH#...",
        "..#nnnnn#...",
        "..#lslsS#...",
        "..#w#s#w#...",
        "...#nnn#....",
        "..#z#n#z#...",
        ".#vcvccCc#..",
        "#vccm#cCcc#.",
        "#CzCc#zcCC#.",
        ".#ncc#ccn#..",
    ],
    [
        "....###.....",
        "...#ihh#....",
        "..#ihhhH#...",
        "..#hhhhH#...",
        "..#nnnnn#...",
        "..#nnhhn#...",
        "..#hHHHH#...",
        "...#nnn#....",
        "..#zzzzZ#...",
        ".#vccccCc#..",
        "#vccmmcCcc#.",
        "#CcvmmcCCC#.",
        ".#ncccccn#..",
    ],
    [
        "....###.....",
        "...#ihh#....",
        "..#ihhhH#...",
        "..#hhhhH#...",
        ".#nnnnnH#...",
        ".#lssnhH#...",
        ".#w#snhH#...",
        "..#nnnh#....",
        "...#zzn#....",
        "..#vcccC#...",
        ".#vcm#cCc#..",
        ".#Ccz#cCc#..",
        "..#ncccc#...",
    ],
];
const OPERATIVE: [[&str; 13]; 3] = [
    [
        ".....##.....",
        "....#vv#....",
        "...#vccC#...",
        "..#vzhhzC#..",
        "..#zjihhz#..",
        "..#zslsSz#..",
        "..#zw#s#w#..",
        "...#nnn#....",
        "...#v#z#....",
        "..#vcvcC#...",
        ".#vcm#cCc#..",
        ".#Ccc#ccC#..",
        "..#vc#cC#...",
    ],
    [
        ".....##.....",
        "....#vv#....",
        "...#vccC#...",
        "..#vccccC#..",
        "..#vccccc#..",
        "..#cccccC#..",
        "..#ccccCC#..",
        "...#ccc#....",
        "...#vzc#....",
        "..#vcccC#...",
        ".#vccmmCc#..",
        ".#CccmmcC#..",
        "..#vc#cC#...",
    ],
    [
        ".....##.....",
        "....#vv#....",
        "...#vccC#...",
        "..#vzjccC#..",
        "..#zjsccC#..",
        ".#lszccCC#..",
        ".#w#zccCC#..",
        "..#nnccC#...",
        "...#vzC#....",
        "...#vcC#....",
        "..#vc#mC#...",
        "..#CccCc#...",
        "...#vccC#...",
    ],
];
const ENFORCER: [[&str; 13]; 3] = [
    [
        "...###.#....",
        "..#hihih#...",
        ".#hjjhjjh#..",
        ".#hshsshH#..",
        ".#lsllssS#..",
        ".#s#ss#sS#..",
        "..#w#s#w#...",
        "..#SsssS#...",
        ".#ZzznzzZ#..",
        "#vvcvcvcCC#.",
        "#vcmc#ccCCC#",
        "#CzcZ#zccCC#",
        ".#ncc#cccn#.",
    ],
    [
        "...###.#....",
        "..#hihih#...",
        ".#hjjhjjh#..",
        ".#hhihhhH#..",
        ".#hhHhhhH#..",
        ".#hHHhhhH#..",
        "..#HHHHH#...",
        "..#SsssS#...",
        ".#ZzzzzzZ#..",
        "#vvcvcvcCC#.",
        "#vccmmccCCC#",
        "#CczmmzccCC#",
        ".#nccccccn#.",
    ],
    [
        "...###.#....",
        "..#hihih#...",
        ".#hjjhhjh#..",
        ".#lshhhhH#..",
        ".#lslhhhH#..",
        ".#s#shhhH#..",
        ".#w#sHhH#...",
        "..#SssH#....",
        "..#ZzzZ#....",
        ".#vvcvcCC#..",
        "#vcmccCcCC#.",
        "#CzcCcccCC#.",
        ".#ncccccn#..",
    ],
];
const DAX: [[&str; 13]; 3] = [
    [
        "...##.##....",
        "..#ihhhi#...",
        ".#ihhihhh#..",
        "..#hihhh#...",
        "..#lslsS#...",
        "..#s#s#s#...",
        "..#w#s#w#...",
        "...#nnn#....",
        "..#v#n#v#...",
        ".#vvccccc#..",
        "#vcm#zcCcC#.",
        "#Czzm#zcCC#.",
        ".#ncc#ccn#..",
    ],
    [
        "...##.##....",
        "..#ihhhi#...",
        ".#ihhihhh#..",
        "..#hihhh#...",
        "..#hhhhH#...",
        "..#hhhhH#...",
        "..#HHHHH#...",
        "...#nnn#....",
        "..#vvnvv#...",
        ".#vvccccc#..",
        "#vccmmcCcC#.",
        "#CccmmccCC#.",
        ".#ncc#ccn#..",
    ],
    [
        "...##.##....",
        "..#ihhhi#...",
        ".#ihhihhh#..",
        "..#hihhh#...",
        ".#lslhhh#...",
        ".#s#shhH#...",
        ".#w#shhH#...",
        "..#nnnH#....",
        "...#vn#.....",
        "..#vvccc#...",
        ".#vcmCcCc#..",
        ".#CczCcCc#..",
        "..#nccccC#..",
    ],
];
const TOVA: [[&str; 13]; 3] = [
    [
        "....####....",
        "...#iiih#...",
        "..#iihihh#..",
        "..#lshiHh#..",
        "..#lslsShh#.",
        "..#s#s#sHh#.",
        "..#w#s#wHh#.",
        "...#lss##H#.",
        "...#nnn#.#..",
        "..#vcvcC#...",
        ".#vcm#cCc#..",
        ".#Ccz#zcC#..",
        "..#ncccc#...",
    ],
    [
        "....####....",
        "...#iiih#...",
        "..#iihihh#..",
        "..#ihhhhH#..",
        "..#hhihhh#..",
        "..#hHhhhHh#.",
        "..#hHhhhHh#.",
        "...#HHHHHh#.",
        "...#nnn#H#..",
        "..#vcvcC#...",
        ".#vccmmCc#..",
        ".#CccmmcC#..",
        "..#ncccc#...",
    ],
    [
        "....####....",
        "...#iiih#...",
        "..#iihihh#..",
        ".#lsihhHh#..",
        ".#lslhhHHh#.",
        ".#s#shHHHh#.",
        ".#w#shHHHh#.",
        "..#lss##Hh#.",
        "...#nn#.#H#.",
        "...#vcC#.#..",
        "..#vc#mC#...",
        "..#CczcC#...",
        "...#ncc#....",
    ],
];
const BELL: [[&str; 13]; 3] = [
    [
        "...#####....",
        "..#hhhhH#...",
        ".#hhhhhhH#..",
        ".#hhhhhhh#..",
        "..#lslsS#...",
        "..#s#s#s#...",
        "..#w#s#w#...",
        "...#Sss#....",
        "..#nnnnn#...",
        ".#vvcccCc#..",
        "#vccm#cCcC#.",
        "#Cczc#zcCC#.",
        ".#ncc#ccn#..",
    ],
    [
        "...#####....",
        "..#hhhhH#...",
        ".#hhhhhhH#..",
        ".#hhhhhhh#..",
        "..#hjhjh#...",
        "..#hHHhH#...",
        "..#HHHHH#...",
        "...#Sss#....",
        "..#nnnnn#...",
        ".#vvcccCc#..",
        "#vccmmcCcC#.",
        "#CcccmmcCC#.",
        ".#ncc#ccn#..",
    ],
    [
        "...#####....",
        "..#hhhhH#...",
        ".#hhhhhhH#..",
        "##hhhhhhh#..",
        ".#lslhjH#...",
        ".#s#shHH#...",
        ".#w#shHH#...",
        "..#SssH#....",
        "...#nnn#....",
        "..#vvccC#...",
        ".#vcc#mCc#..",
        ".#CczccCc#..",
        "..#nccccC#..",
    ],
];

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing, stride: Stride) -> bool {
    let (frames, long) = match source(design.source) {
        Some("mn_portrait_ice_agent") => (&AGENT, false),
        Some("mn_portrait_ice_operative") => (&OPERATIVE, true),
        Some("mn_portrait_ice_enforcer") => (&ENFORCER, false),
        Some("mn_ice_dax") => (&DAX, true),
        Some("mn_ice_tova") => (&TOVA, false),
        Some("mn_ice_bell") => (&BELL, true),
        _ => return false,
    };
    let dir = match facing {
        Facing::Front => 0,
        Facing::Back => 1,
        Facing::Profile => 2,
    };
    canvas.layer(2, 0, &frames[dir]);
    // Native bootfall addresses remain compatible with the field renderer.
    // Six designs share cadence, not the same pose or silhouette. Long coats
    // retain separate flaps while the stepping foot moves above the sole.
    let step = stride != Stride::Idle;
    let swapped = (facing == Facing::Back) != (stride == Stride::Second);
    let mut feet = [[b'.'; 16]; 3];
    let patterns: [&str; 3] = match (facing, step, long) {
        (Facing::Profile, false, true) => ["....#vcddC#", "....#orR##", ".....###"],
        (Facing::Profile, false, false) => ["....#uddD#", "....#orR##", ".....###"],
        (Facing::Profile, true, true) => ["...#vCD##DroR#", "..#koR#...###", "...###"],
        (Facing::Profile, true, false) => ["...#udD##DroR#", "..#koR#...###", "...###"],
        (_, false, true) => ["...#vcD#DccC#", "...#orR##orR#", "....###..###"],
        (_, false, false) => ["....#udDDdd#", "...#orR##orR#", "....###..###"],
        (_, true, true) => ["...#vc#udCcC#", ".....###koR#", "........###"],
        (_, true, false) => ["....#rR#udD#", ".....###koR#", "........###"],
    };
    for (y, row) in patterns.iter().enumerate() {
        for (x, ink) in row.bytes().enumerate() {
            feet[y][x] = ink;
        }
        if step && facing != Facing::Profile && swapped {
            feet[y].reverse();
        }
    }
    canvas.0[13..].copy_from_slice(&feet);
    // Long hems and shoulders match each role; exposed hand shifts with the
    // opposing boot. Don't alter the head/eyes or the rear faction crest.
    if step {
        if facing == Facing::Profile {
            canvas.0[12][3] = b'#';
            canvas.0[12][4] = b'n';
        } else if swapped {
            canvas.0[12][3] = b'#';
            canvas.0[12][4] = b'n';
        } else {
            canvas.0[12][11] = b'n';
            canvas.0[12][12] = b'#';
        }
    }
    true
}
