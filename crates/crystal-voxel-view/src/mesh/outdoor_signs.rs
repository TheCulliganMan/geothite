//! Complete framed outdoor signs. Only native lettering remains a live surface.
//! A missing, rephased, overridden or already-owned cell rejects the whole sign.
use super::*;
use crate::live_profiles::{Document, Object};
use crate::outdoor_sign_models::{Kind, model};
use bevy::prelude::Vec2;
use crystal_render_api::VisualWorldFrame;

#[path = "outdoor_signs/northstar.rs"]
mod northstar;
#[path = "outdoor_signs/garden_floor.rs"]
mod garden_floor;
#[path = "outdoor_signs/waysides.rs"]
mod waysides;

#[derive(Clone, Copy, Debug)]
struct Binding {
    tileset: &'static str,
    block: u16,
    origin: [u8; 2],
    art: [u16; 4],
    backing: [u16; 4],
    kind: Kind,
    /// Pixel crop inside the original 16×16 drawing; never reconstructed text.
    lettering: [u8; 4],
}
include!("outdoor_sign_bindings.rs");

// The Minnesota modern sheet also uses Johto's 0x45 drawing. Elsewhere
// that address stays with the palette-sampled exterior producer.
const MODERN_NOTICE: Binding = Binding {
    tileset: "johto_modern",
    block: 0x45,
    origin: [0, 0],
    art: [0x4e, 0x4f, 0x5e, 0x5f],
    backing: [0x06; 4],
    kind: Kind::Modern,
    lettering: [3, 5, 10, 3],
};

const HEADWATERS_NOTICE: Binding = Binding {
    tileset: "mn_headwaters",
    ..MODERN_NOTICE
};

pub(super) struct Placement {
    binding: &'static Binding,
    column: usize,
    row: usize,
    ground: [usize; 4],
    northstar: Option<northstar::Board>,
}
impl Placement {
    pub(super) fn indices(&self, width: usize) -> impl Iterator<Item = usize> + '_ {
        (0..4).map(move |i| (self.row + i / 2) * width + self.column + i % 2)
    }
}
fn coherent(cells: &[&VisualTile], g: &GridGeometry, x: usize, y: usize, b: &Binding) -> bool {
    cells.len() == g.width * g.height
        && x + 2 <= g.width
        && y + 2 <= g.height
        && (0..4).all(|i| {
            let s = &cells[(y + i / 2) * g.width + x + i % 2].source;
            s.tileset_id.as_ref() == b.tileset
                && s.metatile_id == b.block
                && s.subtile_column == b.origin[0] + (i % 2) as u8
                && s.subtile_row == b.origin[1] + (i / 2) as u8
                && s.tile_index == b.art[i]
        })
}
fn native_ground(map: &str, cell: &VisualTile, b: &Binding, tile: u16) -> bool {
    // Palette identity belongs to the native metatile as well as the atlas.
    // Every supported block contains its own verified backing vocabulary.
    cell.source.tileset_id.as_ref() == b.tileset
        && cell.source.metatile_id == b.block
        && cell.source.tile_index == tile
        && matches!(
            shape_for_source_on_map(map, &cell.source),
            CellShape::Flat | CellShape::PlaneAt { height: 0.0 }
        )
}

// A regional sign may be on brick, compact gravel or snow. The same
// metatile number can also occur in a different town in the connected
// texture. Prefer a sibling square, keeping the paving's two-cell phase.
fn local_ground(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    placement: &Placement,
) -> [usize; 4] {
    let b = placement.binding;
    let owner = frame.source_map_at(placement.column as u32, placement.row as u32);
    let [u, v] = b.origin.map(usize::from);
    for [i, j] in [[u ^ 2, v], [u, v ^ 2], [u ^ 2, v ^ 2]] {
        let Some(x) = (placement.column + i).checked_sub(u) else { continue };
        let Some(y) = (placement.row + j).checked_sub(v) else { continue };
        if x + 1 >= grid.width || y + 1 >= grid.height {
            continue;
        }
        let samples = std::array::from_fn(|k| (y + k / 2) * grid.width + x + k % 2);
        if samples.iter().enumerate().all(|(k, &index)| {
            let tile = cells[index];
            frame.source_map_at(tile.column, tile.row) == owner
                && usize::from(tile.source.subtile_column) == i + k % 2
                && usize::from(tile.source.subtile_row) == j + k / 2
                && !tile.priority
                && native_ground(owner, tile, b, b.backing[k])
        }) {
            return samples;
        }
    }
    placement.ground
}
fn applies(map: &str, object: &Object) -> bool {
    object.map.as_deref().is_none_or(|m| m == map)
        && object
            .maps
            .as_ref()
            .is_none_or(|maps| maps.iter().any(|m| m == map))
}
fn profile_owns_source(map: &str, s: &VisualTileSource, document: Option<&Document>) -> bool {
    document.is_some_and(|d| {
        d.objects.iter().any(|o| {
            applies(map, o)
                && o.tileset == s.tileset_id.as_ref()
                && o.tiles.iter().enumerate().any(|(y, row)| {
                    row.iter().enumerate().any(|(x, &tile)| {
                        let sx = usize::from(o.origin[0]) + x;
                        let sy = usize::from(o.origin[1]) + y;
                        let block = o
                            .metatiles
                            .as_ref()
                            .and_then(|blocks| blocks.get(sy / 4))
                            .and_then(|row| row.get(sx / 4))
                            .copied()
                            .unwrap_or(o.metatile);
                        s.metatile_id == block
                            && usize::from(s.subtile_column) == sx % 4
                            && usize::from(s.subtile_row) == sy % 4
                            && s.tile_index == tile
                    })
                })
        })
    })
}
fn early_wood_site(map:&str,p:[i32;2],b:&Binding)->bool {
    b.block==0x45 && b.kind==Kind::Modern && b.origin==[0,0] && matches!(b.tileset,"johto"|"johto_modern") && p[0]%4==0 && p[1]%4==0 && match map {
        "MnWinona"=>matches!((p[0]/4,p[1]/4),(7,3)|(10,4)|(6,5)|(12,10)),
        "MnMankato"=>matches!((p[0]/4,p[1]/4),(8,5)|(13,5)|(19,10)|(9,13)|(12,14)|(9,15)),
        // Native plain oak notice art, not a civic roof or iron landmark.
        "MnStCloud"=>matches!((p[0]/4,p[1]/4),(13,3)|(21,3)|(2,5)|(13,11)|(14,12)|(2,14)),
        "MnMoorhead"=>matches!((p[0]/4,p[1]/4),(6,2)|(14,5)|(6,7)),
        // The five Route 19 north notices have the same original oak art.
        "MnR19C00R00"=>matches!((p[0]/4,p[1]/4),(27,7)|(18,10)|(20,17)|(7,18)|(11,22)),
        _=>false,
    }
}
pub(super) fn resolve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    profiles: Option<&Document>,
    reserved: &[bool],
) -> Vec<Placement> {
    if cells.len() != g.width * g.height
        || cells.len() != reserved.len()
        || g.width < 2
        || g.height < 2
    {
        return Vec::new();
    }
    let mut blocked = reserved.to_vec();
    let mut result = Vec::new();
    let map = frame.map_id.as_ref();
    let regional = map.starts_with("Mn")
        || frame
            .source_regions
            .iter()
            .any(|r| r.map_id.starts_with("Mn"));
    let extra = [&MODERN_NOTICE, &HEADWATERS_NOTICE];
    for b in BINDINGS.iter().chain(extra.into_iter().filter(|_| regional)) {
        let mut ground = [0; 4];
        if !(0..4).all(|i| {
            if let Some(sample) = cells
                .iter()
                .position(|c| native_ground(map, c, b, b.backing[i]))
            {
                ground[i] = sample;
                true
            } else {
                false
            }
        }) {
            continue;
        }
        for y in 0..g.height - 1 {
            for x in 0..g.width - 1 {
                if !coherent(cells, g, x, y, b) {
                    continue;
                }
                let corner = cells[y * g.width + x];
                let owner = frame.source_map_at(corner.column, corner.row);
                let northstar = (crate::minnesota::outdoors(owner)
                    && (0..4).all(|i| {
                        let tile = cells[(y + i / 2) * g.width + x + i % 2];
                        frame.source_map_at(tile.column, tile.row) == owner
                    }))
                    .then(|| northstar::Board::at(frame, corner, b));
                if matches!(b.tileset, "johto_modern" | "mn_headwaters")
                    && b.block == 0x45 && northstar.is_none()
                {
                    continue;
                }
                let mut p = Placement {
                    binding: b,
                    column: x,
                    row: y,
                    ground,
                    northstar,
                };
                if p.northstar.is_some() {
                    p.ground = local_ground(frame, cells, g, &p);
                }
                // Source-level ownership protects incomplete/cropped custom
                // profiles too, even if their ground cannot be resolved. Check
                // only complete candidate signs, not every floor in the scene.
                // Existing Cinnabar profiles retain the same priority.
                if p.indices(g.width)
                    .any(|i| blocked[i] || profile_owns_source(map, &cells[i].source, profiles))
                {
                    continue;
                }
                for i in p.indices(g.width) {
                    blocked[i] = true;
                }
                result.push(p);
            }
        }
    }
    result
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    claimed: &mut [bool],
) -> bool {
    let b = p.binding;
    if claimed.len() != cells.len()
        || !coherent(cells, g, p.column, p.row, b)
        || p.indices(g.width).any(|i| claimed[i])
        || !(0..4).all(|i| {
            p.ground[i] < cells.len() && native_ground("", cells[p.ground[i]], b, b.backing[i])
        })
    {
        return false;
    }
    let first_solid = mesh.solid.positions.len();
    let first_textured = mesh.textured.positions.len();
    // The fishing-pier notice stands on its raised plot with its backing.
    let datum = if b.tileset == "kanto" && b.block == 0x79 {
        mesh.footing_heights
            .get(p.row * g.width + p.column)
            .copied()
            .filter(|h| (*h - crate::port::PIER_HEIGHT * g.tile_height / 8.).abs() < 0.001)
            .unwrap_or(0.)
    } else {
        0.
    };
    let garden = p.northstar.as_ref().is_some_and(|b| b.garden_floor)
        && garden_floor::complete(cells, g, p, claimed);
    let snow = p.northstar.as_ref().is_some_and(northstar::Board::has_snow);
    for (local, index) in p.indices(g.width).enumerate() {
        let (w, e, n, s) = g.bounds(index % g.width, index / g.width);
        if let Some(at) = p.northstar.as_ref().and_then(|b| b.rose_walk) {
            let corner = at + bevy::prelude::IVec2::new((local % 2) as i32, (local / 2) as i32);
            minnesota_route_art::park_ashlar(&mut mesh.solid, [w, e, n, s], corner, snow);
            continue;
        }
        if garden {
            garden_floor::cell(&mut mesh.solid, [w, e, n, s], local % 2, local / 2, snow);
            continue;
        }
        let sample = p.ground[local];
        append_top(
            &mut mesh.textured,
            [w, e, n, s],
            0.0,
            g.uv(sample % g.width, sample / g.width),
        );
    }
    append_board(mesh, g, p.column, p.row, b, p.northstar.as_ref());
    raise(mesh, first_solid, first_textured, datum);
    for i in p.indices(g.width) {
        claimed[i] = true;
    }
    if garden {
        garden_floor::append_remainder(mesh, g, p, claimed, snow);
    }
    mark_authored_rect(mesh, g, [p.column, p.row, 2, 2], b.kind.label());
    true
}
fn append_board(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    column: usize,
    row: usize,
    b: &Binding,
    regional: Option<&northstar::Board>,
) {
    let (w, _, _, s) = g.bounds(column, row + 1);
    if let Some(board) = regional
        && let Some(name) = board.wayside
    {
        waysides::append(mesh, g, column, row, name, board.has_snow());
    }
    // Feet and all weather caps remain within this exact 2×2 native plot.
    let fitted = [
        w + 0.06 * g.tile_width,
        w + 1.94 * g.tile_width,
        s - 0.62 * g.tile_height,
        s - 0.05 * g.tile_height,
    ];
    let marker = regional.filter(|board| board.headwaters).and_then(|board| {
        super::minnesota_banks::itasca::marker(&mut mesh.solid, g, w, s, board.has_snow())
    });
    let [x0, x1, y0, y1, z] = marker.unwrap_or_else(|| {
        let height = b.kind.height() * g.tile_height;
        let m = model(b.kind);
        if regional
            .and_then(|board| board.append(&mut mesh.solid, fitted, height, m.face))
            .is_none()
        {
            m.mesh.append_fitted(&mut mesh.solid, fitted, 0.0, height);
        }
        let [left, right, bottom, top, front] = m.face;
        let fx = |v| fitted[0] + (fitted[1] - fitted[0]) * v;
        let z = fitted[2] + (fitted[3] - fitted[2]) * front;
        [fx(left), fx(right), bottom * height, top * height, z]
    });
    let [px, py, pw, ph] = b.lettering.map(f32::from);
    let u0 = (column as f32 + px / 8.) / g.width as f32;
    let u1 = (column as f32 + (px + pw) / 8.) / g.width as f32;
    let v0 = (row as f32 + py / 8.) / g.height as f32;
    let v1 = (row as f32 + (py + ph) / 8.) / g.height as f32;
    append_quad(
        &mut mesh.textured,
        [
            [x0, y1, z],
            [x0, y0, z],
            [x1, y0, z],
            [x1, y1, z],
        ],
        [0., 0., 1.],
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]].map(|uv| {
            if b.tileset == "forest" {
                uv
            } else {
                crate::scenery_finish::source_atlas_uv(uv)
            }
        }),
        TEXTURED_SHADE,
    );
}

fn raise(mesh: &mut TerrainMeshData, first_solid: usize, first_textured: usize, datum: f32) {
    for point in &mut mesh.solid.positions[first_solid..] {
        point[1] += datum;
    }
    for point in &mut mesh.textured.positions[first_textured..] {
        point[1] += datum;
    }
}

/// A notice can share a plot with a cliff, trail or meadow. Resolve its
/// terrain before building the continuous surface, then set its posts on
/// the finished surface. Only the four cells per sign need new identities.
#[derive(Default)]
pub(super) struct RidgeNotices {
    ground: Vec<(usize, VisualTile)>,
    plates: Vec<(usize, northstar::Board)>,
}

impl RidgeNotices {
    pub(super) fn resolve(view: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Self {
        let mut notices = Self::default();
        for (i, &tile) in cells.iter().enumerate() {
            let s = &tile.source;
            if s.tileset_id.as_ref() != crystal_render_api::RIDGE_NOTICE {
                continue;
            }
            let mut ground = tile.clone();
            ground.source.tileset_id = "johto".into();
            notices.ground.push((i, ground));

            if !matches!((s.subtile_column, s.subtile_row), (0, 0) | (2, 2))
                || i % g.width + 1 >= g.width
                || i / g.width + 1 >= g.height
            {
                continue;
            }
            let owner = view.source_map_at(tile.column, tile.row);
            let complete = (0..4).all(|q| {
                let t = cells[i + q % 2 + q / 2 * g.width];
                let other = &t.source;
                other.tileset_id == s.tileset_id
                    && other.metatile_id == s.metatile_id
                    && other.tile_index == s.tile_index
                    && other.subtile_column == s.subtile_column + (q % 2) as u8
                    && other.subtile_row == s.subtile_row + (q / 2) as u8
                    && view.source_map_at(t.column, t.row) == owner
            });
            if complete {
                notices.plates.push((i, northstar::Board::at(view, tile, &MODERN_NOTICE)));
            }
        }
        notices
    }

    pub(super) fn project<'a>(&'a self, cells: &mut [&'a VisualTile]) {
        for (i, tile) in &self.ground {
            cells[*i] = tile;
        }
    }

    pub(super) fn append(&self, mesh: &mut TerrainMeshData, g: &GridGeometry) {
        for &(i, ref board) in &self.plates {
            let column = i % g.width;
            let row = i / g.width;
            let base = [i + g.width, i + g.width + 1]
                .into_iter()
                .filter_map(|j| mesh.footing_heights.get(j).copied())
                .filter(|y| y.is_finite())
                .reduce(f32::max)
                .unwrap_or(0.);
            // Terrain under a blocked notice need not participate in
            // walking support. Prefer the actual lip under the post.
            let (x, _, _, z) = g.bounds(column + 1, row + 1);
            let datum = mesh.mineral_cap_ranges.iter().flatten()
                .flat_map(|range| range.clone())
                .filter(|&k| mesh.solid.normals[k][1] > 0.55)
                .filter_map(|k| {
                    let [px, py, pz] = mesh.solid.positions[k];
                    let dx = (px - x) / g.tile_width;
                    let dz = (pz - z) / g.tile_height + 0.32;
                    let distance = dx * dx + dz * dz;
                    (distance < 0.46 * 0.46).then_some((distance, py))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map_or(base, |(_, y)| y);
            let first_solid = mesh.solid.positions.len();
            let first_textured = mesh.textured.positions.len();
            append_board(mesh, g, column, row, &MODERN_NOTICE, Some(board));
            raise(mesh, first_solid, first_textured, datum);
            // This plate is an overlay. The underlying cliff or lawn
            // retains ownership of the source cells and their footing.
        }
    }
}

/// A small maintained margin keeps a complete native sign readable through
/// adjoining encounter grass. Only successfully modeled non-forest frames
/// authorize it; roots, coverage, pigment and gameplay support stay intact.
pub(super) fn clear_grass(
    mesh: &mut TerrainMeshData,
    first: usize,
    base: f32,
    bounds: [f32; 4],
    g: &GridGeometry,
    signs: &[Placement],
) {
    let rects = signs
        .iter()
        .filter(|p| {
            p.binding.kind != Kind::Forest
                && p.indices(g.width)
                    .all(|i| mesh.authored_cells.get(i) == Some(&Some(p.binding.kind.label())))
        })
        .filter_map(|p| {
            let (w, _, _, s) = g.bounds(p.column, p.row + 1);
            let b = [
                w + 0.06 * g.tile_width,
                w + 1.94 * g.tile_width,
                s - 0.62 * g.tile_height,
                s - 0.05 * g.tile_height,
            ];
            (b[0] <= bounds[1] + 1.75 * g.tile_width
                && b[1] >= bounds[0] - 1.75 * g.tile_width
                && b[2] <= bounds[3] + 1.75 * g.tile_height
                && b[3] >= bounds[2] - 1.75 * g.tile_height)
                .then_some([
                    Vec2::new(b[0] / g.tile_width, b[2] / g.tile_height),
                    Vec2::new(b[1] / g.tile_width, b[3] / g.tile_height),
                ])
        })
        .collect::<Vec<_>>();
    if rects.is_empty() {
        return;
    }
    for i in first..mesh.solid.positions.len() {
        if mesh.solid.uvs[i][0] != 84000. {
            continue;
        }
        let p = Vec3::from_array(mesh.solid.positions[i]);
        let q = Vec2::new(p.x / g.tile_width, p.z / g.tile_height);
        let delta = rects
            .iter()
            .map(|b| q - q.clamp(b[0], b[1]))
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap();
        let distance = delta.length();
        let t = ((distance - 0.25) / 1.5).clamp(0., 1.);
        if t >= 1. {
            continue;
        }
        let scale = 0.45 + 0.55 * t * t * (3. - 2. * t);
        let gradient = if distance > 0.0001 {
            delta / distance * (0.55 * 6. * t * (1. - t) / 1.5)
        } else {
            Vec2::ZERO
        };
        let h = p.y - base;
        let n = Vec3::from_array(mesh.solid.normals[i]);
        mesh.solid.normals[i] = Vec3::new(
            n.x - h * gradient.x / g.tile_width * n.y / scale,
            n.y / scale,
            n.z - h * gradient.y / g.tile_height * n.y / scale,
        )
        .normalize_or_zero()
        .to_array();
        mesh.solid.positions[i][1] = base + h * scale;
        mesh.solid.uvs[i][1] *= scale;
    }
}

#[cfg(test)]
#[path = "outdoor_sign_tests.rs"]
mod tests;
