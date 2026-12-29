use super::*;
const DARK: Paint = [0.16, 0.18, 0.2];
const WOOD: Paint = [0.48, 0.27, 0.17];
const GOLD: Paint = [0.8, 0.58, 0.31];
const PAPER: Paint = [0.95, 0.87, 0.66];
const BLUE: Paint = [0.26, 0.46, 0.61];
const RED: Paint = [0.62, 0.28, 0.23];
const STEEL: Paint = [0.63, 0.70, 0.72];
const RECTS: [[usize; 4]; 6] = [
    [2, 2, 2, 2],
    [6, 2, 2, 2],
    [2, 4, 2, 2],
    [2, 6, 2, 2],
    [9, 7, 2, 2],
    [14, 4, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 0x1b,
        1 => 0x40,
        2 => 0x43,
        3 => 0x48,
        4 => match (x, z) {
            (9, 7) => 8,
            (10, 7) => 9,
            (9, 8) => 0x0c,
            _ => 0x0d,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulFreightOffice"
        && p.bank == "mn_home_players_house_stpaulfreightoffice"
        && (p.width, p.height) == (16, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.68, 0.62, 0.49]);
    true
}
fn cabinet(k: &mut Kit<'_>, tag: bool) {
    k.block([0.65, 15.35, 0., 0.65, 0.75, 15.2], DARK);
    k.block([0.9, 15.1, 0.65, 5.8, 0.9, 15.05], WOOD);
    k.block([0.5, 15.5, 5.8, 6.3, 0.5, 15.5], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.05, 5.3, 15.05, 15.42], GOLD);
        k.block([x + 0.38, x + 6.12, 1.45, 4.88, 15.42, 15.5], WOOD);
        k.block([x + 2.0, x + 4.5, 3.05, 3.42, 15.50, 15.74], DARK);
    }
    if tag {
        k.block([10.2, 13.1, 1.5, 2.72, 15.5, 15.61], BLUE);
        k.block([10.75, 12.55, 1.7, 2.52, 15.61, 15.66], PAPER);
    }
}
fn envelope(k: &mut Kit<'_>, x: f32, y: f32, z: f32) {
    k.block([x, x + 5.5, y, y + 2.6, z, z + 0.53], PAPER);
    k.face(
        [
            [x, y + 2.6, z + 0.56],
            [x + 2.75, y + 0.95, z + 0.56],
            [x + 5.5, y + 2.6, z + 0.56],
            [x + 5.5, y + 2.6, z + 0.56],
        ],
        GOLD,
    );
    k.block(
        [x + 0.4, x + 1.3, y + 1.62, y + 2.22, z + 0.56, z + 0.62],
        RED,
    );
}
fn mailrack(k: &mut Kit<'_>, rear: bool) {
    cabinet(k, true);
    let height = if rear { 13.9 } else { 11.2 };
    k.block([0.85, 15.15, 6.3, height, 0.9, 1.65], WOOD);
    for x in [0.85, 7.65, 14.35] {
        k.block([x, x + 0.72, 6.3, height, 1.65, 13.7], WOOD);
    }
    k.block([0.85, 15.15, height - 0.44, height, 1.65, 13.75], GOLD);
    for x in [1.85, 8.55] {
        envelope(k, x, 6.57, 9.45);
        envelope(k, x, 6.77, 7.95);
        envelope(k, x, 6.96, 6.45);
    }
    if rear {
        k.block([0.85, 15.15, 9.9, 10.36, 1.65, 13.75], GOLD);
        for x in [1.85, 8.55] {
            envelope(k, x, 10.37, 7.95);
        }
    }
}
fn books(k: &mut Kit<'_>) {
    cabinet(k, false);
    k.block([0.8, 15.2, 6.3, 13.7, 0.9, 1.65], WOOD);
    for x in [0.85, 14.35] {
        k.block([x, x + 0.8, 6.3, 13.7, 1.65, 12.0], WOOD);
    }
    k.block([0.8, 15.2, 13.3, 13.75, 1.65, 12.0], GOLD);
    for i in 0..7 {
        let x = 1.75 + i as f32 * 1.82;
        let color = [BLUE, RED, GOLD][i % 3];
        k.block(
            [x, x + 1.55, 6.3, 11.8 - (i % 3) as f32 * 0.35, 1.7, 7.75],
            color,
        );
        for y in [7.35, 10.1] {
            k.block([x + 0.15, x + 1.4, y, y + 0.16, 7.75, 7.84], PAPER);
        }
    }
}
fn parcel(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.block([x, x + 5.3, y, y + 4.45, z, z + 6.1], GOLD);
    k.block(
        [x + 0.12, x + 5.18, y + 0.12, y + 4.3, z + 0.12, z + 5.98],
        WOOD,
    );
    k.block([x + 2.25, x + 3.05, y + 4.3, y + 4.49, z, z + 6.1], PAPER);
    k.block(
        [x + 2.25, x + 3.05, y + 0.1, y + 4.48, z + 6.1, z + 6.2],
        PAPER,
    );
    k.block(
        [x + 0.6, x + 2.1, y + 4.49, y + 4.55, z + 0.7, z + 2.4],
        PAPER,
    );
    for j in [0.95, 1.4, 1.85] {
        k.block(
            [x + 0.82, x + 1.88, y + 4.55, y + 4.6, z + j, z + j + 0.12],
            DARK,
        );
    }
}
fn weigh_station(k: &mut Kit<'_>) {
    cabinet(k, false);
    parcel(k, 1.2, 4.2, 6.3);
    // The actual freight scale: raised platform and readable dial in
    // metal housing, distinct from a generic desk decoration.
    k.block([8.4, 14.75, 6.3, 6.85, 2.15, 14.0], DARK);
    k.block([8.7, 14.45, 6.85, 8.05, 2.5, 13.65], BLUE);
    k.block([9.1, 14.05, 8.05, 8.4, 3.1, 9.8], STEEL);
    k.block([9.6, 13.55, 8.4, 8.58, 3.65, 9.25], PAPER);
    k.block([11.05, 12.0, 8.05, 11.8, 10.0, 11.1], DARK);
    k.block([9.7, 13.35, 11.1, 13.4, 9.2, 12.1], BLUE);
    k.block([9.96, 13.09, 11.35, 13.12, 12.1, 12.25], PAPER);
    for i in 0..7 {
        let a = std::f32::consts::PI * i as f32 / 6.;
        let p = |r: f32| [11.52 + r * a.cos(), 11.55 + r * a.sin(), 12.28];
        let u = p(1.30);
        let v = p(1.04);
        let dx = -a.sin() * 0.045;
        let dy = a.cos() * 0.045;
        k.face(
            [
                [u[0] - dx, u[1] - dy, u[2]],
                [u[0] + dx, u[1] + dy, u[2]],
                [v[0] + dx, v[1] + dy, v[2]],
                [v[0] - dx, v[1] - dy, v[2]],
            ],
            DARK,
        );
    }
    k.face(
        [
            [11.43, 11.55, 12.31],
            [11.61, 11.55, 12.31],
            [12.12, 12.48, 12.31],
            [12.05, 12.55, 12.31],
        ],
        RED,
    );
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
            0 => mailrack(&mut k, true),
            1 => books(&mut k),
            2 => mailrack(&mut k, false),
            3 => cabinet(&mut k, false),
            4 => weigh_station(&mut k),
            _ => cabinet(&mut k, true),
        };
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_freight_station_and_mail_shelves() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulFreightOffice")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        for (x, z) in [
            (2, 11),
            (3, 11),
            (4, 2),
            (8, 2),
            (12, 2),
            (4, 5),
            (8, 7),
            (9, 9),
            (10, 9),
            (13, 5),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
