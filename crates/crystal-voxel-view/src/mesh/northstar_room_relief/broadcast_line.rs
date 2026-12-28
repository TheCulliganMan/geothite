use super::*;
const DARK: Paint = [0.055, 0.12, 0.20];
const STEEL: Paint = [0.23, 0.36, 0.47];
const EDGE: Paint = [0.45, 0.58, 0.63];
const CYAN: Paint = [0.21, 0.76, 0.9];
const BLUE: Paint = [0.10, 0.39, 0.56];
const COPPER: Paint = [0.63, 0.28, 0.13];
const GOLD: Paint = [0.95, 0.56, 0.21];
const CREAM: Paint = [0.91, 0.75, 0.43];
const GROUPS: [[usize; 4]; 4] = [[10, 6, 4, 2], [6, 8, 8, 2], [4, 12, 4, 2], [10, 12, 6, 2]];
const COILS: [[usize; 4]; 3] = [[16, 2, 2, 2], [2, 6, 2, 2], [14, 14, 2, 2]];
fn bus_id(x: usize, w: usize) -> u16 {
    if x < 2 {
        0x24
    } else if x >= w - 2 {
        0x26
    } else {
        0x25
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnIceLineRoom"
        && p.bank == "mn_ice_line"
        && (p.width, p.height) == (20, 18)
        && GROUPS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((bus_id(i - x, w), b'M'))))
        })
        && COILS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x27, b'M'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && GROUPS
            .iter()
            .chain(COILS.iter())
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.11, 0., 16.], STEEL);
    true
}
fn tube(k: &mut Kit<'_>, z: f32, y: f32, r: f32, col: Paint, a: f32, b: f32) {
    let pt = |x: f32, i: usize| {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        [x, y + r * a.cos(), z + r * a.sin()]
    };
    for i in 0..16 {
        k.face([pt(a, i), pt(b, i), pt(b, i + 1), pt(a, i + 1)], col);
    }
}
fn bus(k: &mut Kit<'_>, width: usize) {
    k.block([0.35, 15.65, 0., 0.8, 0.6, 15.4], DARK);
    k.block([0.6, 15.4, 0.8, 1.5, 0.85, 15.15], STEEL);
    for x in [0.5, 14.5] {
        k.block([x, x + 1., 1.5, 5.15, 0.85, 15.15], STEEL);
        k.block([x - 0.1, x + 1.1, 5.15, 5.65, 0.65, 15.35], EDGE);
    }
    // Actual dual blue and amber bus lines, two distinct physical
    // conductor pairs. Black insulation and frequent metal clamps
    // follow the metatile joins, without extending into any door.
    for (z, c, tip) in [
        (3.2, BLUE, CYAN),
        (6.1, BLUE, CYAN),
        (9.9, COPPER, GOLD),
        (12.8, COPPER, GOLD),
    ] {
        tube(k, z, 3.25, 0.82, c, 1.2, 14.8);
        tube(k, z, 3.25, 0.86, DARK, 1.2, 1.45);
        // Thin bright curved face along the upper crest.
        for i in 0..4 {
            let a = (i as f32 - 2.) * std::f32::consts::TAU / 16.;
            let b = (i as f32 - 1.) * std::f32::consts::TAU / 16.;
            let pt = |x: f32, a: f32| [x, 3.25 + 0.835 * a.cos(), z + 0.835 * a.sin()];
            k.face([pt(1.3, a), pt(14.7, a), pt(14.7, b), pt(1.3, b)], tip);
        }
        for x in [1.2, 14.55] {
            tube(k, z, 3.25, 0.93, EDGE, x, x + 0.25);
        }
    }
    for i in 1..width / 2 {
        let x = i as f32 * 32. / width as f32;
        k.block([x - 0.09, x + 0.09, 1.5, 4.95, 1.0, 15.0], STEEL);
        k.block([x - 0.14, x + 0.14, 4.95, 5.15, 1.0, 15.0], EDGE);
    }
    for x in [0.82, 15.08] {
        for z in [2.2, 7.95, 13.72] {
            k.block([x - 0.08, x + 0.08, 5.65, 5.82, z - 0.12, z + 0.12], DARK);
        }
    }
}
fn coil(k: &mut Kit<'_>) {
    // Original three amber filament winding modules, two bearing supports,
    // generous copper bar and multiple gold winding bands.
    k.block([1.0, 15.0, 0., 0.8, 1., 15.], DARK);
    k.block([1.35, 14.65, 0.8, 1.75, 1.35, 14.65], STEEL);
    for x in [1.8, 12.65] {
        k.block([x, x + 1.55, 1.75, 9.6, 2.1, 13.9], STEEL);
        k.block([x - 0.11, x + 1.66, 9.6, 10.15, 1.95, 14.05], EDGE);
    }
    tube(k, 8., 6.1, 3.22, DARK, 3.35, 12.65);
    for i in 0..6 {
        let x = 3.45 + i as f32 * 1.46;
        tube(k, 8., 6.1, 3.40, COPPER, x, x + 1.30);
        tube(k, 8., 6.1, 3.58, GOLD, x + 0.18, x + 0.46);
        tube(k, 8., 6.1, 3.61, CREAM, x + 0.42, x + 0.60);
    }
    for x in [3.2, 12.46] {
        tube(k, 8., 6.1, 3.9, EDGE, x, x + 0.24);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (r, filament) in GROUPS
        .iter()
        .map(|r| (r, false))
        .chain(COILS.iter().map(|r| (r, true)))
    {
        let Some(group) = link::group(mesh, g, plots, b'M', *r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        if filament {
            coil(&mut k)
        } else {
            bus(&mut k, r[2])
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_room_static_source_fixtures_preserve_two_locks_panel_stair_and_partial_floor() {
        let p = plans().iter().find(|p| p.map == "MnIceLineRoom").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            56
        );
        for (x, z) in [
            (10, 4),
            (14, 8),
            (15, 9),
            (3, 3),
            (3, 4),
            (15, 3),
            (15, 4),
            (9, 14),
            (9, 15),
            (10, 2),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
