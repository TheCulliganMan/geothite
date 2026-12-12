//! Northstar overworld poses. Leave seven rows for the coat, knees and boot
//! soles while retaining the cast's dropped crown on the contact frame.
//! The renderer alternates the lead foot by mirroring the vertical steps.
use super::{Canvas, PlayerAppearance};
use crate::world::map::Direction;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pose {
    Front,
    Back,
    Profile,
}

impl PlayerAppearance {
    /// Native 16×16 field pose in row-major RGBA8.
    pub fn sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Walk)
    }

    /// Seated 16×16 cycling pose, alternating legs and spokes.
    pub fn bike_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Cycle)
    }

    /// 16×16 canoe pose. The paddle changes sides on each forward stroke.
    pub fn canoe_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Paddle)
    }

    fn field_pose(&self, facing: Direction, step: bool, travel: Travel) -> [u8; 1024] {
        let pose = match facing {
            Direction::Down => Pose::Front,
            Direction::Up => Pose::Back,
            Direction::Left | Direction::Right => Pose::Profile,
        };
        let mut canvas = Canvas::new();
        match travel {
            Travel::Walk => canvas.walk(self, pose, step),
            Travel::Cycle => canvas.cycle_pose(self, pose, step),
            Travel::Paddle => canvas.paddle(self, pose, step),
        }
        if self.jacket == 5 {
            canvas.shell(pose, step, &travel);
        }
        // The hull stays level on the lake. The rider and walker drop by
        // one source pixel as their weight transfers onto the next foot.
        let y = usize::from(step && !matches!(travel, Travel::Paddle));
        canvas.head(self, pose, y);
        canvas.rgba(self, facing == Direction::Right)
    }
}

enum Travel {
    Walk,
    Cycle,
    Paddle,
}

impl Canvas<16, 16> {
    // The shell's standing collar, shoulder piping and waterproof zipper
    // occupy the upper coat only. Seated poses stop at the bar or gunwale.
    fn shell(&mut self, pose: Pose, step: bool, travel: &Travel) {
        let y = 9 + usize::from(step && !matches!(travel, Travel::Paddle));
        let walking = matches!(travel, Travel::Walk);
        match pose {
            Pose::Front => {
                self.layer(5, y, &["vtwAtv"]);
                if walking || !step || matches!(travel, Travel::Paddle) {
                    self.layer(5, y + 1, &["vctCcv"]);
                }
                if walking {
                    self.layer(6, y + 2, &["caC"]);
                }
            }
            Pose::Back => {
                self.layer(3, y, &["t........t"]);
                if walking {
                    self.layer(2, y + 1, &["va........av"]);
                }
            }
            Pose::Profile => {
                self.layer(4, y, &["atvvC"]);
                if walking {
                    self.layer(4, y + 1, &["accva", "AccC"]);
                }
            }
        }
    }

    fn head(&mut self, p: &PlayerAppearance, pose: Pose, y: usize) {
        let side = pose == Pose::Profile;
        // Bangs are drawn over the temples. The neck tucks into the collar
        // on the contact frame, leaving the sole on the same baseline.
        let crown = match (p.hair_style, side) {
            (1, false) => [
                "....###..###....",
                "..##ihi##iih##..",
                ".#ihhihiihhhih#.",
                "#hiihHhhHhhHhhH#",
                "#HhHHsHHslHHHhH#",
            ],
            (1, true) => [
                "...###.###......",
                ".##ihh#iih##....",
                "#iihhhihihhh##..",
                "#hhHhhHihhhihH#.",
                "#HhHsSHhhhHhhH#.",
            ],
            (2, false) => [
                ".....######.....",
                "...##ihiihh##...",
                "..#ihiiihihhH#..",
                ".#hhhhhhhhhhhH#.",
                ".#hhHHHHHHHHhH#.",
            ],
            (2, true) => [
                "....#######.....",
                "..##hiihihh##...",
                ".#ihhihhhhiih#..",
                "#hhhhhhihhhhHH#.",
                "#HHHHHhhhhhHHH#.",
            ],
            (3, false) => [
                ".....##.###.....",
                "...##ih#hhh##...",
                "..#ihhihiihhH#..",
                "..#hHHhhHhhHH#..",
                "..#HHSssSsSHH#..",
            ],
            (3, true) => [
                "....###.##......",
                "..##ihi#ih##....",
                ".#ihhhhhihhH#...",
                ".#hHHHhHhhHH#...",
                ".#SSsSHHHHHH#...",
            ],
            (4 | 5, false) => [
                "....########....",
                "..##iihhhiih##..",
                ".#ihhihhhihhhH#.",
                ".#hhhHhHHHhhHH#.",
                ".#hHHHSssSHHhH#.",
            ],
            (4 | 5, true) => [
                "...########.....",
                "..#ihhiihhh#....",
                ".#ihhiihhhhH#...",
                ".#hhhHHhhhHHH#..",
                ".#HSsHhhhHhHH#..",
            ],
            (_, false) => [
                "....##.####.....",
                "..##hi#iiih###..",
                ".#ihiihhhihhhh#.",
                "##hhhhhHHhhHhH#.",
                ".#hhHHHsSHHHhH#.",
            ],
            (_, true) => [
                "...##.#####.....",
                ".##ih#iihhh##...",
                "#ihhiiihhhihH#..",
                ".#hhhHHhhhhhH##.",
                "#HHssSHhhHHhhH#.",
            ],
        };
        self.layer(0, y, &crown);
        match pose {
            Pose::Front => {
                self.layer(
                    0,
                    y + 5,
                    &[
                        ".#Hsl#slls#lSH#.",
                        ".#Sss#slls#ssS#.",
                        "..#SsslssllsS#..",
                        "...##SSssSS##...",
                    ],
                );
                self.expression(p, y);
            }
            Pose::Back => self.layer(
                0,
                y + 4,
                &[
                    ".#hhihhhHhhihH#.",
                    ".#HhhHhhhHhhHH#.",
                    ".#SShhhHHhhHSS#.",
                    "..#HHhHHHHHHH#..",
                    "...##HHSSHH##...",
                ],
            ),
            Pose::Profile => {
                self.layer(
                    0,
                    y + 5,
                    &[
                        ".#sl#ssHsshHHH#.",
                        ".#ss#llsSshHH#..",
                        ".#SssllsSHHHH#..",
                        "..##SSSHHHH##...",
                    ],
                );
                if p.glasses != 0 {
                    self.layer(
                        1,
                        y + 5,
                        if p.glasses <= 2 {
                            &["#..####", ".##"]
                        } else {
                            &["#mn####", "#nn#"]
                        },
                    );
                }
            }
        }
        self.locks(p.hair_style, pose, y);
        self.headwear(p.headwear, pose, y);
    }

    fn expression(&mut self, p: &PlayerAppearance, y: usize) {
        // A full dark pixel above each iris keeps light eyes readable in
        // motion. At this scale the shape of a lid sells the expression.
        match p.eyes {
            1 => self.layer(4, y + 5, &["s#....#s", "s#....#s"]),
            2 => self.layer(4, y + 5, &["##....##", "w#....#w"]),
            3 => self.layer(4, y + 5, &["s#", "##"]),
            4 => self.layer(4, y + 5, &["##....##", "ss....ss"]),
            _ => {}
        }
        if p.iris != 0 && !matches!(p.eyes, 1 | 4) {
            if p.eyes != 3 {
                self.layer(5, y + 6, &["E"]);
            }
            self.layer(10, y + 6, &["E"]);
        }
        match p.marks {
            1 => self.layer(4, y + 7, &["S.S..S.S"]),
            2 => self.layer(4, y + 7, &["pp....pp"]),
            3 => self.layer(4, y + 7, &["aa....aa"]),
            4 => self.layer(11, y + 7, &["g"]),
            _ => {}
        }
        self.layer(
            7,
            y + 7,
            &[match p.expression {
                1 => "ww",
                2 => "ll",
                3 => "##",
                4 => "#S",
                _ => "sS",
            }],
        );
        match p.glasses {
            1 => self.layer(3, y + 5, &["#..####..#", "#..#..#..#", ".##....##"]),
            2 => self.layer(3, y + 5, &["#..####..#", "#..#..#..#", "####..####"]),
            3 => self.layer(3, y + 5, &["#mn####mn#", ".nn#..nn#"]),
            4 => self.layer(3, y + 5, &["#mmmnnmmn#", "#nnnmmnnn#"]),
            _ => {}
        }
    }

    fn locks(&mut self, style: u8, pose: Pose, y: usize) {
        let side = pose == Pose::Profile;
        match style {
            1 => {
                self.layer(12, y + 4, &["HiH#", "hhH#", "HH#"]);
                if !side {
                    self.layer(0, y + 4, &["#hhH", "#Hhh", ".#H#"]);
                }
            }
            2 => {
                self.layer(
                    12,
                    y + 4,
                    &["hhH#", "ihH#", "hhH#", "HhH#", "HhH#", "HHH#", ".##"],
                );
                if !side {
                    self.layer(
                        0,
                        y + 4,
                        &["#ihH", "#ihH", "#hhH", "#hhH", "#hhH", "#HHH", ".##"],
                    );
                }
                if pose == Pose::Back {
                    self.layer(
                        3,
                        y + 5,
                        &[
                            "hihhhhihhh",
                            "hhhhhhhhhh",
                            "hhHhhHhhhH",
                            "HhhHhhHHHH",
                            "HHHHHHHHHH",
                        ],
                    );
                }
            }
            3 if !side => self.layer(2, y + 5, &["S..........S"]),
            4 => {
                if pose == Pose::Back {
                    self.layer(
                        3,
                        y + 2,
                        &[
                            "..#taA#",
                            ".#ihhhh#",
                            "#ihhhhhH#",
                            "#hhhHhhH#",
                            "#hhHhHH#",
                            "#hhHHH#",
                            ".#HH#",
                            "..##",
                        ],
                    );
                } else {
                    self.layer(
                        12,
                        y + 2,
                        &[".##", "ahh#", "AiH#", "hhH#", "#hH#", ".hH#", ".H#", "..#"],
                    );
                }
            }
            5 => {
                self.layer(
                    12,
                    y + 4,
                    &[
                        "HhH#", "Hih#", "#hhH", "#hi#", ".HH#", ".aa#", ".hH#", "..#",
                    ],
                );
                if !side {
                    self.layer(
                        0,
                        y + 4,
                        &["#hhH", "#hiH", "Hhh#", "#ih#", "#HH.", "#aa.", "#hH.", ".#"],
                    );
                }
            }
            _ => {}
        }
    }

    fn headwear(&mut self, hat: u8, pose: Pose, y: usize) {
        if matches!(hat, 1 | 2) {
            for row in &mut self.0[y..y + 4] {
                row.fill(b'.');
            }
        }
        // Contrast bill on the cap, folded cuff on the knit hat, loose
        // tails on the headband. Retain a strip of hair below each hat.
        let shape = match (hat, pose) {
            (1, Pose::Front) => [
                "....########....",
                "...#ttawaatA#...",
                "..#ttawwAaaAA#..",
                ".##vvccwccCCA#..",
                "#vcccccccCC#HH#.",
            ],
            (1, Pose::Back) => [
                "....########....",
                "...#ttaaaaaA#...",
                "..#taaaAaaaAA#..",
                "..#aaaHHHHaAA#..",
                ".#HACccvccCCA##.",
            ],
            (1, Pose::Profile) => [
                ".....#######....",
                "....#tttaaaA#...",
                "...#twaaaaaAA#..",
                ".##vvcccAAAAA#..",
                "#vcccccCHHhhHH#.",
            ],
            (2, _) => [
                ".....#tta#......",
                "....##taaA##....",
                "...#ttaataAA#...",
                "..#attaataaAA#..",
                ".#ttAAAAaaaaAA#.",
            ],
            (3, _) => [
                "................",
                "................",
                "................",
                ".#ttttaaaaaAAA#.",
                "..aaAA.....AAta#",
            ],
            _ => return,
        };
        self.layer(0, y, &shape);
        if hat == 3 {
            self.layer(14, y + 5, &["a#", "A#", ".#"]);
        }
    }

    fn walk(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        let rows = match (pose, step) {
            (Pose::Front, false) => [
                "..#vctaaaAacC#..",
                ".#vcvcCttaCcCC#.",
                ".#ccCccwaCcCCC#.",
                ".#ls#CcvccC#sS#.",
                "..##udd##ddD##..",
                "...#wrR##Rrw#...",
                "...####..####...",
            ],
            (Pose::Back, false) => [
                "..#vctaaaAacC#..",
                ".#vcvcCttaCcCC#.",
                ".#ccCcccaCcCCC#.",
                ".#ls#CcvccC#sS#.",
                "..##ddD##ddD##..",
                "...#rrR##Rrr#...",
                "...####..####...",
            ],
            (Pose::Profile, false) => [
                "...#taaaccC#....",
                "...#acvvccCC#...",
                "...#vcvccCCC#...",
                "...#cccslCCC#...",
                "...#ddDSSdD#....",
                "..#wrR##Rrr#....",
                "..####.####.....",
            ],
            (Pose::Front, true) => [
                "..#vc...........",
                ".#vvctttaacCC#..",
                "#vccCcctawwccC#.",
                "#ls#CccvccCccC#.",
                "#sS#ddD#ddD#sS#.",
                ".##.###wrR##SS#.",
                ".......####.##..",
            ],
            (Pose::Back, true) => [
                "...........cv#..",
                "..#Cccaaattcvv#.",
                ".#CcccaacCccCcc#",
                ".#CccCccvccC#sl#",
                ".#Ss#udD#ddD#Ss#",
                ".#SS##Rrr###.##.",
                "..##..####......",
            ],
            (Pose::Profile, true) => [
                "...#v...........",
                "..#taacccCC#....",
                ".#vcccvcCCcC#...",
                "#lsCccvCC#sl#...",
                "#sSdddD#DdSS#...",
                ".#wrR##.##Rrr#..",
                ".####.....####..",
            ],
        };
        self.layer(0, 9, &rows);
        let y = 9 + usize::from(step);
        match p.jacket {
            1 => self.layer(4, y, &["vt....tv", ".w....w"]),
            2 if pose == Pose::Profile => self.layer(6, y, &["wdd", "uwd"]),
            2 => self.layer(3, y, &["w........w", "w........w"]),
            3 => self.layer(5, y + 1, &["aattAA"]),
            4 if pose == Pose::Profile => {
                self.layer(7, y, &["ccCC#", ".ccCC#", "..ccCC#", "...CccC#"])
            }
            4 => self.layer(
                0,
                y,
                &[".#v..........C#.", "#cc..........CC#", "#c............C#"],
            ),
            _ => {}
        }
        let legs = if pose == Pose::Profile && step { 3 } else { 4 };
        if p.bottoms == 2 {
            self.layer(4, 12, &["udDddDdu", "DDDDDDDD"]);
        } else if p.bottoms != 0 {
            for x in legs..12 {
                let ink = &mut self.0[13][x];
                if matches!(*ink, b'd' | b'D' | b'u') {
                    *ink = if p.bottoms == 1 {
                        if *ink == b'D' { b'S' } else { b's' }
                    } else if x % 3 == 1 {
                        b'u'
                    } else {
                        b'D'
                    };
                }
            }
        }
        self.field_bag(p, pose, y);
        for row in &mut self.0[y..13] {
            match p.build {
                1 => {
                    row.copy_within(0..4, 1);
                    row.copy_within(12..16, 11);
                    row[0] = b'.';
                    row[15] = b'.';
                }
                2 => {
                    if let Some(left) = row.iter().position(|v| *v != b'.')
                        && left > 0
                        && left < 5
                    {
                        row.copy_within(left..5, left - 1);
                    }
                    if let Some(right) = row.iter().rposition(|v| *v != b'.')
                        && right < 15
                        && right > 10
                    {
                        row.copy_within(11..=right, 12);
                    }
                }
                _ => {}
            }
        }
    }

    fn field_bag(&mut self, p: &PlayerAppearance, pose: Pose, y: usize) {
        match (pose, p.bag) {
            (_, 3) => return,
            (Pose::Back, 0) => self.layer(4, y, &["BbbggbbB", "BbbbbbbB", "BBBBBBBB"]),
            (Pose::Back, 1) => self.layer(4, y, &["bb", "..bb", "....bb"]),
            (Pose::Back, _) => self.layer(6, y, &[".....b", "...bbB", "bbbgbB"]),
            (Pose::Profile, 0) => {
                self.layer(10, y - 1, &[".###", "#bbb#", "bgBbB#", "bbBBB#", "####"])
            }
            (Pose::Profile, _) => self.layer(10, y, &["b", "bbB#", "bgB#"]),
            (Pose::Front, 0) => self.layer(4, y, &["b......B", "b......B"]),
            (Pose::Front, 1) => self.layer(5, y, &[".....B", "...bb", ".bb"]),
            (Pose::Front, _) => self.layer(9, y + 1, &["bbbB", "BgBB"]),
        }
        if pose == Pose::Back && p.bag == 0 {
            self.layer(
                6,
                y + 1,
                match p.emblem {
                    0 => &[".w.", "www"],
                    1 => &["w.w", ".w."],
                    2 => &[".w.", "w.w"],
                    3 => &["ww.", "w.."],
                    4 => &[".ww", "ww."],
                    _ => &["...", "..."],
                },
            );
        }
    }

    fn cycle_pose(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        // Keep a pixel of clearance between each tire and the ground
        // outside the contact patch. The crank and the spokes advance
        // together, with the rider leaning into the handlebars.
        let rows = match (pose, step) {
            (Pose::Profile, false) => [
                "...#saatcccC#...",
                "..##sCccddD###..",
                ".#mw#dCrdac#w.#.",
                "#m.a.#crRa#a.m.#",
                "#.am.#adRa#m.a.#",
                ".#wm#.Rrw###mw#.",
                "..##........##..",
            ],
            (Pose::Profile, true) => [
                "..#v............",
                "..##saacccdD##..",
                ".#wm#cCddaa#.w#.",
                "#.ma.#rdRa#..am#",
                "#ma..#rRCa#.ma.#",
                ".#.w##..###.wm#.",
                "..##........##..",
            ],
            (_, false) => [
                "..#vctaaaAccC#..",
                ".#vCccttacccCC#.",
                ".#sl###ww###ls#.",
                "..#Ddd#mm#DdD#..",
                "...#rr#nn#dd#...",
                "....##nmm#Rr#...",
                "......#######...",
            ],
            (_, true) => [
                "..#vc...........",
                ".#vcctttacccC#..",
                ".#sl###ww###ls#.",
                "..#ddD#nn#ddD#..",
                "...#dd#mm#rr#...",
                "...#rR#nn###....",
                "...#######......",
            ],
        };
        self.layer(0, 9, &rows);
        match pose {
            Pose::Profile if p.bag != 3 => self.layer(10, 8, &[".###", "#bbB#", "bgBB#"]),
            Pose::Back => self.field_bag(p, pose, 9),
            _ => {}
        }
    }

    fn paddle(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        if pose == Pose::Profile {
            self.layer(
                0,
                9,
                &[
                    "....#taaccCC#...",
                    "##.#lscvccCC#.##",
                    "#g##dddsS####gt#",
                    ".#taaaaaaaaaat#.",
                    "..#AAbaaaabAA#..",
                    "...#BBBBBBBB#...",
                    "....########....",
                ],
            );
            if p.bag != 3 {
                self.layer(11, 8, &["###", "bgB#", "bbB#"]);
            }
            if step {
                self.layer(
                    6,
                    10,
                    &["#s#", ".#g#", "..#g#", "...#g#", "....#bb#", ".....##"],
                );
            } else {
                self.layer(
                    0,
                    10,
                    &[
                        "......#s#",
                        ".....#g#",
                        "....#g#",
                        "...#g#",
                        ".#bb#",
                        "..##",
                    ],
                );
            }
        } else {
            self.layer(
                2,
                9,
                &[
                    "#bcttaaaaCB#",
                    "#bsvcCCvcsB#",
                    "#bggggggggB#",
                    ".#baattaab#.",
                    "..#BaaaaB#..",
                    "...#AttA#...",
                    "....####....",
                ],
            );
            self.field_bag(p, pose, 9);
            if step {
                self.layer(0, 10, &["...#s#", "..#g#", ".#g#", "#bb#", "#b#", ".#"]);
            } else {
                self.layer(
                    10,
                    10,
                    &["#s#", ".#g#", "..#g#", "..#bb#", "...#b#", "....#"],
                );
            }
        }
    }
}
