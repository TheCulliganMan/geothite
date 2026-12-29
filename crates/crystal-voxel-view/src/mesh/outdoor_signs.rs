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

pub(super) struct Placement {
    binding: &'static Binding,
    column: usize,
    row: usize,
    ground: [usize; 4],
    northstar: bool,
    early_wood: bool,
    garden_floor: bool,
    snow: bool,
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
    let modern = (map.starts_with("Mn")
        || frame
            .source_regions
            .iter()
            .any(|r| r.map_id.starts_with("Mn")))
    .then_some(&MODERN_NOTICE);
    for b in BINDINGS.iter().chain(modern) {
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
                let northstar = matches!(b.kind, Kind::Modern | Kind::Kanto)
                    && crate::minnesota::outdoors(owner)
                    && (0..4).all(|i| {
                        let tile = cells[(y + i / 2) * g.width + x + i % 2];
                        frame.source_map_at(tile.column, tile.row) == owner
                    });
                if b.tileset == "johto_modern" && b.block == 0x45 && !northstar {
                    continue;
                }
                let local=frame.source_grid_origin_at(corner.column,corner.row)+bevy::prelude::IVec2::new(corner.column as i32,corner.row as i32);
                let snow=northstar&&crate::minnesota::frame_snow_cover(frame,owner,[local.x as f32,local.y as f32])>=0.5;
                let p = Placement {
                    binding: b,
                    column: x,
                    row: y,
                    ground,
                    northstar,snow,
                    early_wood:northstar&&early_wood_site(owner,local.to_array(),b),
                    garden_floor:northstar&&owner=="MnWinona"&&local.to_array()==[24,20]&&b.block==0x45&&b.origin==[0,0],
                };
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
    let garden=p.garden_floor&&garden_floor::complete(cells,g,p,claimed);
    for (local, index) in p.indices(g.width).enumerate() {
        let (w, e, n, s) = g.bounds(index % g.width, index / g.width);
        if garden {garden_floor::cell(&mut mesh.solid,[w,e,n,s],local%2,local/2,p.snow);continue;}
        let sample = p.ground[local];
        append_top(
            &mut mesh.textured,
            [w, e, n, s],
            0.0,
            g.uv(sample % g.width, sample / g.width),
        );
    }
    let (w, _, _, s) = g.bounds(p.column, p.row + 1);
    // Feet and all weather caps remain within this exact 2×2 native plot.
    let fitted = [
        w + 0.06 * g.tile_width,
        w + 1.94 * g.tile_width,
        s - 0.62 * g.tile_height,
        s - 0.05 * g.tile_height,
    ];
    let height = b.kind.height() * g.tile_height;
    let m = model(b.kind);
    if p.early_wood {
        northstar::append_early_wood(&mut mesh.solid,fitted,height,m.face,p.snow);
    } else if p.northstar {
        northstar::append(&mut mesh.solid,fitted,height,m.face,p.snow);
    } else {
        m.mesh.append_fitted(&mut mesh.solid, fitted, 0.0, height);
    }
    let [left, right, bottom, top, front] = m.face;
    let fx = |v| fitted[0] + (fitted[1] - fitted[0]) * v;
    let z = fitted[2] + (fitted[3] - fitted[2]) * front;
    let [px, py, pw, ph] = b.lettering.map(f32::from);
    let u0 = (p.column as f32 + px / 8.) / g.width as f32;
    let u1 = (p.column as f32 + (px + pw) / 8.) / g.width as f32;
    let v0 = (p.row as f32 + py / 8.) / g.height as f32;
    let v1 = (p.row as f32 + (py + ph) / 8.) / g.height as f32;
    append_quad(
        &mut mesh.textured,
        [
            [fx(left), top * height, z],
            [fx(left), bottom * height, z],
            [fx(right), bottom * height, z],
            [fx(right), top * height, z],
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
    for point in &mut mesh.solid.positions[first_solid..] {
        point[1] += datum;
    }
    for point in &mut mesh.textured.positions[first_textured..] {
        point[1] += datum;
    }
    for i in p.indices(g.width) {
        claimed[i] = true;
    }
    if garden {garden_floor::append_remainder(mesh,g,p,claimed);}
    mark_authored_rect(mesh, g, [p.column, p.row, 2, 2], b.kind.label());
    true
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
