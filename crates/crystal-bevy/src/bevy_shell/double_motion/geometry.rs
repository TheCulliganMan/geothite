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
    pub contact_age: Option<u32>,
    pub has_objects: bool,
}

fn ramp(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0., 1.)
}

fn pulse(phase: f32) -> f32 {
    4. * phase * (1. - phase)
}

fn ease(value: f32, from: f32, to: f32) -> f32 {
    let t = ramp(value, from, to);
    t * t * (3. - 2. * t)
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

    pub(super) fn entry_progress(&self, slot: usize) -> Option<f32> {
        if !self.send_out[slot] {
            return None;
        }
        let release = self.release(slot);
        // Start gathering while the ball flash fades. A withdrawing
        // partner and a partner still waiting in its ball both have zero.
        (release >= 0.38).then(|| ramp(release, 0.38, 1.))
    }

    pub fn pose(&self, slot: usize) -> Pose {
        let mut pose = Pose::default();
        let p = self.progress;
        let facing = if slot < 2 { -1. } else { 1. };
        if self.fainted[slot] {
            // Knees give way first, then the silhouette falls below the
            // platform. Keep it down through the snapshot handoff.
            let buckle = pulse(ramp(p, 0., 0.32));
            let fall = ramp(p, 0.22, 0.94);
            pose.offset[0] = facing * (2. * buckle - 3. * fall);
            pose.offset[1] = 3. * buckle + 41. * fall * fall;
            pose.scale = (1. - 0.2 * fall) * (1. - ease(fall, 0.65, 1.));
            pose.flash = 0.45 * pulse(ramp(p, 0., 0.24));
            return pose;
        }
        if self.recall[slot] && p < 0.5 {
            let shrink = ease(p, 0.07, 0.37);
            pose.scale = 1. - shrink;
            pose.flash = ease(p, 0., 0.23);
            pose.offset = [-2. * facing * pulse(shrink), -14. * shrink];
            return pose;
        }
        if self.send_out[slot] {
            let phase = self.release(slot);
            // The ball meets the field 14 pixels above the feet. Finish the
            // arc as the species' own landing drawings take over.
            let emerge = ease(phase, 0.25, 0.54);
            let arc = pulse(emerge);
            pose.scale = emerge;
            pose.flash = 1. - ease(phase, 0.28, 0.51);
            pose.offset = [facing * 3. * arc, -14. * (1. - emerge) - 3. * arc];
            return pose;
        }
        if self.actor == Some(slot) && self.element.is_some() {
            // Aim a spread move downfield, a partner move across the row,
            // and a self move in place. Casts release before contact.
            let toward = if self.targets[slot ^ 2] || self.targets[slot ^ 3] {
                facing
            } else if self.targets[slot ^ 1] {
                (CENTERS[slot ^ 1][0] - CENTERS[slot][0]).signum()
            } else {
                0.
            };
            let peak = (self.impact * if self.has_objects { 0.45 } else { 1. }).max(0.04);
            let load = ease(p, 0., peak * 0.52);
            let snap = ease(p, peak * 0.62, peak);
            let settle = ease(p, peak, (peak + 0.28).min(1.));
            let reach = if self.has_objects { 2. } else { 5. };
            let brace = load - snap;
            let strike = snap - settle;
            pose.offset[0] = toward * (reach * strike - 2. * brace);
            pose.offset[1] = 2. * brace - if slot < 2 { 2. * strike } else { 0. };
        }
        if self.damage[slot]
            && let Some(age) = self.contact_age
        {
            // Fixed-length recoil, restarted by each hit. A long source
            // animation must not turn a short flinch into a long shake.
            let age = age as f32;
            let away = self.actor.filter(|&i| i != slot).map_or(-facing, |i| {
                (CENTERS[slot][0] - CENTERS[i][0]).signum()
            });
            let kick = ease(age, 0., 2.) - ease(age, 2., 7.);
            let rebound = pulse(ramp(age, 6., 11.));
            pose.offset[0] += away * (4. * kick - rebound);
            pose.offset[1] += facing * 2. * kick;
            pose.flash = 0.7 * (1. - ease(age, 0., 5.));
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
                let phase = self
                    .contact_age
                    .map_or(0., |age| ramp(age as f32 + 1., 0., 13.));
                burst(&mut out, [x, y], phase, tint, 10);
                if let Some(actor) = self.actor
                    && actor != slot
                    && self.damage[slot]
                    && self.element.is_some()
                    && self.impact > 0.
                    && (!self.has_objects || matches!(self.element, Some("ICE" | "FIRE")))
                {
                    let [sx, sy] = CENTERS[actor];
                    let ice = self.element == Some("ICE");
                    for trail in 0..if ice { 3 } else { 1 } {
                        for n in 0..12 {
                            let t = ramp(
                                p - n as f32 * 0.009 - trail as f32 * 0.042,
                                self.impact * 0.3,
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
            contact_age: Some(2),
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
    fn sheets_start_on_the_individual_release_and_never_on_recall() {
        let mut release = motion();
        release.send_out = [true, true, false, false];
        release.progress = 0.4;
        assert!(release.entry_progress(0).is_some());
        assert_eq!(release.entry_progress(1), None);
        assert_eq!(release.entry_progress(2), None);
        release.progress = 0.65;
        assert!(release.entry_progress(1).is_some());
        release.recall[0] = true;
        release.progress = 0.45;
        assert_eq!(release.entry_progress(0), None);
        release.progress = 0.75;
        assert!(release.entry_progress(0).is_some());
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
