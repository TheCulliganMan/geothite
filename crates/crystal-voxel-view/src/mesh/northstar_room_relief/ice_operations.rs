//! Real operations architecture, on the unique source-authenticated HQ
//! plan only. Existing control pad letters, security doors and warp cells
//! remain exclusively with the live native renderer and scripts.
use super::*;
const NAME: &str = "MnIceOperations";
const STEEL: Paint = [0.23, 0.33, 0.37];
const DARK: Paint = [0.075, 0.13, 0.16];
const EDGE: Paint = [0.46, 0.57, 0.61];
const TEAL: Paint = [0.10, 0.34, 0.37];
const GLASS: Paint = [0.24, 0.64, 0.65];
const COPPER: Paint = [0.57, 0.31, 0.14];

fn inside(x: usize, z: usize, w: usize, h: usize, p: &Plot) -> bool {
    (x..x + w).contains(&p.x) && (z..z + h).contains(&p.z)
}
pub(super) fn prune_partial(
    p: &Plan,
    g: &GridGeometry,
    plots: &mut Vec<Plot>,
    reserved: &mut [bool],
) {
    if p.map != NAME {
        return;
    }
    let mut groups = vec![(8, 8, 4, 2, b'v')];
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            if p.role(x, z) == b'l' {
                groups.push((x, z, 2, 2, b'l'));
            }
        }
    }
    for (x, z, w, h, role) in groups {
        if plots
            .iter()
            .filter(|p| inside(x, z, w, h, p) && p.role == role)
            .count()
            != w * h
        {
            plots.retain(|p| {
                if inside(x, z, w, h, p) && p.role == role {
                    for i in p.indices(g.width) {
                        reserved[i] = false;
                    }
                    false
                } else {
                    true
                }
            });
        }
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    // Existing analytic furnishing base has already painted this underlay.
    plans()[k.plot.plan].map == NAME && matches!(role, b'l' | b'v')
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if p.map != NAME {
        return false;
    }
    let front = k.plot.z + 2 >= p.height;
    let side = k.plot.x < 2 || k.plot.x + 2 >= p.width;
    let rear = k.plot.z < 2;
    if rear {
        // The physical shell is a full height rear steel wall, with
        // recessed field panels and continuous crown. The row behind it
        // provides a full thickness cutaway, never a floating scenery prop.
        let h = if k.plot.z == 0 { 35.0 } else { 31.5 };
        k.block([0., 16., 0., 2.0, 0.2, 15.8], DARK);
        k.block([0., 16., 2.0, h - 1.8, 0.2, 15.1], STEEL);
        k.block([0., 16., h - 1.8, h, 0., 16.], EDGE);
        if k.plot.z == 1 {
            k.block([0.8, 15.2, 3.2, 18.5, 15.1, 15.45], DARK);
            k.block([1.4, 14.6, 3.8, 17.9, 15.45, 15.65], TEAL);
            // Actual machined wall duct, exposed metal slats, a reflected
            // cyan status lamp above; no atlas plaque across the face.
            k.block([1.1, 14.9, 21.0, 26.5, 15.1, 15.44], DARK);
            for x in [2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
                k.block([x, x + 0.60, 21.6, 25.9, 15.44, 15.76], EDGE);
            }
            k.block([0.5, 15.5, 28.2, 29.6, 15.1, 15.62], DARK);
            k.block([1.0, 15.0, 28.55, 29.2, 15.62, 15.83], GLASS);
            for y in [2.7, 18.7] {
                k.block([0., 16., y, y + 0.48, 15.1, 15.75], EDGE);
            }
            for x in [0.45, 15.15] {
                k.block([x, x + 0.4, 3.2, 28.0, 15.12, 15.7], EDGE);
            }
        }
    } else if side || front {
        // Low side and foreground cuts avoid obscuring the movement lane.
        let h = if front { 2.5 } else { 5.4 };
        k.block([0., 16., 0., h - 0.65, 0.3, 15.7], STEEL);
        k.block([0., 16., h - 0.65, h, 0., 16.], EDGE);
        k.block([0., 16., 0.50, 0.85, 15.7, 15.9], DARK);
    } else {
        // Internal authored solid boundaries retain their original blocked
        // footprint and remain visually below the tall rear ceiling.
        k.block([0., 16., 0., 10., 0.3, 15.7], TEAL);
        k.block([0., 16., 10., 11., 0., 16.], EDGE);
    }
    true
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let p = &plans()[first.plan];
    if p.map != NAME {
        return;
    }
    // Original paired dispatch/forgery evidence machine. Source read faces
    // at (8,9)/(9,9) are untouched; a small native note glyph remains on
    // the physical desk rather than stretched over the equipment housing.
    if let Some(pp) = link::group(mesh, g, plots, b'v', [8, 8, 4, 2]) {
        let s = mesh.solid.positions.len();
        let t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        signature::operations_desk(&mut k);
        let (u0, u1, v0, v1) = g.uv(k.plot.column + 1, k.plot.row + 3);
        k.block([1.0, 3.4, 2.8, 5.8, 15.6, 15.83], EDGE);
        let verts = [
            [1.1, 2.9, 15.85],
            [3.3, 2.9, 15.85],
            [3.3, 5.7, 15.85],
            [1.1, 5.7, 15.85],
        ]
        .map(|p| k.point(p));
        append_quad(
            &mut k.mesh.textured,
            verts,
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
        k.mesh
            .solid
            .cutaway_ranges
            .push(s..k.mesh.solid.positions.len());
        k.mesh
            .textured
            .cutaway_ranges
            .push(t..k.mesh.textured.positions.len());
    }
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            let Some((block, b'l')) = p.cell(x, z) else {
                continue;
            };
            let Some(pp) = link::group(mesh, g, plots, b'l', [x, z, 2, 2]) else {
                continue;
            };
            let start = mesh.solid.positions.len();
            let mut k = link::model(mesh, g, &pp, finish(&p.style));
            if block == 0x5b {
                // Preserve the already-modeled six switchgear signatures;
                // all former projected plaques become dedicated relay columns.
                if [(12, 6), (16, 6), (24, 8), (4, 8), (16, 12), (16, 18)].contains(&(x, z)) {
                    signature::switchgear(&mut k);
                } else {
                    signature::operations_relay(&mut k);
                }
            } else {
                signature::operations_isolator(&mut k);
            }
            // Cable trough on the native BLOCKED equipment top/rear only:
            // preserve every door, warp, input plate and aisle.
            k.block([1.0, 15.0, 0.25, 0.9, 0.35, 1.0], DARK);
            for x in [2.5, 7.5, 12.5] {
                k.block([x, x + 0.35, 0.9, 1.7, 0.35, 0.95], COPPER);
            }
            k.mesh
                .solid
                .cutaway_ranges
                .push(start..k.mesh.solid.positions.len());
        }
    }
}
