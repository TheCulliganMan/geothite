//! Draw only partners selected by the rod table, plus the existing rare
//! current silhouette. Keep catchable sprites colored all the way to the bed.
use super::{
    BED, Canvas, GOLD, Ink, Line, MINT, NIGHT, Palette, RED, SKY, SURFACE, Stage, Visit, WHITE,
    bubble, mix, wave,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Current,
    Free,
    Background,
    Biting,
}

struct Subject<'a> {
    name: &'a str,
    center: (i32, i32),
    size: i32,
    right: bool,
    role: Role,
}

/// One alpha mask drives the visible body and its projection. This includes
/// the transparent spaces between fins and the mirrored left/right poses.
struct Pose<'a> {
    sheet: &'a image::RgbaImage,
    row: u32,
    right: bool,
    size: i32,
}

impl Pose<'_> {
    fn pixel(&self, i: i32, j: i32) -> Option<Ink> {
        let w = self.size;
        if !(0..w).contains(&i) || !(0..w).contains(&j) {
            return None;
        }
        let u = ((2 * i + 1) * 8 / w) as u32;
        let a = if self.right { 15 - u } else { u };
        let b = self.row * 16 + ((2 * j + 1) * 8 / w) as u32;
        let [r, g, b, alpha] = self.sheet.get_pixel(a, b).0;
        (alpha != 0).then_some([r, g, b])
    }
}

impl Subject<'_> {
    fn pose<'a>(&self, v: &'a Visit, t: i32) -> Option<Pose<'a>> {
        let sheet = v
            .art
            .get(self.name, false)
            .filter(|s| s.width() >= 16 && s.height() >= 16)?;
        let row = [2, 5, 2, 8][(t / 17).rem_euclid(4) as usize] % (sheet.height() / 16);
        Some(Pose {
            sheet,
            row,
            right: self.right,
            size: self.size,
        })
    }

    fn cast(&self, c: &mut Canvas, v: &Visit, t: i32) {
        let Some(pose) = self.pose(v, t) else { return };
        let (x, y) = self.center;
        let w = self.size;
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
                let count = (first..after)
                    .filter(|row| pose.pixel(i, *row).is_some())
                    .count() as i32;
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

    fn paint(&self, c: &mut Canvas, v: &Visit, p: &Palette, t: i32) {
        let (x, y) = self.center;
        let w = self.size;
        let Some(pose) = self.pose(v, t) else {
            if self.role != Role::Current {
                c.oval(x, y, 4, 4, NIGHT);
                c.star(x, y, 3, MINT);
            }
            return;
        };
        let top = y - w / 2;
        let left = x - w / 2;
        let pixel = |i, j| pose.pixel(i, j);
        let halo = match self.role {
            Role::Biting => WHITE,
            Role::Free => mix(p.foam, p.glass, 1, 3),
            Role::Current | Role::Background => mix(p.glass, p.bottom, 1, 3),
        };
        for j in -1..=w {
            let row_y = top + j;
            if !(37..=BED).contains(&row_y)
                && !(self.role == Role::Biting && (25..37).contains(&row_y))
            {
                continue;
            }
            let base = p.depth(row_y);
            for i in -1..=w {
                let u = left + i;
                if !(0..160).contains(&u) {
                    continue;
                }
                let ink = match pixel(i, j) {
                    Some(rgb) => match self.role {
                        Role::Current => {
                            let crest = rgb[0] > 186 && j < w / 2;
                            if crest {
                                mix(p.bottom, SKY, 1, 5)
                            } else {
                                mix(p.bottom, NIGHT, 2, 3)
                            }
                        }
                        Role::Free => mix(rgb, base, 1, 9),
                        Role::Background => mix(rgb, base, 3, 5),
                        Role::Biting => rgb,
                    },
                    None if self.role != Role::Current
                        && (pixel(i - 1, j).is_some()
                            || pixel(i + 1, j).is_some()
                            || pixel(i, j - 1).is_some()
                            || pixel(i, j + 1).is_some()) =>
                    {
                        halo
                    }
                    _ => continue,
                };
                c.dot(u, row_y, ink);
            }
        }
    }
}

fn biting(line: &Line) -> Subject<'_> {
    let (_, center, right) = position(line);
    Subject {
        name: &line.catch().name,
        center,
        right,
        size: line.body_size(line.target) + if line.stage == Stage::Fight { 5 } else { 2 },
        role: Role::Biting,
    }
}

pub(super) fn draw(c: &mut Canvas, v: &Visit, line: &Line, p: &Palette, t: i32) {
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
            name: "KETTLURK",
            center: (x, y),
            size: 62,
            right: false,
            role: Role::Current,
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
        Some(Subject {
            name,
            center: (x, y),
            size: line.body_size(i),
            right,
            role: if busy { Role::Background } else { Role::Free },
        })
    });
    // The bed receives all shadows first. Crossing fish never paint a
    // bottom shadow over another swimmer, the rig or the strike signal.
    if let Some(deep) = &giant {
        deep.cast(c, v, t);
    }
    for (i, fish) in free.iter().enumerate() {
        if let Some(fish) = fish {
            fish.cast(c, v, t + 5 * i as i32);
        }
    }
    if busy {
        biting(line).cast(c, v, t);
    }
    if let Some(deep) = giant {
        deep.paint(c, v, p, t);
    }
    for (i, fish) in free.into_iter().enumerate() {
        let Some(fish) = fish else { continue };
        let (x, y) = fish.center;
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
        fish.paint(c, v, p, t + 5 * i as i32);
    }
}

// Mouth, then center. Keep the lure attached on the side facing the rod.
pub(super) fn position(line: &Line) -> ((i32, i32), (i32, i32), bool) {
    if line.stage == Stage::Fight {
        let (x, y) = line.fight_position();
        let right = if line.water == super::Habitat::Ice {
            x < line.x
        } else {
            line.surging() && !line.pull_left()
        };
        let reach = (line.body_size(line.target) + 5) * 4 / 9;
        let mouth = (
            (x + if right { reach } else { -reach }).clamp(5, 154),
            (y + 1).min(98),
        );
        return (mouth, (x, y), right);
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
    ((line.x, line.y), (x, line.y.clamp(46, 93)), right)
}

pub(super) fn hooked(c: &mut Canvas, v: &Visit, line: &Line, p: &Palette, t: i32) {
    let fish = biting(line);
    let (x, y) = fish.center;
    let right = fish.right;
    let size = fish.size;
    let wake = if right { -1 } else { 1 };
    let fight = line.stage == Stage::Fight;
    let surge = fight && line.surging();
    let warning = fight && line.warning();
    for i in 0..if surge { 9 } else { 4 } {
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
    fish.paint(c, v, p, t);
    if line.stage == Stage::Strike {
        let u = (x + if right { -15 } else { 15 }).clamp(6, 153);
        let h = (y - 11).clamp(42, 89);
        c.oval(u, h, 5, 6, NIGHT);
        c.oval(u, h, 4, 5, RED);
        c.rect(u - 1, h - 3, 2, 4, WHITE);
        c.rect(u - 1, h + 2, 2, 2, WHITE);
    }
}
