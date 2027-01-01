//! Produce the Guide's native art without rendering every map. This includes
//! authored actors regardless of their visibility flags or schedule.
use std::env;
use std::fs;
use std::path::Path;

use anyhow::Result;
use bevy::prelude::Assets;
use crystal_assets::AssetRoot;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};

use super::{actors, digest, guide_catalog, interior_life};
use crate::bevy_shell::{
    RenderedTilesetArt, northstar_field, northstar_models, object_walking_frame,
    resolve_visible_object_palette, resolve_visible_object_sprite_asset_id,
};

pub(super) fn export(root: &AssetRoot, runtime: &CrystalRuntime, out: &Path) -> Result<()> {
    let motion = actors::trainer_motion(runtime, out)?;
    let data = runtime.data();
    let mut trainers = Vec::new();
    for (id, trainer) in &data.trainers.trainers {
        if id.starts_with("MN_") {
            trainers.push(json!({
                "id":id, "class":trainer.trainer_class, "name":trainer.name,
                "portrait":runtime.trainer_portrait(id, &trainer.trainer_class)
            }));
        }
    }
    // Mount once for the default appearance, variable sprites and palette banks.
    // The source records come from the installed maps, including runtime overlays.
    let shell = interior_life::fixture(root, runtime, "MnWinonaHome1F", (8, 4)).shell;
    let snapshot = shell.shell.presentation_snapshot()?;
    let assets = &shell.asset_root;
    let variables = &snapshot.script_events.variable_sprites;
    let icons = &snapshot.presentation.menu_icons;
    let mut cache = RenderedTilesetArt::default();
    cache.northstar_windows.active = true;
    let mut images = Assets::default();
    let mut atlas = actors::Atlas::default();
    let mut actors = Vec::new();
    for (map, room) in data.maps.iter().filter(|(id, _)| id.starts_with("Mn") || id.as_str()=="Pokecenter2F") {
        for (index, object) in room.objects.iter().enumerate() {
            let slot = index + 1;
            let bitmap = resolve_visible_object_sprite_asset_id(assets, &object.sprite, variables, icons);
            let field = northstar_models::field(
                runtime, map, object, &object.sprite, &bitmap, variables, icons,
            );
            let look = northstar_field::Look::for_actor(field.design, object, map, &snapshot.trainer);
            let palette = resolve_visible_object_palette(
                &object.sprite, object.pal, &snapshot.presentation.sprite_palette_defaults,
            );
            let art = northstar_field::art(
                &mut cache, assets, &bitmap, look, palette, "day", &mut images,
            );
            let requested = match look {
                Some(northstar_field::Look::Person { design, .. } | northstar_field::Look::LinkStaff(design)) => Some(design.source),
                _ => None,
            };
            let design = requested.filter(|_| art.as_ref().is_some_and(|a| a.strides.is_some()));
            let source = match look {
                _ if art.is_none() => "missing",
                _ if design.is_some() => "design",
                Some(northstar_field::Look::Legend(_)) => "legend",
                Some(northstar_field::Look::Pickup(prop)) => prop.source(),
                _ => "pack",
            };
            let frames = if let Some(art) = art {
                let directions = [Direction::Down, Direction::Left, Direction::Up, Direction::Right]
                    .map(|dir| {
                        let pose = art.views.direction(dir);
                        let walking = object_walking_frame(pose, &object.spritemovedata);
                        (
                            pose.standing.handle.clone(),
                            walking.map(|f| f.handle),
                            pose.alternate_walking.as_ref().map(|f| f.handle.clone()),
                        )
                    });
                atlas.capture(&directions, art.strides, &images)?
            } else {
                Value::Null
            };
            let battles = guide_catalog::trainer_ids(room, &object.script);
            let mut entry = json!({
                "id":format!("{map}:object:{slot}"), "map":map, "slot":slot,
                "script":object.script, "kind":object.object_type, "sprite":object.sprite,
                "local":[object.x,object.y], "movement":object.spritemovedata, "palette":palette,
                "bitmap":bitmap, "model":field.model, "requested":requested,
                "design":design, "source":source, "frames":frames, "battles":battles,
            });
            if let Some(&id) = battles.first()
                && let Some(trainer) = data.trainers.get(id)
            {
                entry["class"] = json!(trainer.trainer_class);
                entry["portrait"] = json!(runtime.trainer_portrait(id, &trainer.trainer_class));
            }
            actors.push(entry);
        }
    }
    let path = out.join("cast-poses.png");
    atlas.save(&path)?;
    let pack = env::var_os("MN_BADGE_TRAILS_PACK").expect("loaded archive");
    let receipt = json!({
        "packSha256":digest(Path::new(&pack))?, "contentSha256":runtime.pack_identity().content_hash,
        "atlas":"cast-poses.png", "atlasSha256":digest(&path)?, "trainerMotion":motion,
        "actors":actors, "trainers":trainers,
    });
    fs::write(out.join("cast.json"), serde_json::to_vec(&receipt)?)?;
    Ok(())
}

/// Exact installed scene/Guide identity; no map or dialog rewrite.
#[test]
#[ignore = "requires exact hosted Northstar pack; targeted native cast load"]
fn grand_marais_harbor_master_and_keeper_use_distinct_native_banks() -> Result<()> {
    use anyhow::Context;
    let (root, runtime) = super::super::winona::load();
    let shell = interior_life::fixture(&root, &runtime, "MnWinonaHome1F", (8, 4)).shell;
    let snapshot = shell.shell.presentation_snapshot()?;
    let assets = &shell.asset_root;
    let variables = &snapshot.script_events.variable_sprites;
    let icons = &snapshot.presentation.menu_icons;
    let mut images = Assets::default();
    let mut cache = RenderedTilesetArt::default();
    cache.northstar_windows.active = true;
    let ids = [
        ("MnGrandMarais", "MNGRANDMARAIS_NPC1", "MnGrandMaraisHarborMaster", (7, 17), "SPRITE_FISHER", "mn_duty_harbor_a_wardrobe_deep"),
        ("MnGrandMaraisLighthouse", "MNGRANDMARAISLIGHTHOUSE_NPC1", "MnGrandMaraisKeeper", (5, 3), "SPRITE_SAILOR", "mn_local_keeper"),
    ];
    for (map, id, script, position, sprite, expected) in ids {
        let room = &runtime.data().maps[map];
        let object = room.objects.iter()
            .find(|o| o.object_identifier.as_deref() == Some(id))
            .context("exact authored person")?;
        assert_eq!(object.script, script);
        assert_eq!((object.x, object.y), position);
        assert_eq!(object.sprite, sprite);
        assert_eq!(object.object_type, "OBJECTTYPE_SCRIPT");
        assert!(room.scripts.contains_key(script));
        let bitmap = resolve_visible_object_sprite_asset_id(assets, &object.sprite, variables, icons);
        let field = northstar_models::field(
            &runtime, map, object, &object.sprite, &bitmap, variables, icons,
        );
        let look = northstar_field::Look::for_actor(field.design, object, map, &snapshot.trainer);
        let Some(northstar_field::Look::Person { design, .. }) = look else {
            anyhow::bail!("missing exact regional actor for {id}");
        };
        assert_eq!(design.source, expected);
        let palette = resolve_visible_object_palette(
            &object.sprite, object.pal, &snapshot.presentation.sprite_palette_defaults,
        );
        let art = northstar_field::art(
            &mut cache, assets, &bitmap, look, palette, "day", &mut images,
        ).context("native Guide art")?;
        let strides = art.strides.context("native alternate stride bank")?;
        let sheet = design.walking_sheet(None);
        for (i, poses) in [&art.views.down, &art.views.up, &art.views.left].into_iter().enumerate() {
            let idle = &poses.standing.handle;
            let step = &poses.walking.as_ref().context("native contact pose")?.handle;
            assert_eq!(images.get(idle).and_then(|img| img.data.as_deref()), Some(sheet[i].as_slice()));
            assert_eq!(images.get(step).and_then(|img| img.data.as_deref()), Some(sheet[i + 3].as_slice()));
        }
        let alternate = design.alternate_strides(None);
        for (i, step) in [&strides.down, &strides.up].into_iter().enumerate() {
            assert_eq!(images.get(step).and_then(|img| img.data.as_deref()), Some(alternate[i].as_slice()));
        }
    }
    let room = &runtime.data().maps["MnGrandMarais"];
    let text = room.script_text_bodies["MnGrandMaraisHarborMasterText"].commands
        .iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"'))
        .collect::<Vec<_>>().join(" ").to_ascii_uppercase();
    assert!(text.contains("LIGHTHOUSE") && text.contains("KEEPER"));
    // No other native resident shares the newly selected official's model.
    for o in room.objects.iter().filter(|o| o.script != "MnGrandMaraisHarborMaster") {
        let bitmap = resolve_visible_object_sprite_asset_id(assets, &o.sprite, variables, icons);
        let field = northstar_models::field(&runtime, &room.id, o, &o.sprite, &bitmap, variables, icons);
        let look = northstar_field::Look::for_actor(field.design, o, &room.id, &snapshot.trainer);
        assert!(!matches!(look, Some(northstar_field::Look::Person { design, .. })
            if design.source == "mn_duty_harbor_a_wardrobe_deep"), "duplicate harbor official: {}", o.script);
    }
    Ok(())
}
