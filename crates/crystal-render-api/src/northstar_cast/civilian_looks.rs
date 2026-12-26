//! Finishing pixels for the civilian wardrobe. All carried articles are
//! registered to the original hands/shoulders, with a proper reverse and
//! profile drawing. The underlying six walking poses are retained.
use super::{Canvas, Design, Facing};

pub(super) fn draw(art: &mut Canvas, d: &Design, facing: Facing) {
    let Some((family, look)) = d.source.split_once("_wardrobe_") else {
        return;
    };
    use Facing::{Back, Front, Profile};

    match (family, look) {
        ("mn_resident_scientist", "gray") => {
            // The senior lab scientist wears a longer buttoned coat and
            // carries a leather field notebook; the coat's tails open over
            // both trouser legs so the two footfalls remain visible.
            lab_hem(art, facing);
            book(art, facing, false);
        }
        ("mn_resident_scientist", "copper") => {
            lab_hem(art, facing);
            if facing != Back {
                art.layer(if facing == Profile { 7 } else { 8 }, 10, &["#g", ".n"]);
            }
            sample(art, facing);
        }
        ("mn_resident_scientist", "teal") => {
            lab_hem(art, facing);
            // A differently cut lapel, pale blue pocket and pen.
            match facing {
                Front => art.layer(5, 10, &["cvzvzc", "Czmawc", "C.cccC"]),
                Profile => art.layer(5, 10, &["zcg", "#maC"]),
                Back => art.layer(5, 10, &["cvvcv", "CcvCc"]),
            }
        }
        ("mn_resident_scientist", "blond") => {
            lab_hem(art, facing);
            clipboard(art, facing);
        }
        ("mn_resident_scientist", "scrubs" | "young") => {
            scrubs(art, facing);
            if look == "young" {
                clipboard(art, facing);
            }
        }
        ("mn_resident_nurse", "blue" | "deep") => {
            scrub_cap(art, facing);
            scrubs(art, facing);
        }
        ("mn_resident_nurse", "auburn") => clipboard(art, facing),
        ("mn_resident_nurse", "teal") => {
            // The traditional nurse's fitted coat carries a stitched badge.
            match facing {
                Front => art.layer(6, 10, &["wppw", "ppgp", "wppw"]),
                Profile => art.layer(6, 10, &["wp", "pg"]),
                Back => art.layer(5, 10, &["wwpwww", "qwwwwq"]),
            }
        }
        ("mn_local_botanist", "silver") => {
            lab_hem(art, facing);
            book(art, facing, false);
        }
        ("mn_local_botanist", "blond") => {
            lab_hem(art, facing);
            // A small bright green leaf sample held across the hand.
            let x = if facing == Back { 10 } else { 1 };
            art.layer(x, 10, &[".v#", "#cc#", ".gA", ".##"]);
        }
        ("mn_local_geologist", "copper" | "deep" | "amber") => {
            let x = if facing == Back { 10 } else { 1 };
            art.layer(x, 10, &[".nn#", "#qqq#", ".nn#", ".##"]);
        }
        ("mn_local_surveyor", "senior" | "copper") => clipboard(art, facing),
        ("mn_resident_teacher", "silver") => book(art, facing, false),
        ("mn_resident_teacher", "red") => book(art, facing, true),
        ("mn_resident_teacher", "deep") => clipboard(art, facing),
        ("mn_resident_teacher", "gold") => match facing {
            Front => art.layer(5, 10, &["t..t", ".aa", ".g"]),
            Back => art.layer(5, 10, &["t...t", ".aA", "..g"]),
            Profile => art.layer(6, 10, &["tA", "ag"]),
        },
        ("mn_resident_gentleman", "gray")
        | ("mn_resident_gramps", "gray")
        | ("mn_resident_granny", "gray") => cane(art, facing),
        ("mn_resident_gentleman", "navy") => match facing {
            Front => art.layer(5, 10, &["taaat", ".aA", ".aA"]),
            Profile => art.layer(5, 10, &["taA", ".aA", ".aA"]),
            Back => art.layer(5, 10, &["taaat", "aA"]),
        },
        ("mn_resident_clerk", "copper") => match facing {
            Front => art.layer(5, 10, &["zvvz", "#tAt#", "cvvc"]),
            Profile => art.layer(6, 10, &["zv", "tA"]),
            Back => art.layer(5, 10, &["z..z", "vvCv"]),
        },
        ("mn_resident_clerk", "deep") | ("mn_resident_receptionist", "blue") => {
            clipboard(art, facing)
        }
        ("mn_resident_clerk", "blond") => match facing {
            Front => art.layer(6, 10, &["ztz", ".g.", ".m."]),
            Profile => art.layer(6, 10, &["tz", "g."]),
            Back => art.layer(5, 10, &["vzv", "vvc"]),
        },
        ("mn_resident_youngster", "deep" | "red")
        | ("mn_resident_lass", "copper" | "gold")
        | ("mn_resident_twin", "deep") => {
            // Real diagonal bag strap and satchel pocket; on the reverse
            // the carried load remains on the same shoulder.
            match facing {
                Front => art.layer(4, 10, &["a.....", ".a....", "..a#ta#", "...#aA#"]),
                Back => art.layer(4, 10, &["..#ta#", "..#aa#", "..#AA#", "...##"]),
                Profile => art.layer(9, 10, &[".a.", "#ta#", "#AA#", ".##"]),
            }
        }
        _ => {}
    }
}

fn lab_hem(art: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => art.layer(4, 10, &["vcz..zcv", "ccC..Ccc", "vcc..ccv", "Ccc..ccC"]),
        Facing::Back => art.layer(4, 10, &["vccccccv", "ccvccvcc", "Ccc..ccC", "Cc....cC"]),
        Facing::Profile => art.layer(5, 10, &["vcvccC", "czccCc", "cccC", "Ccc"]),
    }
}

fn scrubs(art: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => art.layer(5, 10, &["qz..zq", ".nnzn.", ".nmg.."]),
        Facing::Profile => art.layer(5, 10, &["qz.n", ".nmn", ".ng."]),
        Facing::Back => art.layer(5, 10, &["vczcv", "ccCcc", ".cCc."]),
    }
}

fn scrub_cap(art: &mut Canvas, facing: Facing) {
    use Facing::{Back, Front, Profile};
    // Fitted surgical cap, unlike the ceremonial white cross headpiece.
    // Hair stays exposed beneath the cap; no eye scanline is painted.
    match facing {
        Front | Back => art.layer(
            2,
            0,
            &[
                "...######...",
                "..#vvvvvv#..",
                ".#vccccccv#.",
                "#vccccccccv#",
                ".#cccccccc#.",
            ],
        ),
        Profile => art.layer(
            2,
            0,
            &[
                "...######...",
                "..#vvvvvv#..",
                ".#vccccccv#.",
                "#vccccccccv#",
                ".#ccccccvc#.",
            ],
        ),
    }
    if facing != Back {
        art.layer(5, 2, &[".ww", "wpp", ".pp"]);
    }
}

fn book(art: &mut Canvas, facing: Facing, red: bool) {
    let x = if facing == Facing::Back { 10 } else { 1 };
    let rows = if red {
        [".##", "#pwp#", "#ppp#", ".###"]
    } else {
        [".##", "#eez#", "#eee#", ".###"]
    };
    art.layer(x, 10, &rows);
}

fn clipboard(art: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Back { 10 } else { 1 };
    art.layer(x, 10, &[".##", "#qww#", "#wwq#", ".###"]);
}

fn sample(art: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Back { 11 } else { 1 };
    art.layer(x, 10, &[".w", "#mq#", "#wm#", ".##"]);
}

fn cane(art: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Back { 12 } else { 1 };
    art.layer(x, 10, &[".##", "#ke#", ".e", ".e", ".e", ".#"]);
}
