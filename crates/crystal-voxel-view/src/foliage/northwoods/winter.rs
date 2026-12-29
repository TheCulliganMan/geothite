//! A light load rounds over the spray's notches. The same vertex order
//! keeps the broad shoulders and curled tip intact at both distances.

use bevy::prelude::Vec3;

pub(super) const SPRAY: &[(f32, f32, f32)] = &[
    (0., 0., 0.),
    (0.155, -0.49, 0.06),
    (0.34, -0.93, 0.12),
    (0.72, -0.89, 0.03),
    (0.82, -0.65, 0.06),
    (0.92, -0.36, -0.04),
    (0.98, -0.14, -0.15),
    (1., 0.06, -0.18),
    (0.91, 0.55, -0.13),
    (0.74, 0.91, -0.05),
    (0.43, 0.97, 0.11),
    (0.16, 0.59, 0.12),
];

pub(super) const LATERAL: &[(f32, f32, f32)] = &[
    (0., 0., 0.),
    (0.41, -0.94, 0.09),
    (0.66, -0.60, 0.06),
    (0.86, -0.29, -0.09),
    (1., 0.01, -0.14),
    (0.75, 0.75, -0.07),
    (0.43, 0.93, 0.08),
    (0.17, 0.56, 0.12),
];

#[derive(Clone, Copy)]
pub(super) struct Snow {
    load: f32,
    wind: Vec3,
}

impl Snow {
    pub(super) fn new(phase: f32) -> Self {
        Self {
            load: 0.5 + 0.5 * (phase * 1.739).sin(),
            wind: super::radial(phase * 2.797),
        }
    }

    pub(super) fn needles(self) -> Vec3 {
        Vec3::new(0.016, 0.146, 0.112).lerp(Vec3::new(0.037, 0.256, 0.173), self.load)
    }

    // Snow settles only on upward-facing surfaces. Exposed rims and steep
    // leaders keep their needles, even on trees with a heavy accumulation.
    pub(super) fn paint(self, needles: Vec3, normal: Vec3, level: f32) -> Vec3 {
        let slope = ((normal.y - 0.22) * 1.55).clamp(0., 1.);
        let shelter = 0.62 + 0.33 * self.load - 0.23 * self.wind.dot(normal);
        let cover = (slope * shelter * level).clamp(0., 1.);
        let ice = Vec3::new(0.54, 0.77, 0.91).lerp(Vec3::new(0.97, 0.99, 1.), slope * slope);
        needles.lerp(ice, cover)
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::super::Tree;
    use super::Snow;
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn accumulation_varies_across_trees_and_leaves_undersides_bare() {
        let light = Snow::new(-0.9);
        let heavy = Snow::new(0.9);
        let green = light.needles();
        assert_ne!(green, heavy.needles());
        for normal in [Vec3::X, Vec3::NEG_Y, Vec3::Z] {
            assert_eq!(heavy.paint(green, normal, 1.), green);
        }
        assert!(heavy.paint(green, Vec3::Y, 1.).x > light.paint(green, Vec3::Y, 1.).x + 0.25);
    }

    #[test]
    fn both_winter_crowns_keep_green_needle_shadows_without_extra_geometry() {
        for (tree, bare) in [
            (Tree::SnowSpruce, Tree::Spruce),
            (Tree::SnowPine, Tree::WhitePine),
        ] {
            for at in [[0, 0], [42, 16], [-6, 32]] {
                let build = |tree: Tree| {
                    let mut mesh = SurfaceMeshData::default();
                    let detail = tree.append(&mut mesh, [-1., 1., -1., 1.], 0., 1., at, [false; 4]);
                    mesh.cutaway_ranges.push(0..mesh.positions.len());
                    (mesh, detail)
                };
                let (full, detail) = build(tree);
                let (summer, _) = build(bare);
                assert!(full.positions.len() <= summer.positions.len());
                assert!(full.indices.len() <= summer.indices.len());
                let far = detail.distant(&full).expect("winter canopy");
                for mesh in [&full, &far] {
                    let mut snow = 0;
                    let mut green = 0;
                    for (i, &[r, g, b, _]) in mesh.colors.iter().enumerate() {
                        // Omit the snowy ground around the root flare.
                        if mesh.positions[i][1] < 0.15 * tree.height(at) {
                            continue;
                        }
                        if r > 0.38 && b > 0.40 {
                            assert!(mesh.normals[i][1] > 0.22, "{tree:?} snow underneath");
                            snow += 1;
                        }
                        if r < 0.15 && g > r * 2. && b > r * 1.5 {
                            green += 1;
                        }
                    }
                    assert!(snow > 30, "{tree:?} needs visible snow");
                    assert!(green * 3 > mesh.colors.len(), "{tree:?} lost its needles");
                }
            }
        }
    }
}
