//! Trainer entrances and the return of the opponent for their last line.
//! Leave the roster strips at y=9..23 and y=73..87 and the portrait bounds
//! uncovered. Every cue reads an existing transition or text fence.
use super::{Ink, Scene, WIDTH};
use crate::bevy_shell::{
    BattlePortraitTravel, BevyRuntimeShell, RuntimeBattleKind, northstar_lcd,
    visible_trainer_result_frame,
};
use crystal_runtime::RuntimeShellSnapshot;

const NAVY: Ink = 0x12162d;
const PAPER: Ink = 0xfff5ce;
const BRASS: Ink = 0xffbe59;
const MINT: Ink = 0x71f1da;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Entrance {
    Slide(u8),
    FaceOff,
    Return { frame: u8, won: bool, still: bool },
}

impl Entrance {
    pub(super) fn sample(shell: &BevyRuntimeShell, reduced: bool) -> Option<Self> {
        if let Some(frame) = shell.visible_battle_sliding_intro {
            return (!reduced).then_some(Self::Slide(frame));
        }
        if let Some(frame) = visible_trainer_result_frame(shell) {
            let won = shell
                .shell
                .session()
                .state()
                .storage
                .party
                .pokemon
                .iter()
                .flatten()
                .any(|pokemon| pokemon.hp > 0 && !pokemon.is_egg && pokemon.species.id != "EGG");
            return Some(Self::Return {
                frame,
                won,
                still: reduced,
            });
        }
        (shell.battle_entry_messages_remaining >= 3
            && shell.visible_trainer_exit_animation.is_none()
            && !shell.battle_enemy_send_out_pending)
            .then_some(Self::FaceOff)
    }
}

pub(super) struct Duel {
    player: String,
    name: String,
    title: &'static str,
    ink: Ink,
    crest: [u16; 11],
    featured: bool,
    north_star: bool,
}

const STAR: [u16; 11] = [32, 32, 112, 112, 508, 2047, 508, 112, 112, 32, 32];

impl Duel {
    pub(super) fn from_snapshot(snapshot: &RuntimeShellSnapshot) -> Option<Self> {
        let RuntimeBattleKind::Trainer {
            trainer_name,
            trainer_class,
            trainer_id,
            ..
        } = &snapshot.battle.as_ref()?.kind
        else {
            return None;
        };
        Some(Self::new(
            trainer_class,
            trainer_id,
            trainer_name,
            &snapshot.trainer.player_name,
        ))
    }

    pub(super) fn new(class: &str, id: &str, name: &str, player: &str) -> Self {
        // Small enamel symbols echo the hall's own architecture. Their
        // silhouettes stay distinct even when the screen is desaturated.
        let gym = match class {
            "MN_LEADER_VAREL" => Some((
                0xff706f,
                [0, 396, 990, 2047, 2047, 1022, 508, 248, 112, 32, 0],
            )),
            "MN_LEADER_TORVEN" => {
                Some((0xf89747, [0, 16, 56, 636, 766, 2047, 1775, 1022, 508, 0, 0]))
            }
            "MN_LEADER_AVRIN" => Some((0xffcd3e, [8, 24, 56, 112, 224, 1022, 28, 56, 112, 96, 64])),
            "MN_LEADER_BRANNIC" => Some((
                0x95c6ee,
                [32, 112, 248, 508, 1022, 0, 2047, 682, 682, 682, 2047],
            )),
            "MN_LEADER_SAVEN" => Some((0x83e9ea, [0, 6, 15, 9, 3, 2046, 0, 1016, 12, 44, 24])),
            "MN_LEADER_SIVREN" => Some((
                0x5cd6ff,
                [32, 112, 248, 248, 508, 1022, 766, 894, 510, 252, 120],
            )),
            "MN_LEADER_ORLIS" => Some((
                0xb6e668,
                [32, 112, 248, 112, 248, 508, 248, 508, 1022, 32, 112],
            )),
            "MN_LEADER_NOREK" => Some((
                0x83f4f8,
                [32, 682, 372, 248, 112, 2047, 112, 248, 372, 682, 32],
            )),
            _ => None,
        };
        let north_star = id == super::baptism::FINAL;
        let (title, ink, crest, featured) = if north_star {
            (
                "NORTH STAR",
                0x73ffdb,
                [32, 546, 292, 168, 112, 2047, 112, 168, 292, 546, 32],
                true,
            )
        } else if let Some((ink, crest)) = gym {
            ("GYM LEADER", ink, crest, true)
        } else if id == "MN_CHAMPION" || class == "CHAMPION" {
            (
                "CHAMPION",
                BRASS,
                [0, 32, 1057, 1651, 2047, 1022, 942, 1022, 0, 1022, 0],
                true,
            )
        } else if class.starts_with("MN_ELITE_") {
            (
                "ELITE FOUR",
                0xd6a5ff,
                [32, 112, 112, 32, 396, 990, 396, 32, 112, 112, 32],
                true,
            )
        } else if id.starts_with("MN_JOSIE_") {
            (
                "FRIEND",
                MINT,
                [0, 112, 248, 2047, 1823, 1647, 1647, 1823, 2047, 0, 0],
                true,
            )
        } else if class.starts_with("MN_RIVAL_") || class.starts_with("RIVAL") {
            ("RIVAL", 0xf58268, STAR, true)
        } else {
            (
                "TRAINER",
                0x94d2ff,
                [0, 248, 508, 1022, 910, 32, 910, 1022, 508, 248, 0],
                false,
            )
        };
        Self {
            name: caption(name),
            player: caption(player),
            title,
            ink,
            crest,
            featured,
            north_star,
        }
    }

    pub(super) fn paint(&self, scene: &mut Scene, cue: Entrance) {
        match cue {
            Entrance::Slide(frame) => {
                let t = i32::from(frame);
                let fade = (72 - t).clamp(0, 16);
                // Track each portrait's center through the crossing and settle.
                let (player, enemy) = BattlePortraitTravel::Northstar.intro(frame);
                for y in 0i32..96 {
                    let upper = y < 52;
                    let center = if upper { enemy + 28 } else { player + 24 };
                    let ink = if upper { self.ink } else { MINT };
                    let w = 14 + (y % 48 - 24).abs() * 2;
                    scene.wash(y, 0, WIDTH, NAVY, fade + fade / 3);
                    scene.wash(y, center - w, w * 2, ink, fade + 5 * fade / 8);
                    scene.wash(y, center - w / 2, w, PAPER, fade / 2);
                    if y % 8 == 3 {
                        let x = (y * 29 + t * if upper { 6 } else { -6 }).rem_euclid(214) - 44;
                        scene.wash(y, x, 12 + (y * 5) % 37, ink, fade + 3);
                    }
                }
                for x in 0..WIDTH {
                    let y = 48 + (80 - x) / 9;
                    scene.wash(y - 1, x, 1, NAVY, fade * 2);
                    scene.wash(y, x, 1, PAPER, fade * 2);
                    scene.wash(y + 1, x, 1, BRASS, fade * 2);
                }
                // The final span of the slide opens both name ribbons into
                // the spaces the portraits have just vacated.
                let reveal = (72 - t) * 6;
                if reveal < 90 {
                    self.names(scene, reveal);
                }
            }
            Entrance::FaceOff => self.names(scene, 0),
            Entrance::Return { frame, won, still } => {
                let t = i32::from(frame);
                if !still {
                    for y in 0..96 {
                        let x = 121 - (t / 2).min(32) + y / 4;
                        scene.wash(y, 0, WIDTH, NAVY, (t / 4).min(9));
                        scene.wash(y, x - 6, 46 + y / 3, self.ink, (t / 4).min(8));
                    }
                    if won {
                        self.confetti(scene, t);
                    }
                }
                let offset = if still { 0 } else { (18 - t).max(0) * 5 };
                self.ribbon(scene, -offset, 8, if won { "VICTORY" } else { self.title });
                if won && self.featured {
                    for i in 0..5 {
                        let r = if still { 1 } else { 1 + (scene.1 / 2 + i) % 3 };
                        scene.glint(12 + i * 15 - offset, 35, r, BRASS);
                    }
                }
            }
        }
    }

    fn names(&self, s: &mut Scene, offset: i32) {
        self.ribbon(s, -offset, 25, self.title);
        for y in 0..15 {
            let x = offset + 75 - y / 3;
            s.span(x, 55 + y, 90, if y == 0 || y == 14 { MINT } else { NAVY });
            s.span(x, 55 + y, 2, MINT);
            s.span(x - 4, 55 + y, 2, MINT);
        }
        lettering(s, 80 + offset, 59, &self.player, PAPER);
    }

    fn ribbon(&self, s: &mut Scene, x: i32, y: i32, title: &str) {
        for i in 0..22 {
            let w = 89 - i / 3;
            s.span(x, y + i, w + 2, NAVY);
            s.span(
                x,
                y + i,
                w,
                if i == 0 || i == 21 {
                    self.ink
                } else {
                    0x202944
                },
            );
            s.span(x + w - 1, y + i, 2, self.ink);
        }
        for (r, color) in [(10, NAVY), (9, self.ink), (8, 0x614060), (7, NAVY)] {
            s.oval(x + 11, y + 10, r, r, color);
        }
        for (dy, bits) in self.crest.iter().enumerate() {
            for dx in 0..11 {
                if bits & (1 << dx) != 0 {
                    s.span(
                        x + 16 - dx,
                        y + 5 + dy as i32,
                        1,
                        if dy < 4 { PAPER } else { self.ink },
                    );
                }
            }
        }
        lettering(s, x + 23, y + 3, title, self.ink);
        lettering(s, x + 23, y + 12, &self.name, PAPER);
    }

    fn confetti(&self, s: &mut Scene, frame: i32) {
        let t = s.1;
        if self.north_star {
            // Reflected light rises from the pool through the falls as
            // the opponent returns. The dialogue stays on its own layer.
            for i in 0..26 {
                let age = (i * 13 + t) % 51;
                if age > frame {
                    continue;
                }
                let x = 7 + i * 29 % 91 + s.drift(i);
                let y = 83 - age;
                let color = if i % 3 == 0 { BRASS } else { self.ink };
                if (16..=22).contains(&age) {
                    s.glint(x, y, 2 - (age - 19).abs() / 2, color);
                } else {
                    s.span(x, y, 1, color);
                }
            }
            return;
        }
        let count = if self.featured { 40 } else { 14 };
        for i in 0..count {
            let age = (i * 19 + t) % 72;
            let y = age * 4 / 3;
            if y > frame * 2 {
                continue;
            }
            let x = (i * 53 + t / 3) % WIDTH + s.drift(i);
            let ink = match i % 4 {
                0 => self.ink,
                1 => BRASS,
                2 => PAPER,
                _ => MINT,
            };
            let w = 1 + i32::from(age % 6 >= 3);
            s.post(x, y, w, 3 - w, ink);
            s.span(x + age % 3 - 1, y - 1, w, ink);
        }
    }
}

fn caption(raw: &str) -> String {
    let mut result = String::new();
    let mut letters = raw.trim().chars();
    for c in letters.by_ref().take(10) {
        result.push(c.to_ascii_uppercase());
    }
    if letters.next().is_some() {
        result.pop();
        result.push('…');
    }
    result
}

fn lettering(s: &mut Scene, x: i32, y: i32, label: &str, ink: Ink) {
    for (n, c) in label.chars().enumerate() {
        for (row, bits) in northstar_lcd::letter(c).into_iter().enumerate() {
            for i in 0..5 {
                if bits & (16 >> i) != 0 {
                    s.span(x + n as i32 * 6 + i, y + row as i32, 1, ink);
                }
            }
        }
    }
}
