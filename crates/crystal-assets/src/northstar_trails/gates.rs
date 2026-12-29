//! Single-file paths with one field-move entrance from the old road.

mod glades;

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use self::glades::Glade;
use super::{Point, protected_blocks, revision};
use crate::authored_town_geometry::kind;
use crate::northstar_maze_tiles::{Placement, install_with_spares};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, MapModule, northstar_maze_passages, northstar_treasure_puzzles};

const PATHS: &str = include_str!("../../../../planning/minnesota/routes/gated-paths.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Path {
    name: String,
    speaker: String,
    entry: Point,
    steps: String,
    fork: usize,
    branch: String,
    floor: Donor,
    wall: Donor,
    gate: Gate,
    item: String,
    #[serde(default)]
    strength: bool,
    ice: Option<(Donor, Vec<usize>)>,
    #[serde(default)]
    ledges: Vec<(usize, String, Donor)>,
    glade: Option<Glade>,
}

#[derive(Deserialize)]
enum Gate {
    Cut(Donor),
    RockSmash,
}

// Use the same quadrant for the drawing and for its collision.
#[derive(Clone, Copy, Deserialize)]
struct Donor(u8, u8);

impl Donor {
    fn source(self, pack: &CompiledGamePack, map: &MapModule, role: &str) -> Result<u16> {
        let Self(id, quadrant) = self;
        let sheet = &pack.data.tilesets[&map.attributes.tileset_name];
        let token = sheet
            .collision
            .get(&format!("{id:02x}"))
            .and_then(|cells| cells.get(usize::from(quadrant)));
        ensure!(token.is_some_and(|c| c == role), "missing {role} quadrant");
        Ok(4 * u16::from(id) + u16::from(quadrant))
    }
}

fn trace(mut point: Point, directions: &str) -> Result<Vec<Point>> {
    let mut line = Vec::new();
    for step in directions.bytes() {
        let (dx, dy) = match step {
            b'N' => (0, -1),
            b'S' => (0, 1),
            b'E' => (1, 0),
            b'W' => (-1, 0),
            _ => anyhow::bail!("invalid path direction"),
        };
        point = [
            point[0].checked_add_signed(dx).context("path column")?,
            point[1].checked_add_signed(dy).context("path row")?,
        ];
        line.push(point);
    }
    Ok(line)
}

fn quadrant([x, y]: Point) -> usize {
    usize::from(2 * (y % 2) + x % 2)
}

fn neighbors([x, y]: Point) -> [Point; 4] {
    [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]
}

fn straight([x, y]: Point, mid: Point, [u, v]: Point) -> bool {
    x + u == 2 * mid[0] && y + v == 2 * mid[1]
}

impl Path {
    fn drawing(
        &self,
        pack: &CompiledGamePack,
        map: &MapModule,
        path: &[Point],
    ) -> Result<Vec<Placement>> {
        ensure!((2..path.len()).contains(&self.fork), "branch outside path");
        let branch = trace(path[self.fork - 1], &self.branch)?;
        ensure!(!branch.is_empty(), "missing side branch");
        if self.strength {
            // The first push is straight ahead. It parks the boulder in the
            // blind spur, leaving the turn (and the way back) clear.
            ensure!(
                straight(path[self.fork - 2], path[self.fork - 1], branch[0]),
                "no space to push the boulder"
            );
        }
        let floor = self.floor.source(pack, map, "FLOOR")?;
        let wall = self.wall.source(pack, map, "WALL")?;
        let protected = protected_blocks(map);
        let mut blocks = BTreeMap::new();
        let mut opened = BTreeSet::new();
        for &[x, y] in path.iter().chain(&branch) {
            let block = [x / 2, y / 2];
            ensure!(
                block[0] > 0 && block[0] + 1 < map.attributes.width
                    && block[1] > 0 && block[1] + 1 < map.attributes.height
                    && !protected.contains(&block),
                "edge or event at {block:?}"
            );
            // Count contact with the original trail only on the first step.
            // A second contact would cut a corner, widen a lane or bypass the gate.
            let mut contacts = 0;
            for p in neighbors([x, y]) {
                if opened.contains(&p) || (opened.is_empty() && p == self.entry) {
                    contacts += 1;
                } else {
                    ensure!(kind(pack, map, p)? == "WALL", "second exit at {p:?}");
                }
            }
            ensure!(contacts == 1 && opened.insert([x, y]), "path touches itself at {x},{y}");
            blocks.entry(block).or_insert([wall; 4])[quadrant([x, y])] = floor;
        }
        if let Some(glade) = &self.glade {
            let mouth = *branch.last().context("missing glade entrance")?;
            let grass = glade.grass.source(pack, map, "TALL_GRASS")?;
            glade.check_margin(pack, map, &opened, mouth)?;
            for p in glade.cells() {
                let block = p.map(|n| n / 2);
                ensure!(!protected.contains(&block), "event inside glade");
                blocks.entry(block).or_insert([wall; 4])[quadrant(p)] = grass;
            }
        }
        if let Some((ice, steps)) = &self.ice {
            let source = ice.source(pack, map, "ICE")?;
            for &step in steps {
                ensure!((2..path.len() - 1).contains(&step) && step != self.fork, "ice at a stop");
                let at = path[step - 1];
                ensure!(straight(path[step - 2], at, path[step]), "ice at a turn");
                blocks.get_mut(&at.map(|n| n / 2)).context("ice")?[quadrant(at)] = source;
            }
        }
        for (step, direction, ledge) in &self.ledges {
            ensure!((self.fork + 1..=path.len()).contains(step), "early ledge");
            let at = path[*step - 1];
            let (course, face) = match direction.as_str() {
                "HOP_LEFT" => ("WW", 0),
                "HOP_RIGHT" => ("EE", 1),
                "HOP_DOWN" => ("SS", 2),
                _ => anyhow::bail!("bad ledge"),
            };
            let jump = trace(at, course)?;
            ensure!(
                !opened.contains(&jump[0]) && kind(pack, map, jump[0])? == "WALL"
                    && (opened.contains(&jump[1])
                        || (kind(pack, map, jump[1])? == "FLOOR"
                            && crate::authored_town_geometry::reachable(pack, map, self.entry, false)?
                                .contains(&jump[1]))),
                "no safe return from {at:?}"
            );
            blocks.get_mut(&at.map(|n| n / 2)).context("ledge")?[quadrant(at)] =
                ledge.source(pack, map, direction)?;
            // The takeoff looks like bare ground. The neighboring quadrant
            // carries the visible bank and remains impassable from below.
            let bank = jump[0].map(|n| n / 2);
            ensure!(!protected.contains(&bank), "event on return bank");
            blocks.entry(bank).or_insert([wall; 4])[quadrant(jump[0])] =
                Donor(ledge.0, face).source(pack, map, "WALL")?;
        }
        let mut edits = Vec::new();
        for ([x, y], donors) in blocks {
            for q in 0..4 {
                ensure!(
                    kind(pack, map, [2 * x + q % 2, 2 * y + q / 2])? == "WALL",
                    "existing trail at block {x},{y}"
                );
            }
            let old = map.blocks[usize::from(y) * usize::from(map.attributes.width) + usize::from(x)];
            edits.push((x, y, old, donors));
        }
        Ok(edits)
    }

    fn apply(
        &self,
        pack: &mut CompiledGamePack,
        map: &mut MapModule,
        route: &str,
        roster: &RegionalRoster,
    ) -> Result<()> {
        let path = trace(self.entry, &self.steps)?;
        let [gate, .., approach, item] = path.as_slice() else {
            anyhow::bail!("path needs a gate and a reachable item");
        };
        let edits = self.drawing(pack, map, &path)?;
        let mut slots = spare_blocks(pack, &map.attributes.tileset_name).into_iter();
        // Author the cleared state first so the search square is known to
        // connect to the road and Cut can restore exactly this terrain.
        install_with_spares(pack, map, &edits, &mut slots)?;
        revision::discovery(
            pack, map, &format!("{route}_PATH"), &self.item, self.entry, *item, *approach,
        )?;
        if let Some(glade) = &self.glade {
            glade.install(pack, map, route, roster)?;
        }
        match self.gate {
            Gate::Cut(tree) => {
                let mut edit = edits
                    .into_iter()
                    .find(|e| [e.0, e.1] == gate.map(|n| n / 2))
                    .context("missing entrance")?;
                edit.3[quadrant(*gate)] = tree.source(pack, map, "CUT_TREE")?;
                let index = usize::from(edit.1) * usize::from(map.attributes.width)
                    + usize::from(edit.0);
                let cleared = map.blocks[index];
                map.blocks[index] = edit.2;
                install_with_spares(pack, map, &[edit], &mut slots)?;
                let rules = pack
                    .data
                    .field_moves
                    .cut
                    .replacements
                    .get_mut(&map.attributes.tileset_name)
                    .context("route Cut table")?;
                let mut rule = rules
                    .get(&u16::from(tree.0))
                    .context("sapling rule")?
                    .clone();
                ensure!(rule.variant == "tree", "missing Cut animation");
                rule.replacement_block_id = cleared;
                let installed = rules.entry(map.blocks[index]).or_insert(rule);
                ensure!(
                    installed.variant == "tree" && installed.replacement_block_id == cleared,
                    "incompatible Cut replacement"
                );
            }
            Gate::RockSmash => {
                let script = format!("MN_{route}_PATH_ROCK");
                northstar_maze_passages::add_breakable_rock(pack, map, &script, *gate)?;
            }
        }
        if self.strength {
            northstar_treasure_puzzles::add_strength_boulder(
                pack, map, &format!("MN_{route}_PATH_BOULDER"), path[self.fork - 1],
            )?;
        }
        Ok(())
    }
}

// Some regional sheets already fill all 256 addresses. Their unused building
// blocks can hold new path recipes. Keep every installed map, border, script
// state and field-move replacement on the sheet intact.
fn spare_blocks(pack: &CompiledGamePack, sheet: &str) -> BTreeSet<u16> {
    let mut slots: BTreeSet<_> = (0x10..=0x2b).collect();
    for map in pack.data.maps.values().filter(|m| m.attributes.tileset_name == sheet) {
        slots.remove(&u16::from(map.attributes.border_block));
        for id in &map.blocks {
            slots.remove(id);
        }
        for change in &map.script_block_changes {
            slots.remove(&change.block_id);
        }
    }
    let moves = &pack.data.field_moves;
    for catalog in [&moves.cut, &moves.whirlpool] {
        if let Some(rules) = catalog.replacements.get(sheet) {
            for (id, rule) in rules {
                slots.remove(id);
                slots.remove(&rule.replacement_block_id);
            }
        }
    }
    slots
}

pub(super) fn install(pack: &mut CompiledGamePack, story: &serde_json::Value) -> Result<()> {
    let paths: BTreeMap<String, Path> = serde_json::from_str(PATHS)?;
    ensure!(paths.len() == 20, "one gated trail per route");
    let roster = RegionalRoster::current()?;
    for (number, (id, path)) in (1..=20).zip(paths) {
        let route = format!("R{number:02}");
        ensure!(id.starts_with(&format!("Mn{route}C")), "missing {route} trail");
        let mut map = pack.data.maps.get(&id).with_context(|| id.clone())?.clone();
        path.apply(pack, &mut map, &route, &roster).with_context(|| path.name)?;
        super::rumors::add(&mut map, &route, &path.speaker, &story["character_dialogue"][&id])?;
        crate::northstar_story_revision::publish(pack, map)?;
    }
    Ok(())
}
