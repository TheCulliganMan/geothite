//! The survey net, hat and bag keep their handedness on both footfalls.
use super::outfits::Stride;
use super::{Canvas, Facing};

pub(super) const ID: &str = "mn_portrait_bug_catcher";

// The 2D uniform shares the red cap, teal vest and ochre strap with the
// battle portrait. Leave the articulated model's material palette alone.
pub(super) const INKS: [(u8, u32); 14] = [
    (b'p', 0xff493a), (b'P', 0xa62439), (b'v', 0x36cbad), (b'c', 0x089486),
    (b'C', 0x126263), (b'h', 0x693924), (b'H', 0x36202c), (b'r', 0xa63923),
    (b'd', 0x535e8c), (b's', 0xdf7741), (b'l', 0xffaa62), (b'S', 0xb95635),
    (b'G', 0xc07521), (b'm', 0xcce8fd),
];

pub(super) fn draw(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    let head = match facing {
        Facing::Front => [
            "",
            ".....#####",
            "...##ppppp#",
            "..#pppppppP#",
            "..#ppp#hh#P#",
            "..#PhgggggP#",
            "..#hHhslshH#",
            "..#Hlw#ls#w#",
            "..#Sss#ss#sS#",
            "...##sswwsS#",
        ],
        Facing::Back => [
            "",
            ".....#####",
            "...##ppppp#",
            "..#pppppppP#",
            "..#pppppppP#",
            ".#PPPPPPPPPP#",
            "..#HhhHhhhH#",
            "..#shhhhHhS#",
            "..#SHHhHHHS#",
            "...##HHHH##",
        ],
        Facing::Profile => [
            "",
            ".......#####",
            ".....##ppppP#",
            "....#pppppppP#",
            "....#gggPPPPPP#",
            "....#hhhhhHhhHP#",
            "....#lHshHhhhH#",
            "....#w#lsllhhH#",
            "...#sl#ssSShH#",
            "....#lsssshH#",
        ],
    };
    canvas.layer(0, 0, &head);
    let body = match facing {
        Facing::Front => ["...#ww####ww#", "...#wccvgvcw#", "....#GggcccC#", "....#ggDddD#"],
        Facing::Back => ["...#ww####ww#", "...#wccvgvcw#", "....#GggcccS#", "....#ggDddD#"],
        Facing::Profile => ["....#w####wC#", "....#gcvwgcC#", "....#GgcwwC#", ".....#ddssD#"],
    };
    canvas.layer(0, 10, &body);
    let feet = match (facing, stride) {
        (Facing::Profile, Stride::Idle) => [".....#DdDd#", "....#rr#rr#"],
        (Facing::Profile, _) => ["....#dD##Dd##", "...#rr#...#r#"],
        (_, Stride::Idle) => ["....#dd##dd#", "....#rr##rr#"],
        (_, Stride::First) => ["....#rr##dd#", ".....##.#rr#"],
        (_, Stride::Second) => ["....#dd##rr#", "....#rr#.##"],
    };
    canvas.layer(0, 14, &feet);
    let hand = match (facing, stride) {
        (Facing::Profile, Stride::Idle) => (8, 12),
        (Facing::Profile, _) => (10, 12),
        (Facing::Front, Stride::First) | (Facing::Back, Stride::Second) => (2, 11),
        _ => (2, 12),
    };
    canvas.layer(hand.0, hand.1, &["#ls#", ".##"]);
    // Wood rim and sky-lit mesh, held ahead of the body in profile.
    if facing == Facing::Profile {
        for row in &mut canvas.0 {
            row.reverse();
        }
    }
    canvas.layer(9, 0, &[
        "...###", "..#ggG#", ".#gwmG#", "#gwmwG#", "#GmwG#", ".#ggqm#",
        "..#Gmq#", "..#G#m#", "..#G##", "..#G#",
        "..#lS#", "..#sS#", "..#G#", "..#G#", "..###",
    ]);
    if facing != Facing::Front {
        for row in &mut canvas.0 {
            row.reverse();
        }
    }
}
