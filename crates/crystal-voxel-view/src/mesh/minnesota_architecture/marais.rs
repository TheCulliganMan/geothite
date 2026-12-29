//! Grand Marais waterfront. The sail loft and two cottages retain
//! their painted shop signs on the garden gates beside the original doors.

use bevy::prelude::{Vec2, Vec3};

use super::{
    COPPER, Facade, GOLD, GridGeometry, Harbor, IRON, OXIDE, Paint,
    SLATE, STONE, Structure, TIMBER, TerrainMeshData, Timber,
};
use crate::city_lights;
use crate::mesh::{self, atlas_art, northstar};

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    address: [i32; 2],
    paintings: &mut northstar::Paintings,
) -> bool {
    let (metal, rise) = match (site.style, address, site.width, site.height, site.door) {
        (Timber, [6, 7], 12, 8, 4) => (COPPER, 2.42),
        (Timber, [9, 15], 8, 8, 2) => (OXIDE, 2.56),
        (Harbor, [27, 15], 8, 8, 2) => (COPPER, 2.03),
        _ => return false,
    };
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let bottom = site.top + site.height;
    let (west, _, _, south) = grid.bounds(site.left, bottom - 1);
    let mut house = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    if !waterfront(&mut house, site, paintings) {
        street(&mut house, site, paintings, metal, rise);
    }
    porch_lamp(&mut house, site.door as f32 - 0.625, start);
    // An orbiting camera may meet a side wall, the upper lantern, the back
    // of the roof or a painted doorway first. Keep all of them on one reveal.
    let (x, _, z, _) = grid.bounds(site.left + site.door + 1, bottom - 1);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    mesh::atlas_houses::plinth(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        matches!(site.style, Timber | Harbor),
    );
    mesh::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/street-front",
    );
    true
}

// The props and streets share the same axes. Only the placement distance
// runs north from the lot's southern boundary, just like Structure::block.
fn model(
    house: &mut Structure<'_>,
    key: &str,
    [x, y, d]: [f32; 3],
    [sx, sy, sz]: [f32; 3],
    yaw: f32,
) -> bool {
    let (u, v) = (house.grid.tile_width, house.grid.tile_height);
    atlas_art::append(
        house.surface,
        key,
        [house.west + x * u, y * v, house.south - d * v],
        [sx * u, sy * v, sz * v],
        yaw,
    )
}

#[expect(
    clippy::approx_constant,
    reason = "the post height fits the brass collar"
)]
fn lamp_post(house: &mut Structure<'_>, x: f32) {
    house.block([x - 0.22, x + 0.22], [0., 0.33], [0.74, 1.18], IRON);
    house.block([x - 0.087, x + 0.087], [0.31, 3.14], [0.88, 1.06], IRON);
    house.block([x - 0.13, x + 0.13], [3.1, 3.22], [0.84, 1.1], GOLD);
    // Real harbor lantern: four dark iron corner bars over a warm glazed
    // chamber; peaked copper cap and brass finial, not a bare pole.
    house.block([x - 0.27, x + 0.27], [3.19, 3.30], [0.68, 1.26], IRON);
    let start = house.surface.positions.len();
    house.block([x - 0.20, x + 0.20], [3.30, 3.83], [0.76, 1.18], GOLD);
    let end = house.surface.positions.len();
    city_lights::mark_window(house.surface, start..end, start, false);
    for a in [x - 0.24, x + 0.19] {
        for z in [0.72, 1.17] {
            house.block([a, a + 0.05], [3.27, 3.86], [z, z + 0.05], IRON);
        }
    }
    house.block([x - 0.29, x + 0.29], [3.83, 3.94], [0.66, 1.28], IRON);
    house.panel(
        [
            [x - 0.28, 3.94, 0.66],
            [x + 0.28, 3.94, 0.66],
            [x + 0.08, 4.19, 0.96],
            [x - 0.08, 4.19, 0.96],
        ],
        COPPER,
    );
    house.panel(
        [
            [x + 0.28, 3.94, 1.28],
            [x - 0.28, 3.94, 1.28],
            [x - 0.08, 4.19, 0.98],
            [x + 0.08, 4.19, 0.98],
        ],
        COPPER,
    );
    house.panel(
        [
            [x - 0.28, 3.94, 1.28],
            [x - 0.28, 3.94, 0.66],
            [x - 0.08, 4.19, 0.96],
            [x - 0.08, 4.19, 0.98],
        ],
        COPPER,
    );
    house.panel(
        [
            [x + 0.28, 3.94, 0.66],
            [x + 0.28, 3.94, 1.28],
            [x + 0.08, 4.19, 0.98],
            [x + 0.08, 4.19, 0.96],
        ],
        COPPER,
    );
    house.block([x - 0.065, x + 0.065], [4.18, 4.29], [0.91, 1.03], GOLD);
}

fn waterfront(
    house: &mut Structure<'_>,
    site: Facade,
    paintings: &mut northstar::Paintings,
) -> bool {
    // The three-bay field station occupies the broad lodge. The artist's
    // cottage and the fisher's boat doors stay on their respective streets.
    let (key, scale, depth) = match (site.style, site.width) {
        (Timber, 12) => ("inn", [2.05, 2.03, 1.91], 3.4),
        (Timber, 8) => ("cottage", [1.47, 1.94, 1.82], 3.1),
        (Harbor, 8) => ("boathouse", [1.47, 1.87, 1.82], 3.1),
        _ => return false,
    };
    let x = site.door as f32 + 1.;
    let center = [x, 0., 1.12 + depth * scale[2] * 0.5];
    if !model(house, key, center, scale, 0.) {
        return false;
    }
    for (d, h) in [(0.34, 0.09), (0.79, 0.15), (1.24, 0.22)] {
        house.block([x - 1., x + 1.], [0., h], [d, d + 0.45], STONE);
    }
    lamp_post(house, x - 1.625);
    let width = site.width as f32;
    for (a, b) in [(0.82, 0.86), (x + 1.68, 0.84), (width - 1.14, 0.88)] {
        model(house, "flowers", [a, 0.023, b], [1.08, 1.48, 1.04], 0.);
    }
    // Two small enamel panels share one post. The lower band shows the
    // original frontage. The upper emblem uses the same two source cells
    // as the painted pediment on the other side of the street.
    let cx = width - 1.44;
    house.block([cx - 0.14, cx + 0.14], [0., 1.24], [0.69, 0.93], TIMBER);
    house.block([cx - 0.93, cx + 0.93], [0.87, 3.48], [0.55, 0.99], IRON);
    house.block([cx - 1., cx + 1.], [3.42, 3.56], [0.47, 1.04], GOLD);
    house.block([cx - 0.91, cx + 0.91], [1.65, 1.73], [0.5, 0.97], GOLD);
    house.trade_sign(
        &mut paintings.surface,
        [site.left + site.door, site.top + 2],
        [cx - 0.79, cx + 0.79],
        [1.78, 3.36],
        0.54,
    );
    let g = house.grid;
    let [a, b] = [cx - 0.81, cx + 0.81].map(|c| house.west + c * g.tile_width);
    let [low, high] = [0.98, 1.59].map(|h| h * g.tile_height);
    let front = house.south - 0.54 * g.tile_height;
    let (u0, _, v0, _) = g.uv(site.left, site.top + 4);
    let (_, u1, _, v1) = g.uv(site.left + site.width - 1, site.top + 7);
    mesh::append_quad(
        &mut paintings.surface,
        [
            [a, low, front],
            [b, low, front],
            [b, high, front],
            [a, high, front],
        ],
        Vec3::Z.to_array(),
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        mesh::TEXTURED_SHADE,
    );
    true
}

// The bracket bites into the jamb even on the narrower keeper's porch.
// Keep the glass beside the painted doorway and under the shelter of the eave.
fn porch_lamp(house: &mut Structure<'_>, x: f32, owner: usize) {
    house.block([x - 0.25, x + 0.45], [3.02, 3.1], [0.38, 1.08], IRON);
    let glass = house.surface.positions.len();
    house.block([x - 0.16, x + 0.16], [2.48, 3.02], [0.43, 0.74], GOLD);
    city_lights::mark_window(
        house.surface,
        glass..house.surface.positions.len(),
        owner,
        false,
    );
    house.block([x - 0.22, x + 0.22], [2.38, 2.48], [0.39, 0.79], IRON);
}

fn paint(
    house: &Structure<'_>,
    site: Facade,
    paintings: &mut northstar::Paintings,
    side: [f32; 2],
    source_rows: [f32; 2],
    heights: [f32; 2],
    depth: f32,
) {
    let grid = house.grid;
    let [lo, hi] = heights.map(|y| y * grid.tile_height);
    let front = house.south - depth * grid.tile_height;
    let [x0, x1] = side.map(|x| house.west + x * grid.tile_width);
    let [u0, u1] = side.map(|x| (site.left as f32 + x) / grid.width as f32);
    let [v0, v1] = source_rows.map(|y| (site.top as f32 + y) / grid.height as f32);
    mesh::append_quad(
        &mut paintings.surface,
        [
            [x0, lo, front],
            [x1, lo, front],
            [x1, hi, front],
            [x0, hi, front],
        ],
        Vec3::Z.to_array(),
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}

fn street(
    house: &mut Structure<'_>,
    site: Facade,
    paintings: &mut northstar::Paintings,
    metal: Paint,
    rise: f32,
) {
    let width = site.width as f32;
    let left = site.door as f32;
    let wall = [0.56, width - 0.56];
    let glass = [0.05, 0.29, 0.4];
    let owner = house.surface.positions.len();
    house.block(wall, [0., 4.], [0.93, 7.36], TIMBER);
    // Rows 61..64 of the illustration are pavement and a doorstep. Keep
    // those horizontal and carry the side foundation around the front.
    house.block(wall, [0., 0.375], [0.82, 1.05], SLATE);
    house.block([left - 0.14, left + 2.14], [0., 0.4], [0.38, 1.08], STONE);
    paint(house, site, paintings, wall, [4., 7.625], [0.375, 4.], 0.91);
    // Glazed returns and a low fieldstone sill on the alley sides. Keep the
    // window frame inside the drip edge on both sides of the building.
    for x in [0.56, width - 0.56] {
        house.block([x - 0.13, x + 0.13], [0., 0.39], [0.74, 7.46], SLATE);
        for d in [0.86, 4.12, 7.24] {
            house.block(
                [x - 0.12, x + 0.12],
                [0.24, 4.],
                [d - 0.12, d + 0.12],
                metal,
            );
        }
        for d in [2.48, 5.7] {
            let first = house.surface.positions.len();
            house.block(
                [x - 0.06, x + 0.06],
                [1.19, 2.99],
                [d - 0.87, d + 0.87],
                glass,
            );
            for i in first..house.surface.positions.len() {
                if house.surface.normals[i][0] * (x - width * 0.5) > 0. {
                    house.surface.uvs[i] = [owner as f32 / 16_777_216., city_lights::UV_BASE];
                }
            }
            for y in [1.16, 2.45, 3.] {
                house.block(
                    [x - 0.115, x + 0.115],
                    [y - 0.045, y + 0.045],
                    [d - 0.94, d + 0.94],
                    STONE,
                );
            }
            house.block(
                [x - 0.1, x + 0.1],
                [1.16, 3.],
                [d - 0.045, d + 0.045],
                STONE,
            );
        }
    }
    roof(house, width, rise, metal);
    // The door-centred panel folds over the drip edge. Keep the bottom
    // of the sign in front of the roof even at shallow camera angles.
    house.block([left - 0.1, left + 2.1], [3.84, 5.88], [0.35, 0.77], metal);
    paint(
        house,
        site,
        paintings,
        [left, left + 2.],
        [2., 4.],
        [3.94, 5.78],
        0.33,
    );
    if site.style == Harbor {
        life_ring(house, 6.125, 1.625, 0.78);
    } else if site.style == Timber {
        // The loft flies a forked signal pennant. The smaller studio has
        // an enamel-capped flue over its stove instead.
        let peak = 4.14 + rise;
        if site.width == 12 {
            porch_lamp(house, left + 2.5, owner);
            // The field station's chart counter fits under the east window.
            for x in [7., 10.5] {
                house.block([x - 0.11, x + 0.11], [0.21, 0.56], [0.52, 1.03], IRON);
            }
            house.block([6.52, 10.98], [0.53, 0.71], [0.38, 1.03], COPPER);
            house.block([6.56, 10.94], [0.7, 0.77], [0.41, 1.01], STONE);
            house.block([5.89, 6.11], [peak - 0.12, peak + 2.05], [3.9, 4.1], IRON);
            house.block([5.84, 6.16], [peak + 1.97, peak + 2.18], [3.84, 4.16], GOLD);
            for (lo, hi, tip, color) in [(0.61, 1.22, 0.52, STONE), (1.22, 1.86, 1.79, OXIDE)] {
                let flag = [
                    [6., peak + lo, 4.],
                    [8.28, peak + tip - 0.09, 3.63],
                    [8.28, peak + tip + 0.09, 3.63],
                    [6., peak + hi, 4.],
                ];
                house.panel(flag, color);
                house.panel([flag[3], flag[2], flag[1], flag[0]], color);
            }
        } else {
            house.block([5.11, 6.02], [4., peak + 0.39], [4.67, 5.62], OXIDE);
            house.block([5., 6.13], [peak + 0.37, peak + 0.57], [4.56, 5.73], STONE);
            house.block([5.27, 5.86], [peak + 0.55, peak + 0.7], [4.81, 5.48], IRON);
        }
    }
}

// Clip all four slopes toward a short ridge. The roll at each course
// softens the silhouette, with the steeper upper surfaces catching light.
fn roof(house: &mut Structure<'_>, width: f32, rise: f32, metal: Paint) {
    let course = |height: f32, t: f32| {
        let x = 0.38 + 2.54 * t;
        let d = 0.38 + 3.43 * t;
        [
            [x, height, d],
            [width - x, height, d],
            [width - x, height, 8. - d],
            [x, height, 8. - d],
        ]
    };
    let mut rim = course(3.89, 0.);
    house.panel([rim[3], rim[2], rim[1], rim[0]], IRON);
    for (y, t, color) in [
        (4.09, 0., metal),
        (4.14, 0., STONE),
        (4.14 + rise * 0.12, 0.18, IRON),
        (4.14 + rise * 0.41, 0.44, [0.09, 0.15, 0.21]),
        (4.14 + rise * 0.74, 0.71, SLATE),
        (4.14 + rise * 0.96, 0.92, [0.16, 0.25, 0.34]),
        (4.14 + rise, 1., metal),
    ] {
        let next = course(y, t);
        for i in 0..4 {
            let j = (i + 1) % 4;
            house.panel([rim[i], rim[j], next[j], next[i]], color);
        }
        rim = next;
    }
    house.panel(rim, metal);
}

fn life_ring(house: &mut Structure<'_>, x: f32, y: f32, d: f32) {
    let point = |i: usize, radius: f32| {
        let (s, c) = (std::f32::consts::TAU * (i % 16) as f32 / 16.).sin_cos();
        [x + radius * c, y + radius * s, d]
    };
    for i in 0..16 {
        let a = point(i, 0.71);
        let b = point(i + 1, 0.71);
        let inner = point(i, 0.39);
        let next = point(i + 1, 0.39);
        let color = if i % 4 == 0 { STONE } else { OXIDE };
        house.panel([a, b, next, inner], color);
        house.panel(
            [
                inner,
                next,
                [next[0], next[1], d + 0.17],
                [inner[0], inner[1], d + 0.17],
            ],
            color,
        );
        house.panel(
            [[a[0], a[1], d + 0.17], [b[0], b[1], d + 0.17], b, a],
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, Vec2, Vec3};
    use crystal_render_api::VisualWorldFrame;

    use crate::interior_cutaway::CutawayUniform;
    use crate::mesh::TerrainMeshData;
    use crate::mesh::minnesota_architecture::tests as architecture;
    use crate::mesh::tests as fixture;

    fn drawing<const N: usize>(courses: &[[u16; N]], [x, y]: [i32; 2]) -> VisualWorldFrame {
        let width = N * 4;
        let height = courses.len() * 4;
        let door = if N == 3 { 4 } else { 2 };
        let glyphs = if courses[0][0] == 0x22 {
            [[0x27, 0x28], [0x29, 0x2a]]
        } else {
            [[0x37, 0x38], [0x39, 0x3a]]
        };
        let mut sources = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let glyph = if y >= height - 2 && (door..door + 2).contains(&x) {
                    glyphs[y + 2 - height][x - door]
                } else {
                    0x06
                };
                sources.push(fixture::source_with_tile(
                    courses[y / 4][x / 4],
                    (x % 4) as u8,
                    (y % 4) as u8,
                    glyph,
                ));
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = "MnGrandMarais".into();
        frame.grid_origin = IVec2::new(2 * x - door as i32, 2 * y + 2 - height as i32);
        frame
    }

    fn check_lot(frame: &VisualWorldFrame) -> TerrainMeshData {
        let (mesh, claimed) = architecture::render(frame, &vec![false; frame.tiles.len()]);
        assert!(claimed.into_iter().all(|c| c));
        assert_eq!(mesh.cutaway_links.len(), 1);
        assert_eq!(mesh.rigid_paint[0].doorway, mesh.rigid_buildings[0].doorway);
        let door = mesh.rigid_buildings[0].doorway;
        assert!(
            crate::city_lights::collect(&mesh.solid)
                .iter()
                .any(|light| {
                    light.direction.truncate() == Vec3::Z
                        && light.position.x < door.x - 8.
                        && light.position.z > door.y
                }),
            "missing west porch light"
        );
        // The nearest legal step is eight world units beyond each lot edge.
        // Check the real reveal radius throughout a pass beside or behind it.
        let player = CutawayUniform::for_player(Vec3::ZERO, 16.).expect("standard player");
        let margin = player.bottom_radius.w - 8.;
        let end = frame.grid_size.as_vec2() * 8. - Vec2::splat(32. + margin);
        for (surface, coverage) in [
            (&mesh.solid, &mesh.depth_coverage_solid_ranges),
            (&mesh.textured, &mesh.depth_coverage_textured_ranges),
        ] {
            assert_eq!(&surface.cutaway_ranges, coverage);
            assert_eq!(coverage.len(), 1);
            for &[x, _, z] in &surface.positions[coverage[0].clone()] {
                assert!((-32. + margin..=end.x).contains(&x), "side intrusion {x}");
                assert!(
                    (-32. + margin..=end.y).contains(&z),
                    "rear or front intrusion {z}"
                );
            }
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                // atlas_art packs a single triangle as [A, B, C, A] in the
                // terrain quad stream. Only its second triangle is padding.
                if a % 4 == 0 && b == a + 2 && c == a + 3 && p == r {
                    continue;
                }
                let normal = Vec3::from_array(surface.normals[a as usize]);
                assert!(
                    (q - p).cross(r - p).dot(normal) > 0.,
                    "inverted face at {p:?}"
                );
            }
        }
        mesh
    }

    #[test]
    fn port_clinic_clears_the_back_lane_and_lights_the_doorway() {
        let frame = drawing(&[[0x18, 0x19], [0x1a, 0x1b]], [15, 9]);
        let (mesh, claimed) = architecture::render(&frame, &[false; 64]);
        assert!(claimed.into_iter().all(|cell| cell));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        let facade = &mesh.rigid_buildings[0];
        assert_eq!(facade.doorway, Vec2::new(-8., 24.));
        assert!(mesh.cutaway_links.is_empty());
        let player = CutawayUniform::for_player(Vec3::ZERO, 16.).expect("standard player");
        let margin = player.bottom_radius.w - 8.;
        for &[x, _, z] in &mesh.solid.positions[facade.vertices.clone()] {
            assert!(x.abs().max(z.abs()) <= 32. - margin);
        }
        assert!(crate::city_lights::collect(&mesh.solid).iter().any(|light| {
            light.direction.truncate() == Vec3::Z
                && light.position.x < facade.doorway.x - 8.
                && light.position.z > facade.doorway.y
        }));
    }

    #[test]
    fn marais_houses_clear_the_back_lane_and_keep_the_trade_sign() {
        for frame in [
            drawing(&[[0x18, 0x1f, 0x19], [0x1c, 0x77, 0x1e]], [6, 7]),
            drawing(&[[0x18, 0x19], [0x1a, 0x17]], [21, 9]),
            drawing(&[[0x22, 0x23], [0x28, 0x29]], [9, 15]),
            drawing(&[[0x18, 0x19], [0x16, 0x1e]], [27, 15]),
        ] {
            let mesh = check_lot(&frame);
            assert_eq!(mesh.textured.positions.len(), 8, "wall and framed sign");
            if frame.grid_origin.y != 12 || frame.grid_origin.x != 28 {
                assert!(
                    mesh.solid.positions.len() > 8000,
                    "missing waterfront model"
                );
            }
            let x = if frame.grid_size.x == 12 { 8. } else { -8. };
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(x, 24.));
        }
    }

}
