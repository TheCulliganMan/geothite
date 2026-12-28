//! High-resolution analytic room floor finishes. Source glyph footprints
//! and exact live source signatures remain authoritative. No gameplay or
//! footing changes: a sub-pixel surface replaces only the raster appearance.
use super::*;
use std::collections::BTreeMap;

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

fn material(name: &str, x: usize, z: usize) -> Option<u8> {
    if name=="MnIceCargoBasement" {
        // Plain steel deck from the exact underground $48 source.
        // Keep the eight bus/rail blocks, grilles, shutters, stairs and
        // original control faces native; no repaint of a gameplay sign.
        return plans().iter().find(|p|p.map==name)?.cell(x,z)
            .filter(|&(b,r)|b==0x48 && r==b'.').map(|_|17);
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
    Some(match p.map.as_str() {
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

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let Some(p) = plans().iter().find(|p| p.map == frame.map_id.as_ref()) else {
        return;
    };
    if (p.map!="MnIceCargoBasement" && !floors().contains_key(&p.map))
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
    {
        return;
    }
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
        let Some(kind) = material(&p.map, x, z) else {
            continue;
        };
        let Some((expected, b'.')) = p.cell(x, z) else {
            continue;
        };
        let source = &tile.source;
        if p.map=="MnIceCargoBasement" {
            const GLYPHS:[u16;16]=[246,245,246,245,244,243,244,243,246,245,246,245,244,243,244,243];
            if source.subtile_row>=4 || source.subtile_column>=4
                || source.tile_index!=GLYPHS[source.subtile_row as usize*4+source.subtile_column as usize] {
                continue;
            }
        }
        let reviewed_threshold=kind==20 ||
            (kind==23 && p.map=="MnDuluthOreBridge" && z==9 && (4..=5).contains(&x));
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
        // A model's actual raised platform, threshold, chair and other
        // collision/footing envelope is not a floor finish. Existing flat
        // ceramic/timber/inlay surface claims are safe to resurface.
        if !matches!(
            mesh.authored_cells.get(i).copied().flatten(),
            None | Some(
                "special-room:surface-ceramic"
                    | "special-room:surface-timber"
                    | "special-room:surface-stone"
                    | "special-room:surface-live-inlay"
            )
        ) || mesh
            .footing_heights
            .get(i)
            .is_some_and(|h| h.abs() > 0.05 * g.tile_height)
        {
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
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cargo_steel_floor_only_owns_authentic_plain_deck(){
        let p=plans().iter().find(|p|p.map=="MnIceCargoBasement").unwrap();
        let mut count=0;
        for z in 0..p.height {for x in 0..p.width{
            let (block,role)=p.cell(x,z).unwrap();
            let want=(block==0x48 && role==b'.').then_some(17);
            assert_eq!(material(&p.map,x,z),want);
            if want.is_some(){count+=1;}
        }}
        assert!(count>150);
        assert_eq!(material(&p.map,11,12),Some(17),"actual player guard approach");
        assert_eq!(material(&p.map,12,12),Some(17),"actual guard approach");
        assert_eq!(material(&p.map,9,12),Some(17),"actual witnessed battle target");
        assert_eq!(material(&p.map,5,18),None,"real exit untouched");
        assert_eq!(material(&p.map,23,4),None,"relay warp untouched");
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
                        assert!(k <= 16 && p.role(x, z) == b'.');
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
