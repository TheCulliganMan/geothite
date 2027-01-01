use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, bakehouse, plans, trade_walls};

const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 10] = [
    [2, 2, 2, 2],
    [4, 2, 2, 2],
    [8, 2, 2, 2],
    [7, 7, 2, 2],
    [12, 6, 2, 2],
    [16, 2, 4, 2],
    [20, 2, 2, 2],
    [22, 2, 2, 2],
    [16, 6, 4, 2],
    [20, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 7,
        1 => 0x0f,
        2 => 0x1b,
        3 => match (x, z) {
            (7, 7) => 8,
            (8, 7) => 9,
            (7, 8) => 0x0c,
            _ => 0x0d,
        },
        4 => 0x49,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthCommunityKitchen"
        && p.bank == "mn_home_players_house_duluthcommunitykitchen"
        && (p.width, p.height) == (26, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.25]);
    true
}
const SILL: Paint = [0.34, 0.49, 0.48];
const PALE: Paint = [0.69, 0.76, 0.68];
const PANEL: Paint = [0.49, 0.60, 0.56];
const GLASS: Paint = [0.35, 0.46, 0.57];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..25).contains(&x))
        || ((x == 1 || x == 24) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..25).contains(&x)))
        || (z == 2 && [6, 7, 10, 11, 12, 13].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            6 | 7 => 1,
            10 | 11 => 0x40,
            12 | 13 => 5,
            _ => 0,
        }
    } else {
        0
    }
}
fn shell_source(p: &Plan) -> bool {
    source(p)
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| !shell_coord(x, z) || p.cell(x, z) == Some((wall_id(x, z), b'W')))
        })
}
fn rear_wall(k: &mut Kit<'_>) {
    // Source row one is a blocked continuous framed rear perimeter.
    // Raise the actual architectural wall behind (not over) the
    // refrigerator, shelves and prep stations. Front/side cutaway
    // heights remain independent and unchanged.
    k.block([0., 16., 0., 2.1, 4.5, 15.9], SILL);
    k.block([0., 16., 2.1, 8.0, 4.5, 15.2], PANEL);
    k.block([0., 16., 8.0, 29.45, 4.5, 15.2], PANEL);
    k.block([0., 16., 29.45, 31.2, 4.0, 15.8], SILL);
    k.block([0., 16., 31.2, 31.7, 4.0, 15.85], PALE);
    k.block([0., 16., 7.35, 8.0, 15.2, 15.75], PALE);
    k.block([0., 16., 2.1, 2.65, 15.2, 15.8], PALE);
    for x in [1.0, 8.0, 15.0] {
        k.block([x - 0.26, x + 0.26, 2.65, 7.35, 15.2, 15.58], SILL);
    }
    // Tall framed upper panel: actual quiet pale plaster, with
    // restrained rails and no oversized raster or added signage.
    k.block([0.65, 15.35, 8.55, 28.95, 15.2, 15.33], SILL);
    k.block([1.2, 14.8, 9.1, 28.4, 15.33, 15.42], PALE);
    k.block([1.72, 14.28, 9.65, 27.85, 15.42, 15.52], PANEL);
    // Thin crown course, continuous across all original blocks.
    k.block([0., 16., 28.95, 29.45, 15.2, 15.75], PALE);
}
fn side_wall(k: &mut Kit<'_>, west: bool) {
    let (a, b) = if west { (11.3, 16.) } else { (0., 4.7) };
    k.block([a, b, 0., 0.9, 0., 16.], SILL);
    k.block([a, b, 0.9, 4.15, 0., 16.], PANEL);
    k.block([a, b, 4.15, 4.74, 0., 16.], PALE);
    let (i, j) = if west { (15.45, 16.) } else { (0., 0.55) };
    for z in [1.5, 7.75, 14.0] {
        k.block([i, j, 1.1, 4.15, z, z + 0.38], SILL);
    }
}
fn front_wall(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.85, 0., 4.9], SILL);
    k.block([0., 16., 0.85, 2.7, 0., 4.9], PANEL);
    k.block([0., 16., 2.7, 3.25, 0., 5.3], PALE);
    for x in [1.4, 7.8, 14.2] {
        k.block([x, x + 0.4, 0.85, 2.7, 4.9, 5.2], SILL);
    }
}
fn window_wall(k: &mut Kit<'_>, x: usize) {
    // The lavender scenic picture/window motifs formerly extruded as giant
    // cabinet banners are now thin framed glazing and carved wall ornaments.
    // All six authentic wall/window cells have explicit individual owners.
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    if [6, 7, 10, 11].contains(&x) {
        k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.9], WOOD);
        k.block([1.15, 14.85, 9.8, 17.1, 2.9, 3.08], GLASS);
        k.block([1.35, 14.65, 12.05, 12.21, 3.08, 3.15], PALE);
        for a in [1.35, 7.75, 14.15] {
            k.block([a, a + 0.5, 9.8, 17.1, 3.08, 3.53], PALE);
        }
        k.block([0.5, 15.5, 9.0, 9.5, 2.2, 3.65], SILL);
        for a in [2.0, 8.45] {
            k.face(
                [
                    [a, 10.15, 3.18],
                    [a + 5.9, 10.15, 3.18],
                    [a + 3.0, 13.8, 3.18],
                    [a + 3.0, 13.8, 3.18],
                ],
                [0.27, 0.36, 0.45],
            );
        }
        k.block([0.65, 15.35, 17.1, 17.65, 2.2, 3.5], PALE);
    } else {
        k.block([2.4, 13.6, 9.35, 17.15, 2.2, 2.8], WOOD);
        k.block([2.85, 13.15, 9.8, 16.7, 2.8, 2.95], RED);
        if x == 12 {
            k.block([7.7, 8.3, 10.6, 15.85, 2.95, 3.18], GOLD);
            for a in [4.25, 7.75, 11.25] {
                k.block([a, a + 0.55, 12.25, 14.55, 2.95, 3.2], GOLD);
                k.block([a - 0.5, a + 1.05, 14.55, 15.2, 2.95, 3.22], PAPER);
            }
            k.block([4.25, 11.8, 12.0, 12.55, 2.95, 3.25], GOLD);
        } else {
            k.block([5.25, 10.2, 11.05, 14.55, 2.95, 3.2], GOLD);
            k.block([10.2, 12.05, 12.0, 14.0, 2.95, 3.18], GOLD);
            k.block([10.2, 11.45, 12.4, 13.6, 3.18, 3.27], RED);
        }
    }
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [6, 7, 10, 11, 12, 13].contains(&x) => window_wall(k, x),
        (_, 1) => rear_wall(k),
        (_, 10) => front_wall(k),
        (x, _) => side_wall(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        trade_walls::station(mesh, g, plots, b'D', rect, |k| bakehouse::kitchen(k, i));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_shared_kitchen_and_volunteer_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthCommunityKitchen")
            .unwrap();
        assert!(source(p));
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            68
        );
        assert!(
            !shell_coord(8, 10)
                && !shell_coord(9, 10)
                && !shell_coord(8, 11)
                && !shell_coord(9, 11)
                && !shell_coord(14, 2)
                && !shell_coord(15, 2)
        );
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            52
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [(16, 4), (20, 4), (8, 11), (9, 11), (17, 8), (22, 8), (7, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
