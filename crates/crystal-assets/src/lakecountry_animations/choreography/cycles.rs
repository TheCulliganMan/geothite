//! Stage directions for animated drawings. A small cel occupies one object
//! and a close-up occupies four. Split the backing layers vertically whenever
//! a close-up and two backing layers share the stage.
use super::{Picture, Point, Stage, travel, wave};
use crate::lakecountry_animations::design::{Ink, Motif};
use crate::lakecountry_animations::scene::Scene;

impl Scene {
    pub(super) fn focus(self) -> Point {
        match self {
            Self::Fence => (54, 92),
            Self::Squall | Self::Sun => (57, 63),
            Self::Rewind | Self::Chorus => (52, 80),
            Self::Talus => (132, 67),
            _ => (132, 54),
        }
    }
}

impl Stage<'_> {
    fn cel(&self, scene: Scene, tick: i32) -> Picture {
        Picture(Motif::Cel(scene, tick.rem_euclid(4) as u8), self.lead.1)
    }

    pub(super) fn gather(&mut self, scene: Scene, t: i32) {
        use Scene::*;
        let p = self.cel(scene, t / 2);
        let b = self.foil;
        let radius = 26 - t * 2;
        let bob = wave(t, 12);
        match scene {
            Shoal | Skip | Rod | Buoy => {
                // Break the surface between two converging ripples.
                self.small(b, 52 - radius, 95 + bob / 2);
                self.small(b, 52 + radius, 91 - bob / 2);
                self.small(p, 44 + 2 * t, 102 - t * 3 - bob);
            }
            Storm | Sod | Fence | Rink | Talus => {
                self.small(b, 52 + radius, 101 - bob * 2);
                self.small(b, 52 - radius, 98 - bob);
                self.small(p, 52 + wave(t * 4, 3), 110 - t * 3);
            }
            Kiln | Decoy | Spike | Sap | Tag => {
                self.small(b, 41 + t * 4, 82 - bob);
                self.small(b, 38 + t * 3, 98 - bob);
                self.large(p, 56 - bob, 86 + bob / 2);
            }
            Owl | Sonar | Hatch | Sip | Serpent | Gust => {
                self.small(b, 54 + wave(t * 2, 22), 90 - 3 * t);
                self.large(p, 52 - wave(t * 2, 10), 104 - 4 * t);
            }
            Sun | Squall | Smoke | Chorus => {
                self.small(b, 52 - bob - t, 99 - 3 * t);
                self.small(p, 52, 94 - 4 * t);
                self.small(b, 52 + bob + t, 103 - 3 * t);
            }
            Bur | Ore | Curd | Dew | Stack | Rewind => {
                let dx = wave(t * 2 + 4, radius);
                let dy = wave(t * 2, radius);
                self.small(b, 52 - dx, 86 - dy);
                self.small(p, 52, 82 - bob);
                self.small(b, 52 + dx, 86 + dy);
            }
        }
    }

    pub(super) fn action(&mut self, scene: Scene, t: i32) {
        use Scene::*;
        let (x, y) = travel(t);
        let p = self.cel(scene, t / 2);
        let b = self.foil;
        let arch = wave(t / 2, 18);
        let curl = wave(t, 14);
        let beat = wave(t * 2, 11);
        let gap = 16 - t;
        match scene {
            Shoal => {
                for i in 0..3 {
                    let (u, v) = travel(t - i * 2);
                    let z = wave(2 * t - 3 * i, 7);
                    self.small(self.cel(scene, t + i), u, v + z + (i - 1) * 9);
                }
            }
            Skip => {
                // Leave each ripple where the stone landed. Three skips,
                // with the last one breaking into the close-up.
                let step = t / 5 * 5;
                let (u, v) = travel(step);
                let height = [0, 11, 15, 13, 7][t as usize % 5];
                self.small(b, u, v + 9);
                self.small(b, u - 18, v + 13);
                self.small(self.cel(scene, t), x, y + 6 - height);
            }
            Kiln => {
                let (u, v) = travel(t * t / 16);
                self.small(b, u - 20, v + 9 - curl);
                self.large(p, u, v + curl - arch / 2);
            }
            Storm => {
                let (u, v) = travel(t / 4 * 4);
                self.small(b, u - 4, v - 17);
                self.large(self.cel(scene, t), x, y - beat.abs() + 5);
            }
            Bur => {
                let spread = wave(t / 2, 20);
                for i in [-1, 0, 1] {
                    self.small(if i == 0 { b } else { p }, x + i * beat, y + i * spread);
                }
            }
            Hatch => {
                for i in 0..3 {
                    let a = 2 * t + 5 * i;
                    self.small(self.cel(scene, t + i), x + wave(a, 16), y + wave(a + 4, 16));
                }
            }
            Curd => {
                self.small(p, x, y + 5 - 2 * curl.abs());
                self.small(
                    self.cel(scene, t / 2 + 2),
                    x - 13,
                    y + 9 - 2 * wave(t - 4, 12).abs(),
                );
                self.small(b, x - 4, y + 12);
            }
            Ore => {
                let u = 52 + (t * 9).min(80);
                self.small(b, u - gap, 54 + beat);
                self.large(p, u, 54 + gap * 2 + curl / 2);
            }
            Spike => {
                let (u, v) = travel(3 * t - 32);
                self.small(b, x + 10, y - 4);
                self.large(p, u, v + wave(t * 4, gap / 4));
            }
            Rink => {
                let turn = (t - 10).max(0);
                self.small(b, 44 + 6 * t, 88 - turn * 5);
                self.large(p, 52 + 8 * t - 8 * turn, 88 + curl / 2 - 6 * turn);
            }
            Owl => {
                self.small(b, 116 + t, 44 - arch / 2);
                self.large(p, x + arch / 2, y - arch);
            }
            Decoy => {
                // Opposing flankers cross while the real strike hangs back.
                let (u, v) = travel(2 * t - 16);
                self.small(p, x + curl, y - beat - gap / 2);
                self.small(self.cel(scene, t / 2 + 2), x - curl, y + beat + gap / 2);
                self.small(b, u, v);
            }
            Sod => {
                for i in 0..3 {
                    let (u, v) = travel(t - 4 * i);
                    let lift = wave(t * 2 - 4 * i, 13);
                    self.small(self.cel(scene, t + i), u, v + 6 - lift);
                }
            }
            Gust => {
                self.small(b, x + wave(3 * t, 21), y - 12 + curl);
                self.large(self.cel(scene, t), x, y + beat / 2);
            }
            Sonar => {
                self.small(p, 60 + t * 2, 70 - beat);
                self.small(b, 68 + t * 3, 68 - t / 2);
                self.small(b, 68 + (t * 8) % 72, 65 - t / 2);
            }
            Dew => {
                let z = wave(t * 2, 9);
                self.small(b, x + z, y + 9 - arch / 2);
                self.large(p, x - z, y - arch);
            }
            Sap => {
                self.small(b, x - 26, y + 5 + (t % 6) * 4);
                self.large(p, x - arch, y - curl / 2);
            }
            Tag => {
                let (u, v) = travel(2 * t);
                let (m, n) = travel(2 * t - 16);
                self.small(p, u, v - curl);
                self.small(b, x, y + 9);
                self.small(self.cel(scene, t + 2), m, n - curl);
            }
            Stack => {
                self.small(b, x - 16, y - arch);
                self.large(p, x, y - curl.abs() + 5);
            }
            Rod => {
                let (u, v) = travel(t * 2 - 8);
                self.small(b, u, 89 - (t - 8).max(0) * 4);
                self.large(p, 62 + t * 4, 77 - arch - t);
            }
            Smoke => {
                self.small(b, x + curl, 95 - 2 * t);
                self.large(p, x + beat / 2, 98 - 3 * t);
            }
            Buoy => {
                self.small(b, 68 + t * 4, 74 - t);
                self.large(p, 55 + t, 81 + beat / 2);
            }
            Sip => {
                self.small(b, x - 14, y + 8 - curl);
                self.large(self.cel(scene, t), x + arch, y - arch + beat / 2);
            }
            Serpent => {
                self.small(b, x - 21, y + 10 - wave(t - 3, 13));
                self.large(p, x, y - curl);
            }
            Fence => {
                for i in [-1, 0, 1] {
                    let drop = (t - 9 - i * 3).clamp(-6, 0);
                    self.small(p, 54 + 18 * i, 93 + drop * 7);
                }
            }
            Sun | Squall => {
                let h = if scene == Sun {
                    88 - 2 * t
                } else {
                    64 - arch / 3
                };
                self.large(p, 54 + curl / 3, h);
                self.small(
                    b,
                    54 + curl * 2,
                    if scene == Sun {
                        86 - arch
                    } else {
                        h + (t % 5) * 9
                    },
                );
            }
            Rewind => {
                for i in 0..3 {
                    let a = 5 * i - 2 * t;
                    self.small(
                        self.cel(scene, t + i),
                        52 + wave(a, 9 + gap),
                        80 + wave(a + 4, gap),
                    );
                }
            }
            Talus => {
                // Stones fly over the target before the spikes grow.
                for i in 0..3 {
                    let (u, v) = travel(t - i);
                    self.small(b, u + 12 - i * 9, v + 9 + i * 5 - arch * 3 / 2);
                }
            }
            Chorus => {
                self.small(b, 52 - curl * 2, 70 - beat);
                self.large(p, 52 + beat / 2, 88 - arch / 2);
            }
        }
    }

    pub(super) fn field(&mut self, scene: Scene, t: i32) {
        let (x, y) = scene.focus();
        let lift = if scene == Scene::Talus { 4 } else { 2 };
        self.small(self.foil, x + 12 * t - 14, y - 9);
        self.large(self.cel(scene, t + 1), x, y - lift * t);
    }

    pub(super) fn release(&mut self, scene: Scene, t: i32) {
        use Scene::*;
        let (x, y) = scene.focus();
        let b = self.foil;
        let p = self.cel(scene, t / 2);
        let r = t * 2 + 6;
        let z = wave(t, 12);
        match scene {
            Sip | Stack => {
                // Feed the stolen energy back into the caster.
                let (u, v) = travel(16 - (t - 3) * 3);
                self.small(b, u, v - z);
                self.small(b, u + 8, v + z);
                if t >= 7 {
                    self.small(Picture(Motif::Star, Ink::Gold), 50, 87 - (t - 7) * 6);
                }
            }
            Fence | Talus => {
                for i in [-1, 0, 1] {
                    let fall = (t + i * 2 - 6).max(0);
                    self.small(p, x + 17 * i, y - 4 + fall * fall / 2);
                }
            }
            Sun | Squall => {
                if t < 8 {
                    self.large(p, x, y - t);
                }
                for i in [0, 1] {
                    let fall = (t * 4 + 23 * i) % 46;
                    let h = if scene == Sun { 102 - fall } else { y + fall };
                    self.small(b, x + 16 - i * 32 - t / 2, h);
                }
            }
            Chorus | Rewind => {
                let turn = if scene == Rewind { -t } else { t };
                self.small(b, x + wave(turn, r), y - t - wave(turn + 4, r));
                self.small(b, x - wave(turn, r), y - t + wave(turn + 4, r));
                if t < 7 {
                    self.small(p, x, y - 2 * t);
                }
            }
            Tag | Curd => {
                // Second contact follows the first burst.
                if t < 6 {
                    self.large(p, x - 8 * (5 - t), y + 4 * (5 - t));
                } else {
                    self.large(Picture(Motif::Burst(((t - 6) / 2) as u8), b.1), x, y);
                }
                self.small(b, x - t, y - t * 2);
            }
            Rod | Sonar | Gust | Decoy | Hatch | Serpent => {
                let dx = wave(t * 2, r);
                let dy = wave(t * 2 + 4, r / 2);
                self.small(b, x - dx, y - dy);
                self.small(b, x + dx, y + dy);
                if t < 8 {
                    self.small(p, x - z, y - t);
                }
            }
            Shoal | Skip | Kiln | Spike | Rink | Owl | Smoke | Buoy => {
                self.small(b, x - r, y + z);
                self.small(b, x - r + 9, y - 16 + z);
                self.small(p, x + 3 * (t - 3), y - t - z / 2);
            }
            Storm | Bur | Ore | Sod | Dew | Sap => {
                for i in [-1, 0, 1] {
                    let h = y - z + t * t / 5 + i * 4;
                    self.small(if i == 0 { p } else { b }, x + i * r, h);
                }
            }
        }
    }
}
