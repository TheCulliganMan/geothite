//! Sheltered northern lakes. Follow the dry/wet seam with washed gravel,
//! peat and intermittent bedrock instead of a line of individual boulders.
//! The outline stays within the first half-step of confirmed open water.

use bevy::math::{IVec2, Vec2, Vec3};

use super::{Edge, granite};
use crate::mesh::new_bark::{ledge_finish, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData, append_quad_colors};
use crate::minnesota::{self, habitat::Habitat};

pub(super) fn northern(map: &str) -> bool {
    matches!(
        minnesota::chunk(map).unwrap_or(map),
        "MnBoundaryWaters" | "MnRainyRiverIcefields" | "MnR08" | "MnR12" | "MnR13"
            | "MnR20" | "MnLayeredFen" | "MnRootHollow" | "MnBlueClayHollow" | "MnWillowInlet"
    )
}

struct Profile {
    points: [Vec3; 4],
    color: [Vec3; 4],
}

impl Profile {
    fn join(&self, mesh: &mut SurfaceMeshData, other: &Self) {
        for i in 0..3 {
            let p = [self.points[i], self.points[i + 1], other.points[i + 1], other.points[i]];
            let colors = [self.color[i], self.color[i + 1], other.color[i + 1], other.color[i]];
            let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
            append_quad_colors(
                mesh,
                p.map(|v| v.to_array()),
                normal.to_array(),
                [[0.; 2]; 4],
                colors.map(|c| c.extend(1.).to_array()),
            );
        }
    }
}

fn noise(p: Vec2) -> f32 {
    meadow_noise(p.x, p.y) + 0.5
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    chart: [f32; 2],
    area: Habitat,
    snow: bool,
    grid: &GridGeometry,
    origin: IVec2,
) {
    // Use the true common vertex for both ends of an edge. The broad
    // curves continue through adjacent tiles and do not slide with the camera.
    let outward = Vec2::new(edge.out.x / grid.tile_width, edge.out.z / grid.tile_height);
    let tangent = Vec2::new(outward.y, -outward.x);
    let center = Vec2::from_array(chart) + Vec2::splat(0.5) + outward * 0.5;
    let marsh = matches!(area, Habitat::Fen | Habitat::Bottomland | Habitat::Tamarack);
    let exposed = match area {
        Habitat::Granite => 0.7,
        Habitat::Pine => 0.53,
        Habitat::Tamarack => 0.38,
        _ if marsh => 0.18,
        _ => 0.44,
    };
    let vein = |p: Vec2| Vec2::new(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    let seam = |p| noise(vein(p) * Vec2::new(0.106, 0.329));
    let frost = Vec3::new(0.786, 0.888, 0.96);
    let profile = |t: f32| {
        let p = center + tangent * t;
        let wash = noise(p * 0.22 + Vec2::new(12., -5.));
        let grit = noise(vein(p) * 1.13);
        let layers = seam(p);
        let cover = (0.94 - exposed + 0.69 * (wash - 0.5)).clamp(0., 0.94);
        let peat = if marsh { Vec3::new(0.173, 0.161, 0.061) } else { Vec3::new(0.155, 0.225, 0.097) };
        let mineral = granite(area, 0.21 + 0.62 * layers);
        let top = if snow { frost } else { mineral.lerp(peat, cover) };
        let silt = mineral.lerp(Vec3::new(0.42, 0.31, 0.17), 0.19 + 0.43 * wash);
        let wet = silt * 0.46 + Vec3::new(0.003, 0.017, 0.033);
        let width = 0.15 + 0.61 * wash * wash + 0.13 * grit + 0.075 * layers;
        let hummock = edge.lip + 0.027 + wash * 0.048 + layers * 0.054;
        Profile {
            points: [
                edge.point(t, -0.09 - 0.24 * wash, edge.lip - 0.047),
                edge.point(t, width * 0.16, hummock),
                edge.point(t, width * (0.48 + 0.22 * grit), 0.019 + grit * 0.016),
                edge.point(t, width, -0.055),
            ],
            color: [top * 0.74, top, if snow { frost * 0.72 } else { silt }, wet],
        }
    };

    let first = mesh.positions.len();
    let middle = profile(0.);
    profile(-0.5).join(mesh, &middle);
    middle.join(mesh, &profile(0.5));

    // Glacial abrasion leaves long low slabs with a steeper broken end.
    // Cluster them where the grain outcrops and leave the quiet coves open.
    let chip = noise(center + Vec2::new(71., -13.));
    let stain = noise(center * 1.41 - Vec2::new(26., 18.));
    let rock = (seam(center) * 0.93 + exposed - 0.55).clamp(0., 1.);
    if rock + chip * 0.29 > 0.55 {
        let mineral = granite(area, 0.095 + 0.61 * stain);
        let lichen = Vec3::new(0.208, 0.25, 0.122);
        let top = if snow { frost } else { mineral.lerp(lichen, chip * 0.42) * 1.22 };
        edge.stone(
            mesh,
            [(stain - 0.5) * 0.57, 0.08 + 0.19 * chip],
            [0.23 + 0.88 * rock, 0.21 + 0.41 * rock],
            edge.lip + 0.053 + 0.27 * rock * stain + 0.109 * chip,
            stain,
            [mineral, top],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }

    let shelter = noise(0.18 * center + Vec2::new(-29., 18.));
    if shelter + chip * 0.35 - rock * 0.45 > if marsh { 0.56 } else { 0.72 } {
        let unit = grid.tile_width.min(grid.tile_height);
        let width = (0.23 + chip * 0.16) * unit;
        let height = (0.46 + 0.66 * stain) * unit;
        crate::understory::append_native_sedge(
            mesh,
            edge.point((chip - 0.5) * 0.48, 0.12, -0.057),
            Vec3::new(width, height, width),
            stain * std::f32::consts::TAU,
            snow,
        );
    }
}
