//! Water hides color and markings until landing. The actual catch portrait
//! determines the silhouette, reflection and wake of each individual.
mod pose;

use super::{
    BED, Canvas, GOLD, Line, MINT, NIGHT, Palette, RED, SURFACE, Stage, Visit, WHITE, bubble, mix,
    ripple, wave,
};
use pose::Pose;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Current,
    Free,
    Background,
    Biting,
}

pub(super) struct Subject {
    pose: Option<Pose>,
    center: (i32, i32),
    size: i32,
    right: bool,
    role: Role,
    surface: bool,
}

impl Subject {
    fn cast(&self, c: &mut Canvas) {
        let Some(pose) = &self.pose else { return };
        let (x, y) = self.center;
        let w = self.size;
        if self.surface {
            // The ice or waterline catches the contact shadow, not the bed.
            for i in 0..w {
                if (0..w).any(|j| pose.opaque(i, j)) {
                    c.dot(x - w / 2 + i, SURFACE, NIGHT);
                }
            }
            return;
        }
        let height = (w * 3 / 5).clamp(9, 12);
        // The light shafts in current::depths slope left as they descend.
        // Near the bed the umbra sits almost under the body. In open water
        // it trails to the left and fades. Blend with the actual bed pixels.
        let altitude = (BED - 6 - y - w / 3).max(0);
        let top = BED - 6 - height / 2;
        let opacity = if self.role == Role::Current {
            33
        } else {
            (96 - altitude * 2 / 3).clamp(53, 90)
        };
        for j in 0..height {
            let first = j * w / height;
            let after = (j + 1) * w / height;
            let h = top + j;
            for i in 0..w {
                let u = x - w / 2 + i - (altitude + (height - 1 - j) / 2) / 3;
                if !(0..160).contains(&u) {
                    continue;
                }
                let count = (first..after).filter(|row| pose.opaque(i, *row)).count() as i32;
                if count == 0 {
                    continue;
                }
                let offset = ((h * 160 + u) * 4) as usize;
                let pixel = &mut c.0.pixels[offset..offset + 3];
                let bed = [pixel[0], pixel[1], pixel[2]];
                let strength = opacity * count / (after - first);
                pixel.copy_from_slice(&mix(bed, [4, 9, 24], strength, 100));
            }
        }
    }

    fn paint(&self, c: &mut Canvas, p: &Palette) {
        let (x, y) = self.center;
        let w = self.size;
        let Some(pose) = &self.pose else {
            if self.role != Role::Current {
                c.oval(x, y, 4, 4, NIGHT);
                c.star(x, y, 3, MINT);
            }
            return;
        };
        let top = y - w / 2;
        let left = x - w / 2;
        let ink = match self.role {
            Role::Current => mix(p.bottom, NIGHT, 2, 3),
            Role::Background => mix(p.bottom, p.glass, 1, 6),
            Role::Free | Role::Biting => [5, 12, 32],
        };
        for j in -1..=w {
            let row_y = top + j;
            if self.surface {
                if !(14..SURFACE).contains(&row_y) {
                    continue;
                }
            } else if !(37..=BED).contains(&row_y)
                && !(self.role == Role::Biting && (25..37).contains(&row_y))
            {
                continue;
            }
            let base = if self.surface {
                p.glass
            } else {
                p.depth(row_y)
            };
            for i in -1..=w {
                let u = left + i;
                if !(0..160).contains(&u) {
                    continue;
                }
                if pose.opaque(i, j) {
                    c.dot(u, row_y, ink);
                } else if self.role != Role::Current
                    && (pose.opaque(i, j + 1)
                        || pose.opaque(i + 1, j)
                        || pose.opaque(i - 1, j)
                        || pose.opaque(i, j - 1))
                {
                    // A lit edge keeps the dark shape readable in cave pools
                    // and against the night skyline. It never traces markings.
                    let rim = match self.role {
                        Role::Biting => 7,
                        Role::Background => 1,
                        _ if self.surface => 5,
                        _ if pose.opaque(i, j + 1) => 3,
                        _ => 1,
                    };
                    c.dot(u, row_y, mix(base, p.foam, rim, 10));
                }
            }
        }
    }
}

fn biting(v: &Visit, line: &Line, t: i32) -> Subject {
    let surface = line.on_surface();
    let size = if surface {
        23
    } else {
        line.body_size(line.target) + if line.stage == Stage::Fight { 7 } else { 3 }
    };
    let (center, right) = position(line, size);
    let height = if surface { 18 } else { size };
    Subject {
        pose: Pose::new(v, &line.catch().name, t, right, size, height),
        center,
        right,
        size,
        role: Role::Biting,
        surface,
    }
}

pub(super) fn draw(c: &mut Canvas, v: &Visit, line: &Line, p: &Palette, t: i32) -> Option<Subject> {
    let giant = if line.shadow && (32..=214).contains(&line.total) {
        let x = if v.reduced {
            78
        } else {
            202 - (line.total - 32) * 4 / 3
        };
        let y = 69 + wave(t / 2, 42, 4);
        for i in 0..8 {
            let u = x + 26 + (i * 17 + t / 4) % 48;
            c.rect(u, y + i * 3 - 10, i + 3, 1, p.glass);
        }
        Some(Subject {
            pose: Pose::new(v, "KETTLURK", t, false, 62, 62),
            center: (x, y),
            size: 62,
            right: false,
            role: Role::Current,
            surface: false,
        })
    } else {
        None
    };
    let busy = matches!(line.stage, Stage::Nibble | Stage::Strike | Stage::Fight);
    let free: [Option<Subject>; 3] = std::array::from_fn(|i| {
        if (busy || line.stage == Stage::Landed) && line.target == i {
            return None;
        }
        let (name, x, y, right) = line.swimmer(i);
        let surface = line.skims(i);
        let size = if surface { 19 } else { line.body_size(i) + 2 };
        let height = if surface { 15 } else { size };
        Some(Subject {
            pose: Pose::new(v, name, t + 5 * i as i32, right, size, height),
            center: if surface {
                (x, SURFACE - 9 - wave(t / 2 + i as i32 * 7, 19, 2))
            } else {
                (x, y.clamp(38 + size / 2, BED - size / 2))
            },
            size,
            right,
            role: if busy { Role::Background } else { Role::Free },
            surface,
        })
    });
    // The bed receives all shadows first. Crossing fish never paint a
    // bottom shadow over another swimmer, the rig or the strike signal.
    let attached = busy.then(|| biting(v, line, t));
    for fish in giant
        .iter()
        .chain(free.iter().flatten())
        .chain(attached.iter())
    {
        fish.cast(c);
    }
    if let Some(deep) = giant {
        deep.paint(c, p);
    }
    for (i, fish) in free.into_iter().enumerate() {
        let Some(fish) = fish else { continue };
        let (x, y) = fish.center;
        if fish.surface {
            if line.water != super::Habitat::Ice {
                ripple(c, x, 3 + (t / 4 + i as i32 * 5) % 10, p.foam);
            }
            fish.paint(c, p);
            continue;
        }
        let trail = if fish.right { -1 } else { 1 };
        for n in 0..3 {
            let f = (t / 3 + n * 8 + i as i32 * 7) % 25;
            bubble(
                c,
                p,
                x + trail * (fish.size / 2 + f / 2),
                y - f / 3 + n - 1,
                n == 0,
            );
        }
        fish.paint(c, p);
    }
    attached
}

/// Pair the on-line silhouette with its landing portrait for art review.
#[cfg(test)]
pub(in crate::bevy_shell::outings::angling) fn comparison(c: &mut Canvas, v: &Visit, name: &str) {
    use super::super::super::water::behavior;

    let surface = behavior(name).depth == SURFACE;
    let size = if surface { 23 } else { 24 };
    let height = if surface { 18 } else { size };
    let p = Palette::new(super::Habitat::Lake, false);
    let subject = Subject {
        pose: Pose::new(v, name, 0, false, size, height),
        center: (40, if surface { 24 } else { 68 }),
        size,
        right: false,
        role: Role::Biting,
        surface,
    };
    for y in 14..=BED {
        c.rect(0, y, 80, 1, if y < SURFACE { p.glass } else { p.depth(y) });
    }
    c.rect(0, SURFACE, 80, 1, p.foam);
    subject.cast(c);
    subject.paint(c, &p);
    let art = v.art.portrait(name, false, 0).expect("landing portrait");
    let width = art.width().min(56) as i32;
    c.portrait(art, 120, 84, width);
    c.header(name, if surface { "SURFACE" } else { "DEPTH" });
}

fn position(line: &Line, size: i32) -> ((i32, i32), bool) {
    if line.on_surface() {
        let x = if line.stage == Stage::Fight && line.water != super::Habitat::Ice {
            line.fight_position().0
        } else {
            line.x
        };
        let right = x > 136 || (x > 20 && line.pull_left());
        let lift = i32::from(line.jumping());
        let center = (x + if right { -9 } else { 9 }, SURFACE - 10 - lift);
        return (center, right);
    }
    if line.stage == Stage::Fight {
        let (x, y) = line.fight_position();
        let right = if line.water == super::Habitat::Ice {
            x < line.x
        } else {
            line.surging() && !line.pull_left()
        };
        let r = size / 2;
        return ((x.clamp(r + 1, 158 - r), y.min(BED - r)), right);
    }
    // The interested swimmer has reached the bait. Ease its nose into the
    // nibble and settle just beside the lure, leaving the float unobscured.
    let right = line.x > 137;
    let gap = if line.stage == Stage::Nibble {
        (line.age + 3).min(9) + wave(line.age, 12, 2)
    } else {
        10
    };
    let x = line.x + if right { -gap } else { gap };
    ((x, line.y.clamp(46, BED - size / 2)), right)
}

impl Subject {
    /// Follow the leading edge nearest the head, including slender muzzles.
    /// A floating lure always stays on the waterline.
    pub(super) fn anchor(&self, line: &Line) -> (i32, i32) {
        let (x, y) = self.center;
        if self.surface {
            return (x + if self.right { 9 } else { -9 }, SURFACE);
        }
        if line.stage != Stage::Fight {
            return (line.x, line.y);
        }
        let half = self.size / 2;
        let mut best = (i32::MAX, x, y);
        if let Some(pose) = &self.pose {
            for j in self.size / 4..self.size * 3 / 4 {
                for inset in 0..self.size {
                    let i = if self.right {
                        self.size - 1 - inset
                    } else {
                        inset
                    };
                    if pose.opaque(i, j) {
                        let score = inset * 3 + (j - half).abs();
                        if score < best.0 {
                            best = (score, x + i - half, y + j - half);
                        }
                        break;
                    }
                }
            }
        }
        (best.1.clamp(4, 155), best.2.min(98))
    }
}

pub(super) fn hooked(c: &mut Canvas, fish: &Subject, line: &Line, p: &Palette, t: i32) {
    let (x, y) = fish.center;
    let right = fish.right;
    let size = fish.size;
    let wake = if right { -1 } else { 1 };
    let fight = line.stage == Stage::Fight;
    let surge = fight && line.surging();
    let warning = fight && line.warning();
    let bubbles = match (fish.surface, surge) {
        (true, _) => 0,
        (_, true) => 9,
        _ => 4,
    };
    for i in 0..bubbles {
        let f = (i * 13 + t / 2) % 30;
        let u = x + wake * (8 + f / 2);
        let h = y + i * 11 % 13 - 5 - f / 3;
        if surge && h > SURFACE + 3 && h < BED {
            c.rect(u, h, 2 + i % 6, 1, mix(p.depth(h), p.foam, 2, 3));
        }
        bubble(c, p, u, h, i % 2 == 0);
    }
    if line.stage == Stage::Strike || warning {
        let color = if warning { GOLD } else { RED };
        for dx in [-1, 1] {
            for dy in [-1, 1] {
                let u = x + dx * (size / 2 + 3);
                let h = y + dy * (size / 2 - 3);
                c.line(u, h, u - dx * 3, h, color);
                c.line(u, h, u, h - dy * 3, color);
            }
        }
    }
    fish.paint(c, p);
    if line.stage == Stage::Strike {
        let u = (x + if right { -15 } else { 15 }).clamp(6, 153);
        let h = (y - 11).clamp(42, 89);
        c.oval(u, h, 5, 6, NIGHT);
        c.oval(u, h, 4, 5, RED);
        c.rect(u - 1, h - 3, 2, 4, WHITE);
        c.rect(u - 1, h + 2, 2, 2, WHITE);
    }
}
