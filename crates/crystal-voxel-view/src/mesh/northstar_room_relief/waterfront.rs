//! Both workshops use the same two-deep masonry footprint. The title is
//! printed on the rear course only. Keep the equipment below that sightline.
use bevy::math::{Quat, Vec3};

use super::super::{GridGeometry, Kit, Paint, Plot, TerrainMeshData, link, plans};
use super::Kind;
use crate::mesh::housewares::{self, Suite};
use crate::scenery_finish::ATLAS_PAINT_UV;

const HARBOR: &str = "MnWcnGrandMaraisHarborCooperative";
const LOCKS: &str = "MnWcnBrainerdLockworks";
const NAVY: Paint = [0.055, 0.105, 0.16];
const BRASS: Paint = [0.87, 0.54, 0.17];
const ENAMEL: Paint = [0.83, 0.86, 0.77];
const RED: Paint = [0.85, 0.16, 0.06];

pub(super) fn wall(k: &mut Kit<'_>, role: u8) -> bool {
    if role != b'W' {
        return false;
    }
    let p = &plans()[k.plot.plan];
    let (body, trim) = match p.map.as_str() {
        LOCKS => ([0.18, 0.28, 0.34], [0.45, 0.56, 0.59]),
        HARBOR => ([0.085, 0.29, 0.37], [0.56, 0.29, 0.12]),
        _ => return false,
    };
    let (x, z) = (k.plot.x, k.plot.z);
    let first = k.mesh.solid.positions.len();
    let harbor = p.map == HARBOR;
    if z == 0 {
        k.block([0., 16., -1., 36., 0., 12.], body);
        k.block([0., 16., 35., 36.5, 0., 15.6], trim);
        k.block([0., 16., 34.3, 35., 12., 14.9], BRASS);
        k.block([0., 16., 0., 6., 12., 15.], NAVY);
        for y in [6., 10., 14., 18., 22., 26., 30.] {
            k.block([0., 16., y, y + 0.33, 12., 12.27], NAVY);
        }
        if (5..=9).contains(&x) {
            // Continuous source lettering. Only the two ends get stiles.
            k.block([0., 16., 18.8, 34.2, 12., 14.], NAVY);
            k.front([0., 16., 19.45, 33.55, 14.08]);
            for y in [18.55, 33.6] {
                k.block([0., 16., y, y + 0.6, 13.7, 15.], BRASS);
            }
        } else if matches!(x, 2 | 3 | 12 | 13) {
            k.front([0., 16., 10., 32., 12.5]);
            for y in [9., 32.] {
                k.block([0., 16., y, y + 1., 12., 15.8], ENAMEL);
            }
            k.block([0., 16., 21., 21.57, 12., 13.5], NAVY);
        } else {
            let post = if x < 5 { 12.9 } else { 0.6 };
            k.block([post, post + 2.5, 0., 34.3, 12., 15.2], trim);
            for y in [7., 17., 31.] {
                k.block([post - 0.4, post + 2.9, y, y + 0.85, 12., 15.75], BRASS);
            }
            if matches!(x, 4 | 10) {
                k.block([4., 12., 22., 30., 12., 13.], NAVY);
                k.block([5., 11., 23., 29., 13., 14.], BRASS);
                k.block([6., 10., 23., 29., 14., 15.], [1., 0.85, 0.54]);
                k.block([4., 12., 29., 30., 13., 15.7], trim);
            }
        }
    } else if z == 1 {
        k.block([0., 16., -1., 0.12, 0., 16.], NAVY);
        if !(6..=9).contains(&x) {
            k.block([0., 16., 0., 6., 0., 14.8], body);
            k.block([0.65, 15.35, 0.8, 5.25, 14.8, 15.], NAVY);
            k.block([1., 15., 1.2, 4.85, 15., 15.18], trim);
            k.block([0., 16., 6., 6.65, 0., 15.78], ENAMEL);
        }
    } else if z >= 10 {
        k.block([0., 16., -1., 0.16, 0., 16.], body);
        if z == 11 {
            k.block([0., 16., 0.16, 1.5, 11., 16.], trim);
            k.block([0., 16., 1.5, 1.85, 11., 16.], BRASS);
        } else {
            k.block([0., 16., 0.16, 0.29, 0., 0.9], NAVY);
        }
    } else if x == 0 || x == 15 {
        let east = x == 15;
        let a = if east { 12. } else { 0. };
        k.block([0., 16., -1., 0.12, 0., 16.], body);
        k.block([a, a + 4., 0., 29., 0., 16.], body);
        k.block([a - 0.35, a + 4.35, 29., 30., 0., 16.], trim);
        let side = if east { 10.8 } else { 4. };
        k.block([side, side + 1.2, 0., 29., 0., 1.45], trim);
        for h in [1., 10., 27.] {
            k.block([side, side + 1.2, h, h + 0.78, 1.45, 16.], trim);
        }
        if harbor {
            for i in 1..5 {
                let s = i as f32 * 3.14;
                k.block([side + 0.49, side + 0.71, 1.8, 10., s, s + 0.35], BRASS);
            }
            if matches!(z, 3 | 7) {
                life_ring(k, east);
            }
        } else {
            for (h, color) in [(4., BRASS), (7., ENAMEL)] {
                k.block([side, side + 1.2, h, h + 1.2, 0., 16.], color);
                k.block([side - 0.23, side + 1.43, h - 0.15, h + 1.35, 7., 8.], NAVY);
            }
            if z % 2 == 1 {
                let x = if east { 11.95 } else { 4.05 };
                let y = if z % 4 == 1 { 11. } else { 24. };
                let yy = 35. - y;
                let mut brace = [
                    [x, y, 1.45],
                    [x, y + 2., 1.45],
                    [x, yy + 2., 16.],
                    [x, yy, 16.],
                ];
                if east {
                    brace.reverse();
                }
                k.face(brace, trim);
            }
        }
    } else {
        // Includes the separate signal demonstrator with a wall collision.
        return false;
    }
    k.mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
    true
}

fn life_ring(k: &mut Kit<'_>, east: bool) {
    let x = if east { 12. } else { 4. };
    let point = |i: usize, r: f32, depth: f32| {
        let angle = std::f32::consts::TAU * i as f32 / 24.;
        [
            x + if east { -depth } else { depth },
            19. + r * angle.cos(),
            8.5 + r * angle.sin(),
        ]
    };
    for i in 0..24 {
        let color = if i % 6 < 2 { ENAMEL } else { RED };
        for (r0, d0, r1, d1) in [(6., 0., 5.4, 1.8), (5.4, 1.8, 4., 1.8), (4., 1.8, 3.5, 0.)] {
            let mut face = [
                point(i, r0, d0),
                point(i + 1, r0, d0),
                point(i + 1, r1, d1),
                point(i, r1, d1),
            ];
            if east {
                face.reverse();
            }
            k.face(face, color);
        }
    }
}

pub(super) fn equipment(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    map: &str,
) {
    let pair = match map {
        HARBOR => [(Suite::Sailing, "Chart"), (Suite::Sailing, "Skiffs")],
        LOCKS => [(Suite::Ports, "Gauges"), (Suite::Ports, "Locker")],
        _ => return,
    };
    let scale = housewares::unit(grid);
    // The only full-width approach between the two worktables is x=6..9.
    // Centre the two stations there, independently of the five-tile sign.
    for (x, (suite, name)) in [6, 8].into_iter().zip(pair) {
        let Some(parts) = link::group(mesh, grid, plots, b'W', [x, 1, 2, 1]) else {
            continue;
        };
        let (west, _, north, _) = grid.bounds(parts[0].column, parts[0].row);
        let center = Vec3::new(west, 0., north) + scale * Vec3::new(16., 0.13, 7.7);
        let first = mesh.solid.positions.len();
        let fit = if map == HARBOR { 0.62 } else { 0.77 };
        if suite.attach(
            &mut mesh.solid,
            name,
            center,
            scale * Vec3::new(1., fit, 0.95),
            Quat::IDENTITY,
        ) {
            mesh.solid
                .cutaway_ranges
                .push(first..mesh.solid.positions.len());
        }
    }
}

// These two square footprints have a table or the outside wall due south.
// Turn their entire working face, including fittings, toward the open aisle.
pub(super) fn face_aisle(k: &mut Kit<'_>, kind: Kind, first: usize) {
    let turn = match kind {
        Kind::BrainerdRelayCabinet => -std::f32::consts::FRAC_PI_2,
        Kind::MaraisDesk => std::f32::consts::FRAC_PI_2,
        _ => return,
    };
    let center = Vec3::from_array(k.point([8., 0., 8.]));
    let rotation = Quat::from_rotation_y(turn);
    let solid = &mut k.mesh.solid;
    for (p, n) in solid.positions[first..]
        .iter_mut()
        .zip(&mut solid.normals[first..])
    {
        *p = (center + rotation * (Vec3::from_array(*p) - center)).to_array();
        *n = (rotation * Vec3::from_array(*n)).to_array();
    }
}
