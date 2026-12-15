//! The water returns to the places described by the dockhand, the island
//! painter, the canoe racer and the skipper's child.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_town_geometry as geometry;
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_current;
use crate::northstar_lair_authoring as events;
use crate::{CompiledGamePack, MapModule};

pub(super) const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

pub(super) struct Shore {
    pub(super) map: &'static str,
    // Top-left walking coordinate and restored water block.
    pub(super) banks: &'static [(u16, u16, u16)],
    pub(super) visitors: &'static [(&'static str, [u16; 2])],
}

pub(super) const SHORES: &[Shore] = &[
    Shore {
        map: "MnDuluth",
        banks: &[
            (26, 70, 0x54),
            (28, 66, 0x54),
            (78, 54, 0x54),
            (80, 54, 0x76),
            (82, 54, 0x76),
            (84, 54, 0x76),
            (86, 54, 0x76),
        ],
        visitors: &[("LAKERNAUT", [26, 71]), ("LOOBIT", [78, 55])],
    },
    Shore {
        map: "MnStCloud",
        banks: &[(16, 22, 0x79), (18, 22, 0x35), (20, 22, 0x59)],
        visitors: &[("BIRCHIT", [21, 23])],
    },
    Shore {
        map: "MnGrandMarais",
        banks: &[(10, 18, 0x54), (34, 30, 0x54)],
        visitors: &[("YODELOON", [10, 18])],
    },
];

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for shore in SHORES {
        let mut town = pack.data.maps.get(shore.map).context(shore.map)?.clone();
        northstar_current::dialogue(&mut town, pages)?;
        let level = format!("{}Inlet", shore.map);
        let end = format!("{level}End");
        let mut rise = vec![
            command("checkevent", &[RESTORED]),
            command("iffalse", &[&end]),
        ];
        for &(x, y, block) in shore.banks {
            // Expand only over formerly solid ground, preserving both canoe
            // positions and land positions from saves made before the update.
            let offset =
                usize::from(y / 2) * usize::from(town.attributes.width) + usize::from(x / 2);
            ensure!(
                x % 2 == 0 && y % 2 == 0 && matches!(town.blocks.get(offset), Some(5 | 10)),
                "occupied shore in {} at {x},{y}",
                town.id
            );
            for (id, expected) in [
                (town.blocks[offset], "WALL"),
                (block, "WATER"),
                (0x0a, "WALL"),
            ] {
                town.blocks[offset] = id;
                for at in [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]] {
                    ensure!(
                        geometry::kind(pack, &town, at)? == expected,
                        "shore collision in {} at {at:?}",
                        town.id
                    );
                }
            }
            rise.push(command(
                "changeblock",
                &[&x.to_string(), &y.to_string(), &block.to_string()],
            ));
        }
        rise.push(command("endcallback", &[]));
        northstar_current::put(&mut town, &level, rise)?;
        northstar_current::put(&mut town, &end, vec![command("endcallback", &[])])?;
        events::callback(&mut town, "MAPCALLBACK_TILES", &level);
        visitors(pack, &mut town, shore)?;
        if shore.map == "MnGrandMarais" {
            let label = "MnBeaconHomeHorn";
            northstar_current::script(&mut town, "MnGrandMaraisHarborChild")?.splice(
                0..0,
                [
                    command("checkevent", &[RESTORED]),
                    command("iftrue", &[label]),
                ],
            );
            northstar_current::put(
                &mut town,
                label,
                vec![command("jumptextfaceplayer", &["MnBeaconHomeHornText"])],
            )?;
        }
        pack.data.maps.insert(town.id.clone(), town);
    }
    Ok(())
}

fn visitors(pack: &CompiledGamePack, town: &mut MapModule, shore: &Shore) -> Result<()> {
    let group = format!("{}ReturnFlock", town.id);
    let low = format!("{group}Low");
    let mut show = vec![
        command("checkevent", &[RESTORED]),
        command("iffalse", &[&low]),
    ];
    let mut hide = Vec::new();
    for &(species, at) in shore.visitors {
        let id = format!("MN_BEACON_{species}");
        let art = format!(
            "gfx/pokemon/{}/overworld.2bpp",
            species.to_ascii_lowercase()
        );
        ensure!(
            pack.data.pokemon.contains_key(species)
                && pack.runtime_files.contains_key(&art)
                && geometry::kind(pack, town, at)? == "WALL"
                && shore
                    .banks
                    .iter()
                    .any(|&(x, y, _)| [at[0] & !1, at[1] & !1] == [x, y]),
            "missing {species} or unsafe bank at {at:?}"
        );
        events::actor(pack, town, &id, &format!("SPRITE_{species}"), at)?;
        northstar_current::put(
            town,
            &id,
            vec![
                command("cry", &[species]),
                command("jumptext", &[&format!("{id}Text")]),
            ],
        )?;
        show.push(command("appear", &[&id]));
        hide.push(command("disappear", &[&id]));
    }
    show.push(command("endcallback", &[]));
    hide.push(command("endcallback", &[]));
    northstar_current::put(town, &group, show)?;
    northstar_current::put(town, &low, hide)?;
    for phase in ["MAPCALLBACK_OBJECTS", "MAPCALLBACK_SPRITES"] {
        events::callback(town, phase, &group);
    }
    Ok(())
}
