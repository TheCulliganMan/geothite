//! Materialized opening-town houses reuse 08/09/1a/11 in the Glacier Rail
//! bank; ordinary Johto recognition never admitted these three buildings.
//! Claim only the complete authenticated source lot at its true address.
use super::*;
#[path = "winona_homes_art.rs"]
mod art;
use art::Kind;
const CEDAR: Paint = [0.43, 0.23, 0.11];
const DARK: Paint = [0.08, 0.048, 0.037];
const IVORY: Paint = [0.78, 0.63, 0.40];
const GLASS: Paint = [0.041, 0.22, 0.28];
const STONE: Paint = [0.52, 0.47, 0.40];
pub(super) fn locate(
    cells: &[&VisualTile],
    g: &GridGeometry,
    t: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnWinona" || t.source.tileset_id.as_ref() != art::BANK || t.source.metatile_id != 8
    {
        return None;
    }
    let left = t.column as usize;
    let top = t.row as usize;
    if left + 8 > g.width || top + 8 > g.height {
        return None;
    }
    for y in 0..8 {
        for x in 0..8 {
            let s = &cells[(top + y) * g.width + left + x].source;
            let (b, g) = art::source(x, y);
            if s.tileset_id.as_ref() != art::BANK
                || s.metatile_id != b
                || s.tile_index != g
                || s.subtile_column as usize != x % 4
                || s.subtile_row as usize != y % 4
            {
                return None;
            }
        }
    }
    Some(Facade {
        left,
        top,
        width: 8,
        height: 8,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Timber,
    })
}
/// Resolve the complete source lot at its actual owner-local coordinates;
/// reserve it before generic live objects or blank atlas walls can claim it.
fn lot(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
) -> Option<Facade> {
    let t = cells.iter().find(|t| {
        let o = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == "MnWinona"
            && [o.x + t.column as i32, o.y + t.row as i32] == origin
    })?;
    let site = locate(cells, g, t, "MnWinona")?;
    (0..site.height)
        .all(|y| {
            (0..site.width).all(|x| {
                let t = cells[(site.top + y) * g.width + site.left + x];
                let o = frame.scenery_grid_origin_at(t.column, t.row);
                frame.scenery_map_at(t.column, t.row) == "MnWinona"
                    && [o.x + t.column as i32, o.y + t.row as i32]
                        == [origin[0] + x as i32, origin[1] + y as i32]
            })
        })
        .then_some(site)
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    for origin in crystal_core::northstar::winona_lots::HOUSE_ORIGINS {
        let Some(s) = lot(frame, cells, g, origin) else {
            continue;
        };
        if (0..s.height).any(|y| (0..s.width).any(|x| reserved[(s.top + y) * g.width + s.left + x]))
        {
            continue;
        }
        for y in s.top..s.top + s.height {
            reserved[y * g.width + s.left..y * g.width + s.left + s.width].fill(true);
        }
    }
}
pub(super) fn append_landmarks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for origin in crystal_core::northstar::winona_lots::HOUSE_ORIGINS {
        let Some(s) = lot(frame, cells, g, origin) else {
            continue;
        };
        if (0..s.height).any(|y| {
            (0..s.width).any(|x| {
                let i = (s.top + y) * g.width + s.left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        }) {
            continue;
        }
        let door = [origin[0] / 2 + 1, origin[1] / 2 + 3];
        if !applies("MnWinona", door, s) {
            continue;
        }
        let snow =
            crate::minnesota::frame_snow_cover(frame, "MnWinona", door.map(|v| v as f32 * 2.))
                >= 0.5;
        // A continuous opaque foundation remains at the old plane under the
        // cutaway only within the original lot. No neighboring street tile,
        // garden or approach is claimed, and no movement data changes.
        for y in s.top..s.top + s.height {
            for x in s.left..s.left + s.width {
                claimed[y * g.width + x] = true;
                let (w, e, n, z) = g.bounds(x, y);
                super::super::append_solid_quad(
                    &mut mesh.solid,
                    [[w, 0., n], [w, 0., z], [e, 0., z], [e, 0., n]],
                    [0., 1., 0.],
                    if snow {
                        [0.83, 0.89, 0.93, 1.]
                    } else {
                        [0.40, 0.38, 0.32, 1.]
                    },
                );
            }
        }
        let mut p = northstar::Paintings::default();
        append(mesh, g, s, &mut p, door, snow);
        p.finish(mesh);
    }
}
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnWinona"
        && art::home(door).is_some()
        && s.style == Timber
        && s.width == 8
        && s.height == 8
        && s.roof_rows == 4
        && s.door == 2
        && !s.double
        && !s.west_sign
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    s: Facade,
    paintings: &mut northstar::Paintings,
    door: [i32; 2],
    snow: bool,
) {
    let Some(kind) = art::home(door) else {
        return;
    };
    let (west, _, _, _) = g.bounds(s.left, s.top);
    let (x, _, z, south) = g.bounds(s.left + s.door + 1, s.top + s.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    shell(&mut h, kind, s.door as f32 + 1., snow, start);
    // Real source actors near these houses are allowed the same exterior
    // building reveal as original authored cottages. Do not force fading;
    // actual live triangle intersection remains the only trigger.
    mesh.coverage_fade_ranges
        .push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}
fn quilt_shell(h: &mut Structure<'_>, door: f32, snow: bool, start: usize) {
    let wood = [0.40, 0.20, 0.12];
    let plaster = [0.69, 0.51, 0.30];
    let aubergine = art::colour(Kind::Quilt);
    h.block([0.18, 7.82], [0., 0.30], [0.18, 7.82], STONE);
    h.block([0.35, 7.65], [0.30, 4.44], [0.61, 7.42], wood);
    // The native upper timber storey has cream infill and dark structural
    // posts, distinct from the lower warm wall and separate roofline.
    h.block([0.50, 7.50], [2.59, 4.27], [0.50, 0.62], plaster);
    for x in [0.45, 2.43, 4.42, 7.53] {
        h.block([x - 0.10, x + 0.10], [0.31, 4.42], [0.38, 0.57], DARK);
    }
    for y in [0.58, 0.93, 1.27, 1.62, 1.96, 2.30] {
        h.block([0.40, 7.60], [y, y + 0.035], [0.57, 0.63], DARK);
    }
    for (y, t) in [(2.40, 2.57), (2.60, 2.69), (4.24, 4.44)] {
        h.block([0.24, 7.76], [y, t], [0.31, 0.66], DARK);
        h.block([0.27, 7.73], [y + 0.025, y + 0.070], [0.28, 0.35], IVORY);
    }
    // Distinct upper windows, lower casements, and the actual almost round
    // wooden entry with an ornamented arched opening at the native pivot.
    for x in [0.97, 1.77, 2.58] {
        window(h, x, 3.06, 4.03, 0.28, 0.48, start);
    }
    window(h, 3.74, 3.06, 4.03, 0.42, 0.48, start);
    window(h, 7.05, 3.10, 4.04, 0.28, 0.48, start);
    window(h, 1.02, 0.93, 2.17, 0.48, 0.58, start);
    window(h, 5.61, 0.94, 2.16, 0.63, 0.58, start);
    h.block(
        [door - 1.03, door + 1.03],
        [0.30, 1.62],
        [0.25, 0.53],
        IVORY,
    );
    h.block([door - 0.78, door + 0.78], [0.33, 1.62], [0.23, 0.38], wood);
    for (q, k) in art::quilt_arch(door) {
        h.panel(q, k);
    }
    window(h, door, 1.29, 1.94, 0.42, 0.24, start);
    h.block(
        [door - 0.51, door + 0.51],
        [0.48, 1.14],
        [0.20, 0.24],
        [0.50, 0.25, 0.105],
    );
    h.block([door + 0.55, door + 0.65], [0.84, 0.94], [0.17, 0.23], GOLD);
    h.block(
        [door - 0.96, door + 0.96],
        [0.06, 0.30],
        [0.07, 0.39],
        STONE,
    );
    // True square compass quilt suspended from a rail with soft cloth folds.
    h.block([4.63, 6.91], [2.25, 4.52], [0.25, 0.32], DARK);
    for (q, k) in art::quilt_sampler() {
        h.panel(q, k);
    }
    h.block([4.59, 6.95], [4.46, 4.58], [0.14, 0.31], CEDAR);
    for x in [4.73, 5.77, 6.81] {
        h.block([x - 0.04, x + 0.04], [4.43, 4.60], [0.13, 0.22], GOLD);
    }
    // Two stories continue on both side elevations; join real hip eaves
    // without a floating cap or exposed interior triangle.
    for x in [0.35, 7.65] {
        let side = x + if x < 1. { -0.055 } else { 0.055 };
        for d in [2.05, 5.73] {
            for (b, t) in [(1.00, 2.16), (3.02, 4.04)] {
                h.block(
                    [side - 0.05, side + 0.05],
                    [b - 0.08, t + 0.08],
                    [d - 0.55, d + 0.55],
                    IVORY,
                );
                h.block(
                    [side - 0.062, side + 0.062],
                    [b, t],
                    [d - 0.44, d + 0.44],
                    GLASS,
                );
            }
        }
        h.block([x - 0.045, x + 0.045], [2.43, 2.60], [0.61, 7.42], DARK);
        for i in 0..14 {
            let a = 0.62 + 6.80 * i as f32 / 14.;
            let b = 0.62 + 6.80 * (i + 1) as f32 / 14.;
            let mut q = [
                [x, 4.44, a],
                [x, art::quilt_roof_y(x, a), a],
                [x, art::quilt_roof_y(x, b), b],
                [x, 4.44, b],
            ];
            if x > 1. {
                q.reverse();
            }
            h.panel(q, wood);
        }
    }
    for (q, k) in art::roof(Kind::Quilt, snow) {
        h.panel(q, k);
    }
    // Left raised small gable in the native plum roof and low back flue.
    let (l, r, c) = (0.84, 2.54, 1.69);
    let y = |x: f32| 5.48 - 0.56 * (x - c).abs();
    h.panel(
        [
            [l, 4.53, 0.60],
            [r, 4.53, 0.60],
            [c, 5.48, 0.60],
            [c, 5.48, 0.60],
        ],
        wood,
    );
    for (a, b) in [(l, c), (c, r)] {
        let q = [
            [a, y(a), 0.48],
            [b, y(b), 0.48],
            [b, y(b), 2.61],
            [a, y(a), 2.61],
        ];
        h.panel(q, aubergine);
        if snow {
            h.panel(q.map(|[x, y, d]| [x, y + 0.075, d]), art::SNOW);
        }
    }
    h.block([6.39, 7.02], [4.71, 5.30], [5.50, 6.21], wood);
    h.block([6.30, 7.11], [5.27, 5.42], [5.42, 6.29], STONE);
    if snow {
        h.block([6.32, 7.09], [5.42, 5.49], [5.44, 6.27], art::SNOW);
    }
    for (l, r) in [(0.40, 1.75), (5.00, 6.23)] {
        h.block([l, r], [0.23, 0.49], [0.17, 0.59], CEDAR);
        for i in 0..4 {
            let x = l + (r - l) * (i as f32 + 0.5) / 4.;
            h.block(
                [x - 0.10, x + 0.10],
                [0.49, 0.63],
                [0.27, 0.53],
                [0.10, 0.27, 0.13],
            );
            h.block(
                [x - 0.07, x + 0.07],
                [0.63, 0.72],
                [0.31, 0.49],
                if snow { art::SNOW } else { [0.75, 0.14, 0.13] },
            );
        }
    }
    h.block([6.45, 7.50], [0.20, 0.48], [0.16, 0.75], CEDAR);
    for (q, k) in art::net_shrub(snow) {
        h.panel(q.map(|[x, y, d]| [x, y * 1.17, d]), k);
    }
}
fn shell(h: &mut Structure<'_>, k: Kind, door: f32, snow: bool, start: usize) {
    if k == Kind::Quilt {
        quilt_shell(h, door, snow, start);
        return;
    }
    let siding = if k == Kind::Net {
        CEDAR
    } else if k == Kind::Quilt {
        [0.52, 0.32, 0.19]
    } else {
        [0.61, 0.53, 0.36]
    };
    h.block([0.18, 7.82], [0., 0.32], [0.18, 7.82], STONE);
    h.block([0.35, 7.65], [0.32, 3.46], [0.61, 7.42], siding);
    for i in 0..9 {
        let y = 0.45 + i as f32 * 0.32;
        h.block([0.34, 7.66], [y, y + 0.025], [0.59, 0.63], DARK);
        h.block([0.34, 7.66], [y, y + 0.025], [7.40, 7.44], DARK);
        for x in [0.35, 7.65] {
            h.block([x - 0.02, x + 0.02], [y, y + 0.025], [0.63, 7.40], DARK);
        }
    }
    if k != Kind::Net {
        for x in [0.35, 7.65] {
            let mut q = [
                [x, 3.46, 0.41],
                [x, art::roof_y(k, 4.), 4.],
                [x, 3.46, 7.59],
                [x, 3.46, 4.],
            ];
            if x > 1. {
                q.reverse();
            }
            h.panel(q, siding);
        }
    } else {
        // Close the narrow hip/eave gap over the two real side walls.
        for x in [0.35, 7.65] {
            for i in 0..14 {
                let a = 0.62 + 6.80 * i as f32 / 14.;
                let b = 0.62 + 6.80 * (i + 1) as f32 / 14.;
                let mut q = [
                    [x, 3.46, a],
                    [x, art::net_roof_y(x, a), a],
                    [x, art::net_roof_y(x, b), b],
                    [x, 3.46, b],
                ];
                if x > 1. {
                    q.reverse();
                }
                h.panel(q, siding);
            }
        }
    }
    for (q, c) in art::roof(k, snow) {
        h.panel(q, c);
    }
    h.block([0.13, 7.87], [3.23, 3.46], [0.12, 0.68], DARK);
    h.block([0.15, 7.85], [3.17, 3.25], [0.13, 0.68], IVORY);
    for x in [0.46, 4.38, 7.54] {
        h.block([x - 0.09, x + 0.09], [0.33, 3.18], [0.31, 0.57], IVORY);
    }
    if k != Kind::Net {
        h.block(
            [door - 0.90, door + 0.90],
            [0.32, 2.83],
            [0.48, 0.67],
            IVORY,
        );
        h.block(
            [door - 0.76, door + 0.76],
            [0.35, 2.65],
            [0.45, 0.55],
            [0.12, 0.27, 0.24],
        );
        window(h, door, 1.47, 2.38, 0.52, 0.43, start);
        h.block([door + 0.54, door + 0.64], [0.98, 1.08], [0.37, 0.45], GOLD);
        window(h, 1.08, 0.94, 2.49, 0.50, 0.59, start);
        window(h, 5.94, 0.94, 2.49, 0.80, 0.59, start);
    } else {
        // Complete rounded source red door, mounted at the true entry.
        h.block(
            [door - 0.91, door + 0.91],
            [0.32, 1.78],
            [0.27, 0.52],
            IVORY,
        );
        h.block(
            [door - 0.70, door + 0.70],
            [0.35, 1.78],
            [0.25, 0.37],
            [0.57, 0.09, 0.055],
        );
        for (q, k) in art::net_arch(door) {
            h.panel(q, k);
        }
        h.block(
            [door - 0.48, door + 0.48],
            [0.55, 1.1],
            [0.22, 0.27],
            [0.41, 0.065, 0.045],
        );
        window(h, door, 1.21, 1.73, 0.47, 0.25, start);
        h.block([door + 0.54, door + 0.64], [0.91, 1.01], [0.20, 0.25], GOLD);
        window(h, 1.08, 0.96, 2.27, 0.49, 0.59, start);
        window(h, 5.62, 0.96, 2.27, 0.65, 0.59, start);
    }
    for x in [0.35, 7.65] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.13, 5.47] {
            h.block(
                [e - 0.05, e + 0.05],
                [1.01, 2.62],
                [d - 0.52, d + 0.52],
                IVORY,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.13, 2.50],
                [d - 0.42, d + 0.42],
                GLASS,
            );
        }
    }
    match k {
        Kind::Net => {
            // Deep wood-framed net spanning the actual upper story, with the
            // two crossed cord directions and warm fishing floats visible.
            h.block([0.70, 6.53], [2.62, 3.34], [0.31, 0.58], DARK);
            h.block(
                [0.79, 6.44],
                [2.69, 3.26],
                [0.25, 0.34],
                [0.42, 0.24, 0.095],
            );
            for q in art::net_lattice() {
                h.panel(q, [0.80, 0.55, 0.20]);
            }
            h.block([0.70, 6.53], [3.25, 3.37], [0.18, 0.29], IVORY);
            h.block([0.70, 6.53], [2.62, 2.70], [0.18, 0.29], CEDAR);
            for i in 0..9 {
                let x = 0.95 + i as f32 * 0.64;
                h.block([x - 0.065, x + 0.065], [3.16, 3.29], [0.16, 0.25], GOLD);
            }
            // The original square left dormer has a tiny dark roof brim and
            // visible blue sash; use matching snow rather than a floating cap.
            h.block([1.16, 2.62], [3.56, 4.49], [1.04, 2.68], siding);
            window(h, 1.89, 3.89, 4.36, 0.48, 1.02, start);
            h.block([1.00, 2.76], [4.49, 4.67], [0.91, 2.81], art::colour(k));
            if snow {
                h.block([1.03, 2.73], [4.67, 4.75], [0.96, 2.76], art::SNOW);
            }
            for (l, r) in [(0.42, 1.75), (4.74, 6.16)] {
                h.block([l, r], [0.22, 0.49], [0.18, 0.60], CEDAR);
                for i in 0..4 {
                    let x = l + (r - l) * (i as f32 + 0.5) / 4.;
                    h.block(
                        [x - 0.10, x + 0.10],
                        [0.49, 0.64],
                        [0.27, 0.53],
                        [0.10, 0.27, 0.13],
                    );
                    if snow {
                        h.block([x - 0.10, x + 0.10], [0.64, 0.70], [0.27, 0.53], art::SNOW);
                    } else {
                        h.block(
                            [x - 0.075, x + 0.075],
                            [0.63, 0.74],
                            [0.31, 0.49],
                            [0.8, 0.18, 0.13],
                        );
                    }
                }
            }
            h.block([6.45, 7.50], [0.20, 0.48], [0.16, 0.75], CEDAR);
            for (q, k) in art::net_shrub(snow) {
                h.panel(q, k);
            }
        }
        Kind::Quilt => unreachable!(),
        Kind::Bird => {
            // Broad native front-cross gable, not a tiny beige dormer. Its
            // source ridge meets the main redrawn roof at exactly 5.52.
            let [l, c, r] = art::BIRD_GABLE;
            h.panel(
                [
                    [l, 3.46, 0.46],
                    [r, 3.46, 0.46],
                    [c, 5.52, 0.46],
                    [c, 5.52, 0.46],
                ],
                [0.26, 0.18, 0.125],
            );
            // Distinct dark teal rake boards with glowing thin cream edges,
            // aligned to the same roof height function and source frontage.
            for (a, b) in [(l, c), (c, r)] {
                let y = art::bird_gable_y;
                h.panel(
                    [
                        [a, y(a) - 0.26, 0.39],
                        [b, y(b) - 0.26, 0.39],
                        [b, y(b) - 0.025, 0.39],
                        [a, y(a) - 0.025, 0.39],
                    ],
                    DARK,
                );
                h.panel(
                    [
                        [a, y(a) - 0.18, 0.36],
                        [b, y(b) - 0.18, 0.36],
                        [b, y(b) - 0.10, 0.36],
                        [a, y(a) - 0.10, 0.36],
                    ],
                    IVORY,
                );
            }
            h.block([l + 0.12, r - 0.12], [3.46, 3.58], [0.32, 0.47], IVORY);
            window(h, c, 3.76, 4.70, 0.57, 0.45, start);
            h.block(
                [c - 0.81, c + 0.81],
                [3.57, 3.72],
                [0.25, 0.45],
                art::colour(k),
            );
            // Two small slatted panels preserve the actual warm cedar facade
            // and central blue attic glazing without a flat beige triangle.
            for x in [c - 0.91, c + 0.91] {
                h.block([x - 0.045, x + 0.045], [3.58, 4.05], [0.36, 0.46], IVORY);
            }
        }
    }
    // All three original buildings have a restrained roof flue.
    h.block([6.46, 7.05], [3.90, 4.85], [5.56, 6.22], CEDAR);
    h.block([6.35, 7.16], [4.80, 4.98], [5.47, 6.31], STONE);
    if snow {
        h.block([6.38, 7.13], [4.98, 5.05], [5.50, 6.28], art::SNOW);
    }
}
fn window(h: &mut Structure<'_>, x: f32, b: f32, t: f32, r: f32, d: f32, start: usize) {
    h.block(
        [x - r - 0.08, x + r + 0.08],
        [b - 0.08, t + 0.08],
        [d - 0.025, d + 0.09],
        IVORY,
    );
    let first = h.surface.positions.len();
    h.block([x - r, x + r], [b, t], [d - 0.06, d - 0.01], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([x - 0.04, x + 0.04], [b, t], [d - 0.08, d - 0.04], DARK);
    h.block(
        [x - r, x + r],
        [(b + t) * 0.5 - 0.03, (b + t) * 0.5 + 0.03],
        [d - 0.08, d - 0.04],
        DARK,
    );
}

#[cfg(test)]
mod tests {
    use super::super::tests::render;
    use super::*;
    use crate::mesh::tests as fixture;

    #[test]
    fn native_house_reveal_registers_exact_geometry_and_only_real_ray_hits() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Timber,
        };
        for door in [[19, 13], [7, 15], [21, 7]] {
            for snow in [false, true] {
                let mut mesh = TerrainMeshData::default();
                let mut paintings = northstar::Paintings::default();
                append(&mut mesh, &g, site, &mut paintings, door, snow);
                assert_eq!(mesh.coverage_fade_ranges, mesh.solid.cutaway_ranges);
                assert_eq!(mesh.coverage_fade_ranges, mesh.depth_coverage_solid_ranges);
                let range = mesh.coverage_fade_ranges[0].clone();
                let (_, mut groups) = crate::occluder_fade::prepare(mesh.solid);
                assert_eq!(groups.len(), 1);
                crate::occluder_fade::use_source_depth_coverage_fade(&mut groups, &[range.clone()]);
                crate::occluder_fade::use_building_reveal(&mut groups, &[range]);
                assert_eq!(
                    crate::occluder_fade::prepared_reveal_policies(&groups),
                    vec![(false, true, 0.18_f32.to_bits())]
                );
                let group = &groups[0];
                // Genuine nearby actor behind the solid side needs a reveal;
                // the same camera/actor line on the unobstructed west path does not.
                assert!(crate::occluder_fade::prepared_source_blocks(
                    group,
                    Vec3::new(28., 80., 128.),
                    Vec3::new(28., 16., -16.)
                ));
                assert!(!crate::occluder_fade::prepared_source_blocks(
                    group,
                    Vec3::new(-16., 80., 128.),
                    Vec3::new(-16., 16., -16.)
                ));
            }
        }
    }
    #[test]
    fn complete_native_glacier_lots_render_once_and_reject_corrupted_source() {
        let (width, height) = (64usize, 56usize);
        let count = width * height;
        let mut blank = fixture::source_with_tile(1, 0, 0, 6);
        blank.tileset_id = art::BANK.into();
        let mut sources = vec![blank; count];
        let doors = [[19usize, 13usize], [7, 15], [21, 7]];
        for [x, y] in doors {
            let (l, t) = (2 * x - 2, 2 * y - 6);
            for cy in 0..8 {
                for cx in 0..8 {
                    let (b, g) = art::source(cx, cy);
                    let mut s = fixture::source_with_tile(b, (cx % 4) as u8, (cy % 4) as u8, g);
                    s.tileset_id = art::BANK.into();
                    sources[(t + cy) * width + l + cx] = s;
                }
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = "MnWinona".into();
        let reserved = vec![false; count];
        let (mesh, claimed) = render(&frame, &reserved);
        assert_eq!(claimed.iter().filter(|&&v| v).count(), 192);
        assert_eq!(mesh.rigid_buildings.len(), 3);
        // Actual production path reserves the complete source before lower
        // priority atlas owners, and early append makes the late route a no-op.
        let grid = GridGeometry {
            width,
            height,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let mut early = TerrainMeshData {
            authored_cells: vec![None; count],
            footing_heights: vec![0.; count],
            ..Default::default()
        };
        let mut reservations = vec![false; count];
        let mut early_claimed = vec![false; count];
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        reserve(&frame, &cells, &grid, &mut reservations);
        assert_eq!(reservations.iter().filter(|v| **v).count(), 192);
        append_landmarks(&mut early, &frame, &cells, &grid, &mut early_claimed);
        assert_eq!(early.rigid_buildings.len(), 3);
        assert_eq!(early_claimed, reservations);
        let mut p = northstar::Paintings::default();
        let mut late = vec![false; count];
        super::super::append_facades(
            &mut early,
            &frame,
            &cells,
            &vec![CellShape::Flat; count],
            &grid,
            &mut late,
            &early_claimed,
            &mut p,
        );
        assert_eq!(early.rigid_buildings.len(), 3);
        assert!(!late.contains(&true));
        frame.tiles[(2 * 13 - 6) * width + 2 * 19 - 2]
            .source
            .tile_index = 1;
        assert_eq!(
            render(&frame, &reserved).1.iter().filter(|&&v| v).count(),
            128
        );
        frame.map_id = "MnRochester".into();
        assert!(!render(&frame, &reserved).1.contains(&true));
    }
}
