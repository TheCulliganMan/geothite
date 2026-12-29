//! Explicit room/party fixtures; all traversal and interaction use production input.
#[path = "residential_rooms.rs"]
mod residential_rooms;

use std::path::PathBuf;

use bevy::prelude::{Assets, Image, Mut};
use crystal_assets::timber_interiors;
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use image::imageops;
use serde_json::Value;

use super::super::{BevyRuntimeShell, VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{fixture, load, resident, talk, target_name, travel, walk};
use super::{
    CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, RenderedViewport,
    pokemon_overworld_context_canvas_scaled, tile_animation_app, winona,
};

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn restored_hall_of_fame_native_room_mesh_and_record_warp_receipt() {
    use super::super::{publish_visual_world_frame,render_playfield};
    use bevy::prelude::{IntoScheduleConfigs,Update};
    use crystal_render_api::VisualWorldFrame;
    let (root,runtime)=winona::load();
    let name="MnLeagueHallOfFame";
    let map=&runtime.data().maps[name];
    assert_eq!((map.attributes.width,map.attributes.height),(11,7));
    assert_eq!(map.attributes.tileset_name,"mn_ely_register");
    assert_eq!(map.blocks.iter().filter(|&&b|b==0).count(),54);
    assert_eq!(map.blocks.iter().filter(|&&b|b==4).count(),22);
    assert_eq!(map.blocks.iter().filter(|&&b|b==0x5e).count(),1);
    let bank=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    assert!(bank["00"].iter().all(|v|v=="WALL"));
    assert!(bank["04"].iter().all(|v|v=="FLOOR"));
    assert_eq!(bank["5e"].iter().map(String::as_str).collect::<Vec<_>>(),["FLOOR","FLOOR","WARP_CARPET_DOWN","WARP_CARPET_DOWN"]);
    let controller=fixture(&root,&runtime,name,(11,9));
    let mut app=super::menu_render_test_app(controller.shell);
    app.init_resource::<VisualWorldFrame>().add_systems(Update,publish_visual_world_frame.after(render_playfield));
    app.update();app.update();
    let f=app.world().resource::<VisualWorldFrame>();
    assert!(f.active);
    let before=app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum;
    let mesh=crystal_voxel_view::audit_terrain_mesh_with_images(f,app.world().resource::<Assets<Image>>()).unwrap();
    let mut owned=0;let mut warps=0;
    for (i,t) in f.tiles.iter().enumerate(){
        let x=f.grid_origin.x+t.column as i32;let z=f.grid_origin.y+t.row as i32;
        if !(0..44).contains(&x)||!(0..28).contains(&z){continue;}
        assert_eq!(mesh.authored_cells[i],Some("northstar/hall-of-fame"),"{x},{z} {:?}",t.source);
        assert_eq!(mesh.footing_heights[i],0.);
        owned+=1;
        if f.boundary_warps.iter().any(|w|w.x==x/2&&w.y==z/2){warps+=1;}
    }
    assert!(owned>=600);
    assert!(warps>=4);
    assert!(mesh.solid.positions.iter().any(|p|p[1]>30.));
    assert!(mesh.solid.uvs.iter().filter(|v|(84050.0..84900.0).contains(&v[0])&&(32528.0..33552.0).contains(&v[1])).count()>=owned*4);
    assert_eq!(before,app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum);
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn ice_operations_physical_native_receipt() {
    use super::super::{publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root, runtime) = winona::load();
    let name = "MnIceOperations";
    let map = &runtime.data().maps[name];
    assert_eq!((map.attributes.width, map.attributes.height), (16, 12));
    assert_eq!(map.attributes.tileset_name, "mn_ice_headquarters");
    let bank = &runtime.data().tilesets[&map.attributes.tileset_name].collision;
    let mut count = [0; 2];
    for (i, &block) in map.blocks.iter().enumerate() {
        if matches!(block, 0x57 | 0x68) {
            assert!(bank[&format!("{block:02x}")].iter().all(|s| s == "FLOOR"));
            count[usize::from(block == 0x68)] += 4;
        }
        if matches!(block, 0x5f | 0x60) {
            assert!(
                bank[&format!("{block:02x}")].iter().all(|s| s == "WALL"),
                "evidence workstation must be blocked: ({},{})",
                i % 16,
                i / 16
            );
        }
    }
    assert_eq!(count, [400, 36]);
    for (x, z, id) in [(8, 8, 0x5f), (10, 8, 0x60)] {
        assert_eq!(map.blocks[z / 2 * 16 + x / 2], id);
        for y in z..z + 2 {
            for u in x..x + 2 {
                assert!(
                    !map.events
                        .warps
                        .iter()
                        .any(|w| (w.x as usize, w.y as usize) == (u, y))
                );
                assert!(
                    !map.objects
                        .iter()
                        .any(|a| (a.x as usize, a.y as usize) == (u, y))
                );
            }
        }
    }
    let controller = fixture(&root, &runtime, name, (10, 16));
    let mut app = super::menu_render_test_app(controller.shell);
    app.init_resource::<VisualWorldFrame>()
        .add_systems(Update, publish_visual_world_frame.after(render_playfield));
    app.update();
    app.update();
    let f = app.world().resource::<VisualWorldFrame>();
    let before = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap()
        .state_checksum;
    let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
        f,
        app.world().resource::<Assets<Image>>(),
    )
    .unwrap();
    assert!(
        mesh.solid
            .positions
            .iter()
            .all(|pos| pos.iter().all(|x| x.is_finite()))
    );
    let mut high_res = 0;
    for uv in &mesh.solid.uvs {
        if (84050.0..84900.0).contains(&uv[0]) && (10000.0..28432.0).contains(&uv[1]) {
            let k = ((uv[1] - 10000.) / 1024.).floor() as usize;
            assert!(matches!(k, 15 | 16 | 17));
            high_res += 1;
        }
    }
    assert!(high_res >= 128, "native material was not actually emitted");
    for (x, z) in [
        (8, 8),
        (9, 8),
        (10, 8),
        (11, 8),
        (8, 9),
        (9, 9),
        (10, 9),
        (11, 9),
    ] {
        let col = x * 2 - f.grid_origin.x;
        let row = z * 2 - f.grid_origin.y;
        if col < 0 || row < 0 || col + 1 >= f.grid_size.x as i32 || row + 1 >= f.grid_size.y as i32
        {
            continue;
        }
        for (dx, dz) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let i = (row + dz) as usize * f.grid_size.x as usize + (col + dx) as usize;
            assert_eq!(mesh.authored_cells[i], Some("northstar/room-relief"));
            assert_eq!(mesh.footing_heights[i], 0.);
        }
    }
    for warp in f.boundary_warps.iter() {
        for (dx, dz) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let col = warp.x * 2 + dx - f.grid_origin.x;
            let row = warp.y * 2 + dz - f.grid_origin.y;
            if col >= 0 && row >= 0 && col < f.grid_size.x as i32 && row < f.grid_size.y as i32 {
                assert_ne!(
                    mesh.authored_cells[row as usize * f.grid_size.x as usize + col as usize],
                    Some("northstar/room-relief")
                );
            }
        }
    }
    assert_eq!(
        before,
        app.world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap()
            .state_checksum
    );
    println!("operations native high-resolution steel vertices: {high_res}");
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn north_bell_native_ship_architecture_receipt() {
    use super::super::{publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root, runtime) = winona::load();
    let plans: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../crystal-voxel-view/src/mesh/northstar_room_relief/north_bell.json"
    ))
    .unwrap();
    for (plan, at, expected) in plans
        .iter()
        .zip([(8, 9), (5, 5), (10, 7), (8, 5)])
        .zip([348, 52, 144, 74])
        .map(|((p, a), n)| (p, a, n))
    {
        let name = plan["map"].as_str().unwrap();
        let map = &runtime.data().maps[name];
        let w = plan["width"].as_u64().unwrap() as usize;
        let h = plan["height"].as_u64().unwrap() as usize;
        assert_eq!(
            (
                usize::from(map.attributes.width) * 2,
                usize::from(map.attributes.height) * 2
            ),
            (w, h)
        );
        assert_eq!(map.attributes.tileset_name, plan["bank"].as_str().unwrap());
        let bank = &runtime.data().tilesets[&map.attributes.tileset_name].collision;
        let mut owned = Vec::new();
        for (z, row) in plan["rows"].as_array().unwrap().iter().enumerate() {
            for (x, cell) in row.as_str().unwrap().as_bytes().chunks_exact(3).enumerate() {
                if cell[2] == b'.' {
                    continue;
                }
                let id = u16::from_str_radix(std::str::from_utf8(&cell[..2]).unwrap(), 16).unwrap();
                assert_eq!(map.blocks[z / 2 * (w / 2) + x / 2], id);
                assert_eq!(
                    bank[&format!("{id:02x}")][z % 2 * 2 + x % 2],
                    "WALL",
                    "{name} ({x},{z})"
                );
                assert!(
                    !map.events
                        .warps
                        .iter()
                        .any(|v| (v.x as usize, v.y as usize) == (x, z))
                );
                assert!(
                    !map.objects
                        .iter()
                        .any(|v| (v.x as usize, v.y as usize) == (x, z))
                );
                owned.push((x, z));
            }
        }
        assert_eq!(owned.len(), expected);
        // Use only a known dry interior checkpoint, never the full campaign.
        let controller = fixture(&root, &runtime, name, at);
        let mut app = super::menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let f = app.world().resource::<VisualWorldFrame>();
        let before = app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap()
            .state_checksum;
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
            f,
            app.world().resource::<Assets<Image>>(),
        )
        .unwrap();
        let claims = mesh
            .authored_cells
            .iter()
            .filter(|v| **v == Some("northstar/room-relief"))
            .count();
        assert!(claims >= 32, "{name}: actual ship model absent");
        if name=="MnDuluthOreBridge"{
            let high_res=mesh.solid.uvs.iter().filter(|v|
                (84050.0..84900.0).contains(&v[0])&&(33552.0..34576.0).contains(&v[1])).count();
            assert!(high_res>=128,"real bridge marine deck material never reached native viewport");
        }
        for (i, claim) in mesh.authored_cells.iter().enumerate() {
            if *claim != Some("northstar/room-relief") {
                continue;
            }
            let x = (i % f.grid_size.x as usize) as i32 + f.grid_origin.x;
            let z = (i / f.grid_size.x as usize) as i32 + f.grid_origin.y;
            assert!(
                x >= 0 && z >= 0 && owned.contains(&(x as usize / 2, z as usize / 2)),
                "{name}: live model crossed native blocked owner"
            );
            assert_eq!(mesh.footing_heights[i], 0.);
        }
        assert_eq!(
            before,
            app.world()
                .resource::<BevyRuntimeShell>()
                .shell
                .snapshot()
                .unwrap()
                .state_checksum
        );
        println!("North Bell native {name}: {claims} source subtiles");
    }
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn jo_home_native_architecture_receipt() {
    use super::super::{publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root, runtime) = winona::load();
    let name = "MnMinneapolisDispatcherHouse";
    let map = &runtime.data().maps[name];
    let plan: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../crystal-voxel-view/src/mesh/northstar_room_relief/jo_home.json"
    ))
    .unwrap();
    assert_eq!((map.attributes.width, map.attributes.height), (7, 4));
    assert_eq!(map.attributes.tileset_name, plan["bank"].as_str().unwrap());
    let bank = &runtime.data().tilesets[&map.attributes.tileset_name].collision;
    let mut expected = Vec::new();
    for (z, row) in plan["rows"].as_array().unwrap().iter().enumerate() {
        for (x, cell) in row.as_str().unwrap().as_bytes().chunks_exact(3).enumerate() {
            if cell[2] == b'.' {
                continue;
            }
            let id = u16::from_str_radix(std::str::from_utf8(&cell[..2]).unwrap(), 16).unwrap();
            assert_eq!(map.blocks[z / 2 * 7 + x / 2], id);
            let token = &bank[&format!("{id:02x}")][z % 2 * 2 + x % 2];
            assert!(
                matches!(token.as_str(), "WALL" | "BOOKSHELF" | "MART_SHELF"),
                "{x},{z}: {token}"
            );
            assert!(
                !map.events
                    .warps
                    .iter()
                    .any(|w| (w.x as usize, w.y as usize) == (x, z))
            );
            assert!(
                !map.objects
                    .iter()
                    .any(|a| (a.x as usize, a.y as usize) == (x, z))
            );
            expected.push((x, z));
        }
    }
    assert_eq!(expected.len(), 38);
    // Exercise actual safe floor positions on both sides of the room and
    // the original central fixture. The group contract is atomic: a cropped
    // bed/desk/paired display may fall back, but cannot be half-claimed.
    let mut safe = Vec::new();
    for y in 0i16..8 {
        for x in 0i16..14 {
            if super::interior_life::collision(&runtime,map,(x,y)) == Some("FLOOR")
                && !map.objects.iter().any(|a| (i32::from(a.x),i32::from(a.y))==(i32::from(x),i32::from(y)))
                && !map.events.warps.iter().any(|w| (i32::from(w.x),i32::from(w.y))==(i32::from(x),i32::from(y)))
            { safe.push((x,y)); }
        }
    }
    assert!(safe.contains(&(7,4)));
    let west=*safe.iter().min_by_key(|&&(x,y)|(x,(y-4).abs())).expect("west native floor");
    let east=*safe.iter().max_by_key(|&&(x,y)|(x,-(y-4).abs())).expect("east native floor");
    let mut union=std::collections::BTreeSet::new();
    let groups=[(0usize,1usize,2usize,1usize),(8,1,2,1),(8,2,2,1),(8,3,2,1),
        (10,2,1,2),(13,2,1,2),(1,3,2,2),(12,6,2,2)];
    for at in [west,(7,4),east] {
        let controller = fixture(&root, &runtime, name, at);
        let mut app = super::menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let f = app.world().resource::<VisualWorldFrame>();
        assert!(f.active);
        assert_eq!(f.map_id.as_ref(),name);
        assert_eq!(f.source_map_size_core_tiles,Some(bevy::prelude::UVec2::new(14,8)));
        let before = app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum;
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(f,app.world().resource::<Assets<Image>>()).unwrap();
        let complete=|x:usize,z:usize| {
            let gx=x as i32*2-f.grid_origin.x;
            let gz=z as i32*2-f.grid_origin.y;
            gx>=0 && gz>=0 && gx+1<f.grid_size.x as i32 && gz+1<f.grid_size.y as i32
        };
        for &(x,z) in &expected {
            if !complete(x,z) {continue;}
            let full_group=groups.iter().find(|&&(gx,gz,w,h)|(gx..gx+w).contains(&x) && (gz..gz+h).contains(&z))
                .is_none_or(|&(gx,gz,w,h)| (gz..gz+h).all(|zz|(gx..gx+w).all(|xx|complete(xx,zz))));
            let gx=x as i32*2-f.grid_origin.x;
            let gz=z as i32*2-f.grid_origin.y;
            for (dx,dz) in [(0,0),(1,0),(0,1),(1,1)] {
                let i=(gz+dz) as usize*f.grid_size.x as usize+(gx+dx) as usize;
                if full_group {
                    assert_eq!(mesh.authored_cells[i],Some("northstar/room-relief"),
                        "Jo exact source at {at:?} map plot {x},{z} glyph {dx},{dz}: {:?}",f.tiles[i].source);
                    assert_eq!(mesh.footing_heights[i],0.);
                } else {
                    assert_ne!(mesh.authored_cells[i],Some("northstar/room-relief"),
                        "Jo partial group must not claim half of a composition at {at:?} {x},{z}");
                }
            }
            if full_group {union.insert((x,z));}
        }
        assert_eq!(before,app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum);
    }
    assert_eq!(union,expected.into_iter().collect::<std::collections::BTreeSet<_>>(), "all 38 authenticated native Jo plots must be rendered across actual fixtures");

}

#[test]
#[ignore = "requires Minnesota homes in CRYSTAL_WINONA_TEST_PACK"]
fn home_furnishings_reach_the_native_viewport() {
    let (root, runtime) = winona::load();
    // Stand on open floor immediately behind the furniture in each room.
    for (map, x, y, chair) in [
        ("MnWinonaHome1F", 5, 3, true),
        ("MnWinonaHome2F", 4, 4, false),
        ("MnRyansHouse", 1, 3, false),
        ("MnR06NeedleCabin", 1, 3, true),
        ("MnGrandMaraisArtistHouse", 2, 3, true),
        ("MnDuluthForemanHome", 4, 7, true),
        ("MnR01Farmhouse", 6, 5, false),
        ("MnR02Farmhouse", 4, 5, false),
        ("MnMinneapolisGardenersHome", 4, 4, false),
    ] {
        let controller = fixture(&root, &runtime, map, (x, y - 1));
        let mut app = tile_animation_app(controller.shell);
        app.update();
        assert_eq!(
            app.world().resource::<BevyRuntimeShell>().last_error,
            None,
            "{map}"
        );
        let view = app.world().resource::<RenderedViewport>();
        let (left, top) = view.viewport_origin.expect("home viewport");
        let source = &runtime.data().maps[map];
        let width = usize::from(source.attributes.width);
        let room = timber_interiors::resolve(
            map,
            &source.attributes.tileset_name,
            width,
            &source.blocks,
            &[],
        )
        .expect("home drawings")
        .expect("matching floor plan");
        let index = y as usize * width * 2 + x as usize;
        let furniture = room.cells[index].expect("furniture drawing").classic();
        let col = (2 * x - left + CLASSIC_SCROLL_HALO_TILES) as usize;
        let row = (2 * y - top + CLASSIC_SCROLL_HALO_TILES) as usize;
        let tile =
            |x: usize, y: usize| &view.transition_tiles[y * CLASSIC_SCROLL_TILES_X as usize + x];
        for (q, glyph) in furniture.glyphs().iter().enumerate() {
            let rendered = tile(col + q % 2, row + q / 2);
            assert_eq!(
                rendered.indices, glyph.indices,
                "{map} {} quadrant {q}",
                furniture.name
            );
        }
        let floor = room.cells[index - width * 2]
            .expect("floor behind furniture")
            .classic();
        assert_eq!(floor.overhang().is_some(), chair, "{map} chair placement");
        if let Some(edge) = floor.overhang() {
            for (dx, glyph) in edge.iter().enumerate() {
                let rendered = tile(col + dx, row - 1);
                assert_eq!(rendered.priority_from_row, Some(0), "{map} foreground");
                assert_eq!(rendered.indices, glyph.indices, "{map} furniture edge");
            }
        }
        if let Some(dir) = std::env::var_os("CRYSTAL_HOME_REVIEW") {
            let canvas = app
                .world_mut()
                .resource_scope(|world, images: Mut<Assets<Image>>| {
                    pokemon_overworld_context_canvas_scaled(world, &images, 4)
                });
            imageops::resize(&canvas, 960, 864, imageops::FilterType::Nearest)
                .save(PathBuf::from(dir).join(format!("{map}.png")))
                .expect("home review");
        }
    }
}

fn press(c: &mut VisibleShellController, button: GameButton) {
    c.press(button).expect("native room input");
    c.wait_frames(16).expect("settle room input");
}

fn visit_shop(c: &mut VisibleShellController, from: (i16, i16), actor: (i16, i16)) {
    let button = match (actor.0 - from.0, actor.1 - from.1) {
        (1, 0) => GameButton::Right,
        (-1, 0) => GameButton::Left,
        (0, 1) => GameButton::Down,
        (0, -1) => GameButton::Up,
        _ => panic!("shop approach must be adjacent"),
    };
    press(c, button);
    press(c, GameButton::A);
    for _ in 0..64 {
        if c.shell.shop_top_cursor.is_some()
            && c.shell.shop_welcome_seen
            && c.shell.shop_notice.is_none()
        {
            break;
        }
        press(c, GameButton::A);
    }
    let shop = c
        .snapshot()
        .expect("native room shop")
        .pending_shop
        .expect("original mart");
    assert!(!shop.inventory.is_empty());
    press(c, GameButton::Left);
    let s = c.snapshot().expect("shop owns movement");
    assert_eq!((s.overworld.tile.x, s.overworld.tile.y), from);
    for _ in 0..96 {
        let s = c.snapshot().expect("shop closing");
        if s.pending_shop.is_none()
            && !s.ui.text_window_open
            && s.ui.menu.is_none()
            && !c.has_pending_script_work()
            && c.shell.field_notice.is_none()
        {
            return;
        }
        let button = if s.pending_shop.is_none() || c.shell.shop_notice.is_some() {
            GameButton::A
        } else if let Some(cursor) = &c.shell.shop_top_cursor {
            if cursor.option_index == 2 {
                GameButton::A
            } else {
                GameButton::Down
            }
        } else {
            GameButton::B
        };
        press(c, button);
    }
    panic!("original room shop did not release input");
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the authored room layout overlay"]
fn interior_layouts_every_resident_furniture_detail_and_return_works() {
    let (root, runtime, _) = load();
    let source = std::fs::read_to_string(
        std::env::var_os("CRYSTAL_INTERIOR_LAYOUT_SOURCE")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../planning/minnesota/interior-life/layouts.json")
            }),
    )
    .expect("layout contract");
    let plan: Value = serde_json::from_str(&source).expect("room layouts");
    let mut details = 0;
    for room in plan["rooms"].as_array().expect("rooms") {
        let name = room["map"].as_str().expect("room");
        let point = |v: &Value| {
            (
                v[0].as_i64().expect("x") as i16,
                v[1].as_i64().expect("y") as i16,
            )
        };
        let mut c = fixture(&root, &runtime, name, point(&room["arrival"]));
        // Actual battles are exercised by the optional city-trainer regression.
        // This fixture reads their post-match conversations and room details.
        for trainer in runtime.data().maps[name].trainer_scripts.values() {
            c.shell
                .shell
                .session_mut()
                .state_mut()
                .flags
                .set_event_flag(&trainer.event_flag, true)
                .expect("prior optional match fixture");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        for actor in room["actor_approaches"]
            .as_array()
            .expect("resident approaches")
        {
            walk(&mut c, &runtime, point(&actor["tile"]));
            let script = actor["script"].as_str().expect("resident");
            let target = actor
                .get("counter_tile")
                .map(point)
                .unwrap_or_else(|| resident(&runtime, name, script));
            if runtime.data().maps[name]
                .script_shop_commands
                .iter()
                .any(|command| command.source_script == script)
            {
                visit_shop(&mut c, point(&actor["tile"]), target);
                continue;
            }
            let text = talk(&mut c, target);
            assert!(!text.is_empty(), "visible room resident {name}");
        }
        for exhibit in room["exhibits"].as_array().expect("furniture details") {
            walk(&mut c, &runtime, point(&exhibit["approach"]));
            let text = talk(&mut c, point(&exhibit["tile"]));
            assert!(
                text.contains(exhibit["id"].as_str().expect("detail label")),
                "native furniture text in {name}: {text}"
            );
            details += 1;
        }
        let warp = &runtime.data().maps[name].events.warps[0];
        walk(&mut c, &runtime, (warp.x as i16, warp.y as i16));
        assert_eq!(
            c.snapshot()
                .expect("original room return")
                .overworld
                .map_name,
            target_name(&runtime, &warp.target_map)
        );
    }
    let expected = plan["rooms"]
        .as_array()
        .expect("rooms")
        .iter()
        .map(|room| room["exhibits"].as_array().expect("details").len())
        .sum::<usize>();
    assert_eq!(details, expected, "all authored furniture interactions");
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the authored room layout overlay"]
fn interior_layouts_hostel_care_stairs_bed_note_and_continue_keep_the_original_service() {
    let (root, runtime, _) = load();
    let mut c = fixture(&root, &runtime, "MnDuluthHillsideHostel1F", (8, 9));
    let mut partner = runtime
        .data()
        .create_pokemon("CHIKORITA", 20, Dv::default())
        .expect("legal partner");
    partner.hp = 10;
    partner.status = Some("POISON".into());
    for m in &mut partner.moves {
        m.current_pp = 0;
    }
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    state.money = 0;
    mark_runtime_snapshot_dirty(&mut c.shell);
    walk(&mut c, &runtime, (5, 6));
    talk(&mut c, (5, 5));
    let s = c.snapshot().expect("original hostel care");
    let partner = &s.party.slots[0].pokemon;
    assert_eq!(partner.hp, partner.max_hp);
    assert!(partner.status.is_none());
    assert!(partner.moves.iter().all(|m| m.current_pp > 0));
    assert_eq!(c.shell.shell.session().state().money, 0);
    travel(&mut c, &runtime, "MnDuluthHillsideHostel2F");
    walk(&mut c, &runtime, (3, 4));
    let text = talk(&mut c, (2, 4));
    assert!(text.contains("HOSTEL_COT"));
    let mut c = super::r10_gallery::continue_save(root.clone(), runtime.clone(), &mut c);
    travel(&mut c, &runtime, "MnDuluthHillsideHostel1F");
    travel(&mut c, &runtime, "MnDuluth");
    assert_eq!(
        c.snapshot().expect("hostel city return").overworld.map_name,
        "MnDuluth"
    );
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the harbor-care room overlay"]
fn harbor_care_clinic_counter_and_beach_rest_restore_resources_after_continue() {
    let (root, runtime, _) = load();
    for (name, arrival, approach, target) in [
        ("MnDuluthFieldClinic", (8, 9), (5, 7), (5, 6)),
        ("MnDuluthBeachShelter", (6, 9), (5, 6), (5, 5)),
    ] {
        let mut c = fixture(&root, &runtime, name, arrival);
        let partner = runtime
            .data()
            .create_pokemon("CHIKORITA", 20, Dv::default())
            .expect("legal care partner");
        let state = c.shell.shell.session_mut().state_mut();
        assert!(state.storage.party.add_pokemon(partner));
        state.sync_party_from_storage();
        state.money = 0;
        for visit in 0..2 {
            let state = c.shell.shell.session_mut().state_mut();
            let partner = state.storage.party.pokemon[0]
                .as_mut()
                .expect("care partner");
            partner.hp = 10;
            partner.status = Some("POISON".into());
            for learned in &mut partner.moves {
                learned.current_pp = 0;
            }
            state.sync_party_from_storage();
            mark_runtime_snapshot_dirty(&mut c.shell);
            walk(&mut c, &runtime, approach);
            talk(&mut c, target);
            let s = c.snapshot().expect("completed free care");
            let partner = &s.party.slots[0].pokemon;
            assert_eq!(partner.hp, partner.max_hp, "{name} visit {visit}");
            assert!(partner.status.is_none());
            assert!(
                partner
                    .moves
                    .iter()
                    .all(|m| { m.current_pp == runtime.data().moves[&m.name].pp })
            );
            assert_eq!(c.shell.shell.session().state().money, 0);
            if visit == 0 {
                c = super::r10_gallery::continue_save(root.clone(), runtime.clone(), &mut c);
                let s = c.snapshot().expect("continued care room");
                assert_eq!(s.overworld.map_name, name);
                assert_eq!((s.overworld.tile.x, s.overworld.tile.y), approach);
                travel(&mut c, &runtime, "MnDuluth");
                travel(&mut c, &runtime, name);
            }
        }
    }
}

/// Native generated-room collision and viewport handoff receipt. This uses
/// isolated loaded map fixtures, not campaign traversal or new saves.
#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires the current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_room_relief_native_collision_and_mesh_receipt() {
    use super::super::{publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root, runtime) = winona::load();
    let data = runtime.data();
    let plans: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../crystal-voxel-view/src/mesh/northstar_room_relief/plans.json"
    ))
    .expect("room relief registry");
    let mut active = 0;
    let mut count = 0;
    for p in &plans {
        let name = p["map"].as_str().unwrap();
        let Some(map) = data.maps.get(name) else {
            continue;
        };
        let (w, h) = (
            p["width"].as_u64().unwrap() as usize,
            p["height"].as_u64().unwrap() as usize,
        );
        if usize::from(map.attributes.width) * 2 != w
            || usize::from(map.attributes.height) * 2 != h
            || map.attributes.tileset_name != p["bank"].as_str().unwrap()
        {
            continue;
        }
        let bank = &data.tilesets[&map.attributes.tileset_name].collision;
        let mut local = 0;
        let mut expected = 0;
        for (y, row) in p["rows"].as_array().unwrap().iter().enumerate() {
            for (x, cell) in row.as_str().unwrap().as_bytes().chunks_exact(3).enumerate() {
                if cell[2] == b'.' {
                    continue;
                }
                expected += 1;
                let block =
                    u16::from_str_radix(std::str::from_utf8(&cell[..2]).unwrap(), 16).unwrap();
                if map.blocks[y / 2 * (w / 2) + x / 2] != block {
                    continue;
                }
                let kind = &bank[&format!("{block:02x}")][(y % 2) * 2 + x % 2];
                assert!(
                    matches!(
                        kind.as_str(),
                        "WALL"
                            | "BOOKSHELF"
                            | "COUNTER"
                            | "WINDOW"
                            | "PC"
                            | "RADIO"
                            | "TV"
                            | "TOWN_MAP"
                    ),
                    "relief over live movement tile {name} ({x},{y}) {kind}"
                );
                assert!(
                    !map.events
                        .warps
                        .iter()
                        .any(|warp| warp.x as usize == x && warp.y as usize == y),
                    "relief over live warp {name} ({x},{y})"
                );
                local += 1;
            }
        }
        if local > 0 {
            active += 1;
            count += local;
            println!("native room relief {name}: {local}/{expected}");
        }
    }
    assert!(
        active >= 50,
        "only {active} active native room plans, check bank and room dimensions"
    );
    assert!(
        count >= 6500,
        "only {count} actual collision-guarded relief positions"
    );
    for (name, at) in [
        ("MnDuluthManorHall", (10, 6)),
        ("MnDuluthManorGallery", (12, 6)),
        ("MnGrandMaraisLighthouseLantern", (6, 7)),
        ("MnR11SplitRockLighthouseLantern", (6, 8)),
        ("MnDepotExchange", (15, 4)),
        ("MnBoundaryLanding", (43, 58)),
        ("MnLeagueRoom4", (12, 10)),
        ("MnMinneapolisPulseLab", (8, 9)),
        ("Pokecenter2F", (14, 8)),
        ("TradeCenter", (12, 7)),
        ("Colosseum", (12, 7)),
        ("TimeCapsule", (12, 7)),
        ("MnWinonaPokecenter1F", (6, 3)),
        ("MnMinneapolisPokecenter1F", (6, 3)),
    ] {
        let controller = fixture(&root, &runtime, name, at);
        let mut app = super::menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let frame = app.world().resource::<VisualWorldFrame>();
        assert!(frame.active, "{name}");
        let before = app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap()
            .state_checksum;
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
            frame,
            app.world().resource::<Assets<Image>>(),
        )
        .expect("native source-complete room mesh");
        let claims = mesh
            .authored_cells
            .iter()
            .filter(|c| **c == Some("northstar/room-relief"))
            .count();
        assert!(claims >= 4, "{name}: no new relief in actual viewport");
        if matches!(name, "MnWinonaPokecenter1F" | "MnMinneapolisPokecenter1F") {
            assert_eq!(
                claims, 40,
                "{name}: all ten projected native clinic cabinet/counter core cells must be physically realized"
            );
            for y in 0..3_i32 {
                for x in 0..if y < 2 { 2 } else { 6 } {
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let col = x * 2 + dx - frame.grid_origin.x;
                            let row = y * 2 + dy - frame.grid_origin.y;
                            let i = (row as usize) * frame.grid_size.x as usize + col as usize;
                            let source = &frame.tiles[i].source;
                            assert_eq!(
                                source.tileset_id.as_ref(),
                                "pokecenter",
                                "{name}: authenticated host donor"
                            );
                            assert_eq!(
                                source.metatile_id,
                                if y < 2 { 1 } else { 5 + (x / 2) as u16 }
                            );
                            assert_eq!(
                                mesh.authored_cells[i],
                                Some("northstar/room-relief"),
                                "{name} {x},{y} native projected phase not realized"
                            );
                        }
                    }
                }
            }
        }
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p.iter().all(|v| v.is_finite())),
            "{name}: nonfinite mesh"
        );
        for (i, claim) in mesh.authored_cells.iter().enumerate() {
            if *claim == Some("northstar/room-relief") {
                assert_eq!(
                    mesh.footing_heights[i], 0.,
                    "{name}: new relief changed the walking datum"
                );
            }
        }
        // Even when a gated warp has a WALL collision token until the
        // native script opens it, the actual visual frame must never
        // authenticate an authored relief cell over any of its four subtiles.
        for warp in frame.boundary_warps.iter() {
            for dy in 0..2 {
                for dx in 0..2 {
                    let x = warp.x * 2 + dx - frame.grid_origin.x;
                    let y = warp.y * 2 + dy - frame.grid_origin.y;
                    if x >= 0
                        && y >= 0
                        && x < frame.grid_size.x as i32
                        && y < frame.grid_size.y as i32
                    {
                        assert_ne!(
                            mesh.authored_cells
                                [y as usize * frame.grid_size.x as usize + x as usize],
                            Some("northstar/room-relief"),
                            "{name}: actual warp received modeled relief"
                        );
                    }
                }
            }
        }
        assert_eq!(
            before,
            app.world()
                .resource::<BevyRuntimeShell>()
                .shell
                .snapshot()
                .unwrap()
                .state_checksum,
            "{name}: mesh mutated game state"
        );
        println!(
            "native room relief mesh {name}: {claims} source subtiles, {} solid vertices, {} cutaways",
            mesh.solid.positions.len(),
            mesh.solid.cutaway_ranges.len()
        );
    }
}

/// Prior native GPU capture showed the stock house pink carpet/black cabinet
/// textures in the real 3D manor. The 3D compositor must sample the same
/// authored Classic artwork while retaining native collision/shape IDs.
#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn manor_3d_frame_preserves_classic_room_art() {
    use super::super::{normalize_palette_component, publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root, runtime) = winona::load();
    for (name, at, samples) in [
        (
            "MnDuluthManorHall",
            (10, 6),
            [(9usize, 6usize), (10, 6), (5, 1), (2, 6)],
        ),
        (
            "MnDuluthManorGallery",
            (12, 6),
            [(12, 6), (12, 10), (18, 6), (10, 2)],
        ),
        (
            "MnDuluthManorAttic",
            (12, 6),
            [(12, 6), (12, 10), (10, 8), (2, 5)],
        ),
    ] {
        let controller = fixture(&root, &runtime, name, at);
        let mut app = super::menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let frame = app.world().resource::<VisualWorldFrame>();
        assert!(frame.active, "{name}");
        let imgs = app.world().resource::<Assets<Image>>();
        let atlas = imgs.get(&frame.map_texture).expect("actual 3D map atlas");
        let atlas_pixels = atlas.data.as_ref().expect("CPU atlas pixels");
        let stride = atlas.texture_descriptor.size.width as usize * 4;
        let source = &runtime.data().maps[name];
        let w = usize::from(source.attributes.width);
        let painted = timber_interiors::resolve(
            name,
            &source.attributes.tileset_name,
            w,
            &source.blocks,
            &[],
        )
        .expect("room drawing")
        .expect("native authored room");
        // The native individual texture still contains the timber source.
        // The composed 3D atlas independently overlays the same original
        // cinematic panels as the Classic LCD. Read the original authored
        // RGBA files directly, not the compositor or its own output.
        let panels: Vec<([usize; 2], image::RgbaImage)> = match name {
            "MnDuluthManorGallery" => vec![
                (
                    [160, 0],
                    include_bytes!("../place_pixels/legends/cinematic-panels/manor-portrait.png")
                        .as_slice(),
                ),
                (
                    [288, 96],
                    include_bytes!("../place_pixels/legends/cinematic-panels/manor-steamer.png")
                        .as_slice(),
                ),
            ],
            "MnDuluthManorAttic" => vec![(
                [192, 128],
                include_bytes!("../place_pixels/legends/cinematic-panels/manor-toy.png").as_slice(),
            )],
            _ => vec![],
        }
        .into_iter()
        .map(|(pos, png)| {
            (
                pos,
                image::load_from_memory(png)
                    .expect("original cinema artwork")
                    .into_rgba8(),
            )
        })
        .collect();
        let mut altered = 0;
        let mut samples = samples.to_vec();
        if name == "MnDuluthManorAttic" {
            samples.push((12, 8)); // actual authored toy bay
        }
        for (x, y) in samples {
            let cell = painted.cells[y * w * 2 + x].expect("complete painted room square");
            assert!(
                cell.classic_only(),
                "fixture must exercise the former stock fallback"
            );
            for (q, glyph) in cell.classic().glyphs().iter().enumerate() {
                let col = x * 2 + q % 2;
                let row = y * 2 + q / 2;
                let c = usize::try_from(col as i32 - frame.grid_origin.x).unwrap();
                let r = usize::try_from(row as i32 - frame.grid_origin.y).unwrap();
                let tile = &frame.tiles[r * frame.grid_size.x as usize + c];
                assert_eq!(
                    tile.source.tileset_id.as_ref(),
                    source.attributes.tileset_name.as_str(),
                    "{name}: raw source bank must not change"
                );
                assert_eq!(
                    tile.source.metatile_id,
                    source.blocks[y / 2 * w + x / 2],
                    "{name}: raw source block must not change"
                );
                let image = imgs.get(&tile.texture).unwrap();
                let pixels = image.data.as_ref().unwrap();
                assert_eq!(pixels.len(), 256);
                // The optional plank-joint painter can alter only the last
                // row. Actual visible texture and composed atlas must agree
                // with every upper-row source pixel, including the rug.
                for i in 0..56 {
                    let ink = glyph.indices[i] as usize;
                    let expected = std::array::from_fn::<_, 3, _>(|a| {
                        normalize_palette_component(glyph.colors[ink * 3 + a])
                    });
                    assert_eq!(
                        &pixels[i * 4..i * 4 + 3],
                        &expected,
                        "{name} ({x},{y}) quadrant {q} pixel {i}: projected native texture"
                    );
                    let off = (r * 8 + i / 8) * stride + (c * 8 + i % 8) * 4;
                    let px = col * 8 + i % 8;
                    let py = row * 8 + i / 8;
                    let mut composed = expected;
                    for (pos, panel) in &panels {
                        let Some(x) = px.checked_sub(pos[0]) else {
                            continue;
                        };
                        let Some(y) = py.checked_sub(pos[1]) else {
                            continue;
                        };
                        if x < panel.width() as usize && y < panel.height() as usize {
                            let [r, g, b, a] = panel.get_pixel(x as u32, y as u32).0;
                            let opacity = u16::from(a);
                            composed = std::array::from_fn(|c| {
                                ((u16::from(expected[c]) * (255 - opacity)
                                    + u16::from([r, g, b][c]) * opacity
                                    + 127)
                                    / 255) as u8
                            });
                        }
                    }
                    altered += usize::from(composed != expected);
                    assert_eq!(
                        &atlas_pixels[off..off + 3],
                        &composed,
                        "{name} ({x},{y}) quadrant {q} pixel {i}: composed 3D atlas including authored panels"
                    );
                }
            }
        }
        assert_eq!(
            altered > 0,
            !panels.is_empty(),
            "{name}: actual cinematic art must reach the composed atlas"
        );
    }
}

#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn shared_link_rooms_keep_northstar_default_and_custom_2d_player_art() {
    use super::super::{PlayerMarker,PlayerSpriteFrames,player_field};
    use bevy::prelude::{Sprite,With};
    use crystal_core::player_appearance::PlayerAppearance;
    let (root,runtime)=winona::load();
    assert!(super::super::startup_policy::is_minnesota(&runtime));
    for (name,at) in [("Pokecenter2F",(14,8)),("TradeCenter",(12,7)),("Colosseum",(12,7)),("TimeCapsule",(12,7))] {
        let mut controller=fixture(&root,&runtime,name,at);
        controller.shell.shell.set_player_appearance(None).unwrap();
        mark_runtime_snapshot_dirty(&mut controller.shell);
        let snapshot=controller.shell.shell.snapshot().unwrap();
        let female=snapshot.trainer.player_gender==super::super::PLAYER_GENDER_FEMALE;
        assert!(matches!(player_field::local(&snapshot),player_field::Player::RegionalDefault));
        // Stock campaign using the same shared name must keep its classic art.
        let mut stock=snapshot.clone();stock.boot.modpack_id="classic".into();stock.maps.clear();
        assert!(matches!(player_field::local(&stock),player_field::Player::DefaultOn(_)));
        // Real player entity in the actual room, not a disconnected sprite preview.
        let mut app=super::menu_render_test_app(controller.shell);
        app.update();app.update();
        let check=|app:&mut bevy::prelude::App,design:PlayerAppearance|{
            let snap=app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap();
            let mut q=app.world_mut().query_filtered::<(&Sprite,&PlayerSpriteFrames),With<PlayerMarker>>();
            let (sprite,frames)=q.single(app.world()).unwrap();
            assert!(frames.strides.is_some(),"{name}: legacy red-sheet fallback");
            let actual=app.world().resource::<Assets<Image>>().get(&sprite.image).unwrap().data.as_deref().unwrap();
            let expected=design.sprite(snap.overworld.facing,false);
            assert_eq!(actual,expected.as_slice(),"{name}: actual player sprite does not match saved Northstar art");
        };
        check(&mut app,PlayerAppearance::field_lead(female));
        let mut custom=PlayerAppearance::field_lead(female);custom.hair_style=1;custom.headwear=2;
        {
            let mut shell=app.world_mut().resource_mut::<BevyRuntimeShell>();
            shell.shell.set_player_appearance(Some(custom)).unwrap();
            mark_runtime_snapshot_dirty(&mut shell);
        }
        app.update();app.update();
        check(&mut app,custom);
    }
}
/// Native diagnostic for the c57 Kitchen residual raster furniture.
/// Enumerate actual visible source cells and final mesh ownership without
/// moving the player or drawing over the live state. The real offset
/// capture uses (10,9); the second offset exposes the dining wing.
#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires current Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn duluth_kitchen_native_fixture_owner_and_shell_receipt() {
    use super::super::{publish_visual_world_frame, render_playfield};
    use bevy::prelude::{IntoScheduleConfigs, Update};
    use crystal_render_api::VisualWorldFrame;
    let (root,runtime) = winona::load();
    let name="MnDuluthCommunityKitchen";
    let p:serde_json::Value=serde_json::from_str(include_str!(
       "../../../../crystal-voxel-view/src/mesh/northstar_room_relief/duluth_kitchen.json"
    )).unwrap();
    let rows=p["rows"].as_array().unwrap();
    let map=&runtime.data().maps[name];
    assert_eq!((map.attributes.width,map.attributes.height),(13,6));
    for at in [(10,9),(14,8)] {
        let controller=fixture(&root,&runtime,name,at);
        let mut app=super::menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>().add_systems(Update,publish_visual_world_frame.after(render_playfield));
        app.update();app.update();
        let f=app.world().resource::<VisualWorldFrame>();
        let before=app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum;
        let mesh=crystal_voxel_view::audit_terrain_mesh_with_images(f,app.world().resource::<Assets<Image>>()).unwrap();
        let mut unexpected=0;
        let mut matched=0;
        for z in 0..12i32 {
            for x in 0..26i32 {
                let col=x*2-f.grid_origin.x;let row=z*2-f.grid_origin.y;
                if col<0||row<0||col+1>=f.grid_size.x as i32||row+1>=f.grid_size.y as i32 {continue;}
                let i=row as usize*f.grid_size.x as usize+col as usize;
                let ii=[i,i+1,i+f.grid_size.x as usize,i+f.grid_size.x as usize+1];
                let raw=map.blocks[(z as usize/2)*13+x as usize/2];
                let cell=&rows[z as usize].as_str().unwrap()[x as usize*3..x as usize*3+3];
                let role=cell.as_bytes()[2];
                let owners=ii.map(|j|mesh.authored_cells[j]);
                let ids=ii.map(|j|f.tiles[j].source.metatile_id);
                let phases=ii.map(|j|(f.tiles[j].source.subtile_column,f.tiles[j].source.subtile_row));
                let src=f.tiles[i].source.tileset_id.as_ref();
                if role!=b'.' && owners.iter().all(|o|*o==Some("northstar/room-relief")) {matched+=1;}
                else if role!=b'.'||owners.iter().any(|o|*o==Some("northstar/mothlight")) {unexpected+=1;}
                if role!=b'.'||owners.iter().any(|o|o.is_some()) {
                  println!("KITCHEN {at:?} {x},{z} planned={cell} raw={raw:02x} owner={owners:?} ids={ids:?} phases={phases:?} bank={src}");
                }
            }
        }
        println!("KITCHEN {at:?} exact={matched} unexpected={unexpected}, grid_origin={:?}, grid_size={:?}",f.grid_origin,f.grid_size);
        assert!(matched>20,"actual layout did not emit enough source owners");
        assert_eq!(before,app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum);
    }
}
