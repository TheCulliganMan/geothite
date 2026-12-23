//! Static checks on the published lakes. These inspect the compiled map cells,
//! without opening a player checkpoint or driving a gameplay session.

use std::collections::{BTreeMap, VecDeque};

use crystal_assets::{CompiledGamePack, boundary_calls::CAMPS, read_verified_compiled_game_pack};

type Point = (i16, i16);
type Waterways<'a> = BTreeMap<Point, &'a str>;

fn cells(pack: &CompiledGamePack) -> Waterways<'_> {
    let data = pack.data();
    let zone = data.safari_zone.as_ref().expect("preserve");
    let mut result = BTreeMap::new();
    for (name, region) in &zone.maps {
        let Some([x0, y0]) = region.origin_core else {
            continue;
        };
        let map = &data.maps[name];
        let w = usize::from(map.attributes.width);
        let bank = &data.tilesets[&map.attributes.tileset_name];
        let point = |x: usize, y: usize| {
            (
                i16::try_from(usize::from(x0) + x).expect("map x"),
                i16::try_from(usize::from(y0) + y).expect("map y"),
            )
        };
        for (i, id) in map.blocks.iter().enumerate() {
            for (j, cell) in bank.collision[&format!("{id:02x}")].iter().enumerate() {
                let at = point(2 * (i % w) + j % 2, 2 * (i / w) + j / 2);
                if matches!(
                    cell.as_str(),
                    "FLOOR" | "TALL_GRASS" | "UP_WALL" | "HOP_DOWN" | "WATER"
                ) {
                    assert!(result.insert(at, cell.as_str()).is_none());
                }
            }
        }
        for actor in &map.objects {
            if !actor
                .object_identifier
                .as_ref()
                .is_some_and(|id| zone.gate_court.guard_identifiers.contains(id))
            {
                result.remove(&point(usize::from(actor.x), usize::from(actor.y)));
            }
        }
    }
    result
}

fn distances(map: &Waterways<'_>, start: Point) -> BTreeMap<Point, usize> {
    let mut steps = BTreeMap::from([(start, 0)]);
    let mut next = VecDeque::from([start]);
    while let Some(p @ (x, y)) = next.pop_front() {
        let cost = steps[&p] + 1;
        for q in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1), (x, y + 2)] {
            let Some(&target) = map.get(&q) else { continue };
            if (q.1 == y + 2 && map[&p] != "HOP_DOWN")
                || (q.1 == y + 1 && target == "UP_WALL")
                || (q.1 == y - 1 && map[&p] == "UP_WALL")
            {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(slot) = steps.entry(q) {
                slot.insert(cost);
                next.push_back(q);
            }
        }
    }
    steps
}

/// Minimize the entire trip, since the nearest side of a sign may be
/// farther from the next landing. Interact from dry land at every stop.
fn clockwise(pack: &CompiledGamePack, tiles: &Waterways<'_>) -> (usize, usize, usize) {
    let zone = pack.data().safari_zone.as_ref().expect("preserve");
    let [x, y] = zone.maps[&zone.entry.map_name]
        .origin_core
        .expect("outdoor entry");
    let start = (
        i16::try_from(x).expect("entry x") + zone.entry.tile.x,
        i16::try_from(y).expect("entry y") + zone.entry.tile.y,
    );
    let entry = distances(tiles, start);
    let water = entry.keys().filter(|p| tiles[*p] == "WATER").count();
    let mut stops = Vec::new();
    for camp in &CAMPS {
        let map = &pack.data().maps[camp.map];
        let sign = map
            .events
            .bg_events
            .iter()
            .find(|s| s.script == camp.marker)
            .expect("listening post");
        let [ox, oy] = zone.maps[camp.map].origin_core.expect("camp origin");
        stops.push((
            i16::try_from(ox + sign.x).expect("camp x"),
            i16::try_from(oy + sign.y).expect("camp y"),
        ));
    }
    let ranger = &pack.data().maps["MnBoundarySafariC01R02"].objects;
    assert!(
        ranger
            .iter()
            .any(|r| r.script == "BWS_QUIET_RETURN_RANGER" && (r.x, r.y) == (39, 3))
    );
    let [ox, oy] = zone.maps["MnBoundarySafariC01R02"]
        .origin_core
        .expect("ranger origin");
    stops.push((
        i16::try_from(ox + 39).expect("ranger x"),
        i16::try_from(oy + 3).expect("ranger y"),
    ));

    let mut costs = BTreeMap::from([(start, 0)]);
    for (x, y) in stops {
        let mut next = BTreeMap::<Point, usize>::new();
        for (at, cost) in costs {
            let leg = distances(tiles, at);
            for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if let Some(&steps) = leg.get(&p)
                    && tiles[&p] != "WATER"
                {
                    let total = cost + steps;
                    let best = next.entry(p).or_insert(total);
                    *best = (*best).min(total);
                }
            }
        }
        assert!(!next.is_empty(), "unreachable stop at {x},{y}");
        costs = next;
    }
    (
        entry.len(),
        water,
        costs.into_values().min().expect("return landing"),
    )
}

#[test]
#[ignore = "set CRYSTAL_INTERIOR_PACK to a built Boundary Waters v02 pack"]
fn the_eastern_channel_connects_all_four_camps_and_the_return_landing() {
    let path = std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Boundary Waters pack");
    let pack = read_verified_compiled_game_pack(path).expect("verified pack");
    let tiles = cells(&pack);
    assert_eq!(clockwise(&pack, &tiles), (8577, 7139, 309));

    // All three channels were already navigable with the old pier drawing.
    // Reachability alone misses a span of timber floating across the lake.
    for (name, x, y) in [
        ("MnBoundarySafariC00R01", 18, 10),
        ("MnBoundarySafariC01R00", 17, 16),
        ("MnBoundarySafariC01R00", 17, 17),
    ] {
        let map = &pack.data().maps[name];
        let id = map.blocks[y * usize::from(map.attributes.width) + x];
        let bank = &pack.data().tilesets[&map.attributes.tileset_name];
        assert_ne!(id, 0x80, "pier fascia at {name} ({x},{y})");
        assert_eq!(bank.collision[&format!("{id:02x}")], ["WATER"; 4]);
    }

    if let Some(path) = std::env::var_os("CRYSTAL_BOUNDARY_BASE") {
        let original = read_verified_compiled_game_pack(path).expect("original pack");
        let old = cells(&original);
        assert_eq!(clockwise(&original, &old), (7521, 6155, 351));
        for (point, kind) in old {
            assert_eq!(tiles.get(&point), Some(&kind), "lost terrain at {point:?}");
        }
    }
}
