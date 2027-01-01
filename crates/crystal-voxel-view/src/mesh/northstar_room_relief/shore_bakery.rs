//! Route 11 bakery. Keep the lake, iron stove, reader's table, till and
//! return on the exact quarters used by the classic shop and its scripts.
use super::{
    GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, VisualWorldFrame, finish, link, plans,
};

pub(super) mod walls;

const DARK: Paint = [0.072, 0.029, 0.025];
const CEDAR: Paint = [0.31, 0.105, 0.048];
const MAPLE: Paint = [0.59, 0.26, 0.088];
const HONEY: Paint = [0.83, 0.455, 0.125];
const BUTTER: Paint = [0.98, 0.715, 0.325];
const CREAM: Paint = [0.96, 0.844, 0.603];
const TEAL: Paint = [0.035, 0.223, 0.213];
const MINT: Paint = [0.13, 0.49, 0.41];
const JAM: Paint = [0.57, 0.047, 0.076];
const PLUM: Paint = [0.204, 0.042, 0.176];
const BLUE: Paint = [0.062, 0.074, 0.25];
const IRON: Paint = [0.043, 0.055, 0.081];
const STEEL: Paint = [0.24, 0.32, 0.378];
const SKY: Paint = [0.298, 0.63, 0.816];
const LAKE: Paint = [0.069, 0.322, 0.504];

pub(super) fn plan() -> Plan {
    Plan {
        map: "MnNorthShorePieShop".into(),
        bank: "mn_shore_bakery".into(),
        width: 8,
        height: 8,
        style: "shore-bakery".into(),
        // The published sheet assigns 41..4b to the redrawn cafe blocks.
        // Only the pie table retains its old address, 40. D is a fixture,
        // f is continuous floor and both entrance tiles stay native.
        rows: [
            "41D41D42D42D43D43D44D44D",
            "41f41f42f42f43f43f44D44f",
            "45D45f40D40D46f46f47D47f",
            "45D45f40D40D46f46f47D47f",
            "48f48f49f49f48f48f4aD4af",
            "48f48f49f49f48f48f4aD4aD",
            "45D45f4bf4bf48f48f49f49f",
            "45D45f4b.4b.48f48f49f49f",
        ]
        .map(str::to_owned)
        .into(),
    }
}

// The same boards continue underneath cutaway furniture. Never use the
// source top-down drawings as a second set of objects on the floor.
pub(super) fn boards(k: &mut Kit<'_>) {
    let first = k.mesh.solid.positions.len();
    let (x, z) = (k.plot.x, k.plot.z);
    let wood = [
        [0.52, 0.27, 0.13],
        [0.61, 0.337, 0.167],
        [0.575, 0.296, 0.138],
    ];
    k.block([0., 16., 0., 0.055, 0., 16.], CEDAR);
    for row in 0..3 {
        let t = row as f32 * 16. / 3.;
        let course = z * 3 + row;
        let end = (course * 7 + 3) % 32;
        let color = wood[course % 3];
        let joint = end % 16;
        if end / 16 == x % 2 && joint > 1 {
            let edge = joint as f32;
            k.block([0., edge - 0.07, 0.055, 0.1, t, t + 5.19], color);
            k.block(
                [edge + 0.07, 16., 0.055, 0.1, t, t + 5.19],
                wood[(course + 1) % 3],
            );
        } else {
            k.block([0., 16., 0.055, 0.1, t, t + 5.19], color);
        }
    }
    k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

// The passive arrival square is a warp, so it is never claimed by relief.
// Continue the floor finish on the native landing without changing its
// source, footing, collision or the two exit arrows immediately below.
pub(super) fn landing(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    if frame.map_id.as_ref() != "MnNorthShorePieShop"
        || !frame.boundary_warps.iter().any(|w| w.x == 3 && w.y == 6)
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| s.x == 8 && s.y == 8)
    {
        return;
    }
    let (Ok(column), Ok(row)) = (
        usize::try_from(6 - frame.grid_origin.x),
        usize::try_from(12 - frame.grid_origin.y),
    ) else {
        return;
    };
    if column + 1 >= g.width || row + 1 >= g.height {
        return;
    }
    let mut present = [false; 4];
    for tile in &frame.tiles {
        let (x, z) = (tile.column as usize, tile.row as usize);
        if !(column..column + 2).contains(&x) || !(row..row + 2).contains(&z) {
            continue;
        }
        let s = &tile.source;
        if s.tileset_id.as_ref() != "mn_shore_bakery"
            || s.metatile_id != 0x4b
            || usize::from(s.subtile_column) != 2 + x - column
            || usize::from(s.subtile_row) != z - row
        {
            return;
        }
        present[(z - row) * 2 + x - column] = true;
    }
    if !present.into_iter().all(|cell| cell) {
        return;
    }
    let Some(plan) = plans().iter().position(|p| p.style == "shore-bakery") else {
        return;
    };
    let plot = Plot {
        column,
        row,
        x: 3,
        z: 6,
        role: b'f',
        plan,
    };
    if plot
        .indices(g.width)
        .iter()
        .any(|&i| mesh.authored_cells[i].is_some())
    {
        return;
    }
    boards(&mut link::model(
        mesh,
        g,
        &[&plot],
        finish(&plans()[plan].style),
    ));
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(plan) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if plan.style != "shore-bakery" {
        return;
    }
    let mut place = |bounds, draw: fn(&mut Kit<'_>)| {
        let Some(group) = link::group(mesh, g, plots, b'D', bounds) else {
            return;
        };
        let mut k = link::model(mesh, g, &group, finish(&plan.style));
        k.scale[0] = g.tile_width / 8.;
        k.scale[2] = g.tile_height / 8.;
        let start = k.mesh.solid.positions.len();
        draw(&mut k);
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        k.mesh
            .solid
            .cutaway_ranges
            .push(start..k.mesh.solid.positions.len());
    };
    place([0, 0, 2, 1], pantry);
    place([2, 0, 4, 1], window);
    place([6, 0, 2, 1], awning);
    place([0, 2, 1, 2], stove);
    place([2, 2, 2, 2], table);
    place([6, 1, 1, 4], counter);
    place([6, 5, 2, 1], till);
    place([0, 6, 1, 2], plant);
}

fn rim(k: &mut Kit<'_>, x: f32, y: f32, z: f32, radius: f32, height: f32, paint: Paint) {
    k.ring(
        [x, z],
        &[
            (radius, y, paint),
            (radius, y + height, paint),
            (0., y + height, paint),
        ],
    );
}

pub(super) fn pie(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32, filling: Paint) {
    k.ring(
        [x, z],
        &[
            (r * 0.72, y, TEAL),
            (r * 1.14, y + 0.55, CREAM),
            (r * 1.14, y + 0.9, CREAM),
            (r * 0.74, y + 0.9, CEDAR),
            (r, y + 2.15, HONEY),
            (r, y + 2.7, BUTTER),
            (r * 0.84, y + 2.7, filling),
            (r * 0.83, y + 2.45, filling),
            (0., y + 2.45, filling),
        ],
    );
    // Interleaved strips over the filling, with a fluted baked edge.
    for i in 0..16 {
        let angle = std::f32::consts::TAU * i as f32 / 16.;
        rim(
            k,
            x + angle.cos() * r * 0.92,
            y + 2.4,
            z + angle.sin() * r * 0.92,
            r * 0.125,
            0.49,
            if i % 2 == 0 { HONEY } else { BUTTER },
        );
    }
    for i in -2..=2 {
        let d = i as f32 * 0.32 * r;
        let span = ((r * 0.87).powi(2) - d * d).sqrt();
        let w = r * 0.064;
        k.block(
            [x - span, x + span, y + 2.44, y + 2.71, z + d - w, z + d + w],
            HONEY,
        );
        k.block(
            [x + d - w, x + d + w, y + 2.48, y + 2.83, z - span, z + span],
            BUTTER,
        );
    }
}

pub(super) fn preserve(k: &mut Kit<'_>, x: f32, y: f32, z: f32, color: Paint) {
    k.ring(
        [x, z],
        &[
            (1.58, y, color),
            (1.9, y + 0.4, color),
            (1.9, y + 3.8, color),
            (1.45, y + 4.5, HONEY),
            (1.76, y + 4.6, HONEY),
            (1.76, y + 5.35, BUTTER),
            (0., y + 5.35, BUTTER),
        ],
    );
    k.block(
        [x - 0.95, x + 0.95, y + 1.2, y + 3., z + 1.71, z + 1.94],
        CREAM,
    );
    k.block(
        [x - 1.15, x - 0.8, y + 3., y + 3.8, z + 1.49, z + 1.71],
        CREAM,
    );
}

fn cupboard(k: &mut Kit<'_>, width: f32) {
    k.block([0., width, 0., 29., 1., 4.], CEDAR);
    k.block([0., width, 0., 8., 3., 13.], TEAL);
    k.block([0., width, 8., 9., 3., 14.], MAPLE);
    for x in [0., width - 1.7] {
        k.block([x, x + 1.7, 0., 29., 3.8, 10.], MAPLE);
    }
    for x in [1., 16.5] {
        k.block([x, x + 14.5, 1., 7., 13., 13.35], MINT);
        k.block([x + 0.8, x + 13.7, 1.8, 6.2, 13.35, 13.6], TEAL);
        k.block([x + 6., x + 8., 5.1, 6., 13.6, 14.1], HONEY);
    }
    k.block([0., width, 28.6, 30., 1., 10.4], DARK);
    k.block([0., width, 30., 30.7, 1., 10.4], MAPLE);
}

fn pantry(k: &mut Kit<'_>) {
    cupboard(k, 32.);
    k.block([1.3, 30.7, 17., 18.4, 4., 11.5], MAPLE);
    for (i, color) in [BLUE, JAM, PLUM, BLUE, JAM].into_iter().enumerate() {
        preserve(k, 5. + i as f32 * 5.45, 18.4, 7.8, color);
    }
    for (i, color) in [CREAM, BUTTER, CREAM].into_iter().enumerate() {
        let x = 5.8 + 9.6 * i as f32;
        k.ring(
            [x, 8.5],
            &[
                (2.6, 9., color),
                (3.5, 12., color),
                (2.8, 15., color),
                (1.7, 15.8, JAM),
                (1.7, 16.4, CEDAR),
                (0., 16.4, CEDAR),
            ],
        );
        k.block([x - 1.3, x + 1.3, 11.5, 13.5, 11.45, 12.02], TEAL);
    }
}

fn awning(k: &mut Kit<'_>) {
    cupboard(k, 32.);
    for (i, color) in [PLUM, JAM, BLUE].into_iter().enumerate() {
        pie(k, 6. + i as f32 * 10., 9., 9., 3.75, color);
    }
    for i in 0..8 {
        let x = i as f32 * 4.;
        let c = if i % 2 == 0 { HONEY } else { CREAM };
        k.face(
            [
                [x, 28.5, 4.],
                [x, 24., 14.],
                [x + 4., 24., 14.],
                [x + 4., 28.5, 4.],
            ],
            c,
        );
        k.block([x, x + 4., 21.7, 24., 13.4, 14.1], c);
        k.block([x + 0.5, x + 3.5, 20.9, 21.7, 13.4, 14.1], c);
    }
}

fn window(k: &mut Kit<'_>) {
    k.block([0., 64., 0., 30., 1., 4.], CEDAR);
    k.block([0., 64., 30., 30.7, 1., 10.4], MAPLE);
    k.block([0., 64., 7., 28., 4., 5.], SKY);
    k.block([0., 64., 16., 20., 5., 5.15], [0.93, 0.63, 0.37]);
    k.block([0., 64., 7., 16., 5., 5.4], LAKE);
    // Stepped, distant headlands, pines, glints on the water, one sail.
    for (i, h) in [
        6., 4., 5., 3., 2., 1., 0., 0., 0., 0., 0., 0., 2., 3., 4., 5.,
    ]
    .into_iter()
    .enumerate()
    {
        let x = i as f32 * 4.;
        if h > 0. {
            k.block([x, x + 4., 15., 16. + h, 5.16, 5.56], [0.08, 0.197, 0.32]);
            for d in [0.25, 2.25] {
                k.face(
                    [
                        [x + d, 15., 5.65],
                        [x + d + 1.8, 15., 5.65],
                        [x + d + 0.9, 18. + h, 5.65],
                        [x + d + 0.9, 18. + h, 5.65],
                    ],
                    TEAL,
                );
            }
        }
        let y = 9. + ((i * 3) % 5) as f32;
        k.block([x, x + 3.25, y, y + 0.34, 5.45, 5.65], SKY);
    }
    k.block([35., 45., 12., 13., 5.7, 6.], JAM);
    k.block([36., 44., 11.3, 12., 5.7, 6.], DARK);
    k.block([40., 40.42, 13., 23., 5.7, 6.], DARK);
    k.face(
        [
            [34.8, 14., 6.],
            [39.6, 14., 6.],
            [39.6, 22.8, 6.],
            [39.6, 22.8, 6.],
        ],
        CREAM,
    );
    k.face(
        [
            [41., 14., 6.],
            [45., 14., 6.],
            [41., 20., 6.],
            [41., 20., 6.],
        ],
        BUTTER,
    );
    for x in [0., 15.3, 31.3, 47.3, 62.6] {
        k.block([x, x + 1.4, 6., 29., 4., 7.4], DARK);
        k.block([x, x + 0.61, 6., 29., 7.4, 7.6], MAPLE);
    }
    k.block([0., 64., 27., 29., 4., 8.5], DARK);
    k.block([0., 64., 6., 7.7, 4., 10.5], MAPLE);
    for i in 0..8 {
        let x = i as f32 * 8.;
        k.block([x + 0.12, x + 7.88, 0., 6., 4., 5.8], TEAL);
    }
    for x in [8., 56.] {
        k.block([x - 0.24, x + 0.24, 23., 30., 8., 8.5], DARK);
        k.ring(
            [x, 8.4],
            &[
                (0.1, 19.7, CREAM),
                (1.8, 20.5, BUTTER),
                (2.85, 21., HONEY),
                (2.85, 21.6, TEAL),
                (0.97, 24., DARK),
                (0., 24., DARK),
            ],
        );
    }
}

fn counter(k: &mut Kit<'_>) {
    k.block([1.5, 14.5, 0., 1.8, 0., 64.], DARK);
    k.block([1., 15., 1.8, 10.6, 0., 64.], TEAL);
    for i in 0..4 {
        let z = 16. * i as f32;
        k.block([0.65, 1., 2.5, 9.7, z + 1., z + 15.], MINT);
        k.block([0.5, 0.65, 3.2, 9., z + 1.8, z + 14.2], TEAL);
    }
    k.block([0., 16., 10.6, 11.6, 0., 64.], CEDAR);
    k.block([0., 16., 11.6, 12.4, 0., 64.], MAPLE);
    for x in [0.5, 14.8] {
        k.block([x, x + 0.7, 12.4, 12.53, 0., 64.], HONEY);
    }
    // The baker's line of sight is through the open part of the counter.
    k.block([1.9, 14., 12.4, 13., 1., 29.], DARK);
    k.block([2.3, 13.6, 13., 13.4, 1.4, 28.6], CREAM);
    for z in [2., 27.] {
        for x in [10.2, 13.5] {
            k.block([x, x + 1., 13.4, 19.5, z, z + 1.], HONEY);
        }
    }
    pie(k, 6., 13.4, 8., 4.1, BLUE);
    pie(k, 6., 13.4, 21., 4.1, JAM);
    k.block([9.7, 15., 19.5, 20.15, 1.8, 28.2], MAPLE);
    for (i, color) in [JAM, BLUE, PLUM, JAM].into_iter().enumerate() {
        preserve(k, 12.4, 20.15, 5.8 + i as f32 * 6., color);
    }
    // White paper, pencil and brass service bell.
    k.block([5., 12., 12.4, 12.6, 32., 37.], CREAM);
    for z in [33., 34., 35.] {
        k.block([6., 10., 12.6, 12.7, z, z + 0.31], CEDAR);
    }
    k.block([11., 11.5, 12.65, 12.9, 32., 37.7], JAM);
    rim(k, 7., 12.4, 45., 2.6, 0.64, DARK);
    k.ring(
        [7., 45.],
        &[
            (2.38, 13., HONEY),
            (2.28, 14., HONEY),
            (1.43, 15.2, BUTTER),
            (0.47, 15.6, DARK),
            (0.42, 16.1, HONEY),
            (0., 16.1, HONEY),
        ],
    );
    pie(k, 8., 12.4, 56., 4.72, PLUM);
}

fn till(k: &mut Kit<'_>) {
    k.block([1., 31., 0., 1.8, 0., 14.5], DARK);
    k.block([1., 31., 1.8, 10.6, 0., 15.], TEAL);
    k.block([0., 32., 10.6, 11.6, 0., 16.], CEDAR);
    k.block([0., 32., 11.6, 12.4, 0., 16.], MAPLE);
    for x in [2., 16.5] {
        k.block([x, x + 13.5, 2.5, 9.6, 15., 15.4], MINT);
        k.block([x + 0.7, x + 12.8, 3.2, 8.9, 15.4, 15.6], TEAL);
        k.block([x + 5.6, x + 7.9, 7., 8., 15.6, 15.95], HONEY);
    }
    k.block([2., 14., 12.4, 14.2, 2., 13.], IRON);
    k.block([2.5, 13.5, 14.2, 15., 2.5, 12.7], STEEL);
    k.block([3., 13., 15., 20.3, 2.6, 6.8], IRON);
    k.block([4., 12., 16.1, 19.5, 6.8, 7.], TEAL);
    for x in [6., 8., 10.] {
        k.block([x, x + 1.15, 17., 18.6, 7., 7.15], MINT);
    }
    for row in 0..2 {
        for i in 0..5 {
            let (x, z) = (3.6 + i as f32 * 1.85, 8. + row as f32 * 2.);
            k.block(
                [x, x + 1.4, 15., 15.72, z, z + 1.5],
                if i == 4 { HONEY } else { CREAM },
            );
        }
    }
    for y in [12.4, 14.6] {
        k.block([18., 30., y, y + 2., 2., 14.], CREAM);
        k.block([17.6, 30.4, y + 1.5, y + 2.15, 1.6, 14.4], BUTTER);
    }
    k.block([23.3, 24.7, 12.4, 16.8, 1.5, 14.5], JAM);
    k.block([17.6, 30.4, 16.8, 16.95, 7., 8.4], JAM);
}

fn stove(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.8, 0., 32.], STEEL);
    k.block([0.4, 15.6, 0.8, 1.5, 1., 31.6], IRON);
    k.block([0.8, 15.2, 1.5, 15., 5., 26.], TEAL);
    k.block([0.2, 15.8, 14.5, 16., 4., 27.], IRON);
    k.block([1.6, 14.4, 3., 12.8, 26., 27.], HONEY);
    k.block([2.3, 13.7, 3.7, 12.1, 27., 27.6], IRON);
    k.block([3., 13., 4.5, 10., 27.6, 27.8], [0.68, 0.069, 0.012]);
    for (i, h) in [2., 4., 3., 5., 2.].into_iter().enumerate() {
        let x = 3.3 + i as f32 * 1.9;
        k.block([x, x + 1.66, 4.7, 4.7 + h, 27.8, 28.1], HONEY);
        k.block([x + 0.37, x + 1.29, 4.7, 4.7 + h * 0.6, 28.1, 28.3], BUTTER);
    }
    k.block([3., 13., 10.8, 11.5, 27.5, 28.6], STEEL);
    rim(k, 5., 16., 8., 2.55, 16., IRON);
    for y in [16., 24., 31.5] {
        rim(k, 5., y, 8., 2.97, 0.9, STEEL);
    }
    rim(k, 8., 16., 20., 5.1, 0.4, STEEL);
    k.ring(
        [8., 20.],
        &[
            (3.4, 16.4, JAM),
            (4.1, 18., JAM),
            (3.8, 20., JAM),
            (2.4, 21.5, CREAM),
            (1.45, 21.9, IRON),
            (0., 22.7, DARK),
        ],
    );
    k.block([11., 14., 19.2, 20.7, 19., 21.], JAM);
    for x in [5., 10.] {
        k.block([x, x + 1., 20., 24., 19.5, 20.5], IRON);
    }
    k.block([5., 11., 23.5, 24.5, 19.5, 20.5], DARK);
}

fn table(k: &mut Kit<'_>) {
    for x in [2., 27.] {
        for z in [2., 27.] {
            k.block([x, x + 3., 0., 10., z, z + 3.], CEDAR);
            k.block([x - 0.2, x + 3.2, 1., 2., z - 0.2, z + 3.2], HONEY);
        }
    }
    k.block([2., 30., 7.5, 10., 2., 30.], CEDAR);
    k.block([0.5, 31.5, 10., 11.7, 0.5, 31.5], MAPLE);
    k.block([1., 31., 11.7, 11.97, 1., 31.], CREAM);
    // Gingham runner folded over the near edge.
    for i in 0..8 {
        let x = 4. + 3. * i as f32;
        let rose = [0.84, 0.30, 0.25];
        for j in 0..10 {
            let z = 1. + 3. * j as f32;
            let col = [CREAM, rose, JAM][i % 2 + j % 2];
            k.block([x, x + 3., 11.97, 12.13, z, z + 3.], col);
        }
        k.block(
            [x, x + 3., 7., 12.1, 31.5, 31.8],
            if i % 2 == 0 { rose } else { JAM },
        );
        k.block(
            [x, x + 3., 5.8, 7., 31.5, 31.8],
            if i % 2 == 0 { CREAM } else { rose },
        );
    }
    rim(k, 13.7, 12.13, 15., 11., 0.63, TEAL);
    pie(k, 13.7, 12.76, 15., 9.15, BLUE);
    k.block([22., 29., 12.13, 12.38, 19., 28.], CREAM);
    for z in [21., 23., 25.] {
        k.block([23., 27.5, 12.38, 12.46, z, z + 0.51], DARK);
    }
    k.block([25., 29.2, 12.46, 12.67, 18.6, 20.], JAM);
}

fn plant(k: &mut Kit<'_>) {
    k.block([1.7, 14.3, 0., 1., 1., 30.5], DARK);
    k.block([2.1, 13.9, 1., 2., 1.35, 30.15], MAPLE);
    for z in [3., 15.5, 28.] {
        k.block([2.1, 13.9, 2., 2.28, z, z + 0.85], HONEY);
    }
    k.ring(
        [8., 21.],
        &[
            (3.3, 2., CEDAR),
            (5., 6.7, MAPLE),
            (5.3, 7., HONEY),
            (5.3, 8., DARK),
            (0., 8., DARK),
        ],
    );
    rim(k, 8., 8., 21., 0.89, 8., CEDAR);
    rim(k, 8., 2., 8., 4.9, 4., TEAL);
    rim(k, 8., 6., 8., 5.2, 0.6, HONEY);
    for (x, h, z, r, color) in [
        (8., 8., 8., 5.7, [0.18, 0.44, 0.125]),
        (5., 11., 20., 4.5, TEAL),
        (10.5, 13., 22., 4.8, [0.12, 0.36, 0.087]),
        (8., 16., 19., 5.4, [0.31, 0.53, 0.09]),
    ] {
        k.ring(
            [x, z],
            &[
                (1., h - 2., TEAL),
                (r, h, color),
                (r * 0.86, h + 3., color),
                (r * 0.49, h + 5., color),
                (0., h + 5., color),
            ],
        );
    }
}
