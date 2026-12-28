//! Blends only an authenticated orchard/tree backing across Route 2/Rochester.
//! Source tree species, meshes, grass roles, movement planes and field crops
//! remain independent. The coordinate field is shared with the 2D crown art.
use crystal_core::northstar::tree_seasons::rochester_seam_weight;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Route,
    Rochester,
}
impl Side {
    pub(super) fn owned(map: &str, label: Option<&str>) -> Option<Self> {
        // Only a successful native tree mesher reservation can claim this
        // backing. A flat road, crop, building, or generic mountain wall
        // never participates merely because it shares the same map color.
        if !matches!(
            label,
            Some("johto/tree" | "winter/pine" | "world-exterior/kanto_canopy")
        ) {
            return None;
        }
        match map {
            "MnR02C00R00" => Some(Self::Route),
            "MnRochester" => Some(Self::Rochester),
            _ => None,
        }
    }
    fn world(self, [x, y]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Route => [x, y],
            Self::Rochester => [x + 120., y - 8.],
        }
    }
    pub(super) fn pigment(self, source: [f32; 4], local: [f32; 2], snow: f32) -> [f32; 4] {
        let [x, y] = self.world(local);
        let weight = rochester_seam_weight(x, y);
        if weight <= 0. {
            return source;
        }
        // Linear colors of shared moss and shaded fresh snow. Continuous
        // grain is keyed in common world coordinates, not the camera frame.
        let broad = super::new_bark::meadow_noise(x * 0.25, y * 0.25);
        let fine = super::new_bark::meadow_noise(x * 1.1 + 31., y * 1.1 - 17.);
        let variation = broad * 0.055 + fine * 0.035;
        let clear = [0.244, 0.402, 0.168];
        let winter = [0.81, 0.87, 0.92];
        let target: [f32; 3] = std::array::from_fn(|i| {
            clear[i] + (winter[i] - clear[i]) * snow.clamp(0., 1.) + variation
        });
        let mut out = source;
        for i in 0..3 {
            out[i] = (source[i] + (target[i] - source[i]) * weight).clamp(0., 1.);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_shared_boundary_and_local_ownership_in_both_climates() {
        let farm = [0.608, 0.465, 0.093, 1.];
        let city = [0.225, 0.43, 0.21, 1.];
        for world_y in [2., 14., 30., 48., 55.] {
            for snow in [0., 1.] {
                let a = Side::Route.pigment(farm, [120., world_y], snow);
                let b = Side::Rochester.pigment(city, [0., world_y + 8.], snow);
                assert!(a.iter().zip(b).all(|(x, y)| (*x - y).abs() < 0.000001));
                if snow == 0. {
                    assert!(a[1] > a[0] && a[1] > a[2]);
                } else {
                    assert!(a[..3].iter().all(|v| *v > 0.70));
                }
            }
        }
        assert_eq!(Side::Route.pigment(farm, [82., 26.], 0.), farm);
        assert_eq!(Side::Rochester.pigment(city, [38., 34.], 0.), city);
        assert!(Side::owned("MnR02C00R00", Some("johto/tree")).is_some());
        assert!(Side::owned("MnRochester", Some("winter/pine")).is_some());
        for label in [
            None,
            Some("johto/tall_grass"),
            Some("northstar/urban-road"),
            Some("northstar/cottage"),
        ] {
            assert!(Side::owned("MnR02C00R00", label).is_none());
        }
        assert!(Side::owned("MnMankato", Some("johto/tree")).is_none());
    }
}
