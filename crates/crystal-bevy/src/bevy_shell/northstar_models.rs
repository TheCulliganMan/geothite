//! Minnesota identities shared by the field sprites, models and destination preload.

use std::collections::BTreeMap;
use std::sync::Arc;

use crystal_core::map::ObjectEvent;
use crystal_render_api::northstar_cast::{self, Design};
use crystal_runtime::CrystalRuntime;

// The player belongs to the loaded campaign, not a map-name prefix.
// Shared Cable Club rooms retain the classic map IDs in every campaign.
pub(super) fn player<'a>(runtime: &CrystalRuntime, sprite: &'a str) -> &'a str {
    player_for_campaign(super::startup_policy::is_minnesota(runtime), sprite)
}

fn player_for_campaign(regional: bool, sprite: &str) -> &str {
    if !regional {
        return sprite;
    }
    match sprite {
        "chris" => "mn_player_m",
        "kris" => "mn_player_f",
        "chris_bike" => "mn_player_m_bike",
        "kris_bike" => "mn_player_f_bike",
        "mn_canoe_chris" => "mn_player_m_canoe",
        "mn_canoe_kris" => "mn_player_f_canoe",
        _ => sprite,
    }
}

pub(super) fn player_actor(runtime: &CrystalRuntime, sprite: &Arc<str>) -> Arc<str> {
    let model = player(runtime, sprite);
    if model == sprite.as_ref() {
        Arc::clone(sprite)
    } else {
        Arc::from(model)
    }
}

// The first eighteen Minneapolis riders used the Camper and Picnicker banks
// until the cast revision gave them dedicated portraits.
pub(super) fn opponent<'a>(trainer_id: &str, portrait: &'a str) -> &'a str {
    // The cargo encounter clones a radio crew battle bank, but the script and
    // roster name prove this is the same named captain from Minneapolis.
    if matches!(trainer_id, "MN_ICE_ENFORCER" | "MN_N2_NORTH_BELL_GUARD") {
        return "mn_portrait_ice_enforcer";
    }
    if trainer_id.starts_with("MN_EXTRA_MPLS_CYCLE_") {
        match portrait {
            "mn_portrait_camper" => return "mn_portrait_city_cyclist_m",
            "mn_portrait_picnicker" => return "mn_portrait_city_cyclist_f",
            _ => {}
        }
    }
    portrait
}

// Only the native story actor is the captain. Keep the actual 2D source,
// authored palette, movement, and temporary appear/disappear state intact.
pub(super) fn story_actor<'a>(
    map: &str,
    object: &ObjectEvent,
    visible_sprite: &str,
    bitmap: &str,
    fallback: &'a str,
) -> &'a str {
    if let Some(prop) = crystal_core::northstar::field_props::FieldProp::for_object(
        map, visible_sprite, &object.script,
    ) {
        prop.source()
    } else if map == "MnDuluthOreHold"
        && object.object_identifier.as_deref() == Some("MN_N2_LATE_FREIGHTGUARD")
        && object.script == "MnN2LateFreightGuardActor"
        && object.sprite == "SPRITE_ROCKET"
        && visible_sprite == object.sprite
        && bitmap == "rocket"
    {
        "mn_portrait_ice_enforcer"
    } else if object.sprite == "SPRITE_TEACHER"
        && visible_sprite == object.sprite
        && bitmap == "teacher"
        && matches!(
            (map, object.script.as_str()),
            ("MnRochesterPokecenter1F", "MN_ROCHESTER_RECIPIENT")
                | ("MnBoundaryIntake", "MN_ARC_INTAKE_IVY")
                | ("MnBoundaryIntake", "MnN2LateIntakeActor")
        )
    {
        // Three authored appearances of the same aide, not anonymous teachers.
        "mn_story_ivy"
    } else {
        fallback
    }
}
fn field_portrait(portrait: &str) -> &str {
    match portrait {
        "mn_portrait_champion" => "mn_casey",
        "mn_portrait_city_cyclist_m" => "mn_city_cyclist_m",
        "mn_portrait_city_cyclist_f" => "mn_city_cyclist_f",
        _ => portrait,
    }
}

// Older editions still use shared field sheets. Some story actors start
// battles in a separate script, so their object has no direct request.
fn legacy_trainer(runtime: &CrystalRuntime, map: &str, script: &str) -> Option<String> {
    let room = runtime.data().maps.get(map)?;
    let id = match (map, script) {
        ("MnLeagueChampion", "MnLeagueChampionChallenge") => "MN_CHAMPION",
        ("MnBoundaryIntake", "MN_VERDIGRIM_FOREMAN") => "MN_LODE_FOREMAN",
        // Keep the original uniforms when the broadcast wraps a battle script.
        ("MnBoundaryWatersSurveyShelter", "MN_SURVEY_CHIEF") => "MN_LODE_CHIEF",
        ("MnStPaulUnionDepot", "MN_ST_PAUL_DEPOT_COURIER") => "MN_LODE_COURIER",
        _ => {
            let request = room.trainer_scripts.get(script).or_else(|| {
                room.scripted_trainer_battles
                    .iter()
                    .find(|battle| battle.source_script == script)
                    .map(|battle| &battle.request)
            })?;
            &request.trainer_id
        }
    };
    if !id.starts_with("MN_") {
        return None;
    }
    let trainer = runtime.data().trainers.get(id)?;
    let portrait = runtime.trainer_portrait(id, &trainer.trainer_class);
    let name = field_portrait(opponent(id, &portrait));
    name.starts_with("mn_").then(|| name.to_owned())
}

// The 27 shared human sheets still used on Minnesota maps. Other sheets
// include regional creatures, obstacles and map props.
fn resident(sprite: &str) -> bool {
    matches!(
        sprite,
        "beauty"
            | "black_belt"
            | "clerk"
            | "cooltrainer_f"
            | "cooltrainer_m"
            | "fisher"
            | "fishing_guru"
            | "gameboy_kid"
            | "gentleman"
            | "gramps"
            | "granny"
            | "gym_guide"
            | "kimono_girl"
            | "lass"
            | "mom"
            | "nurse"
            | "officer"
            | "pokefan_f"
            | "pokefan_m"
            | "receptionist"
            | "rocker"
            | "sailor"
            | "scientist"
            | "super_nerd"
            | "teacher"
            | "twin"
            | "youngster"
    )
}

pub(super) struct Field {
    pub(super) model: String,
    pub(super) design: Option<&'static Design>,
}

pub(super) fn field(
    runtime: &CrystalRuntime,
    map: &str,
    object: &ObjectEvent,
    visible_sprite: &str,
    bitmap: &str,
    variables: &BTreeMap<String, String>,
    icons: &BTreeMap<String, String>,
) -> Field {
    let source = super::visible_map_object_model_source_from_data(
        runtime.data(),
        map,
        object,
        visible_sprite,
        bitmap,
        variables,
        icons,
    );
    // Team ICE has its own canonical uniforms. Recognize explicitly named
    // faction sheets and the exact story/legacy trainer bindings before the
    // generic bitmap gate. Never turn a foreign or variable-sprite actor
    // into a grunt merely because it uses a stock Rocket/officer sheet.
    let stable = map.starts_with("Mn")
        && object.sprite == visible_sprite
        && !variables.contains_key(visible_sprite)
        && visible_sprite.strip_prefix("SPRITE_").is_some_and(|name| name.eq_ignore_ascii_case(bitmap));
    if stable {
        let faction = northstar_cast::team_ice_source(&source)
            .or_else(|| northstar_cast::team_ice_source(bitmap))
            .or_else(|| {
                if !matches!(bitmap, "rocket" | "officer") { return None; }
                let story = match (map, object.script.as_str()) {
                    ("MnMankato", "MnN2SouthConvoyCaptain") => Some("mn_portrait_ice_operative"),
                    ("MnMankato", "MnN2SouthConvoyCrew") => Some("mn_portrait_ice_agent"),
                    (_, "MnN2SouthTailGrunt") => Some("mn_portrait_ice_agent"),
                    _ => None,
                };
                story.or_else(|| legacy_trainer(runtime, map, &object.script)
                    .as_deref().and_then(northstar_cast::team_ice_source))
            });
        if let Some(model) = faction {
            return Field { model: model.into(), design: northstar_cast::find(model) };
        }
    }
    // A replaced sheet, icon or creature must keep its own visible identity
    // even on a trainer slot, including swaps to another regional sprite.
    if !map.starts_with("Mn")
        || source != bitmap
        || object.sprite != visible_sprite
        || variables.contains_key(visible_sprite)
        || !visible_sprite
            .strip_prefix("SPRITE_")
            .is_some_and(|name| name.eq_ignore_ascii_case(bitmap))
    {
        return Field {
            model: source,
            design: None,
        };
    }
    // The same named woman appears first as an acted street copy and
    // later at her own desk. Use the dedicated portrait-matching profile,
    // not a hash-selected teacher wardrobe. Keep the native teacher sheet
    // preimage/variable-sprite protections above for both records.
    if bitmap == "teacher"
        && object.object_type == "OBJECTTYPE_SCRIPT"
        && matches!(
            (map, object.script.as_str()),
            ("MnMinneapolis", "MnN2SouthJoStreet")
                | ("MnMinneapolisDispatcherHouse", "MN_MP_DISPATCHER_PARTNER")
        )
    {
        return Field {
            model: "mn_story_jo".into(),
            design: northstar_cast::find("mn_story_jo"),
        };
    }
    let shared = resident(bitmap);
    let model = if (shared || matches!(bitmap, "bug_catcher" | "falkner" | "lance" | "rocket"))
        && let Some(model) = legacy_trainer(runtime, map, &object.script)
    {
        model
    } else if shared {
        format!("mn_resident_{bitmap}")
    } else if bitmap == "bug_catcher" {
        // Several neighborhood children and a trade use this event sheet
        // without a battle. Their scripts select civilian outfits.
        "mn_resident_youngster".to_owned()
    } else {
        source
    };
    let design = if model == super::northstar_field::ADENA.source {
        Some(&super::northstar_field::ADENA)
    } else {
        northstar_cast::find(&model).filter(|d| !d.source.starts_with("mn_player_"))
    };
    Field { model, design }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::PathBuf;
    use std::sync::Arc;

    use anyhow::{Context, Result};
    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    #[test]
    fn regional_models_preserve_classic_sources_and_mounts() {
        for (sprite, model) in [
            ("chris", "mn_player_m"),
            ("kris", "mn_player_f"),
            ("chris_bike", "mn_player_m_bike"),
            ("kris_bike", "mn_player_f_bike"),
            ("mn_canoe_chris", "mn_player_m_canoe"),
            ("mn_canoe_kris", "mn_player_f_canoe"),
            ("surf", "surf"),
        ] {
            let original: Arc<str> = Arc::from(sprite);
            assert_eq!(super::player_for_campaign(true, &original), model);
            #[cfg(feature = "voxel-view")]
            if model.starts_with("mn_player_") {
                assert!(
                    crystal_voxel_view::authored_actor_source(model).is_some(),
                    "{model}"
                );
            }
            assert_eq!(super::player_for_campaign(false, &original), sprite);
        }
        assert_eq!(
            super::opponent("MN_EXTRA_MPLS_CYCLE_02", "mn_portrait_picnicker"),
            "mn_portrait_city_cyclist_f"
        );
        assert_eq!(
            super::opponent("MN_R10_T03", "mn_portrait_picnicker"),
            "mn_portrait_picnicker"
        );
        assert_eq!(
            super::opponent("MN_EXTRA_MPLS_CYCLE_01", "custom"),
            "custom"
        );
        assert_eq!(super::field_portrait("mn_portrait_champion"), "mn_casey");
    }

    #[test]
    fn named_story_bodies_remain_consistent_between_encounters() {
        let body = "mn_portrait_ice_enforcer";
        assert_eq!(super::opponent("MN_ICE_ENFORCER", body), body);
        assert_eq!(
            super::opponent("MN_N2_NORTH_BELL_GUARD", "mn_portrait_ice_agent"),
            body
        );
        let mut actor = crystal_core::map::ObjectEvent {
            sprite: "SPRITE_ROCKET".into(),
            sprite_has_facings: true,
            x: 3,
            y: 5,
            spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
            move_range_x: 0,
            move_range_y: 0,
            hram_x: -1,
            hram_y: -1,
            pal: 0,
            object_type: "OBJECTTYPE_SCRIPT".into(),
            radius: 0,
            script: "MnN2LateFreightGuardActor".into(),
            label: Some("MN_N2_LATE_FREIGHTGUARD".into()),
            event_flag: "-1".into(),
            object_identifier: Some("MN_N2_LATE_FREIGHTGUARD".into()),
            sightline_direction_override: None,
        };
        let resolved = |o: &crystal_core::map::ObjectEvent, bitmap: &str| {
            super::story_actor("MnDuluthOreHold", o, "SPRITE_ROCKET", bitmap, "rocket")
        };
        assert_eq!(resolved(&actor, "rocket"), body);
        assert_eq!(resolved(&actor, "mn_rival_reed"), "rocket");
        actor.script = "DifferentGuard".into();
        assert_eq!(resolved(&actor, "rocket"), "rocket");
        #[cfg(feature = "voxel-view")]
        assert!(crystal_voxel_view::has_modeled_battle_trainer(body));

        actor.sprite = "SPRITE_TEACHER".into();
        for (map, script) in [
            ("MnRochesterPokecenter1F", "MN_ROCHESTER_RECIPIENT"),
            ("MnBoundaryIntake", "MN_ARC_INTAKE_IVY"),
            ("MnBoundaryIntake", "MnN2LateIntakeActor"),
        ] {
            actor.script = script.into();
            assert_eq!(
                super::story_actor(
                    map,
                    &actor,
                    "SPRITE_TEACHER",
                    "teacher",
                    "mn_resident_teacher"
                ),
                "mn_story_ivy"
            );
        }
        assert_eq!(
            super::story_actor(
                "MnWinona",
                &actor,
                "SPRITE_TEACHER",
                "teacher",
                "mn_resident_teacher"
            ),
            "mn_resident_teacher"
        );
        #[cfg(feature = "voxel-view")]
        assert!(crystal_voxel_view::authored_actor_source("mn_story_ivy").is_some());
    }
    #[test]
    #[ignore = "requires CRYSTAL_CAST_PACK with the native Minnesota campaign"]
    fn regional_hero_survives_shared_link_club_rooms() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("cast pack")?);
        let root = AssetRoot::new(path.parent().context("pack directory")?);
        let loaded = read_loaded_verified_compiled_game_pack(&path)?;
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
        assert!(super::super::startup_policy::is_minnesota(&runtime));
        for name in ["Pokecenter2F", "TradeCenter", "TimeCapsule", "Colosseum"] {
            assert!(runtime.data().maps.contains_key(name), "missing native room {name}");
            for (sprite, expected) in [("chris", "mn_player_m"), ("kris", "mn_player_f")] {
                let sprite: Arc<str> = Arc::from(sprite);
                assert_eq!(super::player_actor(&runtime, &sprite).as_ref(), expected);
                #[cfg(feature = "voxel-view")]
                assert!(crystal_voxel_view::authored_actor_source(expected).is_some());
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_CAST_PACK with the Minnesota trainer portrait bindings"]
    fn regional_models_cover_compiled_field_and_battle_cast() -> Result<()> {
        use super::super::northstar_field;

        let path = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("cast pack")?);
        let root = AssetRoot::new(path.parent().context("pack directory")?);
        let loaded = read_loaded_verified_compiled_game_pack(&path)?;
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
        let assets = runtime.materialize_runtime_files()?;
        let mut cache = northstar_field::Cache::default();
        let empty = BTreeMap::new();
        let mut humans = BTreeSet::new();
        let mut placements = 0;
        let mut battles = 0;
        for room in runtime
            .data()
            .maps
            .values()
            .filter(|room| room.id.starts_with("Mn"))
        {
            for object in &room.objects {
                let Some(sheet) = object.sprite.strip_prefix("SPRITE_") else {
                    continue;
                };
                let bitmap = sheet.to_ascii_lowercase();
                if !(bitmap.starts_with("mn_") && bitmap != "mn_canoe_rack"
                    || super::resident(&bitmap)
                    || matches!(
                        bitmap.as_str(),
                        "bug_catcher" | "falkner" | "lance" | "rocket"
                    ))
                {
                    continue;
                }
                let actor = super::field(
                    &runtime,
                    &room.id,
                    object,
                    &object.sprite,
                    &bitmap,
                    &empty,
                    &empty,
                );
                let source = actor.model;
                assert_eq!(actor.design.map(|d| d.source), Some(source.as_str()));
                // Tamarack has hand-drawn poses in the regular loader.
                // Her station test compares every pose with the source grid.
                assert_eq!(
                    cache.original(&assets, &bitmap),
                    bitmap != "mn_prof_tamarack",
                    "unexpected sheet selection for {bitmap}"
                );
                assert!(
                    source.starts_with("mn_"),
                    "{} on {}",
                    object.script,
                    room.id
                );
                #[cfg(feature = "voxel-view")]
                assert_eq!(
                    crystal_voxel_view::authored_actor_source(&source),
                    Some(source.as_str()),
                    "{} on {}",
                    object.script,
                    room.id
                );
                let outside = super::field(
                    &runtime,
                    "NewBarkTown",
                    object,
                    &object.sprite,
                    &bitmap,
                    &empty,
                    &empty,
                );
                assert_eq!(outside.model, bitmap);
                assert!(outside.design.is_none());
                let replacement =
                    BTreeMap::from([(object.sprite.clone(), "SPRITE_MN_RIVAL_REED".into())]);
                let swapped = super::field(
                    &runtime,
                    &room.id,
                    object,
                    &object.sprite,
                    "mn_rival_reed",
                    &replacement,
                    &empty,
                );
                assert_eq!(swapped.model, "mn_rival_reed");
                assert!(swapped.design.is_none());
                humans.insert(source);
                placements += 1;
            }
        }
        for (id, trainer) in &runtime.data().trainers.trainers {
            if !id.starts_with("MN_") {
                continue;
            }
            let portrait = runtime.trainer_portrait(id, &trainer.trainer_class);
            let model = super::opponent(id, &portrait);
            #[cfg(feature = "voxel-view")]
            assert!(
                crystal_voxel_view::has_modeled_battle_trainer(model),
                "{id} uses {model}"
            );
            let field = super::field_portrait(model);
            assert!(humans.contains(field), "{id} uses {field}");
            battles += 1;
        }
        // The Masters edition adds another battle for each of the eight
        // existing gym leaders without adding any new field identities.
        let masters = (1..=8)
            .filter(|n| {
                runtime
                    .data()
                    .trainers
                    .get(&format!("MN_GYM_{n}_MASTER"))
                    .is_some()
            })
            .count();
        assert!(matches!(masters, 0 | 8));
        // Lena has eight placements and three starter-specific teams at
        // each of her six battle stops in the Friend and later editions.
        let friend = usize::from(humans.contains("mn_trail_photographer"));
        assert_eq!(
            (placements, humans.len(), battles),
            (1235 + 8 * friend, 78 + friend, 337 + masters + 18 * friend)
        );
        Ok(())
    }
}
