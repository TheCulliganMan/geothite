//! Staggered cedar courses on both sides of the lake cabins. Each butt
//! stands proud of the course below and tapers into the original pitch.

use super::{Roof, Structure};

impl Roof {
    pub(super) fn shakes(self, house: &mut Structure<'_>, rear: bool) {
        let run = self.depth * 0.5;
        let courses = (run.hypot(self.rise) / 0.78).ceil() as usize;
        let step = run / courses as f32;
        let breadth = self.width / (self.width / 1.09).round();
        let z = |t| if rear { self.depth - t } else { t };
        let roof = |t: f32| self.eave + self.rise * (t / run);
        let paint = self.metal.map(|c| c * if rear { 0.77 } else { 1. });
        for i in 0..courses {
            let a = i as f32 * step;
            let b = (i + 1) as f32 * step;
            let butt = roof(a) + 0.069;
            // A continuous shadow under each lap, even at half-width ends.
            let mut edge = [
                [0., roof(a), z(a)],
                [self.width, roof(a), z(a)],
                [self.width, butt, z(a)],
                [0., butt, z(a)],
            ];
            if rear {
                edge.reverse();
            }
            house.panel(edge, paint.map(|c| c * 0.43));
            let offset = if i % 2 == 0 { 0. } else { 0.5 };
            for j in 0..=(self.width / breadth).round() as usize {
                let start = (j as f32 - offset) * breadth;
                let left = start.max(0.);
                let right = (start + breadth).min(self.width);
                if right - left < 0.01 {
                    continue;
                }
                let mut corners = [
                    [right, butt, z(a)],
                    [right, roof(b), z(b)],
                    [left, roof(b), z(b)],
                    [left, butt, z(a)],
                ];
                if rear {
                    corners.reverse();
                }
                let tint = 0.78 + ((i * 7 + j * 17 + i * j) % 11) as f32 * 0.037;
                house.panel(corners, paint.map(|c| c * tint));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Elevation, Facade, Form, Roof, Structure};
    use crate::mesh::minnesota_architecture::Timber;
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn lake_cabins_keep_the_ridge_with_no_duplicate_painted_dormer() {
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 6,
            roof_rows: 2,
            door: 2,
            double: false,
            west_sign: false,
            style: Timber,
        };
        let grid = GridGeometry {
            width: 8,
            height: 6,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for town in ["MnBoundaryWaters", "MnLeechLake", "MnBrainerd"] {
            let street = Elevation::new(site, town, [43, 19]);
            let roof = Roof::new(site, street, town, [43, 19]);
            if town == "MnBrainerd" {
                assert!(matches!(roof.form, Form::Pitch));
                continue;
            }
            let mut mesh = SurfaceMeshData::default();
            let mut paint = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut mesh,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            roof.cover(&mut house, site, street, &mut paint);
            assert!(paint.positions.is_empty());
            assert!(mesh.indices.len() / 3 < 320);
            for sign in [-1., 1.] {
                assert!(mesh.normals.iter().any(|n| n[1] > 0.2 && n[2] * sign > 0.2));
            }
            for &[x, y, z] in &mesh.positions {
                assert!((0.0..=64.).contains(&x) && (-48.0..=0.).contains(&z));
                assert!(y >= roof.eave * 8. && y <= (roof.eave + roof.rise + 0.071) * 8.);
            }
        }
    }
}
