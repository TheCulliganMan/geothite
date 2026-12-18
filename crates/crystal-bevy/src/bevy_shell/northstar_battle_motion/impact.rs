//! Derive contact from an actual target-side hit in the object stream.
//! Palette choice and stance share this sample so multi-hit moves restart
//! both effects on the exact same frame. No new battle clock or sound queue.
use crystal_runtime::RuntimeShellSnapshot;

use super::choreography::Cel;
use super::{VisibleMoveAnimation, gesture, hit_age};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::bevy_shell) enum Element {
    Normal,
    Fighting,
    Flying,
    Poison,
    Ground,
    Rock,
    Bug,
    Ghost,
    Steel,
    Fire,
    Water,
    Grass,
    Electric,
    Psychic,
    Ice,
    Dragon,
    Dark,
    Fairy,
}

impl Element {
    pub(in crate::bevy_shell) fn from_type(kind: &str) -> Self {
        match kind {
            "FIGHTING" => Self::Fighting,
            "FLYING" | "BIRD" => Self::Flying,
            "POISON" => Self::Poison,
            "GROUND" => Self::Ground,
            "ROCK" => Self::Rock,
            "BUG" => Self::Bug,
            "GHOST" => Self::Ghost,
            "STEEL" => Self::Steel,
            "FIRE" => Self::Fire,
            "WATER" => Self::Water,
            "GRASS" => Self::Grass,
            "ELECTRIC" => Self::Electric,
            "PSYCHIC_TYPE" | "PSYCHIC" => Self::Psychic,
            "ICE" => Self::Ice,
            "DRAGON" => Self::Dragon,
            "DARK" => Self::Dark,
            "FAIRY" => Self::Fairy,
            _ => Self::Normal,
        }
    }

    /// Shadow, saturated midtone and highlight in the LCD palette.
    pub(in crate::bevy_shell) fn colors(self) -> [u32; 3] {
        match self {
            Self::Normal => [0x6b455a, 0xffbe71, 0xfff7c5],
            Self::Fighting => [0x651b4c, 0xff5142, 0xffcf61],
            Self::Flying => [0x384f98, 0x73bff0, 0xe5ffff],
            Self::Poison => [0x5a2272, 0xe964bf, 0xf8ddff],
            Self::Ground => [0x5c2c37, 0xde713c, 0xffcd7f],
            Self::Rock => [0x513945, 0xb88560, 0xf1d396],
            Self::Bug => [0x325347, 0xa5c64a, 0xecff99],
            Self::Ghost => [0x291b50, 0x8550cf, 0x8cf5f7],
            Self::Steel => [0x3e465f, 0x82a3c1, 0xf7f7d2],
            Self::Fire => [0x8d1a44, 0xff572e, 0xffdc4e],
            Self::Water => [0x173c94, 0x389de6, 0xa3fffa],
            Self::Grass => [0x194f45, 0x66c846, 0xe4fd7d],
            Self::Electric => [0x7c3e4e, 0xffb712, 0xffff86],
            Self::Psychic => [0x6c1984, 0xf458bd, 0xffdbfa],
            Self::Ice => [0x2f5297, 0x6bdfe8, 0xf6ffff],
            Self::Dragon => [0x312368, 0x7851dc, 0xf2c6ff],
            Self::Dark => [0x18142f, 0x654e81, 0xfe848e],
            Self::Fairy => [0x912b77, 0xff76aa, 0xffefbf],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::bevy_shell) struct Impact {
    pub(in crate::bevy_shell) age: u8,
    pub(in crate::bevy_shell) element: Element,
    pub(in crate::bevy_shell) strong: bool,
}

impl Impact {
    pub(in crate::bevy_shell) fn sample(
        snapshot: &RuntimeShellSnapshot,
        animation: &VisibleMoveAnimation,
    ) -> Option<Self> {
        let start = gesture(animation).map_or(0, |(cue, _)| cue.frame);
        let age = hit_age(animation, start)?;
        if age > 11 || animation.frame.saturating_add(1) >= animation.total_frames {
            return None;
        }
        Self::for_move(snapshot, &animation.move_id, age as u8)
    }

    pub(super) fn for_move(
        snapshot: &RuntimeShellSnapshot,
        move_id: &str,
        age: u8,
    ) -> Option<Self> {
        let data = snapshot.moves.iter().find(|m| m.move_id == move_id)?;
        Some(Self {
            age,
            element: Element::from_type(&data.move_type),
            strong: data.power >= 80,
        })
    }

    pub(super) fn reaction(self) -> Cel {
        match self.age {
            0 => Cel::Brace,
            2 if self.element == Element::Electric => Cel::Alert,
            1..=5 if self.element == Element::Ice => Cel::Brace,
            1..=5 => Cel::Flinch,
            6..=7 if self.strong => Cel::Flinch,
            6..=8 => Cel::Recover,
            9..=10 => Cel::Relax,
            _ => Cel::Rest,
        }
    }
}
