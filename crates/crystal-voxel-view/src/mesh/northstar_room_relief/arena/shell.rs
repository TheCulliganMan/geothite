//! Inset window bays and side returns for the four courts and Casey's gallery.
//! The shell never extends into either door lane.
use super::{Kit, Paint, Plan};
use crate::scenery_finish::ATLAS_PAINT_UV;

const SLATE: Paint = [0.095, 0.16, 0.215];
const NIGHT: Paint = [0.036, 0.069, 0.131];
const STONE: Paint = [0.36, 0.43, 0.47];
const BRONZE: Paint = [0.65, 0.37, 0.12];
const GOLD: Paint = [0.95, 0.66, 0.22];
const LIGHT: Paint = [1., 0.84, 0.45];

pub(in crate::mesh::northstar_room_relief) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    let champion = p.style == "champion";
    if !champion && !matches!(p.style.as_str(), "fern" | "flint" | "veil" | "halden") {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    let (x, z) = (k.plot.x, k.plot.z);
    let (body, base, trim) = if champion {
        (SLATE, NIGHT, BRONZE)
    } else {
        (k.p.body, k.p.dark, k.p.edge)
    };
    k.block([0., 16., -0.35, 0.025, 0., 16.], base);
    if z + 2 >= p.height {
        // A shallow sill cuts the southern wall away for the field camera.
        if z + 1 == p.height {
            k.block([0., 16., -4., 2., 0., 16.], body);
            k.block([0., 16., 2., 2.6, 0., 16.], base);
            k.block([0., 16., 2.6, 2.9, 0., 1.], trim);
            k.block([0., 16., 2.6, 2.9, 15., 16.], trim);
            k.block([0.75, 15.25, 2.6, 2.9, 2., 14.], body);
            for a in [2., 12.8] {
                k.block([a, a + 1.2, 2.9, 3.25, 4., 12.], base);
            }
            k.block([4., 12., 2.9, 3.26, 4., 12.], base);
            k.block([5., 11., 3.26, 3.46, 5., 11.], trim);
        } else {
            k.block([0., 16., 0., 0.7, 0., 16.], body);
            k.block([0., 16., 0.7, 0.95, 0., 0.8], trim);
        }
    } else if champion {
        palace(k, x, z);
    } else {
        gallery(k, p, x, z);
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}

// All bays face the court. Mirror the depth about the outside edge.
fn bay(k: &mut Kit<'_>, west: bool, [a, b, low, high, near, far]: [f32; 6], paint: Paint) {
    let (l, r) = if west {
        (near, far)
    } else {
        (16. - far, 16. - near)
    };
    k.block([l, r, low, high, a, b], paint);
}

fn palace(k: &mut Kit<'_>, x: usize, z: usize) {
    let west = x < 2;
    let outer = x == 0 || x == 25;
    let niche = matches!(z, 4 | 5 | 10 | 11 | 16 | 17);
    if outer {
        k.block([0., 16., -3.8, 36.8, 0., 16.], SLATE);
        k.block([0., 16., 36.8, 38., 0., 16.], STONE);
        k.block([0., 16., 38., 38.7, 0., 16.], [0.43, 0.49, 0.5]);
        return;
    }
    let mut panel = |b, c| bay(k, west, b, c);
    panel([0., 16., 0., 36.8, 0., 6.], NIGHT);
    panel([0., 16., 36.8, 38.7, 0., 8.], STONE);
    panel([0., 16., 34., 36.8, 6., 8.5], SLATE);
    panel([0., 16., 34.2, 34.9, 8.5, 9.], GOLD);
    panel([0., 16., 0., 6.5, 6., 9.], SLATE);
    panel([0., 16., 5.8, 6.6, 9., 9.7], BRONZE);
    if niche {
        panel([0., 16., 0., 2.15, 9., 16.], STONE);
        panel([0., 16., 2.15, 27.5, 6., 16.], SLATE);
        panel([0., 16., 26.2, 27.5, 6., 16.], STONE);
        panel([0., 16., 27.5, 28.1, 6., 15.9], GOLD);
        for a in [2., 7., 12.] {
            panel([a, a + 2.25, 29., 33., 6., 8.], BRONZE);
        }
    } else if matches!(z, 7 | 8 | 13 | 14 | 19 | 20) {
        // Cold blue glass above the mountains, with a gilt transom.
        panel([0., 16., 8., 33., 6., 6.5], [0.065, 0.23, 0.42]);
        panel([0., 16., 8., 22., 6.5, 6.75], [0.15, 0.43, 0.58]);
        for i in 0..8 {
            let t = if z % 2 == 1 { i } else { 7 - i };
            let a = 2. * i as f32;
            let h = 11. + t as f32 * 1.3;
            panel([a, a + 2., 8., h, 6.75, 7.], SLATE);
            panel([a, a + 2., h, h + 1.2, 6.75, 7.], STONE);
        }
        panel([0., 16., 24., 25., 7., 8.], BRONZE);
        panel([0., 16., 7., 8.3, 6., 9.], STONE);
        for a in [0., 15.15] {
            panel([a, a + 0.85, 8., 34., 7., 8.5], NIGHT);
        }
    } else {
        panel([1., 15., 6.6, 34., 6., 7.8], SLATE);
        panel([2., 14., 10., 33., 7.8, 8.3], [0.05, 0.15, 0.3]);
        for a in [2., 13.25] {
            panel([a, a + 0.75, 10., 33., 8.3, 8.7], BRONZE);
        }
        for i in 0..6 {
            let d = i as f32;
            panel(
                [
                    7.3 - d,
                    8.7 + d,
                    21. - (5. - d) * 1.34,
                    22. + (5. - d) * 1.34,
                    8.75,
                    9.,
                ],
                GOLD,
            );
        }
        panel([6.8, 9.2, 20., 23., 9., 9.25], LIGHT);
    }
}

fn gallery(k: &mut Kit<'_>, p: &Plan, x: usize, z: usize) {
    let f = k.p;
    let mut panel = |b, c| bay(k, x == 0, b, c);
    panel([0., 16., -3.9, 34., 0., 5.], f.dark);
    panel([0., 16., 0., 8., 5., 7.], f.body);
    panel([0., 16., 7.6, 8.5, 5., 8.], f.edge);
    panel([0., 16., 32., 34., 5., 8.], f.body);
    panel([0., 16., 31., 32., 5., 8.5], f.edge);
    panel([0., 16., 8.5, 31., 5., 5.3], f.body);
    if z % 3 == 0 {
        for a in [1., 5., 9., 13.] {
            panel([a, a + 2., 8.5, 31., 5.3, 7.], f.dark);
        }
        panel([3., 13., 13., 24., 7., 8.], f.dark);
        panel([5., 11., 14., 23., 8., 9.5], f.glow);
        panel([6.7, 9.3, 14., 23., 9.5, 9.8], LIGHT);
        for h in [13., 22.5] {
            panel([3.5, 12.5, h, h + 1.4, 8., 10.], f.edge);
        }
        return;
    }
    let glass = match p.style.as_str() {
        "fern" => [0.14, 0.42, 0.21],
        "flint" => [0.39, 0.065, 0.013],
        "veil" => [0.09, 0.08, 0.27],
        _ => [0.035, 0.27, 0.38],
    };
    panel([0.35, 15.65, 9., 30., 5.3, 6.], glass);
    for a in [0., 15.35] {
        panel([a, a + 0.65, 8., 31., 6., 7.], f.dark);
    }
    for i in 0..6 {
        let a = i as f32 * 2.32 + 1.;
        match p.style.as_str() {
            "fern" => {
                let y = 11. + i as f32 * 2.65;
                panel([7.6, 8.4, y, y + 3., 6., 6.3], f.glow);
                for j in 0..3 {
                    let d = j as f32;
                    for t in [6. - d * 1.6, 8. + d * 1.6] {
                        panel([t, t + 2., y + d, y + d + 1.1, 6.3, 6.5], f.glow);
                    }
                }
            }
            "flint" => {
                let y = 14. + ((z + i * 7) % 5) as f32 * 1.9;
                panel([a, a + 2., 9., y, 6., 6.2], f.glow);
                panel([a, a + 2., 9., y - 3.8, 6.2, 6.4], GOLD);
                panel([a + 0.6, a + 1.1, 9., 30., 6.6, 7.], f.dark);
            }
            "veil" => {
                let y = 12. + ((z + i * 7) % 15) as f32;
                panel([a, a + 1., y - 1.3, y + 1.3, 6., 6.4], f.glow);
                panel([a - 0.6, a + 1.6, y - 0.4, y + 0.4, 6., 6.5], LIGHT);
            }
            _ => {
                let rise = [0., 2., 4., 4., 2., 0.][i];
                for h in [11., 17., 23.] {
                    panel([a, a + 2.35, h + rise, h + rise + 1.5, 6., 6.5], f.glow);
                }
            }
        }
    }
}

pub(super) fn crown(k: &mut Kit<'_>, p: &Plan, height: f32) {
    let f = k.p;
    let x = k.plot.x;
    let middle = p.width / 2;
    let d = if x < middle {
        middle - 1 - x
    } else {
        x - middle
    };
    let h = if d <= 2 { 42. - 2. * d as f32 } else { 34. };
    // A solid return closes the gap behind each stained glass panel.
    k.block([0., 16., 0., h, 0., 14.5], f.dark);
    k.block([0., 16., height, h - 1., 14.5, 15.5], f.body);
    k.block([0., 16., h - 1., h, 14.5, 16.], f.edge);
    k.block([0., 16., h, h + 1., 0., 16.], f.cap);
    for z in [0.1, 14.3] {
        k.block([0., 16., h + 1., h + 1.34, z, z + 0.85], f.edge);
    }
    if d % 2 == 1 {
        k.block([15.4, 16., h + 1., h + 1.28, 1., 14.3], f.body);
    }
    if d == 0 {
        k.block([0., 16., height + 1., h - 2., 15.5, 15.75], f.dark);
        // One continuous enamel badge above the scripted double doors.
        let icon = match p.style.as_str() {
            "fern" => [
                0x01f, 0x07f, 0x0f7, 0x1ef, 0x0df, 0x1bf, 0x17e, 0x0fc, 0x100,
            ],
            "flint" => [
                0x020, 0x030, 0x098, 0x0da, 0x0fe, 0x1ef, 0x1cf, 0x0c6, 0x07c,
            ],
            "veil" => [
                0x07c, 0x0e0, 0x1c2, 0x1c7, 0x182, 0x1c0, 0x1e1, 0x0fe, 0x07c,
            ],
            _ => [0, 0x0c6, 0x129, 0x010, 0x0c6, 0x129, 0x010, 0x0c6, 0x129],
        };
        for (i, row) in icon.into_iter().enumerate() {
            for j in 0..9 {
                if row & (256 >> j) == 0 {
                    continue;
                }
                let at = if x < middle { 16. } else { 0. };
                let a = at + (j as f32 - 4.5) * 1.45;
                let y = 38.1 - i as f32 * 1.25;
                if a < 16. && a + 1.45 > 0. {
                    k.block(
                        [a.max(0.), (a + 1.45).min(16.), y, y + 1.25, 15.75, 15.97],
                        if i < 3 { LIGHT } else { GOLD },
                    );
                }
            }
        }
    } else if d == 1 {
        let a = if x < middle { 0. } else { 12. };
        k.block([a, a + 4., 0., h - 1., 14., 15.96], f.body);
        for dx in [0.3, 1.8, 3.3] {
            k.block([a + dx, a + dx + 0.42, 2., h - 2., 15.96, 16.], f.edge);
        }
    }
    if height == 32. {
        // Project the original window ledge and gilded fluting into the
        // last two pixels of the wall so the glass is visibly recessed.
        let edge = x.min(p.width - 1 - x);
        if matches!(edge, 0 | 1 | 4 | 5) {
            let left = (edge % 2 == 1) == (x < middle);
            let a = if left { 0. } else { 11. };
            k.block([a, a + 5., 0.54, 32., 15.35, 15.69], BRONZE);
            for dx in [0.35, 2.65] {
                k.block([a + dx, a + dx + 1.4, 2., 30., 15.69, 15.88], GOLD);
                k.block([a + dx, a + dx + 0.45, 2., 30., 15.88, 15.96], LIGHT);
            }
            for y in [0.54, 29.85] {
                k.block([a, a + 5., y, y + 1.9, 15.69, 16.], GOLD);
            }
        }
        if (1..=4).contains(&edge) || (p.width == 26 && (5..=8).contains(&edge)) {
            k.block([0., 16., 5.6, 6.7, 15.36, 15.98], f.edge);
            k.block([0., 16., 6.7, 7.2, 15.36, 16.], GOLD);
        }
    }
}
