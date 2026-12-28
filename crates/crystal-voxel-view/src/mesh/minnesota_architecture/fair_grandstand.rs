//! Authenticated Fair Grandstand exterior: a navy enamel music marquee,
//! striped projecting canopy, actual ticket-door axis and recessed bays.
//! The 28 x 8 source parcel and original path/door remain unchanged.
use super::*;

const NAVY: Paint = [0.035, 0.060, 0.18];
const BLUE: Paint = [0.055, 0.29, 0.61];
const SKY: Paint = [0.18, 0.53, 0.78];
const IVORY: Paint = [0.94, 0.75, 0.47];
const BRASS: Paint = [0.76, 0.43, 0.12];
const GLASS: Paint = [0.055, 0.28, 0.43];
const MASON: Paint = [0.63, 0.39, 0.23];
const LIGHT: Paint = [0.98, 0.83, 0.48];

/// The native fair atlas uses original 8e..97 courses, rather than the
/// historical johto-normalized facade. Authenticate every source cell.
pub(super) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnStateFairgrounds" || tile.source.metatile_id != 0x8e {
        return None;
    }
    let left = tile.column as usize;
    let top = tile.row as usize;
    let roof = [
        R(0x8e),
        R(0x8f),
        R(0x90),
        R(0x91),
        R(0x92),
        R(0x8f),
        R(0x93),
    ];
    let front = [
        R(0x94),
        R(0x95),
        R(0x95),
        R(0x95),
        R(0x95),
        R(0x96),
        R(0x97),
    ];
    if !course(cells, grid, owner, left, top, &roof)
        || !course(cells, grid, owner, left, top + 4, &front)
    {
        return None;
    }
    let i = (top + 6) * grid.width + left + 2;
    let glyphs =
        [0, 1, grid.width, grid.width + 1].map(|offset| cells[i + offset].source.tile_index);
    if glyphs != [0xca, 0xcb, 0xcc, 0xcd] {
        return None;
    }
    Some(Facade {
        left,
        top,
        width: 28,
        height: 8,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Fair,
    })
}

pub(super) fn applies(owner: &str, door: [i32; 2], site: Facade) -> bool {
    owner == "MnStateFairgrounds"
        && door == [11, 17]
        && site.style == Fair
        && site.width == 28
        && site.height == 8
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let (west, _, north, _) = grid.bounds(site.left, site.top);
    let (_, east, _, south) = grid.bounds(site.left + site.width - 1, site.top + site.height - 1);
    let start = mesh.solid.positions.len();
    let paint_start = paintings.surface.positions.len();
    let entry = site.door as f32 + 1.;
    let snowy = crate::minnesota::snow_at(mesh.snow_ground, "MnStateFairgrounds", [0., 0.]) >= 0.5;
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    venue(&mut h, entry, snowy);
    // Preserve authenticated operating Sky Wheel and flag animation; the
    // original wheel is mounted on the ridge near the real western entry.
    minnesota_skyline::append(
        &mut mesh.solid,
        "MnStateFairgrounds",
        [11, 17],
        [
            (west + east) * 0.5,
            6.75 * grid.tile_height,
            (north + south) * 0.5,
        ],
        grid.tile_height,
    );
    let (x, _, z, _) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    paintings.link_reveal(mesh, start, paint_start, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/fair-grandstand-exterior",
    );
}

fn venue(h: &mut Structure<'_>, entry: f32, snowy: bool) {
    // Render walls from solid masonry rather than the stretched 2D atlas.
    // Front wall is inset; piers and kiosk glazing project within the lot.
    h.block([0.12, 27.88], [0., 4.12], [1.17, 7.85], MASON);
    h.block([0.12, 27.88], [4.12, 5.31], [0.3, 7.7], NAVY);
    h.block([0.18, 27.82], [5.29, 6.55], [0.58, 7.43], BLUE);
    h.block(
        [0.02, 27.98],
        [6.48, 6.75],
        [0.35, 7.68],
        if snowy { [0.86, 0.93, 0.98] } else { SKY },
    );
    // Stone plinth and cornice run through the frontage, except the true door.
    for span in [[0.1, entry - 1.05], [entry + 1.05, 27.9]] {
        h.block(span, [0., 0.34], [0.24, 1.2], IVORY);
        h.block(span, [0.34, 0.52], [0.31, 1.1], BRASS);
    }
    h.block([0.06, 27.94], [3.65, 3.96], [0.25, 1.2], BRASS);
    h.block([0.05, 27.95], [3.94, 4.19], [0.16, 1.2], IVORY);
    // Thin bay piers plus complete glazing. Non-door bays alternate service
    // kiosk shelves and blue reflection panels as in the real 2D façade.
    for i in 0..14 {
        let x = i as f32 * 2. + 1.;
        if (x - entry).abs() < 1.5 {
            continue;
        }
        let l = x - 0.85;
        let r = x + 0.85;
        h.block([l, r], [0.55, 3.32], [0.85, 1.18], NAVY);
        h.block([l + 0.12, r - 0.12], [0.76, 3.12], [0.76, 0.86], GLASS);
        if i % 3 == 1 {
            // Actual reflected light under a layered sash, not a painted decal.
            h.panel(
                [
                    [l + 0.2, 1.0, 0.753],
                    [l + 0.39, 1.0, 0.753],
                    [r - 0.16, 2.76, 0.753],
                    [r - 0.35, 2.76, 0.753],
                ],
                SKY,
            );
            h.block([x - 0.038, x + 0.038], [0.76, 3.12], [0.68, 0.78], NAVY);
        } else {
            h.block([l + 0.12, r - 0.12], [1.04, 1.16], [0.52, 0.81], BRASS);
            for (j, color) in [BRASS, [0.63, 0.09, 0.11], SKY].into_iter().enumerate() {
                let b = l + 0.25 + j as f32 * 0.46;
                h.block(
                    [b, b + 0.30],
                    [1.17, 1.61 + j as f32 * 0.11],
                    [0.57, 0.80],
                    color,
                );
                h.block(
                    [b + 0.07, b + 0.23],
                    [1.61 + j as f32 * 0.11, 1.72 + j as f32 * 0.11],
                    [0.62, 0.76],
                    IVORY,
                );
            }
            h.block([l + 0.12, r - 0.12], [2.95, 3.10], [0.52, 0.78], BRASS);
        }
        for a in [l, r - 0.1] {
            h.block([a, a + 0.10], [0.55, 3.32], [0.45, 0.90], IVORY);
        }
        h.block([l - 0.04, r + 0.04], [0.55, 0.73], [0.38, 0.90], BRASS);
    }
    // Door at original warp, shaded behind columns. No geometry protrudes
    // into the adjacent FLOOR/ticket concourse or shifts actor coordinates.
    h.block([entry - 0.95, entry + 0.95], [0., 3.7], [0.82, 1.2], NAVY);
    for sign in [-1., 1.] {
        let x = entry + sign * 0.94;
        h.block([x - 0.11, x + 0.11], [0., 3.7], [0.24, 0.96], IVORY);
        h.block([x - 0.18, x + 0.18], [0.04, 0.26], [0.19, 0.96], BRASS);
        let x = entry + sign * 0.46;
        h.block([x - 0.39, x + 0.39], [0.12, 3.08], [0.58, 0.84], BLUE);
        h.block([x - 0.29, x + 0.29], [1.40, 2.97], [0.52, 0.59], GLASS);
        h.block([x - 0.32, x + 0.32], [1.18, 1.29], [0.46, 0.61], BRASS);
    }
    h.block(
        [entry - 1.08, entry + 1.08],
        [3.14, 3.38],
        [0.18, 0.94],
        NAVY,
    );
    h.block(
        [entry - 0.82, entry + 0.82],
        [3.22, 3.30],
        [0.10, 0.20],
        LIGHT,
    );
    // Physically sloped blue-and-ivory canopy with individual folded valances.
    for i in 0..56 {
        let a = i as f32 * 0.5 + 0.018;
        let b = a + 0.465;
        let color = if snowy && i % 3 == 0 {
            [0.84, 0.92, 0.97]
        } else if i % 2 == 0 {
            SKY
        } else {
            IVORY
        };
        h.panel(
            [
                [a, 3.82, 0.03],
                [b, 3.82, 0.03],
                [b, 4.34, 1.16],
                [a, 4.34, 1.16],
            ],
            color,
        );
        h.block([a, b], [3.58, 3.82], [0.025, 0.12], color);
    }
    // Upper clerestory stone ribs and alternating navy louvers, visible on
    // either side of the original two-line ornate music marquee.
    for i in 0..14 {
        let x = i as f32 * 2. + 1.;
        h.block([x - 0.77, x + 0.77], [4.35, 6.49], [0.22, 0.60], NAVY);
        h.block([x - 0.78, x - 0.55], [4.35, 6.54], [0.11, 0.43], IVORY);
        h.block([x + 0.55, x + 0.78], [4.35, 6.54], [0.11, 0.43], BRASS);
        for j in 0..8 {
            let y = 4.52 + j as f32 * 0.22;
            h.block([x - 0.53, x + 0.53], [y, y + 0.075], [0.12, 0.25], SKY);
        }
    }
    // Shaped enamel sign: stepped shoulders with brass edge, raised central
    // pediment, warm gold two-line lettering, original musical note motifs.
    h.block([7.35, 20.65], [4.30, 6.26], [0.034, 0.54], BRASS);
    h.block([7.47, 20.53], [4.45, 6.15], [0.012, 0.06], NAVY);
    for (half, bottom, top) in [(5.94, 6.15, 6.54), (5.05, 6.42, 6.82), (3.94, 6.70, 7.08)] {
        h.block(
            [14. - half, 14. + half],
            [bottom + 0.11, top],
            [0.034, 0.54],
            BRASS,
        );
        h.block(
            [14. - half + 0.12, 14. + half - 0.12],
            [bottom, top - 0.12],
            [0.012, 0.06],
            NAVY,
        );
    }
    for j in 0..27 {
        let x = 7.53 + j as f32 * 0.50;
        h.block([x, x + 0.10], [4.35, 4.45], [0.001, 0.013], LIGHT);
    }
    label(
        h,
        [
            " +++  ++++   +++  +   + ++++ ",
            "+     +   + +   + ++  + +   +",
            "+ +++ ++++  +++++ + + + +   +",
            "+   + +  +  +   + +  ++ +   +",
            " +++  +   + +   + +   + ++++ ",
        ],
        5.78,
    );
    label(
        h,
        [
            " ++++ +++++  +++  +   + ++++ ",
            "+       +   +   + ++  + +   +",
            " +++    +   +++++ + + + +   +",
            "    +   +   +   + +  ++ +   +",
            "++++    +   +   + +   + ++++ ",
        ],
        4.73,
    );
    for x in [8.55, 19.45] {
        h.block([x, x + 0.13], [5.13, 5.81], [0., 0.012], LIGHT);
        h.block([x, x + 0.48], [5.72, 5.85], [0., 0.012], LIGHT);
        h.block([x - 0.25, x + 0.12], [5.06, 5.28], [0., 0.012], LIGHT);
    }
    // Return façades have proper framed glazing without new false doorways.
    for d in [2.0, 4.15, 6.3] {
        for x in [0.14, 27.86] {
            h.block(
                [x - 0.015, x + 0.015],
                [1.01, 3.25],
                [d - 0.74, d + 0.74],
                NAVY,
            );
            h.block(
                [x - 0.025, x + 0.025],
                [1.18, 3.03],
                [d - 0.58, d + 0.58],
                GLASS,
            );
            h.block(
                [x - 0.07, x + 0.07],
                [0.94, 1.10],
                [d - 0.8, d + 0.8],
                IVORY,
            );
        }
    }
}

fn label(h: &mut Structure<'_>, rows: [&str; 5], y: f32) {
    for (row, word) in rows.into_iter().enumerate() {
        for (column, c) in word.bytes().enumerate() {
            if c == b'+' {
                let x = 14. - 29. * 0.225 / 2. + column as f32 * 0.225;
                let bottom = y + (4 - row) as f32 * 0.19;
                h.block(
                    [x, x + 0.219],
                    [bottom, bottom + 0.184],
                    [0.0, 0.013],
                    LIGHT,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_grandstand_only_and_all_front_geometry_inside_source_parcel() {
        let site = Facade {
            left: 0,
            top: 0,
            width: 28,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Fair,
        };
        assert!(applies("MnStateFairgrounds", [11, 17], site));
        assert!(!applies("MnStateFairgrounds", [7, 51], site));
        assert!(!applies(
            "MnStateFairgrounds",
            [11, 17],
            Facade { width: 24, ..site }
        ));
        for snowy in [false, true] {
            let mut surface = SurfaceMeshData::default();
            let grid = GridGeometry {
                width: 28,
                height: 8,
                tile_width: 1.,
                tile_height: 1.,
                origin_x: 0.,
                origin_z: 0.,
            };
            venue(
                &mut Structure {
                    surface: &mut surface,
                    grid: &grid,
                    west: 0.,
                    south: 0.,
                },
                3.,
                snowy,
            );
            assert!(surface.positions.len() > 4000);
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|p| p[0] >= 0. && p[0] <= 28. && p[2] <= 0. && p[2] >= -8.)
            );
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite()))
            );
        }
    }
}
