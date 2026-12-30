//! Minnesota tree silhouettes. Each crown grows from the source plot's trunk
//! and shares its reveal group. The forest library instances the same geometry
//! as the direct mesher, including blossom sprays and winter boughs.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::GroveFamily;
use crate::mesh::SurfaceMeshData;
use crate::minnesota;
use crate::minnesota::habitat::{self, Habitat};

mod authored_broadleaf;
mod authored_conifers;
mod bole;
mod canopy_light;
mod crowns;
mod dense_screen;
mod fringe;
mod habit;
mod native_crown;
mod spray;
mod winter;
pub(crate) use fringe::CrownDetail;
use native_crown::NativeCrown;
use winter::Snow;

// Interpolate two independent channels of a stand through the tree plots.
// A rotated lattice keeps bands of young trees from following map rows.
fn stand(x: f32, z: f32) -> [f32; 2] {
    let u = x * 0.067 - z * 0.035;
    let v = x * 0.042 + z * 0.094;
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let smooth = |n: f32| n * n * (3. - 2. * n);
    let (a, b) = (smooth(u - u.floor()), smooth(v - v.floor()));
    let row = |z| {
        let west = super::variation(i, z).offset;
        let east = super::variation(i + 1, z).offset;
        std::array::from_fn::<_, 2, _>(|k| west[k] + (east[k] - west[k]) * a)
    };
    let (north, south) = (row(j), row(j + 1));
    std::array::from_fn(|k| ((north[k] + (south[k] - north[k]) * b) * 1.39).clamp(-1., 1.))
}

/// Neighbor order is west, east, north, south. With open ground on
/// one side the leader reaches into the light, with some natural scatter.
pub(super) fn leader(phase: f32, [w, e, n, s]: [bool; 4]) -> f32 {
    let x = i32::from(w) - i32::from(e);
    let z = i32::from(s) - i32::from(n);
    if (x, z) == (0, 0) {
        return phase;
    }
    let opening = (z as f32).atan2(x as f32);
    opening + (phase - opening).sin() * 0.96
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Tree {
    Spruce,
    SnowSpruce,
    Birch,
    Maple,
    Crabapple,
    Oak,
    WhitePine,
    SnowPine,
    Willow,
    Tamarack,
    AtlasSpruce,
    AtlasCedar,
    AtlasAspen,
    AtlasMaple,
    AtlasElm,
    AtlasOak,
    WinterBirch,
    WinterOak,
    ScreenSpruce,
    ScreenCedar,
    ScreenSnowSpruce,
    ScreenSnowCedar,
    WinterMaple,
    WinterCrabapple,
    WinterWillow,
    WinterTamarack,
    WinterAtlasAspen,
    WinterAtlasMaple,
    WinterAtlasElm,
    WinterAtlasOak,
    SnowAtlasSpruce,
    SnowAtlasCedar,
    BareBirch,
    BareMaple,
    BareCrabapple,
    BareOak,
    BareWillow,
    BareTamarack,
    BareAtlasAspen,
    BareAtlasMaple,
    BareAtlasElm,
    BareAtlasOak,
    FruitingCrabapple,
}

impl Tree {
    // Append new families at the end. This order is the worker wire format.
    pub(super) const ALL: [Self; 43] = [
        Self::Spruce,
        Self::SnowSpruce,
        Self::Birch,
        Self::Maple,
        Self::Crabapple,
        Self::Oak,
        Self::WhitePine,
        Self::SnowPine,
        Self::Willow,
        Self::Tamarack,
        Self::AtlasSpruce,
        Self::AtlasCedar,
        Self::AtlasAspen,
        Self::AtlasMaple,
        Self::AtlasElm,
        Self::AtlasOak,
        Self::WinterBirch,
        Self::WinterOak,
        Self::ScreenSpruce,
        Self::ScreenCedar,
        Self::ScreenSnowSpruce,
        Self::ScreenSnowCedar,
        Self::WinterMaple,
        Self::WinterCrabapple,
        Self::WinterWillow,
        Self::WinterTamarack,
        Self::WinterAtlasAspen,
        Self::WinterAtlasMaple,
        Self::WinterAtlasElm,
        Self::WinterAtlasOak,
        Self::SnowAtlasSpruce,
        Self::SnowAtlasCedar,
        Self::BareBirch,
        Self::BareMaple,
        Self::BareCrabapple,
        Self::BareOak,
        Self::BareWillow,
        Self::BareTamarack,
        Self::BareAtlasAspen,
        Self::BareAtlasMaple,
        Self::BareAtlasElm,
        Self::BareAtlasOak,
        Self::FruitingCrabapple,
    ];

    pub(super) fn at(map: &str, at: [i32; 2], native: GroveFamily) -> Self {
        Self::at_ground(map, at, native, None)
    }
    pub(super) fn at_ground(
        map: &str,
        [x, z]: [i32; 2],
        native: GroveFamily,
        ground: Option<bool>,
    ) -> Self {
        // Paint small stands rather than alternating species in a checkerboard.
        // An independent seed breaks the edge of each stand.
        let point = [x as f32 + 1., z as f32 + 1.];
        let area = Habitat::at(map, point);
        let [left, top] = habitat::origin(map);
        let [_, stand] = stand(point[0] + left, point[1] + top);
        let seed = super::variation((x + left as i32) ^ 179, (z + top as i32) ^ 43).offset[0];
        let mix = stand * 0.67 + seed * 0.33;
        // Species is chosen from the clear habitat ONCE. The snow flag is
        // a material/leaf-state transform of that exact species, never a
        // second ecological draw. Route 2's actual 2D crowns are oak/maple,
        // selected by the same movement-square hash as the orchard painter.
        let clear = if map == "MnCedarHollow" || (map == "MnTallTaleTrail" && x >= 48) {
            if mix > 0.51 {
                Self::AtlasMaple
            } else if mix < -0.23 {
                Self::WhitePine
            } else {
                Self::AtlasCedar
            }
        } else if map == "MnWillowInlet" {
            if z < 24 && x >= 8 && x < 40 {
                Self::Willow
            } else if mix > 0.29 {
                Self::AtlasElm
            } else {
                Self::WhitePine
            }
        } else if map == "MnRootHollow" {
            if mix > 0.11 { Self::Tamarack } else { Self::AtlasSpruce }
        } else if map == "MnBlueClayHollow" || map == "MnTallTaleTrail" {
            if mix > 0.26 { Self::Birch } else { Self::WhitePine }
        } else if map == "MnR02C00R00" {
            Self::orchard([x,z])
        } else {
            crate::mesh::atlas_groves::pick(map, area, seed, mix)
        };
        if (ground.is_none() && native == GroveFamily::WinterPine)
            || minnesota::snow_at(ground, map, point) >= 0.5
        { clear.winter_form() } else { clear }
    }

    pub(crate) fn orchard([x,z]:[i32;2]) -> Self {
        use crystal_core::northstar::tree_seasons::{orchard,OrchardTree};
        match orchard(x.div_euclid(2),z.div_euclid(2)) {
            OrchardTree::Oak=>Self::Oak, OrchardTree::Maple=>Self::Maple,
        }
    }

    pub(crate) fn winter_form(self) -> Self {
        match self.clear_form() {
            Self::Spruce=>Self::SnowSpruce, Self::WhitePine=>Self::SnowPine,
            Self::Birch=>Self::WinterBirch, Self::Oak=>Self::WinterOak,
            Self::Maple=>Self::WinterMaple, Self::Crabapple=>Self::WinterCrabapple,
            Self::Willow=>Self::WinterWillow, Self::Tamarack=>Self::WinterTamarack,
            Self::AtlasAspen=>Self::WinterAtlasAspen, Self::AtlasMaple=>Self::WinterAtlasMaple,
            Self::AtlasElm=>Self::WinterAtlasElm, Self::AtlasOak=>Self::WinterAtlasOak,
            Self::AtlasSpruce=>Self::SnowAtlasSpruce, Self::AtlasCedar=>Self::SnowAtlasCedar,
            Self::ScreenSpruce=>Self::ScreenSnowSpruce, Self::ScreenCedar=>Self::ScreenSnowCedar,
            _=>self,
        }
    }

    pub(crate) fn clear_form(self) -> Self {
        match self {
            Self::BareBirch => Self::Birch,
            Self::BareMaple => Self::Maple,
            Self::BareCrabapple | Self::FruitingCrabapple => Self::Crabapple,
            Self::BareOak => Self::Oak,
            Self::BareWillow => Self::Willow,
            Self::BareTamarack => Self::Tamarack,
            Self::BareAtlasAspen => Self::AtlasAspen,
            Self::BareAtlasMaple => Self::AtlasMaple,
            Self::BareAtlasElm => Self::AtlasElm,
            Self::BareAtlasOak => Self::AtlasOak,
            Self::SnowSpruce=>Self::Spruce, Self::SnowPine=>Self::WhitePine,
            Self::WinterBirch=>Self::Birch, Self::WinterOak=>Self::Oak,
            Self::WinterMaple=>Self::Maple, Self::WinterCrabapple=>Self::Crabapple,
            Self::WinterWillow=>Self::Willow, Self::WinterTamarack=>Self::Tamarack,
            Self::WinterAtlasAspen=>Self::AtlasAspen, Self::WinterAtlasMaple=>Self::AtlasMaple,
            Self::WinterAtlasElm=>Self::AtlasElm, Self::WinterAtlasOak=>Self::AtlasOak,
            Self::SnowAtlasSpruce=>Self::AtlasSpruce, Self::SnowAtlasCedar=>Self::AtlasCedar,
            Self::ScreenSnowSpruce=>Self::ScreenSpruce, Self::ScreenSnowCedar=>Self::ScreenCedar,
            _=>self,
        }
    }

    pub(super) fn is_deciduous(self) -> bool {
        self.clear_form().leaf().is_some()
    }

    #[cfg(test)]
    fn high_detail_authored_tree(self) -> bool {
        self.is_deciduous()
            || matches!(self.clear_form(), Self::Spruce | Self::WhitePine | Self::AtlasSpruce)
    }

    /// Apply the calendar to a regional planting after resolving snow.
    pub(crate) fn at_stage(self, stage: crystal_render_api::CanopyStage) -> Self {
        use crystal_render_api::CanopyStage;
        if self.is_winter() {
            return self;
        }
        let tree = self.clear_form();
        match stage {
            CanopyStage::Bloom => return tree,
            CanopyStage::Fruit if tree == Self::Crabapple => return Self::FruitingCrabapple,
            CanopyStage::Fruit => return tree,
            CanopyStage::Bare => {}
        }
        match tree {
            Self::Birch => Self::BareBirch,
            Self::Maple => Self::BareMaple,
            Self::Crabapple => Self::BareCrabapple,
            Self::Oak => Self::BareOak,
            Self::Willow => Self::BareWillow,
            Self::Tamarack => Self::BareTamarack,
            Self::AtlasAspen => Self::BareAtlasAspen,
            Self::AtlasMaple => Self::BareAtlasMaple,
            Self::AtlasElm => Self::BareAtlasElm,
            Self::AtlasOak => Self::BareAtlasOak,
            _ => tree,
        }
    }

    /// Snow affects the forest floor as well as the crown.
    pub(crate) fn is_winter(self) -> bool {
        let clear = self.clear_form();
        clear != self && clear.winter_form() == self
    }

    pub(crate) fn height(self, at: [i32; 2]) -> f32 {
        let individual = super::non_ancient_height_factor(at) - 0.5;
        let [age, _] = stand(at[0] as f32, at[1] as f32);
        let age = (individual * 0.91 + 0.045 + age * 0.21).clamp(0., 1.);
        match self.clear_form() {
            Self::Spruce => 5.75 + 3.4 * age,
            Self::Birch => 5.20 + 2.6 * age,
            Self::ScreenSpruce => 3.42 + 0.63 * age,
            Self::ScreenCedar => 3.13 + 0.53 * age,
            Self::Maple => 4.55 + 2.5 * age,
            Self::Crabapple => 3.85 + 1.6 * age,
            Self::Oak => 4.20 + 1.8 * age,
            Self::WhitePine => 5.58 + 2.78 * age,
            Self::Willow => 4.31 + 1.84 * age,
            Self::Tamarack => 5.25 + 2.26 * age,
            // Keep street trees below the roof peaks and broad enough to
            // retain the shape of planted street and prairie trees.
            Self::AtlasSpruce => 4.30 + 1.72 * age,
            Self::AtlasCedar => 4.05 + 1.83 * age,
            Self::AtlasAspen => 4.03 + 2.01 * age,
            Self::AtlasMaple => 3.92 + 1.64 * age,
            Self::AtlasElm => 4.06 + 1.96 * age,
            Self::AtlasOak => 3.91 + 1.33 * age,
            _ => unreachable!("seasonal form already resolved"),
        }
    }

    /// Grow one tree in a plot, returning its branch tips for optional fringe detail.
    pub(crate) fn append(
        self,
        mesh: &mut SurfaceMeshData,
        bounds: [f32; 4],
        base: f32,
        tile: f32,
        at: [i32; 2],
        neighbors: [bool; 4],
    ) -> CrownDetail {
        let [west, east, north, south] = bounds;
        let spacing = (east - west).min(south - north);
        let offset = super::grove_trunk_offset(at, spacing);
        let root = Vec3::new(
            (west + east) * 0.5 + offset.x,
            base,
            (north + south) * 0.5 + offset.y,
        );
        let shape = super::variation(at[0], at[1]);
        let height = tile * self.height(at);
        let heading = leader(shape.northwoods_phase(), neighbors);
        let reach = match self.clear_form() {
            Self::Birch | Self::AtlasAspen | Self::Willow => 0.22,
            Self::Spruce | Self::AtlasSpruce | Self::AtlasCedar => 0.10,
            _ => 0.16,
        };
        let lean = Vec3::new(heading.cos(), 0., -heading.sin())
            * spacing * reach * (0.82 + 0.38 * shape.offset[1]);
        // Winter paint depends on each spray's slope. Subtracting endpoints
        // in world space changes low bits of that slope when a chunk moves.
        // Finish the normals, snow and wind around the trunk before placement.
        let winter = self.is_winter();
        let tree = Canopy {
            root: if winter || self.is_deciduous() { Vec3::ZERO } else { root },
            width: spacing * shape.width * self.spread(height / spacing, neighbors),
            height,
            phase: shape.northwoods_phase(),
            detail: NativeCrown::default(),
        };
        let first = mesh.positions.len();
        let trunk_base = tree.root.y;
        let detail = self.append_tree(mesh, tree, spacing);
        // A cantilever bends most at the tip. All coincident branch and
        // leaf vertices receive the same flex, including prototype seams.
        let stiffness = match self.clear_form() {
            Self::Willow | Self::Birch => 0.047,
            Self::ScreenSpruce | Self::ScreenCedar => 0.026,
            Self::WhitePine | Self::Spruce | Self::Oak => 0.023,
            _ => 0.036,
        };
        for ((position, normal), uv) in mesh.positions[first..]
            .iter_mut()
            .zip(&mut mesh.normals[first..])
            .zip(&mut mesh.uvs[first..])
        {
            let t = ((position[1] - trunk_base) / height.max(0.001)).clamp(0., 1.);
            // Authored leaf tags also carry the free tip's local movement.
            if uv[0] == 0. {
                uv[0] = crate::north_light::CROWN_UV;
            }
            uv[1] = height * stiffness * t * t;
            // Bend around the real rooted bole. Transform normals with the
            // inverse transpose of the bend, including the distant leaves.
            let rise = ((position[1] - trunk_base) / height.max(0.001) - 0.16).max(0.);
            let slope = lean * (2. * rise / height.max(0.001));
            let n = Vec3::from_array(*normal);
            *normal = (n - Vec3::Y * slope.dot(n)).normalize_or_zero().to_array();
            *position = (Vec3::from_array(*position) + lean * rise * rise).to_array();
            if winter || self.is_deciduous() {
                *position = (Vec3::from_array(*position) + root).to_array();
            }
        }
        detail
    }

    fn append_tree(
        self,
        mesh: &mut SurfaceMeshData,
        mut tree: Canopy,
        spacing: f32,
    ) -> CrownDetail {
        let root = tree.root;
        if let Some(detail) = authored_broadleaf::append(mesh, &tree, self) {
            return detail;
        }
        tree.roots(mesh, self, spacing);
        let first = mesh.positions.len();
        if let Some(detail) = authored_conifers::append(mesh, &tree, self) {
            return detail;
        }
        if crate::mesh::atlas_groves::append(mesh, self, root, tree.width, tree.height, tree.phase)
        {
            let detail=tree.fringe(mesh, first, self);
            if self.is_winter() {
                for i in first..mesh.positions.len() {
                    let p=Vec3::from_array(mesh.positions[i])-root;
                    let n=Vec3::from_array(mesh.normals[i]);
                    let c=&mut mesh.colors[i];
                    if p.y>tree.height*0.12 && n.y>0.18 && c[1]>c[0]&&c[1]>c[2] {
                        let f=((n.y-0.18)*1.7).min(0.9);
                        for (v,snow) in c[..3].iter_mut().zip([0.83,0.92,1.]) {
                            *v=*v*(1.-f)+snow*f;
                        }
                    }
                }
            }
            return detail;
        }
        self.append_native(mesh, &mut tree);
        CrownDetail::Native(tree.detail)
    }

    fn append_native(self, mesh: &mut SurfaceMeshData, tree: &mut Canopy) {
        let root = tree.root;
        match self {
            Self::ScreenSpruce
            | Self::ScreenSnowSpruce
            | Self::ScreenCedar
            | Self::ScreenSnowCedar
            | Self::AtlasCedar
            | Self::SnowAtlasCedar
            | Self::SnowAtlasSpruce => {
                let cedar = matches!(self.clear_form(), Self::ScreenCedar | Self::AtlasCedar);
                return tree.dense_screen(mesh, cedar, self.is_winter());
            }
            Self::WhitePine | Self::SnowPine => {
                return tree.white_pine(mesh, self == Self::SnowPine);
            }
            _ => {}
        }
        if !matches!(self, Self::Spruce | Self::SnowSpruce | Self::AtlasSpruce) {
            unreachable!("all other trees have their own canopy");
        }
        branch(
            mesh,
            root,
            root + Vec3::Y * tree.height * 0.92,
            tree.width * 0.097,
            Vec3::new(0.245, 0.122, 0.051),
        );
        tree.spruce(mesh, self == Self::SnowSpruce);
    }
}

struct Canopy {
    root: Vec3,
    width: f32,
    height: f32,
    phase: f32,
    detail: NativeCrown,
}

fn radial(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(s, 0., c)
}

fn vertex(mesh: &mut SurfaceMeshData, p: Vec3, normal: Vec3, color: Vec3) {
    mesh.positions.push(p.to_array());
    mesh.normals.push(normal.to_array());
    mesh.colors.push(color.min(Vec3::ONE).extend(1.).to_array());
    mesh.uvs.push([0., 0.]);
}

fn join(mesh: &mut SurfaceMeshData, start: u32, sides: u32) {
    for i in 0..sides {
        let a = start + i;
        let b = start + (i + 1) % sides;
        mesh.indices
            .extend([a, b, a + sides, b, b + sides, a + sides]);
    }
}

// The first and last vertices are the poles of a closed run of rings.
fn caps(mesh: &mut SurfaceMeshData, first: u32, last: u32, sides: u32) {
    for i in 0..sides {
        let next = (i + 1) % sides;
        mesh.indices.extend([
            first,
            first + 1 + next,
            first + 1 + i,
            last,
            last - sides + i,
            last - sides + next,
        ]);
    }
}

fn branch(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, radius: f32, bark: Vec3) {
    let axis = (b - a).normalize();
    let side = axis.cross(Vec3::X).normalize();
    let across = side.cross(axis);
    let sides = if a.x == b.x && a.z == b.z { 8 } else { 6 };
    for (t, width) in [(0., 1.40), (0.15, 0.91), (0.5, 0.68), (1., 0.23)] {
        let start = mesh.positions.len() as u32;
        for i in 0..sides {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            let n = side * s + across * c;
            let p = a.lerp(b, t) + n * (radius * width);
            vertex(mesh, p, n, bark * (0.69 + 0.12 * s + 0.14 * c));
        }
        if t > 0. {
            join(mesh, start - sides, sides);
        }
    }
}

struct Bough {
    center: Vec3,
    radius: Vec3,
    tilt: Vec3,
    phase: f32,
    pigment: Vec3,
}

impl Bough {
    // The shoulder rings follow a rounded volume. Keep the same three
    // courses and poles so the distant crown uses the original vertices.
    fn append(&self, mesh: &mut SurfaceMeshData, snow: Option<Snow>) {
        const SIDES: u32 = 8;
        let first = mesh.positions.len() as u32;
        vertex(
            mesh,
            self.center - Vec3::Y * self.radius.y,
            Vec3::NEG_Y,
            self.pigment * Vec3::new(0.48, 0.53, 0.62),
        );
        for (height, width) in [(-0.64, 0.76), (0.03, 1.), (0.65, 0.76)] {
            let start = mesh.positions.len() as u32;
            for i in 0..SIDES {
                let angle = self.phase + TAU * i as f32 / SIDES as f32 + height * 0.42;
                let d = radial(angle);
                let fold = (angle * 3. + self.phase + height).sin() * 0.125
                    + (angle * 5. - height).cos() * 0.058;
                let y = height - fold * 0.39 - self.tilt.dot(d) * width;
                let at = self.center + (d * width * (1. + fold) + Vec3::Y * y) * self.radius;
                let normal = ((d * width + Vec3::Y * (height + fold * 0.32) + self.tilt * height)
                    / self.radius)
                    .normalize();
                // Paint only the shelter below each tuft. The daylight
                // shader supplies the direction and the actual sun angle.
                let light = (0.50 + height * 0.45 + fold * 0.66).clamp(0., 1.);
                let leaf = self.pigment * (0.51 + light * 0.62)
                    + Vec3::new(0.042, 0.028, 0.008) * light * light;
                let color = if let Some(snow) = snow {
                    snow.paint(leaf, normal, (height + fold).max(0.))
                } else {
                    leaf
                };
                vertex(mesh, at, normal, color);
            }
            if start > first + 1 {
                join(mesh, start - SIDES, SIDES);
            }
        }
        let top = mesh.positions.len() as u32;
        let sun = if let Some(snow) = snow {
            snow.paint(self.pigment, Vec3::Y, 1.)
        } else {
            self.pigment * 1.14
        };
        vertex(mesh, self.center + Vec3::Y * self.radius.y, Vec3::Y, sun);
        caps(mesh, first, top, SIDES);
    }
}

#[cfg(test)]
mod tests {
    use super::{GroveFamily, SurfaceMeshData, Tree};
    use crate::foliage;
    use crate::mesh::TerrainMeshData;
    use bevy::prelude::Vec3;

    #[test]
    fn live_woodland_canopy_does_not_remain_snowy_during_thaw() {
        for map in ["MnWinona", "MnEly", "MnR12C00R00"] {
            for x in [2, 12, 36] {
                let warm = Tree::at_ground(map, [x, 16], GroveFamily::WinterPine, Some(false));
                let cold = Tree::at_ground(map, [x, 16], GroveFamily::JohtoPine, Some(true));
                assert!(!warm.is_winter());
                assert!(cold.is_winter());
            }
        }
    }
    #[test]
    fn every_clear_tree_has_the_same_species_in_snow_and_thaw() {
        for tree in Tree::ALL {
            let warm=tree.clear_form();
            let cold=warm.winter_form();
            assert!(!warm.is_winter());
            assert!(cold.is_winter());
            assert_eq!(cold.clear_form(),warm);
            assert_eq!(cold.is_deciduous(),warm.is_deciduous());
            assert_eq!(cold.height([4,6]),warm.height([4,6]));
        }
        let mut hardwood=0;let mut conifer=0;
        for map in ["MnR01C00R00","MnR02C00R00","MnR03C00R00","MnR12C00R00",
            "MnMankato","MnDuluth","MnLayeredFen","MnEly"] {
            for x in (0..128).step_by(2) {
                for z in (0..96).step_by(2) {
                    let warm=Tree::at_ground(map,[x,z],GroveFamily::JohtoPine,Some(false));
                    let cold=Tree::at_ground(map,[x,z],GroveFamily::WinterPine,Some(true));
                    assert_eq!(cold,warm.winter_form(),"{map} {x},{z}");
                    assert_eq!(cold.clear_form(),warm);
                    assert_eq!(cold.is_deciduous(),warm.is_deciduous());
                    if map=="MnR02C00R00" {assert!(matches!(warm,Tree::Oak|Tree::Maple));}
                    hardwood+=usize::from(warm.is_deciduous());
                    conifer+=usize::from(!warm.is_deciduous());
                }
            }
        }
        assert!(hardwood>300&&conifer>300);
    }

    #[test]
    fn stands_follow_climate_only_in_minnesota_exteriors() {
        let native = GroveFamily::JohtoPine;
        let mut spring = false;
        let mut prairie = false;
        let mut shore = false;
        for x in 0..48 {
            let at = [x * 2, 12];
            let pick = |map| Tree::at(map, at, native);
            assert_eq!(native.regional("NewBarkTown", at), native);
            assert_eq!(native.regional("MnWinonaGym", at), native);
            assert!(pick("MnEly").is_winter());
            spring |= pick("MnWinona") == Tree::Crabapple;
            prairie |= pick("MnR02C00R00") == Tree::Oak;
            shore |= pick("MnR11C00R03") == Tree::Spruce;
        }
        assert!(spring && prairie && shore);
    }

    #[test]
    fn stands_change_with_the_authored_habitat_and_keep_worker_ids() {
        for (map, expected) in [
            ("MnR03C00R00", Tree::Willow),
            ("MnR11C00R03", Tree::WhitePine),
            ("MnLayeredFen", Tree::Tamarack),
            ("MnR12C00R00", Tree::WhitePine),
        ] {
            let mut count = 0;
            for x in (0..64).step_by(2) {
                for z in (0..48).step_by(2) {
                    let tree = Tree::at(map, [x, z], GroveFamily::JohtoPine);
                    count += usize::from(tree.clear_form() == expected);
                    if map=="MnR12C00R00" {
                        assert_eq!(tree.is_winter(),crate::minnesota::snow_cover(map,[x as f32+1.,z as f32+1.])>=0.5);
                    }
                }
            }
            assert!(count > 96, "{map} lost its {expected:?} stands");
        }
        let legacy = [
            Tree::Spruce,
            Tree::SnowSpruce,
            Tree::Birch,
            Tree::Maple,
            Tree::Crabapple,
            Tree::Oak,
        ];
        for (ordinal, tree) in legacy.into_iter().enumerate() {
            assert_eq!(
                GroveFamily::Minnesota { tree, kanto: false }.code(),
                5 + ordinal as u8 * 2
            );
        }
        let tree = |map, at| Tree::at(map, at, GroveFamily::JohtoPine);
        assert_eq!(tree("MnBoundarySafariC00R00", [14, 66]), Tree::Spruce);
        assert!(matches!(
            tree("MnR19C00R01", [48, 4]),
            Tree::Oak | Tree::Crabapple
        ));
    }

    #[test]
    fn campaign_plots_use_atlas_canopies_and_keep_the_snow_line() {
        // Probe the regional recipe used by both the direct and instanced
        // meshers. These coordinates sample the landscape, never add trees.
        let check = |map: &str| {
            let mut clear = 0;
            let mut atlas = 0;
            for x in (0..128).step_by(2) {
                for z in (0..96).step_by(2) {
                    let plot = [x, z];
                    let family = GroveFamily::JohtoPine.regional(map, plot);
                    let GroveFamily::Minnesota { tree, .. } = family else {
                        panic!("{map} did not receive a regional canopy");
                    };
                    let point = [x as f32 + 1., z as f32 + 1.];
                    let snowy = crate::minnesota::snow_cover(map, point) >= 0.5;
                    assert_eq!(
                        tree.is_winter(),
                        snowy,
                        "{map} {plot:?}"
                    );
                    clear += usize::from(!snowy);
                    if !snowy { atlas += usize::from(matches!(
                        tree,
                        Tree::AtlasSpruce
                            | Tree::AtlasCedar
                            | Tree::AtlasAspen
                            | Tree::AtlasMaple
                            | Tree::AtlasElm
                            | Tree::AtlasOak
                    ) || (map=="MnR02C00R00" && matches!(tree,Tree::Oak|Tree::Maple))); }
                }
            }
            if clear > 0 {
                assert!(
                    atlas * 2 >= clear,
                    "{map} used Atlas trees on {atlas}/{clear} clear plots"
                );
            }
        };
        for route in 1..=20 {
            check(&format!("MnR{route:02}C00R00"));
        }
        for column in 0..2 {
            for row in 0..3 {
                check(&format!("MnBoundarySafariC0{column}R0{row}"));
            }
        }
        for map in [
            "MnBemidji",
            "MnBemidjiNorthwoods",
            "MnBoundaryWaters",
            "MnBrainerd",
            "MnDetroitLakes",
            "MnDetroitLakesApproach",
            "MnDevilsKettle",
            "MnDuluth",
            "MnEly",
            "MnElyShorePass",
            "MnFieldMargin",
            "MnFormerShores",
            "MnGrandMarais",
            "MnGrandRapids",
            "MnInternationalFalls",
            "MnLakeItasca",
            "MnLayeredFen",
            "MnLeechLake",
            "MnMankato",
            "MnMaraisCedarApproach",
            "MnMilleLacs",
            "MnMinneapolis",
            "MnMississippiConfluenceC00R00",
            "MnMississippiLowerWoodsC00R00",
            "MnMississippiUpstreamWoodsC00R00",
            "MnMississippiWinonaMouth",
            "MnMoorhead",
            "MnPreservePineEntry",
            "MnR08C00R01",
            "MnR19C00R01",
            "MnR20C01R00",
            "MnRainyRiverIcefields",
            "MnRochester",
            "MnStCloud",
            "MnStPaul",
            "MnStaplesRailJunction",
            "MnStateFairgrounds",
            "MnTallTaleTrail",
            "MnWinona",
        ] {
            check(map);
        }
    }

    #[test]
    fn worker_preserves_species_and_source_terraces() {
        for code in 0..5 {
            assert_eq!(
                GroveFamily::from_code(code).expect("legacy family").code(),
                code
            );
        }
        for tree in Tree::ALL {
            for kanto in [true, false] {
                let family = GroveFamily::Minnesota { tree, kanto };
                assert_eq!(GroveFamily::from_code(family.code()), Some(family));
            }
        }
        assert_eq!(GroveFamily::from_code(u8::MAX), None);
    }

    #[test]
    fn every_regional_tree_has_a_distant_crown() {
        for tree in Tree::ALL {
            let mut mesh = TerrainMeshData::default();
            let detail = foliage::append_family_canopy(
                &mut mesh,
                [-1., 1., -1., 1.],
                7.,
                1.,
                [4, 6],
                [false; 4],
                GroveFamily::Minnesota { tree, kanto: true },
            );
            assert!(detail.distant(&mesh.solid).is_some(), "{tree:?}");
        }
    }

    #[test]
    fn crown_flex_is_scaled_and_rooted_on_each_planted_terrace() {
        for tree in Tree::ALL {
            let mut mesh = SurfaceMeshData::default();
            tree.append(&mut mesh, [-1., 1., -1., 1.], 7., 1., [4, 6], [false; 4]);
            let mut maximum = 0.0_f32;
            for (v, uv) in mesh.positions.iter().zip(&mesh.uvs) {
                assert!((uv[0] - crate::north_light::CROWN_UV).abs() < 0.5);
                if v[1] <= 7. {
                    assert_eq!(uv[1], 0.);
                }
                maximum = maximum.max(uv[1]);
            }
            assert!((0.05..0.48).contains(&maximum), "{tree:?}: {maximum}");
        }
    }

    #[test]
    fn crowns_are_full_with_trunks_inside_the_blocked_square() {
        for tree in Tree::ALL {
            for at in [[0, 0], [42, 16], [-6, 32]] {
                let mut mesh = SurfaceMeshData::default();
                tree.append(&mut mesh, [-1., 1., -1., 1.], 0., 1., at, [false; 4]);
                // The close tree retains the fine tips and bark. Each distant
                // prototype uses the permanent branches and its outer contour.
                let budget = if tree.high_detail_authored_tree() {
                    9000
                } else {
                    3000
                };
                assert!(mesh.positions.len() < budget);
                assert_eq!(mesh.colors.len(), mesh.positions.len());
                assert!(
                    mesh.normals
                        .iter()
                        .all(|&n| Vec3::from_array(n).is_normalized())
                );
                let mut low = Vec3::splat(f32::INFINITY);
                let mut high = Vec3::splat(f32::NEG_INFINITY);
                for &p in &mesh.positions {
                    let p = Vec3::from_array(p);
                    assert!(p.is_finite() && p.y >= 0.);
                    if p.y == 0. {
                        assert!(p.abs().max_element() < 1.);
                    }
                    low = low.min(p);
                    high = high.max(p);
                }
                let size = high - low;
                if matches!(tree,Tree::ScreenSpruce|Tree::ScreenCedar|Tree::ScreenSnowSpruce|Tree::ScreenSnowCedar) {
                    // The exact north gate windbreak is intentionally lower
                    // than the old tall orchard family, while staying dense.
                    assert!(size.x>1.30 && size.z>1.30 && size.y>2.8 && size.y<4.15,"{tree:?} {size:?}");
                } else {
                    assert!(size.x > 1.65 && size.z > 1.65, "{tree:?} {size:?}");
                    assert!(size.y > 3.7 && size.y < 10.);
                }
            }
        }
    }

    #[test]
    fn winona_blossoms_and_kettle_pines_have_distinct_visible_profiles() {
        let crown = |map, at, expected| {
            let family = GroveFamily::JohtoPine.regional(map, at);
            assert_eq!(
                family,
                GroveFamily::Minnesota {
                    tree: expected,
                    kanto: false
                }
            );
            let mut mesh = TerrainMeshData::default();
            foliage::append_family_canopy(
                &mut mesh,
                [-1., 1., -1., 1.],
                0.,
                1.,
                at,
                [false; 4],
                family,
            );
            let mesh = mesh.solid;
            assert_eq!(mesh.cutaway_ranges.len(), 1);
            assert_eq!(mesh.cutaway_ranges[0], 0..mesh.positions.len());
            let root = foliage::grove_trunk_offset(at, 2.);
            let mut low = 0.0_f32;
            let mut high = 0.0_f32;
            for &[x, y, z] in &mesh.positions {
                let radius = (x - root.x).hypot(z - root.y);
                if y < expected.height(at) * 0.32 {
                    low = low.max(radius);
                }
                if y > expected.height(at) * 0.8 {
                    high = high.max(radius);
                }
            }
            let pink = mesh
                .colors
                .iter()
                .filter(|c| c[0] > 0.83 && c[1] < 0.82 && c[2] > 0.20)
                .count();
            (low, high, pink)
        };
        let (_, _, flowers) = crown("MnWinona", [28, 28], Tree::Crabapple);
        assert!(
            flowers > 80,
            "the blossoms should show against their leaves"
        );
        let (low, high, _) = crown("MnDevilsKettle", [50, 20], Tree::Spruce);
        assert!(
            low > 1. && low > 1.5 * high,
            "spruce should taper from low whorls"
        );
        let (low, high, _) = crown("MnDevilsKettle", [48, 20], Tree::WhitePine);
        assert!(
            low < 0.4 && high > 0.8,
            "white pine should have an open trunk"
        );
    }

    #[test]
    fn rooted_crowns_keep_their_footprint_and_detail_when_a_chunk_moves() {
        for tree in Tree::ALL {
            for at in [[0, 0], [-27, 6], [41, 15]] {
                let mut near = SurfaceMeshData::default();
                let mut far = SurfaceMeshData::default();
                tree.append(&mut near, [0., 16., 0., 16.], 0., 8., at, [false; 4]);
                let delta = Vec3::new(-32., 7., 16.);
                tree.append(&mut far, [-32., -16., 16., 32.], 7., 8., at, [false; 4]);
                assert_eq!(near.indices, far.indices);
                assert_eq!(near.colors, far.colors);
                if tree.is_winter() {
                    assert_eq!(near.normals, far.normals);
                    assert_eq!(near.uvs, far.uvs);
                }
                assert_eq!(near.positions.len(), far.positions.len());
                assert!(
                    near.indices.len()
                        <= if tree.high_detail_authored_tree() {
                            8200 * 3
                        } else {
                            5200 * 3
                        },
                    "{tree:?} exceeded its triangle budget"
                );
                let offset = foliage::grove_trunk_offset(at, 16.);
                let mut contacts = 0;
                for (&p, &q) in near.positions.iter().zip(&far.positions) {
                    let moved = Vec3::from_array(p) + delta;
                    assert!(
                        moved.abs_diff_eq(Vec3::from_array(q), 0.00004),
                        "{tree:?} at {at:?}"
                    );
                    if p[1] == 0. {
                        let radius = (p[0] - 8. - offset.x).hypot(p[2] - 8. - offset.y);
                        assert!(
                            radius < 16. * 0.175,
                            "roots must leave the crown room to turn"
                        );
                        contacts += 1;
                    }
                }
                assert!(
                    contacts >= 20,
                    "{tree:?} should meet the ground around the whole trunk"
                );
                for face in near.indices.as_chunks::<3>().0 {
                    let [a, b, c] = face.map(|i| Vec3::from_array(near.positions[i as usize]));
                    assert!(
                        (b - a).cross(c - a).length_squared() > 0.,
                        "{tree:?} has a flat triangle"
                    );
                }
            }
        }
    }
}
