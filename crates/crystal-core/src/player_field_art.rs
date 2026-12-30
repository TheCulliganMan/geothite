//! Northstar's 16×16 field poses. Everything above the collar moves as one
//! piece so a hat, glasses or a change of stride can't move the eyes.

use super::{Canvas, PlayerAppearance};
use crate::world::map::Direction;

#[path = "player_field_gestures.rs"]
mod gestures;
pub use gestures::FieldGesture;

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

    /// A blink or a brief adjustment of the collar, in standing 16×16 RGBA8.
    /// The eyes stay behind their rims and the feet stay planted.
    pub fn resting_sprite(&self, facing: Direction, blink: bool, collar: bool) -> [u8; 1024] {
        let (mut canvas, pose) = self.dressed(facing, false, Travel::Walk, false);
        if blink && pose != Pose::Back && !matches!(self.glasses, 3 | 4) {
            let clear = matches!(self.glasses, 1 | 2);
            canvas.layer(5, 6, &[if clear { "ws" } else { "ls" }, "##", "ss"]);
            if pose == Pose::Front {
                canvas.layer(9, 6, &[if clear { "sw" } else { "sl" }, "##", "ss"]);
            }
        }
        if collar {
            match pose {
                Pose::Front => canvas.layer(2, 10, &[".#ls#", "#vcC#", "#Cc#"]),
                Pose::Back => canvas.layer(2, 9, &[".#s#", "#vc#", "#cC#"]),
                Pose::Profile => canvas.layer(3, 10, &["#ls#", "#Ccv#", ".#CC#"]),
            }
        }
        canvas.rgba(self, facing == Direction::Right)
    }

    /// Seated 16×16 cycling pose, alternating legs on the pedals.
    pub fn bike_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Cycle, false)
    }

    /// 16×16 canoe pose. The paddle changes sides on each forward stroke.
    pub fn canoe_sprite(&self, facing: Direction, walking: bool) -> [u8; 1024] {
        self.field_pose(facing, walking, Travel::Paddle, false)
    }

    /// Fishing pose without the rod, line or paddle. The angler can lean back
    /// to set the hook, lean into a cast or hold the rod steady at rest.
    pub fn angler_sprite(&self, facing: Direction, seated: bool, lean: i8) -> [u8; 1024] {
        let travel = if seated { Travel::Paddle } else { Travel::Walk };
        let (mut canvas, pose) = self.dressed(facing, false, travel, false);
        let lean = lean.signum();
        // Anchor the boots and the entire gunwale. Move the head and coat
        // together, so even asymmetric hair and glasses keep their registration.
        if pose == Pose::Profile && lean != 0 {
            for row in &mut canvas.0[..11] {
                if lean > 0 && row[0] == b'.' {
                    row.rotate_left(1);
                } else if lean < 0 && row[15] == b'.' {
                    row.rotate_right(1);
                }
            }
        } else if lean > 0 {
            // Drop a shoulder into the cast. Never shift the canoe or the
            // soles of the boots along with the upper body.
            canvas.0.copy_within(..10, 1);
            canvas.0[0].fill(b'.');
        }
        match pose {
            Pose::Profile => {
                let x = (2 - lean) as usize;
                canvas.layer(x, 10, &["#vccC#", "ls#vcC#", "#S###"]);
                if !seated {
                    canvas.layer(4, 13, &["#ud#Dd#", "#or##Rr#", ".##..##"]);
                }
            }
            Pose::Front => {
                match lean {
                    -1 => canvas.layer(1, 9, &[".##ls##", "#vcaasS#..Cc#", "#ccC##lsavc#", ".####.#####"]),
                    1 => canvas.layer(1, 11, &["#vC.......Cc#", "#caals##lscc#", ".##########"]),
                    _ => canvas.layer(2, 10, &["#vC......Cc#", "#ccls##lscc#", ".##########"]),
                }
                if !seated {
                    canvas.layer(4, 13, &["#ud##Dd#", "#or##rR#", ".##..##"]);
                }
            }
            Pose::Back => {
                match lean {
                    -1 => canvas.layer(0, 7, &[".##", "#ls#", "#aa#.......#s#", ".#vc#......#cC#", "..#C........C#"]),
                    1 => canvas.layer(0, 10, &["#ls#.......#s#", "#avc#......#cC#", ".#cC........C#"]),
                    _ => canvas.layer(1, 9, &[".#s#......#s#", "#vc#......#cC#", "#cC........C#"]),
                }
            }
        }
        canvas.rgba(self, facing == Direction::Right)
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
        let (mut canvas, _) = self.dressed(facing, step, travel, alternate);
        if travel == Travel::Paddle {
            canvas.paddle(step);
        }
        canvas.rgba(self, facing == Direction::Right)
    }

    fn dressed(
        &self,
        facing: Direction,
        step: bool,
        travel: Travel,
        alternate: bool,
    ) -> (Canvas<16, 16>, Pose) {
        let pose = match facing {
            Direction::Down => Pose::Front,
            Direction::Up => Pose::Back,
            Direction::Left | Direction::Right => Pose::Profile,
        };
        let mut canvas = Canvas::new();
        match travel {
            Travel::Walk => canvas.walk(self, pose, step),
            Travel::Cycle => canvas.cycle_pose(self, pose, step),
            Travel::Paddle => canvas.canoe(pose),
        }
        if alternate && pose != Pose::Profile {
            for row in &mut canvas.0[10..] {
                row.reverse();
            }
        }
        canvas.jacket(self, pose, travel, 10);
        canvas.field_bag(self, pose, travel, 10);
        canvas.head(self, pose);
        (canvas, pose)
    }
}

impl Canvas<16, 16> {
    // Each cut has its own silhouette below the brim, even with headwear.
    // Keep the two eye anchors clear under the bangs in every direction.
    fn head(&mut self, p: &PlayerAppearance, pose: Pose) {
        let rows = match (p.hair_style, pose) {
            // Both shaved styles expose the temples and the nape.
            (6 | 7, Pose::Front) => [
                "..#slHHllHHsS#..",
                "..#lssssssssS#..",
                ".#sllsssssslsS#.",
                ".#sSlsssssslSs#.",
                "..##sllsslls##..",
                "....##ssss##....",
            ],
            (6 | 7, Pose::Profile) => [
                "..#sHHHllsssS#..",
                "..#lssssssssS#..",
                "...#llsslssSS#..",
                "..#llssSsSSSS#..",
                "...#lssssSSS#...",
                "....#sssS###....",
            ],
            (6 | 7, Pose::Back) => [
                "..#lllllssssS#..",
                "..#lllssssssS#..",
                ".#slssssssssSS#.",
                ".#sSSssssssSSs#.",
                "..##SSSSSSSS##..",
                "....##ssss##....",
            ],
            // Curls
            (1, Pose::Front) => [
                ".#iihhHhhHhihh#.",
                "#jhhHssHhssiihH#",
                "#ihHlsssssslhHH#",
                ".#hHlsssssslhH#.",
                ".#HHslssslssHH#.",
                "..###assssA###..",
            ],
            (1, Pose::Profile) => [
                ".#iihhHhhHhihh#.",
                "#jhhHssHhihhiih#",
                "#ih#lssHhlshhhH#",
                ".##lsssHssShHH#.",
                "...#lsslsHHhHh#.",
                "....#sssaA####..",
            ],
            (1, Pose::Back) => [
                ".#iihhHhhHhihh#.",
                "#jhhHhhHhhhhiih#",
                "#ihhhHhhHHhhHhH#",
                ".#hHHhhHhHHhhH#.",
                ".#HHhhHHHHHhHH#.",
                "..###tataaA###..",
            ],
            // Bob
            (2, Pose::Front) => [
                "..#hhhhhHhhhH#..",
                "..#ihssHsssah#..",
                "..#issssssssh#..",
                "..#hssssssssh#..",
                "..#hssllllssH#..",
                "..#HH#ssss#Hh#..",
            ],
            (2, Pose::Profile) => [
                "..#hhhhhHhhhH#..",
                "..#ihsshaihih#..",
                "..##lsshhhhhh#..",
                "..#slssHhhhhh#..",
                "...#lssHhhhhH#..",
                "....#sss#HHHH#..",
            ],
            (2, Pose::Back) => [
                "..#hhhhhHhhhH#..",
                "..#iihhhhhhih#..",
                "..#ihhhhhhhhh#..",
                "..#hhhhhhhhhh#..",
                "..#hhHhhhhHhh#..",
                "..#HHHHHHHHHH#..",
            ],
            // Crop
            (3, Pose::Front) => [
                "..#hHhHhhHhHH#..",
                "..#hSssHsssSH#..",
                "..#slssssssls#..",
                "..#slssssssls#..",
                "...#sllsslls#...",
                "....#assssA#....",
            ],
            (3, Pose::Profile) => [
                "..#hHhHhhHhHH#..",
                "..#hSssHhHHHH#..",
                "...#sssHslsHH#..",
                "..#slsssssSHH#..",
                "...#lsslsSHH#...",
                "....#sssaA##....",
            ],
            (3, Pose::Back) => [
                "..#hhhihhhhhH#..",
                "..#hhhhHhhHHH#..",
                "..#shhHHHHHHs#..",
                "..#sSHHHHHHSs#..",
                "...#SHHSSHHS#...",
                "....#tataaA#....",
            ],
            // Ponytail
            (4, Pose::Front) => [
                "..#hhhiHHhihHa##",
                "..#ihssHhssHahi#",
                ".#hHlssssssl#hh#",
                ".#hHlssssssl#Hh#",
                "..#hSllsslls#hh#",
                "...##assssA####.",
            ],
            (4, Pose::Profile) => [
                "..#hhhiHHhihHa##",
                "..#ihsshhihHahi#",
                "..##lssHhlsh#hh#",
                "..#slssHssSH#Hh#",
                "...#lsslsHHH#hh#",
                "....#sssaA##.##.",
            ],
            (4, Pose::Back) => [
                "..#hhHhaathHh#..",
                "..#ihi#hhh#hh#..",
                "..#hh#ijhhh#HH#.",
                "..#HH#ihhhH#HH#.",
                "...#H#hhhH##H#..",
                "....##HhhH##....",
            ],
            // Braids
            (5, Pose::Front) => [
                "..#hhhHssHhhH#..",
                "..#ihSssssShh#..",
                ".#ihsssssssshH#.",
                ".#hhsssssssshH#.",
                "..#hsSllllssh#..",
                ".#ihH#ssss#hhH#.",
            ],
            (5, Pose::Profile) => [
                "..#hhhHhhHhhH#..",
                "..#ihsshhhihH#..",
                "..##lssHhlsHH#..",
                "..#slssHssShH#..",
                "...#lsslsHhh#...",
                "....#sss#HihH#..",
            ],
            (5, Pose::Back) => [
                "..#hhhihHhihH#..",
                "..#ihhhhHhhhH#..",
                ".#ihHhhHhhHHhH#.",
                ".#hhHhhHhHHHhH#.",
                "..#hH#HHHH#Hh#..",
                ".#ihH#aaaa#hhH#.",
            ],
            // Sweep
            (_, Pose::Front) => [
                ".#hHhHHhHhhHh#..",
                "#ihhHsshHsshih#.",
                ".#hHssssssssHH#.",
                ".#hHlsssssslHHh#",
                "..#hSllssllsH##.",
                "...##assssA##...",
            ],
            (_, Pose::Profile) => [
                ".#hhHhHhihihhH#.",
                ".#hHHsshjihhhh#.",
                "..##lssHhlsHhHh#",
                "..#lsssHssShHH#.",
                "...#lsslsHHhhH#.",
                "....#sssaAH##...",
            ],
            (_, Pose::Back) => [
                ".#hhhhhihhhih#..",
                "#ihhhHhhHhhhhH#.",
                ".#hhHHihhHhHhH#.",
                ".#hHhhHhhHHHHHh#",
                "..#hHHH##HhHH##.",
                "...##taaaaA##...",
            ],
        };
        self.layer(0, 4, &rows);
        self.crown(p, pose);
        if p.hair_style == 7 {
            self.high_tail(p.headwear, pose);
        }
        if pose != Pose::Back {
            self.face(p, pose);
        }
        if p.hair_style == 5 {
            // The braids lie on top of the shoulders and backpack straps.
            if pose == Pose::Profile {
                self.layer(9, 10, &["#at#", ".#H#", "..#"]);
            } else {
                self.layer(2, 10, &["#ta#....#ta#", "#H#......#H#"]);
            }
        }
    }

    fn high_tail(&mut self, hat: u8, pose: Pose) {
        if pose == Pose::Back {
            self.layer(
                6,
                0,
                &[
                    ".##", "#ta#", "#ijh#", "#ihH#", ".#hhH#", "..#hH#", "...#H#", "....#",
                ],
            );
            return;
        }
        // The fall turns inwards over the shoulder in the front view.
        self.layer(
            7,
            0,
            &[
                ".######",
                "#tahjih#",
                ".##HHhih#",
                ".....#hh#",
                "......#h#",
                "......#h#",
                "......#h#",
                "......#H#",
            ],
        );
        if !matches!(hat, 1 | 2) {
            self.layer(7, 2, &["#hH#", ".##"]);
        }
        if pose == Pose::Front {
            self.layer(10, 8, &["..#hH#", ".#ihH#", ".#hh#", "#hH#", ".##"]);
        } else {
            self.layer(12, 8, &["#hH#", "#hH#", "###"]);
        }
    }

    fn crown(&mut self, p: &PlayerAppearance, pose: Pose) {
        let shaved = matches!(p.hair_style, 6 | 7);
        match (p.headwear, pose) {
            (1, Pose::Front) => self.layer(
                0,
                0,
                &[
                    ".....######.....",
                    "...##ttwwaa##...",
                    "..#taawggwaaA#..",
                    "..#cvccwwccCC#..",
                    if shaved {
                        "...CCCCCCCCCC..."
                    } else {
                        "...HHHHHHHHHH..."
                    },
                ],
            ),
            (1, Pose::Profile) => self.layer(
                0,
                0,
                &[
                    ".....######.....",
                    "...##twwaaa##...",
                    "..#ttwggaaaaA#..",
                    if shaved {
                        "..#vcwwcCaaAA#.."
                    } else {
                        "..#vcwwcCahhH#.."
                    },
                    if shaved {
                        "##ccccCC........"
                    } else {
                        "##ccccHH........"
                    },
                    ".###............",
                ],
            ),
            (1, Pose::Back) => self.layer(
                0,
                0,
                &[
                    ".....######.....",
                    "...##taaaaa##...",
                    "..#taaAAAAaAA#..",
                    if shaved {
                        "..#taA#ss#aaa#.."
                    } else {
                        "..#taA#hh#aaa#.."
                    },
                    "...aavvvvvcaa...",
                ],
            ),
            (2, _) => self.layer(
                0,
                0,
                &[
                    ".....####.......",
                    "....#wwqa###....",
                    "...#ttaaawAA#...",
                    "..#vvccawgwAC#..",
                    "..#vCccCqwCCC#..",
                ],
            ),
            _ => {
                let hair = match p.hair_style {
                    6 | 7 => [
                        "................",
                        ".....######.....",
                        "...##llllss##...",
                        "..#lwwllllssS#..",
                    ],
                    1 => [
                        "....###.###.....",
                        "..##iih#ijh##...",
                        ".#jhhHhihHhih#..",
                        ".#hiHijiHhhHH#..",
                    ],
                    2 => [
                        ".....######.....",
                        "....#ihhhhh#....",
                        "...#iihhhhhH#...",
                        "..#ijiihiihhH#..",
                    ],
                    3 => [
                        "......#..##.....",
                        "....##h##hH#....",
                        "...#ijhhihhh#...",
                        "..#ihhihhhHhH#..",
                    ],
                    4 => [
                        ".....######.....",
                        "....#ihhhhh##...",
                        "...#iihhiihhH#..",
                        "..#ijhhhiihhH#..",
                    ],
                    5 => [
                        ".....######.....",
                        "....#ihhHhh#....",
                        "...#ijhhHihh#...",
                        "..#ihHihHihHh#..",
                    ],
                    _ => [
                        ".....###...#....",
                        "....#hhh###h#...",
                        "...#iijhhihH#...",
                        ".##ijjhhhhhih#..",
                    ],
                };
                self.layer(0, 0, &hair);
                if p.headwear == 3 {
                    self.layer(2, 3, &["#ttaaaaaaaA#", "...........a#", "...........A#"]);
                }
            }
        }
    }

    fn face(&mut self, p: &PlayerAppearance, pose: Pose) {
        let side = pose == Pose::Profile;
        // A full upper lash, one catchlight and a dark pupil leave room
        // for the iris even on the deepest skin tones.
        let (left, right) = match p.eyes {
            // Taper the soft lash with the iris shadow. The lit lower edge
            // keeps the eye round in profile without covering the cheek.
            1 => (["E#", "w#", "Ie"], ["#E", "#w", "eI"]),
            2 => (["##", "#E", "eI"], ["##", "E#", "Ie"]),
            3 => (["..", "##", ".."], ["##", "#w", "#e"]),
            4 => ([".#", "#.", ".."], ["#.", ".#", ".."]),
            _ => (["##", "w#", "e#"], ["##", "#w", "#e"]),
        };
        if !matches!(p.glasses, 3 | 4) {
            if side {
                self.layer(5, 6, &right);
            } else {
                self.layer(5, 6, &left);
                self.layer(9, 6, &right);
            }
        }
        let cheek = if side { 7 } else { 11 };
        match p.marks {
            1 => {
                self.layer(cheek, 8, &["S"]);
                if !side {
                    self.layer(4, 8, &["S"]);
                }
            }
            2 | 3 => {
                let mark = if p.marks == 2 { "pp" } else { "aa" };
                self.layer(cheek - 1, 8, &[mark]);
                if !side {
                    self.layer(4, 8, &[mark]);
                }
            }
            4 => self.layer(cheek, 8, &["g"]),
            _ => {}
        }
        let (front, profile) = match p.expression {
            1 => ("ww", "w"),
            2 => ("S.", "S"),
            3 => ("##", "#"),
            4 => ("#p", "p"),
            _ => ("..", "."),
        };
        if side {
            self.layer(4, 8, &[profile]);
        } else {
            self.layer(7, 8, &[front]);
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
            (4, false) => self.layer(4, 6, &["#mmvnmm#", "#nnnnnn#"]),
            (4, true) => self.layer(4, 6, &["#mmnnn", "#nnn#"]),
            _ => {}
        }
    }

    fn walk(&mut self, p: &PlayerAppearance, pose: Pose, step: bool) {
        let rows = match (pose, step) {
            (Pose::Front, false) => [
                "...#vcctaacC#...",
                "..#vcCcwgcCCc#..",
                "..#ls#ccac#sS#..",
                "...##ddDDdd##...",
                "....#RR##RR#....",
                ".....##..##.....",
            ],
            (Pose::Back, false) => [
                "...#vctaaacC#...",
                "..#vcCccccCCc#..",
                "..#ls#CCCC#sS#..",
                "...##ddDDdd##...",
                "....#RR##RR#....",
                ".....##..##.....",
            ],
            (Pose::Profile, false) => [
                "....#taavcc#....",
                "....#cCvcCC#....",
                "....#c#lsC#.....",
                "....#dd##d#.....",
                ".....#RR##......",
                "......##........",
            ],
            (Pose::Front, true) => [
                "...#vctaaacC#...",
                "..#ls#cwgcCc#...",
                "..#ss#ccac#cC#..",
                "...##dD#ud#sS#..",
                ".....###RR#.....",
                "........##......",
            ],
            (Pose::Back, true) => [
                "...#vctaaacC#...",
                "...#vccccCCcC#..",
                "..#vcCCCCC#sS#..",
                "..#ls#ud#Dd##...",
                ".....#RR###.....",
                "......##........",
            ],
            (Pose::Profile, true) => [
                "....#taacvC#....",
                "...#lsvvcC#.....",
                "...#ss#ccC#.....",
                "....#ddD#dd#....",
                "....#RR###R#....",
                ".....##.........",
            ],
        };
        self.layer(0, 10, &rows);
        match p.bottoms {
            1 => {
                for ink in &mut self.0[13] {
                    if matches!(*ink, b'd' | b'D' | b'u') {
                        *ink = b's';
                    }
                }
            }
            2 => self.layer(4, 13, &["#udDddD#"]),
            3 => {
                for ink in &mut self.0[13] {
                    if *ink == b'd' {
                        *ink = b'u';
                    }
                }
            }
            _ => {}
        }
    }

    fn sleeves(&mut self, build: u8, pose: Pose) {
        // Pull in the sleeve edges only. The boots, bag and collar are
        // registered to the same centre line for all three builds.
        for row in &mut self.0[10..=12] {
            match build {
                1 => {
                    row.copy_within(1..5, 2);
                    if pose != Pose::Profile {
                        row.copy_within(11..15, 10);
                    }
                }
                2 => {
                    row.copy_within(2..6, 1);
                    if pose != Pose::Profile {
                        row.copy_within(10..14, 11);
                    }
                }
                _ => {}
            }
        }
    }

    fn jacket(&mut self, p: &PlayerAppearance, pose: Pose, travel: Travel, y: usize) {
        let side = pose == Pose::Profile;
        let x = if side { 5 } else { 6 };
        let collar = match p.jacket {
            1 => "CtaC",
            2 => "wcaq",
            3 => "tvac",
            4 => "tagA",
            5 => "Cavc",
            _ => "taaA",
        };
        self.layer(x, y, &[collar]);
        if travel != Travel::Walk {
            return;
        }
        match p.jacket {
            1 => self.layer(x, y + 1, &["w..w"]),
            2 if side => self.layer(x + 1, y + 1, &["w.w"]),
            2 => self.layer(4, y + 1, &["w......w"]),
            3 if side => self.layer(x, y + 1, &["tawg"]),
            3 => self.layer(x - 1, y + 1, &["aawgAA"]),
            4 if side => self.layer(9, y, &["cC#", "ccC#", "cccC#", "CCCCC#"]),
            4 => self.layer(1, y, &["..c........c", ".cc........cc", "#c..........c#"]),
            5 => self.layer(x, y + 1, &["..v"]),
            _ => {}
        }
        self.sleeves(p.build, pose);
    }

    fn field_bag(&mut self, p: &PlayerAppearance, pose: Pose, travel: Travel, y: usize) {
        if p.bag == 3 {
            return;
        }
        match (pose, p.bag) {
            (Pose::Back, 0) => {
                if travel == Travel::Walk {
                    self.layer(4, y, &["#kbBBBb#", "nbBBBbBn", "#BgbBgb#", ".######"]);
                } else {
                    self.layer(5, y, &["BbkbbB", "BbbbbB", "BBBBBB"]);
                }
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
                self.layer(10, y - 1, &[".###", "#kkb#", "#BgB#", "#bbBn", ".###"]);
            }
            (Pose::Profile, 1) if travel == Travel::Walk => self.layer(9, y, &["B.#bb#", ".B#gb#", "..#BB#"]),
            (Pose::Profile, 2) if travel == Travel::Walk => self.layer(9, y + 1, &["#bgb#", ".BBB"]),
            (Pose::Profile, _) => self.layer(10, 9, &[".##", "#bb#", "#BB#"]),
            (Pose::Front, 0) if travel == Travel::Walk => self.layer(5, y, &["k....b", "b....B", "g....g"]),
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
                    "..#lsCvcCcC##...",
                    ".#na#ccduD##nn#.",
                    "#..t.#adDA#..a.#",
                    "#.mg.#aDa.#.gm.#",
                    ".#..#aaAAta#..#.",
                    "..###......###..",
                ],
            );
            if step {
                self.layer(5, 11, &["cuD", "#dd", "#RR", ".##"]);
            } else {
                self.layer(6, 12, &[".dD", ".dD", ".RR#", ".##"]);
            }
        } else {
            self.layer(
                0,
                9,
                &[
                    "....#taaaaA#....",
                    "...#vctaaccC#...",
                    "..#vcCcwgcCCc#..",
                    ".#nlsnnwgnnsSn#.",
                    "...#dd#mq#dd#...",
                    "....###nn###....",
                    "......####......",
                ],
            );
            if pose == Pose::Back {
                self.layer(4, 12, &["cdDffDdc"]);
            }
            self.layer(
                4,
                13,
                if step {
                    &["RR....dd", "##....RR", "......##"]
                } else {
                    &["dd....RR", "RR....##", "##......"]
                },
            );
        }
        if p.bottoms == 1 {
            for ink in self.0[12..=13].iter_mut().flatten() {
                if matches!(*ink, b'd' | b'u') {
                    *ink = b's';
                }
            }
        }
    }

    fn canoe(&mut self, pose: Pose) {
        if pose == Pose::Profile {
            self.layer(
                0,
                9,
                &[
                    "....#aaaccC#....",
                    "...#lcccvccC#...",
                    "##.#uddlsccC#.##",
                    "#tg##########gt#",
                    ".#tttaaaaaaaaA#.",
                    "..#aaAAAAAAAA#..",
                    ".mm##########mm.",
                ],
            );
        } else {
            self.layer(
                0,
                9,
                &[
                    "....#aaaaaa#....",
                    "...#vccccccC#...",
                    "..#lsccccccsS#..",
                    "..#gtggggggtg#..",
                    "...#ttaaaaaA#...",
                    "....#taaaAA#....",
                    "...mm######mm...",
                ],
            );
        }
    }

    // The leading hand and the shaft pass in front of the hull and gear.
    fn paddle(&mut self, step: bool) {
        if step {
            self.layer(
                8,
                10,
                &["#l#", ".#g#", "..#s#", "...#g#", "....#kb#", ".....##"],
            );
        } else {
            self.layer(
                0,
                10,
                &[".....#l#", "....#g#", "...#s#", "..#g#", "#bk#", ".##"],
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
    fn open_eyes_keep_both_catchlights_and_pupils_under_every_hat() {
        let mut look = PlayerAppearance::default();
        for _ in PlayerAppearance::CHOICES[1] {
            for _ in PlayerAppearance::CHOICES[3] {
                let palette = Palette::from(look);
                let image = look.sprite(Direction::Down, false);
                let pixels = image.as_chunks::<4>().0;
                for (glint, pupil) in [(5, 6), (10, 9)] {
                    assert_eq!(pixels[7 * 16 + glint], palette.pixel(b'w'), "{look:?}");
                    assert_eq!(pixels[8 * 16 + glint], palette.pixel(b'e'), "{look:?}");
                    for y in 6..=8 {
                        assert_eq!(pixels[y * 16 + pupil], palette.pixel(b'#'), "{look:?}");
                    }
                }
                look.cycle(3, 1);
            }
            look.cycle(1, 1);
        }
    }

    #[test]
    fn every_cut_of_clothing_keeps_two_distinct_footfalls() {
        let mut look = PlayerAppearance::default();
        for _ in PlayerAppearance::CHOICES[11] {
            for _ in PlayerAppearance::CHOICES[12] {
                for _ in PlayerAppearance::CHOICES[13] {
                    for facing in [Direction::Down, Direction::Up] {
                        let idle = look.sprite(facing, false);
                        let lead = look.sprite(facing, true);
                        let other = look.alternate_stride(facing, false);
                        let feet = 14 * 16 * 4;
                        assert_ne!(&idle[feet..], &lead[feet..], "{look:?} {facing:?}");
                        assert_ne!(&lead[feet..], &other[feet..], "{look:?} {facing:?}");
                        assert_eq!(&lead[..10 * 16 * 4], &other[..10 * 16 * 4]);
                    }
                    look.cycle(13, 1);
                }
                look.cycle(12, 1);
            }
            look.cycle(11, 1);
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
