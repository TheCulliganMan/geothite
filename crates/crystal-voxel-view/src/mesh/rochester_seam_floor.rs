//! Blends only an authenticated orchard/tree backing across Route 2/Rochester.
//! Source tree species, meshes, grass roles, movement planes and field crops
//! remain independent. The coordinate field is shared with the 2D crown art.
use crystal_core::northstar::tree_seasons::rochester_seam_weight;
#[path = "farm_garden_floor.rs"]
mod farm_garden_floor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Route,
    Rochester,
    FarmGarden,
}

// A diagonal gap matters at the inside corner of an L-shaped grove. Both
// cells that meet there must sample the same distance to the exposed turf.
const ADJACENT: [[i32; 2]; 8] = [
    [-1, 0], [1, 0], [0, -1], [0, 1],
    [-1, -1], [1, -1], [-1, 1], [1, 1],
];

#[derive(Clone, Copy)]
pub(super) struct Understory {
    side: Side,
    cell: [i32; 2],
    exposed: [bool; 8],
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
    pub(super) fn garden(
        map: &str,
        source: &crystal_render_api::VisualTileSource,
        local: [i32; 2],
        label: Option<&str>,
    ) -> Option<Self> {
        farm_garden_floor::source(
            map,
            &source.tileset_id,
            source.metatile_id,
            [source.subtile_column, source.subtile_row],
            source.tile_index,
            local,
            label,
        )
        .then_some(Self::FarmGarden)
    }
    fn world(self, [x, y]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Route | Self::FarmGarden => [x, y],
            Self::Rochester => [x + 120., y - 8.],
        }
    }
    pub(super) fn at(self, cell: [i32; 2], planted: impl Fn([i32; 2]) -> bool) -> Understory {
        Understory {
            side: self,
            cell,
            exposed: ADJACENT.map(|d| self == Self::Route && !planted(d)),
        }
    }
}

impl Understory {
    // Fade only the orchard pigment. Keep the underlying trail shoulder
    // and the shared winter / city seam independent of the tree mask.
    fn cover(self, [x, z]: [f32; 2]) -> f32 {
        if !self.exposed.contains(&true) {
            return 1.;
        }
        let u = (x - self.cell[0] as f32).clamp(0., 1.);
        let v = (z - self.cell[1] as f32).clamp(0., 1.);
        let width = 0.46 + 0.14 * super::new_bark::meadow_noise(x * 2.7, z * 2.7);
        let mut cover = 1.;
        for (exposed, [dx, dz]) in self.exposed.into_iter().zip(ADJACENT) {
            if !exposed {
                continue;
            }
            let gap = |step, t| match step {
                -1 => t,
                1 => 1. - t,
                _ => 0.,
            };
            let a: f32 = gap(dx, u);
            let b: f32 = gap(dz, v);
            let distance = a * a + b * b;
            if distance < width * width {
                let t = distance.sqrt() / width;
                cover *= t * t * (3. - 2. * t);
            }
        }
        cover
    }

    pub(super) fn pigment(self, source: [f32; 4], local: [f32; 2], snow: f32) -> [f32; 4] {
        if self.side == Side::FarmGarden {
            return farm_garden_floor::pigment(source, local, snow);
        }
        let [x, y] = self.side.world(local);
        let weight = rochester_seam_weight(x, y);
        // Linear colors of shared moss and shaded fresh snow. Continuous
        // grain is keyed in common world coordinates, not the camera frame.
        let broad = super::new_bark::meadow_noise(x * 0.25, y * 0.25);
        let fine = super::new_bark::meadow_noise(x * 1.1 + 31., y * 1.1 - 17.);
        let variation = broad * 0.055 + fine * 0.035;
        let clear = [0.244, 0.402, 0.168];
        let winter = [0.81, 0.87, 0.92];
        // A tree-backed Route2 plot is orchard turf in the native 2D art,
        // even south of the actual overlapping Rochester edge. It must not
        // inherit the yellow open field pigment simply because the nearest
        // authenticated plain-lawn donor comes from the prairie bank.
        // No crop/road/flower is admitted by Side::owned.
        let mut source = source;
        if self.side == Side::Route {
            let orchard = [0.235, 0.365, 0.135];
            let live_clear = (1. - snow.clamp(0., 1.)) * self.cover(local);
            for i in 0..3 {
                source[i] =
                    (source[i] + (orchard[i] + variation - source[i]) * live_clear).clamp(0., 1.);
            }
        }
        if weight <= 0. {
            return source;
        }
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
    fn moss_yields_to_the_trail_but_is_continuous_inside_a_grove() {
        let turf = [0.608, 0.465, 0.093, 1.];
        let west = Side::Route.at([38, 36], |d| d == [1, 0]);
        let east = Side::Route.at([39, 36], |d| d == [-1, 0]);
        assert_eq!(west.pigment(turf, [38., 36.5], 0.), turf);
        assert_eq!(east.pigment(turf, [40., 36.5], 0.), turf);
        for z in [36., 36.1, 36.4, 36.5, 36.9, 37.] {
            let p = [39., z];
            assert_eq!(west.pigment(turf, p, 0.), east.pigment(turf, p, 0.));
        }
        assert!(west.cover([39., 36.5]) > 0.9);
    }

    #[test]
    fn exact_shared_boundary_and_local_ownership_in_both_climates() {
        let farm = [0.608, 0.465, 0.093, 1.];
        let city = [0.225, 0.43, 0.21, 1.];
        let route = Side::Route.at([119, 30], |_| true);
        let town = Side::Rochester.at([0, 38], |_| true);
        for world_y in [2., 14., 30., 48., 55.] {
            for snow in [0., 1.] {
                let a = route.pigment(farm, [120., world_y], snow);
                let b = town.pigment(city, [0., world_y + 8.], snow);
                assert!(a.iter().zip(b).all(|(x, y)| (*x - y).abs() < 0.000001));
                if snow == 0. {
                    assert!(a[1] > a[0] && a[1] > a[2]);
                } else {
                    assert!(a[..3].iter().all(|v| *v > 0.70));
                }
            }
        }
        let orchard = route.pigment(farm, [82., 26.], 0.);
        assert!(orchard[1] > orchard[0] && orchard[1] > orchard[2]);
        let south = route.pigment(farm, [116., 67.], 0.);
        assert!(south[1] > south[0] && south[1] > south[2]);
        assert_eq!(route.pigment(farm, [116., 67.], 1.), farm);
        assert_eq!(town.pigment(city, [38., 34.], 0.), city);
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
