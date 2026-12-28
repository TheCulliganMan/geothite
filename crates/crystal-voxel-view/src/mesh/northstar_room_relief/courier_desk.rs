use super::*;
const WOOD: Paint = [0.45, 0.24, 0.15];
const DARK: Paint = [0.15, 0.10, 0.11];
const TRIM: Paint = [0.66, 0.43, 0.25];
const PAPER: Paint = [0.90, 0.82, 0.61];
const INK: Paint = [0.24, 0.32, 0.46];
const TAN: Paint = [0.68, 0.51, 0.31];
const RECTS: [[usize; 4]; 4] = [[12, 0, 2, 2], [14, 0, 2, 2], [16, 0, 2, 2], [14, 4, 2, 2]];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisCouriersDesk"
        && p.bank == "mn_home_house_minneapoliscouriersdesk"
        && (p.width, p.height) == (20, 8)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0a, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.73, 0.48, 0.31]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.7, 0.7, 15.3], DARK);
    k.block([0.9, 15.1, 0.7, 6.8, 0.9, 15.1], WOOD);
    k.block([0.45, 15.55, 6.8, 7.35, 0.45, 15.55], TRIM);
    for x in [1.7, 8.25] {
        k.block([x, x + 6.05, 1.5, 5.8, 15.1, 15.35], DARK);
        k.block([x + 0.3, x + 5.75, 1.8, 5.5, 15.35, 15.55], WOOD);
        k.block([x + 2., x + 4.05, 4., 4.35, 15.55, 15.8], TRIM);
    }
}
fn overhead_cubby(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 7.35, 14.15, 1.0, 1.5], WOOD);
    for x in [0.65, 7.7, 14.75] {
        k.block([x, x + 0.6, 7.35, 14.15, 1.5, 14.8], WOOD);
    }
    k.block([0.35, 15.65, 14.15, 14.7, 0.7, 15.2], TRIM);
}
fn parcel(k: &mut Kit<'_>, x: f32, z: f32, w: f32, h: f32) {
    k.block([x, x + w, 7.35, 7.35 + h, z, z + 8.8], TAN);
    k.block(
        [x + w * 0.42, x + w * 0.62, 7.35 + h, 7.48 + h, z, z + 8.8],
        TRIM,
    );
    k.block(
        [x + w * 0.42, x + w * 0.62, 7.35, 7.35 + h, z + 8.8, z + 8.9],
        TRIM,
    );
    k.block([x + 0.65, x + w - 0.65, 8.3, 9.7, z + 8.9, z + 9.0], PAPER);
    for i in 0..4 {
        let a = x + 0.85 + i as f32 * 0.52;
        k.block([a, a + 0.17, 8.55, 9.42, z + 9., z + 9.08], INK);
    }
}
fn parcels(k: &mut Kit<'_>) {
    cabinet(k);
    overhead_cubby(k);
    parcel(k, 1.7, 3., 5.4, 4.9);
    parcel(k, 8.65, 3.8, 5.2, 5.65);
}
fn file_boxes(k: &mut Kit<'_>) {
    cabinet(k);
    overhead_cubby(k);
    for (x, c) in [(1.7, TAN), (8.65, INK)] {
        k.block([x, x + 5.5, 7.35, 11.8, 2.2, 13.5], c);
        k.block([x - 0.16, x + 5.66, 11.8, 12.3, 2., 13.65], TRIM);
        k.block([x + 0.7, x + 4.8, 9., 10.7, 13.5, 13.75], PAPER);
        k.block([x + 1.4, x + 4.1, 9.65, 10., 13.75, 13.85], INK);
    }
}
fn envelope(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.block([x, x + 5.2, y, y + 0.24, z, z + 6.7], PAPER);
    let t = y + 0.25;
    let corners = [
        [x + 0.3, t, z + 0.4],
        [x + 4.9, t, z + 0.4],
        [x + 2.6, t, z + 3.65],
        [x + 0.3, t, z + 0.4],
    ];
    k.face([corners[0], corners[2], corners[1], corners[1]], TRIM);
    k.block(
        [x + 2.14, x + 3.06, t, t + 0.09, z + 3.12, z + 3.75],
        [0.57, 0.24, 0.18],
    );
}
fn post(k: &mut Kit<'_>) {
    cabinet(k);
    overhead_cubby(k);
    // Native letter cubbies; angled paper is readable from overhead and aisle.
    for x in [1.7, 8.65] {
        k.block([x, x + 5.5, 7.35, 7.8, 2.4, 14.0], TRIM);
        k.face(
            [
                [x + 0.25, 7.81, 13.7],
                [x + 5.25, 7.81, 13.7],
                [x + 5.25, 12.3, 3.1],
                [x + 0.25, 12.3, 3.1],
            ],
            PAPER,
        );
        k.face(
            [
                [x + 0.6, 7.95, 13.4],
                [x + 4.9, 7.95, 13.4],
                [x + 2.75, 10.3, 8.0],
                [x + 2.75, 10.3, 8.0],
            ],
            TRIM,
        );
        k.block(
            [x + 2.4, x + 3.12, 10.15, 10.4, 7.7, 8.3],
            [0.57, 0.24, 0.18],
        );
    }
}
fn sorting(k: &mut Kit<'_>) {
    cabinet(k);
    for i in 0..4 {
        envelope(k, 1.8 + i as f32 * 0.12, 4.2, 7.35 + i as f32 * 0.24);
    }
    for i in 0..3 {
        let y = 7.35 + i as f32 * 0.58;
        k.block([8.2, 14.3, y, y + 0.16, 2.8, 12.4], INK);
        k.block([8.5, 14.0, y + 0.16, y + 0.48, 3.0, 12.2], PAPER);
        k.block([8.2, 14.3, y + 0.48, y + 0.58, 2.8, 12.4], DARK);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => parcels(&mut k),
            1 => file_boxes(&mut k),
            2 => post(&mut k),
            _ => sorting(&mut k),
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
    fn courier_parcels_sorting_and_service_faces_exact() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisCouriersDesk")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            16
        );
        assert!(owns(p, 12, 1));
        assert!(!owns(p, 12, 2));
        assert!(!owns(p, 18, 1));
        assert!(!owns(p, 14, 6));
        assert!(!owns(p, 2, 7));
    }
}
