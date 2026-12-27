//! All nineteen installed Minnesota Centers use the identical source-backed
//! first aid cabinet and service counter coordinates. The plan verifies their
//! individual bank, dimensions, live block and each subtile phase before any
//! model claims a square. Their variants retain unique 2D wall decorations and
//! their original scripts, nurse locations, warps and healing animation.
use super::*;
/// The host's authenticated clinic repaint projection deliberately publishes
/// canonical pokecenter geometry while retaining the LOCAL live texture.
/// Admit only these four exact canonical donor blocks at the registered
/// cabinet/counter coordinates; private original banks remain independently
/// supported by the main plan. All four source glyphs must match their actual
/// canonical subphase, not just a similar collision or bank name.
pub(super) fn projected_source(
    p: &Plan,
    x: usize,
    z: usize,
    block: u16,
    role: u8,
    source: &crystal_render_api::VisualTileSource,
) -> bool {
    if p.style != "clinic-modern"
        || !p.bank.starts_with("mn_clinic_")
        || source.tileset_id.as_ref() != "pokecenter"
    {
        return false;
    }
    let donor = match role {
        b'y' if x < 2 && z < 2 && block == 1 => 1,
        b'x' if x < 6 && z == 2 => {
            let donor = 5 + (x / 2) as u16;
            if block != donor && block != donor + 0x3e {
                return false;
            }
            donor
        }
        _ => return false,
    };
    if source.metatile_id != donor || source.subtile_column >= 4 || source.subtile_row >= 4 {
        return false;
    }
    let glyphs = match donor {
        1 => [
            28, 29, 30, 31, 44, 45, 46, 47, 60, 61, 61, 63, 76, 77, 78, 79,
        ],
        5 => [52, 52, 52, 52, 36, 36, 36, 36, 1, 1, 1, 1, 17, 17, 17, 17],
        6 => [12, 12, 52, 52, 36, 36, 36, 36, 1, 1, 1, 1, 17, 17, 17, 17],
        7 => [52, 12, 19, 53, 36, 36, 70, 71, 1, 1, 1, 1, 17, 17, 17, 17],
        _ => return false,
    };
    source.tile_index == glyphs[source.subtile_row as usize * 4 + source.subtile_column as usize]
}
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

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;

    #[test]
    fn exact_native_clinic_donor_phases_keep_real_local_furniture() {
        for (map, expected) in [
            ("MnWinonaPokecenter1F", 5),
            ("MnMinneapolisPokecenter1F", 5),
            ("MnInternationalFallsPokecenter1F", 0x43),
        ] {
            let p = plans().iter().find(|p| p.map == map).unwrap();
            assert_eq!(p.cell(0, 2), Some((expected, b'x')));
            for (x, z, block, role, donor, glyph) in [
                (0, 0, 1, b'y', 1, 28),
                (0, 2, expected, b'x', 5, 52),
                (2, 2, expected + 1, b'x', 6, 12),
                (4, 2, expected + 2, b'x', 7, 52),
            ] {
                let mut s = VisualTileSource {
                    tileset_id: "pokecenter".into(),
                    metatile_id: donor,
                    subtile_column: 0,
                    subtile_row: 0,
                    tile_index: glyph,
                };
                assert!(projected_source(p, x, z, block, role, &s), "{map} {x},{z}");
                s.tile_index ^= 1;
                assert!(!projected_source(p, x, z, block, role, &s));
                s.tile_index = glyph;
                s.metatile_id += 1;
                assert!(!projected_source(p, x, z, block, role, &s));
                s.metatile_id = donor;
                assert!(!projected_source(p, x, z, block + 1, role, &s));
                assert!(!projected_source(p, x, 4, block, role, &s));
                s.tileset_id = "house".into();
                assert!(!projected_source(p, x, z, block, role, &s));
            }
        }
    }
}
