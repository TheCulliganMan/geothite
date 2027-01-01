//! A reviewed regional cast layered over the shipped Minnesota route roster.
//! Only ordinary trainer identities and their presentation are rebound. Save
//! keys, teams, movement, flags, battle AI, music and rewards are unchanged.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::trainer_portrait_overrides::TrainerPortraitOverride;
use crate::{GameDataSet, TrainerPortraitOverrides, cast_pixels, minnesota_native_npc};

const WARDROBES: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/wardrobes.json");
const RESEARCHER_WARDROBES: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/researcher-variants.json");
const OCCUPATION_WARDROBES: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/occupation-variants.json");
const CYCLIST_WARDROBES: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/cyclist-variants.json");
const LOCAL_DISTINCT_WARDROBES: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/local-distinct-variants.json");
const ASSIGNMENTS: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/assignments.json");

#[derive(Deserialize)]
struct Wardrobe {
    id: String,
    title: String,
    #[serde(default)]
    visual_only: Option<String>,
    native: Value,
    portrait: Value,
    field: Value,
}

#[derive(Deserialize)]
struct Assignment {
    id: String,
    previous_class: String,
    wardrobe: String,
}

#[derive(Clone)]
struct Binding {
    old_class: String,
    class: String,
    wardrobe: String,
}

impl Binding {
    fn sprite(&self) -> String {
        format!("SPRITE_{}", self.wardrobe.to_ascii_uppercase())
    }
}

// Hand-selected actual people, not another rotating palette or battle class.
// Marlow and Dane keep the original; the other four have two authored looks.
const RESEARCHER_IDENTITIES: [(&str, &str); 4] = [
    ("MN_R11_T14", "mn_var_fossil_researcher_copper"),
    ("MN_R14_T06", "mn_var_fossil_researcher_silver"),
    ("MN_RIVER_FUN_LOWER_BEAU", "mn_var_fossil_researcher_copper"),
    ("MN_RIVER_FUN_UPSTREAM_KIP", "mn_var_fossil_researcher_silver"),
];

fn researcher_wardrobe(
    bindings: &mut BTreeMap<String, Binding>,
) -> Vec<&'static str> {
    let mut selected = Vec::new();
    for (id, wardrobe) in RESEARCHER_IDENTITIES {
        if let Some(binding) = bindings.get_mut(id)
            && binding.class == "MN_VAR_FOSSIL_RESEARCHER"
            && binding.wardrobe == "mn_var_fossil_researcher"
        {
            // Only the look changes. Keep the actual class, old class,
            // phone/script operands, trainer ID and every team untouched.
            binding.wardrobe = wardrobe.into();
            selected.push(wardrobe);
        }
    }
    selected
}

// Two actual people, not a new battle class or an arbitrary recolor. Meg
// already works the ridge; Beck keeps their original Ranger trainer class.
fn occupation_wardrobe(bindings:&mut BTreeMap<String,Binding>)->Vec<&'static str>{
    let mut selected=Vec::new();
    for (id,class,base,wardrobe) in [
        ("MN_R09_T03","MN_VAR_MINER","mn_var_miner","mn_var_miner_wardrobe_meg"),
        ("MN_R16_T07","MN_VAR_FIELD_RANGER","mn_var_field_ranger","mn_var_field_ranger_wardrobe_beck"),
    ]{
        if let Some(binding)=bindings.get_mut(id)
            && binding.class==class && binding.wardrobe==base {
            binding.wardrobe=wardrobe.into();
            selected.push(wardrobe);
        }
    }
    selected
}
// Same city, actual initial actor coordinates: spread repeated cyclists to
// at least 43/44 Manhattan tiles at the default spawn (male/female).
// Stable IDs retain routes, class, challenge line and teams.
fn cyclist_wardrobe(id: &str, class: &str, current: &str) -> Option<&'static str> {
    let number = id.strip_prefix("MN_EXTRA_MPLS_CYCLE_")?;
    let number: u8 = number.parse().ok()?;
    if id != format!("MN_EXTRA_MPLS_CYCLE_{number:02}") {
        return None;
    }
    match (class, current, number) {
        ("CAMPER", "mn_city_cyclist_m" | "mn_portrait_city_cyclist_m", 5 | 11 | 17) =>
            Some("mn_city_cyclist_m_wardrobe_amber"),
        ("CAMPER", "mn_city_cyclist_m" | "mn_portrait_city_cyclist_m", 7 | 9 | 13) =>
            Some("mn_city_cyclist_m_wardrobe_wine"),
        ("PICNICKER", "mn_city_cyclist_f" | "mn_portrait_city_cyclist_f", 4 | 10 | 16) =>
            Some("mn_city_cyclist_f_wardrobe_braid"),
        ("PICNICKER", "mn_city_cyclist_f" | "mn_portrait_city_cyclist_f", 8 | 12 | 14) =>
            Some("mn_city_cyclist_f_wardrobe_basket"),
        _ => None,
    }
}
// Exact adjacent trainer identities from the native Guide's actual map
// coordinates. Preserve the competing trainer's original wardrobe and class;
// never apply these portraits as a rotating class-wide skin.
fn local_distinct_wardrobe(id: &str, class: &str, current: &str) -> Option<&'static str> {
    match (id, class, current) {
        ("MN_FAIR_EXHIBITOR_06_TRAINER", "GENTLEMAN", "gentleman" | "mn_portrait_gentleman") =>
            Some("mn_portrait_gentleman_wardrobe_faye"),
        ("MN_FAIR_EXHIBITOR_12_TRAINER", "POKEFANM", "pokefan_m" | "mn_portrait_pokefan_m") =>
            Some("mn_portrait_pokefan_m_wardrobe_max"),
        ("MN_PARK_RIVER_WARDEN_NOAH", "MN_VAR_RIVER_WARDEN", "mn_var_river_warden") =>
            Some("mn_var_river_warden_wardrobe_noah"),
        ("MN_R13_T11", "COOLTRAINERF", "cooltrainer_f" | "mn_portrait_cooltrainer_f" |
            "mn_var_cooltrainer_f_cedar" | "mn_var_cooltrainer_f_lake" | "mn_var_cooltrainer_f_ochre") =>
            Some("mn_portrait_cooltrainer_f_wardrobe_sol"),
        _ => None,
    }
}
fn locally_scoped_wardrobe(stem: &str) -> bool {
    stem.starts_with("mn_city_cyclist_") || matches!(stem,
        "mn_portrait_gentleman_wardrobe_faye" | "mn_portrait_pokefan_m_wardrobe_max" |
        "mn_var_river_warden_wardrobe_noah" | "mn_portrait_cooltrainer_f_wardrobe_sol")
}
fn class_operand(kind: &str) -> Option<usize> {
    match kind {
        "trainer" | "loadtrainer" => Some(0),
        "gettrainername" => Some(1),
        _ => None,
    }
}

fn battle_operands(kind: &str, args: &mut [String], bindings: &BTreeMap<String, Binding>) {
    let Some(at) = class_operand(kind) else {
        return;
    };
    if let Some(binding) = args.get(at + 1).and_then(|id| bindings.get(id))
        && args[at] == binding.old_class
    {
        args[at].clone_from(&binding.class);
    }
}

fn rewrite_source(body: &mut Value, bindings: &BTreeMap<String, Binding>) -> bool {
    let mut changed = false;
    let Some(commands) = body.as_array_mut() else {
        return false;
    };
    for command in commands {
        let Some(at) = command["command"].as_str().and_then(class_operand) else {
            continue;
        };
        let Some(args) = command["args"].as_array_mut() else {
            continue;
        };
        let Some(id) = args.get(at + 1).and_then(Value::as_str) else {
            continue;
        };
        let Some(binding) = bindings.get(id) else {
            continue;
        };
        if args.get(at).and_then(Value::as_str) == Some(binding.old_class.as_str())
            && binding.old_class != binding.class
        {
            args[at] = binding.class.clone().into();
            changed = true;
        }
    }
    changed
}

fn update_event_source(body: &mut Value, script: &str, x: u16, y: u16, sprite: &str) {
    let Some(commands) = body.as_array_mut() else {
        return;
    };
    let (x, y) = (x.to_string(), y.to_string());
    for command in commands {
        if command["command"].as_str() != Some("object_event") {
            continue;
        }
        let Some(args) = command["args"].as_array_mut() else {
            continue;
        };
        if args.len() > 11
            && args[0].as_str() == Some(x.as_str())
            && args[1].as_str() == Some(y.as_str())
            && args[11].as_str() == Some(script)
        {
            args[2] = sprite.into();
        }
    }
}

fn rebind_maps(
    data: &mut GameDataSet,
    bindings: &BTreeMap<String, Binding>,
    pupils: &[&Wardrobe],
) -> Result<()> {
    for room in data
        .maps
        .values_mut()
        .filter(|room| room.id.starts_with("Mn"))
    {
        // A trainer may have an explicit source table, a field invitation or a
        // scripted battle. Resolve every reference by its stable trainer ID.
        let scripts: BTreeMap<_, _> = room
            .trainer_scripts
            .iter()
            .map(|(label, request)| (label.clone(), request.trainer_id.clone()))
            .chain(
                room.scripted_trainer_battles
                    .iter()
                    .map(|b| (b.source_script.clone(), b.request.trainer_id.clone())),
            )
            .collect();
        let mut edits = Vec::new();
        let mut pupils_seen = 0;
        for actor in &mut room.objects {
            let selected = scripts
                .get(&actor.script)
                .and_then(|id| bindings.get(id))
                .or_else(|| {
                    actor
                        .object_identifier
                        .as_ref()
                        .and_then(|id| bindings.get(id))
                });
            let sprite = if let Some(binding) = selected {
                binding.sprite()
            } else if matches!(
                actor.sprite.as_str(),
                "SPRITE_SCHOOLBOY"
                    | "SPRITE_MN_PORTRAIT_SCHOOLBOY"
                    | "SPRITE_MN_RESIDENT_SCHOOLBOY"
            ) {
                // The same pupil palette can be used for neighborhood talk-only
                // sprites without accidentally making them battle opponents.
                let wardrobe = pupils[pupils_seen % pupils.len()];
                pupils_seen += 1;
                format!("SPRITE_{}", wardrobe.id.to_ascii_uppercase())
            } else {
                continue;
            };
            edits.push((actor.script.clone(), actor.x, actor.y, sprite.clone()));
            actor.sprite = sprite;
            actor.sprite_has_facings = true;
        }
        let affected = scripts
            .values()
            .any(|id| bindings.get(id).is_some_and(|b| b.old_class != b.class))
            || room.script_runtime_commands.iter().any(|command| {
                class_operand(&command.command)
                    .and_then(|at| command.args.get(at + 1))
                    .and_then(|id| bindings.get(id))
                    .is_some_and(|b| b.old_class != b.class)
            });
        if affected {
            for request in room.trainer_scripts.values_mut().chain(
                room.scripted_trainer_battles
                    .iter_mut()
                    .map(|battle| &mut battle.request),
            ) {
                if let Some(binding) = bindings.get(&request.trainer_id)
                    && request.trainer_class == binding.old_class
                {
                    request.trainer_class.clone_from(&binding.class);
                }
            }
            for (label, body) in room.scripts.iter_mut() {
                if rewrite_source(body, bindings) {
                    data.map_scripts.insert(label.clone(), body.clone());
                }
            }
            for command in &mut room.script_runtime_commands {
                battle_operands(&command.command, &mut command.args, bindings);
            }
        }
        if edits.is_empty() {
            continue;
        }
        let label = room.attributes.map_events_label.clone();
        for (script, x, y, sprite) in &edits {
            let (xs, ys) = (x.to_string(), y.to_string());
            for row in &mut room.map_event_section_commands {
                if row.command == "object_event"
                    && row.args.len() > 11
                    && row.args[0] == xs
                    && row.args[1] == ys
                    && row.args[11] == *script
                {
                    row.args[2].clone_from(sprite);
                }
            }
            if let Some(label) = &label {
                if let Some(body) = room.scripts.get_mut(label) {
                    update_event_source(body, script, *x, *y, sprite);
                }
                if let Some(body) = data.map_scripts.get_mut(label) {
                    update_event_source(body, script, *x, *y, sprite);
                }
            }
        }
        data.npcs
            .insert(room.id.clone(), serde_json::to_value(&room.objects)?);
    }
    // Rematch source labels can be mirrored outside the map module. Keep
    // every source operand consistent with its typed request and catalog.
    for body in data.map_scripts.values_mut() {
        rewrite_source(body, bindings);
    }
    if let Some(global) = &mut data.global_scripts {
        for body in global.scripts.values_mut() {
            rewrite_source(body, bindings);
        }
        for command in &mut global.script_runtime_commands {
            battle_operands(&command.command, &mut command.args, bindings);
        }
    }
    Ok(())
}

impl GameDataSet {
    /// Apply the Northstar road wardrobe after all ordinary field-trainer and
    /// story overlays are installed, using exactly the same data in play and Guide.
    /// A modified trainer class is left alone rather than overwriting a custom pack.
    /// Returns an error for malformed art or assignments; no new battle is created.
    pub fn materialize_trainer_variety(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        let mut wardrobe: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(RESEARCHER_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(OCCUPATION_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(CYCLIST_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(LOCAL_DISTINCT_WARDROBES)?);
        let assignments: Vec<Assignment> = serde_json::from_str(ASSIGNMENTS)?;
        let art: BTreeMap<_, _> = wardrobe.iter().map(|w| (w.id.as_str(), w)).collect();
        ensure!(art.len() == wardrobe.len(), "duplicate wardrobe");
        let pupils: Vec<_> = wardrobe.iter().filter(|w| w.title == "SCHOOLBOY").collect();
        ensure!(
            pupils.len() >= 6,
            "insufficient schoolboy palette diversity"
        );
        let mut bindings = BTreeMap::new();
        let mut used: BTreeSet<&str> = pupils.iter().map(|w| w.id.as_str()).collect();
        used.extend(
            wardrobe
                .iter()
                .filter(|w| w.id.starts_with("mn_var_ice_angler"))
                .map(|w| w.id.as_str()),
        );
        for row in assignments {
            let Some(trainer) = self.trainers.get(&row.id) else {
                continue;
            };
            if trainer.trainer_class != row.previous_class
                || crystal_core::battle::double_trainers::is_double_trainer(
                    &trainer.trainer_class,
                    &row.id,
                )
            {
                continue;
            }
            let selected = art.get(row.wardrobe.as_str()).context("road wardrobe")?;
            ensure!(
                selected.visual_only.is_none(),
                "road assignment requires a role"
            );
            let class = selected.id.to_ascii_uppercase();
            used.insert(selected.id.as_str());
            ensure!(
                bindings
                    .insert(
                        row.id,
                        Binding {
                            old_class: row.previous_class,
                            class,
                            wardrobe: selected.id.clone()
                        }
                    )
                    .is_none(),
                "duplicate assignment"
            );
        }
        // The schoolchildren retain their real Schoolboy class, battle labels,
        // individual teams and events. Cycle through six authored identities in
        // stable trainer-ID order, rather than selecting at random or at render time.
        let mut alternatives: BTreeMap<&str, Vec<&Wardrobe>> = BTreeMap::new();
        for w in &wardrobe {
            if let Some(class) = &w.visual_only
                && !locally_scoped_wardrobe(&w.id)
            {
                alternatives.entry(class).or_default().push(w);
            }
        }
        let mut cursor = BTreeMap::new();
        for (id, trainer) in &self.trainers.trainers {
            if !id.starts_with("MN_") || bindings.contains_key(id) {
                continue;
            }
            let class = trainer.trainer_class.as_str();
            if id.starts_with("MN_EXTRA_MPLS_CYCLE_") {
                let current = portraits.resolve(id, class);
                if let Some(stem) = cyclist_wardrobe(id, class, &current) {
                    let selected = art.get(stem).context("city cyclist appearance")?;
                    ensure!(selected.visual_only.as_deref() == Some(class), "cyclist class");
                    used.insert(stem);
                    bindings.insert(id.clone(), Binding {
                        old_class: class.into(), class: class.into(), wardrobe: stem.into(),
                    });
                }
                continue;
            }
            let current = portraits.resolve(id, class);
            if let Some(stem) = local_distinct_wardrobe(id, class, &current) {
                // Preserve the prior global wardrobe round-robin cursor for
                // Sol. No later Cooltrainer receives a new skin by accident.
                let normal = crate::trainer_class_portrait(class);
                if alternatives.contains_key(class)
                    && (current == normal || current == format!("mn_portrait_{normal}"))
                {
                    *cursor.entry(class).or_insert(0_usize) += 1;
                }
                let selected = art.get(stem).context("local trainer appearance")?;
                ensure!(selected.visual_only.as_deref() == Some(class), "local trainer class");
                used.insert(stem);
                bindings.insert(id.clone(), Binding {
                    old_class: class.into(), class: class.into(), wardrobe: stem.into(),
                });
                continue;
            }
            if matches!(id.as_str(),
                "MN_FAIR_EXHIBITOR_06_TRAINER" | "MN_FAIR_EXHIBITOR_12_TRAINER" |
                "MN_PARK_RIVER_WARDEN_NOAH" | "MN_R13_T11")
            {
                // A class/portrait mismatch is a custom or different edition:
                // do not drop into a generic class wardrobe for that identity.
                continue;
            }
            // New authored regional roles (such as winter-only anglers) already
            // have their actual class in the trainer catalog. Bind their portrait
            // and field presentation without rewriting their battle class.
            if let Some(selected) = wardrobe
                .iter()
                .find(|w| w.visual_only.is_none() && w.id.eq_ignore_ascii_case(class))
                .or_else(|| {
                    // The original Camp Cook class remains valid in legacy map
                    // scripts and saves; only share its final color art bank.
                    (class == "MN_CAMP_COOK")
                        .then(|| art.get("mn_var_camp_cook").copied())
                        .flatten()
                })
            {
                used.insert(selected.id.as_str());
                bindings.insert(
                    id.clone(),
                    Binding {
                        old_class: class.into(),
                        class: class.into(),
                        wardrobe: selected.id.clone(),
                    },
                );
                continue;
            }
            let Some(looks) = alternatives.get(class) else {
                continue;
            };
            // Do not replace named story portraits, Minneapolis cycle tourists,
            // or authored individual looks with an ordinary trainer wardrobe.
            let normal = crate::trainer_class_portrait(class);
            let current = portraits.resolve(id, class);
            if current != normal && current != format!("mn_portrait_{normal}") {
                continue;
            }
            let index = cursor.entry(class).or_insert(0_usize);
            let selected = if class == "SCHOOLBOY" {
                looks.get(*index % looks.len()).copied()
            } else {
                // Preserve the accepted original bank in the rotation, while
                // giving adjacent ordinary roles visibly distinct palettes.
                looks.get(*index % (looks.len() + 1)).copied()
            };
            *index += 1;
            if let Some(selected) = selected {
                used.insert(selected.id.as_str());
                bindings.insert(
                    id.clone(),
                    Binding {
                        old_class: class.into(),
                        class: class.into(),
                        wardrobe: selected.id.clone(),
                    },
                );
            }
        }
        for stem in researcher_wardrobe(&mut bindings) {
            ensure!(art.get(stem).is_some_and(|w| w.visual_only.as_deref() == Some("MN_VAR_FOSSIL_RESEARCHER")), "missing exact researcher wardrobe {stem}");
            used.insert(stem);
        }
        for stem in occupation_wardrobe(&mut bindings) {
            ensure!(art.get(stem).is_some_and(|w|w.visual_only.is_some()),"missing occupation wardrobe {stem}");
            used.insert(stem);
        }
        // Publish both native four-ink banks and the matching color PNG companions
        // from authoring grids. The field and battle renderers and Guide all use
        // the exact same immutable files. No direct Crystal assets are copied.
        for stem in used {
            let w = art[stem];
            let mut native =
                minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            let color = cast_pixels::portrait(stem, &serde_json::to_vec(&w.portrait)?)?;
            let field = cast_pixels::field(stem, &serde_json::to_vec(&w.field)?)?;
            native.insert(
                format!("gfx/trainers/{stem}.color.png"),
                crate::minnesota_pokemon_pixel_art::png_rgba(56, 56, &color)?,
            );
            native.insert(
                format!("gfx/sprites/{stem}.color.png"),
                crate::minnesota_pokemon_pixel_art::png_rgba(16, 96, &field)?,
            );
            for (path, bytes) in native {
                if let Some(previous) = files.get(&path) {
                    if previous == &bytes {
                        continue;
                    }
                    ensure!(path == format!("gfx/trainers/{stem}.color.png"), "preserve custom art {path}");
                    let mut image = image::load_from_memory(previous)?.into_rgba8();
                    ensure!(
                        image.dimensions() == (56, 56)
                            && crate::trainer_portraits::refresh(stem, &mut image, None)
                            && image.as_raw().as_slice() == color.as_flattened(),
                        "preserve custom art {path}"
                    );
                }
                files.insert(path, bytes);
            }
            self.sprite_palette_defaults
                .entry(format!("SPRITE_{}", stem.to_ascii_uppercase()))
                .or_insert(0);
            if w.visual_only.is_none() {
                let name = self
                    .trainer_class_names
                    .entry(stem.to_ascii_uppercase())
                    .or_insert_with(|| w.title.clone());
                ensure!(name.as_str() == w.title, "preserve custom trainer class");
            }
        }
        for (id, binding) in &bindings {
            let trainer = self
                .trainers
                .trainers
                .get_mut(id)
                .context("regional trainer")?;
            trainer.trainer_class.clone_from(&binding.class);
            portraits.trainers.insert(
                id.clone(),
                TrainerPortraitOverride {
                    trainer_class: binding.class.clone(),
                    portrait: binding.wardrobe.clone(),
                },
            );
        }
        for contact in self.phone_contacts.0.values_mut() {
            if let Some(binding) = contact
                .trainer_label
                .as_ref()
                .and_then(|id| bindings.get(id))
                && contact.trainer_class.as_deref() == Some(binding.old_class.as_str())
            {
                contact.trainer_class = Some(binding.class.clone());
            }
        }
        rebind_maps(self, &bindings, &pupils)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn trainer_variety_authoring_matches_wardrobes() -> Result<()> {
        let mut wardrobe: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(RESEARCHER_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(OCCUPATION_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(CYCLIST_WARDROBES)?);
        wardrobe.extend(serde_json::from_str::<Vec<Wardrobe>>(LOCAL_DISTINCT_WARDROBES)?);
        let assignments: Vec<Assignment> = serde_json::from_str(ASSIGNMENTS)?;
        let art: BTreeMap<_, _> = wardrobe.iter().map(|w| (w.id.as_str(), w)).collect();
        assert_eq!(art.len(), 73);
        assert_eq!(
            wardrobe.iter().filter(|w| w.visual_only.is_none()).count(),
            32
        );
        assert_eq!(
            wardrobe
                .iter()
                .filter(|w| w.visual_only.as_deref() == Some("SCHOOLBOY"))
                .count(),
            6
        );
        let mut ids = BTreeSet::new();
        let mut roads = BTreeSet::new();
        for row in &assignments {
            assert!(ids.insert(&row.id));
            assert!(art[row.wardrobe.as_str()].visual_only.is_none());
            assert!(!crystal_core::battle::double_trainers::is_double_trainer(
                &row.previous_class,
                &row.id
            ));
            if let Some(number) = row
                .id
                .strip_prefix("MN_R")
                .and_then(|id| id.split_once("_T"))
            {
                roads.insert(number.0.parse::<u8>()?);
            }
        }
        assert_eq!(roads, (1_u8..=20).collect::<BTreeSet<_>>());
        assert_eq!(assignments.len(), 118);
        for w in wardrobe {
            let stem = &w.id;
            let native =
                minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            assert!(native.contains_key(&format!("gfx/trainers/{stem}.color.png")));
            assert!(native.contains_key(&format!("gfx/sprites/{stem}.color.png")));
            let portrait = cast_pixels::portrait(stem, &serde_json::to_vec(&w.portrait)?)?;
            let field = cast_pixels::field(stem, &serde_json::to_vec(&w.field)?)?;
            assert_eq!(portrait.len(), 56 * 56);
            assert_eq!(field.len(), 16 * 96);
        }
        Ok(())
    }

    #[test]
    fn ranger_field_banks_have_full_animated_chibi_faces_and_matching_native_fallbacks() -> Result<()> {
        let mut art:Vec<Wardrobe>=serde_json::from_str(WARDROBES)?;
        art.extend(serde_json::from_str::<Vec<Wardrobe>>(OCCUPATION_WARDROBES)?);
        let ids=["mn_var_field_ranger","mn_var_field_ranger_wardrobe_beck","mn_var_wildlife_ranger",
            "mn_var_park_ranger","mn_var_backcountry_guide","mn_var_river_warden"];
        let mut seen=BTreeSet::new();
        for id in ids {
            let w=art.iter().find(|w|w.id==id).unwrap();
            let field=cast_pixels::field(id,&serde_json::to_vec(&w.field)?)?;
            let native=minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            assert!(native.contains_key(&format!("gfx/sprites/{id}.color.png")));
            for (pose,tile) in field.as_chunks::<256>().0.iter().enumerate() {
                assert!(seen.insert(*tile),"{id} reused field pose");
                assert!(tile[240..].iter().any(|p|p[3]!=0),"{id} floating");
                // Actual authored opaque masks are identical in 15-ink field
                // and native four-ink fallback. Neither miniature replaces
                // the rich 56px portrait.
                let fallback=w.native["overworld_frames"][pose]["rows"].as_array().unwrap()
                    .iter().flat_map(|r|r.as_str().unwrap().bytes()).map(|c|c!=b'.').collect::<Vec<_>>();
                assert_eq!(tile.iter().map(|p|p[3]!=0).collect::<Vec<_>>(),fallback);
            }
            let head=&field[7*16..8*16];
            assert_eq!(head[5],[255,250,250,255]);
            assert_eq!(head[10],[255,250,250,255]);
            assert_eq!(head[6],[19,14,43,255]);
            assert_eq!(head[9],[19,14,43,255]);
            let forehead=&field[5*16..6*16];
            assert!(forehead.iter().filter(|p|p[3]!=0).count()>=10);
        }
        assert_eq!(seen.len(),36);
        Ok(())
    }

    #[test]
    fn field_ranger_and_industrial_adults_fill_native_player_scale_without_extra_hat_width() -> Result<()> {
        let mut art: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        art.extend(serde_json::from_str::<Vec<Wardrobe>>(OCCUPATION_WARDROBES)?);
        let mut seen = BTreeSet::new();
        for (id, sole) in [
            ("mn_var_field_ranger",8), ("mn_var_park_ranger",8),
            ("mn_var_wildlife_ranger",8), ("mn_var_miner",10),
            ("mn_var_miner_wardrobe_meg",10), ("mn_var_ore_surveyor",10),
            ("mn_var_quarry_worker",10), ("mn_var_tunnel_engineer",10),
            ("mn_var_harbor_mechanic",10),
        ] {
            let w = art.iter().find(|w| w.id == id).unwrap();
            let field = cast_pixels::field(id, &serde_json::to_vec(&w.field)?)?;
            let frames = field.as_chunks::<256>().0;
            assert_eq!(frames.len(),6);
            let native = minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            assert!(native.contains_key(&format!("gfx/sprites/{id}.color.png")));
            for (pose, tile) in frames.iter().enumerate() {
                assert!(seen.insert(*tile), "{id} reused a pose");
                let fallback = w.native["overworld_frames"][pose]["rows"].as_array().unwrap()
                    .iter().flat_map(|r| r.as_str().unwrap().bytes()).map(|c| c!=b'.').collect::<Vec<_>>();
                assert_eq!(tile.iter().map(|p| p[3]!=0).collect::<Vec<_>>(),fallback);
                assert!(tile[240..].iter().any(|p| p[3]!=0));
            }
            let front = &frames[0];
            let width = |row:usize| front[row*16..(row+1)*16].iter().filter(|p| p[3]!=0).count();
            // The matching real native player has head rows 5–8 of
            // 15/14/15/13. Measure face anatomy, not hats or carried tools.
            for row in 5..=7 { assert_eq!(width(row),14,"{id} narrow face at {row}"); }
            assert!(width(8)>=12 && width(8)<=14);
            for row in 10..=12 { assert!(width(row)>=12 && width(row)<=14,"{id} body at {row}"); }
            assert_eq!(width(15),sole);
            assert_eq!(front[15*16+7][3],0);
            assert_eq!(front[15*16+8][3],0);
            for (idle, step) in [(0,3),(1,4),(2,5)] {
                assert_ne!(&frames[idle][13*16..],&frames[step][13*16..],"{id} missing step footfall");
            }
        }
        assert_eq!(seen.len(),54);
        Ok(())
    }

    #[test]
    fn brook_and_role_field_banks_keep_native_body_stride_and_portrait_size() -> Result<()> {
        let art: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        let mut distinct = BTreeSet::new();
        for (id, role) in [
            ("mn_var_youngster_cedar", Some("YOUNGSTER")),
            ("mn_var_cooltrainer_f_lake", Some("COOLTRAINERF")),
            ("mn_var_forager", None),
            ("mn_var_botanist", None),
            ("mn_var_weather_watcher", None),
            ("mn_var_camp_cook", None),
        ] {
            let w = art.iter().find(|w| w.id == id).unwrap();
            assert_eq!(w.visual_only.as_deref(), role);
            let field = cast_pixels::field(id, &serde_json::to_vec(&w.field)?)?;
            let portrait = cast_pixels::portrait(id, &serde_json::to_vec(&w.portrait)?)?;
            let native = minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            assert_eq!(portrait.len(), 56 * 56);
            assert!(native.contains_key(&format!("gfx/sprites/{id}.2bpp")));
            let frames = field.as_chunks::<256>().0;
            assert_eq!(frames.len(), 6);
            for (pose, tile) in frames.iter().enumerate() {
                assert!(distinct.insert(*tile), "{id} reused a field pose");
                let fallback = w.native["overworld_frames"][pose]["rows"].as_array().unwrap()
                    .iter().flat_map(|r| r.as_str().unwrap().bytes()).map(|c| c != b'.').collect::<Vec<_>>();
                assert_eq!(tile.iter().map(|p| p[3] != 0).collect::<Vec<_>>(), fallback);
                assert!(tile[240..].iter().any(|p| p[3] == 255), "{id} floating");
                assert!(tile.chunks_exact(16).all(|row| row.iter().any(|px| px[3] == 0)), "{id} full-width frame");
            }
            for (idle, step) in [(0, 3), (1, 4), (2, 5)] {
                assert_ne!(&frames[idle][13*16..], &frames[step][13*16..], "{id} no separate footfall");
            }
        }
        assert_eq!(distinct.len(), 36);
        Ok(())
    }
    #[test]
    fn crystal_side_stride_uses_overlapped_stance_bob_and_two_grounded_feet() -> Result<()> {
        let mut art: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        art.extend(serde_json::from_str::<Vec<Wardrobe>>(RESEARCHER_WARDROBES)?);
        let ids = [
            "mn_var_youngster_cedar", "mn_var_cooltrainer_f_lake", "mn_var_forager",
            "mn_var_botanist", "mn_var_weather_watcher", "mn_var_camp_cook",
            "mn_var_fossil_researcher_silver", "mn_var_fossil_researcher_copper",
            "mn_var_beekeeper", "mn_var_photographer", "mn_var_canoe_guide",
            "mn_var_fossil_researcher", "mn_var_night_naturalist",
            "mn_var_orchard_keeper", "mn_var_rice_harvester",
        ];
        let sole_runs = |row: &[[u8; 4]]| -> Vec<(usize, usize)> {
            let mut runs = Vec::new();
            let mut start = None;
            for x in 0..=row.len() {
                if x < row.len() && row[x][3] != 0 {
                    if start.is_none() { start = Some(x); }
                } else if let Some(begin) = start.take() {
                    runs.push((begin, x - 1));
                }
            }
            runs
        };
        for id in ids {
            let w = art.iter().find(|w| w.id == id).unwrap();
            let field = cast_pixels::field(id, &serde_json::to_vec(&w.field)?)?;
            let frames = field.as_chunks::<256>().0;
            let (idle, stride) = (&frames[2], &frames[5]);
            // OG side walking lowers the face/torso one pixel without
            // changing the hat or character's directional identity. The
            // overlapping idle sole becomes two separate grounded feet.
            assert!(stride[..16].iter().all(|px| px[3] == 0), "{id} absent bob");
            assert_eq!(&stride[16..12*16], &idle[..11*16], "{id} distorted head/body");
            let planted = sole_runs(&idle[240..]);
            let walking = sole_runs(&stride[240..]);
            assert_eq!(planted.len(), 1, "{id} split idle legs");
            assert!((4..=7).contains(&(planted[0].1 - planted[0].0 + 1)));
            assert_eq!(walking.len(), 2, "{id} missing leading or trailing sole");
            assert!(walking.iter().all(|&(a,b)| (3..=5).contains(&(b-a+1))));
            assert!(walking[1].0 > walking[0].1 + 1 && walking[1].1 - walking[0].0 < 11);
            for (pose, tile) in [(2, idle), (5, stride)] {
                let fallback = w.native["overworld_frames"][pose]["rows"].as_array().unwrap()
                    .iter().flat_map(|r| r.as_str().unwrap().bytes()).map(|c| c != b'.').collect::<Vec<_>>();
                assert_eq!(tile.iter().map(|p| p[3] != 0).collect::<Vec<_>>(), fallback);
                // At least one pixel of every sole touches the knee row.
                for (a,b) in sole_runs(&tile[240..]) {
                    assert!(tile[224+a..=224+b].iter().any(|p| p[3] != 0), "{id} detached sole");
                }
            }
        }
        Ok(())
    }
    #[test]
    fn researcher_variants_keep_their_canonical_class_and_distinct_pixel_ownership() -> Result<()> {
        let variants: Vec<Wardrobe> = serde_json::from_str(RESEARCHER_WARDROBES)?;
        let base: Vec<Wardrobe> = serde_json::from_str(WARDROBES)?;
        let original = base.iter().find(|w| w.id == "mn_var_fossil_researcher").unwrap();
        let mut portraits = BTreeSet::new();
        let mut fields = BTreeSet::new();
        for w in std::iter::once(original).chain(&variants) {
            let pixels = cast_pixels::portrait(&w.id, &serde_json::to_vec(&w.portrait)?)?;
            let walking = cast_pixels::field(&w.id, &serde_json::to_vec(&w.field)?)?;
            // Real authored shapes, not only a palette swap.
            assert!(portraits.insert(pixels.iter().map(|p| p[3]).collect::<Vec<_>>()));
            assert!(fields.insert(walking.iter().map(|p| p[3]).collect::<Vec<_>>()));
            assert!(crate::trainer_talking::focus(&w.id).is_some());
            let native = minnesota_native_npc::compile_with_alpha(&serde_json::to_string(&w.native)?)?;
            assert!(native.contains_key(&format!("gfx/sprites/{}.color.png", w.id)));
            assert!(native.contains_key(&format!("gfx/trainers/{}.color.png", w.id)));
        }
        assert_eq!(portraits.len(), 3);
        assert_eq!(fields.len(), 3);
        let assignments: Vec<Assignment> = serde_json::from_str(ASSIGNMENTS)?;
        let mut bindings: BTreeMap<_, _> = assignments.into_iter()
            .filter(|a| a.wardrobe == "mn_var_fossil_researcher")
            .map(|a| (a.id, Binding { old_class:a.previous_class, class:"MN_VAR_FOSSIL_RESEARCHER".into(), wardrobe:a.wardrobe }))
            .collect();
        assert_eq!(bindings.len(), 6);
        let selected = researcher_wardrobe(&mut bindings);
        assert_eq!(selected.len(), 4);
        for (id, b) in &bindings {
            assert_eq!(b.class, "MN_VAR_FOSSIL_RESEARCHER");
            let expected = RESEARCHER_IDENTITIES.iter().find(|(key,_)| *key == id.as_str()).map(|(_,v)| *v).unwrap_or("mn_var_fossil_researcher");
            assert_eq!(b.wardrobe, expected);
            let mut program = json!([{"command":"loadtrainer","args":[b.old_class,id]}]);
            assert!(rewrite_source(&mut program, &bindings));
            assert_eq!(program[0]["args"][0], "MN_VAR_FOSSIL_RESEARCHER");
            assert_eq!(program[0]["args"][1], id.as_str());
        }
        Ok(())
    }

    #[test]
    fn occupational_variants_keep_original_class_and_model_source() -> Result<()> {
        let new:Vec<Wardrobe>=serde_json::from_str(OCCUPATION_WARDROBES)?;
        let mut bindings=BTreeMap::from([
            ("MN_R09_T03".into(),Binding{old_class:"HIKER".into(),class:"MN_VAR_MINER".into(),wardrobe:"mn_var_miner".into()}),
            ("MN_R16_T07".into(),Binding{old_class:"RANGER".into(),class:"MN_VAR_FIELD_RANGER".into(),wardrobe:"mn_var_field_ranger".into()}),
        ]);
        assert_eq!(occupation_wardrobe(&mut bindings).len(),2);
        for binding in bindings.values() {
            let exact=new.iter().find(|w|w.id==binding.wardrobe).unwrap();
            assert_eq!(exact.visual_only.as_deref(),Some(binding.class.as_str()));
        }
        Ok(())
    }

    #[test]
    fn city_cyclists_keep_exact_classes_and_custom_art() -> Result<()> {
        let variants: Vec<Wardrobe> = serde_json::from_str(CYCLIST_WARDROBES)?;
        let mut used = BTreeMap::<&str, usize>::new();
        for n in 1..=18 {
            let id = format!("MN_EXTRA_MPLS_CYCLE_{n:02}");
            let (class, rider) = if n % 2 == 1 { ("CAMPER", "mn_city_cyclist_m") } else { ("PICNICKER", "mn_city_cyclist_f") };
            assert_eq!(cyclist_wardrobe(&id, class, "custom_art"), None);
            if let Some(stem) = cyclist_wardrobe(&id, class, rider) {
                assert!(variants.iter().any(|w| w.id == stem && w.visual_only.as_deref() == Some(class)));
                *used.entry(stem).or_default() += 1;
                assert!(crate::trainer_talking::focus(stem).is_some());
            }
        }
        assert_eq!(used.len(), 4);
        assert!(used.values().all(|&n| n == 3));
        Ok(())
    }

    #[test]
    fn nearest_trainer_pairs_use_four_exact_visual_only_identities() -> Result<()> {
        let art: Vec<Wardrobe> = serde_json::from_str(LOCAL_DISTINCT_WARDROBES)?;
        let mut matched = BTreeSet::new();
        for (id, class, current, neighbor) in [
            ("MN_FAIR_EXHIBITOR_06_TRAINER","GENTLEMAN","mn_portrait_gentleman","MN_FAIR_PICNIC_TRAINER"),
            ("MN_FAIR_EXHIBITOR_12_TRAINER","POKEFANM","mn_portrait_pokefan_m","MN_FAIR_SHOW_TRAINER"),
            ("MN_PARK_RIVER_WARDEN_NOAH","MN_VAR_RIVER_WARDEN","mn_var_river_warden","MN_R20_T13"),
            ("MN_R13_T11","COOLTRAINERF","mn_portrait_cooltrainer_f","MN_R13_T01"),
        ] {
            let stem = local_distinct_wardrobe(id,class,current).unwrap();
            assert!(locally_scoped_wardrobe(stem) && matched.insert(stem));
            assert!(art.iter().any(|w| w.id == stem && w.visual_only.as_deref() == Some(class)));
            assert_eq!(local_distinct_wardrobe(neighbor,class,current), None);
            assert_eq!(local_distinct_wardrobe(id,class,"custom"), None);
            assert_eq!(local_distinct_wardrobe(id,"OFFICER",current), None);
            assert!(crate::trainer_talking::focus(stem).is_some());
        }
        assert_eq!(matched.len(), 4);
        Ok(())
    }

    #[test]
    fn trainer_variety_rewrites_only_exact_battle_operands() {
        let bindings = BTreeMap::from([(
            "MN_R03_T05".into(),
            Binding {
                class: "MN_VAR_ROCKHOUND".into(),
                old_class: "CAMPER".into(),
                wardrobe: "mn_var_rockhound".into(),
            },
        )]);
        let mut programs = json!([
            {"command":"loadtrainer","args":["CAMPER","MN_R03_T05"]},
            {"command":"gettrainername","args":["STRING_BUFFER_1","CAMPER","MN_R03_T05"]},
            {"command":"loadtrainer","args":["CAMPER","MN_R03_T04"]}
        ]);
        assert!(rewrite_source(&mut programs, &bindings));
        assert_eq!(programs[0]["args"][0], "MN_VAR_ROCKHOUND");
        assert_eq!(programs[1]["args"][1], "MN_VAR_ROCKHOUND");
        assert_eq!(programs[2]["args"][0], "CAMPER");
        assert!(!rewrite_source(&mut programs, &bindings));
    }
}
