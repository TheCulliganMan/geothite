use super::*;
use std::sync::Arc;

fn scene(map: &str) -> VisualWorldFrame {
    VisualWorldFrame {
        map_id: map.into(),
        ..Default::default()
    }
}

fn fixture(b: &'static Binding) -> (Vec<VisualTile>, GridGeometry) {
    let mut cells = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            let i = (y * 4 + x) as usize;
            let source = if (1..=2).contains(&x) && (1..=2).contains(&y) {
                let local = ((y - 1) * 2 + x - 1) as usize;
                VisualTileSource {
                    tileset_id: Arc::from(b.tileset),
                    metatile_id: b.block,
                    subtile_column: b.origin[0] + (local % 2) as u8,
                    subtile_row: b.origin[1] + (local / 2) as u8,
                    tile_index: b.art[local],
                }
            } else {
                VisualTileSource {
                    tileset_id: Arc::from(b.tileset),
                    metatile_id: b.block,
                    subtile_column: 2,
                    subtile_row: 0,
                    tile_index: b.backing[i % 4],
                }
            };
            cells.push(VisualTile {
                animation_frames: None,
                column: x,
                row: y,
                source,
                texture: Handle::default(),
                priority: false,
            });
        }
    }
    (
        cells,
        GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -16.,
            origin_z: -16.,
        },
    )
}
fn placements(
    cells: &[VisualTile],
    g: &GridGeometry,
    profiles: Option<&Document>,
) -> Vec<Placement> {
    resolve(
        &scene("UnlistedNativeMap"),
        &cells.iter().collect::<Vec<_>>(),
        g,
        profiles,
        &vec![false; cells.len()],
    )
}
#[test]
fn complete_native_patterns_select_their_shared_frames() {
    assert_eq!(BINDINGS.len(), 13);
    for b in BINDINGS {
        let (cells, g) = fixture(b);
        let p = placements(&cells, &g, None);
        assert_eq!(p.len(), 1, "{b:?}");
        assert_eq!(p[0].binding.kind, b.kind);
        assert_eq!(p[0].indices(g.width).collect::<Vec<_>>(), [5, 6, 9, 10]);
    }
    assert_eq!(
        BINDINGS
            .iter()
            .filter(|b| b.tileset == "johto" && b.kind == Kind::Modern)
            .count(),
        3
    );
}
#[test]
fn every_changed_identity_and_single_owned_cell_rejects_the_whole_sign() {
    for b in BINDINGS {
        let (base, g) = fixture(b);
        for index in [5, 6, 9, 10] {
            for field in 0..5 {
                let mut cells = base.clone();
                let s = &mut cells[index].source;
                match field {
                    0 => s.tileset_id = Arc::from("different_atlas"),
                    1 => s.metatile_id ^= 1,
                    2 => s.subtile_column ^= 1,
                    3 => s.subtile_row ^= 1,
                    _ => s.tile_index ^= 1,
                }
                assert!(
                    placements(&cells, &g, None).is_empty(),
                    "{b:?}, {index}, {field}"
                );
            }
            let mut reserved = vec![false; base.len()];
            reserved[index] = true;
            assert!(
                resolve(
                    &scene(""),
                    &base.iter().collect::<Vec<_>>(),
                    &g,
                    None,
                    &reserved
                )
                .is_empty()
            );
        }
    }
}
#[test]
fn ground_is_same_atlas_same_palette_block_and_preserves_native_pattern() {
    for b in BINDINGS {
        let (cells, g) = fixture(b);
        let p = placements(&cells, &g, None).remove(0);
        for (i, sample) in p.ground.iter().enumerate() {
            assert_eq!(cells[*sample].source.tile_index, b.backing[i]);
        }
        for mutation in 0..3 {
            let mut changed = cells.clone();
            for (i, cell) in changed.iter_mut().enumerate() {
                if [5, 6, 9, 10].contains(&i) {
                    continue;
                }
                match mutation {
                    0 => cell.source.tileset_id = Arc::from("foreign"),
                    1 => cell.source.metatile_id = 0xffff,
                    _ => cell.source.tile_index = 0xffff,
                }
            }
            assert!(placements(&changed, &g, None).is_empty());
        }
    }
    assert_eq!(
        BINDINGS
            .iter()
            .find(|b| b.tileset == "kanto" && b.block == 0x79)
            .unwrap()
            .backing,
        [0x30, 0x39, 0x39, 0x30]
    );
    assert_eq!(
        BINDINGS
            .iter()
            .find(|b| b.tileset == "park" && b.block == 0x15)
            .unwrap()
            .backing,
        [0x00, 0x16, 0x06, 0x00]
    );
}
#[test]
fn custom_profiles_protect_single_cells_and_incomplete_cropped_drawings() {
    let b = BINDINGS
        .iter()
        .find(|b| b.tileset == "kanto" && b.block == 0x08)
        .unwrap();
    let (cells, g) = fixture(b);
    for tiles in ["[[70]]", "[[70,999],[998,997]]"] {
        let json = format!(
            r#"{{"objects":[{{"name":"Custom sign artwork","tileset":"kanto","metatile":8,"origin":[2,2],"tiles":{tiles},"ground":999,"top_pixels":0,"depth_pixels":2}}]}}"#
        );
        let d: Document = serde_json::from_str(&json).unwrap();
        assert!(placements(&cells, &g, Some(&d)).is_empty());
    }
    let shipped: Document = serde_json::from_slice(include_bytes!(
        "../../../../modpacks/voxel-view/profiles.json"
    ))
    .unwrap();
    assert!(
        resolve(
            &scene("CinnabarIsland"),
            &cells.iter().collect::<Vec<_>>(),
            &g,
            Some(&shipped),
            &vec![false; cells.len()]
        )
        .is_empty()
    );
    assert_eq!(
        resolve(
            &scene("CeladonCity"),
            &cells.iter().collect::<Vec<_>>(),
            &g,
            Some(&shipped),
            &vec![false; cells.len()]
        )
        .len(),
        1
    );
}
#[test]
fn live_text_footprint_footing_and_atomic_append_are_preserved() {
    for b in BINDINGS {
        let (cells, mut g) = fixture(b);
        g.origin_x = -47.;
        g.origin_z = 81.;
        g.tile_width = 7.;
        g.tile_height = 11.;
        let p = placements(&cells, &g, None).remove(0);
        let refs = cells.iter().collect::<Vec<_>>();
        let before = cells.iter().map(|c| c.source.clone()).collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![3.25; cells.len()],
            authored_cells: vec![None; cells.len()],
            ..Default::default()
        };
        let mut claimed = vec![false; cells.len()];
        assert!(append(&mut mesh, &refs, &g, &p, &mut claimed));
        assert_eq!(mesh.footing_heights, vec![3.25; cells.len()]);
        assert_eq!(
            claimed
                .iter()
                .enumerate()
                .filter_map(|(i, &v)| v.then_some(i))
                .collect::<Vec<_>>(),
            [5, 6, 9, 10]
        );
        assert_eq!(
            cells.iter().map(|c| c.source.clone()).collect::<Vec<_>>(),
            before
        );
        assert_eq!(mesh.textured.indices.len(), 30); // Four native floor cells and one live inscription.
        assert!(mesh.textured.positions[..16].iter().all(|v| v[1] == 0.));
        assert!(
            mesh.textured.uvs[..16]
                .iter()
                .all(|&uv| crate::scenery_finish::source_atlas_coordinates(uv).is_none()),
            "floor backing keeps its existing lighting; only the live inscription is tagged"
        );
        let (w, _, n, _) = g.bounds(1, 1);
        let e = w + 2. * g.tile_width;
        let s = n + 2. * g.tile_height;
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .chain(mesh.textured.positions[16..].iter())
                .all(|v| v[0] >= w
                    && v[0] <= e
                    && v[2] >= n
                    && v[2] <= s
                    && v[1] >= 0.
                    && v[1] <= 2. * g.tile_height)
        );
        let [px, py, pw, ph] = b.lettering.map(f32::from);
        assert_eq!(
            mesh.textured.uvs[16..]
                .iter()
                .map(|&uv| crate::scenery_finish::source_atlas_coordinates(uv).unwrap_or(uv))
                .collect::<Vec<_>>(),
            [
                [(1. + px / 8.) / 4., (1. + py / 8.) / 4.],
                [(1. + px / 8.) / 4., (1. + (py + ph) / 8.) / 4.],
                [(1. + (px + pw) / 8.) / 4., (1. + (py + ph) / 8.) / 4.],
                [(1. + (px + pw) / 8.) / 4., (1. + py / 8.) / 4.]
            ]
        );
        assert!(
            mesh.textured.uvs[16..].iter().all(|&uv| {
                crate::scenery_finish::source_atlas_coordinates(uv).is_some()
                    == (b.tileset != "forest")
            }),
            "preserve the forest sign's existing treatment"
        );
        let vertex_count = mesh.solid.positions.len();
        assert!(!append(&mut mesh, &refs, &g, &p, &mut claimed));
        assert_eq!(mesh.solid.positions.len(), vertex_count);
        assert!(
            p.indices(g.width)
                .all(|i| mesh.authored_cells[i] == Some(b.kind.label()))
        );
    }
}
#[test]
fn cropped_or_revised_frames_fall_back_without_partial_claims() {
    for b in BINDINGS {
        let (mut cells, mut g) = fixture(b);
        let p = placements(&cells, &g, None).remove(0);
        cells[10].source.tile_index = 0xffff;
        let mut mesh = TerrainMeshData::default();
        let mut claimed = vec![false; 16];
        assert!(!append(
            &mut mesh,
            &cells.iter().collect::<Vec<_>>(),
            &g,
            &p,
            &mut claimed
        ));
        assert!(mesh.solid.positions.is_empty() && mesh.textured.positions.is_empty());
        assert!(claimed.iter().all(|v| !v));
        g.width = 1;
        g.height = 16;
        assert!(placements(&cells, &g, None).is_empty());
    }
}

#[test]
fn northstar_frames_keep_native_lettering_and_feet_across_connected_maps() {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualSourceRegion;

    let mut view = scene("Route30");
    view.grid_origin = IVec2::new(20, 0);
    view.source_regions = [
        VisualSourceRegion {
            map_id: view.map_id.clone(),
            origin: IVec2::ZERO,
            size: UVec2::splat(20),
        },
        VisualSourceRegion {
            map_id: "MnWinona".into(),
            origin: view.grid_origin,
            size: UVec2::splat(20),
        },
    ]
    .into();
    for b in BINDINGS
        .iter()
        .filter(|b| matches!(b.block, 0x45 | 0x08 | 0x79))
        .chain([&MODERN_NOTICE])
    {
        let (cells, g) = fixture(b);
        let refs: Vec<_> = cells.iter().collect();
        let mut placements = resolve(&view, &refs, &g, None, &[false; 16]);
        assert_eq!(placements.len(), 1, "{b:?}");
        let mut p = placements.remove(0);
        assert!(p.northstar.is_some());
        let build = |p: &Placement| {
            let mut mesh = TerrainMeshData {
                footing_heights: vec![crate::port::PIER_HEIGHT; cells.len()],
                authored_cells: vec![None; cells.len()],
                ..Default::default()
            };
            let mut claimed = [false; 16];
            assert!(append(&mut mesh, &refs, &g, p, &mut claimed));
            (mesh, claimed)
        };
        let (board, claimed) = build(&p);
        p.northstar = None;
        let (original, original_claims) = build(&p);
        assert_eq!(claimed, original_claims);
        assert_eq!(board.authored_cells, original.authored_cells);
        assert_eq!(board.textured.positions, original.textured.positions);
        assert_eq!(board.textured.uvs, original.textured.uvs);
        assert_ne!(board.solid.positions, original.solid.positions);
        let base = if b.block == 0x79 {
            crate::port::PIER_HEIGHT
        } else {
            0.
        };
        let (west, _, _, south) = g.bounds(1, 2);
        assert!(board.solid.positions.iter().any(|v| v[1] == base));
        assert!(board.solid.positions.iter().all(|&[x, y, z]| {
            (west..=west + 2. * g.tile_width).contains(&x)
                && (base..=base + b.kind.height() * g.tile_height).contains(&y)
                && (south - g.tile_height..=south).contains(&z)
        }));
        assert!(board.solid.normals.iter().flatten().all(|v| v.is_finite()));
        let ordinary = resolve(&scene("Route30"), &refs, &g, None, &[false; 16]);
        assert!(ordinary.iter().all(|p| p.northstar.is_none()));
        assert_eq!(ordinary.is_empty(), b.tileset == "johto_modern");
        let mut clipped = view.clone();
        clipped.grid_origin.x -= 2;
        assert!(
            resolve(&clipped, &refs, &g, None, &[false; 16])
                .iter()
                .all(|p| p.northstar.is_none())
        );
    }
}

#[test]
fn exact_northstar_notice_roofs_snow_in_place_without_covering_the_live_lettering(){
    for b in BINDINGS.iter().filter(|b|matches!(b.block,0x45|0x08|0x79)).chain([&MODERN_NOTICE]) {
        let (cells,g)=fixture(b);let refs=cells.iter().collect::<Vec<_>>();
        let mut view=scene("MnWinona");view.snow_ground=Some(false);
        let mut clear_p=resolve(&view,&refs,&g,None,&[false;16]);
        assert_eq!(clear_p.len(),1);let clear_p=clear_p.remove(0);
        assert!(clear_p.northstar.as_ref().is_some_and(|b| !b.has_snow()));
        view.snow_ground=Some(true);let mut snow_p=resolve(&view,&refs,&g,None,&[false;16]);
        assert_eq!(snow_p.len(),1);let snow_p=snow_p.remove(0);
        assert!(snow_p.northstar.as_ref().is_some_and(|b| b.has_snow()));
        let build=|p:&Placement|{
            let mut mesh=TerrainMeshData{footing_heights:vec![crate::port::PIER_HEIGHT;cells.len()],authored_cells:vec![None;cells.len()],..Default::default()};
            let mut claimed=[false;16];assert!(append(&mut mesh,&refs,&g,p,&mut claimed));(mesh,claimed)
        };
        let (clear,claims)=build(&clear_p);let (snow,other)=build(&snow_p);
        assert_eq!(claims,other);assert_eq!(clear.authored_cells,snow.authored_cells);
        assert_eq!(clear.footing_heights,snow.footing_heights);assert_eq!(clear.textured,snow.textured);
        assert_eq!(snow.solid.positions.len(),clear.solid.positions.len()+8);
        let ymax=|m:&TerrainMeshData|m.solid.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        assert_eq!(ymax(&clear),ymax(&snow));
        let (west,_,_,south)=g.bounds(1,2);
        assert!(snow.solid.positions.iter().all(|p|(west..=west+2.*g.tile_width).contains(&p[0])&&(south-g.tile_height..=south).contains(&p[2])));
    }
}

#[test]
fn elevated_pier_notice_and_its_floor_follow_the_deck_without_changing_ownership() {
    let binding = BINDINGS
        .iter()
        .find(|b| b.tileset == "kanto" && b.block == 0x79)
        .unwrap();
    let (cells, g) = fixture(binding);
    let refs = cells.iter().collect::<Vec<_>>();
    let p = placements(&cells, &g, None).remove(0);
    let build = |height| {
        let mut mesh = TerrainMeshData {
            footing_heights: vec![height; cells.len()],
            authored_cells: vec![None; cells.len()],
            ..Default::default()
        };
        let mut claimed = vec![false; cells.len()];
        assert!(append(&mut mesh, &refs, &g, &p, &mut claimed));
        (mesh, claimed)
    };
    let (flat, flat_claims) = build(0.);
    let (raised, raised_claims) = build(crate::port::PIER_HEIGHT);
    assert_eq!(flat_claims, raised_claims);
    assert_eq!(flat.authored_cells, raised.authored_cells);
    assert_eq!(
        raised.footing_heights,
        vec![crate::port::PIER_HEIGHT; cells.len()]
    );
    for (old, new) in [
        (&flat.solid, &raised.solid),
        (&flat.textured, &raised.textured),
    ] {
        assert_eq!(old.indices, new.indices);
        assert_eq!(old.normals, new.normals);
        assert_eq!(old.uvs, new.uvs);
        for (a, b) in old.positions.iter().zip(&new.positions) {
            assert_eq!([a[0], a[2]], [b[0], b[2]]);
            assert!((b[1] - a[1] - crate::port::PIER_HEIGHT).abs() < 0.0001);
        }
    }
}

#[test]
fn sign_clearance_preserves_roots_coverage_models_and_unowned_or_forest_grass() {
    for binding in BINDINGS {
        let (cells, g) = fixture(binding);
        let signs = placements(&cells, &g, None);
        let refs = cells.iter().collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![3.25; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        append(&mut mesh, &refs, &g, &signs[0], &mut vec![false; 16]);
        let first = mesh.solid.positions.len();
        crate::grass_blades::append(&mut mesh.solid, [-8., 0., 8., 16.], 0., 24., [1, 3], true);
        crate::grass_blades::append(
            &mut mesh.solid,
            [100., 108., 100., 108.],
            0.,
            24.,
            [15, 15],
            false,
        );
        let original = mesh.clone();
        let mut unowned = mesh.clone();
        unowned.authored_cells.fill(None);
        let before = unowned.clone();
        clear_grass(&mut unowned, first, 0., [-8., 108., 8., 108.], &g, &signs);
        assert_eq!(unowned, before, "unappended/custom signs cannot trim grass");
        clear_grass(&mut mesh, first, 0., [-8., 108., 8., 108.], &g, &signs);
        if binding.kind == Kind::Forest {
            assert_eq!(mesh, original);
            continue;
        }
        assert_eq!(
            &mesh.solid.positions[..first],
            &original.solid.positions[..first],
            "sign geometry"
        );
        assert_eq!(
            mesh.textured, original.textured,
            "live lettering and ground"
        );
        assert_eq!(mesh.footing_heights, original.footing_heights);
        assert_eq!(mesh.authored_cells, original.authored_cells);
        assert_eq!(
            mesh.solid.indices, original.solid.indices,
            "same blade coverage"
        );
        assert_eq!(mesh.solid.colors, original.solid.colors);
        assert!(
            mesh.solid.positions[first..]
                .iter()
                .zip(&original.solid.positions[first..])
                .any(|(a, b)| a[1] < b[1] - 1.),
            "nearby blades expose the board"
        );
        for i in first..mesh.solid.positions.len() {
            let a = mesh.solid.positions[i];
            let b = original.solid.positions[i];
            assert_eq!([a[0], a[2]], [b[0], b[2]], "roots and occupied footprint");
            assert!(a[1] >= 0. && a[1] <= b[1]);
            assert!(
                (mesh.solid.uvs[i][1] - a[1]).abs() < 0.0001,
                "wind height follows the shorter blade"
            );
            assert!((Vec3::from_array(mesh.solid.normals[i]).length() - 1.).abs() < 0.0001);
            if b[1] == 0. || b[0] > 90. {
                assert_eq!(a, b, "roots and distant grass stay exact");
            }
        }
    }
}

#[test]
fn exact_early_town_wooden_boards_preserve_native_lettering_and_season_shape() {
    let b=BINDINGS.iter().find(|b|b.tileset=="johto"&&b.block==0x45&&b.origin==[0,0]).unwrap();
    let mut count=0;
    for map in ["MnWinona","MnMankato","MnStCloud","MnMoorhead"] {for z in 0..72 {for x in 0..96 {
        if early_wood_site(map,[x,z],b){count+=1;assert!(!early_wood_site(map,[x+1,z],b));assert!(!early_wood_site("MnRochester",[x,z],b));}
    }}}
    assert_eq!(count,19);
    let (cells,g)=fixture(b);let refs=cells.iter().collect::<Vec<_>>();
    let mut f=scene("MnMankato");f.grid_origin=bevy::prelude::IVec2::new(75,39);f.snow_ground=Some(false);
    let build=|f:&VisualWorldFrame|{let p=resolve(f,&refs,&g,None,&[false;16]);assert_eq!(p.len(),1);assert!(p[0].northstar.as_ref().is_some_and(|board| board.early_wood));let mut m=TerrainMeshData{authored_cells:vec![None;16],..Default::default()};let mut claims=[false;16];assert!(append(&mut m,&refs,&g,&p[0],&mut claims));m};
    let a=build(&f);f.snow_ground=Some(true);let winter=build(&f);
    assert_eq!(a.solid.positions,winter.solid.positions);assert_ne!(a.solid.colors,winter.solid.colors);
    assert_eq!(a.textured.positions,winter.textured.positions);assert_eq!(a.textured.uvs,winter.textured.uvs);
}

#[test]
fn native_stcloud_and_moorhead_notices_keep_exact_ink_and_snow_shape() {
    let b=&MODERN_NOTICE;
    for (name,sites) in [
        ("MnStCloud",&[(13,3),(21,3),(2,5),(13,11),(14,12),(2,14)][..]),
        ("MnMoorhead",&[(6,2),(14,5),(6,7)][..]),
    ] {
        for &(x,z) in sites {
            let (cells,g)=fixture(b);
            let refs=cells.iter().collect::<Vec<_>>();
            let mut f=scene(name);
            f.grid_origin=bevy::prelude::IVec2::new(x*4-1,z*4-1);
            f.snow_ground=Some(false);
            let build=|f:&VisualWorldFrame|{
                let p=resolve(f,&refs,&g,None,&[false;16]);
                assert_eq!(p.len(),1);
                assert!(p[0].northstar.as_ref().is_some_and(|b| b.early_wood));
                let mut m=TerrainMeshData{authored_cells:vec![None;16],..Default::default()};
                let mut claims=[false;16];
                assert!(append(&mut m,&refs,&g,&p[0],&mut claims));
                assert_eq!(claims.iter().filter(|&&q|q).count(),4);
                m
            };
            let a=build(&f);
            f.snow_ground=Some(true);
            let b=build(&f);
            assert_eq!(a.solid.positions,b.solid.positions);
            assert_ne!(a.solid.colors,b.solid.colors);
            assert_eq!(a.textured.positions,b.textured.positions);
            assert_eq!(a.textured.uvs,b.textured.uvs);
        }
    }
}

#[test]
fn route19_north_native_notices_are_small_wood_not_civic_billboards() {
    let sites=[(27,7),(18,10),(20,17),(7,18),(11,22)];
    let binding=BINDINGS.iter().find(|b| b.tileset=="johto"&&b.block==0x45).unwrap();
    for b in [binding,&MODERN_NOTICE] {
        for y in 0..24 {for x in 0..32 {
            assert_eq!(early_wood_site("MnR19C00R00",[x*4,y*4],b),sites.contains(&(x,y)));
            assert!(!early_wood_site("MnR19C00R01",[x*4,y*4],b));
            assert!(!early_wood_site("MnR19C00R00",[x*4+1,y*4],b));
        }}
        for (x,y) in sites {
            let (cells,g)=fixture(b);
            let refs=cells.iter().collect::<Vec<_>>();
            let mut f=scene("MnR19C00R00");
            f.grid_origin=bevy::prelude::IVec2::new(x*4-1,y*4-1);
            f.snow_ground=Some(false);
            let build=|f:&VisualWorldFrame| {
                let p=resolve(f,&refs,&g,None,&[false;16]);
                assert_eq!(p.len(),1);
                assert!(p[0].northstar.as_ref().is_some_and(|b| b.early_wood));
                let mut m=TerrainMeshData { authored_cells:vec![None;16], ..Default::default() };
                let mut claims=[false;16];
                assert!(append(&mut m,&refs,&g,&p[0],&mut claims));
                assert_eq!(claims.iter().filter(|&&c|c).count(),4);
                m
            };
            let clear=build(&f);f.snow_ground=Some(true);let snow=build(&f);
            assert_eq!(clear.solid.positions,snow.solid.positions);
            assert_ne!(clear.solid.colors,snow.solid.colors);
            assert_eq!(clear.textured.positions,snow.textured.positions);
            assert_eq!(clear.textured.uvs,snow.textured.uvs);
        }
    }
}

#[test]
fn authentic_winona_garden_notice_replaces_only_its_complete_floor_plot() {
    let b=BINDINGS.iter().find(|b|b.tileset=="johto"&&b.block==0x45&&b.origin==[0,0]).unwrap();
    let (mut cells,g)=fixture(b);
    let glyphs=[78,79,6,6,94,95,6,6,6,6,6,6,6,6,6,6];
    for (i,t) in cells.iter_mut().enumerate() {t.source.metatile_id=0x45;t.source.subtile_column=(i%4)as u8;t.source.subtile_row=(i/4)as u8;t.source.tile_index=glyphs[i];}
    let mut f=scene("MnWinona");f.grid_origin=bevy::prelude::IVec2::new(24,20);f.snow_ground=Some(false);
    let render=|f:&VisualWorldFrame,cells:&[VisualTile]| {
        let refs=cells.iter().collect::<Vec<_>>();let p=resolve(f,&refs,&g,None,&[false;16]);assert_eq!(p.len(),1);
        let mut m=TerrainMeshData{authored_cells:vec![None;16],footing_heights:vec![0.;16],..Default::default()};let mut claims=[false;16];
        assert!(append(&mut m,&refs,&g,&p[0],&mut claims));
        (m,claims)
    };
    let (clear,c)=render(&f,&cells);assert_eq!(c,[true;16]);
    assert_eq!(clear.authored_cells.iter().filter(|&&x|x==Some("northstar/winona-garden-notice-sand")).count(),12);
    f.snow_ground=Some(true);let (snow,c)=render(&f,&cells);assert_eq!(c,[true;16]);assert_eq!(clear.solid.positions,snow.solid.positions);assert_ne!(clear.solid.colors,snow.solid.colors);assert_eq!(clear.textured.uvs,snow.textured.uvs);
    // A modified floor blocks the new complete-plot underlay but not the
    // exact original notice body or its live lettering.
    cells[15].source.tile_index=5;let (changed,c)=render(&f,&cells);assert_eq!(c.iter().filter(|&&q|q).count(),4);assert!(changed.authored_cells.iter().all(|&v|v!=Some("northstar/winona-garden-notice-sand")));
    assert_eq!(snow.textured.uvs.len(),4);assert_eq!(changed.textured.uvs.len(),20);
}
