//! Regional signatures have a second plane of animation. The authored VM
//! still paints the attack itself. These motifs prepare the stage around
//! the caster and follow through behind the receiver.
use super::{Element, Ink, Scene};
use crate::bevy_shell::minnesota_battle_backdrop::WIDTH;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Motif {
    Brand,
    Paddle,
    Rail,
    Siphon,
    TipUp,
    Slipper,
    Drill,
    Gale,
    Reed,
    Hook,
    Floe,
    Ore,
    Wake,
    Coil,
    Rivet,
    Sap,
    Bank,
    Pole,
    Echo,
    Tag,
    Herd,
    Chord,
    Veil,
    Rune,
    Fang,
    Paw,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Signature {
    motif: Motif,
    element: Element,
    frame: i32,
    travel: i32,
    release: i32,
    light: i32,
}

impl Signature {
    pub(super) fn name(id: &str) -> Option<Motif> {
        Some(match id {
            "RIMEBRAND" => Motif::Brand,
            "PADDLE_SWEEP" => Motif::Paddle,
            "MAGNETIC_RAIL" => Motif::Rail,
            "BOG_SIPHON" => Motif::Siphon,
            "TIP_UP_STRIKE" => Motif::TipUp,
            "SLIPPER_WALTZ" => Motif::Slipper,
            "PIKE_DRILL" => Motif::Drill,
            "GALE_ARC" => Motif::Gale,
            "REED_LASH" => Motif::Reed,
            "WRAITH_HOOK" => Motif::Hook,
            "FLOE_RAM" => Motif::Floe,
            "ORE_GLINT" => Motif::Ore,
            "WAKE_SPLIT" => Motif::Wake,
            "RIDGE_COIL" => Motif::Coil,
            "HIVE_RIVET" => Motif::Rivet,
            "SAP_FLARE" => Motif::Sap,
            "BANK_SHOT" => Motif::Bank,
            "POLE_STAR" => Motif::Pole,
            "LOON_ECHO" => Motif::Echo,
            "GREY_TAG" => Motif::Tag,
            "HERD_ROLL" => Motif::Herd,
            "BOG_CHORD" => Motif::Chord,
            "TILE_VEIL" => Motif::Veil,
            "RUNE_STOMP" => Motif::Rune,
            "PATINA_FANG" => Motif::Fang,
            "PAW_TRAIL" => Motif::Paw,
            _ => return None,
        })
    }

    pub(super) fn new(
        motif: Motif,
        element: Element,
        frame: u16,
        arrival: u16,
        length: u16,
    ) -> Self {
        let end = i32::from(length);
        let at = i32::from(arrival).max(1);
        let frame = i32::from(frame);
        Self {
            motif,
            element,
            frame,
            travel: (frame * 48 / at).min(48),
            release: ((frame - at) * 32 / (end - at).max(1)).clamp(0, 32),
            light: frame.min(end - frame).clamp(0, 9),
        }
    }

    pub(super) fn draw(self, s: &mut Scene, source: (i32, i32), target: (i32, i32)) {
        if self.light == 0 {
            return;
        }
        let [shade, mid, rim] = self.element.colors();
        let t = self.frame;
        let d = self.travel;
        let fade = self.release;
        let side = if target.0 > source.0 { 1 } else { -1 };
        let path = |k: i32| {
            (
                source.0 + k * (target.0 - source.0) / 48,
                source.1 + k * (target.1 - source.1) / 48,
            )
        };
        let (x, y) = path(d);
        let lift = (d * (48 - d)) / 32;
        // Bring down the backlight toward the edges. Avoid a full-screen
        // white frame and keep the move objects in their native palettes.
        for row in 0..96 {
            let shadow = self.light + self.light * (row - 48_i32).abs() / 48;
            s.wash(row, 0, WIDTH, 0x0d1335, shadow);
            s.wash(row, 0, WIDTH, shade, self.light / 2);
        }
        if self.light < 3 {
            return;
        }
        match self.motif {
            Motif::Brand => {
                // Twin ribbons of hot and cold light. Each leaves a
                // different trail along the three crown marks.
                for k in 0..10 {
                    let f = (t + k * 7) % 22;
                    let (u, v) = path(((t - 26) * 2).clamp(0, 36));
                    let (dx, dy) = Scene::orbit(k * 7 + t / 3, 23 + f / 2);
                    let color = if k % 3 == 0 { 0xa1edff } else { 0xffaf4b };
                    s.glint(u + dx, v + dy - f / 2, f / 10, color);
                }
                for k in 0..3 {
                    let dx = (t * 3 + 6 * k - 72).clamp(0, 80);
                    if dx == 0 || fade > k * 5 + 5 {
                        continue;
                    }
                    let base = source.0 + side * (dx + 6 * k);
                    let warm = [0x9d3850, 0xf95b32, 0xffd34b];
                    let frost = [0x296fa1, 0x4de3ea, 0xe8fdff];
                    for (j, colors) in [warm, frost].into_iter().enumerate() {
                        let offset = 2 * j as i32;
                        let a = (base + offset, source.1 - side * (dx / 2 - 17));
                        let b = (base + 23 * side + offset, source.1 - side * (dx / 2 + 26));
                        s.ray(a, b, colors[0]);
                        s.ray((a.0 + side, a.1), (b.0 + side, b.1), colors[1]);
                        s.glint(b.0, b.1, 2, colors[2]);
                    }
                }
            }
            Motif::Paddle | Motif::Wake => {
                for k in 0..4 {
                    let (cx, cy) = path((d - 5 * k).max(0));
                    let r = (k + 2) * 6 + fade / 2;
                    if self.motif == Motif::Paddle {
                        for j in 0..3 {
                            let begin = 6 * k + t / 2;
                            s.ellipse_arc(
                                (cx, cy),
                                r + j,
                                r / 2,
                                begin,
                                21,
                                [shade, mid, rim][j as usize],
                            );
                        }
                    } else {
                        for dir in [-1, 1] {
                            let back = (cx - side * r, cy + dir * r / 2 + side * r / 3);
                            s.ray((cx, cy), back, rim);
                            s.ray((cx, cy + 1), (back.0, back.1 + 1), mid);
                            s.span(back.0, back.1 + 2, 3, rim);
                        }
                    }
                }
            }
            Motif::Rail => {
                for dir in [-1, 1] {
                    let offset = dir * (14 - d / 5);
                    let a = (source.0, source.1 + offset);
                    let b = (target.0, target.1 + offset);
                    s.ray(a, b, mid);
                    s.ray((a.0, a.1 + dir), (b.0, b.1 + dir), rim);
                    for i in 0..6 {
                        let (cx, cy) = path((i * 8 + t * 2) % 48);
                        s.ray(
                            (cx, cy + offset),
                            (cx - side * 4, cy + offset + dir * 6),
                            rim,
                        );
                    }
                }
            }
            Motif::Siphon => {
                let (cx, cy) = path(d - fade * 3 / 2);
                for i in 0..7 {
                    let (dx, dy) = Scene::orbit(i * 5 + t, 15 + i * 2);
                    s.oval(cx + dx, cy + dy / 2, 4, 3, shade);
                    s.oval(cx + dx, cy + dy / 2, 3, 2, mid);
                    s.span(cx + dx - 1, cy + dy / 2 - 1, 2, rim);
                }
            }
            Motif::TipUp | Motif::Floe => {
                let jaw = self.motif == Motif::TipUp;
                for i in 0..8 {
                    let (px, py) = path(i * 6 + 3);
                    let height = (d - i * 6).clamp(0, 13);
                    if height == 0 {
                        continue;
                    }
                    let delta = if jaw {
                        26 - height * 2 + fade
                    } else {
                        (t + i) % 7
                    };
                    if jaw {
                        s.gem(px, py - delta - 4, height, [shade, mid, rim]);
                        s.gem(px, py + delta + 4, height, [shade, mid, rim]);
                    } else {
                        for row in -height..=height {
                            let w = height - row.abs() / 2;
                            let ink = if row < 0 { mid } else { shade };
                            s.span(px - w, py + row + delta, w * 2, ink);
                            s.span(px - w, py + row + delta, 1, rim);
                        }
                    }
                }
            }
            Motif::Slipper | Motif::Reed => {
                for i in 0..18 {
                    let (cx, cy) = if self.motif == Motif::Slipper {
                        let (dx, dy) = Scene::orbit(i * 7 + t, 8 + i + fade / 2);
                        (x + dx, y + dy)
                    } else {
                        let (px, py) = path(i * 3);
                        (px, py + Scene::orbit(i + t / 2, 14).1)
                    };
                    s.petal(cx, cy, (i + t / 4) % 2 == 0, mid, rim);
                }
            }
            Motif::Drill | Motif::Coil | Motif::Gale => {
                for i in 0..5 {
                    let p = (d - 5 * i).max(0);
                    let (cx, cy) = path(p);
                    let turn = t * 2 + 7 * i;
                    let (rx, ry) = match self.motif {
                        Motif::Gale => (21 + i * 3, 7 + i),
                        Motif::Drill => (6 + i, 8 + i * 4),
                        _ => (12 + i * 2, 12 + i * 2),
                    };
                    let h = if self.motif == Motif::Gale {
                        cy - lift
                    } else {
                        cy
                    };
                    s.ellipse_arc((cx, h), rx, ry, turn, 19, mid);
                    s.ellipse_arc((cx, h), rx + 1, ry, turn, 9, rim);
                }
            }
            Motif::Hook => {
                for i in 0..4 {
                    let a = 11 + d / 2 - i * 3;
                    let (dx, dy) = Scene::orbit(a, 32 + i);
                    s.ellipse_arc(
                        target,
                        32 + i,
                        26,
                        a - 9,
                        9,
                        [shade, mid, rim, mid][i as usize],
                    );
                    s.glint(target.0 + dx, target.1 + dy * 4 / 5, 2, rim);
                }
            }
            Motif::Ore | Motif::Pole => {
                let polar = self.motif == Motif::Pole;
                // Pole Star's original star is stationary. Its curtains
                // converge on that point before the bolt crosses the field.
                let hub = if polar {
                    (source.0 + side * 18, source.1 - side * 24)
                } else {
                    (x, y)
                };
                for i in 0..8 {
                    let angle = if polar { i * 4 } else { i * 4 + t / 2 };
                    let gathering = if polar { (28 - t).abs().min(22) } else { 0 };
                    let (dx, dy) = Scene::orbit(angle, 8 + i % 2 * 10 + gathering + fade / 2);
                    let end = (hub.0 + dx, hub.1 + dy);
                    if polar {
                        s.ray(hub, end, rim);
                        s.glint(end.0, end.1, 1, 0xffcb4a);
                    } else {
                        s.gem(end.0, end.1, 4, [shade, mid, rim]);
                    }
                }
                if polar {
                    s.glint(hub.0, hub.1, 5, 0xffffff);
                }
            }
            Motif::Rivet | Motif::Veil => {
                let honey = self.motif == Motif::Rivet;
                let edges = if honey { 6 } else { 4 };
                for i in 0..6 {
                    let (cx, cy) = path((d - i * 4).max(0));
                    let (dx, dy) = Scene::orbit(t / 2 + 5 * i, if honey { 14 } else { 23 });
                    let corner = |k| {
                        let (a, b) = Scene::orbit((k * 32 + edges / 2) / edges + 4, 8);
                        (cx + dx + a, cy + dy + b)
                    };
                    for j in 0..edges {
                        s.ray(corner(j), corner(j + 1), if j % 2 == 0 { rim } else { mid });
                    }
                }
            }
            Motif::Sap => {
                for i in 0..19 {
                    let f = (i * 5 + t) % 23;
                    let (dx, dy) = Scene::orbit(i * 7, f + 5);
                    s.petal(
                        x + dx,
                        y - lift + dy - f / 3,
                        i % 2 == 0,
                        0xff6d2d,
                        0xffdb61,
                    );
                }
            }
            Motif::Bank => {
                for k in 0..8 {
                    let (cx, cy) = path((d - k * 3).max(0));
                    let bounce = (d - k * 3 - 24).abs().min(24);
                    let h = cy + side * (18 - bounce * 3 / 4);
                    s.span(cx - 7, h + 2, 14, mid);
                    s.span(cx - 7, h, 14, rim);
                    s.glint(cx, h - 2, 1, rim);
                }
            }
            Motif::Echo | Motif::Chord => {
                let chord = self.motif == Motif::Chord;
                for i in 0..4 {
                    let p = (d + i * 12) % 48;
                    let r = 7 + p * 2 / 3;
                    let c = path(p);
                    s.ellipse_arc(c, r / 2, r, 0, 32, mid);
                    s.ellipse_arc(c, r / 2 + 1, r, if side == 1 { -5 } else { 11 }, 10, rim);
                    if chord {
                        let j = c.1 - r / 2;
                        s.oval(c.0, j, 3, 2, rim);
                        s.post(c.0 + 2, j - 8, 1, 8, rim);
                        s.ray((c.0 + 2, j - 8), (c.0 + 6, j - 5), rim);
                    }
                }
            }
            Motif::Tag => {
                for i in 0..4 {
                    let (cx, cy) = path((d - i * 5).max(0));
                    let (dx, dy) = Scene::orbit(t + i * 8, 14);
                    let (u, v) = (cx + dx, cy + dy);
                    s.ray((cx, cy), (u, v), rim);
                    s.post(u - 3, v, 7, 10, mid);
                    s.post(u - 2, v + 1, 5, 7, shade);
                    s.span(u - 1, v + 3, 3, rim);
                    s.span(u - 1, v + 5, 2, rim);
                }
            }
            Motif::Herd | Motif::Paw => {
                for i in 0..7 {
                    if d + 2 < i * 7 || fade > i * 6 + 4 {
                        continue;
                    }
                    let (px, py) = path(i * 7);
                    let flip = i % 2 * 2 - 1;
                    if self.motif == Motif::Paw {
                        paw(s, (px, py + flip * 9), side, mid, rim);
                    } else {
                        let px = px + side * flip * 5;
                        s.ray((px, py - 17), (px - 4, py - 2), rim);
                        s.ray((px - 4, py - 2), (px + 4, py + 2), mid);
                        s.ray((px + 4, py + 2), (px, py + 17), rim);
                    }
                }
            }
            Motif::Rune => {
                let r = 24 + d / 3;
                for i in 0..8 {
                    let a = t / 3 + 4 * i;
                    let (dx, dy) = Scene::orbit(a, r);
                    let (px, py) = (x + dx, y + dy / 2);
                    s.ellipse_arc((x, y), r - 4, r / 2 - 2, a, 3, mid);
                    s.ray((px - 2, py - 3), (px + 2, py), rim);
                    s.ray((px + 2, py), (px - 2, py + 3), rim);
                    s.post(px - 2, py - 3, 1, 7, rim);
                }
            }
            Motif::Fang => {
                for i in 0..8 {
                    let u = x - 28 + i * 8;
                    for dir in [-1, 1] {
                        for row in 0..11 {
                            let w = 4 - row / 3;
                            let h = y + dir * (39 - d / 2 - row + fade);
                            s.span(u - w, h, w * 2, mid);
                            s.span(u - w, h, w, rim);
                        }
                    }
                }
            }
        }
    }
}

fn paw(s: &mut Scene, (x, y): (i32, i32), side: i32, mid: Ink, rim: Ink) {
    s.oval(x, y, 4, 3, mid);
    s.span(x - 2, y - 2, 3, rim);
    for (dx, dy) in [(-2, -6), (2, -6), (6, -3), (6, 1)] {
        s.oval(x + dx * side, y + dy * side, 1, 1, rim);
    }
}
