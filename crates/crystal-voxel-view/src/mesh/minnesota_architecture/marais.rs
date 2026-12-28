//! Grand Marais waterfront. The market, sail loft and two cottages retain
//! their painted shop signs on the garden gates beside the original doors.

use bevy::prelude::{Vec2, Vec3};

use super::{
    COPPER, Clinic, Facade, GOLD, GridGeometry, Harbor, IRON, Lighthouse, Market, OXIDE, Paint,
    SLATE, STONE, Structure, TIMBER, TerrainMeshData, Timber,
};
use crate::city_lights;
use crate::mesh::{self, atlas_art, minnesota_skyline, northstar};

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    address: [i32; 2],
    paintings: &mut northstar::Paintings,
) -> bool {
    let (metal, rise) = match (site.style, address, site.width, site.height, site.door) {
        (Timber, [6, 7], 12, 8, 4) => (COPPER, 2.42),
        (Clinic, [15, 9], 8, 8, 2) => (OXIDE, 1.67),
        (Market, [21, 9], 8, 8, 2) => (COPPER, 1.67),
        (Timber, [9, 15], 8, 8, 2) => (OXIDE, 2.56),
        (Harbor, [27, 15], 8, 8, 2) => (COPPER, 2.03),
        (Lighthouse, [15, 27], 8, 20, 2) => (IRON, 0.),
        _ => return false,
    };
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let winter=crate::minnesota::snow_at(mesh.snow_ground,"MnGrandMarais",address.map(|q|q as f32*2.))>=0.5;
    let bottom = site.top + site.height;
    let (west, _, _, south) = grid.bounds(site.left, bottom - 1);
    let mut house = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    if site.style == Lighthouse {
        if !harbor_light(&mut house, site, paintings, winter) {
            lighthouse(&mut house, site, paintings);
        }
    } else if !waterfront(&mut house, site, paintings) {
        street(&mut house, site, paintings, metal, rise);
    }
    porch_lamp(&mut house, site.door as f32 - 0.625, start);
    // An orbiting camera may meet a side wall, the upper lantern, the back
    // of the roof or a painted doorway first. Keep all of them on one reveal.
    let (x, _, z, _) = grid.bounds(site.left + site.door + 1, bottom - 1);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    if site.style == Lighthouse {
        coastal_motion(mesh, grid, site, false);
    }
    if site.style != Lighthouse {
        mesh::atlas_houses::plinth(
            mesh,
            grid,
            [site.left, site.top, site.width, site.height],
            matches!(site.style, Timber | Harbor),
        );
    }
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

fn light_asset(split: bool) -> &'static crate::interior_models::Model {
    static SPLIT: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    static MARAIS: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    if split {
        SPLIT.get_or_init(|| {
            crate::interior_models::Model::parse(crate::model_storage::include_model!(
                "models/northstar_landmarks/split_rock_light.mesh.json"
            ))
            .expect("original Blender Split Rock tower")
        })
    } else {
        MARAIS.get_or_init(|| {
            crate::interior_models::Model::parse(crate::model_storage::include_model!(
                "models/northstar_landmarks/grand_marais_light.mesh.json"
            ))
            .expect("original Blender Grand Marais tower")
        })
    }
}
fn sculpted_light(
    pier: &mut Structure<'_>,
    split: bool,
    x: f32,
    d: [f32; 2],
    base: f32,
    height: f32,
    winter: bool,
) {
    let (u,v)=(pier.grid.tile_width,pier.grid.tile_height);
    let first=pier.surface.positions.len();let first_tri=pier.surface.indices.len();
    light_asset(split).append_fitted(
        pier.surface,
        [
            pier.west + (x - 2.5) * u,
            pier.west + (x + 2.5) * u,
            pier.south - d[1] * v,
            pier.south - d[0] * v,
        ],
        base * v,
        height * v,
    );
    if winter {
        // Only true roof material from these two audited Blender sculptures
        // owns powder. Raised 0.055 source-unit shell above upper metal
        // facets; exclude all original glass, brass, masonry and optics.
        let low=(base+height*0.78)*v;
        let high=(base+height*0.982)*v;
        let tris=pier.surface.indices[first_tri..].chunks_exact(3).filter_map(|t| {
            let a:[usize;3]=[t[0] as usize,t[1] as usize,t[2] as usize];
            a.iter().all(|&i|{
                let [r,g,b,_]=pier.surface.colors[i];let p=pier.surface.positions[i];let n=pier.surface.normals[i];
                i>=first&&p[1]>=low&&p[1]<=high&&n[1]>0.23&&if split{r<0.22&&g<0.24&&b<0.25}else{r>0.40&&g<0.20&&b<0.20}
            }).then_some(a)
        }).collect::<Vec<_>>();
        for t in tris {let from=pier.surface.positions.len() as u32;for i in t {
            let [x,y,z]=pier.surface.positions[i];let n=pier.surface.normals[i];
            pier.surface.positions.push([x,y+v*0.055,z]);pier.surface.normals.push(n);
            let shade=0.83+n[1]*0.14;pier.surface.colors.push([shade*0.95,shade*0.98,shade,1.]);pier.surface.uvs.push([0.;2]);
        }pier.surface.indices.extend([from,from+1,from+2]);}
    }
}
fn coastal_motion(mesh: &mut TerrainMeshData, grid: &GridGeometry, site: Facade, split: bool) {
    use crate::hatchery_swimmers::{self, Mode};
    static OPTICS: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    let optics = OPTICS.get_or_init(|| {
        crate::interior_models::Model::parse(crate::model_storage::include_model!(
            "models/northstar_landmarks/coastal_lighthouse_optics.mesh.json"
        ))
        .expect("original rotating coastal Fresnel optics")
    });
    let (west, _, _, south) = grid.bounds(site.left, site.top + site.height - 1);
    let (u, v) = (grid.tile_width, grid.tile_height);
    let x = site.door as f32 + 1.;
    let (d, base, height, pivot) = if split {
        ([0.22, 5.42], 0.14, 12.2, 7.46)
    } else {
        ([2.05, 7.25], 1.235, 10.7, 6.21)
    };
    let bounds = [
        west + (x - 2.5) * u,
        west + (x + 2.5) * u,
        south - d[1] * v,
        south - d[0] * v,
    ];
    hatchery_swimmers::append_authored_rotor(
        mesh,
        light_asset(split),
        optics,
        bounds,
        base * v,
        height * v,
        [0., pivot, 0.],
        {
            let (x, _, z, _) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
            [x, z]
        },
        Mode::Lighthouse,
        0.44,
        if split { 0.3 } else { 2.1 },
    );
}
/// Split Rock's existing cross-section source tower, with native doorway
/// on MnR11C00R02; the facade detector has already matched the complete
/// two-chunk Lighthouse art before we are allowed to build this landmark.
pub(super) fn split_rock(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let winter=crate::minnesota::snow_at(mesh.snow_ground,"MnR11C00R02",[102.,6.])>=0.5;
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let bottom = site.top + site.height;
    let (west, _, _, south) = grid.bounds(site.left, bottom - 1);
    let mut pier = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let x = site.door as f32 + 1.;
    sculpted_light(&mut pier, true, x, [0.22, 5.42], 0.14, 12.2,winter);
    // Low stone approach stays underneath the real threshold; no
    // additional collision, building or relocation of the lighthouse door.
    pier.block([x - 1.04, x + 1.04], [0., 0.14], [0.02, 0.78], STONE);
    let (xx, _, z, _) = grid.bounds(site.left + site.door + 1, bottom - 1);
    paintings.link_reveal(mesh, start, paint, Vec2::new(xx, z));
    coastal_motion(mesh, grid, site, true);
    mesh::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/split-rock",
    );
}
#[cfg(test)]
#[test]
fn authored_coastal_light_models_fit_existing_tower_courses() {
    for split in [true, false] {
        let mut mesh = mesh::SurfaceMeshData::default();
        light_asset(split).append_fitted(&mut mesh, [0., 5., 2., 7.], 1., 12.);
        assert!(mesh.indices.len() > 10_000);
        assert!(
            mesh.positions
                .iter()
                .all(|p| p.iter().all(|v| v.is_finite())
                    && (-0.001..=5.001).contains(&p[0])
                    && (0.999..=13.001).contains(&p[1])
                    && (1.999..=7.001).contains(&p[2]))
        );
    }
}
fn harbor_light(
    pier: &mut Structure<'_>,
    site: Facade,
    paintings: &mut northstar::Paintings,
    winter:bool,
) -> bool {
    use std::f32::consts::FRAC_PI_2;

    // The red door is centred in the tower. Its granite steps project
    // 1.495 model units toward the compass. The base meets the stone cap.
    let x = site.door as f32 + 1.;
    sculpted_light(pier, false, x, [2.05, 7.25], 1.235, 10.7,winter);
    breakwater(pier);
    compass(pier, x);
    for d in [3.9, 6.91] {
        model(pier, "fence", [7.12, 1.23, d], [1.5, 1.62, 1.5], FRAC_PI_2);
    }
    // Alternate basalt and granite along the low end of the breakwater.
    // Keep the original north lane clear right across the water's edge.
    for (i, d) in [9.81, 11.96, 14.14, 16.31, 18.46].into_iter().enumerate() {
        let height = [1.05, 0.81, 0.75, 0.91, 0.65][i];
        for (side, yaw) in [(1.03, FRAC_PI_2), (6.97, -FRAC_PI_2)] {
            model(pier, "boulders", [side, height, d], [1.11, 1.31, 0.98], yaw);
        }
    }
    for (d, h) in [(0.32, 0.35), (0.49, 0.68), (0.66, 1.)] {
        pier.block([1.86, 4.14], [0., h], [d, d + 0.19], STONE);
    }
    // Keep the illustrated keeper's door on a bronze plaque at the
    // landing, leaving the model's brass knob and glazing unobstructed.
    pier.block([5.83, 6.13], [1.23, 2.1], [1.37, 1.68], IRON);
    pier.block([5.31, 6.65], [1.84, 3.18], [1.26, 1.74], TIMBER);
    pier.block([5.38, 6.58], [1.91, 3.11], [1.22, 1.29], GOLD);
    pier.trade_sign(
        &mut paintings.surface,
        [site.left + site.door, site.top + site.height - 2],
        [5.45, 6.51],
        [1.98, 3.04],
        1.21,
    );
    lamp_post(pier, x - 1.625);
    true
}

fn compass(pier: &mut Structure<'_>, x: f32) {
    let start = pier.surface.positions.len();
    let base = 1.245;
    model(pier, "compass", [x, base, 1.78], [0.55, 1.12, 0.55], 0.);
    // The studio renders both sides of the eight enamel points. They were
    // wound downwards above the cream dial. Orient only the floating points,
    // leaving the undersides of the brass rings and centre stud intact.
    let dial = (base + 0.044 * 1.12) * pier.grid.tile_height;
    let mesh = &mut pier.surface;
    for i in (start..mesh.positions.len()).step_by(4) {
        if mesh.normals[i][1] < -0.99 && mesh.positions[i][1] > dial {
            mesh.positions.swap(i + 1, i + 2);
            mesh.colors.swap(i + 1, i + 2);
            mesh.normals[i..i + 4].fill([0., 1., 0.]);
        }
    }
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
    let (key, pivot, scale, depth) = match (site.style, site.width) {
        (Timber, 12) => ("inn", 0., [2.05, 2.03, 1.91], 3.4),
        (Timber, 8) => ("cottage", 0., [1.47, 1.94, 1.82], 3.1),
        (Harbor, 8) => ("boathouse", 0., [1.47, 1.87, 1.82], 3.1),
        (Market, 8) => ("market", -1.087, [1.38, 1.68, 1.6], 3.4),
        // Keep the clinic's red counter, lettering and purpose-built roof.
        _ => return false,
    };
    let x = site.door as f32 + 1.;
    let center = [x - pivot * scale[0], 0., 1.12 + depth * scale[2] * 0.5];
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

fn lighthouse(pier: &mut Structure<'_>, site: Facade, paintings: &mut northstar::Paintings) {
    breakwater(pier);
    let grid = pier.grid;

    // The same striped tower, lantern glass and gallery used by the skyline
    // now stand directly on the stone cap. Its first course starts one
    // scaled unit below the mounting point, embedded in the cap by 0.12.
    let scale = 2.6 * grid.tile_height.min(grid.tile_width);
    let center = [
        pier.west + 4. * grid.tile_width,
        scale + 1.12 * grid.tile_height,
        pier.south - 4.85 * grid.tile_height,
    ];
    minnesota_skyline::append(pier.surface, "MnGrandMarais", [15, 27], center, scale);

    // Project just the live 16px entrance onto the vestibule. Its lintel
    // and jambs meet the curved wall without reaching the approach square.
    let left = site.door as f32;
    pier.block([left - 0.29, left + 2.29], [0., 3.24], [0.53, 3.4], STONE);
    pier.block([left - 0.4, left + 2.4], [3.11, 3.36], [0.38, 3.45], OXIDE);
    for x in [left - 0.1, left + 2.1] {
        pier.block([x - 0.1, x + 0.1], [0., 3.11], [0.4, 0.58], IRON);
    }
    // A life ring hangs from the east side of the keeper's entrance.
    pier.block([5.53, 5.77], [1.16, 3.24], [1.15, 2.85], IRON);
    life_ring(pier, 5.65, 2.43, 1.04);
    paint(
        pier,
        site,
        paintings,
        [left, left + 2.],
        [18., 20.],
        [0., 3.11],
        0.51,
    );
}

// Keep horizontal coordinates in native cells so every front, including
// the wider field station, is centred exactly on its original door.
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
    if site.style == Market {
        // Nine lengths of canvas share the slope of the market valance.
        // The scallops stop above the projecting porch bracket.
        for i in 0..9 {
            let x = 0.625 + i as f32 * 0.75;
            let cloth = if i % 2 == 0 {
                [0.06, 0.42, 0.64]
            } else {
                STONE
            };
            house.panel(
                [
                    [x, 3.54, 0.38],
                    [x + 0.75, 3.54, 0.38],
                    [x + 0.75, 3.84, 0.94],
                    [x, 3.84, 0.94],
                ],
                cloth,
            );
            house.block([x, x + 0.75], [3.34, 3.55], [0.34, 0.44], cloth);
            house.block([x + 0.08, x + 0.67], [3.24, 3.35], [0.35, 0.43], cloth);
        }
    } else if site.style == Clinic {
        // Only the paired glass doors are sheltered at the clinic.
        house.block([1.2, 4.8], [3.39, 3.67], [0.36, 0.95], OXIDE);
        house.block([1.32, 4.68], [3.67, 3.81], [0.49, 0.97], OXIDE);
        house.block([1.2, 4.8], [3.31, 3.39], [0.34, 0.88], STONE);
    }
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

fn breakwater(pier: &mut Structure<'_>) {
    let basalt = [0.16, 0.19, 0.23];
    let granite = [0.42, 0.42, 0.4];
    // Narrow the upper courses towards the lake. Stepped armour stones
    // fill the blocked outer edges of the long, otherwise empty jetty.
    pier.block([0.36, 7.64], [0., 0.54], [0.76, 19.64], basalt);
    pier.block([0.55, 7.45], [0.5, 1.1], [0.91, 8.74], granite);
    pier.block([0.44, 7.56], [1.08, 1.24], [0.8, 8.84], STONE);
    pier.block([1.4, 6.6], [0.5, 0.88], [8.7, 19.44], granite);
    for (i, height) in [1.27, 1.02, 0.83, 0.98, 0.76].into_iter().enumerate() {
        let d = 8.9 + i as f32 * 2.14;
        let inset = if i % 2 == 0 { 0.38 } else { 0.62 };
        pier.block([inset, 1.55], [0.5, height], [d, d + 2.07], basalt);
        pier.block(
            [6.45, 7. + inset],
            [0.5, height + 0.1],
            [d, d + 2.07],
            basalt,
        );
    }
    for x in [1.97, 6.03] {
        for d in [10., 14.25, 18.5] {
            pier.block(
                [x - 0.17, x + 0.17],
                [0.85, 1.68],
                [d - 0.17, d + 0.17],
                IRON,
            );
            pier.block(
                [x - 0.22, x + 0.22],
                [1.67, 1.8],
                [d - 0.22, d + 0.22],
                GOLD,
            );
        }
        pier.block([x - 0.07, x + 0.07], [1.38, 1.51], [10., 18.5], IRON);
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
    fn marais_houses_clear_the_back_lane_and_keep_the_trade_sign() {
        for frame in [
            drawing(&[[0x18, 0x1f, 0x19], [0x1c, 0x77, 0x1e]], [6, 7]),
            drawing(&[[0x18, 0x19], [0x1a, 0x1b]], [15, 9]),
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

    #[test]
    fn grand_marais_has_one_lantern_and_a_south_facing_door() {
        let mut frame = drawing(
            &[
                [8, 9],
                [0x7e, 0x7f],
                [0x13, 0x0f],
                [0x13, 0x0f],
                [0x1a, 0x11],
            ],
            [15, 27],
        );
        let mesh = check_lot(&frame);
        assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(-8., 120.));
        let points = mesh
            .solid
            .positions
            .iter()
            .zip(&mesh.solid.normals)
            .step_by(4)
            .filter(|(p, n)| {
                (p[1] / 8. - (1.245 + 0.048 * 1.12)).abs() < 0.0005
                    && n[1] > 0.99
                    && (p[0] + 8.).abs() < 8.
                    && (p[2] - 113.76).abs() < 8.
            })
            .count();
        assert_eq!(points, 8, "all compass points face the sky");
        assert_eq!(mesh.textured.positions.len(), 4, "door only, no gables");
        let tip = mesh
            .solid
            .positions
            .iter()
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!((tip[0] + 8.).abs() < 0.5, "spire drifted off the doorway");
        assert!(
            (tip[1] - (1.235 + 7.7 * 1.91) * 8.).abs() < 0.1,
            "missing lantern"
        );
        for &[_, y, z] in &mesh.solid.positions {
            assert!(y <= 16. || z > 58., "tall roof over the rear breakwater");
        }

        // Route 11 shares the drawing but owns its own roof and foundations.
        frame.map_id = "MnR11C00R01".into();
        let (route, _) = architecture::render(&frame, &[false; 160]);
        assert_ne!(route.solid.positions, mesh.solid.positions);
    }
}
