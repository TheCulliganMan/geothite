//! Shared source-pixel geometry for the classic field and painted replays.
//! The source VM still owns the trajectory and timing of each animation object.

pub(crate) const CENTERS: [[f32; 2]; 4] = [[99., 30.], [139., 27.], [20., 77.], [60., 77.]];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub offset: [f32; 2],
    pub scale: f32,
    pub flash: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            offset: [0.; 2],
            scale: 1.,
            flash: 0.,
        }
    }
}

pub(crate) struct Particle {
    pub center: [f32; 2],
    pub color: [u8; 3],
    pub radius: u8,
}

pub(super) struct Motion<'a> {
    pub actor: Option<usize>,
    pub targets: [bool; 4],
    pub send_out: [bool; 4],
    pub recall: [bool; 4],
    pub fainted: [bool; 4],
    pub damage: [bool; 4],
    pub element: Option<&'a str>,
    pub progress: f32,
    pub impact: f32,
    pub has_objects: bool,
}

fn ramp(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0., 1.)
}

fn pulse(phase: f32) -> f32 {
    4. * phase * (1. - phase)
}

impl Motion<'_> {
    // A release is staggered only on the initial pair. A recall occupies
    // exactly the first half of a voluntary switch.
    fn release(&self, slot: usize) -> f32 {
        if self.recall[slot] {
            return ramp(self.progress, 0.5, 1.);
        }
        let paired = self.send_out[slot ^ 1];
        let delay = if paired && slot % 2 == 1 { 0.25 } else { 0. };
        ramp(self.progress, delay, delay + if paired { 0.75 } else { 1. })
    }

    pub fn pose(&self, slot: usize) -> Pose {
        let mut pose = Pose::default();
        let p = self.progress;
        if self.fainted[slot] {
            pose.offset[1] = 42. * p * p;
            pose.offset[0] = 2. * (p * 15.).sin() * (1. - p);
            pose.scale = 1. - 0.52 * p * p;
            pose.flash = 0.55 * pulse(ramp(p, 0., 0.34));
            return pose;
        }
        if self.recall[slot] && p < 0.5 {
            let shrink = ramp(p, 0.04, 0.42);
            pose.scale = 1. - shrink * shrink;
            pose.flash = ramp(p, 0., 0.22);
            pose.offset[1] = -12. * shrink;
            return pose;
        }
        if self.send_out[slot] {
            let phase = self.release(slot);
            let emerge = ramp(phase, 0.23, 0.68);
            pose.scale = 1. - (1. - emerge).powi(2);
            pose.flash = 1. - ramp(phase, 0.27, 0.65);
            pose.offset[1] =
                -10. * pulse(ramp(phase, 0.23, 0.84)) - 2. * pulse(ramp(phase, 0.84, 1.));
            return pose;
        }
        if self.actor == Some(slot) && self.element.is_some() {
            let wind_up = pulse(ramp(p, 0., 0.23));
            let strike = pulse(ramp(p, 0.21, 0.61));
            let toward = self
                .targets
                .iter()
                .position(|&hit| hit)
                .map_or(if slot < 2 { -1. } else { 1. }, |i| {
                    (CENTERS[i][0] - CENTERS[slot][0]).signum()
                });
            pose.offset = [toward * (5. * strike - 3. * wind_up), -3. * strike];
        }
        if self.damage[slot] {
            let hit = ramp(p, self.impact, self.impact + 0.23);
            pose.offset[0] += (hit * 15.).sin() * 4. * (1. - hit);
            pose.flash = 0.8 * pulse(ramp(hit, 0., 0.65));
        }
        pose
    }

    /// Remap the two source anchors onto an ordered pair of slots. Weight
    /// the translation by projection on the source diagonal so curved paths,
    /// rings and off-axis trails retain their local shape. A shared origin
    /// splits into a fan only once a particle leaves the attacker.
    pub fn project(&self, [x, y]: [f32; 2]) -> Vec<[f32; 2]> {
        let Some(actor) = self.actor else {
            return vec![[x, y]];
        };
        let (ax, ay, dx, dy) = if actor >= 2 {
            (40., 80., 80., -48.)
        } else {
            (120., 32., -80., 48.)
        };
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        let [sx, sy] = CENTERS[actor];
        let mut points = Vec::with_capacity(3);
        for (slot, [tx, ty]) in CENTERS.into_iter().enumerate() {
            if !self.targets[slot] {
                continue;
            }
            points.push([
                sx + t * (tx - sx) + 0.75 * (x - ax - t * dx),
                sy + t * (ty - sy) + 0.75 * (y - ay - t * dy),
            ]);
            if t < 0.07 {
                break;
            }
        }
        if points.is_empty() {
            points.push([sx + 0.75 * (x - ax), sy + 0.75 * (y - ay)]);
        }
        points
    }

    pub fn particles(&self) -> Vec<Particle> {
        let mut out = Vec::new();
        let p = self.progress;
        let tint = match self.element.unwrap_or_default() {
            "WATER" => [71, 175, 255],
            "ICE" => [133, 242, 255],
            "FIRE" => [255, 112, 56],
            "ELECTRIC" => [255, 219, 68],
            "GRASS" | "BUG" => [117, 228, 123],
            "PSYCHIC" | "FAIRY" => [255, 140, 191],
            "GHOST" | "DARK" | "POISON" => [190, 129, 255],
            "GROUND" | "ROCK" => [224, 164, 88],
            _ => [255, 228, 164],
        };
        for (slot, [x, y]) in CENTERS.into_iter().enumerate() {
            if self.send_out[slot] {
                let recalling = self.recall[slot] && p < 0.5;
                let phase = if recalling {
                    1. - 2. * p
                } else {
                    self.release(slot)
                };
                if phase <= 0. || phase >= 1. {
                    continue;
                }
                if phase < 0.28 {
                    let flight = phase / 0.28;
                    let cx = x + (1. - flight) * if slot < 2 { 21. } else { -21. };
                    let cy = y + 6. - pulse(flight) * 14.;
                    for row in -3_i32..=3 {
                        let radius = if row.abs() == 3 {
                            1
                        } else if row.abs() == 2 {
                            2
                        } else {
                            3
                        };
                        for column in -radius..=radius {
                            let color = if row == 0
                                || column == -radius
                                || column == radius
                                || row.abs() == 3
                            {
                                [28, 38, 61]
                            } else if row < 0 {
                                [247, 82, 71]
                            } else {
                                [255, 249, 224]
                            };
                            out.push(Particle {
                                center: [cx + column as f32, cy + row as f32],
                                color,
                                radius: 0,
                            });
                        }
                    }
                }
                burst(
                    &mut out,
                    [x, y + 5.],
                    ramp(phase, 0.22, 0.9),
                    [98, 241, 215],
                    15,
                );
            } else if self.fainted[slot] {
                burst(
                    &mut out,
                    [x, y + 10.],
                    ramp(p, 0.32, 0.98),
                    [200, 217, 237],
                    7,
                );
            } else if self.damage[slot] || self.targets[slot] && self.element.is_some() {
                let phase = ramp(p, self.impact - 0.09, self.impact + 0.28);
                burst(&mut out, [x, y], phase, tint, 10);
                if let Some(actor) = self.actor
                    && actor != slot
                    && self.damage[slot]
                    && self.element.is_some()
                    && (!self.has_objects || matches!(self.element, Some("ICE" | "FIRE")))
                {
                    let [sx, sy] = CENTERS[actor];
                    let ice = self.element == Some("ICE");
                    for trail in 0..if ice { 3 } else { 1 } {
                        for n in 0..12 {
                            let t = ramp(
                                p - n as f32 * 0.009 - trail as f32 * 0.042,
                                0.14,
                                self.impact,
                            );
                            if t <= 0. || t >= 1. {
                                continue;
                            }
                            let arc = pulse(t);
                            let swirl = if ice {
                                (t * 9. + trail as f32 * 2.1).sin() * 7. * arc
                            } else {
                                0.
                            };
                            let center = [sx + (x - sx) * t, sy + (y - sy) * t - 7. * arc + swirl];
                            let color = match n {
                                0..=2 => [255, 255, 245],
                                3..=7 => tint,
                                _ if ice => [81, 170, 245],
                                _ if self.element == Some("FIRE") => [250, 65, 46],
                                _ => tint,
                            };
                            out.push(Particle {
                                center,
                                color,
                                radius: if !ice && n < 4 { 2 } else { u8::from(n < 8) },
                            });
                            if ice && n == 0 {
                                for d in [-3., -2., 2., 3.] {
                                    out.push(Particle {
                                        center: [center[0], center[1] + d],
                                        color,
                                        radius: 0,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

fn burst(out: &mut Vec<Particle>, [x, y]: [f32; 2], phase: f32, tint: [u8; 3], rays: u8) {
    if phase <= 0. || phase >= 1. {
        return;
    }
    for i in 0..rays {
        let angle = f32::from(i) * std::f32::consts::TAU / f32::from(rays) + phase * 0.35;
        let length = (14. + f32::from((i * 7) % 9)) * (1. - (1. - phase).powi(2));
        for j in 0..3 {
            let r = length - (j as f32 * 2. * pulse(phase));
            out.push(Particle {
                center: [
                    x + r * angle.cos(),
                    y + r * angle.sin() * 0.85 + phase * phase * 4.,
                ],
                color: if (i % 2 == 1 && j == 0) || j == 2 {
                    [255, 255, 238]
                } else {
                    tint
                },
                radius: u8::from(phase < 0.67 && j == 0),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CENTERS, Motion};

    fn motion() -> Motion<'static> {
        Motion {
            actor: Some(3),
            targets: [true, true, false, false],
            send_out: [false; 4],
            recall: [false; 4],
            fainted: [false; 4],
            damage: [true, true, false, false],
            element: Some("ICE"),
            progress: 0.55,
            impact: 0.5,
            has_objects: true,
        }
    }

    #[test]
    fn one_cast_has_one_origin_and_two_simultaneous_hits() {
        let cast = motion();
        assert_eq!(cast.project([40., 80.]), [CENTERS[3]]);
        assert_eq!(cast.project([120., 32.]), [CENTERS[0], CENTERS[1]]);
        assert!(cast.pose(0).flash > 0.);
        assert_eq!(cast.pose(0).flash, cast.pose(1).flash);
        assert_eq!(cast.pose(2).offset, [0.; 2]);
    }

    #[test]
    fn opposing_partner_can_select_either_ally_or_its_own_teammate() {
        let mut cast = motion();
        cast.actor = Some(1);
        for slot in [0, 2, 3] {
            cast.targets = std::array::from_fn(|i| i == slot);
            assert_eq!(cast.project([120., 32.]), [CENTERS[1]]);
            assert_eq!(cast.project([40., 80.]), [CENTERS[slot]]);
        }
    }

    #[test]
    fn recall_changes_occupant_only_while_the_position_is_empty() {
        let mut switch = motion();
        switch.element = None;
        switch.send_out[3] = true;
        switch.recall[3] = true;
        for (tick, scale) in [(0., 1.), (0.49, 0.), (0.50, 0.), (0.60, 0.), (1., 1.)] {
            switch.progress = tick;
            assert_eq!(switch.pose(3).scale, scale);
            assert_eq!(switch.pose(2).scale, 1.);
            assert_eq!(switch.pose(2).offset, [0.; 2]);
        }
    }
}
