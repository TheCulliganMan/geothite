//! Garden plots along Minnesota streets, St Paul's civic walk and Moorhead's nursery.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::new_bark::{self, GroundMaterial};
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData};
use crate::exterior_models::Kind;
use crate::kanto_cliff;
use crate::minnesota;

mod mankato_flowers;
mod route19_flowers;
mod planting;
mod verges;
mod winona_flowers;

type Paint = [f32; 4];
const SCARLET: Paint = [0.98, 0.036, 0.049, 1.];
const GOLD: Paint = [1., 0.694, 0.032, 1.];
const CREAM: Paint = [1., 0.94, 0.69, 1.];
const VIOLET: Paint = [0.43, 0.15, 0.97, 1.];
const ROSE: Paint = [1., 0.14, 0.35, 1.];
const LEAF: Paint = [0.012, 0.128, 0.048, 1.];

fn radial(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

// Fold a four-point leaf or petal up from the stalk. The narrow base
// catches less light than the curled tip.
fn blade(mesh: &mut SurfaceMeshData, base: Vec3, span: Vec3, width: Vec3, color: Paint) {
    let tip = base + span;
    let middle = base + span * 0.62 - Vec3::Y * width.length() * 0.35;
    let positions = [base, middle - width, tip, middle + width];
    let normal = span.cross(width).normalize();
    let [r, g, b, _] = color;
    let deep = [r * 0.47, g * 0.50, b * 0.42, 1.];
    super::append_quad_colors(
        mesh,
        positions.map(|p| p.to_array()),
        normal.to_array(),
        [[0.; 2]; 4],
        [deep, color, color, color],
    );
}

/// Plant three blooms at the supplied soil surface, within a 0.43-unit radius.
pub(super) fn perennial(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    unit: f32,
    angle: f32,
    color: Paint,
) {
    planting::flowers::<6>(mesh, root, Vec3::splat(unit), angle, [color; 3]);
}

// c782 resident Rochester has 23 original complete modern $04 flower
// plots. Each owns four source glyph03 blossoms on FLOOR. The classic
// winter view already renders these perennial beds as dormant, never as
// woodland winterberry fruit. Keep the separate avenue shrubs untouched.
const ROCHESTER_FLOWERS:[[i32;2];23]=[
    [12,4],[18,4],[10,6],[20,6],[4,8],[20,8],[32,8],[18,12],[32,12],[34,12],
    [16,14],[18,14],[32,14],[4,16],[12,16],[8,20],[26,20],[32,20],[34,22],
    [6,24],[6,26],[30,28],[34,28],
];
fn rochester_dormant_flower(map:&str,pos:IVec2,source:&crystal_render_api::VisualTileSource)->bool {
    if map!="MnRochester"||source.tileset_id.as_ref()!="johto_modern"||source.metatile_id!=4||source.tile_index!=3
        ||!matches!((source.subtile_column,source.subtile_row),(1,1)|(3,1)|(0,2)|(2,2)) {return false;}
    let origin=pos-IVec2::new(i32::from(source.subtile_column),i32::from(source.subtile_row));
    ROCHESTER_FLOWERS.iter().any(|&[x,y]|origin==IVec2::new(x*2,y*2))
}

/// Fit a native animated flower to its single source cell. Reuse this
/// exact placement on the initial build and each animated-only refresh.
pub(super) fn animated_flower(
    mesh: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    tile: &VisualTile,
    grid: &GridGeometry,
    base: f32,
) -> bool {
    let source = &tile.source;
    let regional=crate::flower::regional_flower_family(source.tileset_id.as_ref()).is_some();
    if (!regional && !matches!(
        (source.tileset_id.as_ref(), source.metatile_id),
        ("johto" | "johto_modern" | "forest",4)|("kanto",0x74)
    )) || !matches!((source.subtile_column,source.subtile_row),(1,1)|(3,1)|(0,2)|(2,2))
        || crate::flower::flower_shape(source).is_none() {
        return false;
    }
    let map=frame.scenery_map_at(tile.column,tile.row);
    let pos=frame.scenery_grid_origin_at(tile.column,tile.row)+IVec2::new(tile.column as i32,tile.row as i32);
    let mankato_bed = mankato_flowers::native_bed(map, source.tileset_id.as_ref(), source.metatile_id, source.tile_index, pos.to_array(), [source.subtile_column, source.subtile_row]);
    let route19_bed=route19_flowers::bed(map,source.tileset_id.as_ref(),source.metatile_id,source.tile_index,pos.to_array(),[source.subtile_column,source.subtile_row]);
    let prairie=matches!(source.tileset_id.as_ref(),"mn_prairie_headwaters"|"mn_prairie_kanto");
    let winter = (regional || route19_bed.is_some() || minnesota::outdoors(map) && !minnesota::route(map))
        && minnesota::frame_snow_cover(frame,map,if regional || mankato_bed || route19_bed.is_some() {[pos.x as f32,pos.y as f32]}else{[0.,0.]})>=0.5;
    let regional_palette=match source.tileset_id.as_ref() {
        "mn_north_shore"|"mn_duluth_expanded"|"mn_marais_shore"|"mn_shiner_narrows"=>[[0.54,0.16,0.70,1.],[0.95,0.78,0.30,1.]],
        "mn_boundary_safari"|"mn_headwaters"|"mn_outdoor_headwaters_stairs"|"mn_itasca_thaw"|"mn_headwaters_thaw"|"mn_ely_snow"|"mn_tamarack_thaw"=>[[0.69,0.24,0.56,1.],[0.90,0.83,0.58,1.]],
        "mn_prairie_headwaters"|"mn_prairie_kanto"=>[[0.76,0.10,0.24,1.],[0.92,0.63,0.12,1.]],
        _=>[ROSE,CREAM],
    };
    let palette=if winter {None} else if let Some(inks)=route19_bed {Some(inks.map(|rgb|{let [r,g,b]=rgb.map(|c|(f32::from(c)/255.).powf(2.2));[r,g,b,1.]}))} else if regional {Some(colors(map).unwrap_or(regional_palette))}
        else {colors(map).or_else(|| (frame.snow_ground.is_some() && minnesota::outdoors(map) && !minnesota::route(map)).then_some(match map {"MnEly"|"MnInternationalFalls"=>[VIOLET,CREAM],"MnBemidji"|"MnGrandRapids"=>[GOLD,ROSE],_=>[CREAM,GOLD]}))};
    if !winter && palette.is_none() {
        return false;
    }
    let (w, e, n, s) = grid.bounds(tile.column as usize, tile.row as usize);
    let unit = grid.tile_width.min(grid.tile_height);
    let angle = pos.x as f32 * 1.137 + pos.y as f32 * 2.41;
    let root = Vec3::new((w + e) * 0.5, base, (n + s) * 0.5);
    let scale = if route19_bed.is_some(){Vec3::new(unit*0.72,grid.tile_height*0.32,unit*0.72)}else if prairie || regional && minnesota::route(map) { Vec3::new(unit*0.78,grid.tile_height*0.42,unit*0.78) } else { Vec3::new(unit, grid.tile_height * 0.65, unit) };
    let first = mesh.positions.len();
    if let Some([main, accent]) = palette {
        let swatch = if route19_bed.is_some(){[main,main,accent]}else{match (pos.x + pos.y * 3).rem_euclid(5) {
            0 => [main, accent, accent],
            1 => [accent, GOLD, main],
            _ => [main, main, accent],
        }};
        planting::flowers::<10>(mesh, root, scale, angle, swatch);
    } else {
        if prairie || rochester_dormant_flower(map,pos,source) || mankato_bed || winona_flowers::dormant(map,pos,source) || route19_bed.is_some() {
            planting::dormant_prairie(mesh, root, scale, angle);
        } else {
            planting::winterberry(mesh, root, scale, angle);
        }
    }
    crate::flower::mark_sway(mesh, first, base);
    true
}

// A spiral of small florets on a spike rises above the lower rosettes.
fn spire(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, angle: f32) {
    let stem = (Vec3::Y * 1.18 + radial(angle) * 0.14) * unit;
    for i in 0..12 {
        let axis = radial(angle + i as f32 * 2.4);
        let height = 0.23 + 0.092 * (i % 5) as f32;
        blade(
            mesh,
            root,
            (axis * 0.35 + Vec3::Y * height) * unit,
            Vec3::Y.cross(axis) * (0.076 * unit),
            [0.035, 0.33, 0.125, 1.],
        );
    }
    for side in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        blade(mesh, root, stem, side * (0.03 * unit), LEAF);
    }
    for i in 0..26 {
        let t = i as f32 / 25.;
        let color = [VIOLET[0] + 0.46 * t, VIOLET[1] + 0.61 * t * t, 1., 1.];
        let axis = radial(angle + i as f32 * 2.4);
        let size = unit * (1. - 0.41 * t);
        blade(
            mesh,
            root + stem * (0.49 + 0.51 * t),
            (axis * 0.143 + Vec3::Y * 0.145) * size,
            Vec3::Y.cross(axis) * (0.089 * size),
            color,
        );
    }
}

fn colors(map: &str) -> Option<[Paint; 2]> {
    match map {
        "MnStPaul" => Some([SCARLET, CREAM]),
        "MnBoundaryWaters" => Some([VIOLET, GOLD]),
        "MnWinona" | "MnRochester" => Some([ROSE, CREAM]),
        "MnMinneapolis" | "MnStCloud" => Some([VIOLET, CREAM]),
        "MnDuluth" | "MnGrandMarais" => Some([VIOLET, ROSE]),
        "MnDetroitLakes" | "MnBrainerd" | "MnLeechLake" => Some([CREAM, GOLD]),
        "MnStateFairgrounds" | "MnMoorhead" | "MnMankato" => Some([GOLD, SCARLET]),
        _ => None,
    }
}

// Only the exposed side of a complete, modeled tree plot can carry a
// planting. Keep the blooms behind the plot line even on a clipped view.
fn avenue(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    let unit = grid.tile_width.min(grid.tile_height);
    for (index, tile) in cells.iter().enumerate() {
        let claim = mesh.authored_cells[index];
        if !matches!(
            claim,
            Some(
                "johto/tree"
                    | "winter/pine"
                    | "world-exterior/kanto_canopy"
                    | "forest/ancient_tree"
            )
        ) || !tile.source.subtile_column.is_multiple_of(2)
            || !tile.source.subtile_row.is_multiple_of(2)
        {
            continue;
        }
        let map = frame.scenery_map_at(tile.column, tile.row);
        let wild = minnesota::route(map);
        let winter = !wild && claim == Some("winter/pine") && minnesota::frame_snow_cover(frame, map, [0.,0.]) >= 0.5;
        if !wild
            && (tile.source.metatile_id != 5
                || (!winter && (claim != Some("johto/tree") || colors(map).is_none())))
        {
            continue;
        }
        let height = mesh.footing_heights.get(index).copied().unwrap_or_default();
        let (x, z) = (index % grid.width, index / grid.width);
        if x + 2 > grid.width
            || z + 2 > grid.height
            || !(0..4).all(|i| {
                let j = index + i / 2 * grid.width + i % 2;
                let other = cells[j];
                mesh.authored_cells[j] == claim
                    && other.source.metatile_id == tile.source.metatile_id
                    && other.source.tileset_id == tile.source.tileset_id
                    && (!(wild || winter) || mesh.footing_heights.get(j) == Some(&height))
                    && usize::from(other.source.subtile_column)
                        == usize::from(tile.source.subtile_column) + i % 2
                    && usize::from(other.source.subtile_row)
                        == usize::from(tile.source.subtile_row) + i / 2
                    && frame.scenery_map_at(other.column, other.row) == map
            })
        {
            continue;
        }
        let pos = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let variant = (pos.x.div_euclid(2) + 3 * pos.y.div_euclid(2)).rem_euclid(7);
        if wild {
            // Plant a few connected drifts. Leave bare ground between them.
            if new_bark::meadow_noise(pos.x as f32 * 0.12 + 9., pos.y as f32 * 0.12 - 7.) < 0.11 {
                continue;
            }
        } else if winter {
            // Retain stretches of unbroken snow between the berry bushes.
            if !matches!(variant, 1 | 2 | 6) {
                continue;
            }
        } else if variant == 0 || variant == 5 {
            continue;
        }
        let sides = [
            (0, 2, Vec3::Z),
            (2, 0, Vec3::X),
            (-1, 0, Vec3::NEG_X),
            (0, -1, Vec3::NEG_Z),
        ];
        let Some((_, _, out)) = sides.into_iter().find(|&(dx, dz, _)| {
            let (Some(col), Some(row)) = (x.checked_add_signed(dx), z.checked_add_signed(dz))
            else {
                return false;
            };
            if col >= grid.width || row >= grid.height {
                return false;
            }
            let j = row * grid.width + col;
            let other = cells[j];
            let open = if wild || winter {
                !other.priority
                    && mesh.footing_heights.get(j) == Some(&height)
                    && match new_bark::ground_material(&other.source) {
                        Some(GroundMaterial::Lawn | GroundMaterial::Path) => true,
                        Some(GroundMaterial::Pavers) => winter,
                        _ => false,
                    }
            } else {
                matches!(other.source.metatile_id, 1 | 2)
            };
            open && mesh.authored_cells[j].is_none()
                && frame.scenery_map_at(other.column, other.row) == map
        }) else {
            continue;
        };
        let (_, east, _, south) = grid.bounds(x, z);
        let center =
            Vec3::new(east, if wild || winter { height } else { 0. }, south) + out * (unit * 0.52);
        let across = Vec3::Y.cross(out) * (unit * 0.39);
        let angle = pos.x as f32 * 0.83 + pos.y as f32 * 0.31;
        if wild {
            let point = [pos.x as f32 + 1., pos.y as f32 + 1.];
            verges::append(&mut mesh.solid, map, point, center, unit, angle, frame.snow_ground);
            continue;
        }
        if winter {
            let root = if variant == 2 {
                center - across
            } else {
                center + across
            };
            planting::winterberry(&mut mesh.solid, root, Vec3::splat(unit), angle);
            continue;
        }
        let Some([main, accent]) = colors(map) else {
            continue;
        };
        if matches!(variant, 4 | 6) {
            let [r, g, b, _] = main;
            super::atlas_houses::tree_border(&mut mesh.solid, center, out, unit, angle, [r, g, b]);
            continue;
        }
        if variant == 2 || (main == VIOLET && variant == 1) {
            spire(&mut mesh.solid, center - across, unit, angle);
        } else {
            perennial(&mut mesh.solid, center - across, unit * 0.97, angle, main);
        }
        perennial(
            &mut mesh.solid,
            center + across,
            unit * 0.71,
            angle + 0.68,
            if variant == 3 { main } else { accent },
        );
    }
}

// Moorhead's community starts occupy two complete wall blocks. The sign
// belongs on the western end at the original read event (22, 16).
pub(super) fn append_nursery(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    let local = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
    };
    let Some(start) = cells.iter().position(|t| {
        t.source.metatile_id == 0x80
            && t.source.tileset_id.as_ref() == "johto_modern"
            && frame.scenery_map_at(t.column, t.row) == "MnMoorhead"
            && local(t) == IVec2::new(44, 32)
    }) else {
        return;
    };
    let (col, row) = (start % grid.width, start / grid.width);
    if col + 8 > grid.width || row + 4 > grid.height {
        return;
    }
    let bed = (0..32).map(|j| (start + j / 8 * grid.width + j % 8, j % 8, j / 8));
    if bed.clone().any(|(i, x, z)| {
        let tile = cells[i];
        let s = &tile.source;
        claimed[i]
            || reserved[i]
            || mesh.authored_cells[i].is_some()
            || frame.scenery_map_at(tile.column, tile.row) != "MnMoorhead"
            || s.tileset_id.as_ref() != "johto_modern"
            || s.metatile_id != 0x80 + (x / 4) as u16
            || usize::from(s.subtile_column) != x % 4
            || usize::from(s.subtile_row) != z
    }) {
        return;
    }
    let Some(lawn) = cells.iter().position(|t| {
        t.source.tileset_id.as_ref() == "johto_modern"
            && t.source.metatile_id == 0
            && t.source.tile_index == 0
            && frame.scenery_map_at(t.column, t.row) == "MnMoorhead"
    }) else {
        return;
    };
    for (i, x, z) in bed {
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/community-starts");
        super::append_top(
            &mut mesh.textured,
            grid.bounds(col + x, row + z).into(),
            0.,
            grid.uv(lawn % grid.width, lawn / grid.width),
        );
    }
    let (west, _, north, _) = grid.bounds(col, row);
    let u = grid.tile_height;
    let mut timber = |[x, y, z]: [f32; 3], [w, h, d]: [f32; 3], color| {
        super::modeled_interiors::architecture_box(
            &mut mesh.solid,
            [
                west + (x - w / 2.) * u,
                west + (x + w / 2.) * u,
                y * u,
                (y + h) * u,
                north + (z - d / 2.) * u,
                north + (z + d / 2.) * u,
            ],
            color,
        );
    };
    let cedar = [0.40, 0.15, 0.044];
    let pine = [0.82, 0.51, 0.21];
    for x in [2.52, 7.45] {
        for z in [0.72, 3.12] {
            timber([x, 0., z], [0.27, 1.18, 0.27], cedar);
        }
    }
    timber([5., 0.86, 1.92], [5.59, 0.55, 3.06], cedar);
    timber([5., 1.41, 1.92], [5.72, 0.15, 3.19], pine);
    timber([5., 1.56, 1.92], [5.30, 0.045, 2.77], [0.14, 0.056, 0.022]);
    timber([1., 0., 1.], [0.24, 1.94, 0.24], cedar);
    timber([1., 1.26, 1.], [1.84, 1.13, 0.23], cedar);
    timber([1., 1.36, 1.14], [1.63, 0.93, 0.06], [0.94, 0.867, 0.58]);
    for (z, count) in [(1.27, 5), (2.56, 4)] {
        for i in 0..count {
            let x = 5. + (i as f32 - (count - 1) as f32 * 0.5) * 1.06;
            perennial(
                &mut mesh.solid,
                Vec3::new(west + x * u, 1.605 * u, north + z * u),
                u * 0.92,
                x,
                if count == 5 { GOLD } else { SCARLET },
            );
        }
    }
    for side in [-1., 1.] {
        blade(
            &mut mesh.solid,
            Vec3::new(west + u, 1.53 * u, north + 1.18 * u),
            Vec3::new(side * 0.53, 0.54, 0.) * u,
            Vec3::new(-0.14, side * 0.14, 0.) * u,
            LEAF,
        );
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    const MAP: &str = "MnStPaul";
    avenue(mesh, frame, cells, grid);
    if frame.map_id.as_ref() != MAP
        && !frame
            .source_regions
            .iter()
            .any(|r| r.map_id.as_ref() == MAP)
    {
        return;
    }
    let dry_rock = Some(Kind::KantoBoundaryLand.label());
    for (index, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if mesh.authored_cells[index] != dry_rock
            || source.subtile_column != 0
            || source.subtile_row != 0
        {
            continue;
        }
        let point = frame.source_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let (column, row) = (index % grid.width, index / grid.width);
        // Keep both gaps in the median clear. The western and eastern
        // boundaries have scattered spires where the same rocks face town.
        let median = point.y == 7 * 4 && matches!(point.x / 4, 16 | 17 | 19..=21 | 23);
        let border = matches!(point.x, 0 | 156)
            && matches!(
                point.y / 4,
                5 | 6 | 9 | 13 | 14 | 17 | 18 | 20 | 21 | 23 | 31
            );
        if !(median || border)
            || point.x % 4 != 0
            || point.y % 4 != 0
            || column + 4 > grid.width
            || row + 4 > grid.height
            || !(0..16).all(|j| {
                let i = index + (j / 4) * grid.width + j % 4;
                let part = cells[i];
                let s = &part.source;
                mesh.authored_cells[i] == dry_rock
                    && s.metatile_id == 0x13
                    && usize::from(s.subtile_column) == j % 4
                    && usize::from(s.subtile_row) == j / 4
                    && kanto_cliff::round_barrier_local(s).is_some()
                    && frame.source_map_at(part.column, part.row) == MAP
            })
        {
            continue;
        }
        let (west, _, north, _) = grid.bounds(column, row);
        let unit = grid.tile_width.min(grid.tile_height);
        let angle = point.x as f32 * 0.79 + point.y as f32 * 0.59;
        let place = |x, z| Vec3::new(west + x * grid.tile_width, 0., north + z * grid.tile_height);
        if border {
            let side = if point.x == 0 { 3.55 } else { 0.45 };
            spire(&mut mesh.solid, place(side, 2.), unit, angle);
            spire(&mut mesh.solid, place(2., 2.), unit * 0.86, angle + 0.7);
            perennial(&mut mesh.solid, place(2., 3.54), unit * 0.92, angle, CREAM);
            continue;
        }
        let (main, accent) = if point.x % 8 == 0 {
            (SCARLET, GOLD)
        } else {
            (GOLD, SCARLET)
        };
        for (x, z, size, color) in [
            (2., 2., 1.16, main),
            (2., 3.54, 0.90, accent),
            (2., 0.45, 0.82, accent),
            (0.39, 2., 0.79, main),
            (3.61, 2., 0.79, main),
        ] {
            let root = place(x, z);
            if x == 2. && z == 2. && point.x % 12 != 0 {
                for dx in [-0.32, 0., 0.32] {
                    spire(
                        &mut mesh.solid,
                        place(x + dx, z),
                        unit * (1. - dx * dx * 1.65),
                        angle + dx * 3.,
                    );
                }
            } else {
                perennial(&mut mesh.solid, root, unit * size, angle + x + z, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};

    const GRID: GridGeometry = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };

    fn garden(view: &VisualWorldFrame, claim: Kind) -> SurfaceMeshData {
        let mut mesh = TerrainMeshData {
            authored_cells: vec![Some(claim.label()); 16],
            footing_heights: vec![0.; 16],
            ..Default::default()
        };
        append(
            &mut mesh,
            view,
            &view.tiles.iter().collect::<Vec<_>>(),
            &GRID,
        );
        assert_eq!(mesh.authored_cells, [Some(claim.label()); 16]);
        assert_eq!(mesh.footing_heights, [0.; 16]);
        mesh.solid
    }

    #[test]
    fn every_snow_free_town_has_a_planting_palette() {
        let streets: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/revisions/streets-v01/sites.json"
        ))
        .expect("street locations");
        for town in streets.as_object().expect("street index").keys() {
            if !minnesota::route(town) {
                assert_eq!(colors(town).is_some(), !minnesota::snowy(town), "{town}");
            }
        }
    }

    #[test]
    fn flower_refresh_keeps_the_same_source_roots_and_facets() {
        use crate::mesh::{
            TerrainImageSamples, build_animated_flowers, build_terrain_mesh_with_samples,
        };
        use bevy::mesh::VertexAttributeValues;
        use bevy::prelude::{Assets, Image, Mesh};

        let mut view = frame(
            2,
            1,
            vec![source_with_tile(4, 1, 1, 3), source_with_tile(2, 0, 0, 5)],
        );
        view.map_id = "MnWinona".into();
        let built = build_terrain_mesh_with_samples(&view, &TerrainImageSamples::default())
            .expect("Winona flower bed");
        let (_, refreshed) = build_animated_flowers(&view, &Assets::<Image>::default(), &[])
            .expect("flower-only refresh");
        let Some(VertexAttributeValues::Float32x3(points)) =
            refreshed.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing refreshed flower geometry");
        };
        assert_eq!(*points, built.animated_solid.positions);
        assert_eq!(built.footing_heights, [0., 0.]);
        assert!(built.animated_solid.colors.contains(&ROSE));
        assert_eq!(built.animated_solid.quad_count(), 66);
    }

    #[test]
    fn actual_rochester_23_native_beds_keep_dormant_roots_without_berry_fruit() {
        let mut count=0;
        for [x,y] in ROCHESTER_FLOWERS {for (sx,sy) in [(1,1),(3,1),(0,2),(2,2)] {
            let mut src=source_with_tile(4,sx,sy,3);src.tileset_id="johto_modern".into();
            let pos=IVec2::new(x*2+i32::from(sx),y*2+i32::from(sy));
            assert!(rochester_dormant_flower("MnRochester",pos,&src));
            assert!(!rochester_dormant_flower("MnWinona",pos,&src));
            let mut view=frame(1,1,vec![src]);view.map_id="MnRochester".into();view.grid_origin=pos;
            let build=|v:&VisualWorldFrame|{let mut m=SurfaceMeshData::default();assert!(animated_flower(&mut m,v,&v.tiles[0],&GRID,3.));m};
            view.snow_ground=Some(false);let clear=build(&view);
            view.snow_ground=Some(true);let snow=build(&view);
            assert!(clear.positions.len()>snow.positions.len());
            assert!(snow.colors.iter().all(|c|c[0]<=0.71&&c[1]>=c[2]&&c[0]>=c[1]));
            assert!(snow.positions.iter().all(|p|p[0]>0.&&p[0]<8.&&p[2]>0.&&p[2]<8.&&p[1]>=3.));
            assert!(snow.uvs.iter().zip(&snow.positions).all(|(uv,p)|*uv==[86000.,p[1]-3.]));
            view.tiles[0].source.tile_index=5;assert!(!rochester_dormant_flower("MnRochester",pos,&view.tiles[0].source));
            count+=1;
        }}
        assert_eq!(count,92);
    }

    #[test]
    fn actual_winona_17_native_beds_stay_dormant_without_winterberry() {
        let mut count=0;
        for [x,y] in winona_flowers::PLOTS {for (sx,sy) in [(1,1),(3,1),(0,2),(2,2)] {
            let mut src=source_with_tile(4,sx,sy,3);src.tileset_id="johto_glacier_rail".into();
            let pos=IVec2::new(x*2+i32::from(sx),y*2+i32::from(sy));
            assert!(winona_flowers::dormant("MnWinona",pos,&src));
            assert!(!winona_flowers::dormant("MnRochester",pos,&src));
            assert!(!winona_flowers::dormant("MnWinona",pos+IVec2::new(64,0),&src));
            let mut view=frame(1,1,vec![src]);view.map_id="MnWinona".into();view.grid_origin=pos;
            let build=|v:&VisualWorldFrame|{let mut m=SurfaceMeshData::default();assert!(animated_flower(&mut m,v,&v.tiles[0],&GRID,3.));m};
            view.snow_ground=Some(false);let clear=build(&view);
            view.snow_ground=Some(true);let snow=build(&view);
            assert!(clear.positions.len()>snow.positions.len());
            assert!(snow.colors.iter().all(|c|c[0]<=0.71&&c[1]>=c[2]&&c[0]>=c[1]));
            assert!(snow.positions.iter().all(|p|p[0]>0.&&p[0]<8.&&p[2]>0.&&p[2]<8.&&p[1]>=3.));
            assert!(snow.uvs.iter().zip(&snow.positions).all(|(uv,p)|*uv==[86000.,p[1]-3.]));
            view.tiles[0].source.tile_index=5;
            assert!(!winona_flowers::dormant("MnWinona",pos,&view.tiles[0].source));
            count+=1;
        }}
        assert_eq!(count,68);
    }

    #[test]
    fn route_two_native_flower_is_dormant_not_a_red_berry_bush_in_snow() {
        let mut source=source_with_tile(0x74,1,1,3);
        source.tileset_id="mn_prairie_kanto".into();
        let mut view=frame(1,1,vec![source]);
        view.map_id="MnR02C00R00".into();
        view.grid_origin=IVec2::new(105,77);
        let build=|view:&VisualWorldFrame| {
            let mut mesh=SurfaceMeshData::default();
            assert!(animated_flower(&mut mesh,view,&view.tiles[0],&GRID,0.));
            mesh
        };
        view.snow_ground=Some(false);let clear=build(&view);
        view.snow_ground=Some(true);let snow=build(&view);
        assert!(clear.positions.len()>snow.positions.len());
        let height=|m:&SurfaceMeshData|m.positions.iter().map(|v|v[1]).fold(0.,f32::max);
        assert!(height(&snow)<height(&clear)*0.5);
        assert!(snow.colors.iter().all(|c|c[0]<=0.71&&c[1]>=c[2]&&c[0]>=c[1]));
        assert!(snow.positions.iter().all(|p|p[0]>0.&&p[0]<8.&&p[2]>0.&&p[2]<8.&&p[1]>=0.));
        assert!(snow.uvs.iter().zip(&snow.positions).all(|(uv,p)|*uv==[86000.,p[1]]));
        view.tiles[0].source.tile_index=0x2c;
        assert!(!animated_flower(&mut SurfaceMeshData::default(),&view,&view.tiles[0],&GRID,0.));
    }

    #[test]
    fn route19_native_bed_keeps_source_species_and_rests_in_winter_even_on_johto_alias() {
        for (map,bank,p) in [("MnR19C00R00","johto",[65,53]),("MnR19C00R00","mn_outdoor_johto_stairs",[65,53]),("MnR19C00R01","johto",[89,5])] {
            let mut source=source_with_tile(4,1,1,3);source.tileset_id=bank.into();
            let mut view=frame(1,1,vec![source]);view.map_id=map.into();view.grid_origin=IVec2::new(p[0],p[1]);
            let build=|view:&VisualWorldFrame|{let mut mesh=SurfaceMeshData::default();assert!(animated_flower(&mut mesh,view,&view.tiles[0],&GRID,0.));mesh};
            view.snow_ground=Some(false);let clear=build(&view);
            view.snow_ground=Some(true);let winter=build(&view);
            assert!(clear.positions.len()>winter.positions.len());
            let peak=|m:&SurfaceMeshData|m.positions.iter().map(|p|p[1]).fold(0.,f32::max);
            assert!(peak(&winter)<peak(&clear)*0.5);
            assert!(winter.colors.iter().all(|c|c[0]<=0.71&&c[0]>=c[1]&&c[1]>=c[2]));
            assert!(winter.positions.iter().zip(&winter.uvs).all(|(p,uv)|p[0]>0.&&p[0]<8.&&p[2]>0.&&p[2]<8.&&p[1]>=0.&&*uv==[86000.,p[1]]));
            view.snow_ground=Some(false);assert_eq!(build(&view),clear);
        }
    }
    #[test]
    fn mankato_native_civic_plant_follows_snow_without_becoming_berries() {
        // Actual $04 bed at map blocks (14,12), four glyph03 roots.
        let mut view = frame(1, 1, vec![source_with_tile(4, 1, 1, 3)]);
        view.map_id = "MnMankato".into();
        view.grid_origin = IVec2::new(57, 49);
        let build = |view: &VisualWorldFrame| {
            let mut mesh = SurfaceMeshData::default();
            assert!(animated_flower(&mut mesh, view, &view.tiles[0], &GRID, 3.));
            mesh
        };
        view.snow_ground = Some(false);
        let clear = build(&view);
        view.snow_ground = Some(true);
        let snow = build(&view);
        assert!(clear.colors.contains(&GOLD) || clear.colors.contains(&SCARLET));
        assert!(clear.positions.len() > snow.positions.len());
        assert!(snow.colors.iter().all(|c| c[0] <= 0.71 && c[0] >= c[1] && c[1] >= c[2]));
        assert!(snow.positions.iter().zip(&snow.uvs).all(|(p, uv)| {
            p[0] > 0. && p[0] < 8. && p[2] > 0. && p[2] < 8.
                && p[1] >= 3. && p[1] < 5. && *uv == [86000., p[1]-3.]
        }));
        view.snow_ground = Some(false);
        assert_eq!(build(&view), clear);
    }
    #[test]
    fn town_flowers_follow_the_local_plot_across_a_connected_edge() {
        use bevy::math::UVec2;
        use crystal_render_api::VisualSourceRegion;

        let mut view = frame(1, 1, vec![source_with_tile(4, 3, 1, 3)]);
        let bed = |view: &VisualWorldFrame| {
            let mut mesh = SurfaceMeshData::default();
            animated_flower(&mut mesh, view, &view.tiles[0], &GRID, 3.);
            mesh
        };
        view.map_id = "MnBrainerd".into();
        view.grid_origin = IVec2::new(3, 1);
        let local = bed(&view);
        assert!(local.colors.contains(&CREAM));
        let shift = IVec2::new(64, 0);
        view.map_id = "MnR06C00R00".into();
        view.grid_origin += shift;
        view.source_regions = [VisualSourceRegion {
            map_id: "MnBrainerd".into(),
            origin: shift,
            size: UVec2::splat(32),
        }]
        .into();
        assert_eq!(bed(&view), local);
        view.tiles[0].source.tile_index = 5;
        assert!(bed(&view).positions.is_empty());
        view.tiles[0].source.tile_index = 3;
        view.source_regions = Default::default();
        assert!(bed(&view).positions.is_empty());
        view.map_id = "NewBarkTown".into();
        assert!(bed(&view).positions.is_empty());
        for (p, uv) in local.positions.iter().zip(&local.uvs) {
            assert!(p[0] > 0. && p[0] < 8. && p[2] > 0. && p[2] < 8.);
            assert!((3.0..8.2).contains(&p[1]));
            assert_eq!(*uv, [86000., p[1] - 3.]);
        }
    }

    #[test]
    fn winter_branches_stay_inside_the_complete_level_tree_plot() {
        let mut view = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    let (x, z) = (i % 4, i / 4);
                    if x < 2 && z < 2 {
                        source_with_tile(5, x, z, 0x1e + u16::from(x) + 32 * u16::from(z))
                    } else {
                        source_with_tile(1, x, z, 6)
                    }
                })
                .collect(),
        );
        view.grid_origin = IVec2::new(4, 0);
        let plant = |view: &VisualWorldFrame, raised: bool| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                footing_heights: vec![4.; 16],
                ..Default::default()
            };
            for i in [0, 1, 4, 5] {
                mesh.authored_cells[i] = Some("winter/pine");
            }
            if raised {
                mesh.footing_heights[5] += 1.;
            }
            let plot = mesh.authored_cells.clone();
            append(
                &mut mesh,
                view,
                &view.tiles.iter().collect::<Vec<_>>(),
                &GRID,
            );
            assert_eq!(mesh.authored_cells, plot);
            assert_eq!(mesh.footing_heights[0], 4.);
            mesh.solid
        };
        for town in [
            "MnGrandRapids",
            "MnInternationalFalls",
            "MnEly",
            "MnBemidji",
        ] {
            view.map_id = town.into();
            let shrub = plant(&view, false);
            assert!((1..=75).contains(&shrub.quad_count()));
            assert!(shrub.positions.iter().any(|p| p[1] == 4.));
            assert!(shrub.positions.iter().all(|&[x, y, z]| {
                x > 0. && x < 16. && z > 0. && z < 16. && (4.0..12.).contains(&y)
            }));
            assert!(shrub.colors.iter().any(|c| c[2] > 0.95 && c[0] > 0.8));
            assert!(plant(&view, true).positions.is_empty());
        }
    }

    #[test]
    fn avenue_plantings_need_an_exposed_tree_and_stay_off_the_walk() {
        let mut view = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    let x = i % 4;
                    let z = i / 4;
                    let id = if x < 2 && z < 2 { 5 } else { 1 };
                    source_with_tile(id, x, z, 0)
                })
                .collect(),
        );
        view.map_id = "MnWinona".into();
        view.grid_origin = IVec2::new(4, 0);
        let bed = |view: &VisualWorldFrame, intact: bool| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            for j in [0, 1, 4, 5] {
                mesh.authored_cells[j] = Some("johto/tree");
            }
            if !intact {
                mesh.authored_cells[5] = None;
            }
            append(
                &mut mesh,
                view,
                &view.tiles.iter().collect::<Vec<_>>(),
                &GRID,
            );
            mesh.solid
        };
        let flowers = bed(&view, true);
        assert!(flowers.colors.contains(&CREAM));
        assert!(flowers.positions.iter().all(|&[x, y, z]| x > 0.
            && x < 16.
            && z > 0.
            && z < 16.
            && (0.0..10.8).contains(&y)));
        assert!(bed(&view, false).positions.is_empty());
        view.map_id = "NewBarkTown".into();
        assert!(bed(&view, true).positions.is_empty());
        view.map_id = "MnWinona".into();
        for tile in &mut view.tiles {
            tile.source.metatile_id = 5;
        }
        assert!(bed(&view, true).positions.is_empty());
    }

    #[test]
    fn trail_blossoms_need_level_rooted_shade_and_stay_behind_the_walk() {
        let mut view = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    let x = i % 4;
                    let z = i / 4;
                    if x < 2 && z < 2 {
                        source_with_tile(5, x, z, 0x1e + u16::from(x) + 32 * u16::from(z))
                    } else {
                        source_with_tile(1, x, z, 6)
                    }
                })
                .collect(),
        );
        let bed = |view: &VisualWorldFrame, corner: f32| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                footing_heights: vec![5.; 16],
                ..Default::default()
            };
            for j in [0, 1, 4, 5] {
                mesh.authored_cells[j] = Some("johto/tree");
            }
            mesh.footing_heights[5] = corner;
            let before = mesh.authored_cells.clone();
            append(
                &mut mesh,
                view,
                &view.tiles.iter().collect::<Vec<_>>(),
                &GRID,
            );
            assert_eq!(mesh.authored_cells, before);
            assert_eq!(mesh.footing_heights[5], corner);
            mesh.solid
        };
        let mut signatures = Vec::new();
        for map in [
            "MnR02C00R00",
            "MnR06C00R00",
            "MnR11C00R00",
            "MnLayeredFen",
            "MnR17C00R00",
        ] {
            view.map_id = map.into();
            let mut found = false;
            for x in (0..48).step_by(2) {
                view.grid_origin = IVec2::new(x, 8);
                let mesh = bed(&view, 5.);
                if mesh.positions.is_empty() {
                    continue;
                }
                assert!(mesh.positions.len() <= 200, "{map}");
                assert!(mesh.positions.iter().any(|p| p[1] == 5.), "{map}");
                assert!(
                    mesh.positions.iter().all(|&[x, y, z]| x > 0.
                        && x < 16.
                        && z > 0.
                        && z < 16.
                        && (5.0..16.).contains(&y)),
                    "{map}"
                );
                assert!(!signatures.contains(&mesh.colors), "{map}");
                signatures.push(mesh.colors);
                assert!(bed(&view, 4.).positions.is_empty(), "{map}");
                found = true;
                break;
            }
            assert!(found, "no exposed plantings on {map}");
        }
    }

    #[test]
    fn minnesota_seedling_table_respects_the_whole_plot_and_the_reading_square() {
        let mut view = frame(
            9,
            4,
            (0..36)
                .map(|i| {
                    let x = i % 9;
                    let id = match x {
                        0..=3 => 0x80,
                        4..=7 => 0x81,
                        _ => 0,
                    };
                    let mut tile = source_with_tile(id, x % 4, i / 9, 0);
                    tile.tileset_id = "johto_modern".into();
                    tile
                })
                .collect(),
        );
        view.map_id = "MnMoorhead".into();
        view.grid_origin = IVec2::new(44, 32);
        let grid = GridGeometry { width: 9, ..GRID };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 36],
            ..Default::default()
        };
        let mut claims = [false; 36];
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let mut reserved = [false; 36];
        reserved[34] = true;
        append_nursery(&mut mesh, &view, &cells, &grid, &mut claims, &reserved);
        assert!(mesh.solid.positions.is_empty());
        reserved[34] = false;
        append_nursery(&mut mesh, &view, &cells, &grid, &mut claims, &reserved);
        assert_eq!(mesh.textured.quad_count(), 32);
        assert!(
            claims
                .iter()
                .enumerate()
                .all(|(i, &taken)| taken == (i % 9 < 8))
        );
        assert!(mesh.solid.positions.iter().all(|&[x, y, z]| x > 0.
            && x < 64.
            && y >= 0.
            && z > 0.
            && z < 32.));
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|&[x, y, z]| x < 16. && z < 16. && y > 16.)
        );
    }

    #[test]
    fn only_complete_dry_civic_beds_gain_low_flowers() {
        let mut view = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    let glyph = [[0x2a, 0x2b], [0x3a, 0x3b]][i / 4 % 2][i % 2];
                    let mut source = source_with_tile(0x13, (i % 4) as u8, (i / 4) as u8, glyph);
                    source.tileset_id = "kanto".into();
                    source
                })
                .collect(),
        );
        view.map_id = "MnStPaul".into();
        for column in 16..=23 {
            view.grid_origin = IVec2::new(4 * column, 28);
            let plants = garden(&view, Kind::KantoBoundaryLand);
            if matches!(column, 18 | 22) {
                assert!(plants.positions.is_empty());
                continue;
            }
            assert!(plants.colors.contains(&GOLD) && plants.colors.contains(&SCARLET));
            assert!(plants.positions.iter().all(|&[x, y, z]| x > 0.
                && x < 32.
                && z > 0.
                && z < 32.
                && (0.0..8. * 1.35).contains(&y)));
        }
        assert!(garden(&view, Kind::KantoBoundaryShore).positions.is_empty());
        view.map_id = "MnWinona".into();
        assert!(garden(&view, Kind::KantoBoundaryLand).positions.is_empty());
        view.map_id = "MnStPaul".into();
        view.tiles[15].source.tile_index = 0x14;
        assert!(garden(&view, Kind::KantoBoundaryLand).positions.is_empty());
    }
}
