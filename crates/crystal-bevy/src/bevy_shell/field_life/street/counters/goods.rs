//! Small objects on the broad wall bay beside the door.
use super::{Counter, GILT, GLOW, INK, Paint, Period};

impl Paint<'_> {
    pub(super) fn goods(&mut self) {
        let x = self.bay();
        let period = self.street.period;
        if (x - self.door).abs() < self.traffic + 7 {
            return;
        }
        self.glyph(
            x - 7,
            -7,
            &[
                ".#############.",
                "#oaoaoaoaoaoao#",
                "#ee#eeeeeee#ee#",
                "#oo#ooooooo#oo#",
                "#ee#eeeeeee#ee#",
                ".#############.",
            ],
        );
        if matches!(period, Period::Setup | Period::Late) {
            self.glyph(
                x - 5,
                -11,
                &[".####.####.", "#aoao#ooao#", "#eoeo#eoeo#", "###########"],
            );
            if period == Period::Setup {
                let t = (self.t / 2) % 12;
                self.band(x - 5, -10, 1 + t.min(11 - t), GLOW);
            }
            return;
        }
        match self.counter {
            Counter::Garden => {
                self.glyph(
                    x - 5,
                    -12,
                    &[
                        "..p...+..a.",
                        ".pgp.+a+aga",
                        "..v.g.g..v.",
                        "vgvggvvvgvg",
                        "vvggvvvvgvv",
                    ],
                );
                let wind = [0, 1, 1, 0, -1, -1][(self.t / 3 % 6) as usize];
                self.dot(x - 3 + wind, -12, GLOW);
            }
            Counter::Kitchen => {
                self.glyph(
                    x - 5,
                    -11,
                    &["..#######..", "##aaapaaa##", ".#btttttb#.", "..#######.."],
                );
                for d in [0, 5, 11] {
                    let t = (d + self.t) % 14;
                    let u = x - 3 + d / 2 + [0, -1, -1, 0, 1, 1, 0][(t / 2) as usize];
                    self.ink(u, -12 - t / 2, GLOW, ((14 - t) * 15) as u8);
                    self.ink(u + 1, -12 - t / 2, GLOW, ((14 - t) * 8) as u8);
                }
                if self.street.served {
                    self.glyph(x - 2, -6, &[".p.p.", "ppppp", ".ppp.", "..p.."]);
                }
            }
            Counter::Supply => self.glyph(
                x - 6,
                -12,
                &[
                    ".###..pp..pp.",
                    ".+b+..#w..#w.",
                    "#+b+#.bt..bt.",
                    "#w+w#.+w..+w.",
                    "#####.##..##.",
                ],
            ),
            _ if self.street.sold => {
                self.glyph(
                    x - 4,
                    -11,
                    &["..#####..", "..#+++a..", "..#+aa#..", "..#pa+#.."],
                );
            }
            _ => {
                self.glyph(
                    x - 6,
                    -12,
                    &[
                        "......g......",
                        "..g..ppp..g..",
                        ".pap.agp.aaa.",
                        "p+pgpapaap+a.",
                        "popvoooovooo.",
                    ],
                );
                let t = self.t % 34;
                if t < 12 {
                    self.dot(x - 5 + t, -9, GLOW);
                }
            }
        }
        if period == Period::Lunch {
            self.glyph(
                x - 4,
                -6,
                &[".###.###.", "#aaapa+a#", "#apaaaaa#", ".#######."],
            );
        }
    }

    pub(super) fn departure(&mut self) {
        let x = self.bay();
        self.glyph(
            x - 5,
            -16,
            &[
                ".#########.",
                "#bbbbbbbbb#",
                "#bbb+++bbb#",
                "#bbbb+b+bb#",
                "#bbb+++bbb#",
                "#bbbbbbbbb#",
                ".#########.",
            ],
        );
        let t = (self.t / 2) % 18;
        if t < 9 {
            self.dot(x + t - 4, -15, GILT);
        }
    }

    pub(super) fn books(&mut self) {
        let x = self.bay();
        self.glyph(
            x - 5,
            -10,
            &[
                "...##..##..",
                ".#.+r#.+t#.",
                "#p#or#p#t#.",
                "#a#or#a#t#.",
                "#p#or#p#t#.",
            ],
        );
        self.band(x - 6, -5, 13, INK);
        self.band(x - 5, -4, 11, GILT);
    }
}
