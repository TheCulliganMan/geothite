//! Scene lighting pairs. The key models warm direct light, while the
//! upward-facing sky and the ground supply colored fill in shadow.
//! Inputs are linear RGB multipliers on the existing day-cycle energy.
use crate::minnesota::{self, habitat::Habitat};
use bevy::prelude::{Color, Vec3};
use crystal_render_api::VisualWorldFrame;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightPair {
    pub key: Vec3,
    pub fill: Vec3,
}
impl LightPair {
    pub const NEUTRAL: Self = Self {
        key: Vec3::ONE,
        fill: Vec3::ONE,
    };
    fn new(key: [f32; 3], fill: [f32; 3]) -> Self {
        Self {
            key: key.into(),
            fill: fill.into(),
        }
    }
    pub fn mix(self, target: Self, t: f32) -> Self {
        Self {
            key: self.key.lerp(target.key, t),
            fill: self.fill.lerp(target.fill, t),
        }
    }
    pub fn outside(map: &str) -> Self { Self::outside_ground(map, None) }
    pub fn outside_ground(map: &str, ground: Option<bool>) -> Self {
        if !minnesota::outdoors(map) {
            return Self::NEUTRAL;
        }
        if minnesota::snow_at(ground, map, [0.,0.]) >= 0.5 {
            return Self::new([1.09, 1.05, 1.015], [0.96, 1.025, 1.09]);
        }
        Self::habitat(Habitat::at(map, [0., 0.]))
    }

    pub(super) fn habitat(area: Habitat) -> Self {
        match area {
            Habitat::Town => Self::new([1.142, 1.079, 0.988], [0.851, 0.943, 1.12]),
            Habitat::Prairie => Self::new([1.126, 1.073, 0.987], [0.818, 0.945, 1.173]),
            Habitat::Bluffs => Self::new([1.177, 1.091, 0.966], [0.823, 0.945, 1.104]),
            Habitat::Granite => Self::new([1.196, 1.13, 1.055], [0.809, 0.982, 1.163]),
            Habitat::Iron => Self::new([1.19, 1.106, 0.953], [0.892, 0.930, 1.084]),
            Habitat::Superior => Self::new([1.223, 1.113, 1.022], [0.769, 1.024, 1.228]),
            Habitat::Lakes => Self::new([1.182, 1.091, 0.987], [0.803, 1.047, 1.17]),
            Habitat::Bottomland => Self::new([1.162, 1.074, 0.923], [0.862, 1.006, 1.103]),
            Habitat::Fen => Self::new([1.126, 1.066, 0.936], [0.787, 1.032, 1.113]),
            Habitat::Pine | Habitat::Tamarack | Habitat::Thicket => {
                Self::new([1.199, 1.082, 0.921], [0.773, 0.956, 1.039])
            }
        }
    }
    pub fn indoor(frame: &VisualWorldFrame) -> Self {
        let map = frame.map_id.as_ref();
        if !map.starts_with("Mn") || minnesota::outdoors(map) {
            return Self::NEUTRAL;
        }
        if map.contains("Ice") || map.contains("Depot") || map.contains("Intake") {
            Self::new([1.04, 1.02, 1.08], [0.84, 0.94, 1.10])
        } else if map.contains("Mansion") || map.contains("Haunted") {
            Self::new([1.12, 1.02, 0.92], [0.79, 0.88, 1.05])
        } else if map.contains("Gym") || map.contains("League") {
            Self::new([1.166, 1.072, 0.981], [0.784, 0.875, 1.121])
        } else if map.contains("Lab")
            || map.contains("Station")
            || map.contains("Clinic")
            || map.contains("Pokecenter")
        {
            Self::new([1.061, 1.037, 1.035], [0.903, 1.008, 1.108])
        } else if map.contains("Home")
            || map.contains("House")
            || map.contains("Lodge")
            || map.contains("Cabin")
            || map.contains("Cafe")
        {
            Self::new([1.182, 1.041, 0.845], [0.937, 0.942, 1.036])
        } else {
            Self::NEUTRAL
        }
    }
    /// Warm grazing light, cooler skylight at sunset, and enough red fill
    /// for faces and unlit timber to remain legible under the blue moon.
    pub fn at_energy(self, direct: Option<f32>) -> Self {
        let Some(energy) = direct else { return self };
        if self == Self::NEUTRAL {
            return self;
        }
        let soft = |v: f32| {
            let x = v.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let gold = 1. - soft((energy - 0.72) / 0.28);
        let moon = 1. - soft((energy - 0.415) / 0.269);
        self.mix(
            Self::new([1.22, 1.045, 0.885], [0.792, 0.876, 1.16]),
            gold * 0.68,
        )
        .mix(
            Self::new([1.151, 1.152, 0.908], [1.277, 1.225, 0.882]),
            moon,
        )
    }
}

pub(crate) fn tint(color: Color, scale: Vec3) -> Color {
    if scale == Vec3::ONE {
        return color;
    }
    let c = color.to_linear();
    Color::linear_rgba(
        c.red * scale.x,
        c.green * scale.y,
        c.blue * scale.z,
        c.alpha,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daylight_is_specific_to_habitat_and_preserves_other_regions() {
        let lake = LightPair::outside("MnDuluth");
        let field = LightPair::outside("MnMoorhead");
        assert_ne!(lake, field);
        assert!(lake.fill.z > lake.fill.x && field.key.x > field.key.z);
        for map in ["NewBarkTown", "Route29", "MnElyLodge", "MnR12Cave1F"] {
            assert_eq!(
                LightPair::outside(map).at_energy(Some(0.7)),
                LightPair::NEUTRAL
            );
        }
    }
    #[test]
    fn exposure_changes_gradually_and_only_with_time() {
        for map in ["MnGrandMarais", "MnEly", "MnR03C00R00", "MnWinona"] {
            let style = LightPair::outside(map);
            let mut last = style.at_energy(Some(0.4));
            for n in 401..=1000 {
                let next = style.at_energy(Some(n as f32 * 0.001));
                assert!((next.fill - last.fill).length() < 0.01);
                assert!((next.key - last.key).length() < 0.01);
                last = next;
            }
            assert_eq!(last, style);
        }
    }
}
