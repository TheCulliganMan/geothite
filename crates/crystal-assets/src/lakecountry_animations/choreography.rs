//! Score in two-tick cels. Anchors include the hardware's (8,16) offset.
//! Each HORN contributes three tiles per scanline, so fit at most three
//! overlapping pieces. A large drawing uses two per row, leaving one layer
//! for contrasting ink. Even the busiest pose uses only 36 of the 40 tiles.

mod cycles;

use super::bank::{Bank, Picture};
use super::design::{Design, Ink, Motif, Motion};
use super::drawing::Point;
use crate::minnesota_signature_animations::Script;

const WAVE: [i32; 16] = [
    0, 6, 11, 15, 16, 15, 11, 6, 0, -6, -11, -15, -16, -15, -11, -6,
];

fn wave(t: i32, size: i32) -> i32 {
    WAVE[t.rem_euclid(16) as usize] * size / 16
}

fn travel(t: i32) -> Point {
    let t = t.clamp(0, 16);
    (52 + 5 * t, 86 - 2 * t)
}

struct Stage<'a> {
    script: Script,
    bank: &'a mut Bank,
    pieces: Vec<(String, i32, i32)>,
    lead: Picture,
    foil: Picture,
}

impl Stage<'_> {
    fn small(&mut self, picture: Picture, x: i32, y: i32) {
        self.place(picture, x, y, false);
    }
    fn large(&mut self, picture: Picture, x: i32, y: i32) {
        self.place(picture, x, y, true);
    }

    fn place(&mut self, picture: Picture, x: i32, y: i32, large: bool) {
        let (x, y) = if large {
            (x.clamp(36, 144), y.clamp(34, 110))
        } else {
            (x.clamp(24, 156), y.clamp(26, 118))
        };
        for (name, dx, dy) in self.bank.parts(picture, large) {
            self.pieces.push((name.clone(), x + dx, y + dy));
        }
    }

    fn hold(&mut self, frames: u8) {
        let parts = self
            .pieces
            .iter()
            .map(|(key, x, y)| (key.as_str(), *x, *y))
            .collect::<Vec<_>>();
        self.script.pose(&parts, frames);
        self.pieces.clear();
    }

    fn windup(&mut self, motion: Motion, t: i32) {
        use Motion::*;
        let (a, b) = (self.lead, self.foil);
        let gap = 24 - 2 * t;
        let bob = wave(t, 6);
        match motion {
            Scene(scene) => self.gather(scene, t),
            Cross | Rush | Stampede | Feint | Jab | Sweep => {
                let x = 54 - bob;
                self.small(b, x - 12, 86 - gap);
                self.small(b, x + 12, 86 + gap);
                if t < 5 {
                    self.small(a, x, 86 + bob);
                } else {
                    self.large(a, x, 86 + bob);
                }
            }
            Quake | Collapse | Ambush | Pincer | Snap => {
                for sign in [-1, 1] {
                    self.small(b, 52 + sign * gap, 97 - t * 3 + sign * bob);
                }
                self.small(a, 52, 98 - 2 * t);
            }
            Chorus | Pulse | Thunder | Comet | Ray | Gust => {
                self.small(b, 52 + wave(t * 2, 23), 98 - 3 * t);
                self.small(b, 52 - wave(t * 2, 23), 76 - 3 * t);
                if t < 5 {
                    self.small(a, 52, 84 - t);
                } else {
                    self.large(a, 52, 84 - t);
                }
            }
            Dome | Mend | Skateway | Barricade | Thaw => {
                self.small(b, 52 - gap, 99 - bob * 3);
                self.small(b, 52 + gap, 99 - bob * 3);
                self.small(a, 52, 100 - 3 * t);
            }
            _ => {
                let dx = wave(t + 4, gap);
                let dy = wave(t, gap);
                self.small(b, 52 + dx, 86 + dy);
                self.small(a, 52, 86 - bob);
                self.small(b, 52 - dx, 86 - dy);
            }
        }
        self.hold(2);
    }

    fn flight(&mut self, motion: Motion, t: i32) {
        use Motion::*;
        let (a, b) = (self.lead, self.foil);
        let (x, y) = travel(t);
        let arch = wave(t / 2, 16);
        let spin = wave(t * 2, 12);
        let rise = wave(t, 13);
        let gap = 16 - t;
        match motion {
            Scene(scene) => self.action(scene, t),
            Pulse => {
                self.small(b, x - 27, y + 14);
                self.small(b, x - 12, y - 4);
                if t % 6 < 3 {
                    self.large(a, x, y);
                } else {
                    self.small(a, x, y);
                }
            }
            Rush | Jab => {
                // Store tension on the low side, then overtake the wake.
                let speed = if motion == Rush {
                    t * t / 16
                } else {
                    (t * 3 - 28).clamp(0, 16)
                };
                let (u, v) = travel(speed);
                self.small(b, u - 24, v + 6);
                self.large(a, u, v + arch / 3);
            }
            Volley | Scatter => {
                for i in [-1_i32, 0, 1] {
                    let (u, v) = travel(t - i.abs() * 2);
                    let arc = if motion == Volley {
                        i * arch
                    } else {
                        i * (20 - gap) - arch
                    };
                    self.small(if i == 0 && motion == Scatter { b } else { a }, u, v + arc);
                }
            }
            Helix | Drill => {
                let dy = if motion == Helix { rise } else { spin };
                let dx = if motion == Helix {
                    wave(t + 4, 14)
                } else {
                    wave(2 * t + 4, 8) - 15
                };
                self.small(b, x + dx, y + dy);
                self.small(a, x, y - arch / 3);
                self.small(b, x - dx - 14, y - dy);
            }
            Leech => {
                self.small(b, x - 18, y + rise + 7);
                self.small(b, x - 32, y + 14 - rise);
                self.small(a, x, y - arch / 2);
            }
            Beam | Ray => {
                // The ray splits and refracts. Rail and signal beams stack
                // instead, extending from the release point along the axis.
                let bend = if motion == Ray { arch } else { 0 };
                self.small(a, x, y);
                self.small(b, x - 19, y + 8 - bend);
                self.small(b, x - 38, y + 15 + bend);
            }
            Cross | Pincer | Fork => {
                let spread = match motion {
                    Cross => gap * 2 - 6,
                    Pincer => 12 + arch - gap / 2,
                    _ => arch + 3,
                };
                let x = if motion == Pincer {
                    52 + (t * 8).min(80)
                } else {
                    x
                };
                self.small(a, x + spin / 2, y - spread);
                self.small(a, x - spin / 2, y + spread);
                self.small(b, x - 17, y + 6);
            }
            Ambush => {
                if t < 10 {
                    self.small(b, 56, 95 - t * 3);
                    self.small(Picture(Motif::Ripple, a.1), x + 4, 94);
                    self.small(Picture(Motif::Ripple, a.1), x + 24, 94);
                } else {
                    self.small(b, 119, 88 + spin);
                    self.large(a, 132, 96 - 7 * (t - 10));
                }
            }
            Waltz => {
                self.small(b, x - 10 + wave(t, 19), y + wave(t + 4, 19));
                self.small(a, x + wave(t * 2 + 4, 11), y - rise);
                self.small(b, x - 10 - wave(t, 19), y - wave(t + 4, 19));
            }
            Gust => {
                for i in 0..3 {
                    self.small(
                        if i == 1 { a } else { b },
                        x - 9 * i,
                        y + wave(t * 2 - 3 * i, 11) + 6 * i,
                    );
                }
            }
            Chorus => {
                self.small(a, x, y + rise / 2);
                self.small(b, x - 17, y + 8 + spin);
                self.small(b, 137 - t * 2, 43 + t + spin / 2);
            }
            Scuffle => {
                let u = 52 + (t * 9).min(80);
                let v = 86 - (t * 4).min(32);
                self.small(b, u + rise, v - spin);
                self.large(a, u + spin / 2, v + spin / 2);
            }
            Comet => {
                let h = arch * 3 / 2;
                self.small(b, x - 22, y - h + 9 + rise / 2);
                self.small(b, x - 10, y - h + 4);
                self.small(a, x, y - h);
            }
            Sweep => {
                self.small(b, 64 + wave(t - 4, 21), 88 - rise);
                self.large(a, x, y + arch);
            }
            Lash | Stitch => {
                let kink = if motion == Lash { 1 } else { 3 };
                for i in 0..3 {
                    let (u, v) = travel(t - 3 * i);
                    self.small(
                        if i == 0 { a } else { b },
                        u,
                        v + wave((t - i * 2) * kink, 12),
                    );
                }
            }
            Hooked | Feint => {
                let u = if motion == Hooked {
                    x + arch * 2
                } else {
                    x + rise
                };
                let v = if motion == Hooked {
                    y + rise + arch
                } else {
                    y - arch + spin / 2
                };
                self.small(a, u, v);
                self.small(b, u - 14, v + spin / 2);
                self.small(b, u - 24, v + rise);
            }
            Spring => {
                let launch = (t - 5).max(0);
                let u = 52 + launch * 80 / 11;
                let v = 86 - 32 * launch / 11 - wave(launch * 8 / 11, 22);
                self.small(b, u - 24, v + 14);
                self.small(b, u - 12, v + 8);
                self.small(a, u, v);
            }
            Bank => {
                let (u, v) = if t <= 10 {
                    (52 + t * 9, 86 + t)
                } else {
                    (142 - (t - 10) * 2, 96 - (t - 10) * 7)
                };
                self.small(b, u - 16, v + spin / 2);
                self.small(b, u - 28, v + rise);
                self.small(a, u, v);
            }
            Thunder => {
                self.small(b, x - 21, y - arch + 9);
                self.small(b, x - 5, y - arch - 4 + spin / 3);
                self.small(a, x + 4, y - arch + spin / 2);
            }
            Stampede | Quake | Tracks => {
                for i in 0..3 {
                    let step = (t / 3 - i).max(0);
                    let u = 52 + step * 16;
                    let ground = 86 - step * 6;
                    let lift = match motion {
                        Stampede => wave(t * 3 - i * 5, 10),
                        Quake => 12 - 6 * (t % 3),
                        _ => {
                            if step % 2 == 0 {
                                -7
                            } else {
                                7
                            }
                        }
                    };
                    self.small(
                        if i == 2 && motion != Tracks { b } else { a },
                        u,
                        ground + lift,
                    );
                }
            }
            Flock => {
                self.small(a, x, y + spin / 3);
                self.small(a, x - 17, y + 14 + spin / 4);
                self.small(a, x - 25, y - 9 - spin / 4);
            }
            Collapse => {
                self.small(b, x, 74 + spin / 3);
                self.small(a, x + 8, 26 + t * 2);
                self.small(a, x - 15, 32 + t * 2 + spin / 2);
            }
            Snap => {
                self.small(b, 132 - gap * 4, 54 + gap * 2);
                self.small(b, 132 + gap, 54 - gap);
                self.small(a, 132, 54);
            }
            Dome => {
                self.small(b, 52 + wave(t + 4, 22), 82 - arch);
                self.large(a, 52, 96 - t * 2);
            }
            Mend => {
                self.small(a, 52 - gap, 85 + rise);
                self.small(b, 52, 86 - t);
                self.small(a, 52 + gap, 85 - rise);
            }
            Skateway => {
                self.small(a, 34 + t * 3, 96 - t);
                self.small(b, 38 + t * 2, 101 - t / 2);
                self.small(b, 31 + t, 104 - t / 2);
            }
            Barricade => {
                for i in 0..3 {
                    self.small(
                        a,
                        53 + ((i + 1) % 2) * 6,
                        98 - i * 11 - (i * 5 - t).max(0) * 3,
                    );
                }
            }
            Thaw => {
                self.small(b, 52 - rise, 95 - t * 2);
                self.small(b, 52 + rise, 89 - t * 2);
                self.small(a, 52 + spin / 2, 82);
            }
        }
        self.hold(2);
    }

    fn resolution(&mut self, motion: Motion, t: i32) {
        use Motion::*;
        let (a, b) = (self.lead, self.foil);
        let (x, y) = if motion.targets_user() {
            (52, 85)
        } else {
            (132, 54)
        };
        let arc = wave(t, 14);
        let spread = 8 + 2 * t;
        if motion.hits_foe() && t < 3 {
            self.small(b, x - spread, y + spread);
            self.small(b, x + spread, y - spread);
            self.large(Picture(Motif::Burst(t as u8), a.1), x, y);
            self.hold(2);
            return;
        }
        match motion {
            Scene(scene) => self.release(scene, t),
            Leech => {
                let (u, v) = travel(16 - (t - 3) * 3);
                self.small(b, u, v - arc);
                self.small(b, u + 12, v + 7 - arc);
                if t >= 6 {
                    self.small(Picture(Motif::Sparks, b.1), 48, 90 - t);
                }
            }
            Dome | Mend | Skateway | Barricade | Thaw => {
                self.small(b, x - spread, 79 - t * 2);
                self.small(b, x + spread, 89 - t * 2);
                if t < 6 {
                    self.small(a, x, 84 - t * 2);
                }
            }
            Cross | Lash | Jab | Hooked | Pincer | Snap | Feint => {
                self.small(b, x - spread, y + spread);
                self.small(b, x + spread, y - spread);
                if t < 6 {
                    self.large(a, x + 8 - t * 3, y - 7 + t * 3);
                }
            }
            Rush | Sweep | Bank | Fork | Gust | Drill => {
                // Roll the crest past the far shoulder, then let it break.
                self.small(b, x - spread, y + spread);
                self.small(b, x + spread, y - spread);
                if t < 4 {
                    self.large(a, x + t * 3, y - t * 2);
                } else if t < 7 {
                    self.small(a, x + t * 3, y - t * 2);
                }
            }
            Chorus | Waltz | Helix | Ray | Thunder | Pulse | Comet => {
                let dx = wave(t + 4, spread);
                let dy = wave(t, spread);
                self.small(b, x + dx, y + dy);
                self.small(b, x - dx, y - dy);
                if t < 7 {
                    self.small(a, x, y - t);
                }
            }
            Quake | Ambush | Collapse | Stampede | Tracks | Scatter => {
                for i in [-1, 0, 1] {
                    self.small(
                        if i == 0 { a } else { b },
                        x + i * spread,
                        y + 8 - arc + i * 3 + t * t / 6,
                    );
                }
            }
            _ => {
                self.small(b, x - spread, y - arc + 3);
                self.small(b, x + spread, y + arc + 3);
                if t < 5 {
                    self.small(a, x + t * 3, y - t);
                }
            }
        }
        self.hold(2);
    }
}

pub(super) fn program(design: &Design, bank: &mut Bank) -> Vec<String> {
    let mut stage = Stage {
        script: Script::new(""),
        bank,
        pieces: Vec::new(),
        lead: Picture(design.main, design.ink),
        foil: Picture(design.accent, design.trim),
    };
    let motion = design.motion;
    stage.script.gesture(
        design.gesture,
        32,
        if motion.targets_user() { 3 } else { 4 },
    );
    stage.script.sound(design.cast);
    for t in 0..9 {
        stage.windup(motion, t);
    }
    for t in 1..=16 {
        stage.flight(motion, t);
    }
    // A dedicated overshoot cel on the last two approach ticks freezes the
    // move's silhouette before contact. Only hits produce target recoil.
    let (x, y) = match motion {
        Motion::Scene(scene) => scene.focus(),
        _ if motion.targets_user() => (52, 82),
        _ => (132, 54),
    };
    stage.small(stage.foil, x - 16, y + 10);
    stage.large(stage.lead, x, y);
    stage.hold(2);
    if !motion.hits_foe() {
        stage.script.sound(design.impact);
        for t in 0..3 {
            if let Motion::Scene(scene) = motion {
                stage.field(scene, t);
            } else {
                stage.small(Picture(Motif::Sparks, Ink::Gold), x + 8 * t - 9, y - 10);
                stage.large(stage.lead, x, y - t * 2);
            }
            stage.hold(2);
        }
    } else {
        stage.script.hit_with_sound(design.impact);
    }
    for t in 0..12 {
        stage.resolution(motion, t);
    }
    stage.script.finish()
}
