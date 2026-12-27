use crate::runtime_script_authoring::command as c;
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::{PlayerTraversalState, permissions, sample_collision};
use crystal_core::world::session::{
    raw_event_tile_to_runtime_tile_checked, runtime_tile_to_raw_event_tile,
};

type Pt = (u16, u16);
struct Route {
    id: &'static str,
    woods: &'static [Pt],
    donors: [Pt; 2],
    opening: Option<(Pt, Pt)>,
    signs: &'static [(&'static str, &'static str, &'static str)],
}
// Native 2x2 movement blocks. R15 follows opposing pine spurs around the
// lakeside dam; R16 follows alternating windbreaks between cultivated fields.
// Original map bounds, ledges, bridges, all actor indices, sightlines, exits,
// reward pockets and optional branch landings are intentionally unchanged.
const ROUTES: &[Route] = &[
    Route {
        id: "MnR15C00R00",
        woods: &[
            (6, 16),
            (6, 18),
            (6, 20),
            (6, 22),
            (6, 24),
            (6, 26),
            (8, 24),
            (8, 26),
            (12, 16),
            (12, 18),
            (12, 20),
            (12, 22),
            (14, 18),
            (14, 20),
            (14, 22),
            (58, 20),
            (58, 22),
            (58, 24),
            (56, 20),
            (56, 16),
            (58, 16),
            (58, 26),
        ],
        donors: [(0, 30), (2, 30)],
        opening: Some(((60, 18), (60, 20))),
        signs: &[
            (
                "MN_R15_SIGN_01Text",
                "Follow the wooded",
                "bends to the dam.",
            ),
            ("MN_R15_SIGN_01Text", "LAKE CIRCUIT at", "DETROIT station."),
            (
                "MN_R15_SIGN_02Text",
                "East path bends",
                "past a pine stand.",
            ),
            ("MN_R15_SIGN_03Text", "Brainerd via the", "north woodland."),
        ],
    },
    Route {
        id: "MnR16C00R00",
        woods: &[
            (34, 18),
            (34, 20),
            (34, 22),
            (34, 24),
            (34, 26),
            (34, 28),
            (34, 30),
            (34, 32),
            (34, 34),
            (34, 36),
            // June walks west to x35 on row39; reserve her full two-way lane.
            (44, 30),
            (44, 32),
            (44, 34),
            (44, 36),
            (44, 38),
            (44, 40),
            (44, 42),
            (44, 44),
            (50, 18),
            (50, 20),
            (50, 22),
            (50, 24),
            (50, 26),
            (50, 28),
            (50, 30),
            (50, 32),
            (50, 34),
        ],
        donors: [(4, 0), (6, 0)],
        opening: None,
        signs: &[
            (
                "MN_R16_SIGN_MOORHEADText",
                "Follow the lanes",
                "around windbreaks.",
            ),
            ("MN_R16_SIGN_MOORHEADText", "RED RIVER WATCH", "Ask river neighbor"),
            (
                "MN_R16_SIGN_LOW_BANKText",
                "Long route east",
                "through the fields.",
            ),
        ],
    },
    Route {
        id: "MnR16C01R00",
        woods: &[
            (24, 20),
            (24, 22),
            (24, 24),
            (24, 26),
            (24, 28),
            (24, 30),
            (22, 32),
            (24, 32),
            (22, 34),
            (22, 36),
            (22, 38),
            (22, 40),
            (22, 42),
            (22, 44),
        ],
        donors: [(2, 0), (4, 0)],
        opening: None,
        signs: &[
            ("MN_R16_SIGN_SEEDText", "Follow the winding", "farm lanes."),
            (
                "MN_R16_SIGN_GRASSText",
                "East trail bends",
                "north round trees.",
            ),
        ],
    },
];
fn index(m: &MapModule, (x, y): Pt) -> Result<usize> {
    ensure!(
        x / 2 < m.attributes.width && y / 2 < m.attributes.height,
        "{} edited block beyond bounds {x},{y}",
        m.id
    );
    Ok(usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2))
}
fn block<'a>(d: &'a GameDataSet, m: &MapModule, b: u16) -> Result<&'a [String]> {
    Ok(d.tilesets
        .get(&m.attributes.tileset_name)
        .context("west route tileset")?
        .collision
        .get(&format!("{b:02x}"))
        .context("west route collision")?
        .as_slice())
}
fn protected(m: &MapModule, x: u16, y: u16) -> bool {
    m.objects.iter().any(|a| {
        let dx = a.x.abs_diff(x);
        let dy = a.y.abs_diff(y);
        match a.spritemovedata.as_str() {
            "SPRITEMOVEDATA_PATROL_CLOCKWISE" | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW" => {
                x >= a.x && y >= a.y && dx <= a.move_range_x && dy <= a.move_range_y
            }
            "SPRITEMOVEDATA_WALK_UP_DOWN" => dx == 0 && dy < a.move_range_y.max(1),
            "SPRITEMOVEDATA_WALK_LEFT_RIGHT" => dy == 0 && dx < a.move_range_x.max(1),
            _ => dx < a.move_range_x.max(1) && dy < a.move_range_y.max(1),
        }
    }) || m.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
        || m.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
        || m.events.coord_events.iter().any(|a| (a.x, a.y) == (x, y))
        || m.script_block_changes
            .iter()
            .any(|a| (a.x & !1, a.y & !1) == (x & !1, y & !1))
}
fn edit(d: &GameDataSet, m: &mut MapModule, at: Pt, donor: u16, close: bool) -> Result<()> {
    for x in at.0..at.0 + 2 {
        for y in at.1..at.1 + 2 {
            ensure!(
                !protected(m, x, y),
                "{} terrain would cover actor, warp or trigger at {x},{y}",
                m.id
            );
        }
    }
    let i = index(m, at)?;
    let old = block(d, m, m.blocks[i])?;
    ensure!(
        old.iter().all(|v| if close {
            matches!(v.as_str(), "FLOOR" | "TALL_GRASS" | "WALL")
        } else {
            matches!(v.as_str(), "WALL" | "FLOOR")
        }),
        "{} unexpected terrain at {:?}",
        m.id,
        at
    );
    let expected = if close { "WALL" } else { "FLOOR" };
    ensure!(
        block(d, m, donor)?.iter().all(|v| v == expected),
        "{} donor not {expected}",
        m.id
    );
    m.blocks[i] = donor;
    Ok(())
}
fn append_sign(m: &mut MapModule, label: &str, first: &str, second: &str) -> Result<()> {
    let body = m
        .scripts
        .get_mut(label)
        .with_context(|| format!("{} missing sign {label}", m.id))?
        .as_array_mut()
        .context("sign script array")?;
    if body.iter().any(|v| {
        v["args"].as_array().is_some_and(|a| {
            a.iter()
                .any(|s| s.as_str() == Some(&format!("\"{first}\"")))
        })
    }) {
        return Ok(());
    }
    let done = body.pop().context("empty sign")?;
    ensure!(done["command"] == "done", "{label} text lacks done");
    body.push(c("para", &[&format!("\"{first}\"")]));
    body.push(c("line", &[&format!("\"{second}\"")]));
    body.push(done);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_route_complexity_west(&mut self) -> Result<()> {
        for route in ROUTES {
            let mut m = self.maps.get(route.id).context("west route map")?.clone();
            let donors = [
                m.blocks[index(&m, route.donors[0])?],
                m.blocks[index(&m, route.donors[1])?],
            ];
            for &at in route.woods {
                edit(
                    self,
                    &mut m,
                    at,
                    donors[usize::from((at.0 / 2 + at.1 / 2) % 2)],
                    true,
                )?;
            }
            if let Some((at, src)) = route.opening {
                let donor = m.blocks[index(&m, src)?];
                edit(self, &mut m, at, donor, false)?;
            }
            for &(label, first, second) in route.signs {
                append_sign(&mut m, label, first, second)?;
            }
            let bytes = m
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(
                m.attributes
                    .blocks_label
                    .clone()
                    .context("west route blocks label")?,
                encode_base64_bytes(&bytes),
            );
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                route.id,
                m.attributes
                    .map_scripts_label
                    .as_deref()
                    .context("west route scripts label")?,
                m.attributes
                    .map_events_label
                    .as_deref()
                    .context("west route events label")?,
                &m,
            )?;
            self.maps.remove(route.id);
            let mut rebuilt = self.assemble_map_module_from_compiled_payloads(route.id)?;
            rebuilt.blocks = m.blocks;
            rebuilt.attributes = m.attributes;
            self.maps.insert(route.id.into(), rebuilt);
        }
        Ok(())
    }
    /// Old checkpoints on newly planted terrain find the nearest unoccupied
    /// road tile; normal checkpoints and all progression/party state are untouched.
    pub fn restore_route_complexity_west_landing(&self, state: &mut GameState) -> Result<()> {
        let Some((name, tile, _, mode)) = state.overworld.snapshot_identity() else {
            return Ok(());
        };
        let Some(route) = ROUTES.iter().find(|r| r.id == name) else {
            return Ok(());
        };
        let Some(raw) = runtime_tile_to_raw_event_tile(tile) else {
            return Ok(());
        };
        let (x, y) = (raw.x as u16, raw.y as u16);
        if !route.woods.contains(&(x & !1, y & !1)) {
            return Ok(());
        }
        let m = self.maps.get(name).context("west route save map")?;
        let mut safe = Vec::new();
        for yy in 0..m.attributes.height * 2 {
            for xx in 0..m.attributes.width * 2 {
                if protected(m, xx, yy) {
                    continue;
                }
                let c = block(self, m, m.blocks[index(m, (xx, yy))?])?;
                if c.get(usize::from(2 * (yy % 2) + xx % 2))
                    .is_some_and(|v| v == "FLOOR")
                {
                    if let Some(at) = raw_event_tile_to_runtime_tile_checked(xx, yy) {
                        safe.push((x.abs_diff(xx) + y.abs_diff(yy), yy, xx, at));
                    }
                }
            }
        }
        safe.sort_by_key(|s| (s.0, s.1, s.2));
        let first = safe.first().context("no west route save road")?.3;
        let mut session = self.overworld_session(name, first, state.frame_counter)?;
        self.apply_saved_overworld_overrides(&mut session, state)?;
        if !sample_collision(&session.map, &session.tileset, tile)
            .is_some_and(|s| s.permission == permissions::WALL)
        {
            return Ok(());
        }
        ensure!(
            mode.traversal_state() == PlayerTraversalState::Walk,
            "west route relocation expects walking checkpoint"
        );
        let occupied = session.occupied_tiles_checked()?;
        let landing = safe
            .into_iter()
            .map(|s| s.3)
            .find(|&at| {
                sample_collision(&session.map, &session.tileset, at)
                    .is_some_and(|s| s.permission == permissions::FLOOR)
                    && occupied.iter().all(|a| a.tile != at)
            })
            .context("no clear west route save landing")?;
        if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
            *tile = landing;
        }
        Ok(())
    }
}

#[cfg(test)]
mod quest_sign_tests {
    use super::*;

    #[test]
    fn western_quest_signs_keep_original_direction_and_native_line_width() {
        for (map, label, direction, clue) in [
            ("MnR15C00R00", "MN_R15_SIGN_01Text", "Follow the wooded", "LAKE CIRCUIT at"),
            ("MnR16C00R00", "MN_R16_SIGN_MOORHEADText", "Follow the lanes", "RED RIVER WATCH"),
        ] {
            let route = ROUTES.iter().find(|route| route.id == map).unwrap();
            let rows: Vec<_> = route.signs.iter().filter(|(key, ..)| *key == label).collect();
            assert_eq!(rows.len(), 2, "{map}: retain route direction and quest cue");
            assert_eq!(rows[0].1, direction);
            assert_eq!(rows[1].1, clue);
            for (_, first, second) in rows {
                assert!(first.chars().count() <= 18 && second.chars().count() <= 18);
            }
        }
    }
}
