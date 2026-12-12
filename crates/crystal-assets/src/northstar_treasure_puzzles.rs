//! New paths only open previously solid ground. Native field actions control entry.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_cave_geometry::resting_tiles_avoiding;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring, northstar_maze_passages};

type Tile = [u16; 2];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Puzzle {
    pub(super) map: String,
    pub(super) pickup: String,
    pub(super) to: Tile,
    // Metatile column, row, expected old block, new block.
    edits: Vec<[u16; 4]>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    kind: Gate,
    at: Tile,
    from: Tile,
    pushes: Option<u16>,
}

#[derive(Deserialize)]
enum Gate {
    Cut,
    Strength,
    #[serde(rename = "Rock Smash")]
    RockSmash,
}

impl Puzzle {
    pub(super) fn build(&self, pack: &CompiledGamePack, map: &mut MapModule) -> Result<()> {
        ensure!(
            map.script_field_pickups
                .iter()
                .any(|p| p.source_script == self.pickup),
            "wrong puzzle map"
        );
        let original = pack.data.map_module(&self.map)?;
        let width = map.attributes.width;
        for &[x, y, old, new] in &self.edits {
            let i = usize::from(y) * usize::from(width) + usize::from(x);
            ensure!(
                x > 0
                    && y > 0
                    && x < width - 1
                    && y < map.attributes.height - 1
                    && map.blocks.get(i) == Some(&old)
                    && !map
                        .script_block_changes
                        .iter()
                        .any(|c| [c.x / 2, c.y / 2] == [x, y]),
                "invalid treasure terrain in {} at {x},{y}",
                self.map
            );
            map.blocks[i] = new;
            for q in 0..4 {
                let at = [2 * x + q % 2, 2 * y + q / 2];
                let before = kind(pack, original, at)?;
                let after = kind(pack, map, at)?;
                ensure!(
                    before == "WALL" || before == after,
                    "displaced path in {} at {at:?}",
                    self.map
                );
            }
        }
        for (i, step) in self.steps.iter().enumerate() {
            let id = format!("MN_TREASURE_{}_{i}", self.pickup);
            ensure!(
                kind(pack, original, step.at)? == "WALL",
                "gate on existing path"
            );
            match step.kind {
                Gate::Cut => ensure!(kind(pack, map, step.at)? == "CUT_TREE", "missing sapling"),
                Gate::RockSmash => {
                    northstar_maze_passages::add_breakable_rock(pack, map, &id, step.at)?
                }
                Gate::Strength => {
                    ensure!(
                        kind(pack, map, step.at)? == "FLOOR",
                        "invalid boulder floor"
                    );
                    northstar_lair_authoring::actor(pack, map, &id, "SPRITE_BOULDER", step.at)?;
                    map.objects
                        .last_mut()
                        .context("new boulder")?
                        .spritemovedata = "SPRITEMOVEDATA_STRENGTH_BOULDER".into();
                    ensure!(
                        map.scripts
                            .insert(id, json!([command("jumpstd", &["StrengthBoulderScript"])]))
                            .is_none(),
                        "occupied boulder label"
                    );
                }
            }
        }
        Ok(())
    }

    /// Exercise the installed collision including the exit after a field reset.
    /// The region audit independently starts from every seam and incoming warp.
    pub(super) fn verify(&self, pack: &CompiledGamePack, map: &MapModule) -> Result<()> {
        let entrance = self.steps.first().context("missing gate")?.from;
        let exits: Vec<_> = map.events.warps.iter().map(|w| [w.x, w.y]).collect();
        let mut solved = map.clone();
        let mut at = entrance;
        let adjacent = |p: &Tile| p[0].abs_diff(self.to[0]) + p[1].abs_diff(self.to[1]) == 1;
        for step in &self.steps {
            let before = resting_tiles_avoiding(pack, &solved, at, true, &exits)?;
            ensure!(
                !before.iter().any(adjacent),
                "premature access to {}",
                self.pickup
            );
            let dry = resting_tiles_avoiding(pack, &solved, at, false, &exits)?;
            ensure!(dry.contains(&step.from), "cannot approach {:?}", step.at);
            at = step.open(pack, &mut solved)?;
        }
        let open = resting_tiles_avoiding(pack, &solved, at, false, &exits)?;
        let stand = open
            .iter()
            .find(|p| adjacent(p))
            .context("no adjacent search square")?;
        for room in [&solved, map] {
            let escape = resting_tiles_avoiding(pack, room, *stand, false, &exits)?;
            ensure!(
                escape.contains(&entrance),
                "detour has no return from {stand:?}"
            );
        }
        Ok(())
    }
}

impl Step {
    fn open(&self, pack: &CompiledGamePack, map: &mut MapModule) -> Result<Tile> {
        let [x, y] = self.at;
        let [a, b] = self.from;
        ensure!(
            x.abs_diff(a) + y.abs_diff(b) == 1,
            "nonadjacent field action"
        );
        match self.kind {
            Gate::Cut => {
                let offset =
                    usize::from(y / 2) * usize::from(map.attributes.width) + usize::from(x / 2);
                let block = &mut map.blocks[offset];
                let rule = pack
                    .data
                    .field_moves
                    .cut
                    .replacements
                    .get(&map.attributes.tileset_name)
                    .and_then(|rules| rules.get(block))
                    .context("missing Cut replacement")?;
                ensure!(rule.variant == "tree", "expected a Cut tree");
                *block = rule.replacement_block_id;
                Ok(self.from)
            }
            Gate::RockSmash => {
                map.objects.retain(|o| [o.x, o.y] != self.at);
                Ok(self.from)
            }
            Gate::Strength => {
                let pushes = self
                    .pushes
                    .filter(|&n| n > 0)
                    .context("no boulder pushes")?;
                let index = map
                    .objects
                    .iter()
                    .position(|o| [o.x, o.y] == self.at)
                    .context("missing boulder")?;
                let mut player = self.from;
                let mut rock = self.at;
                for _ in 0..pushes {
                    let next = [
                        u16::try_from(2 * i32::from(rock[0]) - i32::from(player[0]))?,
                        u16::try_from(2 * i32::from(rock[1]) - i32::from(player[1]))?,
                    ];
                    ensure!(
                        kind(pack, map, next)? == "FLOOR"
                            && !map.objects.iter().any(|o| [o.x, o.y] == next),
                        "blocked push to {next:?}"
                    );
                    player = rock;
                    rock = next;
                }
                let actor = &mut map.objects[index];
                [actor.x, actor.y] = rock;
                Ok(player)
            }
        }
    }
}
