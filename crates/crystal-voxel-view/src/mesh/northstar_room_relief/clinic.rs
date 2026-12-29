//! The shared Minnesota clinic lobby and locally furnished waiting rooms.
//! A whole item must fit its original bank, plan and live subtile phases.
//! The treatment wing begins at x = 10, outside the original lobby.
use bevy::math::Quat;

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, Vec3, VisualWorldFrame};
use super::{finish, link, plans, signature};
use crate::mesh::housewares::{self, Stand, Suite};

const GROUPS: &[(u8, [usize; 4])] = &[
    (b'y', [0, 0, 2, 2]),
    (b'x', [0, 2, 6, 1]),
    (b'h', [2, 0, 4, 1]),
    (b'v', [6, 0, 3, 1]),
    (b'p', [9, 0, 1, 2]),
    (b'c', [2, 1, 1, 1]),
    (b'r', [5, 1, 1, 1]),
    (b'l', [7, 5, 2, 1]),
    (b'l', [7, 7, 2, 1]),
];

fn inside([left, top, w, h]: [usize; 4], x: usize, z: usize) -> bool {
    (left..left + w).contains(&x) && (top..top + h).contains(&z)
}

pub(super) fn role(x: usize, z: usize, mark: u8) -> u8 {
    if mark != b'.' {
        return mark;
    }
    GROUPS.iter().find_map(|&(r, bounds)| inside(bounds, x, z).then_some(r)).unwrap_or(mark)
}

/// The healing effects first validate all 16 native glyphs. Use the new
/// cabinet's sockets only at the matching plan's original north-west corner.
pub(crate) fn recovery_cabinet(frame: &VisualWorldFrame, col: usize, row: usize) -> bool {
    if !frame.map_id.starts_with("Mn")
        || frame.grid_origin.x + col as i32 != 0 || frame.grid_origin.y + row as i32 != 0
        || frame.boundary_warps.iter().any(|p| (0..2).contains(&p.x) && (0..2).contains(&p.y))
    {
        return false;
    }
    let Some(size) = frame.source_map_size_core_tiles else { return false };
    plans().iter().any(|p| {
        p.map == frame.map_id.as_ref() && p.style == "clinic-modern"
            && p.width == size.x as usize && p.height == size.y as usize
            && p.cell(0, 0) == Some((1, b'y'))
    }) && Suite::Treatment.has("Cabinet")
}

pub(super) fn prune_partial(
    plan: &Plan,
    grid: &GridGeometry,
    plots: &mut Vec<Plot>,
    reserved: &mut [bool],
) {
    if plan.style != "clinic-modern" {
        return;
    }
    for &(r, region @ [_, z, w, h]) in GROUPS {
        let belongs = |p: &Plot| p.role == r && inside(region, p.x, p.z);
        if plots.iter().filter(|p| belongs(p)).count() == w * h
            && fittings(&plan.map, r, z, |suite, name, _, _, _| suite.has(name))
        {
            continue;
        }
        plots.retain(|p| {
            if !belongs(p) {
                return true;
            }
            for i in p.indices(grid.width) {
                reserved[i] = false;
            }
            false
        });
    }
}

fn returned(map: &str) -> Option<(Suite, &'static str, f32)> {
    let name = match map {
        "MnDuluthFieldClinic" => "cord",
        "MnDuluthPokecenter1F" | "MnElyPokecenter1F" | "MnInternationalFallsPokecenter1F" => "mittens",
        "MnGrandRapidsPokecenter1F" => "beacon",
        "MnLeechLakeCareCabin" => "linen",
        "MnMoorheadPokecenter1F" => "boots",
        "MnStCloudPokecenter1F" => "books",
        "MnStPaulEastAidClinic" => "toolbox",
        _ => return Some((Suite::Florist, "sprouts", 0.885)),
    };
    Stand::sample(name).map(|(suite, node, scale)| (suite, node, 0.86 * scale))
}

fn seats(map: &str, z: usize) -> [(&'static str, Option<&'static str>); 2] {
    if z == 5 {
        return [("Blue", Some("Towel")), ("Blue", None)];
    }
    let quilt = ("Berry", Some("Blanket"));
    let bolster = ("Spruce", Some("Bolster"));
    match map {
        "MnBemidjiPokecenter1F" | "MnDuluthFieldClinic" | "MnElyPokecenter1F"
        | "MnGrandMaraisPokecenter" | "MnLeechLakeCareCabin" => [("Caned", None), quilt],
        "MnMankatoPokecenter1F" | "MnMinneapolisMillPokecenter1F" | "MnMinneapolisPokecenter1F"
        | "MnRochesterPokecenter1F" | "MnStCloudPokecenter1F" | "MnStPaulPokecenter1F" => {
            [bolster, ("Spruce", Some("book"))]
        }
        _ => [quilt, bolster],
    }
}

// Readiness and placement visit the same pieces, including the small loose
// items. An incomplete pair of seats leaves the other row alone.
fn fittings(
    map: &str,
    role: u8,
    z: usize,
    mut add: impl FnMut(Suite, &'static str, Vec3, f32, f32) -> bool,
) -> bool {
    match role {
        b'y' => add(Suite::Treatment, "Cabinet", Vec3::ZERO, 1., 0.),
        b'x' => {
            add(Suite::Reception, "Reception", Vec3::ZERO, 1., 0.)
                && add(Suite::Reception, "Trays", Vec3::new(-24., 10.186, 0.), 1., 0.)
                && add(Suite::Reception, "Triage", Vec3::new(-8., 10.186, 0.), 1., 0.)
                && add(Suite::Stationery, "bell", Vec3::new(24., 10.186, 0.759), 0.761, 0.)
        }
        b'h' => add(Suite::Vitreous, "Heart", Vec3::ZERO, 1., 0.),
        b'v' => add(Suite::Vitreous, "Gallery", Vec3::ZERO, 1., 0.),
        b'p' => {
            add(Suite::Vitreous, "TerminalBay", -8. * Vec3::Z, 1., 0.)
                && add(Suite::HealthDesk, "Storage", 8. * Vec3::Z, 1., 0.)
        }
        b'c' => add(Suite::Treatment, "Console", Vec3::ZERO, 1., 0.),
        b'r' => {
            let Some((suite, node, scale)) = returned(map) else { return false };
            add(Suite::Vitreous, "Return", Vec3::ZERO, 1., 0.)
                && add(suite, node, 9.886 * Vec3::Y, scale, 0.)
        }
        b'l' => seats(map, z).into_iter().zip([-8., 8.]).all(|((cloth, item), x)| {
            let pos = x * Vec3::X;
            add(Suite::Waiting, "Frame", pos, 1., 0.)
                && add(Suite::Waiting, cloth, pos, 1., 0.)
                && match item {
                    Some("book") => add(Suite::Library, "book", pos + Vec3::new(0., 7.563, 1.593), 0.717, -0.106),
                    Some(name) => add(Suite::Waiting, name, pos, 1., 0.),
                    None => true,
                }
        }),
        _ => false,
    }
}

/// Match the canonical pokecenter projection at each registered address.
/// The native repaint still supplies the live painting. Private original
/// banks are handled independently by the main plan.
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
        b'h' | b'c' if x < 4 && block == 2 => 2,
        b'h' | b'r' if matches!(block, 3 | 0x40) => 3,
        b'v' if x < 8 && matches!(block, 0x40 | 0x41) => 0x13,
        b'v' | b'p' if x >= 8 && matches!(block, 0x41 | 0x42) => 8,
        b'l' if x == 7 && matches!(block, 0x2e | 0x44 | 0x45 | 0x48) => 0x2e,
        b'l' if x == 8 && block == 0x2f => 0x2f,
        _ => return false,
    };
    if source.metatile_id != donor || source.subtile_column >= 4 || source.subtile_row >= 4 {
        return false;
    }
    let glyphs = match donor {
        1 => [
            28, 29, 30, 31, 44, 45, 46, 47, 60, 61, 61, 63, 76, 77, 78, 79,
        ],
        2 => [4, 5, 2, 2, 20, 21, 2, 2, 10, 11, 1, 1, 26, 27, 17, 17],
        3 => [2, 2, 2, 2, 2, 2, 2, 15, 1, 1, 1, 15, 17, 17, 3, 37],
        8 => [2, 2, 2, 2, 2, 2, 32, 33, 1, 1, 48, 49, 17, 17, 64, 65],
        0x13 => [2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 17, 17, 17, 17],
        0x2e => [17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 72, 73, 17, 17, 88, 89],
        0x2f => [17, 17, 17, 17, 17, 17, 17, 17, 72, 73, 17, 17, 88, 89, 17, 17],
        5 => [52, 52, 52, 52, 36, 36, 36, 36, 1, 1, 1, 1, 17, 17, 17, 17],
        6 => [12, 12, 52, 52, 36, 36, 36, 36, 1, 1, 1, 1, 17, 17, 17, 17],
        7 => [52, 12, 19, 53, 36, 36, 70, 71, 1, 1, 1, 1, 17, 17, 17, 17],
        _ => return false,
    };
    source.tile_index == glyphs[source.subtile_row as usize * 4 + source.subtile_column as usize]
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if plans()[k.plot.plan].style != "clinic-modern"
        || !matches!(role, b'x' | b'y' | b'h' | b'v' | b'p' | b'c' | b'r' | b'l')
    {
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
    for &(r, region @ [_, row, w, h]) in GROUPS {
        let Some(pp) = link::group(mesh, g, plots, r, region) else {
            continue;
        };
        let s = mesh.solid.positions.len();
        let t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish("medical"));
        signature::underlay(&mut k, w, h, [6, 3]);
        let unit = housewares::unit(k.grid);
        let at = Vec3::from_array(k.point([8., 0.06, 8.]));
        fittings(&p.map, r, row, |suite, name, offset, scale, turn| {
            suite.attach(
                &mut k.mesh.solid,
                name,
                at + unit * offset,
                unit * scale,
                Quat::from_rotation_y(turn),
            )
        });
        if r == b'v' {
            link::framed_picture(&mut k, &pp, [1.247, 14.753], [13.81, 26.203], 12.78);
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
