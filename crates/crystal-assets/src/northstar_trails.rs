//! Compile trail and cavern drawings against the installed native terrain.

mod gates;
mod headwaters;
mod mazes;
mod revision;
mod rumors;
mod shifts;

pub use headwaters::{build_northstar_headwaters, install_headwaters_shores};
pub use revision::build_northstar_trails;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, MapModule, authored_town_geometry};

const TRAILS: &str = include_str!("../../../planning/minnesota/revisions/scenery-v01/trails.json");
const BACKWATERS: &str =
    include_str!("../../../planning/minnesota/revisions/scenery-v01/backwaters.json");
const GALLERIES: &str =
    include_str!("../../../planning/minnesota/revisions/scenery-v01/galleries.json");
const SHORE: &str = include_str!("../../../planning/minnesota/revisions/rescue-v01/shore.json");

// A horizontal run in 32-pixel blocks. The old ID is an assertion against
// the original map, so moving a bridge or a cliff invalidates stale strokes.
#[derive(Deserialize)]
struct Stroke(u16, u16, u16, Vec<u16>);

type Point = [u16; 2];

#[derive(Clone, Copy)]
enum Access {
    Land,
    Ponds,
    // The original path connects these two entrances on an adjacent map.
    Detour([Point; 2]),
    // A side maze may only meet the old road at this one metatile.
    Mouth(Point),
}

pub(super) struct Trails(BTreeMap<String, Vec<u16>>);

impl Trails {
    pub(super) fn compile(pack: &CompiledGamePack) -> Result<Self> {
        let mut layouts = BTreeMap::new();
        for source in [TRAILS, BACKWATERS, GALLERIES, SHORE] {
            let plans: BTreeMap<String, Vec<Stroke>> = serde_json::from_str(source)?;
            for (name, strokes) in plans {
                let map = pack.data.maps.get(&name).with_context(|| name.clone())?;
                ensure!(
                    name.starts_with("Mn") && !layouts.contains_key(&name),
                    "bad trail map {name}"
                );
                let access = if source == TRAILS { Access::Ponds } else { Access::Land };
                let blocks = layout(pack, map, &strokes, access)
                    .with_context(|| format!("trail in {name}"))?;
                layouts.insert(name, blocks);
            }
        }
        Ok(Self(layouts))
    }

    pub(super) fn blocks<'a>(&'a self, original: &'a MapModule) -> &'a [u16] {
        self.0
            .get(&original.id)
            .map_or(&original.blocks, Vec::as_slice)
    }

    pub(super) fn install(&self, pack: &mut CompiledGamePack) -> Result<()> {
        // apply_scenery publishes each finished map, including its encoded
        // block payload. Only the working drawing is needed until then.
        for (name, blocks) in &self.0 {
            let map = pack.data.maps.get_mut(name).context("missing trail map")?;
            map.blocks.clone_from(blocks);
        }
        Ok(())
    }
}

fn protected_blocks(map: &MapModule) -> BTreeSet<Point> {
    map.objects
        .iter()
        .map(|o| [o.x, o.y])
        .chain(map.events.warps.iter().map(|w| [w.x, w.y]))
        .chain(map.events.coord_events.iter().map(|e| [e.x, e.y]))
        .chain(map.events.bg_events.iter().map(|e| [e.x, e.y]))
        .chain(map.script_block_changes.iter().map(|s| [s.x, s.y]))
        .map(|[x, y]| [x / 2, y / 2])
        .collect()
}

fn layout(
    pack: &CompiledGamePack,
    map: &MapModule,
    strokes: &[Stroke],
    access: Access,
) -> Result<Vec<u16>> {
    let protected = protected_blocks(map);
    let width = map.attributes.width;
    let mut result = map.blocks.clone();
    let mut openings = BTreeSet::new();
    let mut pools = BTreeSet::new();
    let sheet = pack
        .data
        .tilesets
        .get(&map.attributes.tileset_name)
        .context("trail sheet")?;
    let surface = |id| -> Result<&[String]> {
        let cells = sheet
            .collision
            .get(&format!("{id:02x}"))
            .context("missing trail block")?;
        ensure!(cells.len() == 4, "incomplete block {id}");
        Ok(cells)
    };
    for Stroke(left, y, old, paint) in strokes {
        ensure!(
            *left > 0
                && *y > 0
                && *y < map.attributes.height - 1
                && !paint.is_empty()
                && usize::from(*left) + paint.len() < usize::from(width),
            "invalid trail span at {left},{y}"
        );
        for (dx, &new) in paint.iter().enumerate() {
            let x = *left + u16::try_from(dx)?;
            let i = usize::from(*y) * usize::from(width) + usize::from(x);
            ensure!(
                result[i] == *old
                    && map.blocks[i] == *old
                    && *old != new
                    && !protected.contains(&[x, *y]),
                "stale or occupied block {x},{y}"
            );
            // An edge of a cave can be half floor and half wall. Record only
            // the newly accessible quadrants and retain every original step.
            for (q, (from, to)) in surface(*old)?.iter().zip(surface(new)?).enumerate() {
                let q = u16::try_from(q)?;
                let point = [2 * x + q % 2, 2 * y + q / 2];
                if matches!(access, Access::Mouth(_)) {
                    ensure!(from == "WALL", "maze overlaps the old trail at {point:?}");
                }
                ensure!(
                    map.id != "MnGrandMarais" || from == to,
                    "harbor painting changed {from} to {to} at {point:?}"
                );
                match (from.as_str(), to.as_str()) {
                    ("WATER", "WATER") if map.id == "MnBoundaryWaters" => {}
                    ("WALL", "WATER")
                        if map.id == "MnBoundaryWaters"
                            && *old == 5
                            && (1..=13).contains(&x)
                            && (1..=11).contains(y) => {}
                    ("WALL", "WATER") if matches!(access, Access::Ponds) => {
                        pools.insert(point);
                    }
                    ("WALL", "FLOOR" | "TALL_GRASS") => {
                        openings.insert(point);
                    }
                    ("FLOOR" | "TALL_GRASS", "FLOOR" | "TALL_GRASS") | ("WALL", "WALL") => {}
                    _ => anyhow::bail!("illegal trail at {point:?}: {from} to {to}"),
                }
            }
            result[i] = new;
        }
    }
    if !pools.is_empty() {
        // Walking alone must reach every bank. With Surf, each pond must
        // still be isolated from existing waterways and other route gates.
        check_openings(pack, map, openings.clone(), access)?;
        openings.extend(pools);
    }
    check_openings(pack, map, openings, access)?;
    Ok(result)
}

// Every new clearing must abut an existing trail. All entrances must already
// connect on ordinary land with actors and scene triggers in place. This
// rules out bypasses around one-way drops, Cut trees, water and scripted gates.
fn check_openings(
    pack: &CompiledGamePack,
    map: &MapModule,
    mut openings: BTreeSet<Point>,
    access: Access,
) -> Result<()> {
    let occupied: BTreeSet<_> = map
        .objects
        .iter()
        .map(|o| [o.x, o.y])
        .chain(map.events.coord_events.iter().map(|e| [e.x, e.y]))
        .chain(map.events.warps.iter().map(|w| [w.x, w.y]))
        .collect();
    let ground = |p| authored_town_geometry::kind(pack, map, p);
    while let Some(first) = openings.pop_first() {
        let mut queue = VecDeque::from([first]);
        let mut contacts = BTreeSet::new();
        while let Some([x, y]) = queue.pop_front() {
            // New blocks cannot be on the perimeter.
            for p in [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]] {
                if openings.remove(&p) {
                    queue.push_back(p);
                } else {
                    match ground(p)? {
                        "WALL" => {}
                        "FLOOR" | "TALL_GRASS" => {
                            if let Access::Mouth(block) = access {
                                ensure!(p.map(|v| v / 2) == block, "extra maze entrance at {p:?}");
                            }
                            if !occupied.contains(&p) {
                                contacts.insert(p);
                            }
                        }
                        kind => anyhow::bail!("clearing touches {kind} at {p:?}"),
                    }
                }
            }
        }
        let entry = contacts
            .pop_first()
            .with_context(|| format!("isolated clearing at {first:?}"))?;
        let mut seen = BTreeSet::from([entry]);
        queue.push_back(entry);
        while let Some([x, y]) = queue.pop_front() {
            if contacts.is_empty() {
                break;
            }
            // A verified trail in the neighboring chunk may connect two
            // otherwise separate entrances along this map's edge.
            let across = match access {
                Access::Detour([a, b]) if [x, y] == a => Some(b),
                Access::Detour([a, b]) if [x, y] == b => Some(a),
                _ => None,
            };
            for p in [
                [x.wrapping_sub(1), y],
                [x + 1, y],
                [x, y.wrapping_sub(1)],
                [x, y + 1],
            ]
            .into_iter()
            .chain(across)
            {
                if p[0] < map.attributes.width * 2
                    && p[1] < map.attributes.height * 2
                    && seen.insert(p)
                    && !occupied.contains(&p)
                    && matches!(ground(p)?, "FLOOR" | "TALL_GRASS")
                {
                    contacts.remove(&p);
                    queue.push_back(p);
                }
            }
        }
        ensure!(
            contacts.is_empty(),
            "clearing at {first:?} bypasses a barrier from {entry:?} to {contacts:?}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{BACKWATERS, GALLERIES, SHORE, Stroke, TRAILS};

    #[test]
    fn regional_trails_cover_each_route_without_overlapping_strokes() -> anyhow::Result<()> {
        let mut routes = BTreeSet::new();
        let mut maps = BTreeSet::new();
        for source in [TRAILS, BACKWATERS, GALLERIES, SHORE] {
            let plans: BTreeMap<String, Vec<Stroke>> = serde_json::from_str(source)?;
            if source == GALLERIES {
                assert_eq!(plans.len(), 19);
                assert!(plans.contains_key("MnVoyageursIceB1F"));
                assert!(plans.contains_key("MnIronPumpGallery"));
            }
            for (map, strokes) in plans {
                if source == TRAILS {
                    routes.insert(map[3..5].parse::<u8>()?);
                }
                assert!(maps.insert(map.clone()) && !strokes.is_empty(), "{map}");
                let mut positions = BTreeSet::new();
                for Stroke(x, y, old, blocks) in strokes {
                    assert!(x > 0 && y > 0 && !blocks.is_empty(), "{map}");
                    for (dx, id) in blocks.into_iter().enumerate() {
                        assert_ne!(old, id, "{map}");
                        assert!(positions.insert((usize::from(x) + dx, y)), "{map}");
                    }
                }
            }
        }
        assert_eq!(routes, (1..=20).collect());
        Ok(())
    }
}
