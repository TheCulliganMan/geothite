//! Calendar pigment and leaf state for the Minnesota field and arena.
//! Ground cover still comes from the regional weather simulation.

/// Seasonal parts on the same trunk and branches. The terrain worker
/// retains these discriminants independently of the daily leaf pigment.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CanopyStage {
    /// Leafed out, including crabapple blossom.
    #[default]
    Bloom,
    /// Leafed out, with fruit set on the same spurs.
    Fruit,
    /// Dormant hardwoods, with snow determined separately at the site.
    Bare,
}

/// Display state of native hardwoods. Only a change of leaf state requires
/// a new tree mesh. The other controls animate the existing vertex paint.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanopySeason {
    /// The seasonal form, shared with the terrain cache.
    pub stage: CanopyStage,
    /// Strength of the spring leaf flush, from 0 through 100.
    pub spring: u8,
    /// Progress through the warm autumn palette, from 0 through 100.
    pub autumn: u8,
}

impl CanopySeason {
    /// Resolve the trainer's local month and day. A missing date retains
    /// the green, flowering form used by the original untimed renderer.
    pub fn at(month: u8, day: u8) -> Self {
        let mut season = Self::default();
        let elapsed = u16::from(day.clamp(1, 31)) - 1;
        match month {
            11 if day >= 16 => season.stage = CanopyStage::Bare,
            12 | 1..=3 => season.stage = CanopyStage::Bare,
            4 | 5 => {
                let days = u16::from(month - 4) * 30 + elapsed;
                season.spring = (100 - days * 100 / 61) as u8;
            }
            6 if day > 12 => season.stage = CanopyStage::Fruit,
            7 | 8 => season.stage = CanopyStage::Fruit,
            9..=11 => {
                season.stage = CanopyStage::Fruit;
                let days = match month {
                    9 => 0,
                    10 => 30,
                    _ => 61,
                } + elapsed;
                season.autumn = (days * 100 / 75).min(100) as u8;
            }
            _ => {}
        }
        season
    }
}
