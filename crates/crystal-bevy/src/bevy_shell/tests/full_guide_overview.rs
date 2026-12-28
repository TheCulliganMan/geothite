// Real native map fixtures: no movement, progression or save edits. The 3D
// overview must never substitute its exact zero-origin atlas for the
// separately padded LCD, no matter the map aspect, room or connections.
#[cfg(all(feature = "voxel-view", feature = "location-tester"))]
fn exercise_full_guide_map(name: &str, x: i16, y: i16) {
    let path=PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("native content pack"));
    let mut normal_lcd=None;
    for overview in [false,true] {
        let root=AssetRoot::new(path.parent().unwrap());
        let loaded=crystal_assets::read_loaded_verified_compiled_game_pack(&path).unwrap();
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,loaded).unwrap();
        let map=runtime.data().maps.get(name).expect("native overview map fixture");
        let expected=UVec2::new(u32::from(map.attributes.width)*4,u32::from(map.attributes.height)*4);
        // Exact direct reciprocal connection origin follows native metatile
        // offsets. Connected source ownership remains available for the LCD
        // despite being outside the finite 3D map atlas.
        let connections=map.attributes.connections.iter().map(|c| {
            let target=runtime.data().maps.get(&c.target_map).expect("connection target");
            let target_size=UVec2::new(u32::from(target.attributes.width)*4,u32::from(target.attributes.height)*4);
            let offset=i32::from(c.offset)*4;
            let origin=match c.direction.to_ascii_lowercase().as_str(){
                "west"=>IVec2::new(-i32::from(target.attributes.width)*4,offset),
                "east"=>IVec2::new(expected.x as i32,offset),
                "north"=>IVec2::new(offset,-i32::from(target.attributes.height)*4),
                "south"=>IVec2::new(offset,expected.y as i32),
                _=>panic!("unhandled native direction {}",c.direction),
            };
            (c.target_map.clone(),origin,target_size)
        }).collect::<Vec<_>>();
        let spawn_identifier=runtime.title_new_game_spawn_identifier().unwrap();
        let mut shell=initialize_bevy_runtime_shell(root,runtime,BevyShellStart::NewGameAtRuntimeTile{
            spawn_identifier,map_name:name.into(),tile_x:x,tile_y:y,
        },BevyShellConfig{smoke_player_name:Some("CHRIS".into()),..Default::default()}).unwrap();
        shell.render_test_guide_overview=overview;
        let before=shell.shell.snapshot().unwrap().state_checksum;
        let mut app=App::new();app.insert_resource(shell)
            .init_resource::<RenderedViewport>().init_resource::<RenderedTilesetArt>()
            .init_resource::<Assets<Image>>()
            .init_resource::<crystal_render_api::VisualWorldFrame>()
            .init_resource::<crystal_render_api::VisualTileAnimationFrame>()
            .insert_resource(crystal_voxel_view::VoxelViewSettings{enabled:true,..Default::default()})
            .add_systems(Update,(render_playfield,sync_visible_player_sprite,publish_visual_world_frame).chain());
        for _ in 0..3 {app.update();}
        let render=app.world().resource::<RenderedViewport>();
        assert_eq!(render.transition_tiles.len(),CLASSIC_SCROLL_TILES_X as usize*CLASSIC_SCROLL_TILES_Y as usize,"{name} complete classic slot count");
        let mut lcd=Vec::new();
        for row in 0..VIEWPORT_TILES_Y as usize {for col in 0..VIEWPORT_TILES_X as usize {
            let slot=(row+CLASSIC_SCROLL_HALO_TILES as usize)*CLASSIC_SCROLL_TILES_X as usize+col+CLASSIC_SCROLL_HALO_TILES as usize;
            let t=&render.transition_tiles[slot];
            lcd.push((t.indices,t.palette,t.priority_from_row));
        }}
        // Compare actual RGB and priority foreground too, not only the
        // four-pigment battle transition copies of buildings and stairs.
        let images=app.world().resource::<Assets<Image>>();
        let mut rgb=Vec::new();
        for handle in [&render.map_texture,&render.map_priority_texture] {
            let image=images.get(handle.as_ref().expect("native LCD texture")).unwrap();
            let data=image.data.as_ref().expect("native LCD rgba");
            let stride=CLASSIC_SCROLL_TILES_X as usize*8*4;
            assert_eq!(data.len(),stride*CLASSIC_SCROLL_TILES_Y as usize*8);
            for row in 0..VIEWPORT_TILES_Y as usize*8 {
                let start=(row+CLASSIC_SCROLL_HALO_TILES as usize*8)*stride+CLASSIC_SCROLL_HALO_TILES as usize*8*4;
                rgb.extend_from_slice(&data[start..start+VIEWPORT_TILES_X as usize*8*4]);
            }
        }
        if !overview {normal_lcd=Some((lcd,rgb));}else{
            assert!(normal_lcd.as_ref().is_some_and(|(t,p)|t==&lcd && p==&rgb),"{name}: full overview changed normal LCD drawing, including plot/priority");
        }
        let frame=app.world().resource::<crystal_render_api::VisualWorldFrame>();
        assert!(frame.active && frame.validate().is_ok(),"{name} validates complete world frame");
        if overview {
            assert_eq!(frame.grid_origin,IVec2::ZERO);assert_eq!(frame.grid_size,expected);
            assert_eq!(frame.source_map_size_core_tiles,Some(UVec2::new(expected.x/2,expected.y/2)));
            assert!(frame.actors.is_empty(),"guide overview must not overlay actors");
            let base=frame.source_regions.first().unwrap();
            assert_eq!(base.map_id.as_ref(),name);assert_eq!(base.origin,IVec2::ZERO);assert_eq!(base.size,expected);
            for (neighbor,origin,size) in &connections {
                assert!(frame.source_regions.iter().any(|r|r.map_id.as_ref()==neighbor.as_str() && r.origin==*origin && r.size==*size),"{name} missing native connection {neighbor} at {origin:?}");
            }
            assert_eq!(frame.tiles.len(),expected.x as usize*expected.y as usize);
            for (i,tile) in frame.tiles.iter().enumerate(){
                assert_eq!((tile.column,tile.row),(i as u32%expected.x,i as u32/expected.x));
                assert_eq!(frame.source_region_at(tile.column,tile.row).unwrap().map_id.as_ref(),name,"active map must own every overview tile even at a connected edge");
            }
            let atlas=images.get(&frame.map_texture).unwrap();
            assert_eq!((atlas.texture_descriptor.size.width,atlas.texture_descriptor.size.height),(expected.x*8,expected.y*8));
        }
        assert_eq!(app.world().resource::<BevyRuntimeShell>().shell.snapshot().unwrap().state_checksum,before,"{name} guide calculation is presentation-only");
    }
}

#[cfg(all(feature = "voxel-view", feature = "location-tester"))]
#[test]
#[ignore = "requires an external production content pack"]
fn native_guide_overview_connected_uneven_large_and_active_plot_maps() {
    for (name,x,y) in [("MnR02C00R00",1,30),("MnR02C00R00",58,14),
        ("MnR15C00R00",34,15),("MnBoundaryWaters",24,21),("MnDuluth",64,46)] {
        exercise_full_guide_map(name,x,y);
    }
}

#[cfg(all(feature = "voxel-view", feature = "location-tester"))]
#[test]
#[ignore = "requires an external production content pack"]
fn native_guide_overview_tiny_stairwell_and_league_room_map() {
    for (name,x,y) in [("MnWinonaHome2F",4,3),("MnMinneapolisStoreElevator",2,2),("MnLeagueHallOfFame",7,7)] {
        exercise_full_guide_map(name,x,y);
    }
}
