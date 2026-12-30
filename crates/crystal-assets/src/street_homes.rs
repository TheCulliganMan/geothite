//! Shared one-storey homes. Keep the cached map, exterior warp section,
//! split map tables and the Gear landmark in sync on every installation.
use super::town_neighbors::hours;
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use serde_json::{Value, json};

pub(super) struct Layout {
    pub template: &'static str,
    pub blocks: &'static [u16],
    pub resident: (u16, u16),
    pub facing: &'static str,
}

pub(super) type Neighbor = (&'static str, &'static str, (u16, u16), &'static str);

pub(super) struct Home<'a> {
    pub name: String,
    pub constant: &'static str,
    pub script: &'static str,
    pub sprite: &'static str,
    pub layout: Layout,
    pub guest: Option<Neighbor>,
    pub exhibits: &'a [(u16, u16, &'static str)],
}

pub(crate) fn resident(
    script: &str,
    sprite: &str,
    (x, y): (u16, u16),
    facing: &str,
) -> (ObjectEvent, Value) {
    // The native movement limit is exclusive. Radius two leaves a three-tile walk.
    let (movement, dx, dy) = match facing {
        "LOOK_AROUND" => ("SPRITEMOVEDATA_SPINRANDOM_SLOW".to_owned(), 0, 0),
        "WALK_LEFT_RIGHT" => ("SPRITEMOVEDATA_WALK_LEFT_RIGHT".to_owned(), 2, 0),
        "WALK_UP_DOWN" => ("SPRITEMOVEDATA_WALK_UP_DOWN".to_owned(), 0, 2),
        _ => (format!("SPRITEMOVEDATA_STANDING_{facing}"), 0, 0),
    };
    resident_event(script, sprite, (x, y), movement, (dx, dy))
}

pub(super) fn resident_event(
    script: &str,
    sprite: &str,
    (x, y): (u16, u16),
    movement: String,
    (dx, dy): (u16, u16),
) -> (ObjectEvent, Value) {
    let hours = hours::mask(script);
    let event = command(
        "object_event",
        &[
            &x.to_string(),
            &y.to_string(),
            sprite,
            &movement,
            &dx.to_string(),
            &dy.to_string(),
            "-1",
            &hours.to_string(),
            "0",
            "OBJECTTYPE_SCRIPT",
            "0",
            script,
            "-1",
        ],
    );
    let actor = ObjectEvent {
        sprite: sprite.into(),
        sprite_has_facings: true,
        x,
        y,
        spritemovedata: movement,
        move_range_x: dx,
        move_range_y: dy,
        hram_x: -1,
        hram_y: hours,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: script.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(script.into()),
        sightline_direction_override: None,
    };
    (actor, event)
}

pub(crate) fn warp(x: u16, y: u16, map: &str, target: u16) -> Value {
    command(
        "warp_event",
        &[&x.to_string(), &y.to_string(), map, &target.to_string()],
    )
}

pub(super) fn blocks(values: &[u16]) -> Result<String> {
    let bytes = values
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(crate::encode_base64_bytes(&bytes))
}

impl GameDataSet {
    pub(crate) fn publish_street(&mut self, mut city: MapModule, events: Vec<Value>) -> Result<()> {
        let name = city.id.as_str();
        let events = Value::Array(events);
        let attrs = &city.attributes;
        let label = attrs
            .map_events_label
            .as_deref()
            .context("town event label")?;
        city.map_event_section_commands =
            crate::parse_map_event_section_commands(name, label, &events)?;
        city.events = crate::parse_map_events(name, &events)?;
        city.script_runtime_commands = crate::parse_script_runtime_commands(name, &city.scripts)?;
        city.script_control_commands = crate::parse_script_control_commands(name, &city.scripts)?;
        city.script_text_commands = crate::parse_script_text_commands(name, &city.scripts)?;
        city.script_text_bodies = crate::parse_script_text_bodies(name, &city.scripts)?;
        self.map_blocks.insert(
            attrs.blocks_label.clone().context("town blocks")?,
            blocks(&city.blocks)?,
        );
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            name,
            attrs.map_scripts_label.as_deref().context("town scripts")?,
            label,
            &city,
        )?;
        self.maps.insert(name.into(), city);
        Ok(())
    }

    pub(super) fn install_street_home(
        &mut self,
        city: &MapModule,
        address: Home<'_>,
        sidewalk: u16,
    ) -> Result<()> {
        let town = city
            .attributes
            .map_constant
            .as_deref()
            .context("town constant")?;
        let layout = address.layout;
        let template = &self.maps[layout.template];
        let mut attrs = template.attributes.clone();
        let name = address.name;
        let constant = address.constant;
        let scripts = format!("{name}_MapScripts");
        let events = format!("{name}_MapEvents");
        let bank = format!("{name}_Blocks");
        attrs
            .map_group_constant
            .clone_from(&city.attributes.map_group_constant);
        attrs.location.clone_from(&city.attributes.location);
        attrs.music.clone_from(&city.attributes.music);
        attrs.map_constant = Some(constant.into());
        attrs.blocks_label = Some(bank.clone());
        attrs.map_scripts_label = Some(scripts.clone());
        attrs.map_events_label = Some(events.clone());

        let mut meta = self
            .runtime_map_metadata
            .get(town)
            .context("town group")?
            .clone();
        meta.map_id = self
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|id| id.checked_add(1))
            .context("town group full")?;
        meta.name.clone_from(&name);
        meta.constant = constant.into();
        meta.environment = attrs
            .environment
            .clone()
            .context("town interior environment")?;
        meta.phone_service = attrs.phone_service;
        meta.width = attrs.width;
        meta.height = attrs.height;
        ensure!(
            layout.blocks.len() == usize::from(attrs.width) * usize::from(attrs.height),
            "wrong block count for {name}"
        );
        let [left, right, landing, ..] = template.events.warps.as_slice() else {
            anyhow::bail!("missing double carpet in {}", layout.template);
        };
        let (actor, object) = resident(
            address.script,
            address.sprite,
            layout.resident,
            layout.facing,
        );
        self.map_scripts.insert(
            scripts,
            json!([
                command("def_scene_scripts", &[]),
                command("def_callbacks", &[]),
            ]),
        );
        let mut people = vec![actor];
        let mut commands = vec![
            command("db", &["0", "0"]),
            command("def_warp_events", &[]),
            warp(left.x, left.y, town, sidewalk),
            warp(right.x, right.y, town, sidewalk),
            warp(landing.x, landing.y, constant, 3),
            command("def_coord_events", &[]),
            command("def_bg_events", &[]),
        ];
        for &(x, y, label) in address.exhibits {
            commands.push(command(
                "bg_event",
                &[&x.to_string(), &y.to_string(), "BGEVENT_READ", label],
            ));
        }
        commands.extend([command("def_object_events", &[]), object]);
        if let Some((script, sprite, at, facing)) = address.guest {
            let (person, event) = resident(script, sprite, at, facing);
            people.push(person);
            commands.push(event);
        }
        self.map_scripts.insert(events, Value::Array(commands));
        self.npcs.insert(name.clone(), json!(people));
        self.map_dimensions.insert(
            constant.into(),
            json!({"width": attrs.width, "height": attrs.height}),
        );
        self.runtime_map_metadata.insert(constant.into(), meta);
        self.map_attributes.insert(name.clone(), attrs);
        self.map_blocks.insert(bank, blocks(layout.blocks)?);
        if let Some(landmark) = self
            .pokegear_landmarks
            .map_to_landmark
            .get(&city.id)
            .cloned()
        {
            self.pokegear_landmarks
                .map_to_landmark
                .insert(name.clone(), landmark);
        }
        let room = self.assemble_map_module_from_compiled_payloads(&name)?;
        self.maps.insert(name, room);
        Ok(())
    }
}
