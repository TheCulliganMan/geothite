//! Original 16×16 capture shells. The lid and base meet across rows 7 and 8,
//! so the same art works on a closed ball and on independently moving halves.

// H, M, S are the highlight, midtone and shadow of the enamel. W, C, D are
// the white, cool and dark shades shared by the lower shell and latch.
const SHELL: [&[u8; 16]; 16] = [
    b".....######.....",
    b"...##HHHHHH##...",
    b"..#HHWWHHMMMS#..",
    b".#HHWWHHMMMMSS#.",
    b".#HWHHMMMMMSSS#.",
    b"#HHMMMMMMMSSSSM#",
    b"#MMMMM####SSSSM#",
    b"######WWCC######",
    b"#####DWWWWD#####",
    b"#WWWW#DCCD#CCCD#",
    b"#WWWWW####CCDDD#",
    b".#WWWWWWCCCDDD#.",
    b".#CWWWWWCCDDDC#.",
    b"..#CCCCCCDDDC#..",
    b"...##CCDDDD##...",
    b".....######.....",
];

struct Finish {
    enamel: [u32; 3],
    accents: [u32; 2],
    smoke: Option<[u32; 3]>,
    // Rows 1 through 6. A and B paint the accents, dots retain the shell.
    markings: [&'static [u8; 16]; 6],
}

fn finish(ball: &str) -> &'static Finish {
    match ball {
        "GREAT_BALL" => &Finish {
            enamel: [0x68c8ff, 0x2576dc, 0x293a9d],
            accents: [0xff5c40, 0xbf2343],
            smoke: Some([0xffad9e, 0x56acf7, 0x334cbc]),
            markings: [
                b"................",
                b"...AA......AA...",
                b"..AAAA....AAAA..",
                b"..BBBAA..AABBB..",
                b"....BBA..ABB....",
                b".....B....B.....",
            ],
        },
        "ULTRA_BALL" => &Finish {
            enamel: [0x646e8e, 0x373751, 0x201933],
            accents: [0xffe16e, 0xf09823],
            smoke: Some([0xfff6bf, 0xffc542, 0x85503e]),
            markings: [
                b".....AAAAAA.....",
                b"....AAAAAAAA....",
                b"...AABBBBBBAA...",
                b"...AA......AA...",
                b"..AAA......AAA..",
                b"..BBB......BBB..",
            ],
        },
        "MASTER_BALL" => &Finish {
            enamel: [0xc699ff, 0x7d4edd, 0x482379],
            accents: [0xff81bf, 0xe53485],
            smoke: Some([0xffcaef, 0xbd75ed, 0x602791]),
            markings: [
                b".......WW.......",
                b"...AA..WW..AA...",
                b"..AWABWWWWBAWA..",
                b"..AABB.WW.BBAA..",
                b".BBBB..WW..BBBB.",
                b"..BB........BB..",
            ],
        },
        "HEAVY_BALL" => &Finish {
            enamel: [0xb2c7e1, 0x64789b, 0x324462],
            accents: [0x6fe6ff, 0x273153],
            smoke: Some([0xe2fafa, 0x849bc8, 0x405672]),
            markings: [
                b"......AHHA......",
                b"...BBB.SS.BBB...",
                b"..BAWAB..BAWAB..",
                b"..BAAAB..BAAAB..",
                b"...BBB....BBB...",
                b"...AA......AA...",
            ],
        },
        "LEVEL_BALL" => &Finish {
            enamel: [0xffd85d, 0xffaa29, 0xb44c26],
            accents: [0xfa3e37, 0x303147],
            smoke: Some([0xffed91, 0xff8048, 0x9f2945]),
            markings: [
                b".....BBBBBB.....",
                b"...BBBBBBBBBB...",
                b"....AAABBAAA....",
                b".....AA..AA.....",
                b"......AAAA......",
                b".....B....B.....",
            ],
        },
        "LURE_BALL" => &Finish {
            enamel: [0x70fff7, 0x14b5c4, 0x1260a6],
            accents: [0xff694f, 0xffd55e],
            smoke: Some([0xafffe9, 0x25c6cd, 0x176cb5]),
            markings: [
                b"........AA......",
                b".......AAA......",
                b"......AAA..WW...",
                b".....AA..WW..W..",
                b".WW..WWWW.......",
                b"...WW......BB...",
            ],
        },
        "FAST_BALL" => &Finish {
            enamel: [0xff915b, 0xf54727, 0xae2938],
            accents: [0xfff062, 0xffaf20],
            smoke: Some([0xfff498, 0xff9b3d, 0xc3432e]),
            markings: [
                b".......AA.......",
                b"......AAAB......",
                b"..WWW..AA..WWW..",
                b"..BAWW.AA.WWAB..",
                b"...BAW.AA.WAB...",
                b"....BW....WB....",
            ],
        },
        "FRIEND_BALL" => &Finish {
            enamel: [0x98ec7d, 0x38bf59, 0x118254],
            accents: [0xffdb44, 0xec334b],
            smoke: Some([0xfff7a8, 0x7dda61, 0x259155]),
            markings: [
                b"......AAAA......",
                b".......AA.......",
                b"...BB..AA..BB...",
                b"...BB.AAAA.BB...",
                b".....AA..AA.....",
                b"....AA....AA....",
            ],
        },
        "MOON_BALL" => &Finish {
            enamel: [0x485993, 0x242852, 0x1b173f],
            accents: [0xffe985, 0x22a5ba],
            smoke: Some([0xffe38c, 0x7992f0, 0x383262]),
            markings: [
                b"......AAA.......",
                b".....AA....BB...",
                b"....AA....BWBB..",
                b"....AAA...BBBB..",
                b".....AAAA.BBBBB.",
                b"..........BBBBB.",
            ],
        },
        "LOVE_BALL" => &Finish {
            enamel: [0xff9dbe, 0xf15f93, 0xb2306c],
            accents: [0xfff6e1, 0xcf286a],
            smoke: Some([0xffe6f3, 0xff92b8, 0xcc3e80]),
            markings: [
                b".....A....A.....",
                b"....AAA..AAA....",
                b"...BAAAAAAAAB...",
                b"....BAAAAAAB....",
                b".....BAAAAB.....",
                b".....B....B.....",
            ],
        },
        "PARK_BALL" => &Finish {
            enamel: [0xffbf54, 0xff7a2e, 0xb83331],
            accents: [0xfff686, 0x14648f],
            smoke: Some([0xfff2b4, 0xffb669, 0xe45535]),
            markings: [
                b"......BAAB......",
                b".....BBWWBB.....",
                b"...BBAAWWAABB...",
                b".....BBAABB.....",
                b"......BAAB......",
                b"...AA......AA...",
            ],
        },
        "SAFARI_BALL" => &Finish {
            enamel: [0xbeda73, 0x83974d, 0x516644],
            accents: [0xffdc80, 0x314c3c],
            smoke: Some([0xffedbc, 0xb1c35e, 0x56623e]),
            markings: [
                b".....AA..BB.....",
                b"...AAA..BBBBB...",
                b"..B.....BB..AA..",
                b"..BBB.AAAA..AA..",
                b".BBB.AAA..BB....",
                b"...AA......BBB..",
            ],
        },
        "FROST_BALL" => &Finish {
            enamel: [0x66defd, 0x2fa4e7, 0x18669b],
            accents: [0xfffffb, 0xa4f7ff],
            smoke: Some([0xf1ffff, 0x8aeaff, 0x2783d0]),
            markings: [
                b".......AA.......",
                b"......AABA......",
                b"..A..AA.BBA..A..",
                b"..BA..ABBA..AB..",
                b"..BBA..AB..ABB..",
                b"..BBBA....ABBB..",
            ],
        },
        "MARSH_BALL" => &Finish {
            enamel: [0x41c79f, 0x048469, 0x074e55],
            accents: [0xc7f668, 0x76cf48],
            smoke: Some([0xedffad, 0x68d880, 0x177766]),
            markings: [
                b".........AA.....",
                b"......AAAAA.....",
                b".....AAA.BA.....",
                b"....AAA.BBA.....",
                b"...AA..BBB......",
                b"...A.B..........",
            ],
        },
        "STORM_BALL" => &Finish {
            enamel: [0xb376f7, 0x713abb, 0x39205f],
            accents: [0xffeb61, 0xffa33c],
            smoke: Some([0xfff19c, 0xa977ef, 0x602fc0]),
            markings: [
                b".......AAAA.....",
                b"......AAAB......",
                b".....AAAAAA.....",
                b".......AAA......",
                b"......AAB.......",
                b".....A..........",
            ],
        },
        "QUICK_BALL" => &Finish {
            enamel: [0x78d4ff, 0x176adf, 0x19348e],
            accents: [0xfff478, 0xffb524],
            smoke: Some([0xfff095, 0x5edeff, 0x236be7]),
            markings: [
                b"......AA........",
                b"....AAA..AA.....",
                b".....BAA..AA....",
                b"......AAA..AAA..",
                b"......BAA..AAB..",
                b".....AA....AA...",
            ],
        },
        "TIMER_BALL" => &Finish {
            enamel: [0xff704b, 0xd53632, 0x9a2843],
            accents: [0xfff8ce, 0x371c39],
            smoke: Some([0xffddab, 0xf4613d, 0x693356]),
            markings: [
                b".....BBBBBB.....",
                b".....BAAAAB.....",
                b"......BAAB......",
                b"......BAAB......",
                b".....BWWWWB.....",
                b"...BBB....BBB...",
            ],
        },
        "NET_BALL" => &Finish {
            enamel: [0x52f8cd, 0x19bd95, 0x07766a],
            accents: [0xb4ffed, 0x162446],
            smoke: Some([0x72feef, 0x23b7af, 0x125673]),
            markings: [
                b".....B....B.....",
                b"...AB.B..B.BA...",
                b"...B...BB...B...",
                b"..B.B..BB..B.B..",
                b".B...BB..BB...B.",
                b"..AA.B....B.AA..",
            ],
        },
        "DIVE_BALL" => &Finish {
            enamel: [0x53dafa, 0x2892de, 0x164397],
            accents: [0xf5ffff, 0x114986],
            smoke: Some([0xcdfbff, 0x54ceff, 0x3154e3]),
            markings: [
                b"................",
                b"........AAAA....",
                b".......AABBAA...",
                b"......AABB..A...",
                b".AAAAAAB..AAAA..",
                b"..BBBB....BBBB..",
            ],
        },
        "DUSK_BALL" => &Finish {
            enamel: [0x626192, 0x343365, 0x252141],
            accents: [0xfff582, 0x57ead4],
            smoke: Some([0xfffeb3, 0x61dac6, 0x6b53af]),
            markings: [
                b".......AA.......",
                b"......AA...B....",
                b"....BAA.....B...",
                b".....AAA.AA.....",
                b"...B..AAAA...B..",
                b"....B......B....",
            ],
        },
        "REPEAT_BALL" => &Finish {
            enamel: [0xff9d52, 0xe54828, 0x942049],
            accents: [0xfff480, 0x8f2334],
            smoke: Some([0xffd568, 0xff9548, 0xb82b4e]),
            markings: [
                b"................",
                b".....AA..AA.....",
                b"....ABBAABBA....",
                b"....ABBAABBA....",
                b".....AA..AA.....",
                b"....BB....BB....",
            ],
        },
        "DREAM_BALL" => &Finish {
            enamel: [0xffdfed, 0xff85be, 0xc03f87],
            accents: [0xfff7b0, 0x8441a8],
            smoke: Some([0xffdaec, 0xf77fbd, 0x8b5dcc]),
            markings: [
                b".......BB.......",
                b"......BAB.......",
                b"....BBBAABBB....",
                b"...BAA....AAB...",
                b"...BBB.AA.BBB...",
                b".....BB....BB...",
            ],
        },
        // The standard ball also covers older saves and unrecognized item IDs.
        _ => &Finish {
            enamel: [0xff8265, 0xf43d46, 0xb01f48],
            accents: [0; 2],
            smoke: None,
            markings: [b"................"; 6],
        },
    }
}

fn rgba(rgb: u32, alpha: u8) -> [u8; 4] {
    let [_, red, green, blue] = rgb.to_be_bytes();
    [red, green, blue, alpha]
}

/// Samples a closed ball in native pixels, leaving the outside transparent.
pub(super) fn shell_pixel(ball: &str, x: usize, y: usize) -> [u8; 4] {
    if x >= 16 || y >= 16 {
        return [0; 4];
    }
    let finish = finish(ball);
    let mut paint = SHELL[y][x];
    if (1..=6).contains(&y) {
        let marking = finish.markings[y - 1][x];
        if marking != b'.' {
            paint = marking;
        }
    }
    let color = match paint {
        b'#' => 0x15152d,
        b'W' => 0xfffdf1,
        b'C' => 0xbcd4e7,
        b'D' => 0x7083af,
        b'H' => finish.enamel[0],
        b'M' => finish.enamel[1],
        b'S' => finish.enamel[2],
        b'A' => finish.accents[0],
        b'B' => finish.accents[1],
        _ => return [0; 4],
    };
    rgba(color, 255)
}

/// Tints the three smoke tones while retaining the pack's transparency.
/// Standard balls and unknown items keep the supplied palette unchanged.
pub(super) fn smoke_palette(ball: &str, mut base: [[u8; 4]; 4]) -> [[u8; 4]; 4] {
    if let Some(colors) = finish(ball).smoke {
        for (pixel, color) in base[1..].iter_mut().zip(colors) {
            *pixel = rgba(color, pixel[3]);
        }
    }
    base
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{SHELL, finish, shell_pixel, smoke_palette};

    const BALLS: [&str; 23] = [
        "POKE_BALL",
        "GREAT_BALL",
        "ULTRA_BALL",
        "MASTER_BALL",
        "HEAVY_BALL",
        "LEVEL_BALL",
        "LURE_BALL",
        "FAST_BALL",
        "FRIEND_BALL",
        "MOON_BALL",
        "LOVE_BALL",
        "PARK_BALL",
        "SAFARI_BALL",
        "FROST_BALL",
        "MARSH_BALL",
        "STORM_BALL",
        "QUICK_BALL",
        "TIMER_BALL",
        "NET_BALL",
        "DIVE_BALL",
        "DUSK_BALL",
        "REPEAT_BALL",
        "DREAM_BALL",
    ];

    #[test]
    fn lids_have_distinct_markings_inside_the_same_split_shell() {
        let mut markings = BTreeSet::new();
        let mut art = BTreeSet::new();
        for ball in BALLS {
            assert!(
                markings.insert(finish(ball).markings),
                "reused markings on {ball}"
            );
            let mut lid = Vec::new();
            for (y, row) in SHELL.iter().enumerate() {
                for (x, &material) in row.iter().enumerate() {
                    let pixel = shell_pixel(ball, x, y);
                    assert_eq!(pixel[3] == 0, material == b'.', "{ball} ({x}, {y})");
                    if y < 7 {
                        lid.push(pixel);
                    } else {
                        assert_eq!(
                            pixel,
                            shell_pixel("POKE_BALL", x, y),
                            "{ball} latch or base"
                        );
                    }
                }
            }
            assert!(art.insert(lid), "reused lid on {ball}");
        }
        assert_eq!(shell_pixel("FROST_BALL", 16, 4), [0; 4]);
        assert_eq!(shell_pixel("STORM_BALL", 4, 16), [0; 4]);
    }

    #[test]
    fn specialty_smoke_has_distinct_tones_and_preserves_alpha() {
        let base = [
            [255, 255, 255, 0],
            [210, 210, 210, 255],
            [110, 110, 110, 255],
            [45, 45, 45, 255],
        ];
        let mut palettes = BTreeSet::new();
        for ball in BALLS {
            let palette = smoke_palette(ball, base);
            assert_eq!(palette[0], base[0]);
            assert_eq!(palette.map(|c| c[3]), base.map(|c| c[3]));
            assert!(palettes.insert(palette), "reused smoke on {ball}");
        }
        assert_eq!(smoke_palette("POKE_BALL", base), base);
        assert_eq!(smoke_palette("UNKNOWN_BALL", base), base);
    }
}
