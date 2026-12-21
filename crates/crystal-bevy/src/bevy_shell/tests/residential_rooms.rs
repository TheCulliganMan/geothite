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
