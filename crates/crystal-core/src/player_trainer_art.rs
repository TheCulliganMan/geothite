//! Trainer art is composed in the game's native grid. Every pose has a
//! different shoulder line, weight-bearing leg and hand position. All of
//! them share the same face, hair, dye and equipment choices.
use super::{Canvas, PlayerAppearance};

#[path = "player_stances.rs"]
mod stances;

struct Pose {
    lines: &'static [&'static str; 56],
    // Top center of the head and center of the belt, in portrait pixels.
    head: (usize, usize),
    belt: (usize, usize),
    mirror: bool,
    knee: usize,
}

fn pose(jacket: u8) -> Pose {
    use stances::{BRACE, BRIM, RUN, THROW, TOSS, TURN};
    let (lines, head, belt, mirror, knee) = match jacket {
        1 => (&THROW, (20, 3), (21, 31), false, 37),
        2 => (&BRACE, (27, 1), (23, 26), false, 35),
        3 => (&RUN, (18, 2), (21, 25), false, 34),
        4 => (&TOSS, (24, 0), (24, 23), true, 32),
        5 => (&TURN, (24, 0), (24, 28), true, 35),
        _ => (&BRIM, (24, 0), (25, 24), false, 34),
    };
    Pose {
        lines,
        head,
        belt,
        mirror,
        knee,
    }
}

impl PlayerAppearance {
    /// Horizontal focus for magnifying the face on the trainer card.
    pub fn portrait_face_x(&self) -> usize {
        let p = pose(self.jacket);
        p.head.0 + if p.mirror { 1 } else { 0 }
    }
}

impl Canvas<48, 56> {
    pub(super) fn draw_portrait(&mut self, look: &PlayerAppearance) {
        let p = pose(look.jacket);
        self.trail(look, &p);
        self.layer(0, 0, p.lines);
        self.lower(look, &p);
        self.fit(look, &p);
        self.gear(look, &p);
        let (x, y) = p.head;
        let mut head = Canvas::<22, 17>::new();
        head.face(look);
        head.fringe(look);
        head.hat(look.headwear);
        if look.hair_style == 2 && look.headwear == 0 {
            head.layer(14, 4, &["..a", ".at", "at"]);
        }
        for (dy, row) in head.0.iter().enumerate() {
            for (dx, &ink) in row.iter().enumerate() {
                if ink != b'.' {
                    self.0[y + dy][x + if p.mirror { 21 - dx } else { dx } - 11] = ink;
                }
            }
        }
        if look.jacket == 0 {
            // Lead hand in front of the brim. The uncovered pose is a salute.
            self.layer(
                10,
                5,
                &[
                    ".....#####",
                    "....#llslss#",
                    "...#sSS#S##",
                    "...#ss##S#",
                    "..#lsS###",
                    "..#lsS#",
                    ".#lss#",
                    ".#lsS#",
                    ".#sSS#",
                    ".####",
                ],
            );
        }
    }

    fn fit(&mut self, look: &PlayerAppearance, p: &Pose) {
        // Move the shoulder and waist seams while keeping a single,
        // unbroken contour through sleeves, hands and any accessories.
        let (x, y) = p.belt;
        if look.build == 0 {
            return;
        }
        for row in &mut self.0[p.head.1 + 16..y] {
            let source = *row;
            for (i, ink) in row.iter_mut().enumerate() {
                if i.abs_diff(x) < 4 {
                    continue;
                }
                let outward = (i > x) == (look.build == 1);
                let offset = if outward { 1 } else { -1 };
                let j = i.wrapping_add_signed(offset);
                *ink = source.get(j).copied().unwrap_or(b'.');
            }
        }
    }

    fn lower(&mut self, look: &PlayerAppearance, p: &Pose) {
        let (x, y) = p.belt;
        let cut = p.knee;
        if look.bottoms == 1 || look.bottoms == 2 {
            for (dy, row) in self.0.iter_mut().enumerate().take(48).skip(cut) {
                for (dx, ink) in row.iter_mut().enumerate() {
                    let end = match look.jacket {
                        3 if dx >= 21 => 34,
                        1 => 47,
                        2 => 42,
                        4 => 44,
                        _ => 45,
                    };
                    if dy >= end {
                        continue;
                    }
                    if matches!(*ink, b'd' | b'D' | b'u') {
                        *ink = match (dy - cut, *ink) {
                            (0, _) => b'#',
                            (_, _) if dy + 2 >= end => b'w',
                            (_, _) if look.bottoms == 2 => b'n',
                            (1, _) | (_, b'D') => b'S',
                            (_, b'u') => b'l',
                            _ => b's',
                        }
                    }
                }
            }
        }
        if look.bottoms == 2 {
            self.layer(
                x - 10,
                y,
                &[
                    ".....##########",
                    "....#dddD#Ddddd#",
                    "...#uddd#ddDddud#",
                    "..#uudD#dddDddDdd#",
                    ".#uddD#ddddDdddDdd#",
                    "#uddD#dudddDddudDdd#",
                    "#ddD#dduddD#dddudDdD#",
                    ".#D#ddduddD#dddudDd#",
                    "..###dduddD#dddD###",
                    ".....###########",
                ],
            );
        }
        if look.bottoms == 3 {
            let (px, py) = match look.jacket {
                1 => (14, 33),
                2 => (12, 30),
                3 => (14, 28),
                4 => (17, 26),
                5 => (21, 29),
                _ => (18, 27),
            };
            self.layer(
                px,
                py,
                &[".#####", "#uudud#", "#DDgDD#", "#dddD#", "#ddDD#", "#####"],
            );
        }
    }

    fn gear(&mut self, look: &PlayerAppearance, p: &Pose) {
        let (x, y) = p.belt;
        match look.bag {
            0 if look.jacket == 5 => {
                self.layer(
                    13,
                    13,
                    &[
                        ".........###",
                        ".......##bbB#",
                        "......#bB###",
                        "...####B#",
                        ".##bbbbbb##",
                        "#bbggbbbbBb#",
                        "#bBBBBBBBBb#",
                        "#bb#bbb#bBb#",
                        "#bb#bbb#bBb#",
                        "#bbbbbbbbBb#",
                        "#bbbbbbbbBb#",
                        "#bbbbbbbbBb#",
                        "#bBBBBBBBBB#",
                        ".##########",
                    ],
                );
                self.badge(16, 20, look.emblem);
            }
            0 => {
                let (ax, ay) = match look.jacket {
                    1 => (16, 16),
                    2 => (22, 14),
                    3 => (15, 16),
                    4 => (17, 16),
                    _ => (19, 13),
                };
                self.layer(
                    ax,
                    ay,
                    &[".##", "#bB#", "#bB#", "#bB#", "#gB#", ".#B#", "..#"],
                );
                self.badge(ax, ay + 2, look.emblem);
                if look.jacket == 0 {
                    self.layer(
                        29,
                        14,
                        &[".##", "#Bb##", "#Bb#b#", "#Bb##B#", ".#B#.#B#", "..#...##"],
                    );
                }
            }
            1 => {
                for i in 0..10 {
                    self.layer(x + 4 - i, y - 9 + i, &["#bB#"]);
                }
                self.layer(
                    x - 8,
                    y - 2,
                    &[".######", "#bbgbbB#", "#BBgBBB#", "#bbbbbB#", ".######"],
                );
                self.badge(x - 6, y - 1, look.emblem);
            }
            2 => {
                self.layer(
                    x - 4,
                    y - 1,
                    &[
                        ".#######",
                        "#bbbbbbB#",
                        "#BBBgBBB#",
                        "#bbbbbbB#",
                        ".#######",
                    ],
                );
                self.badge(x - 2, y, look.emblem);
            }
            _ => (),
        }
    }

    fn badge(&mut self, x: usize, y: usize, emblem: u8) {
        self.layer(
            x,
            y,
            match emblem {
                1 => &[".g.g.", "ggggg", ".ggg.", "..g.."][..],
                2 => &["..k..", ".kkk.", "kkkkk", "..k.."],
                3 => &[".kk..", "kk...", "kk...", ".kkk."],
                4 => &["..kk.", ".kk..", "..kk.", "..k.."],
                5 => &[],
                _ => &["..g..", ".gkg.", "ggkgg", "..g.."],
            },
        );
    }

    fn trail(&mut self, look: &PlayerAppearance, p: &Pose) {
        let (x, y) = p.head;
        match look.hair_style {
            4 => {
                let tx = if p.mirror { x - 22 } else { x + 4 };
                let rows = [
                    "....#####..##",
                    "..##hiiih##hH#",
                    ".#ahhhhhhHHHH#",
                    "#A#H##hhhhhHHH##",
                    ".##...##HhhhhhhH##",
                    "........#HhhhHhhHH#",
                    ".........#HhhH#HH#",
                    "..........#HhH#.#H#",
                    "...........#HhH#.#",
                    "............#Hh#",
                    "............#Hh#",
                    "...........#HH#",
                    "..........###",
                ];
                for (dy, line) in rows.iter().enumerate() {
                    for (dx, ink) in line.bytes().enumerate() {
                        if ink != b'.' {
                            let j = tx + if p.mirror { 18 - dx } else { dx };
                            if j < 48 {
                                self.0[y + dy + 2][j] = ink;
                            }
                        }
                    }
                }
            }
            5 => {
                // Separate arcs leave the lead wrist clear even on the toss.
                self.layer(
                    x - 18,
                    y + 8,
                    &[
                        "............###",
                        "..........##ihH#",
                        ".......###hiHH#",
                        "....###hihH###",
                        "..##ihHhHH#",
                        ".#ihHH###",
                        ".#hH##",
                        "..#a#",
                        ".#hH#",
                        "#hhH#",
                        "#h#H#",
                        "##.##",
                    ],
                );
                self.layer(
                    x + 4,
                    y + 9,
                    &[
                        ".###",
                        "#hiH#",
                        ".#hhH#",
                        "..##hH#",
                        "...#ihH#",
                        "....#hH#",
                        ".....#hH#",
                        "......#hH#",
                        ".......#a#",
                        ".......#hH#",
                        "......#hhHH#",
                        "......#H#hH#",
                        "......##.#H#",
                    ],
                );
            }
            2 => self.layer(
                x - 7,
                y + 9,
                &[
                    "#hhHHHHHHHHHHh#",
                    "#hhHHHHHHHHHHh#",
                    "#hHHHHHHHHHHHh#",
                    "#HHHHHHHHHHHHH#",
                    "##HHHHHHHHHHH##",
                    "..###########",
                ],
            ),
            _ => (),
        }
    }
}

impl Canvas<22, 17> {
    fn face(&mut self, look: &PlayerAppearance) {
        self.layer(
            3,
            3,
            &[
                "....#########",
                "..##hhhhhHHHH##",
                ".#hhHhHhHhhhhhH#",
                "#hHSSssSsSSShhH##",
                "#HHsssssssSsHhHh#",
                ".#sssssssssSHslH#",
                ".#ssssllssssSlSH#",
                ".#ssssllssssSs#H#",
                ".#ssSlssssssS#HH#",
                "..#ssllssssSS#H##",
                "...#ssssssS##SH#",
                "....##ssS##SS#",
                "......###",
            ],
        );
        // Shorter far eye and an angled upper lid give the face a three-quarter view.
        self.layer(
            5,
            7,
            match look.eyes {
                1 => &[".H.....HH", "....HH", ".w..##ww", "#w..#eww", "ew..Eww"][..],
                2 => &[
                    "HH.....HH",
                    ".H....H##",
                    "##...###w",
                    "#w...#eww",
                    "ew...Eew",
                ],
                3 => &["HH.....HH", ".....####", ".#..##wew", "##..#eew", "....Eww"],
                4 => &["HH.....HH", ".....H", ".#...##", "#.#.#..#"],
                _ => &["HH.....HH", ".H...HH", "#w...###w", "#w...#ew", "ew...Eew"],
            },
        );
        self.layer(
            7,
            12,
            match look.expression {
                1 => &[".####", "..ww#", "...S"][..],
                2 => &["", "..SS#"],
                3 => &["..##", "....#"],
                4 => &[".##", ".#p#", "..#"],
                _ => &["....#", ".###"],
            },
        );
        match look.marks {
            1 => self.layer(5, 11, &["S.S....S.S", ".S......S"]),
            2 => self.layer(5, 11, &["pp......pp"]),
            3 => self.layer(12, 11, &[".aa", "aa"]),
            4 => self.layer(12, 10, &[".g", "gkg", ".g"]),
            _ => (),
        }
        match look.glasses {
            1 => self.layer(
                4,
                8,
                &[
                    ".##...###",
                    "#..#.#...###",
                    "#..###...#",
                    "#..#.#...#",
                    ".##...###",
                ],
            ),
            2 => self.layer(
                4,
                8,
                &["####.#######", "#..#.#...#", "#..###...#", "####.#####"],
            ),
            3 => self.layer(
                4,
                8,
                &["############", "#mw###mwn#", "#nn#.#nnn#", ".##...###"],
            ),
            4 => self.layer(
                4,
                8,
                &["############", "#wmmnnmwmn#", "#mmnnmwmnn#", ".#########"],
            ),
            _ => (),
        }
    }

    fn fringe(&mut self, look: &PlayerAppearance) {
        match look.hair_style {
            1 => self.layer(
                1,
                0,
                &[
                    ".......###..##",
                    "....###ihh##hh##",
                    "..##ihhhhihhhhih#",
                    ".#hhhhHhhhhHhhhhH##",
                    ".#hHhhhhhHHhhihhhhH#",
                    "..#hhhHhhH.hhHHhhH#",
                    ".#hHH#hH#.....#hHHH#",
                    "..#H#..........#HH#",
                    "...#...........###",
                ],
            ),
            2 => self.layer(
                1,
                0,
                &[
                    ".......#######",
                    ".....##hhhhhhh##",
                    "....#hhiiihhhhhH#",
                    "...#hihhhHhhhhihH#",
                    "..#hihhHH#hhhhhihH#",
                    "..#hhhH#..#HhhhihH#",
                    ".#hhH##....#HhhihHH#",
                    ".#hh#.......##HhhHH#",
                    "#hh#..........#hhHH#",
                    "#hh#..........#hhHH#",
                    "#hH#..........#hhHH#",
                    "#H#...........#hhHH#",
                    "##...........#hhhHH#",
                    "............#hHHH##",
                    "............####",
                ],
            ),
            3 => self.layer(
                2,
                1,
                &[
                    ".......####..##",
                    "....###ihhh##h#",
                    "..##hihhHhihhhH#",
                    "..#hhhhhHhhhhhH##",
                    ".#hHHhhh#HHhhHhH#",
                    "..#H##h#...##HHH#",
                    "..#...#......#HH#",
                ],
            ),
            4 => self.layer(
                1,
                0,
                &[
                    "........#####",
                    ".....###hhhhh##",
                    "...##hiihhhihhh##",
                    "..#hiihhhHhhhhhhH#",
                    "..#hhhhHH#HhhihhhH#",
                    ".#hhhhH#..#HhhhHHH#",
                    ".#hHH##......#hhH#",
                    "#hh#..........#HH#",
                    "##............###",
                ],
            ),
            5 => self.layer(
                1,
                0,
                &[
                    ".......######",
                    "....###hhihhh##",
                    "..##hhhiihhhhih##",
                    "...#hiihhhhHhhhhH#",
                    "..#hhhhH#Hh#HhhhhH#",
                    ".#hhHH#..#h#.#hhhH#",
                    "#hHH#.....#...#hhH#",
                    ".#H#..........#hHH#",
                    "..#...........##H#",
                ],
            ),
            _ => self.layer(
                0,
                0,
                &[
                    ".......##..####",
                    "...##..#h##ihhh###",
                    "...#h##ihhhhhihhh#..#",
                    "..#hhihhhhhhHhhhHh##",
                    "...#hhhhHhhH#HhhhHH#",
                    ".##hhhhH#hH#.#HhhhHH##",
                    ".#hhHH#..H#...#hhHHH#",
                    "#HH##....#.....#hH##",
                    "..#............#HH#",
                ],
            ),
        }
    }

    fn hat(&mut self, hat: u8) {
        if matches!(hat, 1 | 2) {
            for y in 0..6 {
                self.0[y].fill(b'.');
            }
        }
        match hat {
            1 => self.layer(
                0,
                0,
                &[
                    ".......########",
                    ".....##ttaaaaaa##",
                    "....#taaagaaAaaaA#",
                    "....#taagwgaAaaaA#",
                    "...##aaaagaaAaaaAA#",
                    "..#tttaaaaaaAAAAA##",
                    "##aaaaaaAAAA######",
                    "###########",
                ],
            ),
            2 => self.layer(
                2,
                0,
                &[
                    "......#######",
                    "....##ttaaaaa##",
                    "...#taaaaAaaaaA#",
                    "..#taaaAaaaaAaAA#",
                    ".#aaaaaaAAAAAAAa#",
                    ".#################",
                    ".#tataataataaaAaA#",
                    "..###############",
                ],
            ),
            3 => self.layer(
                3,
                4,
                &["..#tttaaaaaaa##", ".#aaaaaAAAAaaaA#", ".#####....#####"],
            ),
            _ => (),
        }
    }
}
