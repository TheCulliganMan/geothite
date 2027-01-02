//! Keep one resting shape from leaf-out to snowfall. A free-standing tree
//! gets room for long side branches. In a stand, the crown follows the light
//! above its neighbors and the shorter trees keep their juvenile spread.

use bevy::prelude::{Quat, Vec3};

use super::{Canopy, Tree};
use crate::foliage::calendar::Leaf;

impl Tree {
    // A row beside a street can have two neighbours as well. Only close up
    // the canopy where the stand extends along both axes of the source map.
    fn closure(self, [west, east, north, south]: [bool; 4]) -> f32 {
        if matches!(self.clear_form(), Self::ScreenSpruce | Self::ScreenCedar)
            || !(west || east)
            || !(north || south)
        {
            return 0.;
        }
        match (west && east, north && south) {
            (true, true) => 1.,
            (false, false) => 0.4,
            _ => 0.75,
        }
    }

    /// Keep pockets of ground cover in the shelter of adjoining trees.
    /// Use a separate field from the one choosing species and leader height.
    pub(crate) fn sheltered(self, [x, z]: [i32; 2], neighbors: [bool; 4]) -> bool {
        let closure = self.closure(neighbors);
        closure > 0. && super::stand(x as f32 + 83., z as f32 - 57.)[0] > 0.46 - closure
    }

    /// Relative crown spread for a planting. Aspect is height divided by
    /// trunk spacing, including any scale on a compact source drawing.
    pub(crate) fn spread(self, aspect: f32, neighbors: [bool; 4]) -> f32 {
        let closure = self.closure(neighbors);
        let Some(leaf) = self.clear_form().leaf() else {
            return 1. + closure * 0.15;
        };
        let (mature, pressure): (f32, f32) = match leaf {
            Leaf::Birch => (6.45, 0.033),
            Leaf::Maple => (5.22, 0.054),
            Leaf::Oak => (4.86, 0.057),
            Leaf::Aspen => (5.56, 0.031),
            Leaf::Elm => (5.42, 0.052),
            Leaf::Crabapple => (4.48, 0.046),
            Leaf::Willow => (4.93, 0.042),
            Leaf::Tamarack => (6.26, 0.024),
        };
        let adjacent = neighbors.iter().filter(|&&occupied| occupied).count();
        let room = 1. - pressure * adjacent as f32;
        let growth = (2. * aspect / mature).powf(0.71).clamp(0.68, 1.03);
        // Keep the age gradient. Interlock the tips above the sheltered
        // ground, while retaining the narrower outline at exposed edges.
        (room * growth).max(0.59) * (1. + closure * 0.18)
    }
}

/// All layers of a prototype use the same bend. Raise one scaffold branch
/// and drop the opposite side without stretching the trunk or moving the tip.
pub(super) struct Habit {
    scale: Vec3,
    slope: Vec3,
    lift: f32,
    height: f32,
    twist: f32,
    phase: f32,
}

impl Habit {
    pub(super) fn new(tree: &Canopy, natural_height: f32) -> Self {
        let phase = tree.phase;
        let skew = (phase * 1.239).sin() * 0.065;
        let half = tree.width * 0.5;
        Self {
            scale: Vec3::new(
                half * (0.935 + skew),
                tree.height / natural_height,
                half * (0.935 - skew),
            ),
            slope: Vec3::new((phase * 3.161).sin() * 0.68, 0., (phase * 1.321).cos() * -0.57),
            lift: (phase * 2.236).sin() * 0.234,
            height: tree.height,
            twist: (phase * 1.53).sin() * 0.43,
            phase,
        }
    }

    /// Conifer meshes use a one-unit leader and a wider reference spread.
    /// Fit the same arch to both meshes, with less droop on the stiff arms.
    /// The wider axis stays within the original 0.71 root allowance.
    pub(super) fn conifer(tree: &Canopy) -> Self {
        let mut habit = Self::new(tree, 1.);
        habit.scale.x *= 1.42;
        habit.scale.z *= 1.42;
        habit.slope *= 0.53;
        habit.lift *= 0.81;
        habit.twist *= 0.74;
        habit
    }

    pub(super) fn shape(&self, point: Vec3, normal: Vec3) -> (Vec3, Vec3) {
        let mut p = point * self.scale;
        let mut n = normal / self.scale;
        let t = p.y / self.height;
        let arc = t * (1. - t);
        let rise = self.slope.dot(p) + self.lift * self.height;
        p.y += rise * arc;

        // Inverse transpose of the arch, followed by the actual rotation
        // of this horizontal slice. Keep bark and twig normals continuous.
        n.y /= 1. + (1. - 2. * t) * rise / self.height;
        n -= self.slope * (arc * n.y);
        let h = p.y / self.height;
        let turn = Quat::from_rotation_y(self.phase + self.twist * h * h);
        p = turn * p;
        n = turn * n;
        let tangent = Vec3::Y.cross(p) * (2. * self.twist * h / self.height);
        n.y -= n.dot(tangent);
        (p, n.normalize())
    }
}
