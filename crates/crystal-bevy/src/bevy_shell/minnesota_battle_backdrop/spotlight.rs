//! Additional light and debris behind the two 2D portraits. Script objects
//! and the trainer's command strip always draw over this layer.
mod signature;

use crystal_runtime::RuntimeShellSnapshot;

use self::signature::Signature;
use super::{Ink, Scene};
use crate::bevy_shell::double_motion::{CENTERS, DoubleClip};
use crate::bevy_shell::northstar_battle_motion::{Element, Impact};
use crate::bevy_shell::{VisibleMoveAnimation, VisibleMoveObjectCommand};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Strike {
    lane: Lane,
    impact: Option<Impact>,
    feature: Option<Signature>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Lane {
    Player,
    Enemy,
    Double { actor: usize, targets: [bool; 4] },
}

impl Strike {
    pub(super) fn doubles(clip: &DoubleClip) -> Option<Self> {
        let actor = clip.actor?;
        let targets = std::array::from_fn(|i| clip.targets[i] && i / 2 != actor / 2);
        if actor >= CENTERS.len() || !targets.contains(&true) {
            return None;
        }
        let mut strike = Self::at(clip.scene(), clip.program()?)?;
        strike.lane = Lane::Double { actor, targets };
        Some(strike)
    }

    pub(super) fn at(
        snapshot: &RuntimeShellSnapshot,
        animation: &VisibleMoveAnimation,
    ) -> Option<Self> {
        if animation.frame.saturating_add(1) >= animation.total_frames {
            return None;
        }
        let impact = Impact::sample(snapshot, animation);
        let feature = Signature::name(&animation.move_id).map(|motif| {
            let color = snapshot
                .moves
                .iter()
                .find(|m| m.move_id == animation.move_id)
                .map_or(Element::Normal, |m| Element::from_type(&m.move_type));
            // End the charge on the same object command as the impact sound.
            // Siphon and Hook have a return path and no impact object.
            let arrival = animation
                .object_events
                .iter()
                .find_map(|event| match &event.command {
                    VisibleMoveObjectCommand::Spawn { object_id, x, .. }
                        if *x >= 96 && object_id.starts_with("BATTLE_ANIM_OBJ_HIT") =>
                    {
                        Some(event.frame)
                    }
                    _ => None,
                })
                .unwrap_or(match animation.move_id.as_str() {
                    "BOG_SIPHON" => 15,
                    "WRAITH_HOOK" => 40,
                    _ => animation.total_frames / 2,
                });
            Signature::new(
                motif,
                color,
                animation.frame,
                arrival,
                animation.total_frames,
            )
        });
        (feature.is_some() || impact.is_some()).then_some(Self {
            lane: if animation.player_move {
                Lane::Player
            } else {
                Lane::Enemy
            },
            impact,
            feature,
        })
    }

    pub(super) fn paint(self, s: &mut Scene, porch: bool) {
        let (source, target) = match self.lane {
            Lane::Player => ((40, 76), (124, 31)),
            Lane::Enemy => ((124, 31), (40, 76)),
            Lane::Double { actor, targets } => {
                let center = |i: usize| (CENTERS[i][0] as i32, CENTERS[i][1] as i32);
                if let Some(feature) = self.feature
                    && let Some(target) = targets.iter().position(|&hit| hit)
                {
                    feature.draw(s, center(actor), center(target));
                }
                if let Some(hit) = self.impact {
                    for (i, targeted) in targets.into_iter().enumerate() {
                        if targeted {
                            burst(s, hit, center(i), 2);
                        }
                    }
                }
                return;
            }
        };
        if porch && let Some(hit) = self.impact {
            super::baptism::impact(s, hit, target);
        }
        if let Some(feature) = self.feature {
            feature.draw(s, source, target);
        }
        if let Some(hit) = self.impact {
            burst(s, hit, target, 1);
        }
    }

    #[cfg(test)]
    pub(super) fn fixture(
        id: &str,
        kind: Element,
        frame: u16,
        contact: u16,
        duration: u16,
    ) -> Self {
        let feature =
            Signature::name(id).map(|m| Signature::new(m, kind, frame, contact, duration));
        let impact = frame
            .checked_sub(contact)
            .filter(|&age| age < 12)
            .map(|age| Impact {
                element: kind,
                age: age as u8,
                strong: true,
            });
        Self {
            lane: Lane::Player,
            feature,
            impact,
        }
    }
}

impl Scene {
    fn ellipse_arc(
        &mut self,
        center: (i32, i32),
        rx: i32,
        ry: i32,
        start: i32,
        steps: i32,
        ink: Ink,
    ) {
        let p = |a| {
            (
                center.0 + Self::orbit(a, rx).0,
                center.1 + Self::orbit(a, ry).1,
            )
        };
        for i in start..start + steps {
            self.ray(p(i), p(i + 1), ink);
        }
    }

    fn gem(&mut self, x: i32, y: i32, r: i32, [shade, mid, rim]: [Ink; 3]) {
        for dy in -r..=r {
            let w = (r - dy.abs() + 1) / 2;
            self.span(x - w, y + dy, 2 * w + 1, shade);
            self.span(x - w, y + dy, w, mid);
            self.span(x - w, y + dy, 1, rim);
        }
    }
}

// The visible gaps around a 56-pixel front and a 48-pixel back are narrow.
// Keep the wavefront wide and concentrate detail on the side facing center.
fn burst(s: &mut Scene, impact: Impact, center: (i32, i32), scale: i32) {
    let age = i32::from(impact.age);
    let (cx, cy) = center;
    let [shade, mid, rim] = impact.element.colors();
    let reach = if impact.strong { 11 } else { 5 };
    let radius = (14 + reach + age * (23 - age) / 7) / scale;
    if age < 6 {
        let range = 34 / scale;
        for row in -range..=range {
            let width = (range * range - row * row).isqrt();
            s.wash(cy + row, cx - width, 2 * width, mid, 16 - 2 * age);
        }
        for i in 0..8 {
            let start = i * 4 + age;
            s.ellipse_arc(center, radius, radius * 3 / 4, start, 2, shade);
            s.ellipse_arc(center, radius - 1, radius * 3 / 4 - 1, start, 2, rim);
        }
    }
    let count = if impact.strong { 16 } else { 10 };
    for i in 0..count {
        if age > 8 + i % 4 {
            continue;
        }
        let a = i * 32 / count;
        let d = radius + ((i * 5 % 13) + if impact.strong { 3 } else { 0 }) / scale;
        let (dx, dy) = Scene::orbit(a, d);
        let x = cx + dx;
        let y = cy + dy * 3 / 4;
        let r = 1 + (10 - age) / 4;
        match impact.element {
            Element::Electric => {
                let (tx, ty) = Scene::orbit(a + 2 - age % 2 * 4, d - 6);
                s.ray((cx + dx / 2, cy + dy / 3), (cx + tx, cy + ty * 3 / 4), mid);
                s.ray((cx + tx, cy + ty * 3 / 4), (x, y), rim);
                s.glint(x, y, r - 1, rim);
            }
            Element::Fire | Element::Dragon => {
                let rise = y - age * age / 8;
                s.oval(x, rise, r, r, shade);
                s.ray((x, rise), (x + (i % 3) - 1, rise - 2 * r), mid);
                s.span(x - 1, rise, 2, rim);
            }
            Element::Water | Element::Poison => {
                let fall = y + age * age / 9;
                s.oval(x, fall, r, r, shade);
                s.oval(x, fall - 1, r, r, mid);
                s.span(x - 1, fall - r, r, rim);
            }
            Element::Grass | Element::Bug => {
                s.petal(x, y + age / 2, (i + age / 2) % 2 == 0, mid, rim)
            }
            Element::Ice | Element::Steel => s.gem(x, y, r + 1, [shade, mid, rim]),
            Element::Dark | Element::Ghost | Element::Psychic => {
                s.ellipse_arc(center, d, d * 3 / 4, a + age, r, mid);
                s.ellipse_arc(center, d + 1, d * 3 / 4, a + age, r, rim);
            }
            Element::Ground | Element::Rock => {
                let fall = y + age * age / 6;
                s.oval(x, fall, r + 1, r, shade);
                s.span(x - r, fall - 1, r + 1, mid);
                s.span(x - 1, fall - r, r, rim);
            }
            Element::Fairy => s.glint(x, y, r, rim),
            Element::Normal | Element::Flying | Element::Fighting => {
                let (bx, by) = Scene::orbit(a, d - r * 4);
                s.ray((cx + bx, cy + by * 3 / 4), (x, y + 1), shade);
                s.ray((cx + bx, cy + by * 3 / 4), (x, y), rim);
            }
        }
    }
}
