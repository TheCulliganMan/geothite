//! A waist-up trainer in a 48-pixel slot. Waist, head and throwing
//! shoulder travel separately. Each bend of the arm has its own drawing.

use super::{Canvas, PlayerAppearance};

/// Native drawings for the player in a battle introduction.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BackPose {
    /// Neutral stance used in the editor.
    Ready,
    /// Let the shoulders settle and the scarf drift.
    Breathe,
    /// A brief eye closure.
    Blink,
    /// Lower the wrist to start the pitch.
    Set,
    /// Fold the forearm in toward the shoulder.
    Fold,
    /// Carry the ball across the chest.
    Cross,
    /// Turn toward the back foot.
    Windup,
    /// Hold the ball behind the head with the elbow out.
    Load,
    /// Drive the elbow up.
    Lift,
    /// Bring the wrist over the crown.
    Whip,
    /// Open the fingers as the ball leaves the hand.
    Release,
    /// Extend the arm toward the opponent.
    Reach,
    /// Turn the shoulder through the throw.
    Follow,
    /// Drop the wrist and settle forward.
    Drop,
}

type Point = (i16, i16);

struct Stance {
    body: Point,
    head: Point,
    patch: Point,
    ball: Option<(usize, usize)>,
}

impl BackPose {
    fn stance(self) -> Stance {
        // Keep the head over the waist at rest. The shoulder leads
        // the forward shift after release. Patch and ball are top lefts.
        let (body, head, patch, ball) = match self {
            Self::Ready | Self::Blink => ((0, 0), (0, 1), (22, 29), Some((36, 20))),
            Self::Breathe => ((0, 1), (0, 1), (22, 30), Some((36, 21))),
            Self::Set => ((0, 1), (0, 2), (21, 30), Some((35, 22))),
            Self::Fold => ((0, 2), (0, 3), (20, 30), Some((28, 23))),
            Self::Cross => ((-1, 2), (0, 3), (21, 30), Some((16, 22))),
            Self::Windup => ((-2, 1), (0, 2), (16, 26), Some((4, 14))),
            Self::Load => ((-2, 1), (0, 2), (15, 25), Some((2, 9))),
            Self::Lift => ((-1, 0), (0, 1), (17, 23), Some((8, 3))),
            Self::Whip => ((0, 0), (0, 1), (20, 22), Some((21, 0))),
            Self::Release => ((1, 0), (2, 1), (22, 21), None),
            Self::Reach => ((2, 1), (4, 2), (22, 28), None),
            Self::Follow => ((3, 3), (5, 5), (23, 28), None),
            Self::Drop => ((3, 4), (5, 6), (23, 31), None),
        };
        Stance {
            body,
            head,
            patch,
            ball,
        }
    }

    pub(super) fn grip(self) -> Option<(usize, usize)> {
        self.stance().ball
    }
}

impl Canvas<48, 48> {
    pub(super) fn draw_back(&mut self, look: &PlayerAppearance, pose: BackPose) {
        let stance = pose.stance();
        let mut art = BackArt {
            canvas: self,
            origin: stance.body,
            bare_arm: false,
        };
        let hood = matches!(look.jacket, 1 | 5);
        if !hood {
            art.scarf(pose);
        }
        art.origin.0 += match look.build {
            1 => 1,
            2 => -1,
            _ => 0,
        };
        // The other elbow comes into view as the chest turns toward us.
        let elbow = match pose {
            BackPose::Fold | BackPose::Whip => 22,
            BackPose::Cross | BackPose::Lift => 25,
            BackPose::Windup | BackPose::Load => 27,
            _ => 0,
        };
        if elbow != 0 {
            art.bare_arm = look.jacket == 2;
            art.paint(
                elbow,
                26,
                &[
                    "###",
                    "ccC##",
                    "ccccC##",
                    "CcccccC##",
                    "#CCcccccC#",
                    ".##CCccccC#",
                    "...##CCcccC#",
                    ".....#CcccC#",
                    "....#CccccC#",
                    "..##CccccC#",
                    "##CCccccC#",
                    "nmnaccCC#",
                    "nnnAaC##",
                    "nnAA##",
                    "####",
                ],
            );
            art.bare_arm = false;
        }
        art.jacket(look.jacket);
        // The pack swings around the rib cage opposite the throwing shoulder.
        let swing: i16 = match pose {
            BackPose::Fold | BackPose::Lift => -1,
            BackPose::Cross | BackPose::Windup | BackPose::Load => -2,
            BackPose::Release => 1,
            BackPose::Reach | BackPose::Follow | BackPose::Drop => 2,
            _ => 0,
        };
        art.origin = (stance.body.0 + swing, stance.body.1 + swing.abs());
        art.bag(look.bag);
        if look.bag == 0 {
            // The strap stays on the far shoulder as the bag swings out.
            art.origin = stance.body;
            art.paint(
                9,
                26,
                &[
                    ".....####",
                    "...##gggb#",
                    "..#gggbB#",
                    ".#ggbbB#",
                    "#ggbbB#",
                    "#gbBB#",
                    "#bB##",
                ],
            );
        }
        // Leave room above the brow for the cap crown. All facial details,
        // including eyewear and hair ties, move with the same head landmark.
        let capped = matches!(look.headwear, 1 | 2);
        let head = (stance.head.0, stance.head.1 + if capped { 3 } else { 0 });
        art.origin = head;
        art.profile();
        art.origin = stance.body;
        art.collar(hood);
        art.origin = head;
        art.hair(look.hair_style);
        if capped {
            art.tuck_hair();
        }
        art.face(look, pose);
        art.hat(look.headwear);
        art.glasses(look.glasses);
        // The trailing locks flex toward the tie at the edge of the frame.
        art.origin.0 = art.origin.0.max(0);
        art.tails(look.hair_style);

        let vest = look.jacket == 2;
        if vest {
            art.origin = (stance.body.0 + 13, stance.body.1 + 29);
            art.patch(look.emblem);
        }
        art.bare_arm = vest;
        art.arm(pose, stance.patch);
        art.bare_arm = false;
        if !vest {
            art.origin = stance.patch;
            art.patch(look.emblem);
        }
        if let Some((x, y)) = stance.ball {
            art.origin = (x as i16, y as i16);
            art.grip();
        }
    }
}

struct BackArt<'a> {
    canvas: &'a mut Canvas<48, 48>,
    origin: Point,
    bare_arm: bool,
}

impl BackArt<'_> {
    // Off-screen scarf ends, elbows and coat hems are clipped at the
    // portrait boundary. Keep the original pixels throughout the throw.
    fn paint(&mut self, x: i16, y: i16, rows: &[&str]) {
        let left = self.origin.0 + x;
        let top = self.origin.1 + y;
        for (dy, row) in rows.iter().enumerate() {
            let Some(dst) = self.canvas.0.get_mut((top + dy as i16) as usize) else {
                continue;
            };
            for (dx, ink) in row.bytes().enumerate() {
                if ink == b'.' {
                    continue;
                }
                let Some(pixel) = dst.get_mut((left + dx as i16) as usize) else {
                    continue;
                };
                *pixel = if self.bare_arm {
                    match ink {
                        b'v' | b'w' | b'q' => b'l',
                        b'c' => b's',
                        b'C' => b'S',
                        _ => ink,
                    }
                } else {
                    ink
                };
            }
        }
    }

    fn arm(&mut self, pose: BackPose, patch: Point) {
        self.origin = (0, 0);
        match pose {
            BackPose::Ready
            | BackPose::Breathe
            | BackPose::Blink
            | BackPose::Set
            | BackPose::Fold => {
                self.origin = patch;
                self.paint(
                    -2,
                    -3,
                    &[
                        "....#####",
                        "...#vvvvv#",
                        "..#vvccccv#",
                        ".#vcccccccv#",
                        ".#vcccccccv#",
                        "#vccccccccC#",
                        "#cccccccccC#",
                        "#ccccccccC#",
                        "#CccccccCc#",
                        "#CcccccccC#",
                        "#CcccccccC#",
                        "#CCccccccC#",
                        ".#CCccccccC#",
                        "..#CCCccccC#",
                        "..#CCccccCC#",
                        "...#CCcccCCC#",
                        "....#CCCCccC#",
                        ".....#CCCCCC#",
                        "......######",
                    ],
                );
                if pose == BackPose::Fold {
                    self.origin = (0, 0);
                    self.paint(
                        24,
                        32,
                        &[
                            "...#mnnnn#",
                            "...#tatmn#",
                            "..#tttaaa#",
                            "..#vccaaA#",
                            "..#vcCcaA#",
                            ".#vcccCC#",
                            ".#ccccC#",
                            "#vcCccC#",
                            "#vcCccC#",
                            "#cccccC#",
                            "#CcccCC#",
                            ".#CCCC#",
                            "..####",
                        ],
                    );
                } else {
                    self.paint(
                        5,
                        2,
                        &[
                            ".......#atmmnn#",
                            "......#tttaaa#",
                            ".....#vccaaa#",
                            ".....#vcCaa#",
                            "....#vcCCC#",
                            "...#vcccC#",
                            "..#vcCccC#",
                            ".#vcCccC#",
                            "#vccccC#",
                            "#cccCC#",
                            "cccCCC#",
                            "CCCCC#",
                            "CC###",
                            "##",
                        ],
                    );
                }
            }
            BackPose::Cross => self.paint(
                15,
                27,
                &[
                    "........####",
                    "......##vvvv##",
                    ".....#vvvwwwwq#",
                    "....#vccccvvwwq#",
                    "....#cccccccvww#",
                    "....#cccccCccvq#",
                    ".####cccCcccccC#",
                    "#ttaa#cccCccccC#",
                    "#aaaav#cccCcccC#",
                    "#aavvcc#ccccCC#",
                    "#vccccc#ccCCC#",
                    ".#vccccccccC#",
                    ".#ccCcccCCC#",
                    "..#CCCcccC#",
                    "...#CCCCC#",
                    ".....####",
                ],
            ),
            BackPose::Windup => self.paint(
    3,
    24,
    &[
        "#atmmnn#......#####",
        "#ttaaaa#....##vvvcc##",
        "#avvcca#..##vvccccccc#",
        "#vccccC###vcccccccccc#",
        "#vccccC#ccccccccccccc#",
        ".#vccccCccccccccccccC#",
        ".#vccccccccccccccccCC#",
        "..#ccccccccCccccccCC#",
        "..#ccccccCCCCCcccCC#",
        "...#ccccCCCCCCCCC##",
        "....#CCCCCC######",
        ".....######",
    ],
),
            BackPose::Load => self.paint(
    1,
    19,
    &[
        "#ttmmnn#",
        "#ataaaa#",
        "#avvccA#.......#####",
        "#vccccC#.....##vvvcc##",
        "#vccccC#...##vcccccccc#",
        ".#vcccC#..#vcccccccccc#",
        ".#vcccc###vccccccccccc#",
        "..#vcccCcccccccccccccC#",
        "..#vccccccccccccccccCC#",
        "...#cccccccccccCcccCC#",
        "...#cccccccCCCCCCCC##",
        "....#ccCCCCCCCC####",
        ".....#CCCC#####",
        "......####",
    ],
),
            BackPose::Lift => self.paint(
    7,
    13,
    &[
        "#ttmmnn#",
        "#ataaaa#",
        "#vttcca#",
        "#vccccC#",
        "#vccccC#",
        "#vccccC#",
        "#vccccC#",
        "#vccccC#.....###",
        ".#vcccC#...##vcc##",
        ".#vcccc####vcccccc#",
        ".#vccccCcccccccccc#",
        "..#vcccccccccccccc#",
        "..#ccccccccccccccC#",
        "...#ccccccccccccCC#",
        "....#CCCCCCccccCC#",
        ".....##CCCCCCCCC#",
        ".......#########",
    ],
),
            BackPose::Whip => self.paint(
                18,
                10,
                &[
                    "..#tmnnm#",
                    "..#ttaaa#",
                    "..#aattA#",
                    ".#vccccC#",
                    ".#vcccCC#",
                    ".#vccccc#",
                    "#vcccccc#",
                    "#cccccCc#",
                    "#ccccCcc#",
                    "#ccCccccC#",
                    "#CcccccCc#",
                    ".#CcccCcC#",
                    ".#CccCcccC#",
                    ".#CCCccccC#",
                    ".#CCCccCcc#",
                    ".#cccccCcc#",
                    ".#cccccccc#",
                    ".#CCCCcccC#",
                    "..#CCCCC##",
                    "....####",
                ],
            ),
            BackPose::Release => self.paint(
                21,
                3,
                &[
                    "..............##",
                    ".............#sl#..#",
                    "............#sl#.##l#",
                    "...........#sl###ls#",
                    ".........##ssllslS#",
                    ".........#ssllssS#",
                    "........#nSsssS##",
                    "........#mnnnnn#",
                    ".......#ttmmnn#",
                    ".......#attaaa#",
                    "......#vcaata#",
                    "......#vcccaA#",
                    ".....#vcccCC#",
                    ".....#vcccC#",
                    "....#vcCccC#",
                    "....#ccCcc#",
                    "...#ccccC#",
                    "..#cvccCC#",
                    ".#vcccccC#",
                    "#vcccCccc#",
                    "#cccccCcc#",
                    "#ccccccCcc#",
                    "#CcccccccC#",
                    "#CcccccccC#",
                    "#CCcccccC#",
                    ".#CCcccC#",
                    "..#CCCC#",
                    "...####",
                ],
            ),
            BackPose::Reach => self.paint(
                21,
                9,
                &[
                    "......................##",
                    "....................##ls#",
                    "..................##ssl#",
                    "................##lls##.##",
                    "...............#ssllls##ls#",
                    "..............#nSsssslssS#",
                    ".............#mnnsSsSS###",
                    "............#tmnmmnn##",
                    "...........#ataamnn#",
                    "..........#vcaataa#",
                    ".........#vccaaaA#",
                    "........#vccccCC#",
                    ".......#vcccCC#",
                    "......#vcccC##",
                    ".....#vvccC#",
                    "....#vcccCC#",
                    "..##vccccC#",
                    ".#vvccccC#",
                    "#vcccccC#",
                    "#ccccccc#",
                    "#ccccccC#",
                    "#ccccccC#",
                    "#CcccccC#",
                    "#CccccC#",
                    ".#CCC##",
                    "..###",
                ],
            ),
            BackPose::Follow => self.paint(
                22,
                25,
                &[
                    ".....####.............##",
                    "...##vvvw##.......####sl#",
                    "..#vvccccvv#######sslss#",
                    ".#ccccccccvccvtmnSssS##",
                    "#cccccccccccctamnnSSsls##",
                    "#ccccccccccccannnnSS#sls#",
                    "#Cccccccccccaannnn##.#ss#",
                    "#CccccccCCCCaa####....##",
                    "#CcCCCCCC#####",
                    "#CCCCCCC#",
                    ".#CCCCC#",
                    "..####",
                ],
            ),
            BackPose::Drop => self.paint(
                21,
                29,
                &[
                    "....#####",
                    "..##vvvww##",
                    ".#vcccccvvw###",
                    "#cccccccccvvcc##",
                    "#cccccccccccccvv###",
                    "#cccccccccccccccvtmn##",
                    "#CccccccCccccccctamnnS###",
                    "#CccccccCccccccatamnnslls#",
                    ".#CCCCCC#CCCcccaannnSS###",
                    "..#CCCC#..##CCCaa#Ssssls#",
                    "...####.....##AA##.#SSls#",
                    "..............##....##ss#",
                    "......................##",
                ],
            ),
        }
    }

    fn grip(&mut self) {
        self.paint(
            -2,
            0,
            &[
                "....####",
                "...#pfff#",
                "..#pwffff#",
                "..#fwffff#",
                "..#fff##B#",
                ".#sl##wq##",
                ".#lsw#qq##",
                ".#Ss#wwwl#",
                "#nSsn#qsl#",
                "#mnSnnss#",
                "#nmnnnn#",
            ],
        );
    }

    fn scarf(&mut self, pose: BackPose) {
        match pose {
            BackPose::Release | BackPose::Reach | BackPose::Follow | BackPose::Drop => self.paint(
                0,
                16,
                &[
                    "##......##",
                    ".#tt####ta###",
                    "..#ttaaaaaata##",
                    "...##aaaaaAAaaa##",
                    ".....###AAAAAAaaa#",
                    "........##tAAaaaaa#",
                    "..........#ttaaaaaa#",
                    "...........#taaaAaA#",
                    "............#aaAAaA#",
                    ".........###aaaaAaA#",
                    "......###tttaaaaAAA#",
                    "..####taaaaaaAAAA##",
                    ".#taaaaaAAAA#####",
                    "#tAAA#######",
                    "###",
                ],
            ),
            BackPose::Windup | BackPose::Load | BackPose::Lift => self.paint(
                0,
                23,
                &[
                    ".............#######",
                    "..........###tttttaa#",
                    ".........#ttaaaaaaAA#",
                    ".......##taaaaAAAA###",
                    "......#aaaaAAA####",
                    ".....#taaaAA##",
                    "....#taaaAA#",
                    "...#taaaAA#",
                    "..#aaAAA#",
                    ".#aaaA##",
                    ".#aAA#",
                    ".#A##",
                    "##",
                ],
            ),
            BackPose::Breathe => self.paint(
                1,
                21,
                &[
                    ".............####",
                    ".##........##ttaa#",
                    ".#t##..####taaaaA#",
                    "..#tt##taaaaaaAA##",
                    "...#taaaaaAAAA##",
                    "....##AAAA#ttaa#",
                    "......####aaaA#",
                    "......##taaA##",
                    "....##ttaAA#",
                    "...#taaaA##",
                    "..#aaA###",
                    ".#aA##",
                    "###",
                ],
            ),
            _ => self.paint(
                0,
                21,
                &[
                    "............###",
                    "##........##ttta#",
                    ".#t######ttaaaaA#",
                    "..#ttaaaaaaaAA##",
                    "...##aaAAAAA###",
                    ".....###AA#ttaA#",
                    ".......##taaAA#",
                    ".....##taaaAA#",
                    "...##ttaAA###",
                    "..#taaA###",
                    ".#aaA##",
                    "####",
                ],
            ),
        }
    }

    fn collar(&mut self, hood: bool) {
        if hood {
            self.paint(
                8,
                21,
                &[
                    "...#######",
                    ".##vvvvccc##.....###",
                    "#vvcccccCCcc#####at#",
                    "#vccCCCCcccccccaatA#",
                    "#ccCcccccCCcvvvaaA#",
                    ".#ccccCccccccvvvC#",
                    ".##CCCcccccCCCcC#",
                    "...#ccCCCCCCCC##",
                    "....###cccC###",
                    ".......####",
                ],
            );
        } else {
            self.paint(
                11,
                21,
                &[
                    ".#####",
                    "#tttaa##",
                    "#taaaaaa###...#####",
                    ".#taAAaaaaat##tttt#",
                    ".#aaAAAaaaaaattaaA#",
                    "..##aaaAAAAaaaAA##",
                    "....##aaaaAAAAA#",
                    "......#########",
                ],
            );
        }
    }

    fn jacket(&mut self, style: u8) {
        self.paint(
            6,
            25,
            &[
                "........###########",
                "......##vvvvccccccc###",
                "....##vcccccccccccccvc#",
                "...#vvccccccccccccccccc#",
                "..#vvcccccccccccccccccC#",
                "..#vccccCcccccccccccCCC#",
                ".#vcccCccccccccccccCCC#",
                ".#vcccCccccccccccccCCC#",
                ".#cccCCcccccccccccCCC#",
                "#vcccC#ccccccccccccCC#",
                "#vccCC#CccccccccccCCC#",
                "#cccCC#CccccccccCCCcC#",
                "#ccCC#CcccccccCCCccC#",
                "#ccCC#CCcCcccccccccC#",
                "#cCCc#CCccCCccccccCC#",
                "#ccCC#CcccccCCCCcccC#",
                "#cCCC#CcccccccccccCC#",
                ".#ccC#CCcccccccccCCC#",
                ".#ccC#CcCcccccCCCccC#",
                ".#cCC#CCCccCCCcccccC#",
                ".#cC##CccccccccccCCC#",
                ".#CC#Cqqwwwwwwwwwqqq#",
                "..###AaaaaaaaaaaaaaA#",
            ],
        );
        match style {
            1 => self.paint(
                7,
                28,
                &[
                    "....#CCCCCCCCCC#",
                    "...#vcccCCccccccC#",
                    "..#vcccCcccccCccC#",
                    "..#vccCccccCcccCC#",
                    ".#vccCcccccCcccccC#",
                    ".#cccCccccCcccccCC#",
                    "#cccC#cccccccccCCC#",
                    "#cccC#ccccccccCCC#",
                    "#ccC#CccccccccCccC#",
                    "#ccC#CcCcccccccCCC#",
                    "#ccC#CccCCCccccCCC#",
                    "#ccC#CcccccCCCCccC#",
                    "#ccC#CcccccccccCCC#",
                    "#ccC#CcCCCCcccCCCC#",
                    "#ccc#CcccccCCCcccC#",
                    "#ccc#CccccccccccCC#",
                    "#ccC#CcccccccCCCCC#",
                    "#CC#CCCCCCCCCCCCCC#",
                    "#CC#AAaaaaaaaaaaAA#",
                    "###CAaAaAaAaAaAaAA#",
                    "...#AAAAAAAAAAAAAA#",
                ],
            ),
            2 => self.paint(
                6,
                25,
                &[
                    ".......##############",
                    ".....##vvvcccccccccc##",
                    "....#vvvCCcccccccccccc#",
                    "...#vvCcccccccccccccCC#",
                    "..#vvCcccccccccccccCCC#",
                    "..#vCCccccccccccccCCC#",
                    ".#l#CCCCCCCCCCCCCCCCC#",
                    ".#ls#cccccccccccccCCC#",
                    ".#ls#CccccccccccccCC#",
                    "#slss#CccccccccccccC#",
                    "#slss#CCCCCCCCCCCCCC#",
                    "#slsS#Cccccccccccccc#",
                    "#sssS#CccccccccccccC#",
                    "#sssS#CccccccccccccC#",
                    "#sssS#CCCCCCCCCCCCCC#",
                    "#sssS#CccccccccccccC#",
                    "#sssS#CccccccccccccC#",
                    ".#ssS#CccccccccccccC#",
                    ".#ssS#CCCCCCCCCCCCCC#",
                    ".#ssS#CccccccccccccC#",
                    ".#ssS#CccccccccccccC#",
                    ".#ss#AAAAAAAAAAAAAAA#",
                    "..###CCCCCCCCCCCCCCC#",
                ],
            ),
            3 => self.paint(
                6,
                25,
                &[
                    "........###########",
                    "......##ttaaaaaaAAA#",
                    "....##ttaaAAAAAAAAAA#",
                    "...#taaaAAAAAAccccccC#",
                    "..#taAAAccccccccccccC#",
                    "..#aACccccccccccccccC#",
                    ".#aaCcccccccccccccccC#",
                    ".#aACcccccccccccccccC#",
                    ".#aACccccCcccccccccCC#",
                    "#aACcC#ccccCcccccccCC#",
                    "#aACcC#ccccccCCcccCCC#",
                    "#aACCC#CcccccccCCCCcC#",
                    "#aACc#CccccccccccccC#",
                    "#aACc#CccccccccccccC#",
                    "#aACC#CccccccccccccC#",
                    "#aACC#CcccccccccccCC#",
                    "#aACC#CccccccccccCCC#",
                    ".#aaC#CccccccCCCCCCC#",
                    ".#aAC#CcccCCCcccccCC#",
                    ".#aAC#CCCCcccccccccC#",
                    ".#aC##CcccccccccccCC#",
                    ".#AC#Cwwwwwwwwwwwwwq#",
                    "..###AaaaaaaaaaaaaaA#",
                ],
            ),
            4 => self.paint(
                0,
                25,
                &[
                    ".............#########",
                    "...........##vvvvccccc#",
                    "..........#vvcccccccccc#",
                    ".........#vcccccccCccccc#",
                    "........#vcccccccCcccccc#",
                    "........#vcccccccCcccccc#",
                    ".......#vcccccccCccccccc#",
                    ".......#vccccccCcccccccc#",
                    "......#vcccccccCcccccccC#",
                    "......#vccccccCccccccccC#",
                    ".....#vcccccccCcccccccCC#",
                    "....#vcccccccCccccccccCcc#",
                    "....#vccccccCccccccccCccc#",
                    "...#vcccccccCcccccccCcccc#",
                    "...#vccccccCcccccccCccccc#",
                    "..#vccccccCcccccccCcccccc#",
                    ".#vccccccCcccccccCccccccc#",
                    "#vccccccCcccccccCcccccccc#",
                    "#ccccccCcccccccCccccccccc#",
                    "#CCCCCCCCCCCCCCCCCCCCCCCCC#",
                    "#tttttttaaaaaaaaaaaaaaaaaa#",
                    "#tttttaaaaaaaaaaaaaaaaaaaa#",
                    "#AAAAAAAAAAAAAAAAAAAAAAAAA#",
                ],
            ),
            5 => self.paint(
                6,
                29,
                &[
                    "....#ttAAAAaaA#",
                    "...#tmmnnaaaaa#",
                    "..#tmmnnaaaaAA#",
                    "..#mmnnaaaAAAcc#",
                    ".#mmnnaaaAAAccc#",
                    "#tmnnaaaAAcccccC#",
                    "#tmnaaAAAcccccccC#",
                    "#amnaaAAccccccccC#",
                    "#amnAA#Cccccccccc#",
                    "#amaAA#Cccccccccc#",
                    "#aaaAA#CcccccccCC#",
                    "#aaaAA#CcccccCCCC#",
                    "#aAaAA#CccCCCCCCC#",
                    ".#aaAA#CCCcccccCC#",
                    ".#aaAA#CCCCccccCC#",
                    ".#aAAA#CCCCcccCCC#",
                    ".#aAA#CcccccccccccC#",
                    ".#aAA#AaaaaaaaaaaaA#",
                    "..###CAAAAAAAAAAAAA#",
                ],
            ),
            _ => (),
        }
    }

    fn bag(&mut self, style: u8) {
        match style {
            0 => self.paint(
                5,
                25,
                &[
                    ".............####",
                    "...........##gggb#",
                    "..........#ggbbB#",
                    ".........#ggbbB#",
                    ".....####gbbbB#",
                    "...##ggggggbB##",
                    "..#gggbbbbbbbBb#",
                    ".#ggbbbbbbbbbbB#",
                    ".#gbbBBBBBBBBbbB#",
                    "#gbBBgggggggbBbB#",
                    "#bBggbbbbbbbbBbB#",
                    "#bBbbbbbbbbbbBbB#",
                    "#bBbbbbbbbbbbBBB#",
                    "#bBBBBBggBBBBBBB#",
                    "#bBbbb#gg#bbbBBB#",
                    "#bBbbb#bb#bbbBBB#",
                    "#bBbbbb##bbbBBBB#",
                    "#BBbbbbbbbbBBBBB#",
                    "#BBBbbbbbbBBBBBB#",
                    ".#BBBBBBBBBBBBB#",
                    ".#BBBBBBBBBBBBB#",
                    "..#BBBBBBBBBBB#",
                    "...###########",
                ],
            ),
            1 => self.paint(
                10,
                26,
                &[
                    ".........#BBB#",
                    ".........#ggb#",
                    "........#ggbB#",
                    ".......#ggbB#",
                    "......#ggbB#",
                    ".....#ggbB#",
                    "....#ggbB#",
                    "...#ggbB#",
                    "..#wggq#",
                    ".#gqqq#",
                    ".#gbbq#",
                    "#ggbB#",
                    "#ggB#",
                    "#gbB#",
                    "#bB#",
                    "#B#",
                    "##",
                ],
            ),
            2 => self.paint(
                7,
                29,
                &[
                    "............##",
                    "...........#gB#",
                    "..........#gbB#",
                    ".........#gbB#",
                    "........#gbB#",
                    "........#gbB#",
                    ".......#gbB#",
                    ".......#gbB#",
                    "......#gbB#",
                    ".....#gbB#",
                    "....#gbB#",
                    "..##ggbB##",
                    ".#gwggBBBB#",
                    "#ggggggggbB#",
                    "#gbbbbbbbbB#",
                    "#bBBBBBBBBB#",
                    "#bbbbbqqqbB#",
                    "#bBbbbBqBbB#",
                    "#BBBBBBBBBB#",
                ],
            ),
            _ => (),
        }
    }

    fn patch(&mut self, style: u8) {
        match style {
            0 => self.paint(0, 0, &["...g", "..gwg", "ggwwwgg", ".gwwwg", "..gwg", ".g...g"]),
            1 => self.paint(0, 1, &[".ff.ff", "fpffpff", "fwwffpf", ".fffff", "..fff", "...f"]),
            2 => self.paint(1, 1, &["..w", ".wwq", "wwwwq", ".wwq", "wwwwq", "..q"]),
            3 => self.paint(0, 1, &["..www", ".ww", "ww", "ww", ".ww..q", "..wwq"]),
            4 => self.paint(0, 1, &["...wwg", "..wwg", ".wwg", "ggwwwgg", "...wg", "..wg", ".g"]),
            _ => (),
        }
    }

    fn profile(&mut self) {
        self.paint(
            13,
            2,
            &[
                "......#########",
                "....##lllllllll##",
                "...#llllssssssssl#",
                "..#lllsssssssssssl#",
                ".#lsssssssssssssssl#",
                ".#sssssssssssssssssl#",
                "#ssssssssssssssssssl#",
                "#ssssssssssssssssssl#",
                "#ssssssssssssssssssl#",
                "#Ssssssssssssssssssl#",
                ".#Sssssssssssssssssl#",
                ".#SSsssssSslssssssss#",
                "..#SSsssSSs#ssssssss#",
                "...#SSsssSlsllssssss#",
                "....##SSSSSsslssssss#",
                "......#SSSSSSSsssss#",
                ".....#SSSSSSSSSsss#",
                "......#SSSSSSSS#s#",
                "......#SSSSSSs#",
                "......#SSSSssl#",
                ".....#SSSssssl#",
                ".....#SSsssssll#",
                "....#Sssssslll#",
                "....##########",
            ],
        );
    }

    fn tuck_hair(&mut self) {
        let (x, y) = self.origin;
        for (row, pixels) in self.canvas.0.iter_mut().enumerate() {
            match row as i16 - y {
                ..=9 => pixels.fill(b'.'),
                10..=11 => {
                    pixels[..(x + 10) as usize].fill(b'.');
                    pixels[(x + 32) as usize..].fill(b'.');
                }
                _ => break,
            }
        }
    }

    fn hair(&mut self, style: u8) {
        match style {
            0 => self.paint(
                5,
                1,
                &[
                    ".............###.....#",
                    "...........##ihh#####h##",
                    "........###iiihhhhhihhh#..#",
                    "......##iihihhhhhhihhhh###h#",
                    "....##hhhihhhHhhhihhhihhhH#",
                    "...#HhhihhhhHhhhhhhhhhHHhh#",
                    "......#hhhHHhhihhhhhHHhhhhh#",
                    ".....#ihhHHhhhihhhHHhhhHhhHh#",
                    "...##hhHHhhhihhhHHhhHH#Hhh#H#",
                    "..#HHHhhhhhihhhHHhHhH#s#Hh#.#",
                    "....#HhhhhhHHHHHh#HhH#S.#H#",
                    "...#HhhhhHHHHHHH#s#Hh#...#",
                    ".##hhhhhHHhhHHH#ssS#hH#",
                    "#HHHHHhhhHHHHH#Ss#ss#H#",
                    "....#hhHHHHHHH#SlSls#H#",
                    "..##hhHHhhhHHH#Sslls#.#",
                    ".#HhhhHHhhHHHHH#SssS#",
                    "...#HHhhhHHH#HHH###H#",
                    "..#HHhhHHH##.##H#..##",
                    ".#HHHH###.....##",
                ],
            ),
            1 => self.paint(
                9,
                1,
                &[
                    ".........###.###",
                    ".......##ihh#iih##",
                    "....###hihiihiihhh##.##",
                    "...#hiiihhhHhhHhh#hh#ih#",
                    "..#hihhHhHHhHhhHiihhHhh#",
                    "..#HhhHhhiihhhHhHhhh#HH#",
                    ".#hiHHhhiihhhHhhHhhHh#H#",
                    "#hihhHihhhhHhHHhhHHhHh#",
                    "#hHHhhhhhHHhHHHhhH#HHhh#",
                    ".#hhihhHHHhHHHhhH#.####",
                    "#hhihhHhhHhhhHHH#",
                    "#HhhHHhhhHHH#H##",
                    ".#HhhHhHhhH#H#",
                    "#hHhhHHhhHH##",
                    "#HHHHhhHHHHH#",
                    ".#hHhHHHhhHH#",
                    ".#HhhhhhHHHHH##",
                    "..##hhhHHH#HHH#",
                    "....#HHHH###H#",
                    ".....####",
                ],
            ),
            2 => self.paint(
                8,
                1,
                &[
                    "...........######",
                    "........###iiihhh###",
                    "......##iihhhhhhhhhh##",
                    ".....#iihhhhhhhhhHHhhh#",
                    "....#iihhhhhhhhHHHhhhH#",
                    "...#ihhhiihhHHHHHhhHhhh#",
                    "...#hhhhjihiHHhhHhHHhhHh#",
                    "..#hhihhhHhHHhhHHh#HhhhH#",
                    "..#hiihhHhhHHhHHhH##HHhhH#",
                    "..#ihhhhHhHHhhHhhH#.###H#",
                    ".#ihhhhHhhHHhhHhh#",
                    ".#hhhhHHhhHHhhHhh#",
                    ".#hhhhHhhHHhhH#hH#",
                    ".#hhhHHhhHhhHH#HH#",
                    ".#hhHHhhHHhHHH#HH#",
                    "#hhHHhhHHHHHHH#.H#",
                    "#hHHHhhHHHHHHHH##H#",
                    "HHHHhhHHHHHHHHHHH##",
                    "#HHhhHHHHHHHHHHH##",
                    "##hHHHHHHHHHHHHH#",
                    "##HHHHHHHHHHH###",
                    "..###########",
                ],
            ),
            3 => self.paint(
                11,
                2,
                &[
                    "........##..##",
                    ".....###ih##hh###",
                    "....#hiiihhhihihh##.#",
                    "...#hhihhihiihhhhh##h#",
                    "..#iihhihhhhHhhhHhhh#",
                    ".#hhihhhhHhhhiHhhhhhh#",
                    "#hhhhhHHhiihhhHHhhHHH#",
                    ".#HhhhhhHHhhhHHhhhH###",
                    "#hhHHhhhhhHHhhHhhH#",
                    "#HhhhHHhHHhhHHHh#",
                    "#hhHHHHHHHHHHHHH#",
                    ".#HHHHHHHHHH##H#",
                    ".#HHHHHHHHH#.##",
                    "..#HHHHHHH#",
                    "...#HHHHHH#",
                    "....##HHHH#",
                    "......##HHH#",
                    "........###",
                ],
            ),
            4 | 5 => self.paint(
                11,
                1,
                &[
                    ".........######",
                    "......###iiihhh###",
                    "....##iihhhhhhhhhh##",
                    "...#jiiihhhhhhhHHhhh#",
                    "..#iihhhhiihhHHHhhhH#",
                    ".#ihhhiihhhhHHHhhHhhh#",
                    ".#hhhihhhhhHhhHhHHhhH#",
                    "#hhihhhHHHHhhHHh#HhhH#",
                    "#iiihhHHHHHhHHhH##HHhH#",
                    "#hhhHHHHHHhhHhhH#.##H#",
                    "#HHHHHHHHhhhHhh#",
                    "#hhhhhHhhhhHHhH#",
                    ".#HHHhhhhhHH#HH#",
                    ".#HHHHhhHHHH##H#",
                    "..#hhHHHHHHH#.##",
                    "...#HHHHHHHH#",
                    "....##HHHHHH#",
                    "......##HHHHH#",
                    "........####",
                ],
            ),
            7 => self.paint(
                12,
                2,
                &[
                    "........########",
                    ".....###iihhhhhh##",
                    "....#hihhhhhihhhhh#",
                    "...#hiihhhihhhhiihh#",
                    "..#iihhHhihhhihhhhhH#",
                    ".#hihhHhhhhhihhhHHHh#",
                    ".#hhHHhhhhHhhhHHHHhh#",
                    "#iHHhhihHhhhhHHHHHh#",
                    "#HHhhihHhhhHhhHHH#",
                    "#hhihHhhhhHHHHH#",
                    ".#hhHHhhHHHHHH#",
                    ".#HHhhHHHHHH#",
                    ".#HHHHHHHHH#",
                    "..#HHHHHHH#",
                    "...#HHHHH#",
                    "....#HHHH#",
                    ".....#HHHH#",
                    "......##HHH#",
                    "........###",
                ],
            ),
            _ => (),
        }
    }

    fn tails(&mut self, style: u8) {
        match style {
            4 => self.paint(
                0,
                12,
                &[
                    "...........###",
                    ".........##ggg#",
                    ".......##hh#bg#",
                    ".....##iiihh#b#",
                    "....#iihhHHhH#",
                    "..##hhHHHhhHH#",
                    ".#hhHHhhhhhHHH#",
                    ".#HHH#hhhhhHHHH#",
                    ".#H##hhHHHhhHHH#",
                    "#H#.#hHHHHHhhHHH#",
                    ".#..#HHHH#HHhhhhH#",
                    "....#H##H#HHHhihhH#",
                    "....##..###HHHhihhH#",
                    "...........#HHHhhhhH#",
                    "............#HHHhhhH#",
                    ".............#HH#HhH#",
                    "..............#H##HH#",
                    "...............#H.#H#",
                    "................#..#",
                ],
            ),
            5 => self.paint(
                7,
                14,
                &[
                    ".....####..###",
                    "....#hhHH##hhH#",
                    "...#hihH##hihHH#",
                    "...#HHHH##hhhhH#",
                    "..#ihhHH#hHHHH#",
                    "..#hhhH##hihHH#",
                    "..#HHHH##hhHH#",
                    ".#hhhHH#HhHHH#",
                    ".#HHHH##ihhHH#",
                    ".#ggg#.#hhHHH#",
                    ".#HhH#.#HHHH#",
                    "#HhhH#.#aggA#",
                    "#HhHH#..#hhH#",
                    "#HH#H#..#ihhH#",
                    ".#..#...#hhhH#",
                    "........#HHHH#",
                    "........#H##H#",
                    ".........#..#",
                ],
            ),
            7 => self.paint(
                0,
                1,
                &[
                    ".....#######",
                    "....#iiihhhh###.##",
                    "...#jhhhhhhiihh#gg#",
                    "..#ihhHHHHhhhhhHgb#",
                    ".#ihhH####HHHHHHb#",
                    ".#hhHH#...####HHH#",
                    "#ihhHH#.......###",
                    "#hhHH#",
                    "#hhHH#",
                    "#hhHHH#",
                    "#HhhHHH#",
                    "#HhhhhHH#",
                    ".#HhihhHH#",
                    ".#HHhiihhH#",
                    "..#HhhiihhH#",
                    "..#HHhhihhhH#",
                    "...#HHhhhHhhH#",
                    "...#HHHhhhHhhH#",
                    "....#HHHhhhHHhH#",
                    "....#HHHHhhhH#H#",
                    ".....#H#HHhhHH##",
                    ".....#H#HHHhhH#",
                    "......#.#HHHhH#",
                    "........#HHHHH#",
                    ".........#HHHH#",
                    "..........#HH#",
                    "...........#H#",
                    "............#",
                ],
            ),
            _ => (),
        }
    }

    fn face(&mut self, look: &PlayerAppearance, pose: BackPose) {
        self.paint(27, 10, &["SsSSs#", "sHssS##", "ss###E#", "slww#I#", "slwwEe#"]);
        let eyes = if pose == BackPose::Blink { 3 } else { look.eyes };
        match eyes {
            1 => self.paint(28, 12, &["s#####", "slw#I#", "slweE#"]),
            2 => self.paint(28, 11, &["HHssS#", "S#####", "sw##I#", "sw#eE#"]),
            3 => self.paint(28, 12, &["ssssl#", "s#####", "sSssl#"]),
            4 => self.paint(28, 12, &["ss##s#", "s#ll##", "sssss#"]),
            _ => (),
        }
        if matches!(look.headwear, 1 | 2) {
            self.paint(
                25,
                15,
                &[
                    "sssssllll#",
                    "ssssslll#",
                    "SsssssSl#",
                    "SSssssll#",
                    "SSSsssl#",
                    ".#SSss#",
                    "..####",
                ],
            );
        } else {
            self.paint(28, 15, &["slllll#", "slSll#", "sslS#", "Sssl#", "S##"]);
        }
        match look.expression {
            1 => self.paint(29, 16, &["S##w#", "slww#", "ssl#"]),
            2 => self.paint(30, 17, &["SS#"]),
            3 => self.paint(
                28,
                11,
                &[
                    "#Hsss#",
                    ".S###E",
                    "...",
                    "...",
                    "...",
                    "slSll#",
                    "sSll#",
                    "Sll#",
                ],
            ),
            4 => self.paint(30, 16, &["Sll#", "l##", "s##"]),
            _ => (),
        }
        self.paint(20, 12, &[".#ssS#", "#SllsS", "#Sl#ss", ".#Slss", ".#SlsS", "..#SS#"]);
        if matches!(look.hair_style, 0..=2 | 4 | 5) {
            self.paint(
                23,
                8,
                &[
                    "...HHHh#H#",
                    "..HHHh#H#",
                    ".HH#Hh#",
                    "HhH#HhH",
                    "#Hh#Hh#",
                    ".#hh#H#",
                    "..#h#.",
                    "..#H#",
                    "...#",
                ],
            );
        }
        match look.marks {
            1 => self.paint(27, 15, &["S.S", ".S"]),
            2 => self.paint(27, 15, &["ppp", "Sp"]),
            3 => self.paint(27, 15, &["aa", ".aa", "..a"]),
            4 => self.paint(27, 14, &[".g", "gwg", ".g"]),
            _ => (),
        }
    }

    fn hat(&mut self, style: u8) {
        match style {
            1 => self.paint(
                9,
                -3,
                &[
                    ".........######",
                    ".......##tttaaa##",
                    ".....##ttaaaaaAaa##",
                    "....#ttaaaaaaAaaaaa#",
                    "...#ttaaaaaaaAaaaaaa#",
                    "..#taaaaaaaaAaaaaaaag#",
                    "..#taaaaaaaaAaaaaaawwg#",
                    ".#taaaaaaaaAaaaaaaawgg#",
                    ".#aaaaaaaaaAaaaaaaaaag#",
                    "#aaaaaaaaaAaaaaaaaaaaa#...###",
                    "#aaaaaaaaaAaaaaaaaaaaa####tta#",
                    "#aaaaaaaaAaaaaaaaaaAAAtttaaA#",
                    "#aaaaaaAAAAAAAaaaaaaaAAAA###",
                    "#aaA#####Aaaaa############",
                    "#aA#HHhhh#Aaaa#",
                    "#AA#HHHHH#####",
                    "#taaaaaaagA#",
                    ".#AAAAA####",
                    "..#####",
                ],
            ),
            2 => self.paint(
                10,
                -3,
                &[
                    ".........######",
                    ".......##tttaaa##",
                    ".....##ttaaaaaAaa##",
                    "....#ttaaaaaaAaaaaa#",
                    "...#twtaaaaaaAaaaaaa#",
                    "..#ttaaaaaaaAaaaaaaaa#",
                    "..#taaaaaaaaAaaaaaaaa#",
                    ".#taaaaaaaaAaaaaAAAAA#",
                    ".#aaaaaaaAAA####ttttt##",
                    "#aaaaaaaA###ttaaaAaaaag#",
                    "#aaaaaA##ttaaaaaAaaqwga#",
                    "#aaaA##taaaaaaaAaaawgga#",
                    "#aA##taaaaaaAAAA#######",
                    "###taaaaaAAA####",
                    "#taaaaAAA###",
                    "#aaaAA###",
                    ".#AA##",
                    "..##",
                ],
            ),
            3 => self.paint(
                8,
                8,
                &[
                    "..................#######",
                    ".............#####tttttaa#",
                    ".........####ttttaaaaagwg#",
                    "......###aaaaaaaAAAA#####",
                    ".....#aaAaaA####",
                    ".....#aAA###",
                    "...###AA#",
                    ".##ttaaA#",
                    "#taaAAAA#",
                    ".###A#ta#",
                    "..#aA#taA#",
                    ".#aA#.#aA#",
                    "#AA#..#AA#",
                    "###....##",
                ],
            ),
            _ => (),
        }
    }

    fn glasses(&mut self, style: u8) {
        match style {
            1 => self.paint(
                23,
                11,
                &[
                    "......####",
                    ".....#wllq#",
                    "#####qw..q#",
                    ".....#...q#",
                    "......####",
                ],
            ),
            2 => self.paint(
                23,
                11,
                &[
                    ".....######",
                    ".....#w..q#",
                    "#####q...q#",
                    ".....#...q#",
                    ".....######",
                ],
            ),
            3 => self.paint(
                23,
                11,
                &[
                    "....########",
                    "....#ntwnn#",
                    "#####nntnA#",
                    ".....#nnAA#",
                    "......####",
                ],
            ),
            4 => self.paint(
                23,
                11,
                &[
                    "...#########",
                    "...#tmwmmmm#",
                    "###AmttwmmA#",
                    "....AattwtA#",
                    ".....######",
                ],
            ),
            _ => (),
        }
    }
}
