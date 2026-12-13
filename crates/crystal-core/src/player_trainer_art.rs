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
        1 => (&THROW, (19, 1), (21, 31), false, 37),
        2 => (&BRACE, (29, 0), (23, 28), false, 37),
        3 => (&RUN, (18, 0), (21, 30), false, 37),
        4 => (&TOSS, (24, 0), (23, 27), true, 36),
        5 => (&TURN, (24, 0), (24, 28), true, 35),
        _ => (&BRIM, (24, 0), (22, 29), false, 38),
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
        let mut head = Canvas::<24, 20>::new();
        head.face(look);
        head.fringe(look.hair_style);
        head.hat(look.headwear);
        if look.hair_style == 2 && look.headwear == 0 {
            head.layer(16, 5, &["..t", ".ta", "aa"]);
        }
        for (dy, row) in head.0.iter().enumerate() {
            for (dx, &ink) in row.iter().enumerate() {
                if ink != b'.' {
                    self.0[y + dy][x + if p.mirror { 23 - dx } else { dx } - 12] = ink;
                }
            }
        }
        if look.hair_style == 7 {
            self.high_tail(x + if p.mirror { 2 } else { 0 }, y);
            if look.jacket == 4 {
                // The tossing hand and ball cross in front of the ponytail.
                for (dy, line) in p.lines[6..=18].iter().enumerate() {
                    self.layer(31, 6 + dy, &[&line[31..]]);
                }
            }
        }
        if look.jacket == 0 {
            // Lead hand in front of the brim. The uncovered pose is a salute.
            self.layer(
                8,
                7,
                &[
                    "......####",
                    ".....#llss#",
                    "....#ls###",
                    "...#slS#",
                    "...#lsS##",
                    "..#llsSs#",
                    "..#lsSS#",
                    ".#ssS##",
                    ".#SS#",
                    ".###",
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
                        3 if dx >= 21 => 38,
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
                3 => (13, 32),
                4 => (15, 30),
                5 => (21, 29),
                _ => (13, 31),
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
                    12,
                    16,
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
                self.badge(15, 23, look.emblem);
            }
            0 => {
                let (ax, ay) = match look.jacket {
                    1 => (14, 19),
                    2 => (21, 19),
                    3 => (15, 19),
                    4 => (15, 19),
                    _ => (16, 19),
                };
                self.layer(
                    ax,
                    ay,
                    &[".##", "#bB#", "#bB#", "#bB#", "#gB#", ".#B#", "..#"],
                );
                self.badge(ax, ay + 2, look.emblem);
                if look.jacket == 0 {
                    self.layer(
                        28,
                        19,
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

    // The tie stays on the viewer's right when a stance mirrors the face.
    // The ponytail arcs above the crown, then folds over the near shoulder.
    fn high_tail(&mut self, x: usize, y: usize) {
        self.layer(
            x,
            y,
            &[
                "...########",
                "..#ta#ijjih##",
                ".#hAa#hhhhihh#",
                "#hhH####HHhiih#",
                ".###....##Hhiih#",
                "..........#Hhhh#",
                "...........#Hhhh#",
                "...........#Hhhh#",
                "...........#Hhih#",
                "...........#Hhih#",
                "...........#Hhih#",
                "..........#HhihH#",
                ".........#HhihH#",
                "........#HhihhH#",
                ".......#HhihhH#",
                "......#HhihhhH#",
                ".....#HhihhhH#",
                "....#HhijhhH#",
                "....#hijhhH#",
                "...#hijhhH#",
                "...#hihhhH#",
                "...#hhhhHH#",
                "...#HhhhH#",
                "....#HhhH#",
                "....#Hhh#",
                ".....#Hh#",
                "......#H#",
                ".......#",
            ],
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

// The fringe and the near eye overlap by one pixel at the temple. The
// far eye is narrower, with both catchlights on the lake-facing side.
impl Canvas<24, 20> {
    fn face(&mut self, look: &PlayerAppearance) {
        self.layer(
            3,
            5,
            &[
                "....##########",
                "..##HHhhhhhhHH##",
                ".#HHSSSSSSSSHHHH#",
                "#HHSSsssssssssHHH#",
                "#HSsslllllllsSSHhH#",
                "#HSsllllllllssSHHH#",
                "#Hssllllllllsss#sS#",
                ".#sslllllllllsSslS#",
                ".#ssllsllllllsSSS#",
                ".#sslllllllllsS##",
                "..#ssllllllsssS#",
                "...#sslllllssS#",
                "....##sssssS##",
                "......######",
            ],
        );
        if matches!(look.hair_style, 6 | 7) {
            // Open temples, a lit forehead and a shaded ear. Draw this
            // before the brows so expression and hair dye still apply.
            self.layer(
                3,
                2,
                &[
                    "......######",
                    "....##llllss##",
                    "..##llllllllss##",
                    ".#llwwllllllssSS#",
                    ".#lwllllllllssSS#",
                    "#lllllllllllsssSS#",
                    "#llsllllllllsssSS#",
                    "#lssllllllllssSSSS#",
                    "#sssllllllllssSlls#",
                    "#sssllllllllsss#sS#",
                ],
            );
        }
        self.layer(
            5,
            8,
            match look.eyes {
                1 => &[
                    "HHH.....HHH",
                    "...H..HH",
                    "####..######",
                    "ww#w.wEw#ww",
                    "wEew.we#eww",
                    ".II...IIe",
                ][..],
                2 => &[
                    "HH........HH",
                    "..H....HHH",
                    "###H..H.####",
                    "w##..w#####",
                    "ww#w.wEw#ew",
                    "eIew.wIeeIw",
                    "......ss",
                ],
                3 => &[
                    ".HH.....HHH",
                    "...H..HH",
                    "......######",
                    ".##..w#w##w",
                    "#....wE##ew",
                    ".....wIeeIw",
                    "......ss",
                ],
                4 => &[
                    ".HH....HHH",
                    "H.....H...H",
                    "........##",
                    ".##....####",
                    "#..#..#....#",
                ],
                _ => &[
                    "HHH.....HHH",
                    "...H..HH",
                    "####..######",
                    "w##w.w#w##w",
                    "#w#w.wE##ew",
                    "wIew.wIeeIw",
                    "ss....sss",
                ],
            },
        );
        self.layer(9, 14, &["S"]);
        self.layer(
            8,
            15,
            match look.expression {
                1 => &["####", ".wp#", ".SS"][..],
                2 => &["", ".SSS"],
                3 => &[".###", "....S"],
                4 => &[".##", ".#p#", "..S"],
                _ => &["...#", ".##S"],
            },
        );
        match look.marks {
            1 => self.layer(5, 14, &["S.S.....S.S", ".S.......S"]),
            2 => self.layer(5, 14, &["pp......ppp"]),
            3 => self.layer(13, 14, &[".aa", "aa"]),
            4 => self.layer(13, 13, &["..g", ".gwg", "..g"]),
            _ => (),
        }
        match look.glasses {
            1 => self.layer(
                4,
                9,
                &[
                    ".###...####",
                    "#...#.#....###",
                    "#...###....#",
                    "#...#.#....#",
                    "q...#.q....#",
                    ".###...####",
                ],
            ),
            2 => self.layer(
                4,
                10,
                &[
                    "#####.########",
                    "#...###....#",
                    "#...#.#....#",
                    "#...#.#....#",
                    ".qqq...qqqq",
                ],
            ),
            3 => self.layer(
                4,
                10,
                &[
                    "##############",
                    "#nmw###nmwn#",
                    "#mwn#.#mwnn#",
                    "#nnn#.#nnnn#",
                    ".###...####",
                ],
            ),
            4 => self.layer(
                4,
                10,
                &[
                    "##############",
                    "#mmwmnnmmwmn#",
                    "#mwmnnmmwmnn#",
                    "#wmnnmmwmnn#",
                    ".##########",
                ],
            ),
            _ => (),
        }
    }

    fn fringe(&mut self, style: u8) {
        let locks: &[&str] = match style {
            6 | 7 => &[],
            1 => &[
                "........##..####",
                ".....###ih##hiih##",
                "...##iihhhhihhhhhh##",
                "..#ijhhHhhhiihHhhihh#",
                ".#ihhhhhhHhhhhhHhhjih#",
                ".#hhHihhhhhhHihhhHhhh#",
                "#HhhiihhHhhHhhihhhiHHh#",
                "#hhhhhHhhHhhHHhhHhhhhH#",
                ".#hHH#HhH#H#..##hhHhH#",
                ".#hhH#.##........#HhhH#",
                "..#H#............#hHH#",
                "..#h#............#H##",
                "...#..............#",
            ],
            2 => &[
                "........#######",
                "......##hhiiihh##",
                "....##hhhihhhhhhh##",
                "...#hhiiihhhhhhhhih#",
                "..#hiijiiihhhhiiijih#",
                "..#hiihhhhhhHhhihhih#",
                ".#ihhhHhhhhhHhhhhhhih#",
                ".#hhhHhhHhhH#hhHhhhhH#",
                ".#hhH#hH#hH#.#H#HHhhH#",
                ".#hh#.#.#H#...#..#hhH#",
                ".#ih#....#.......#hhH#",
                ".#ih#............#hhHH#",
                ".#hh#............#hiHH#",
                ".#hH#............#hihH#",
                ".#hH#............#hhHH#",
                ".#HHH#..........#hhHHH#",
                "#HHHHH#........#hHHHH##",
                ".######.......#######",
            ],
            3 => &[
                ".........##..###",
                "......###ih##ih#..#",
                "....##hihhhihhh###h#",
                "...#hhijhhiihhhhhhH#",
                "...#hihhihhhhHhhhHiH#",
                "..#ihhhHhhhH#HhhhhhHH#",
                "..#hhHH#hhH#s#hhHhHH#",
                "..#HH#s#hH#...#hHhhhH#",
                "...##ss#H#.....#HHhhH#",
                "....#...#.......#hhHH#",
                ".................#hH#",
                ".................#H#",
            ],
            4 => &[
                ".........######",
                "......###hhihhh##",
                "....##hhihhhhhhih##",
                "...#hhhihhhhhihhhih#",
                "..#hhiijhhhhhhiiihhh#",
                "..#hijjhhhhhHhhijjihH#",
                ".#hihhhhhhH#hhhhiihhH#",
                ".#hhhhhhHH#s#hhhhhhHH#",
                ".#hhhhH##....#HhhhhHH#",
                "#hhHH#........##hhhH#",
                "#hH#............#hhH#",
                "##..............#hh#",
                ".#..............#hi#",
                "................#ih#",
                "................#hh#",
                "...............#hh#",
                "..............#hH#",
                "..............###",
            ],
            5 => &[
                "........######",
                ".....###ihhhhi###",
                "....#hhhihhhhhhih##",
                "...#hhiijhhhihhhhhh#",
                "..#hijihhhhHhhihhjih#",
                "..#ihhhhhhhHhhhiihhh#",
                ".#hhhhhHhhH#HhhhhhhHH#",
                ".#hhHH#hhH#.#hhHhhhhh#",
                ".#hH#.#hH#...#H#HhhHH#",
                ".#H#..#H#.....#.#hhH#",
                "..#...##........#hhH#",
                "................#hh#",
                "................#h#",
                "................##",
            ],
            _ => &[
                "........##....###",
                ".....#..#h####ih#..##",
                "....#h##ihhhihhh###h#",
                "...#ihhhhhhihhhhhhih#",
                ".##hhhiiihhhhhhhiihhh##",
                "..#hijijhhhHhhhijjihH#",
                ".#hiihhhhhHhhHhhihhhH#",
                "##hhhhhHH#hhH#hhhhhhHH##",
                ".#hhhH#s#hhH#.#hhHhhHH#",
                "#hhH#..#hH##...#hhHH##",
                "###....##.......#hhHhH#",
                ".#H#.............#hHH#",
                "##H#.............#HhH##",
                "...#..............#hhH#",
                "..................#HHH##",
                ".................#H#HH#",
                "................#H#..##",
                ".................#",
            ],
        };
        self.layer(0, 0, locks);
    }

    fn hat(&mut self, hat: u8) {
        if matches!(hat, 1 | 2) {
            for row in &mut self.0[..7] {
                row.fill(b'.');
            }
        }
        match hat {
            1 => self.layer(
                0,
                0,
                &[
                    "..........#####",
                    ".......###ttaaa###",
                    ".....##wwwwtaaaaAa##",
                    "....#wwwwgwwtaaaAaaA#",
                    "...#wwwgggggtaaaAaAA#",
                    "...#qqwwgagwtaaaAAaAA#",
                    "..##ttaaaaaaaaAAAAAAA#",
                    ".#ttaaaaaaaAA#########",
                    "#aaaaaaAA####",
                    ".########",
                ],
            ),
            2 => self.layer(
                2,
                0,
                &[
                    "........#######",
                    ".....###tttaaaa##",
                    "....#ttaaaaaaAaaa#",
                    "...#taaataaaaAaaaa#",
                    "..#taaaAaaaaAaaaaAA#",
                    ".#aaAAAaaaaaAAAAAAA#",
                    "..##################",
                    "#tttatataatataawwqAA#",
                    "#aaaaaaAaAaAaAawwgAA#",
                    ".###.######...#####",
                ],
            ),
            3 => self.layer(
                2,
                5,
                &[
                    "...###ttttaaaaa##",
                    ".##ttaaaaaaaaaaaAA#",
                    ".#aaaaAAA##aaaaAAA#",
                    "..####.....#######",
                ],
            ),
            _ => (),
        }
    }
}
