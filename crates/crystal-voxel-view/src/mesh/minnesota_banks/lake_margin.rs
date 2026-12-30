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
        "MnBoundaryWaters" | "MnBoundarySafari" | "MnLakeItasca" | "MnRainyRiverIcefields"
            | "MnR08" | "MnR12" | "MnR13"
            | "MnR17" | "MnR20" | "MnLayeredFen" | "MnRootHollow" | "MnBlueClayHollow"
            | "MnWillowInlet"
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

// Trace a wet, continuous scallop under the larger spring rocks. The
// upper corners are roundest at the water, with longer ribs where the
// grain runs into the pool. Leave the first swim center clear on all sides.
pub(super) fn spring(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    cell: IVec2,
    corner: impl Fn(f32) -> f32,
    snow: bool,
) {
    let outward = Vec2::new(edge.out.x, edge.out.z).normalize_or_zero();
    let tangent = Vec2::new(outward.y, -outward.x);
    let center = cell.as_vec2() + Vec2::splat(0.5) + outward * 0.5;
    let section = |t: f32| {
        let p = center + t * tangent;
        let seam = noise(Vec2::new(0.21 * p.x + 0.13 * p.y, 0.27 * p.y - 0.11 * p.x));
        let joint = noise(p * 0.69 + Vec2::new(23., 17.));
        let depth = (0.105 + 0.93 * seam * seam + 0.51 * corner(t) + 0.12 * joint).min(0.96);
        let top = edge.lip + depth * (0.095 + 0.12 * joint);
        let mineral = granite(Habitat::Superior, seam * 0.58 + 0.18);
        let crown = if snow {
            Vec3::new(0.72, 0.829, 0.89)
        } else {
            mineral.lerp(Vec3::new(0.165, 0.224, 0.078), joint * 0.52) * 1.28
        };
        Profile {
            points: [
                edge.point(t, -0.25 - 0.37 * joint, edge.lip - 0.057),
                edge.point(t, depth * (0.13 + 0.22 * joint), top),
                edge.point(t, depth * (0.47 + 0.35 * seam), top * 0.34),
                edge.point(t, depth, -0.12),
            ],
            color: [crown * 0.69, crown, mineral, mineral * 0.32],
        }
    };
    let mid = section(0.);
    section(-0.5).join(mesh, &mid);
    mid.join(mesh, &section(0.5));
}

/// Basalt on the last dry strip beside the falling sheet. Each short
/// wing is cut from one inclined bed. Both ends of every segment sample
/// the same cross section, with the lowest end next to the chute.
pub(super) fn spillway(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    cell: IVec2,
    offset: f32,
    snow: bool,
) {
    let x = cell.x as f32 + 0.5;
    let z = cell.y as f32;
    let grain = noise(Vec2::new(0.21 * (x - offset), z * 0.37));
    let mineral = granite(Habitat::Superior, 0.16 + 0.57 * grain);
    let crown = if snow {
        Vec3::new(0.76, 0.853, 0.92)
    } else {
        mineral.lerp(Vec3::new(0.14, 0.21, 0.062), grain * 0.38) * 1.27
    };
    let section = |t: f32| {
        // The water is north of this edge, so the tangent points west.
        let d = (offset - t).abs();
        let joint = noise(Vec2::new((x - t) * 0.73 + z * 0.17, z + 9.));
        let end = (d - 0.12).clamp(0., 1.) * (3. - d).clamp(0., 1.);
        let depth = end * (0.33 + 0.46 * joint + 0.17 * grain);
        let lift = (0.08 + 0.26 * joint + 0.23 * grain) * end;
        let stain = mineral * (0.44 + 0.34 * joint);
        Profile {
            points: [
                edge.point(t, -0.27 - 0.38 * joint, edge.lip - 0.067),
                edge.point(t, -depth * 0.19, edge.lip + lift - 0.009),
                edge.point(t, depth * 0.73, lift * 0.26 + 0.01),
                edge.point(t, depth, -0.083),
            ],
            color: [crown * 0.72, crown, stain, mineral * 0.28],
        }
    };
    let middle = section(0.);
    section(-0.5).join(mesh, &middle);
    middle.join(mesh, &section(0.5));

    // A single joint can break through the smooth spill lip. Keep the
    // whole block on this side of the falling water, even on a short run.
    if offset.abs() == 1.5 && grain > 0.31 {
        let split = noise(Vec2::new(x + 7., z - 1.));
        edge.stone(
            mesh,
            [offset.signum() * (0.36 - 0.85 * split), 0.32 * split - 0.04],
            [0.70 + 0.47 * grain, 0.28 + 0.43 * split],
            edge.lip + 0.18 + 0.36 * grain + 0.23 * split,
            split,
            [mineral * 0.75, crown],
        );
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    map: &str,
    cell: IVec2,
    snow: bool,
    grid: &GridGeometry,
    origin: IVec2,
    room: [f32; 2],
) {
    // Use the true common vertex for both ends of an edge. The broad
    // curves continue through adjacent tiles and do not slide with the camera.
    let outward = Vec2::new(edge.out.x / grid.tile_width, edge.out.z / grid.tile_height);
    let tangent = Vec2::new(outward.y, -outward.x);
    let chart = cell.as_vec2() + Vec2::from_array(minnesota::habitat::origin(map));
    let center = chart + Vec2::splat(0.5) + outward * 0.5;
    let area = Habitat::at(map, cell.as_vec2().to_array());
    let preserve = minnesota::chunk(map) == Some("MnBoundarySafari");
    let marsh = matches!(area, Habitat::Fen | Habitat::Bottomland | Habitat::Tamarack)
        || (preserve && area == Habitat::Thicket);
    // The same lake spans six Preserve sections. Eagle Point and the
    // central granite island stand out from the sheltered Quiet Water bay.
    let [x, z] = chart.to_array();
    let exposed = match area {
        Habitat::Granite if preserve => 0.84,
        Habitat::Pine if preserve => 0.57,
        Habitat::Fen | Habitat::Thicket if preserve => 0.39,
        Habitat::Lakes if preserve && (120.0..168.0).contains(&x) && z < 128. => 0.75,
        Habitat::Lakes if preserve && (180.0..220.0).contains(&x) && z < 180. => 0.67,
        Habitat::Lakes if preserve => 0.47,
        Habitat::Granite => 0.7,
        Habitat::Pine => 0.53,
        Habitat::Tamarack => 0.38,
        _ if marsh => 0.18,
        _ => 0.44,
    };
    let vein = |p: Vec2| Vec2::new(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    // The long joints run diagonally across the lake. A separate, more
    // slowly changing field breaks them into points and protected bays.
    let seam = |p| noise(vein(p) * Vec2::new(0.106, 0.329));
    let point = |p: Vec2| noise(vein(p) * Vec2::new(0.096, 0.087) + Vec2::new(28., -81.));
    let frost = Vec3::new(0.786, 0.888, 0.96);
    // A glaciated shoulder comes up gradually over several shore cells.
    // Sample it at common edge vertices so it rolls back into the turf
    // without the identical end faces of a row of individual blocks.
    let exposure = |layers: f32, headland: f32| {
        let t = (1.14 * layers + 0.87 * headland + exposed - 1.36).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    // Where a run ends, bring the back of the rock down into the dry
    // surface and its foot back to the bank. The wet fan in the bend
    // can then turn the corner without two open shelves crossing it.
    let joined = edge.span.map(|s| s.abs() > 1.);
    let middle = if joined[0] && joined[1] { 1. } else { 0.48 };
    let profile = |t: f32, taper: f32, fetch: f32| {
        let p = center + tangent * t;
        let wash = noise(p * 0.22 + Vec2::new(12., -5.));
        let grit = noise(vein(p) * 1.13);
        let layers = seam(p);
        let headland = point(p);
        let rock = exposure(layers, headland) * (0.09 + 0.91 * fetch) * taper;
        let cover = (1.12 - exposed + 0.79 * (wash - headland)).clamp(0., 0.94);
        let peat = if marsh { Vec3::new(0.173, 0.161, 0.061) } else { Vec3::new(0.155, 0.225, 0.097) };
        let mineral = granite(area, 0.21 + 0.62 * layers);
        let top = if snow {
            frost
        } else {
            mineral.lerp(peat, cover * (1. - 0.78 * rock)) * (1. + 0.23 * rock)
        };
        let silt = mineral.lerp(Vec3::new(0.42, 0.31, 0.17), 0.19 + 0.43 * wash);
        let wet = silt * 0.46 + Vec3::new(0.003, 0.017, 0.033);
        let width = (0.06 + 0.8 * wash * wash + 0.14 * grit + 0.51 * rock).min(0.96)
            * (0.35 + 0.65 * fetch) * taper;
        let hummock = edge.lip - 0.006 + 0.018 * taper
            + width * 0.055 + rock * (0.095 + 0.28 * headland);
        let shoulder = rock * (0.22 + 0.49 * layers);
        let waterline = 0.016 + 0.021 * grit + 0.31 * rock * hummock;
        let face = silt.lerp(mineral, rock);
        Profile {
            points: [
                edge.point(t, -0.1 - 0.18 * wash - shoulder, edge.lip - 0.047),
                edge.point(t, width * (0.06 + 0.28 * wash) - shoulder * 0.44, hummock),
                edge.point(t, width * (0.46 + 0.26 * grit), waterline),
                edge.point(t, width, -0.055),
            ],
            color: [top * 0.74, top, if snow { frost * 0.72 } else { face }, wet],
        }
    };

    let first = mesh.positions.len();
    let fetch = (room[0] + room[1]) * 0.5;
    let mid = profile(0., middle, fetch);
    let ends = joined.map(|both| if both { 1. } else { 0. });
    profile(-0.5, ends[0], room[0]).join(mesh, &mid);
    mid.join(mesh, &profile(0.5, ends[1], room[1]));

    // Glacial abrasion leaves long low slabs with a steeper broken end.
    // Cluster them where the grain outcrops and leave the quiet coves open.
    let chip = noise(center + Vec2::new(71., -13.));
    let stain = noise(center * 1.41 - Vec2::new(26., 18.));
    let rock = exposure(seam(center), point(center)) * (0.09 + 0.91 * fetch) * middle;
    // Only broken ends stand proud of the continuous shelf. The fracture
    // direction is independent of the contour and of the camera.
    let fracture = noise(vein(center) * Vec2::new(0.72, 1.35) + Vec2::new(17., 49.));
    if rock > 0.14 && fracture + 0.36 * chip > 0.81 {
        let mineral = granite(area, 0.04 + 0.54 * stain);
        let lichen = Vec3::new(0.208, 0.25, 0.122);
        let top = if snow { frost } else { mineral.lerp(lichen, chip * 0.42) * 1.22 };
        // Bring the back of the slab onto the dry ledge. The polished
        // nose and its smaller submerged flake stop shy of the swim lane.
        let height = edge.lip + rock * (0.25 + 0.53 * stain) + 0.078 * chip;
        let depth = -0.19 + 0.42 * chip;
        edge.stone(
            mesh,
            [(stain - 0.5) * 0.82, depth],
            [0.23 + 0.96 * rock, 0.19 + 0.54 * rock],
            height,
            stain,
            [mineral, top],
        );
        if rock > 0.38 && chip > 0.38 {
            edge.stone(
                mesh,
                [(0.5 - stain) * 1.12, 0.42 + 0.21 * chip],
                [0.26 + 0.42 * chip, 0.19 + 0.14 * stain],
                height * (0.28 + 0.17 * chip),
                1. - stain,
                [mineral * 0.64, top * 0.84],
            );
        }
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }

    let shelter = noise(0.18 * center + Vec2::new(-29., 18.));
    if shelter + chip * 0.41 - rock * 0.64 > if marsh { 0.42 } else { 0.64 } {
        let unit = grid.tile_width.min(grid.tile_height);
        let width = (0.23 + chip * 0.16) * unit;
        let height = (0.46 + 0.66 * stain) * unit;
        crate::understory::append_native_sedge(
            mesh,
            edge.point((chip - 0.5) * 0.48, 0.12 + 0.29 * chip, -0.057),
            Vec3::new(width, height, width),
            stain * std::f32::consts::TAU,
            snow,
        );
    }
}
