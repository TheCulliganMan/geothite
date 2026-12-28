//! Exact Cable Club source networks. Sparse ownership preserves all booth,
//! reception, source inscription, Time Capsule doorway and actor openings.
use super::*;
use crate::live_profiles::Document;
#[path="cable_regional_design.rs"]
mod regional_design;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Finish {
    Partition,
    TimeCapsule,
    CeramicFloor,
    RearWall,
    LinkConsole,
    Doorway,
}
struct Network {
    finish: Finish,
    anchor: [i32; 2],
    width: usize,
    height: usize,
    fingerprint: u64,
    rows: &'static [u16],
    // x, y, width, depth in source cells; contiguous long and short shells.
    shells: &'static [[usize; 4]],
    record_sign: bool,
}
include!("cable_club_bindings.rs");

pub(super) fn is_map(map: &str) -> bool {
    MAPS.contains(&map)
}

pub(super) struct Placement {
    network: &'static Network,
    column: usize,
    row: usize,
    ground: usize,
    grid_origin: [i32; 2],
}
impl Placement {
    pub(super) fn indices(&self, width: usize) -> impl Iterator<Item = usize> + '_ {
        self.network
            .rows
            .iter()
            .enumerate()
            .flat_map(move |(y, bits)| {
                (0..self.network.width).filter_map(move |x| {
                    (bits & (1u16 << x) != 0).then_some((self.row + y) * width + self.column + x)
                })
            })
    }
}
fn identity_hash<'a>(sources: impl IntoIterator<Item = &'a VisualTileSource>) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for s in sources {
        for byte in [
            (s.metatile_id & 255) as u8,
            (s.metatile_id >> 8) as u8,
            s.subtile_column,
            s.subtile_row,
            (s.tile_index & 255) as u8,
            (s.tile_index >> 8) as u8,
        ] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    hash
}
fn complete(
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
    x: usize,
    y: usize,
    n: &Network,
) -> bool {
    if cells.len() != g.width * g.height
        || x + n.width > g.width
        || y + n.height > g.height
        || i64::from(origin[0]) + x as i64 != i64::from(n.anchor[0])
        || i64::from(origin[1]) + y as i64 != i64::from(n.anchor[1])
    {
        return false;
    }
    // The guard rectangle includes both native phase and the unowned opening.
    // Source-map north/east edges are explicit; viewport edges are never used.
    let sources = || {
        (0..n.height).flat_map(move |dy| {
            (0..n.width).map(move |dx| &cells[(y + dy) * g.width + x + dx].source)
        })
    };
    sources().all(|s| s.tileset_id.as_ref() == "pokecenter")
        && identity_hash(sources()) == n.fingerprint
}
fn valid_ground(cell: &VisualTile) -> bool {
    let s = &cell.source;
    s.tileset_id.as_ref() == "pokecenter"
        && s.metatile_id == 0x04
        && s.tile_index == 0x11
        && s.subtile_column < 4
        && s.subtile_row < 4
}
fn canonical_replaced_profile(o: &crate::live_profiles::Object) -> bool {
    if !matches!(
        o.name.as_str(),
        "Pokecenter upstairs wall displays 2b"
            | "Pokecenter upstairs wall displays 0a"
            | "Pokecenter2F booth partition 31-32"
            | "Pokecenter2F booth partition 0b-28"
            | "Pokecenter2F booth partition 0b-0f"
    ) {
        return false;
    }
    static DOC: std::sync::OnceLock<Document> = std::sync::OnceLock::new();
    DOC.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../modpacks/voxel-view/profiles.json"
        ))
        .expect("valid bundled profiles")
    })
    .objects
    .iter()
    .any(|canonical| canonical == o)
}
pub(super) fn resolve(
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
    profiles: Option<&Document>,
    reserved: &[bool],
) -> Vec<Placement> {
    if !MAPS.contains(&map) {
        return Vec::new();
    }
    let mut placements = resolve_networks(NETWORKS, map, cells, g, origin, profiles, reserved);
    let mut blocked = reserved.to_vec();
    for p in &placements {
        for i in p.indices(g.width) {
            blocked[i] = true;
        }
    }
    placements.extend(resolve_networks(
        ROOM_FINISH,
        map,
        cells,
        g,
        origin,
        profiles,
        &blocked,
    ));
    for p in &placements {
        for i in p.indices(g.width) {
            blocked[i] = true;
        }
    }
    placements.extend(resolve_networks(
        REAR_FIXTURES,
        map,
        cells,
        g,
        origin,
        profiles,
        &blocked,
    ));
    placements
}
fn resolve_networks(
    networks: &'static [Network],
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
    profiles: Option<&Document>,
    reserved: &[bool],
) -> Vec<Placement> {
    if cells.len() != g.width * g.height || reserved.len() != cells.len() {
        return Vec::new();
    }
    let Some(ground) = cells.iter().position(|c| valid_ground(c)) else {
        return Vec::new();
    };
    let custom = profiles.map(|doc| Document {
        objects: doc
            .objects
            .iter()
            .filter(|o| !canonical_replaced_profile(o))
            .cloned()
            .collect(),
        atmosphere: None,
    });
    let mut blocked = reserved.to_vec();
    for p in live::resolve(cells, g.width, g.height, map, custom.as_ref()) {
        for i in p.indices(g.width) {
            blocked[i] = true;
        }
    }
    let mut out = Vec::new();
    for n in networks {
        let x = i64::from(n.anchor[0]) - i64::from(origin[0]);
        let y = i64::from(n.anchor[1]) - i64::from(origin[1]);
        if x < 0 || y < 0 {
            continue;
        }
        let (column, row) = (x as usize, y as usize);
        if !complete(cells, g, origin, column, row, n) {
            continue;
        }
        let p = Placement {
            network: n,
            column,
            row,
            ground,
            grid_origin: origin,
        };
        if p.indices(g.width).any(|i| blocked[i]) {
            continue;
        }
        for i in p.indices(g.width) {
            blocked[i] = true;
        }
        out.push(p);
    }
    out
}
/// The sign occupies the wall, rather than replacing its supporting volume.
/// Its adjacent door and mobile-entry cells are guards only, never backing.
pub(super) fn append_sign_backing(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    column: usize,
    row: usize,
    origin: [i32; 2],
) -> bool {
    if !is_map(map) {
        return false;
    }
    let supported = REAR_FIXTURES.iter().any(|n| {
        n.finish == Finish::Doorway
            && n.anchor[1] == 0
            && i64::from(origin[0]) + column as i64 == i64::from(n.anchor[0])
            && i64::from(origin[1]) + row as i64 == i64::from(n.anchor[1])
            && complete(cells, g, origin, column, row, n)
    });
    if !supported {
        return false;
    }
    let (w, _, _, _) = g.bounds(column, row);
    let south = g.bounds(column, row + 1).3;
    crate::interior_models::model(crate::interior_models::ModelKind::WallClinical).append_fitted(
        &mut mesh.solid,
        [
            w,
            w + 2. * g.tile_width,
            south - 3. * g.tile_height / 8.,
            south,
        ],
        0.,
        24. * g.tile_height / 8.,
    );
    true
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    claimed: &mut [bool],
) -> bool {
    append_regional(mesh, cells, g, p, claimed, false)
}

// The expanded Northstar Link Club has three distinct service names in its
// real native drawing. Each verified open portal owns its own architectural
// lintel; the old shape-only refit dropped those headings altogether.
fn service_label(n: &Network) -> Option<(&'static str, [f32;3])> {
    if n.finish != Finish::Doorway { return None; }
    match n.anchor {
        [8, 0] => Some(("TRADE", [0.68,0.08,0.10])),
        [16, 0] => Some(("BATTLE", [0.10,0.30,0.67])),
        [25, 3] => Some(("TIME", [0.82,0.43,0.07])),
        _=>None,
    }
}
fn service_glyph(c: u8) -> [u8; 5] {
    match c {
        b'A'=>[2,5,7,5,5], b'B'=>[6,5,6,5,6], b'D'=>[6,5,5,5,6],
        b'E'=>[7,4,6,4,7], b'I'=>[7,2,2,2,7], b'L'=>[4,4,4,4,7],
        b'M'=>[5,7,7,5,5], b'R'=>[6,5,6,5,5], b'T'=>[7,2,2,2,2],
        _=>[0;5],
    }
}
fn append_service_label(out: &mut SurfaceMeshData, n: &Network, west: f32, south: f32, width: f32, unit: f32) -> bool {
    let Some((name, accent)) = service_label(n) else { return false; };
    use super::modeled_interiors::architecture_box as box_;
    // All geometry stays over the exact native source portal footprint and
    // above the actor-height opening. Two narrow metal uprights meet its
    // original frame. Shallow beveled fascia holds a high-contrast face.
    let from = if n.anchor == [25,3] {17.6} else {23.7};
    let top=30.4;
    let y0=24.0;
    let front=south-0.14*unit;
    let back=south-2.65*unit;
    let actual_w=width;
    let post=0.78*unit;
    let rim=0.35*unit;
    for x in [west+0.78*unit, west+actual_w-1.56*unit] {
        box_(out,[x,x+post,from*unit,y0*unit,back,front-0.55*unit],[0.42,0.57,0.65]);
    }
    box_(out,[west,west+actual_w,y0*unit,top*unit,back,front-rim],[0.20,0.31,0.39]);
    box_(out,[west+rim,west+actual_w-rim,(y0+0.35)*unit,(top-0.35)*unit,front-rim,front],accent);
    // Physical lettering is sized by the actual available width, not by the
    // tile atlas and not by an aspect-distorted texture on a sloped header.
    let slots=(name.len()*4-1) as f32;
    let pitch=((actual_w-1.7*unit)/slots).min(0.9*unit);
    let left=west+(actual_w-slots*pitch)*0.5;
    let height=0.89*unit;
    let bottom=(y0+1.0)*unit;
    for (i,c) in name.bytes().enumerate() {
        for (r,bits) in service_glyph(c).into_iter().enumerate() {
            for j in 0..3 {
                if bits&(4>>j)==0 {continue;}
                let x=left+(i*4+j) as f32*pitch;
                let y=bottom+(4-r) as f32*height;
                box_(out,[x,x+pitch,y,y+height,front,front+0.11*unit],[0.98,0.96,0.82]);
            }
        }
    }
    true
}

pub(super) fn append_regional(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    claimed: &mut [bool],
    regional_refit: bool,
) -> bool {
    if claimed.len() != cells.len()
        || p.ground >= cells.len()
        || !valid_ground(cells[p.ground])
        || !complete(cells, g, p.grid_origin, p.column, p.row, p.network)
        || p.indices(g.width).any(|i| claimed[i])
    {
        return false;
    }
    if p.network.finish == Finish::CeramicFloor {
        // This is a zero-height architectural finish, never object coverage.
        // Sparse source ownership suppresses only verified native floor art.
        for i in p.indices(g.width) {
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            let world=[p.grid_origin[0]+(i%g.width)as i32,p.grid_origin[1]+(i/g.width)as i32];
            if regional_refit {
                regional_design::floor_cell(&mut mesh.solid, [w,e,n,s], world);
            } else {
                modeled_interiors::cable_club_floor_cell(&mut mesh.solid,[w,e,n,s],world);
            }
            claimed[i] = true;
        }
        return true;
    }
    if matches!(
        p.network.finish,
        Finish::RearWall | Finish::LinkConsole | Finish::Doorway
    ) {
        let is_door = p.network.finish == Finish::Doorway;
        for i in p.indices(g.width) {
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            // Doors retain their exact live source glyphs, on their original
            // zero-height footprint beneath a genuinely open physical frame.
            let uv = if is_door {
                g.uv(i % g.width, i / g.width)
            } else {
                g.uv(
                    cells[p.ground].column as usize,
                    cells[p.ground].row as usize,
                )
            };
            append_top(&mut mesh.textured, [w, e, n, s], 0.0, uv);
        }
        for &[dx, dy, width, depth] in p.network.shells {
            let (w, _, n, _) = g.bounds(p.column + dx, p.row + dy);
            if regional_refit && p.network.finish==Finish::LinkConsole {
                let south=n+depth as f32*g.tile_height;
                regional_design::console(&mut mesh.solid,[w,w+width as f32*g.tile_width,n,south],g.tile_height/8.,
                    if p.network.anchor==[12,0]{[0.68,0.08,0.1]}else{[0.10,0.30,0.67]});
                continue;
            }
            let (model, rise, fitted_depth) = match p.network.finish {
                Finish::RearWall => (
                    crate::interior_models::model(crate::interior_models::ModelKind::WallClinical),
                    24.0,
                    3.0,
                ),
                Finish::Doorway => (
                    crate::interior_models::model(crate::interior_models::ModelKind::GateDoorFrame),
                    18.0,
                    3.0,
                ),
                Finish::LinkConsole => (
                    crate::cable_club_models::link_console(),
                    20.0,
                    depth as f32 * 8.0,
                ),
                _ => unreachable!(),
            };
            let south = n + depth as f32 * g.tile_height;
            model.append_fitted(
                &mut mesh.solid,
                [
                    w,
                    w + width as f32 * g.tile_width,
                    south - fitted_depth * g.tile_height / 8.0,
                    south,
                ],
                0.0,
                rise * g.tile_height / 8.0,
            );
            if is_door && matches!(p.network.anchor, [8, 0] | [16, 0]) {
                // Connect above the clear portal. Neither the door aperture
                // nor the adjacent mobile warp acquires a backing plane.
                crate::interior_models::model(crate::interior_models::ModelKind::WallClinical)
                    .append_fitted(
                        &mut mesh.solid,
                        [
                            w,
                            w + width as f32 * g.tile_width,
                            south - fitted_depth * g.tile_height / 8.,
                            south,
                        ],
                        18. * g.tile_height / 8.,
                        6. * g.tile_height / 8.,
                    );
            }
            if regional_refit && is_door {
                append_service_label(&mut mesh.solid,p.network,w,south,width as f32*g.tile_width,g.tile_height/8.);
            }
        }
        for i in p.indices(g.width) {
            claimed[i] = true;
            if mesh.authored_cells.len() == cells.len() {
                mesh.authored_cells[i] = Some(match p.network.finish {
                    Finish::RearWall => "pokecenter/cable_club_rear_wall",
                    Finish::Doorway => "pokecenter/cable_club_open_doorway",
                    Finish::LinkConsole => "pokecenter/cable_club_link_console",
                    _ => unreachable!(),
                });
            }
        }
        return true;
    }
    let uv = g.uv(
        cells[p.ground].column as usize,
        cells[p.ground].row as usize,
    );
    for i in p.indices(g.width) {
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        append_top(&mut mesh.textured, [w, e, n, s], 0.0, uv);
    }
    for &[dx, dy, width, depth] in p.network.shells {
        let (west, _, north, _) = g.bounds(p.column + dx, p.row + dy);
        if regional_refit && p.network.finish == Finish::Partition {
            let bounds=[west,west+width as f32*g.tile_width,north,north+depth as f32*g.tile_height];
            let accent=match p.network.anchor[0]{5=>[0.68,0.08,0.10],13=>[0.10,0.30,0.67],_=>[0.76,0.43,0.09]};
            regional_design::partition(&mut mesh.solid,bounds,g.tile_height/8.,accent,depth!=8);
            continue;
        }
        let model = if p.network.finish == Finish::TimeCapsule {
            crate::cable_club_models::time_capsule()
        } else if depth == 8 {
            crate::cable_club_models::divider()
        } else {
            crate::cable_club_models::short_return()
        };
        model.append_fitted(
            &mut mesh.solid,
            [
                west,
                west + width as f32 * g.tile_width,
                north,
                north + depth as f32 * g.tile_height,
            ],
            0.0,
            (if p.network.finish == Finish::TimeCapsule {
                22.0
            } else {
                16.0
            }) * g.tile_height
                / 8.0,
        );
    }
    if p.network.record_sign && !regional_refit {
        // The live record inscription remains readable on the divider's south
        // end, within its footprint. It is never baked into the original kit.
        for dx in 0..2 {
            let x = p.column + 1 + dx;
            let (west, east, _, _) = g.bounds(x, p.row);
            let south = g.bounds(x, p.row + 7).3 - 0.005 * g.tile_height;
            let (u0, u1, v0, v1) = g.uv(x, p.row + 6);
            append_quad(
                &mut mesh.textured,
                [
                    [west, 5.0 * g.tile_height / 8.0, south],
                    [east, 5.0 * g.tile_height / 8.0, south],
                    [east, 13.0 * g.tile_height / 8.0, south],
                    [west, 13.0 * g.tile_height / 8.0, south],
                ],
                [0.0, 0.0, 1.0],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
                TEXTURED_SHADE,
            );
        }
    }
    for i in p.indices(g.width) {
        claimed[i] = true;
        if mesh.authored_cells.len() == cells.len() {
            mesh.authored_cells[i] = Some(if p.network.finish == Finish::TimeCapsule {
                "pokecenter/time_capsule"
            } else {
                "pokecenter/cable_club_partition"
            });
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    include!("cable_club_tests.rs");
    include!("cable_club_finish_tests.rs");
    include!("cable_backwall_tests.rs");
}
