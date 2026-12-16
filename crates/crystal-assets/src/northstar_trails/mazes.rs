//! Optional branches cut only into solid rock or trees on the parent map.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{Access, Point, Stroke, layout, revision};
use crate::{CompiledGamePack, MapModule, authored_town_publication};

const MAZES: &str = include_str!("../../../../planning/minnesota/routes/side-mazes.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Maze {
    id: String,
    // The drawing uses 32px blocks. All interaction coordinates use 16px steps.
    origin: Point,
    legend: BTreeMap<char, u16>,
    rows: Vec<String>,
    entry: Point,
    item: String,
    tile: Point,
    approach: Point,
}

fn block([x, y]: Point) -> Point {
    [x / 2, y / 2]
}

impl Maze {
    fn draw(&self, pack: &CompiledGamePack, map: &MapModule) -> Result<Vec<u16>> {
        let [left, top] = self.origin;
        let width = self.rows.first().context("missing maze drawing")?.len();
        let mut strokes = Vec::new();
        let mut treasure = None;
        for (dy, row) in self.rows.iter().enumerate() {
            ensure!(row.is_ascii() && row.len() == width, "uneven maze drawing");
            let y = top.checked_add(u16::try_from(dy)?).context("maze row")?;
            for (dx, key) in row.chars().enumerate() {
                if key == '#' {
                    continue;
                }
                let x = left.checked_add(u16::try_from(dx)?).context("maze column")?;
                let new = *self.legend.get(&key).context("missing maze block")?;
                ensure!(
                    x > 0 && y > 0 && x < map.attributes.width - 1 && y < map.attributes.height - 1,
                    "maze touches a map edge"
                );
                if key == 'X' {
                    ensure!(treasure.replace([x, y]).is_none(), "second maze landmark");
                }
                let index = usize::from(y) * usize::from(map.attributes.width) + usize::from(x);
                strokes.push(Stroke(x, y, map.blocks[index], vec![new]));
            }
        }
        ensure!(treasure == Some(block(self.tile)), "item outside its landmark");
        layout(pack, map, &strokes, Access::Mouth(block(self.entry)))
    }
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mazes: BTreeMap<String, Maze> = serde_json::from_str(MAZES)?;
    for (name, maze) in mazes {
        let mut map = pack.data.maps.get(&name).with_context(|| name.clone())?.clone();
        map.blocks = maze.draw(pack, &map).with_context(|| format!("maze in {name}"))?;
        revision::discovery(
            pack,
            &mut map,
            &maze.id,
            &maze.item,
            maze.entry,
            maze.tile,
            maze.approach,
        )?;
        authored_town_publication::replace(pack, map)?;
    }
    Ok(())
}
