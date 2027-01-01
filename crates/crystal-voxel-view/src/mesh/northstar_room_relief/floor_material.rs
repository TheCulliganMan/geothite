//! High-resolution analytic room floor finishes. Source glyph footprints
//! and exact live source signatures remain authoritative. No gameplay or
//! footing changes: a sub-pixel surface replaces only the raster appearance.
use super::*;
use std::collections::BTreeMap;

#[path = "medical_rooms/ward_floor.rs"]
mod ward_floor;

type FloorMap = BTreeMap<String, Vec<String>>;
fn floors() -> &'static FloorMap {
    static DATA: OnceLock<FloorMap> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("floor_material_plans.json"))
            .expect("reviewed original Northstar floor material plan")
    })
}
const UV_START: f32 = 84050.;
const UV_Y: f32 = 10000.;
const UV_STRIDE: f32 = 1024.;

fn medical_kind(name:&str)->Option<u8> { match name { "MnMinneapolisPulseLab"|"MnRochesterMobilityLab"=>Some(24), "MnMinneapolisDeviceWorks"=>Some(25), _=>None } }
fn material(name: &str, x: usize, z: usize) -> Option<u8> {
    if let Some(floor) = super::pine_camp::floor(name, x, z) {
        return Some(floor);
    }
    if matches!(name,"TradeCenter"|"TimeCapsule") && plans().iter().find(|p|p.map==name).is_some_and(|p|super::link::cable_surface(p,x,z)){return Some(5);}
    if let Some(kind)=medical_kind(name) { return plans().iter().find(|p|p.map==name)?.cell(x,z).filter(|&(b,r)| b==0 && r==b'.').map(|_|kind); }
    if name=="MnIceCargoBasement" {
        // Plain steel deck from the exact underground $48 source.
        // Keep the eight bus/rail blocks, grilles, shutters, stairs and
        // original control faces native; no repaint of a gameplay sign.
        return plans().iter().find(|p|p.map==name)?.cell(x,z)
            .filter(|&(b,r)|b==0x48 && r==b'.').map(|_|26);
    }
    let c = *floors().get(name)?.get(z)?.as_bytes().get(x)?;
    (b'a'..=b'q').contains(&c).then(|| c - b'a').or_else(|| (b's'..=b'x').contains(&c).then(|| c - b'a'))
}
fn uv(kind: u8, x: f32, z: f32) -> [f32; 2] {
    [UV_START + x, UV_Y + UV_STRIDE * f32::from(kind) + z]
}
/// The actual floor continues beneath an authenticated furniture footprint.
/// A flat raster miniature underneath a 3D organ/cabinet makes a false
/// painted plinth visible around its feet. Preserve the native collision;
/// choose the room material, with the authored lounge-pad placement.
fn furnishing_kind(p: &Plan, x: usize, z: usize, role: u8) -> Option<u8> {
    if p.style == "trade" {
        return Some(super::trade_walls::floor(&p.map, x));
    }
    if p.style == "rochester-home" {
        return Some(match p.map.as_str() {
            "MnRochesterCameraHouse" | "MnRochesterClerkHouse" => 1,
            "MnRochesterBikeHouse" => 2,
            _ => 0,
        });
    }
    if p.style == "workshop" {
        return super::workshops::floor(&p.map, x, z);
    }
    if p.style == "pine-camp" {
        return super::pine_camp::floor(&p.map, x, z);
    }
    if p.bank == "lighthouse" {
        return lighthouse::floor(p, x, z);
    }
    if let Some(kind)=medical_kind(&p.map) { return (matches!(role,b'D'|b'M') && x>=2 && z>=2 && x+2<p.width && z+2<p.height).then_some(kind); }
    Some(match p.map.as_str() {
        "MnItascaGatehouse" | "MnGrandMaraisShoreGate" | "MnTallTaleForestGate" => 0,
        "MnR19DetroitGate" => 2,
        "MnDuluthManorHall" => 0,
        "MnDuluthManorGallery" => 1,
        "MnDuluthManorAttic" => 2,
        "Pokecenter2F" => {
            if z >= 8 && matches!(role, b'b' | b'c' | b'd' | b'h') {
                if x < 12 {
                    7
                } else if x >= 16 {
                    8
                } else {
                    6
                }
            } else {
                5
            }
        }
        "TradeCenter" | "Colosseum" | "TimeCapsule" => 5,
        "MnIceOperations" => 17,
        "MnStCloudStoneWorks" => 5,
        "MnMinneapolisDispatcherHouse" => 18,
        "MnDuluthOreBridge" => 23,
        _ => return None,
    })
}

/// Paint only the original solid plot(s) already admitted by the room
/// fingerprint. UV is absolute source pixels, not a repeated donor tile.
pub(super) fn has_furnishing_material(k: &Kit<'_>) -> bool {
    furnishing_kind(&plans()[k.plot.plan], k.plot.x, k.plot.z, k.plot.role).is_some()
}
pub(super) fn furnishing_base(k: &mut Kit<'_>, w: usize, h: usize) -> bool {
    let p = &plans()[k.plot.plan];
    let Some(_) = furnishing_kind(p, k.plot.x, k.plot.z, k.plot.role) else {
        return false;
    };
    for z in 0..h {
        for x in 0..w {
            let kind = furnishing_kind(p, k.plot.x + x, k.plot.z + z, k.plot.role).unwrap();
            let left = 16. * x as f32 / w as f32;
            let right = 16. * (x + 1) as f32 / w as f32;
            let top = 16. * z as f32 / h as f32;
            let bottom = 16. * (z + 1) as f32 / h as f32;
            let y = 0.12;
            let ux = (k.plot.x + x) as f32 * 16.;
            let uz = (k.plot.z + z) as f32 * 16.;
            let points = [
                [left, y, top],
                [left, y, bottom],
                [right, y, bottom],
                [right, y, top],
            ]
            .map(|v| k.point(v));
            append_quad(
                &mut k.mesh.solid,
                points,
                [0., 1., 0.],
                [
                    uv(kind, ux, uz),
                    uv(kind, ux, uz + 16.),
                    uv(kind, ux + 16., uz + 16.),
                    uv(kind, ux + 16., uz),
                ],
                [1.; 4],
            );
        }
    }
    true
}

// Arrival anchors are walkable boards or runner. Only the two active
// squares on each side should read as a doorway.
fn reviewed_threshold(name: &str, x: usize, z: usize, block: u16, kind: u8) -> bool {
    matches!((name, x, z, block, kind),
        ("MnR19DetroitGate", 4, 1, 0x04, 2)
        | ("MnR19DetroitGate", 4, 6, 0x68, 2)
        | ("MnMinneapolisDispatcherHouse", 5, 6, 0x21, 18)
        | ("MnMinneapolisDispatcherHouse", 5 | 6, 7, 0x21 | 0x22, 20)
        | ("MnDuluthOreBridge", 4, 8, 0x0b, 23)
        | ("MnDuluthOreBridge", 4 | 5, 9, 0x0b, 23))
}
/// Raised platforms and occupied plots retain the material of their owner.
pub(super) fn can_cover(mesh: &TerrainMeshData, g: &GridGeometry, i: usize) -> bool {
    matches!(
        mesh.authored_cells.get(i).copied().flatten(),
        None | Some(
            "special-room:surface-ceramic"
                | "special-room:surface-timber"
                | "special-room:surface-stone"
                | "special-room:surface-live-inlay"
        )
    ) && !mesh.footing_heights.get(i).is_some_and(|h| h.abs() > 0.05 * g.tile_height)
}

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let Some(p) = plans().iter().find(|p| p.map == frame.map_id.as_ref()) else {
        return;
    };
    if (p.bank != "lighthouse" && p.map != "MnIceCargoBasement" && p.style != "pine-camp" && p.style != "rochester-home"
        && p.style != "trade" && p.style != "workshop" && medical_kind(&p.map).is_none() && !floors().contains_key(&p.map))
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
    {
        return;
    }
    let mut inlay = super::workshops::FloorInlay::for_room(&p.map);
    for tile in frame.tiles.iter() {
        let (col, row) = (tile.column as usize, tile.row as usize);
        if col >= g.width || row >= g.height || tile.priority {
            continue;
        }
        let (sx, sz) = (
            frame.grid_origin.x + col as i32,
            frame.grid_origin.y + row as i32,
        );
        if sx < 0 || sz < 0 {
            continue;
        }
        let (x, z) = (sx as usize / 2, sz as usize / 2);
        // Keep the arrival anchor's warp and footing while matching the
        // surrounding floor. The exit itself never carries the floor role.
        let arrival = matches!(p.style.as_str(), "rochester-home" | "trade") && z + 2 == p.height
            && p.cell(x,z).is_some_and(|(_,role)| role == b'f')
            && frame.boundary_warps.iter().any(|w| w.x == x as i32 && w.y == z as i32);
        let Some(kind) = lighthouse::floor(p, x, z)
            .or_else(|| if arrival { furnishing_kind(p,x,z,b'f') } else { None })
            .or_else(|| super::workshops::floor(&p.map, x, z))
            .or_else(|| material(&p.map, x, z))
        else {
            continue;
        };
        let Some((expected, role)) = p.cell(x, z) else {
            continue;
        };
        if role != b'.' && !arrival { continue; }
        let source = &tile.source;
        let cable=super::link::cable_surface(p,x,z);
        if cable && source.tile_index!=1 {continue;}
        if p.map=="MnIceCargoBasement" {
            const GLYPHS:[u16;16]=[246,245,246,245,244,243,244,243,246,245,246,245,244,243,244,243];
            if source.subtile_row>=4 || source.subtile_column>=4
                || source.tile_index!=GLYPHS[source.subtile_row as usize*4+source.subtile_column as usize] {
                continue;
            }
        }
        if medical_kind(&p.map).is_some() && source.tile_index!=16 {continue;}
        let reviewed_threshold = arrival || reviewed_threshold(&p.map, x, z, expected, kind)
            || (p.style == "workshop" && expected == 0x0b && z == 6 && (2..4).contains(&x));
        if source.tileset_id.as_ref() != p.bank
            || source.metatile_id != expected
            || source.subtile_column as usize != sx as usize % 4
            || source.subtile_row as usize != sz as usize % 4
            || (!reviewed_threshold && frame
                .boundary_warps
                .iter()
                .any(|w| w.x == x as i32 && w.y == z as i32))
        {
            continue;
        }
        let i = row * g.width + col;
        if !can_cover(mesh, g, i) {
            continue;
        }
        let (w, e, n, s) = g.bounds(col, row);
        let y = 0.12 * g.tile_height / 8.;
        let u = sx as f32 * 8.;
        let v = sz as f32 * 8.;
        append_quad(
            &mut mesh.solid,
            [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
            [0., 1., 0.],
            [
                uv(kind, u, v),
                uv(kind, u, v + 8.),
                uv(kind, u + 8., v + 8.),
                uv(kind, u + 8., v),
            ],
            [1.; 4],
        );
        if let Some(inlay) = &mut inlay {
            inlay.cover(sx as usize, sz as usize, col, row);
        }
        if cable {super::link::cable_floor(mesh,g,col,row,sx as usize,sz as usize,&p.map);}
        if p.map == "MnRochesterMobilityLab" {
            ward_floor::inlay(mesh, g, col, row, sx as usize, sz as usize);
        }
        if p.map=="MnIceCargoBasement" {
            super::marked_decks::cargo(mesh,g,col,row,sx as usize,sz as usize);
        }
    }
    if let Some(inlay) = inlay {
        inlay.place(mesh, g);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_arrival_anchors_finish_without_claiming_unrelated_warps() {
        for (name, arrival, exits) in [
            ("MnMinneapolisDispatcherHouse", (5,6), [(5,7),(6,7)]),
            ("MnDuluthOreBridge", (4,8), [(4,9),(5,9)]),
        ] {
            let plan=plans().iter().find(|p|p.map==name).unwrap();
            for z in 0..plan.height { for x in 0..plan.width {
                let (block,role)=plan.cell(x,z).unwrap();
                let kind=material(name,x,z).unwrap_or(255);
                assert_eq!(reviewed_threshold(name,x,z,block,kind),(x,z)==arrival || exits.contains(&(x,z)));
                if (x,z)==arrival { assert_eq!(role,b'.'); assert!(!reviewed_threshold(name,x,z,block+1,kind)); }
            }}
        }
    }
    #[test]
    fn passive_anchors_receive_four_flat_quads_without_owning_footing() {
        use bevy::prelude::{IVec2,UVec2};
        use crystal_render_api::VisualTileSource;
        for (name,x,z) in [("MnMinneapolisDispatcherHouse",5usize,6usize),("MnDuluthOreBridge",4usize,8usize)] {
            let p=plans().iter().find(|p|p.map==name).unwrap();
            let block=p.cell(x,z).unwrap().0;
            let mut frame=VisualWorldFrame{
                map_id:name.into(),source_map_size_core_tiles:Some(UVec2::new(p.width as u32,p.height as u32)),
                grid_origin:IVec2::new((x*2) as i32,(z*2) as i32),grid_size:UVec2::splat(2),
                boundary_warps:vec![IVec2::new(x as i32,z as i32)].into(),
                tiles:(0..4).map(|i|VisualTile{
                    column:(i%2)as u32,row:(i/2)as u32,
                    source:VisualTileSource{tileset_id:p.bank.as_str().into(),metatile_id:block,subtile_column:(2*(x%2)+i%2)as u8,subtile_row:(2*(z%2)+i/2)as u8,tile_index:0},
                    texture:Default::default(),animation_frames:None,priority:false,
                }).collect(), ..Default::default()
            };
            let grid=GridGeometry{width:2,height:2,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
            let mut mesh=TerrainMeshData{footing_heights:vec![0.;4],authored_cells:vec![None;4],..Default::default()};
            append(&mut mesh,&frame,&grid);
            assert_eq!(mesh.solid.positions.len(),16);
            assert!(mesh.solid.positions.iter().all(|p|(p[1]-0.12).abs()<0.00001));
            assert_eq!(mesh.footing_heights,vec![0.;4]);
            assert_eq!(mesh.authored_cells,vec![None;4]);
            // Changed source and an unrelated live profile are never covered.
            frame.tiles[0].source.metatile_id^=1;
            let mut mesh=TerrainMeshData{footing_heights:vec![0.;4],authored_cells:vec![None,Some("custom"),None,None],..Default::default()};
            append(&mut mesh,&frame,&grid);
            assert_eq!(mesh.solid.positions.len(),8);
            assert_eq!(mesh.authored_cells[1],Some("custom"));
        }
    }
    #[test]
    fn cargo_steel_floor_only_owns_authentic_plain_deck(){
        let p=plans().iter().find(|p|p.map=="MnIceCargoBasement").unwrap();
        let mut count=0;
        for z in 0..p.height {for x in 0..p.width{
            let (block,role)=p.cell(x,z).unwrap();
            let want=(block==0x48 && role==b'.').then_some(26);
            assert_eq!(material(&p.map,x,z),want);
            if want.is_some(){count+=1;}
        }}
        assert!(count>150);
        assert_eq!(material(&p.map,11,12),Some(26),"actual player guard approach");
        assert_eq!(material(&p.map,12,12),Some(26),"actual guard approach");
        assert_eq!(material(&p.map,9,12),Some(26),"actual witnessed battle target");
        assert_eq!(material(&p.map,5,18),None,"real exit untouched");
        assert_eq!(material(&p.map,23,4),None,"relay warp untouched");
    }

    #[test]
    fn witnessed_cargo_battle_cells_keep_steel_and_lane_geometry_at_actual_padded_origin() {
        use bevy::prelude::{IVec2,UVec2};
        use crystal_render_api::VisualTileSource;
        let origin=IVec2::splat(-36);
        let glyphs=[246,245,246,245,244,243,244,243,246,245,246,245,244,243,244,243];
        let mut frame=VisualWorldFrame{
            map_id:"MnIceCargoBasement".into(),source_map_size_core_tiles:Some(UVec2::new(30,24)),
            grid_origin:origin,grid_size:UVec2::splat(120),tile_size:bevy::prelude::Vec2::splat(32.),
            ..Default::default()
        };
        for (x,z) in [(9,12),(11,12),(12,14)] {for dy in 0..2 {for dx in 0..2 {
            let (sx,sz)=(x*2+dx,z*2+dy);
            frame.tiles.push(VisualTile {
                column:(sx-origin.x) as u32,row:(sz-origin.y) as u32,
                source:VisualTileSource{tileset_id:"underground".into(),
                    metatile_id:if z==14{0x55}else{0x48},
                    subtile_column:(sx%4)as u8,subtile_row:(sz%4)as u8,
                    tile_index:glyphs[(sz%4*4+sx%4)as usize]},
                texture:Default::default(),animation_frames:None,priority:false,
            });
        }}}
        let grid=GridGeometry {width:120,height:120,tile_width:32.,tile_height:32.,origin_x:0.,origin_z:0.};
        let mut mesh=TerrainMeshData {footing_heights:vec![0.;14400],authored_cells:vec![None;14400],..Default::default()};
        append(&mut mesh,&frame,&grid);
        let is_cargo=|v:&[f32;2]|(84050.0..84900.0).contains(&v[0])&&(36624.0..37648.0).contains(&v[1]);
        assert_eq!(mesh.solid.uvs.iter().filter(|v|is_cargo(v)).count(),8*4);
        assert!(mesh.solid.positions.len()>8*4,"painted lane and physical panel details must accompany correct source");
        assert!(mesh.solid.positions.iter().all(|p|p[1] <= 0.64 && p[1]>=0.));
        assert!(mesh.footing_heights.iter().all(|&v|v==0.));
        assert!(mesh.authored_cells.iter().all(Option::is_none));
        frame.tiles[0].source.tile_index^=1;
        let mut changed=TerrainMeshData{footing_heights:mesh.footing_heights,authored_cells:mesh.authored_cells,..Default::default()};
        append(&mut changed,&frame,&grid);
        assert_eq!(changed.solid.uvs.iter().filter(|v|is_cargo(v)).count(),7*4);
    }

    #[test]
    fn dispatcher_home_material_charts_keep_original_walk_and_mat_plots() {
        let p=plans().iter().find(|p| p.map=="MnMinneapolisDispatcherHouse").unwrap();
        let mut counts=[0usize;3];
        for z in 0..p.height {
            for x in 0..p.width {
                let (block, role)=p.cell(x,z).unwrap();
                let got=material(&p.map,x,z);
                if role!=b'.' {assert_eq!(got,None);continue;}
                let kind=if (3..=6).contains(&x)&&(3..=4).contains(&z) {19}
                    else if (5..=6).contains(&x)&&z==7 {20}
                    else {18};
                assert_eq!(got,Some(kind));
                if kind==20 {assert!(matches!(block,0x21|0x22));}
                counts[usize::from(kind-18)]+=1;
            }
        }
        assert_eq!(counts,[64,8,2]);
        assert_eq!(furnishing_kind(p,1,3,b'd'),Some(18));
    }
    #[test]
    fn north_bell_bridge_material_chart_keeps_exact_native_aisle_and_threshold(){
        let p=plans().iter().find(|p|p.map=="MnDuluthOreBridge").unwrap();
        let mut n=0;
        for z in 0..p.height{for x in 0..p.width{
            let (block,role)=p.cell(x,z).unwrap();
            let k=material(&p.map,x,z);
            if role==b'.'{assert_eq!(k,Some(23));n+=1;
                if z==9&&(4..=5).contains(&x){assert_eq!(block,0x0b);}
            }else{assert_eq!(k,None);}
        }}
        assert!(n>=60);
        assert_eq!(furnishing_kind(p,4,2,b'o'),Some(23));
    }

    #[test]
    fn furniture_underlay_matches_room_and_lounge_zone() {
        let p = plans().iter().find(|p| p.map == "Pokecenter2F").unwrap();
        assert_eq!(furnishing_kind(p, 4, 8, b'b'), Some(7));
        assert_eq!(furnishing_kind(p, 18, 8, b'c'), Some(8));
        assert_eq!(furnishing_kind(p, 20, 2, b'g'), Some(5));
        for (name, want) in [
            ("MnDuluthManorHall", 0),
            ("MnDuluthManorGallery", 1),
            ("MnDuluthManorAttic", 2),
        ] {
            assert_eq!(
                furnishing_kind(plans().iter().find(|p| p.map == name).unwrap(), 4, 0, b'O'),
                Some(want)
            );
        }
    }
    #[test]
    fn operations_steel_matches_only_original_floor_not_ladders_pads_and_shutters() {
        let p = plans().iter().find(|p| p.map == "MnIceOperations").unwrap();
        let (mut plain, mut tread) = (0, 0);
        for z in 0..p.height {
            for x in 0..p.width {
                let (block, role) = p.cell(x, z).unwrap();
                let got = material(&p.map, x, z);
                match block {
                    0x57 if role == b'.' => {
                        assert_eq!(got, Some(15));
                        plain += 1;
                    }
                    0x68 if role == b'.' => {
                        assert_eq!(got, Some(16));
                        tread += 1;
                    }
                    _ => assert_eq!(
                        got, None,
                        "native control or apparatus {block:02x} at {x},{z}"
                    ),
                }
            }
        }
        assert_eq!((plain, tread), (400, 36));
        assert_eq!(furnishing_kind(p, 8, 8, b'v'), Some(17));
        assert_eq!(material(&p.map, 5, 18), None); // ladder/arrow 4d stays native
        assert_eq!(material(&p.map, 6, 8), None); // actual security shutter
        assert_eq!(material(&p.map, 5, 4), None); // authentic H panel
    }

    #[test]
    fn room_floor_materials_match_exact_native_unclaimed_plans() {
        let mut cells = 0;
        for (name, rows) in floors() {
            let p = plans().iter().find(|p| p.map == *name).unwrap();
            assert_eq!(rows.len(), p.height);
            for (z, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), p.width);
                for x in 0..p.width {
                    if let Some(k) = material(name, x, z) {
                        assert!(k <= 23 && p.role(x, z) == b'.');
                        cells += 1;
                    }
                }
            }
        }
        assert!(cells > 1000);
        assert_eq!(material("Pokecenter2F", 13, 11), Some(9));
        assert_eq!(material("MnDuluthManorHall", 11, 6), Some(3));
        assert_eq!(material("MnDuluthManorHall", 20, 2), None);
    }
}

#[cfg(test)]
mod medtech_tests {
    use super::*;
    #[test]
    fn clinical_steel_and_ceramic_floors_admit_only_exact_house_blocks() {
        for (name,kind) in [("MnMinneapolisPulseLab",24),("MnMinneapolisDeviceWorks",25),("MnRochesterMobilityLab",24)] {
            let p=plans().iter().find(|p|p.map==name).unwrap();
            let mut count=0;
            for z in 0..p.height {for x in 0..p.width {
                let (block,role)=p.cell(x,z).unwrap();
                assert_eq!(material(name,x,z),(block==0 && role==b'.').then_some(kind));
                if material(name,x,z).is_some() {count+=1;}
            }}
            assert!(count>75);
            assert_eq!(material(name,0,4),None);
            assert_eq!(material(name,p.width/2,12),None);
            assert_eq!(furnishing_kind(p,2,2,b'D'),Some(kind));
            assert_eq!(furnishing_kind(p,2,0,b'M'),None);
            assert_eq!(furnishing_kind(p,8,4,b'.'),None);
        }
    }
}
