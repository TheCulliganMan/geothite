//! Original Team ICE field animation. Patrol grunts wear dark face coverings; the cold
//! weather kit, ochre frost diamond and high collar are the faction identity, not
//! a stock Rocket suit or opaque sunglasses. The existing contact feet are
//! retained so all characters keep the native walking cadence.

use super::outfits::{self, Stride};
use super::{Canvas, Design, Facing};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Headwear {
    Knit,
    Hood,
    Cap,
    Band,
    Bare,
}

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

fn headwear(id: &str) -> Headwear {
    match id {
        "mn_portrait_ice_agent" => Headwear::Knit,
        "mn_portrait_ice_operative" => Headwear::Hood,
        "mn_ice_tova" => Headwear::Band,
        "mn_ice_dax" | "mn_ice_bell" => Headwear::Cap,
        _ => Headwear::Bare,
    }
}

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing, stride: Stride) -> bool {
    if source(design.source).is_none() {
        return false;
    }
    // The native alternating foot contact stays untouched; author the
    // silhouette above the boots explicitly, avoiding stale stock overlays.
    outfits::draw(canvas, design, facing, stride);
    canvas.0[..13].fill([b'.'; 16]);
    let head = headwear(design.source);
    let rows: &[&str] = match (head, facing) {
        (Headwear::Knit, Facing::Front) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            ".#zzmzzT#.",
            ".#ihhhhH#.",
            ".#lssssS#.",
            "#sw#ls#ws#",
            ".#SsslsS#.",
            "..#sSSs#..",
        ],
        (Headwear::Knit, Facing::Back) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            ".#zzzzzT#.",
            ".#ihhhhH#.",
            ".#hhhhhH#.",
            ".#HHhhhH#.",
            "..#HHHH#..",
            "...####...",
        ],
        (Headwear::Knit, Facing::Profile) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            ".#mzzzzT#.",
            ".#ihhhhH#.",
            ".#lssshH#.",
            "#sw#ssHH#.",
            ".#lsssH#..",
            "..#SSS#...",
        ],
        (Headwear::Hood, Facing::Front) => &[
            "...####...",
            "..#vvvc#..",
            ".#vczccC#.",
            "#vzzmzzcC#",
            "#CshhhhsC#",
            "#ClssssSC#",
            "#Cw#ls#wC#",
            "#CSsslsSC#",
            ".#CssscC#.",
        ],
        (Headwear::Hood, Facing::Back) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            "#vcccccCC#",
            "#CcvcccCC#",
            "#CccvccCC#",
            "#CcccccCC#",
            "#CccCccCC#",
            ".#CCCCCC#.",
        ],
        (Headwear::Hood, Facing::Profile) => &[
            "...####...",
            "..#vvvc#..",
            ".#vczccC#.",
            ".#mzzccCC#",
            ".#hhhccCC#",
            ".#lsshcCC#",
            "#sw#shcCC#",
            ".#lssccC#.",
            "..#SccC#..",
        ],
        (Headwear::Cap, Facing::Front) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            ".#zzmzzT#.",
            "##########",
            ".#ihllhH#.",
            "#sw#ls#ws#",
            ".#SsslsS#.",
            "..#sSSs#..",
        ],
        (Headwear::Cap, Facing::Back) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            ".#zzzzzT#.",
            ".#cccccC#.",
            ".#hhhhhH#.",
            ".#hHhhhH#.",
            "..#HHHH#..",
            "...####...",
        ],
        (Headwear::Cap, Facing::Profile) => &[
            "...####...",
            "..#vvvc#..",
            ".#vccccC#.",
            "##mzzzzT#.",
            "####hhhh#.",
            ".#lssshH#.",
            "#sw#ssHH#.",
            ".#lsssH#..",
            "..#SSS#...",
        ],
        (Headwear::Band, Facing::Front) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#zmzzzT#.",
            ".#hssssH#.",
            ".#lssssS#.",
            "#sw#ls#ws#",
            ".#SsslsS#.",
            "..#sSSs#..",
        ],
        (Headwear::Band, Facing::Back) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#zzzzzT#.",
            ".#ihhhhH#.",
            ".#hhhHHH#.",
            ".#iHhhhH#.",
            "..#HHHH#..",
            "...####...",
        ],
        (Headwear::Band, Facing::Profile) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#mzzzzT#.",
            ".#hssshH#.",
            ".#lssshH#.",
            "#sw#ssHH#.",
            ".#lsssH#..",
            "..#SSS#...",
        ],
        (Headwear::Bare, Facing::Front) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#hhhhhH#.",
            ".#hssssH#.",
            ".#lssssS#.",
            "#sw#ls#ws#",
            ".#SsslsS#.",
            "..#S#sS#..",
        ],
        (Headwear::Bare, Facing::Back) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#hhhhhH#.",
            ".#ihhhhH#.",
            ".#hhhHHH#.",
            ".#HHhhhH#.",
            "..#HHHH#..",
            "...####...",
        ],
        (Headwear::Bare, Facing::Profile) => &[
            "...####...",
            "..#iiih#..",
            ".#ihhhhH#.",
            ".#hhhHHH#.",
            ".#hssshH#.",
            ".#lssshH#.",
            "#sw#ssHH#.",
            ".#lsssH#..",
            "..#S#S#...",
        ],
    };
    canvas.layer(3, 0, rows);
    if head == Headwear::Band && facing != Facing::Front {
        canvas.layer(11, 4, &["#i#", "#hh#", "#hh#", ".#H#", ".##"]);
    }
    match facing {
        Facing::Front => canvas.layer(
            2,
            9,
            &[
                ".#vzZzzZvc#.",
                "#Ccv#mcvcCc#",
                "#Ccc#mcccCC#",
                ".#Ccz#zccC#.",
            ],
        ),
        Facing::Back => canvas.layer(
            2,
            9,
            &[
                ".#vzzzzzvc#.",
                "#Ccc.mmccCc#",
                "#CccmmmmcCC#",
                ".#CccmmccC#.",
            ],
        ),
        Facing::Profile => canvas.layer(
            3,
            9,
            &[".#zzZvcC#.", "#CcmccCcC#", "#CcmccCcC#", ".#Cccccc#."],
        ),
    }
    // Patrol grunts in knitted or hooded winter kit cover their lower faces.
    if matches!(design.source, "mn_portrait_ice_agent" | "mn_portrait_ice_operative" | "mn_ice_dax") {
        match facing {
            Facing::Front => canvas.layer(4, 7, &["#nnhhnn#", ".#nnnn#."]),
            Facing::Profile => canvas.layer(3, 7, &["#nnnhH#", ".#nHH#."]),
            Facing::Back => {}
        }
    }
    // Heavy square winter garment with two stitched pockets, not heroic armor.
    if facing == Facing::Front {
        canvas.layer(4, 10, &["Tz#zTz", "Cz#zcC"]);
    }
    // Dot the icy crest in the center of the back. Named commander has
    // a second shoulder rank tab but shares the same frost insignia.
    if facing == Facing::Back {
        canvas.layer(6, 10, &[".aa.", "atta", ".aa."]);
    }
    if matches!(design.source, "mn_ice_bell" | "mn_portrait_ice_enforcer")
        && facing != Facing::Profile
    {
        canvas.layer(11, 10, &["zt", "mz"]);
    }

    // Hands swing down with their opposing foot. Never alter the crown or
    // collar between contacts. Keep the original planted sole at row 15.
    let step = stride != Stride::Idle;
    if facing == Facing::Profile {
        canvas.layer(if step { 4 } else { 5 }, 12, &["#a#"]);
    } else {
        let raise_right = (facing == Facing::Back) != (stride == Stride::Second);
        let (left, right) = if step && raise_right {
            (11, 12)
        } else if step {
            (12, 11)
        } else {
            (12, 12)
        };
        canvas.layer(2, left, &["#a#"]);
        canvas.layer(11, right, &["#a#"]);
    }
    true
}
