//! Actual Rochester fossil-revival lab equipment. Each instrument is one
//! physical assembly inside the exact painted, blocked 2x2 movement cells;
//! native actors and their walking corridor remain at original support height.
use bevy::math::{Quat, Vec3};

use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, finish, link, plans};
use crate::mesh::housewares::{self, Suite};

const DARK: Paint = [0.075, 0.12, 0.15];
const PALE: Paint = [0.68, 0.79, 0.75];
const TEAL: Paint = [0.16, 0.40, 0.43];
const OAK: Paint = [0.46, 0.30, 0.15];
const SAND: Paint = [0.76, 0.63, 0.41];
const AMBER: Paint = [0.72, 0.49, 0.24];
const WALK: Paint = [0.59, 0.65, 0.59];
const INLAY: Paint = [0.32, 0.47, 0.43];

const GROUPS: [(&str, [usize; 4]); 6] = [
    ("Fossils", [0, 6, 2, 2]),
    ("Strata", [8, 6, 2, 2]),
    ("Optics", [10, 2, 2, 2]),
    ("Spectrometer", [12, 2, 2, 2]),
    ("Revival", [14, 2, 2, 2]),
    ("FieldChart", [14, 6, 2, 2]),
];

fn mine(p: &Plan) -> bool {
    p.map == "MnRochesterFossilLab"
}
fn paint(k: &mut Kit<'_>, start: usize) {
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !mine(p) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match k.plot.role {
        b'q' => {
            // Flush terrazzo inlay and continuous outside seams: never raise
            // player support or introduce a physical gate.
            k.block([0., 16., -0.01, 0.018, 0., 16.], WALK);
            let (x, z) = (k.plot.x, k.plot.z);
            if x == 4 {
                k.block([0., 0.34, 0.018, 0.028, 0., 16.], INLAY);
            }
            if x == 5 && z > 5 {
                k.block([15.66, 16., 0.018, 0.028, 0., 16.], INLAY);
            }
            if z == 4 {
                k.block([0., 16., 0.018, 0.028, 0., 0.34], INLAY);
            }
            if z == 5 && x >= 6 {
                k.block([0., 16., 0.018, 0.028, 15.66, 16.], INLAY);
            }
            if x == 13 && z <= 5 {
                k.block([15.66, 16., 0.018, 0.028, 0., 16.], INLAY);
            }
        }
        b'D' => {
            // Local support always survives a crop. Complete devices below
            // replace the old partly-rendered expedition props.
            let old_cabinet = k.plot.z >= 6;
            let h = if old_cabinet { 4.6 } else { 5.25 };
            let body = if old_cabinet { OAK } else { TEAL };
            let top = if old_cabinet { SAND } else { PALE };
            k.block([0.25, 15.75, 0., 0.62, 0.35, 15.65], DARK);
            k.block([0.36, 15.64, 0.62, h - 0.34, 0.45, 15.55], body);
            k.block([0., 16., h - 0.34, h, 0., 16.], top);
            if k.plot.z % 2 == 1 {
                for j in 0..2 {
                    let x = 0.75 + 7.65 * j as f32;
                    k.block([x, x + 6.9, 1.12, h - 0.64, 15.55, 15.7], body);
                    k.block(
                        [x + 1.8, x + 5.1, h - 1.65, h - 1.35, 15.71, 15.96],
                        if old_cabinet { AMBER } else { PALE },
                    );
                }
            }
            k.mesh
                .solid
                .cutaway_ranges
                .push(start..k.mesh.solid.positions.len());
        }
        _ => return false,
    }
    paint(k, start);
    true
}


pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !mine(p) {
        return;
    }
    for (kind, rect) in GROUPS {
        let Some(pp) = link::group(mesh, g, plots, b'D', rect) else {
            continue;
        };
        let bench = link::model(mesh, g, &pp, finish(&p.style));
        let level = if rect[1] >= 6 { 4.6 } else { 5.25 };
        let at = Vec3::from_array(bench.point([8., level, 8.]));
        let solid = &mut bench.mesh.solid;
        let first = solid.positions.len();
        if Suite::Revival.attach(solid, kind, at, housewares::unit(g), Quat::IDENTITY) {
            solid.cutaway_ranges.push(first..solid.positions.len());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_fossil_lab_native_source_and_role_counts() {
        let p = plans().iter().find(|p| mine(p)).unwrap();
        assert_eq!(
            (p.width, p.height, p.bank.as_str()),
            (18, 10, "mn_echo_fossil")
        );
        let mut count = 0;
        for (_, [x, z, w, h]) in GROUPS {
            for y in z..z + h {
                for xx in x..x + w {
                    assert_eq!(p.role(xx, y), b'D');
                    count += 1;
                }
            }
        }
        assert_eq!(count, 24);
        assert_eq!(
            (0..p.height)
                .flat_map(|y| (0..p.width).map(move |x| (x, y)))
                .filter(|&(x, y)| p.role(x, y) == b'q')
                .count(),
            26
        );
        for xy in [(3, 4), (7, 6), (4, 9), (5, 9)] {
            assert_eq!(p.role(xy.0, xy.1), b'.');
        }
        assert_eq!(p.cell(10, 2), Some((0, b'D')));
    }
}
