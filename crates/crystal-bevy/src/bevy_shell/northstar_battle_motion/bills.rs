//! Front-view bill drawings for a breath, a full call and the closing breath.
//! The jaw opens before the head turns, so both halves follow the same pivot.

use super::choreography::Cel;

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255; 4];

struct Bill {
    // The rim is the closed portrait's third row in this patch. Its first
    // coloured pixel supplies the bill ink in both normal and shiny palettes.
    origin: [usize; 2],
    rim: &'static str,
    ajar: &'static [&'static str],
    open: &'static [&'static str],
}

// # outline, + bill ink, o highlight, - clear, . keep the original pixel.
// Keep the tip free of the breast on the loons, the raised foot on the ducks
// and the throat sac on the drummers.
fn drawing(species: &str) -> Option<Bill> {
    Some(match species {
        "loobit" => Bill {
            origin: [10, 24],
            rim: "####++++++#",
            ajar: &["", ".####", "#+++++++#", "#########", "---###+##", "..####"],
            open: &[
                "#######",
                "#++++++###",
                "########++",
                "------####",
                "---###+###",
                ".####++##",
                "...####",
            ],
        },
        "yodeloon" => Bill {
            origin: [6, 15],
            rim: "####++#++#",
            ajar: &["", "###+++#", "########", "----##++#", "..#######"],
            open: &[
                "######",
                "#+++++##",
                "########",
                "-------##",
                ".....##++#",
                "...##++##",
                "....###",
            ],
        },
        "reverloon" => Bill {
            origin: [5, 11],
            rim: "##+++++++",
            ajar: &[
                "", "########", "#++++++#", "--######", "..##++##", "....###",
            ],
            open: &[
                "#######",
                "#++++++#",
                "########",
                "-------##",
                ".....####",
                "..###++#",
                "...###",
            ],
        },
        "tapduck" => Bill {
            origin: [19, 30],
            rim: "##++++++",
            ajar: &["", "", "", "######", ".#o#++#", "..####"],
            open: &[
                ".##", "#o+++#", "######", ".#oo###", ".#o##+#", "..#++##", "...###",
            ],
        },
        "dartduck" => Bill {
            origin: [14, 20],
            rim: "#o++++###+",
            ajar: &["", "", "", ".######", ".#o#++##", "..#####"],
            open: &[
                ".#", "#o++++#", "#######", ".#ooo###", "..#o#++#", "..#++##", "...###",
            ],
        },
        "greytag" => Bill {
            origin: [1, 29],
            rim: "#+oooo++++++#",
            ajar: &[
                "",
                "",
                "",
                "",
                "#########",
                "-----##++#",
                ".####++##",
                "...####",
            ],
            open: &[
                "",
                "",
                "",
                "##########",
                "--------##",
                "-------##+",
                ".....##++#",
                "..###++##",
                "...####",
            ],
        },
        "pipboom" => Bill {
            origin: [13, 32],
            rim: "--##+++++",
            ajar: &["", "..###", ".#+++", "..####", "...###"],
            open: &["..###", "##+++", "#####", "----##", "..#++#", "...##"],
        },
        "boomruff" => Bill {
            origin: [10, 22],
            rim: "---##++++",
            ajar: &["", "...###", "..#+++", "...####", "...##+#", "....##"],
            open: &[
                "...####", ".##+++", "..#####", "-----##", "...#++#", "....##",
            ],
        },
        "prairondo" => Bill {
            origin: [6, 23],
            rim: "----#+++#+",
            ajar: &["", "..###", ".#+++", "..####", "...##+"],
            open: &["..####", "##+++", ".#####", "----##", "..#++#", "...##"],
        },
        "vanechick" => Bill {
            origin: [8, 38],
            rim: "-#++++++#",
            ajar: &["", "", ".#+++###", ".#####+", "...###"],
            open: &["", "", ".#######", "-----##+", "..##++#", "...##"],
        },
        "silohawk" => Bill {
            origin: [9, 24],
            rim: "-#o+++++#",
            ajar: &["", "", "", ".#++###", "..##o#+", "....###"],
            open: &[
                "", "", ".#o+####", ".#+##oo#", "..##o#+#", "----#++#", "....###",
            ],
        },
        "canalarm" => Bill {
            origin: [6, 20],
            rim: "-##o#++++",
            ajar: &["", "", ".##o++", "######", "..#+##"],
            open: &["", ".###", "#o+++#", "#####", "..#o##", "..#++#", "...##"],
        },
        "burrowbill" => Bill {
            origin: [10, 37],
            rim: "--#o++#++",
            ajar: &["", "", "", ".#####", "..##+#", "....##"],
            open: &["", ".###", "#o+++#", ".#####", "---##", "..#++#", "...##"],
        },
        "bankwing" => Bill {
            origin: [14, 37],
            rim: "---#o++++",
            ajar: &["", "", "..#o++", "..####", "...#+#", "....#"],
            open: &[
                "", "..###", ".#o+++", "..####", "----##", "...#++#", "....##",
            ],
        },
        _ => return None,
    })
}

pub(super) fn draw(species: &str, cel: Cel, pixels: &mut [[u8; 4]], width: usize) {
    if width != 56 || pixels.len() != width * width {
        return;
    }
    let Some(bill) = drawing(species) else {
        return;
    };
    let rows = match cel {
        Cel::Release | Cel::Follow | Cel::Drive | Cel::Trail => bill.ajar,
        Cel::Peak | Cel::Strike => bill.open,
        _ => return,
    };

    let [x, y] = bill.origin;
    let rim = (y + 2) * width + x;
    let mut ink = None;
    for (i, mark) in bill.rim.bytes().enumerate() {
        let pixel = pixels[rim + i];
        match mark {
            b'-' if pixel[3] == 0 => {}
            b'#' if pixel == BLACK => {}
            b'o' if pixel == WHITE => {}
            b'+' if pixel[3] == 255 && pixel != BLACK && pixel != WHITE => {
                ink.get_or_insert(pixel);
            }
            _ => return,
        }
    }
    let Some(ink) = ink else {
        return;
    };
    for (dy, row) in rows.iter().enumerate() {
        for (dx, mark) in row.bytes().enumerate() {
            pixels[(y + dy) * width + x + dx] = match mark {
                b'#' => BLACK,
                b'+' => ink,
                b'o' => WHITE,
                b'-' => [0; 4],
                _ => continue,
            };
        }
    }
}
