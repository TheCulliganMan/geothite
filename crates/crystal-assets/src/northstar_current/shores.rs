//! The low-water line and Mille Lacs fishing survey.
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{dialogue, places::gift, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{
    CompiledGamePack, MapModule, authored_town_geometry as geometry,
    northstar_lair_authoring as native,
};

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const DERBY: &str = "EVENT_MN_LAKE_DERBY";
const KEY: &str = "EVENT_MN_LAKE_KEYPOUT";
const CRAPPIE: &str = "EVENT_MN_LAKE_CRAPPELLER";
const NIGHT: &str = "EVENT_MN_LAKE_LATCHUSK";
const PRIZE: &str = "EVENT_MN_LAKE_PRIZE";
const RIBBON: &str = "EVENT_MN_LAKE_RIBBON";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for event in [DERBY, KEY, CRAPPIE, NIGHT, PRIZE, RIBBON] {
        native::flag(pack, event)?;
    }
    for (id, banks) in [
        (
            "MnWinona",
            &[(13, 6, 0xcd), (13, 7, 0xca), (13, 8, 0xc7), (13, 9, 0xcd)][..],
        ),
        ("MnDetroitLakes", &[(11, 12, 0x76), (12, 12, 0x55)]),
        (
            "MnBrainerd",
            &[(19, 5, 0x54), (19, 6, 0x58), (20, 5, 0x76), (20, 6, 0x35)],
        ),
        (
            "MnMilleLacs",
            &[(9, 8, 0x54), (9, 9, 0x58), (10, 8, 0x76), (10, 9, 0x35)],
        ),
    ] {
        let mut room = pack.data.maps.get(id).context(id)?.clone();
        dialogue(&mut room, pages)?;
        refill(pack, &mut room, banks)?;
        match id {
            "MnMilleLacs" => derby(pack, &mut room)?,
            "MnBrainerd" => nest(pack, &mut room)?,
            "MnDetroitLakes" => {
                script(&mut room, "MN_DETROIT_DOCK_ANGLER")?.splice(
                    0..0,
                    [
                        c("checkevent", &[RESTORED]),
                        c("iftrue", &["MnDetroitSpring"]),
                    ],
                );
                put(
                    &mut room,
                    "MnDetroitSpring",
                    vec![c("jumptextfaceplayer", &["MnDetroitSpringText"])],
                )?;
            }
            _ => {}
        }
        pack.data.maps.insert(id.into(), room);
    }
    Ok(())
}

// Coordinates are native 2x2 blocks. Never flood a single walking square or
// change the permission of an existing Surf position in a migrated save.
fn refill(pack: &CompiledGamePack, room: &mut MapModule, banks: &[(u16, u16, u16)]) -> Result<()> {
    let level = format!("{}LakeLevel", room.id);
    let end = format!("{level}End");
    let mut refill = vec![c("checkevent", &[RESTORED]), c("iffalse", &[&end])];
    for &(bx, by, wet) in banks {
        let offset = usize::from(by) * usize::from(room.attributes.width) + usize::from(bx);
        let x = bx * 2;
        let y = by * 2;
        let tiles = [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]];
        let old = geometry::kind(pack, room, [x, y])?;
        ensure!(
            matches!(old, "WATER" | "WALL"),
            "{} {bx},{by} {old}",
            room.id
        );
        let dry = if old == "WALL" {
            0x0a
        } else {
            room.blocks[offset]
        };
        for (block, expected) in [(room.blocks[offset], old), (wet, "WATER"), (dry, old)] {
            room.blocks[offset] = block;
            for tile in tiles {
                ensure!(
                    geometry::kind(pack, room, tile)? == expected,
                    "{} {tile:?} expected {expected} in {block:x}",
                    room.id
                );
            }
        }
        refill.push(c(
            "changeblock",
            &[&x.to_string(), &y.to_string(), &wet.to_string()],
        ));
    }
    refill.push(c("endcallback", &[]));
    put(room, &level, refill)?;
    put(room, &end, vec![c("endcallback", &[])])?;
    native::callback(room, "MAPCALLBACK_TILES", &level);
    Ok(())
}

fn nest(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const DUCK: &str = "MN_PIER_TAPDUCK";
    // A small, permanently dry rock beside the inlet, off the dock path.
    let idx = 9 * usize::from(room.attributes.width) + 21;
    ensure!(
        room.blocks[idx] == 5 && geometry::kind(pack, room, [43, 20])? == "FLOOR",
        "nest approach"
    );
    room.blocks[idx] = 0x0a;
    native::actor(pack, room, DUCK, "SPRITE_TAPDUCK", [43, 19])?;
    put(
        room,
        DUCK,
        vec![c("cry", &["TAPDUCK"]), c("jumptext", &["MnPierNestText"])],
    )?;
    put(
        room,
        "MnPierBird",
        vec![
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnPierDry"]),
            c("appear", &[DUCK]),
            c("endcallback", &[]),
        ],
    )?;
    put(
        room,
        "MnPierDry",
        vec![c("disappear", &[DUCK]), c("endcallback", &[])],
    )?;
    for phase in ["MAPCALLBACK_OBJECTS", "MAPCALLBACK_SPRITES"] {
        native::callback(room, phase, "MnPierBird");
    }
    Ok(())
}

fn derby(pack: &CompiledGamePack, room: &mut MapModule) -> Result<()> {
    const JUDGE: &str = "MnLakeJudge";
    native::actor(pack, room, JUDGE, "SPRITE_FISHER", [21, 22])?;
    let reach = geometry::reachable(pack, room, [18, 21], false)?;
    ensure!(
        reach.contains(&[21, 23]) && reach.contains(&[29, 22]),
        "dock access"
    );
    put(
        room,
        JUDGE,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[RIBBON]),
            c("iftrue", &["MnLakeWinner"]),
            c("checkevent", &[PRIZE]),
            c("iftrue", &["MnLakeFinal"]),
            c("checkevent", &[DERBY]),
            c("iftrue", &["MnLakeStatus"]),
            c("opentext", &[]),
            c("writetext", &["MnLakeStartText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnLakeLater"]),
            c("setevent", &[DERBY]),
            c("closetext", &[]),
            c("sjump", &["MnLakeBoth"]),
        ],
    )?;
    put(
        room,
        "MnLakeLater",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    put(
        room,
        "MnLakeStatus",
        vec![
            c("checkevent", &[KEY]),
            c("iffalse", &["MnLakeNeedKey"]),
            c("checkevent", &[CRAPPIE]),
            c("iftrue", &["MnLakeAward"]),
            c("jumptext", &["MnLakeCrappieText"]),
        ],
    )?;
    put(
        room,
        "MnLakeNeedKey",
        vec![
            c("checkevent", &[CRAPPIE]),
            c("iffalse", &["MnLakeBoth"]),
            c("jumptext", &["MnLakeKeyText"]),
        ],
    )?;
    put(room, "MnLakeBoth", vec![c("jumptext", &["MnLakeBothText"])])?;
    gift(room, "MnLakeAward", "MYSTIC_WATER", PRIZE)?;
    put(
        room,
        "MnLakeFinal",
        vec![
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnLakeLow"]),
            c("checkevent", &[NIGHT]),
            c("iftrue", &["MnLakeNightPrize"]),
            c("jumptext", &["MnLakeNightText"]),
        ],
    )?;
    put(room, "MnLakeLow", vec![c("jumptext", &["MnLakeLowText"])])?;
    gift(room, "MnLakeNightPrize", "KINGS_ROCK", RIBBON)?;
    put(
        room,
        "MnLakeWinner",
        vec![c("jumptext", &["MnLakeWinnerText"])],
    )
}
