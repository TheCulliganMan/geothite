//! Sparse accents in the same scrolling pixel space as the illustrations.

use super::{COLUMNS, Coverage, ROWS, ResolvedRenderSource, resolved_render_source_at};

#[derive(Clone, Copy)]
enum Kind {
    Falls,
    Glint(u32),
    Leaves,
    Firefly,
}

pub(super) struct Effect {
    kind: Kind,
    x: i32,
    y: i32,
    phase: usize,
}

impl Coverage {
    pub(super) fn bind_effects(
        &mut self,
        sources: &[ResolvedRenderSource<'_>],
        source: &ResolvedRenderSource<'_>,
        [left, top]: [i32; 2],
    ) {
        let mut add = |kind: Kind, points: &[(i32, i32)]| {
            let radius = match kind {
                Kind::Falls => 32,
                Kind::Leaves => 24,
                _ => 4,
            };
            for (phase, &(x, y)) in points.iter().enumerate() {
                let (u, v) = (left + x, top + y);
                if u + radius < 0
                    || v + radius < 0
                    || u - radius >= COLUMNS as i32 * 8
                    || v - radius >= ROWS as i32 * 8
                {
                    continue;
                }
                let (owner, _, _) = resolved_render_source_at(
                    sources,
                    source.origin_x + x / 8,
                    source.origin_y + y / 8,
                );
                if std::ptr::eq(source, owner) {
                    self.effects.push(Effect { kind, x: u, y: v, phase });
                }
            }
        };
        match source.map.map_name.as_str() {
            "MnDevilsKettle" => add(Kind::Falls, &[(160, 129), (256, 129)]),
            "MnTallTaleTrail" => {
                add(
                    Kind::Glint(0x9dfbff),
                    &[(219, 252), (271, 149), (250, 69), (116, 246), (188, 261)],
                );
                add(Kind::Glint(0xffdf75), &[(254, 197), (332, 205)]);
                add(Kind::Leaves, &[(488, 144)]);
            }
            "MnR08C00R00" => add(
                Kind::Firefly,
                &[(910, 344), (921, 373), (961, 404), (994, 383), (865, 383), (952, 320)],
            ),
            "MnBoundaryIntake" => add(
                Kind::Glint(0xff9038),
                &[(340, 61), (423, 54), (412, 159), (332, 163)],
            ),
            _ => {}
        }
    }

    pub(in crate::bevy_shell) fn active(&self) -> bool {
        !self.effects.is_empty()
    }

    pub(in crate::bevy_shell) fn animate(
        &self,
        tick: usize,
        mut put: impl FnMut(i32, i32, u32, u8),
    ) {
        for &Effect { kind, x, y, phase } in &self.effects {
            match kind {
                Kind::Falls => {
                    let channels = [-28, -22, -17, -8, -3, 7, 15, 19, 28];
                    for (lane, dx) in channels.into_iter().enumerate() {
                        let head = (tick * (3 + lane % 3) + lane * 19 + phase * 29) % 64;
                        let u = if phase == 0 { x + dx } else { x - dx };
                        for tail in 0..(4 + lane % 3) {
                            let v = head as i32 - tail as i32;
                            if (0..58).contains(&v) {
                                let ink = if tail == 0 { 0xf5ffff } else { 0x86f9ff };
                                put(u, y - 29 + v, ink, 192 - tail as u8 * 30);
                            }
                        }
                    }
                }
                Kind::Leaves => {
                    for seed in 0..3 {
                        let age = (tick + 11 * seed) % 32;
                        let sway = (age % 12).abs_diff(6) as i32 - 3;
                        let u = x + seed as i32 * 12 - 16 + age as i32 / 4 + sway;
                        let v = y - 12 + age as i32;
                        let a = (age + 1).min(32 - age).min(5) as u8 * 42;
                        put(u, v, 0xffed85, a);
                        put(u + 1, v + i32::from(age % 12 < 6), 0xed962b, a);
                    }
                }
                Kind::Firefly => {
                    // Six staggered sites, four lit at a time.
                    let age = (tick + 4 * phase) % 24;
                    if age < 16 {
                        let v = y + age.abs_diff(8) as i32 / 3 - 1;
                        let a = (age + 1).min(16 - age).min(6) as u8 * 40;
                        put(x, v, 0xcaffdd, a);
                        put(x, v + 1, 0x38ffca, a / 2);
                    }
                }
                Kind::Glint(ink) => {
                    let distance = ((tick + phase * 7) % 24).abs_diff(5);
                    let a = 5_usize.saturating_sub(distance) as u8 * 50;
                    if a > 0 {
                        put(x, y, 0xfffbea, a);
                        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            put(x + dx, y + dy, ink, a / 2);
                        }
                    }
                }
            }
        }
    }
}
