//! Native Capitol archive and lending-room joinery. All physical pieces are
//! anchored to original WALL, BOOKSHELF, WINDOW, RADIO or desk cells.
use super::*;
const DARK: Paint = [0.12, 0.078, 0.06];
const WALNUT: Paint = [0.40, 0.23, 0.125];
const OAK: Paint = [0.58, 0.40, 0.22];
const BRASS: Paint = [0.73, 0.52, 0.21];
const PAPER: Paint = [0.81, 0.73, 0.55];
const STONE: Paint = [0.65, 0.62, 0.52];
const GLASS: Paint = [0.23, 0.43, 0.50];
fn variant(p: &Plan) -> Option<usize> {
    match p.map.as_str() {
        "MnStPaulArchiveAnnex" => Some(0),
        "MnStPaulCapitolArchive" => Some(1),
        "MnStPaulCapitolLibrary" => Some(2),
        _ => None,
    }
}
fn accent(i: usize) -> Paint {
    [[0.30, 0.43, 0.40], [0.48, 0.18, 0.17], [0.23, 0.36, 0.49]][i]
}
fn paint(k: &mut Kit<'_>, start: usize) {
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    let Some(i) = variant(p) else {
        return false;
    };
    if k.plot.role != b'W' && !(i == 2 && k.plot.role == b'V') {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    if i == 2 {
        // The two-square exterior band is the thickness of the classic
        // wall. The paneled shell follows its inner edge. Keep the low
        // bays beneath the back windows as real built-in cupboards.
        if k.plot.z == 2 && (2..14).contains(&k.plot.x) {
            k.block([0., 16., 0., 0.8, 0., 16.], DARK);
            k.block([0.2, 15.8, 0.8, 8., 0., 15.6], WALNUT);
            for x in [0.8, 8.2] {
                k.block([x, x + 7., 1.35, 7.6, 15.6, 15.8], accent(i));
                k.block([x + 2.5, x + 4.5, 6.3, 6.9, 15.8, 16.], BRASS);
            }
            k.block([0., 16., 8., 8.4, 0., 16.], BRASS);
            k.block([0., 16., 8.4, 9., 0., 16.], OAK);
        }
        paint(k, start);
        return true;
    }
    let back = k.plot.z < 2;
    let h = if back {
        if k.plot.z == 0 { 27. } else { 19. }
    } else if k.plot.z + 2 >= p.height {
        2.8
    } else {
        5.5
    };
    k.block([0., 16., 0., 1.6, 0., 16.], DARK);
    k.block(
        [0., 16., 1.6, h - 0.8, 0.4, 15.6],
        if back { STONE } else { WALNUT },
    );
    k.block([0., 16., h - 0.8, h, 0., 16.], BRASS);
    if back {
        // Tall civic cladding, not a wall of scaled furniture icons.
        k.block([0.7, 15.3, 4.4, h - 2.2, 15.6, 15.8], WALNUT);
        k.front([1., 15., 5.0, h - 2.8, 15.81]);
        for x in [0.25, 14.9] {
            k.block([x, x + 0.82, 3.7, h - 1.5, 15.65, 15.98], OAK);
        }
        k.block([0., 16., 3.7, 4.3, 15.6, 15.99], BRASS);
    }
    paint(k, start);
    true
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if variant(p) != Some(2) || (p.width, p.height) != (16, 12) {
        return;
    }
    // The document stand occupies the east face of the middle bay.
    for (bounds, aisle) in [
        ([2, 2, 2, 4], stacks::Aisle::East),
        ([8, 2, 2, 2], stacks::Aisle::EastWest),
        ([8, 4, 2, 2], stacks::Aisle::West),
        ([8, 6, 2, 2], stacks::Aisle::EastWest),
        ([12, 2, 2, 6], stacks::Aisle::West),
    ] {
        let Some(group) = link::group(mesh, g, plots, b'S', bounds) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let first = k.mesh.solid.positions.len();
        stacks::case(&mut k, aisle, 20.6);
        k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        k.mesh
            .solid
            .cutaway_ranges
            .push(first..k.mesh.solid.positions.len());
    }
    for bounds in [[3, 7, 2, 2], [10, 4, 1, 2]] {
        let Some(group) = link::group(mesh, g, plots, b'D', bounds) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let first = k.mesh.solid.positions.len();
        let study = bounds[2] == 2;
        let height = if study { 8.3 } else { 10.6 };
        for x in [1., 13.6] {
            for z in [1.5, 13.1] {
                k.block([x, x + 1.4, 0., height - 0.8, z, z + 1.4], WALNUT);
                k.block([x, x + 1.4, 0.3, 1.1, z, z + 1.4], BRASS);
            }
        }
        k.block([0.7, 15.3, height - 2., height - 0.4, 1., 15.], DARK);
        k.block([0.35, 15.65, height - 0.7, height, 0.4, 15.6], WALNUT);
        k.block([1., 15., height, height + 0.08, 1.1, 14.9], BRASS);
        k.block(
            [1.16, 14.84, height + 0.08, height + 0.16, 1.26, 14.74],
            accent(2),
        );
        k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        if study {
            stacks::object(&mut k, "lamp", [3.45, height + 0.16, 3.95], 0.95);
            stacks::object(&mut k, "stack", [11.4, height + 0.16, 4.], 0.95);
            stacks::object(&mut k, "book", [8., height + 0.16, 10.8], 1.23);
        } else {
            stacks::object(&mut k, "paper", [8., height + 0.16, 5.], 0.98);
            stacks::object(&mut k, "ledger", [8., height + 0.16, 11.], 0.88);
        }
        k.mesh
            .solid
            .cutaway_ranges
            .push(first..k.mesh.solid.positions.len());
    }
}
fn shelf(k: &mut Kit<'_>, p: &Plan, i: usize) {
    if i == 2 {
        k.block([0., 16., 0., 0.09, 0., 16.], WALNUT);
        return;
    }
    let rear = k.plot.z <= 1;
    let upper = k.plot.z % 2 == 0 && p.role(k.plot.x, k.plot.z + 1) == b'S';
    let h = if rear {
        18.
    } else if k.plot.z >= 8 {
        9.8
    } else {
        11.5
    };
    let a = accent(i);
    k.block([0.35, 15.65, 0., 0.85, 0.35, 15.65], DARK);
    k.block([1., 15., 0.85, h - 0.65, 0.9, 2.5], WALNUT);
    for x in [0.55, 14.25] {
        k.block([x, x + 1.2, 0.8, h - 0.65, 1.7, 15.1], OAK);
    }
    // Adjacent upper source quadrant is the same cabinet carcass, not
    // a second freestanding bookcase with a duplicated row of volumes.
    if upper {
        k.block([1., 15., 0.85, h - 0.65, 2.5, 15.1], WALNUT);
        k.block([0.2, 15.8, h - 0.65, h, 0.7, 15.35], BRASS);
        return;
    }
    let levels = if rear { 3 } else { 2 };
    for level in 0..levels {
        let y = 1.0 + (h - 1.7) * level as f32 / levels as f32;
        let next = 1.0 + (h - 1.7) * (level + 1) as f32 / levels as f32;
        k.block([0.65, 15.35, y, y + 0.55, 1.0, 15.0], OAK);
        for j in 0..3 {
            let x = 2.1 + j as f32 * 4.15;
            match i {
                0 => {
                    // Annex intake: bound paper bundles and labeled boxes.
                    let top = next - 0.8;
                    k.block(
                        [x, x + 3.5, y + 0.55, top, 3.5, 12.9],
                        if j == 1 { PAPER } else { a },
                    );
                    k.block(
                        [x + 0.55, x + 2.95, top - 0.72, top - 0.35, 12.9, 13.0],
                        PAPER,
                    );
                    k.block(
                        [x + 0.25, x + 3.25, top - 0.10, top + 0.08, 3.2, 13.1],
                        DARK,
                    );
                }
                _ => {
                    // Capital custody: calibrated locked record drawers.
                    let top = next - 0.1;
                    k.block([x, x + 3.5, y + 0.55, top, 3.5, 14.2], WALNUT);
                    k.block([x + 0.22, x + 3.28, y + 0.8, top - 0.16, 14.2, 14.31], a);
                    k.block(
                        [x + 0.86, x + 2.65, top - 1.06, top - 0.78, 14.31, 14.61],
                        BRASS,
                    );
                }
            }
        }
    }
    k.block([0.2, 15.8, h - 0.65, h, 0.7, 15.35], BRASS);
}

pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    let Some(i) = variant(p) else {
        return false;
    };
    let start = k.mesh.solid.positions.len();
    match k.plot.role {
        b'S' => shelf(k, p, i),
        // The library's source windows are set in the paneled rear wall.
        b'V' if i == 2 => return wall(k, p),
        b'V' => {
            // Source window, framed daylight rather than wall-sized decal.
            k.block([0., 16., 0., 3.4, 0., 16.], WALNUT);
            k.block([0., 16., 3.4, 20.5, 1., 4.], STONE);
            k.block([1., 15., 5., 19., 4., 4.25], GLASS);
            k.front([1.5, 14.5, 5.5, 18.5, 4.27]);
            for x in [0.9, 7.75, 14.6] {
                k.block([x, x + 0.45, 5., 19., 4.3, 4.8], OAK);
            }
            k.block([0., 16., 4.4, 5., 2.9, 5.2], BRASS);
        }
        b'R' => {
            k.block([1., 15., 0., 5.4, 1., 15.], WALNUT);
            k.block([2., 14., 5.4, 10., 3., 13.], DARK);
            k.front([3., 13., 6., 9.3, 13.01]);
            k.block([5., 5.5, 9.7, 12.6, 6., 6.6], BRASS);
        }
        b'D' if i == 2 => k.block([0., 16., 0., 0.08, 0., 16.], WALNUT),
        _ => return false,
    }
    paint(k, start);
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_archive_fixture_counts() {
        for (name, expected) in [
            ("MnStPaulArchiveAnnex", 61),
            ("MnStPaulCapitolArchive", 67),
            ("MnStPaulCapitolLibrary", 136),
        ] {
            let p = plans().iter().find(|p| p.map == name).unwrap();
            let mut count = 0;
            for y in 0..p.height {
                for x in 0..p.width {
                    if p.role(x, y) != b'.' {
                        count += 1;
                    }
                }
            }
            assert_eq!(count, expected);
            for x in [2, 3] {
                assert_eq!(p.role(x, 11), b'.');
            }
        }
    }
}
