//! All nineteen installed Minnesota Centers use the identical source-backed
//! first aid cabinet and service counter coordinates. The plan verifies their
//! individual bank, dimensions, live block and each subtile phase before any
//! model claims a square. Their variants retain unique 2D wall decorations and
//! their original scripts, nurse locations, warps and healing animation.
use super::*;
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if plans()[k.plot.plan].style != "clinic-modern" || !matches!(role, b'x' | b'y') {
        return false;
    }
    k.top(0.02);
    true
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if p.style != "clinic-modern" {
        return;
    }
    for (r, region) in [(b'y', [0, 0, 2, 2]), (b'x', [0, 2, 6, 1])] {
        let Some(pp) = link::group(mesh, g, plots, r, region) else {
            continue;
        };
        let s = mesh.solid.positions.len();
        let t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish("medical"));
        if r == b'y' {
            signature::heal(&mut k)
        } else {
            signature::service(&mut k, false)
        }
        let sr = s..k.mesh.solid.positions.len();
        let tr = t..k.mesh.textured.positions.len();
        if !sr.is_empty() {
            k.mesh.solid.cutaway_ranges.push(sr.clone());
            k.mesh.depth_coverage_solid_ranges.push(sr);
        }
        if !tr.is_empty() {
            k.mesh.textured.cutaway_ranges.push(tr.clone());
            k.mesh.depth_coverage_textured_ranges.push(tr);
            k.mesh.cutaway_links.push((s, t));
        }
    }
}
