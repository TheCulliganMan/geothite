//! Northstar's 16×16 field poses. Everything above the collar moves as one
//! piece so a hat, glasses or a change of stride can't move the eyes.

use super::{Canvas, PlayerAppearance};
use crate::world::map::Direction;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pose {
    Front,
    Back,
    Profile,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Travel {
    Walk,
    Cycle,
    Paddle,
}

impl PlayerAppearance {
    /// Native 16×16 field pose in row-major RGBA8.
    pub fn sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Walk, false)
    }

    /// Seated 16×16 cycling pose, alternating legs and spokes.
    pub fn bike_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Cycle, false)
    }

    /// 16×16 canoe pose. The paddle changes sides on each forward stroke.
    pub fn canoe_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Paddle, false)
    }

    /// Opposite lead foot for vertical walking or cycling, in row-major RGBA8.
    /// Side views keep the regular action pose.
    pub fn alternate_stride(&self, facing: Direction, cycling: bool) -> [u8; 1024] {
        let travel = if cycling { Travel::Cycle } else { Travel::Walk };
        self.field_pose(facing, true, travel, true)
    }

    fn field_pose(
        &self,
        facing: Direction,
        step: bool,
        travel: Travel,
        alternate: bool,
    ) -> [u8; 1024] {
        let pose = match facing {
            Direction::Down => Pose::Front,
            Direction::Up => Pose::Back,
            Direction::Left | Direction::Right => Pose::Profile,
        };
        let mut canvas = Canvas::new();
        match travel {
            Travel::Walk => canvas.walk(self, pose, step),
            Travel::Cycle => canvas.cycle_pose(self, pose, step),
            Travel::Paddle => canvas.paddle(pose, step),
        }
        if alternate && pose != Pose::Profile {
            for row in &mut canvas.0[10..] {
                row.reverse();
            }
        }
        canvas.jacket(self, pose, travel, 10);
        canvas.field_bag(self, pose, travel, 10);
        canvas.head(self, pose);
        canvas.rgba(self, facing == Direction::Right)
    }
}

impl Canvas<16, 16> {
    // There are only ten rows above the collar. Reserve a complete strip of
    // forehead under the brim and keep the locks outside both eye columns.
    fn head(&mut self, p: &PlayerAppearance, pose: Pose) {
        self.crown(p, pose);
        let rows = match pose {
            Pose::Front => [
                "..#HssssssssH#..",
                "..#HssssssssH#..",
                "..#SssssssssS#..",
                "...#ssssssss#...",
                "....##SssS##....",
            ],
            Pose::Profile => [
                "...#ssssHhhH#...",
                "...#ssssHhhH#...",
                "...#sssssSHH#...",
                "...#sssssHH#....",
                "....##ssS##.....",
            ],
            Pose::Back => [
                "..#hhhhhhhhHH#..",
                "..#hhhhhhhHHH#..",
                "..#SHhhhhHHHS#..",
                "...#HHHHHHHH#...",
                "....##HSSH##....",
            ],
        };
        self.layer(0, 5, &rows);
        self.locks(p.hair_style, pose);
        if pose != Pose::Back {
            self.face(p, pose);
        }
    }

    fn crown(&mut self, p: &PlayerAppearance, pose: Pose) {
        let rows = match (p.headwear, pose) {
            (1, Pose::Front) => [
                ".....######.....",
                "....#taaaaa#....",
                "...#taaawaaa#...",
                "..#aaaawwwAA#...",
                "..#ccccccccCC#..",
            ],
            (1, Pose::Back) => [
                ".....######.....",
                "....#taaaaa#....",
                "...#taaaaaaA#...",
                "...#aa####aA#...",
                "..#HaccccccAH#..",
            ],
            (1, Pose::Profile) => [
                ".....######.....",
                "....#taaaaa#....",
                "...#twaaaaaA#...",
                "..##wwaaaaaA#...",
                ".#vccccCCHhH#...",
            ],
            (2, _) => [
                "......####......",
                "....##ttaa##....",
                "...#ttaaaaaA#...",
                "..#cccccccccc#..",
                "..#CCCCCCCCCC#..",
            ],
            _ => match p.hair_style {
                1 => [
                    "....###.###.....",
                    "...#ihh#hhh##...",
                    "..#iihhhhhhhH#..",
                    ".#hhhhhhhhhhHH#.",
                    "..#HhhHHhhHHH#..",
                ],
                2 => [
                    ".....######.....",
                    "....#iihhhh#....",
                    "...#iihhhhhh#...",
                    "..#hhhhhhhhhH#..",
                    "..#hHHHHHHHHH#..",
                ],
                3 => [
                    "......##.##.....",
                    "....##hh#hh#....",
                    "...#iihhhhhh#...",
                    "...#hhhhhhhH#...",
                    "...#HHhHHhHH#...",
                ],
                4 => [
                    ".....######.....",
                    "....#ihhhhh##...",
                    "...#iihhhhhhh#..",
                    "...#hhhhhhhHH#..",
                    "..#HhhHHHHhhH#..",
                ],
                5 => [
                    ".....######.....",
                    "....#ihhHhh#....",
                    "...#iihhHhhh#...",
                    "..#hhhHHHhhhH#..",
                    "..#hHHHssHHhH#..",
                ],
                _ => [
                    ".....#####......",
                    "....#ihhhh##....",
                    "...#iihhhhhh#...",
                    "..#iihhhhhhhh#..",
                    "..#hhhHHssHhH#..",
                ],
            },
        };
        self.layer(0, 0, &rows);
        if matches!(p.headwear, 0 | 3) {
            match pose {
                Pose::Front if p.hair_style == 0 && p.headwear == 0 => {
                    self.layer(3, 3, &["i...HHsH..", "hh..ssss.."]);
                }
                Pose::Profile if p.hair_style == 0 && p.headwear == 0 => {
                    self.layer(2, 4, &["#HsssHhhhhH#"]);
                }
                Pose::Back => self.layer(4, 4, &["hhhhhhhh"]),
                Pose::Profile => self.layer(2, 4, &["#HsssHHhhh#"]),
                Pose::Front if p.hair_style == 4 => self.layer(7, 4, &["ss"]),
                Pose::Front => {}
            }
        }
        if p.headwear == 3 {
            self.layer(2, 3, &["#taaaaaaaaA#"]);
            self.layer(12, 4, &[".a#", ".A#", "..#"]);
        }
    }

    fn locks(&mut self, style: u8, pose: Pose) {
        let side = pose == Pose::Profile;
        // Short cuts expose the ears. Paint after the forehead and before
        // the face, so the sideburns don't cover the eyes or the glasses.
        if matches!(style, 0 | 3) {
            if side {
                self.layer(7, 5, &["HhhH", "H..H", "...H", ".HH"]);
            } else {
                if pose == Pose::Front {
                    self.layer(2, 5, &["#Hh......hH#"]);
                }
                self.layer(
                    1,
                    6,
                    &["##H........H##", "#sS........Ss#", ".##........##."],
                );
            }
        }
        match style {
            1 => {
                self.layer(11, 5, &["hhH#", ".H#"]);
                if !side {
                    self.layer(1, 5, &["#hhH", ".#H"]);
                }
            }
            2 => {
                self.layer(11, 5, &["hH#", "hH#", "hH#", "HH#", "H#", "#"]);
                if !side {
                    self.layer(2, 5, &["#ih", "#hh", "#hh", "#HH", ".#H", "..#"]);
                }
                if pose == Pose::Back {
                    self.layer(4, 7, &["hhhhhhHH", "hhhhhHHH", "HHHHHHHH"]);
                }
            }
            3 => {
                if !side {
                    self.layer(3, 5, &["S........S"]);
                } else {
                    self.layer(9, 5, &["HH#", "H#", "H#"]);
                }
            }
            4 if pose == Pose::Back => self.layer(
                5,
                4,
                &[".#aa#.", "#ihhh#", "#hhhH#", ".#hhH#", ".#hH#.", "..##.."],
            ),
            4 => self.layer(11, 3, &[".##", "aah#", "#hH#", ".#h#", ".#H#", "..#"]),
            5 => {
                self.layer(11, 5, &["Hh#", ".h#", ".h#", "Hh#", "aA#", "H#", "#"]);
                if !side {
                    self.layer(
                        0,
                        5,
                        &["..#hH", "..#h", "..#h", "..#hH", "..#aA", "...#H", "....#"],
                    );
                }
            }
            _ => {}
        }
    }

    fn face(&mut self, p: &PlayerAppearance, pose: Pose) {
        let side = pose == Pose::Profile;
        // Small, upright eyes stand apart from the fringe in every hat.
        let (left, right) = match p.eyes {
            1 => ([".#", "wE"], ["#.", "Ew"]),
            2 => (["##", "wE"], ["##", "Ew"]),
            3 => (["..", "##"], ["#.", "E."]),
            4 => (["w#", ".#"], ["#w", "#."]),
            _ if p.skin >= 4 => (["w#", ".E"], ["#w", "E."]),
            _ => ([".#", ".E"], ["#.", "E."]),
        };
        if side {
            self.layer(5, 6, &right);
            self.layer(8, 6, &["ss", "SH"]);
        } else {
            self.layer(5, 6, &left);
            self.layer(9, 6, &right);
        }
        let cheek = if side { 6 } else { 10 };
        match p.marks {
            1 => {
                self.layer(cheek, 8, &["S.S"]);
                if !side {
                    self.layer(4, 8, &["S.S"]);
                }
            }
            2 | 3 => {
                let mark = if p.marks == 2 { "pp" } else { "aa" };
                self.layer(cheek, 8, &[mark]);
                if !side {
                    self.layer(4, 8, &[mark]);
                }
            }
            4 => self.layer(cheek, 8, &["g"]),
            _ => {}
        }
        if side {
            self.layer(
                4,
                8,
                &[match p.expression {
                    1 => "ww",
                    2 => ".S",
                    3 => "##",
                    4 => "#p",
                    _ if p.skin >= 4 => "#.",
                    _ => "S.",
                }],
            );
        } else {
            self.layer(
                6,
                8,
                &[match p.expression {
                    1 => "SwwS",
                    2 => ".#..",
                    3 => "S##S",
                    4 => ".#p.",
                    _ if p.skin >= 4 => ".##.",
                    _ => ".BB.",
                }],
            );
        }
        match (p.glasses, side) {
            // A single bridge leaves the nose visible and the lower rims
            // stop at the cheeks. A wink still needs both pixels of its lid.
            (1 | 2, false) => {
                let round = p.glasses == 1;
                let upper = if round { ".kknnkk." } else { "nmnnnnmn" };
                let lower = if round { "k......k" } else { "n......n" };
                self.layer(4, 5, &[upper, "n......n", lower]);
                if p.eyes != 3 {
                    self.layer(5, 6, &["w", "w"]);
                }
                self.layer(10, 6, &["w", "w"]);
            }
            (1, true) => self.layer(4, 5, &[".kk", "n.wnnn", "k.wk"]),
            (2, true) => self.layer(4, 5, &["nmnn", "n.wnnn", "n.wn"]),
            (3, false) => self.layer(4, 6, &["#m####m#", ".nn..nn."]),
            (3, true) => self.layer(4, 6, &["#m#nnn", "nnn"]),
            (4, false) => self.layer(4, 6, &["#mmnnmm#", "#nnnnnn#"]),
            (4, true) => self.layer(4, 6, &["#mmnnn", "#nnn#"]),
            _ => {}
        }
    }

    fn walk(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        let rows = match (pose, step) {
            (Pose::Front, false) => [
                "...#vccaaacc#...",
                "..#ccCccaccCc#..",
                "..#ssCccccCss#..",
                "...##ddDDdd##...",
                "....#rr##rr#....",
                "....###..###....",
            ],
            (Pose::Back, false) => [
                "...#cccccccc#...",
                "..#ccCccccCcc#..",
                "..#ssCCCCCCss#..",
                "...##ddDDdd##...",
                "....#rR##Rr#....",
                "....###..###....",
            ],
            (Pose::Profile, false) => [
                "....#aacccc#....",
                "....#cCcvC#.....",
                "....#cCssC#.....",
                "....#dD##D#.....",
                "...#rrR#.R#.....",
                "...####.##......",
            ],
            (Pose::Front, true) => [
                "...#ccaaaaac#...",
                "..#ssCccaccC#...",
                "...##CcccccCc#..",
                "...##dD#dd#ss#..",
                "....###rrR###...",
                ".......###......",
            ],
            (Pose::Back, true) => [
                "...#ccaaaacc#...",
                "...#CccccCccC#..",
                "..#ccCccccCss#..",
                "..#ss#dd#Dd##...",
                "...###Rrr###....",
                "......###.......",
            ],
            (Pose::Profile, true) => [
                "....#aacccC#....",
                "....#cccvcC#....",
                "...#ssCcccCs#...",
                "...#ddD##dd#....",
                "..#rrR#..#rrR#..",
                "..####....###...",
            ],
        };
        self.layer(0, 10, &rows);
        match p.bottoms {
            1 => {
                for ink in &mut self.0[13] {
                    if matches!(*ink, b'd' | b'D') {
                        *ink = b's';
                    }
                }
            }
            2 => self.layer(4, 13, &["DddddddD"]),
            3 => self.layer(5, 13, &["u....u"]),
            _ => {}
        }
        // Pull in the sleeve edges only. The boots, bag and collar are
        // registered to the same centre line for all three builds.
        for row in &mut self.0[10..=12] {
            match p.build {
                1 => {
                    row.copy_within(1..5, 2);
                    // The far sleeve ends a pixel earlier in profile.
                    let edge = if pose == Pose::Profile { 10 } else { 11 };
                    row.copy_within(edge..15, edge - 1);
                }
                2 => {
                    row.copy_within(2..6, 1);
                    row.copy_within(10..14, 11);
                }
                _ => {}
            }
        }
    }

    fn jacket(&mut self, p: &PlayerAppearance, pose: Pose, travel: Travel, y: usize) {
        let side = pose == Pose::Profile;
        let x = if side { 5 } else { 6 };
        let collar = match p.jacket {
            1 => "CaaC",
            2 => "wccw",
            3 => "ccac",
            4 => "aaga",
            5 => "Ccvc",
            _ => "aaaa",
        };
        self.layer(x, y, &[collar]);
        if travel != Travel::Walk {
            return;
        }
        match p.jacket {
            1 => self.layer(x, y + 1, &["w..w"]),
            2 if side => self.layer(x + 1, y + 1, &["w.w"]),
            2 => self.layer(4, y + 1, &["w......w"]),
            3 => self.layer(x - 1, y + 1, &["aaaaaa"]),
            4 if side => self.layer(9, y, &["cC#", "ccC#", "cccC#", "CCCCC#"]),
            4 => self.layer(1, y, &["..c........c", ".cc........cc", "#c..........c#"]),
            5 => self.layer(x, y + 1, &["..v"]),
            _ => {}
        }
    }

    fn field_bag(&mut self, p: &PlayerAppearance, pose: Pose, travel: Travel, y: usize) {
        if p.bag == 3 {
            return;
        }
        match (pose, p.bag) {
            (Pose::Back, 0) => {
                self.layer(5, y, &["BbbbbB", "BbbbbB", "BBBBBB"]);
                let patch = match p.emblem {
                    0 => [".g.", "ggg", ".g."],
                    1 => ["w.w", "www", ".w."],
                    2 => [".w.", "www", ".g."],
                    3 => [".ww", "w..", ".ww"],
                    4 => [".ww", "ww.", "w.."],
                    _ => return,
                };
                self.layer(6, y, &patch);
            }
            (Pose::Back, 1) | (Pose::Front, 1) => self.layer(5, y, &["....BB", "..bb", "bb"]),
            (Pose::Back, 2) | (Pose::Front, 2) if travel == Travel::Walk => {
                self.layer(9, y + 1, &["bgb", "BBB"]);
            }
            (Pose::Profile, 0) if travel == Travel::Walk => {
                self.layer(10, y - 1, &[".##", "#bb#", "#bb#", "#BB#", ".##"]);
            }
            (Pose::Profile, _) => self.layer(10, 9, &[".##", "#bb#", "#BB#"]),
            (Pose::Front, 0) => self.layer(5, y, &["b....b", "B....B"]),
            _ => {}
        }
    }

    fn cycle_pose(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        // Keep both rims clear of the moving pedals and the shadows of the shoes.
        if pose == Pose::Profile {
            self.layer(
                0,
                9,
                &[
                    "..##.#vcccC#....",
                    "..#ssCccccC##...",
                    ".#na#ccddD##nn#.",
                    "#..a.#addA#..a.#",
                    "#.mg.#aDa.#.gm.#",
                    ".#..#aaaAAa#..#.",
                    "..###......###..",
                ],
            );
            if step {
                self.layer(5, 11, &["cdD", "#dd", "#rR", ".##"]);
            } else {
                self.layer(6, 12, &[".dD", ".dD", "rrR#", "###"]);
            }
        } else {
            self.layer(
                0,
                9,
                &[
                    "....#aaaaaa#....",
                    "...#vccccccC#...",
                    "..#ccCccccCcc#..",
                    "..#ss######ss#..",
                    "...#dd#mm#dd#...",
                    "....###nn###....",
                    "......####......",
                ],
            );
            if pose == Pose::Back {
                self.layer(4, 12, &["cdD##Ddc"]);
            }
            self.layer(
                4,
                13,
                if step {
                    &["rr....dd", "##....Rr", "......##"]
                } else {
                    &["dd....rr", "rR....##", "##......"]
                },
            );
        }
        if p.bottoms == 1 {
            for ink in self.0[12..=13].iter_mut().flatten() {
                if *ink == b'd' {
                    *ink = b's';
                }
            }
        }
    }

    fn paddle(&mut self, pose: Pose, step: bool) {
        if pose == Pose::Profile {
            self.layer(
                0,
                9,
                &[
                    "....#aaaccC#....",
                    "...#scccvccC#...",
                    "##.#dddssccC#.##",
                    "#tg##########gt#",
                    ".#aaaaaaaaaaaa#.",
                    "..#AAAAAAAAAA#..",
                    "...##########...",
                ],
            );
        } else {
            self.layer(
                0,
                9,
                &[
                    "....#aaaaaa#....",
                    "...#vccccccC#...",
                    "..#ssccccccss#..",
                    "..#gggggggggg#..",
                    "...#taaaaaaA#...",
                    "....#taaaaA#....",
                    ".....######.....",
                ],
            );
        }
        if step {
            self.layer(
                8,
                10,
                &["#s#", ".#g#", "..#g#", "...#g#", "....#bb#", ".....##"],
            );
        } else {
            self.layer(
                0,
                10,
                &[".....#s#", "....#g#", "...#g#", "..#g#", "#bb#", ".##"],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Palette;
    use super::{Direction, PlayerAppearance};

    fn check_eyes(look: &PlayerAppearance, facing: Direction, columns: &[usize]) {
        let palette = Palette::from(*look);
        let image = look.sprite(facing, false);
        let (pixels, _) = image.as_chunks::<4>();
        for &x in columns {
            let wink = look.eyes == 3 && x == 6;
            let eye = if wink { 7 } else { 6 };
            assert_eq!(pixels[5 * 16 + x], palette.pixel(b's'), "{look:?}");
            assert_eq!(pixels[eye * 16 + x], palette.pixel(b'#'), "{look:?}");
        }
    }

    #[test]
    fn every_fringe_and_brim_leaves_room_for_the_eyes() {
        let mut look = PlayerAppearance::default();
        for _ in PlayerAppearance::CHOICES[0] {
            for _ in PlayerAppearance::CHOICES[1] {
                for _ in PlayerAppearance::CHOICES[3] {
                    for _ in PlayerAppearance::CHOICES[6] {
                        check_eyes(&look, Direction::Down, &[6, 9]);
                        check_eyes(&look, Direction::Left, &[5]);
                        check_eyes(&look, Direction::Right, &[10]);
                        look.cycle(6, 1);
                    }
                    look.cycle(3, 1);
                }
                look.cycle(1, 1);
            }
            look.cycle(0, 1);
        }
    }

    #[test]
    fn bike_profile_keeps_both_wheels_open_through_each_pedal_stroke() {
        let look = PlayerAppearance::default();
        for facing in [Direction::Left, Direction::Right] {
            let idle = look.bike_sprite(facing, false);
            let step = look.bike_sprite(facing, true);
            let pixels = idle.as_chunks::<4>().0;
            let moving = step.as_chunks::<4>().0;
            for x in [0, 1, 2, 3, 4, 11, 12, 13, 14, 15] {
                for y in 11..16 {
                    let i = y * 16 + x;
                    assert_eq!(pixels[i], moving[i], "moving rim at {x}, {y}");
                }
            }
            for x in [1, 14] {
                assert_eq!(pixels[13 * 16 + x][3], 0);
            }
            assert_ne!(pixels[14 * 16 + 7], moving[14 * 16 + 7]);
        }
    }

    #[test]
    fn clear_glasses_separate_the_eyes_and_leave_the_mouth_uncovered() {
        for glasses in [1, 2] {
            let look = PlayerAppearance {
                skin: 4,
                hair_style: 1,
                hair_color: 1,
                glasses,
                ..PlayerAppearance::default()
            };
            let bare = PlayerAppearance { glasses: 0, ..look };
            let palette = Palette::from(look);
            let front = look.sprite(Direction::Down, false);
            let (pixels, _) = front.as_chunks::<4>();
            for y in [6, 7] {
                for x in [5, 10] {
                    assert_eq!(pixels[y * 16 + x], palette.pixel(b'w'));
                }
                for x in [7, 8] {
                    assert_eq!(pixels[y * 16 + x], palette.pixel(b's'));
                }
            }
            for direction in [Direction::Down, Direction::Left, Direction::Right] {
                let mouth = 8 * 16 * 4..9 * 16 * 4;
                assert_eq!(
                    look.sprite(direction, false)[mouth.clone()],
                    bare.sprite(direction, false)[mouth]
                );
            }
        }
    }

    #[test]
    fn field_frames_use_solid_pixels_and_hold_the_head_still() {
        let look = PlayerAppearance {
            hair_style: 5,
            headwear: 1,
            eyes: 4,
            build: 1,
            ..PlayerAppearance::default()
        };
        for facing in [
            Direction::Down,
            Direction::Left,
            Direction::Up,
            Direction::Right,
        ] {
            let idle = look.sprite(facing, false);
            for frame in [
                idle,
                look.sprite(facing, true),
                look.alternate_stride(facing, false),
                look.bike_sprite(facing, false),
                look.bike_sprite(facing, true),
                look.alternate_stride(facing, true),
                look.canoe_sprite(facing, false),
                look.canoe_sprite(facing, true),
            ] {
                assert!(
                    frame
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|pixel| matches!(pixel[3], 0 | 255))
                );
                assert_eq!(frame[..9 * 16 * 4], idle[..9 * 16 * 4]);
            }
            if matches!(facing, Direction::Up | Direction::Down) {
                assert_ne!(
                    look.sprite(facing, true),
                    look.alternate_stride(facing, false)
                );
                assert_ne!(
                    look.bike_sprite(facing, true),
                    look.alternate_stride(facing, true)
                );
            }
        }
    }
}
