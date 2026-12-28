//! Stationary home captures and the installed collision grid for layout comparison.
use std::path::PathBuf;

use bevy::prelude::{Assets, Image, Mut};
use crystal_assets::timber_interiors;
use crystal_core::systems::time::GameDate;
use crate::bevy_shell::{NativeRtcSource, RuntimeRtcSample, mark_runtime_snapshot_dirty};
use serde_json::json;

use crate::bevy_shell::BevyRuntimeShell;
use crate::bevy_shell::tests::{
    badge_trails::load,
    interior_life::{collision, fixture_at_tile},
    menu_render_test_app, pokemon_overworld_context_canvas_scaled,
};

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ROOMS_DIR"]
fn residential_room_frames() -> anyhow::Result<()> {
    let out = PathBuf::from(std::env::var_os("NORTHSTAR_ROOMS_DIR").expect("room directory"));
    std::fs::create_dir_all(&out)?;
    let (root, runtime) = load();
    let mut rooms = serde_json::Map::new();
    for (name, map) in &runtime.data().maps {
        let bank = &map.attributes.tileset_name;
        if !bank.starts_with("mn_home_")
            && !matches!(
                name.as_str(),
                "MnWinonaHome1F" | "MnWinonaHome2F" | "MnR01Farmhouse"
            )
        {
            continue;
        }
        let width = map.attributes.width * 2;
        let height = map.attributes.height * 2;
        let room = timber_interiors::resolve(name, bank, usize::from(width / 2), &map.blocks, &[])?;
        let grid: Vec<_> = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| collision(&runtime, map, (x as i16, y as i16)).expect("inside room"))
                    .collect::<Vec<_>>()
            })
            .collect();
        let art = room.map(|room| {
            room.cells
                .chunks(usize::from(width))
                .map(|row| {
                    row.iter()
                        .map(|c| c.map(|cell| cell.name))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        });
        rooms.insert(
            name.clone(),
            json!({
                "art": art, "collision": grid, "events": map.events, "objects": map.objects,
            }),
        );
    }
    std::fs::write(out.join("geometry.json"), serde_json::to_vec(&rooms)?)?;
    // Use explicit native floor coordinates so widening a room cannot change the camera fixture.
    let positions = std::env::var("NORTHSTAR_ROOM_MAPS").unwrap_or_else(|_| {
        "MnDriftlessFishingGuruHouse:2:5,MnRiverValleyFishingGuruHouse:2:5".into()
    });
    for entry in positions.split(',').filter(|s| !s.is_empty()) {
        let mut fields = entry.split(':');
        let name = fields.next().expect("room");
        let x = fields.next().expect("x").parse()?;
        let y = fields.next().expect("y").parse()?;
        let label = fields.next().unwrap_or(name);
        anyhow::ensure!(label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        let map = &runtime.data().maps[name];
        assert_eq!(collision(&runtime, map, (x, y)), Some("FLOOR"), "{name}");
        assert!(
            !map.objects
                .iter()
                .any(|o| (o.x as i16, o.y as i16) == (x, y)),
            "{name}"
        );
        let mut c = fixture_at_tile(&root, &runtime, name, (x, y));
        let hour = fields.next().map(str::parse::<u8>).transpose()?;
        let date = GameDate::new(2000, 1, 1);
        if let Some(hour) = hour {
            c.shell.shell.update_clock_from_datetime(date, hour, 0, 0).expect("fixture time");
            mark_runtime_snapshot_dirty(&mut c.shell);
        }
        let mut app = menu_render_test_app(c.shell);
        if let Some(hour) = hour {
            app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
                date,
                hour,
                minute: 0,
                second: 0,
            }));
        }
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<BevyRuntimeShell>().last_error,
            None,
            "{name}"
        );
        let frame = app
            .world_mut()
            .resource_scope(|world, images: Mut<Assets<Image>>| {
                pokemon_overworld_context_canvas_scaled(world, &images, 1)
            });
        frame.save(out.join(format!("{label}.png")))?;
    }
    Ok(())
}


/// Actual installed regional map catalogue, no player fixture or game
/// progression. Verify the new artwork is owned only by the exact existing
/// source cell and preserves the renderer's collision/warp identity.
#[test]
#[ignore = "requires integrated Minnesota MN_BADGE_TRAILS_PACK"]
fn household_variety_has_real_native_role_coverage_without_moving_interactions() -> anyhow::Result<()> {
    let (_,runtime)=load();
    let profiles:std::collections::BTreeMap<String,String>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-household-variety/profiles.json"))?;
    assert_eq!(profiles.len(),128);
    let enlargements:Vec<serde_json::Value>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-interior-quality/plans.json"))?;
    let mut counts=std::collections::BTreeMap::<String,(usize,usize)>::new();
    let mut rooms=0;
    let mut layered_rail=0;
    for (name,profile) in profiles {
        let map=runtime.data().maps.get(&name).expect("existing profiled Minnesota room");
        let bank=&map.attributes.tileset_name;
        let w=usize::from(map.attributes.width);
        let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).unwrap_or(&[]);
        let Some(room)=timber_interiors::resolve(&name,bank,w,&map.blocks,layout)? else{continue};
        let original=timber_interiors::resolve_before_household_variety(&name,bank,w,&map.blocks,layout)?
            .expect("exact pre-household native room");
        assert_eq!(room.cells.len(),original.cells.len());
        assert_eq!(room.sheet,original.sheet);
        let collision=&runtime.data().tilesets[bank].collision;
        let mut furniture=0;
        let mut material=0;
        for (i,cell) in room.cells.iter().enumerate(){
            let Some(cell)=cell else{continue};
            let classic=cell.classic();
            let Some(variant)=classic.name.strip_prefix("hv_") else{continue};
            let prior=original.cells[i].expect("exact pre-existing native cell");
            let prior_classic=prior.classic();
            assert_eq!(cell.block,prior.block,"{name}/{i} native block owner");
            assert_eq!(cell.classic_only(),prior.classic_only(),"{name}/{i} projection role");
            if !cell.classic_only() {
                assert_eq!(cell.name,prior.name,"{name}/{i} original modeled owner");
                assert!(cell.glyphs()==prior.glyphs(),"{name}/{i} original model pixels and palette");
            }
            let x=i%(w*2);
            let y=i/(w*2);
            let live=map.blocks[y/2*w+x/2];
            assert!(live==cell.block || collision.get(&format!("{live:02x}")).is_some_and(|c|Some(c)==collision.get(&format!("{:02x}",cell.block))),"{name}/{x},{y} source collision");
            let warp=map.events.warps.iter().any(|e|usize::from(e.x)==x&&usize::from(e.y)==y);
            if warp {
                // Invisible floor warps may have subtle interior grain, but
                // authored stairs/mats/threshold owners must not be touched.
                assert_eq!(collision.get(&format!("{live:02x}")).and_then(|c|c.get(y%2*2+x%2)).map(String::as_str),Some("FLOOR"),"{name} native warp art");
            }
            assert!(classic.overhang().is_none());
            // An enlarged quality room recursively projects the original
            // room, including its reviewed household finish, then copies
            // exact old cells. Authenticate that provenance rather than
            // mistaking an unchanged inherited finish for a new replacement.
            let inherited=prior_classic.name==classic.name;
            if inherited {
                let enlargement=enlargements.iter().find(|p|p["id"].as_str()==Some(name.as_str()))
                    .expect("unchanged household finish must come from an exact enlargement plan");
                assert_eq!(enlargement["bank"].as_str(),Some(bank.as_str()));
                assert_eq!(enlargement["width"].as_u64(),Some(w as u64));
                let installed:Vec<u16>=serde_json::from_value(enlargement["blocks"].clone())?;
                assert_eq!(installed,map.blocks);
                let old:Vec<u16>=serde_json::from_value(enlargement["old"].clone())?;
                let old_width=enlargement["old_width"].as_u64().expect("old width") as usize;
                let old_height=enlargement["old_height"].as_u64().expect("old height") as usize;
                let entry=&enlargement["draw"][i];
                let (cx,cy)=if entry.is_null(){(x,y)}else{
                    let copy=entry.as_str().expect("enlargement drawing").strip_prefix('@')
                        .expect("inherited finish must copy an old coordinate");
                    let (coord,_)=copy.split_once('|').expect("copy drawing");
                    let (cx,cy)=coord.split_once(',').expect("copy coordinate");
                    (cx.parse::<usize>()?,cy.parse::<usize>()?)
                };
                assert!(cx<old_width*2&&cy<old_height*2);
                let old_room=timber_interiors::resolve(&name,bank,old_width,&old,layout)?
                    .expect("actual original room before enlargement");
                let old_cell=old_room.cells[cy*old_width*2+cx].expect("old reviewed fixture");
                assert_eq!(old_cell.classic().name,classic.name);
                assert!(old_cell.classic().glyphs()==classic.glyphs()&&prior_classic.glyphs()==classic.glyphs());
                assert_eq!(old_cell.name,cell.name);
                assert_eq!(old_cell.classic_only(),cell.classic_only());
                assert_eq!(prior.has_finish(),cell.has_finish());
            }
            if let Some((base,_))=variant.rsplit_once('_') {
                if matches!(base,"travelChest"|"mixedBooks"|"sideboard"|"receiver"|"lantern"){
                    assert!(!warp,"furnishing may not replace an actual warp");
                    assert_eq!(variant,format!("{base}_{profile}"));
                    if !inherited {assert_eq!(prior_classic.name,base,"{name}/{x},{y} actual preceding flat furnishing");}
                    furniture+=1;
                }else{
                    let source=variant.split('_').next().unwrap();
                    assert!(matches!(source,"oakBoard"|"oakShade"|"oakJoin"|"oakShadeJoin"|"pine"|"pineLight"|"ash"|"ashLight"|"dlCrown"|"dlFront"|"dlFoot"));
                    if !inherited {assert_eq!(prior_classic.name,source,"{name}/{x},{y} actual preceding flat material");}
                    if prior.name=="hallRail" && matches!(source,"oakBoard"|"oakJoin") {
                        assert!(prior.has_finish() && !cell.classic_only());
                        layered_rail+=1;
                    }
                    material+=1;
                }
            }
        }
        if furniture>0 {rooms+=1;}
        let entry=counts.entry(profile).or_default();entry.0+=furniture;entry.1+=material;
    }
    // All six materially different profiles must actually occur in the
    // installed runtime, not exist only in an unused illustration registry.
    assert_eq!(counts.len(),6);
    assert!(counts.values().all(|&(f,_)|f>0),"{counts:?}");
    assert!(counts.values().map(|&(f,_)|f).sum::<usize>()>=150,"{counts:?}");
    assert!(counts.values().map(|&(_,m)|m).sum::<usize>()>=150,"{counts:?}");
    assert!(rooms>=70,"real native furnished rooms: {rooms}");
    assert!(layered_rail>0,"the composed Duluth hallRail→board→household variant must preserve its actual 3D model owner");
    eprintln!("native household variety: {rooms} furniture rooms, {counts:?}");
    Ok(())
}

/// The regional map catalogue must actually own each new Duluth frame through
/// its native shell, not an unrelated room or a guessed wall coordinate.
#[test]
#[ignore = "requires integrated Minnesota MN_BADGE_TRAILS_PACK"]
fn duluth_architecture_has_native_five_role_coverage_without_moving_doors() -> anyhow::Result<()> {
    let (_,runtime)=load();
    let profiles:std::collections::BTreeMap<String,String>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-duluth-architecture/profiles.json"))?;
    assert_eq!(profiles.len(),40);
    let mut counts=std::collections::BTreeMap::<String,usize>::new();
    for (name,profile) in profiles {
        let map=runtime.data().maps.get(&name).expect("actual Duluth room");
        let bank=&map.attributes.tileset_name;
        let w=usize::from(map.attributes.width);
        let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).unwrap_or(&[]);
        let room=timber_interiors::resolve(&name,bank,w,&map.blocks,layout)?.expect("original native room projection");
        let collision=&runtime.data().tilesets[bank].collision;
        let mut count=0;
        for (i,cell) in room.cells.iter().enumerate(){
            let Some(cell)=cell else{continue};
            let classic=cell.classic();
            let Some(suffix)=classic.name.strip_prefix(&format!("df_{profile}_")) else{continue};
            assert!(matches!(suffix,"Crown"|"Front"|"Foot"|"PostL"|"PostR"));
            let (x,y)=(i%(w*2),i/(w*2));
            let live=map.blocks[y/2*w+x/2];
            assert!(live==cell.block || collision.get(&format!("{live:02x}")).is_some_and(|c|Some(c)==collision.get(&format!("{:02x}",cell.block))),"{name}/{x},{y} source collision");
            assert!(!map.events.warps.iter().any(|e|usize::from(e.x)==x&&usize::from(e.y)==y),"{name}/{x},{y} original door/stair");
            if !cell.classic_only() {
                // Some original home border cells have shared 3D semantics,
                // but must retain their preexisting underlying source role.
                assert!(!cell.name.starts_with("df_"));
            }
            assert!(classic.overhang().is_none());
            count+=1;
        }
        assert!(count>=10,"{name}: {count} exact architectural cells");
        *counts.entry(profile).or_default()+=count;
    }
    assert_eq!(counts.len(),5);
    assert!(counts.values().all(|n|*n>=100),"{counts:?}");
    assert!(counts.values().sum::<usize>()>=1600,"{counts:?}");
    eprintln!("Duluth's 40 actual native rooms have five material roles: {counts:?}");
    Ok(())
}
