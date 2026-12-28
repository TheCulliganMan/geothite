//! Read-only native graph evidence. Gate-room endpoints are resolved, not
//! discarded as "rooms". No gate flag is granted, and no campaign is played.
use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::state::GameState;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::WarpTrigger;
use serde_json::{Value, json};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

#[path = "../../guide_geometry.rs"]
mod geometry;

type Pt = (i16, i16);
type Graph = BTreeMap<Pt, Vec<Pt>>;

fn xy(v: &Value, a: &str, b: &str) -> Pt {
    (v[a].as_i64().unwrap() as i16, v[b].as_i64().unwrap() as i16)
}
fn add(a: Pt, b: Pt) -> Pt {
    (a.0 + b.0, a.1 + b.1)
}

fn resolve_warp(
    data: &GameDataSet,
    name: &str,
    warp: &crystal_core::map::WarpEvent,
) -> Result<(String, Pt, u8)> {
    let m = &data.maps[name];
    let map = data.overworld_map(name)?;
    let tiles = data.tileset_collision(&m.attributes.tileset_name)?;
    let tile = TilePosition::new(i16::try_from(warp.x)?, i16::try_from(warp.y)?);
    let permission = sample_collision(&map, &tiles, tile)
        .context("warp collision")?
        .permission;
    let tr = data.resolve_warp_transition(&WarpTrigger {
        map_name: name.into(),
        tile,
        permission,
        warp: warp.clone(),
    })?;
    let arrival = data.player_warp_arrival(&GameState::default(), &tr)?;
    Ok((
        tr.destination.map_name,
        (arrival.tile.x, arrival.tile.y),
        permission,
    ))
}

fn shortest(
    g: &Graph,
    occ: &BTreeSet<Pt>,
    warp: &BTreeSet<Pt>,
    from: &BTreeSet<Pt>,
    to: &BTreeSet<Pt>,
) -> Option<Vec<Pt>> {
    let mut q = VecDeque::new();
    let mut parent = BTreeMap::new();
    for &p in from {
        if g.contains_key(&p) && !occ.contains(&p) {
            q.push_back(p);
            parent.insert(p, None);
        }
    }
    while let Some(p) = q.pop_front() {
        if to.contains(&p) {
            let mut path = vec![p];
            while let Some(prev) = parent[path.last().unwrap()] {
                path.push(prev);
            }
            path.reverse();
            return Some(path);
        }
        if warp.contains(&p) && !from.contains(&p) {
            continue;
        }
        for &n in &g[&p] {
            if g.contains_key(&n) && !occ.contains(&n) && !parent.contains_key(&n) {
                parent.insert(n, Some(p));
                q.push_back(n);
            }
        }
    }
    None
}

/// Least number of distinct trainers at their initial native sight sample.
/// This intentionally does NOT prove a player can avoid moving trainers.
fn min_initial(
    g: &Graph,
    occ: &BTreeSet<Pt>,
    warp: &BTreeSet<Pt>,
    sight: &BTreeMap<Pt, u64>,
    from: &BTreeSet<Pt>,
    to: &BTreeSet<Pt>,
) -> Option<(u32, usize)> {
    let mut q = BinaryHeap::new();
    let mut seen: BTreeMap<Pt, Vec<(u64, usize)>> = BTreeMap::new();
    for &p in from {
        if g.contains_key(&p) && !occ.contains(&p) {
            let b = *sight.get(&p).unwrap_or(&0);
            seen.entry(p).or_default().push((b, 0));
            q.push(Reverse((b.count_ones(), 0, p, b)));
        }
    }
    while let Some(Reverse((count, d, p, b))) = q.pop() {
        if !seen[&p].contains(&(b, d)) {
            continue;
        }
        if to.contains(&p) {
            return Some((count, d));
        }
        if warp.contains(&p) && !from.contains(&p) {
            continue;
        }
        for &n in &g[&p] {
            if !g.contains_key(&n) || occ.contains(&n) {
                continue;
            }
            let nb = b | sight.get(&n).copied().unwrap_or(0);
            let s = seen.entry(n).or_default();
            if s.iter().any(|&(x, l)| x & nb == x && l <= d + 1) {
                continue;
            }
            s.retain(|&(x, l)| !(x & nb == nb && d + 1 <= l));
            s.push((nb, d + 1));
            q.push(Reverse((nb.count_ones(), d + 1, n, nb)));
        }
    }
    None
}

fn audit(data: &GameDataSet, manifest: &Value, id: &str, ends: &[&str]) -> Result<Value> {
    let view = manifest["maps"]
        .as_array()
        .context("maps")?
        .iter()
        .find(|m| m["id"] == id)
        .context("numbered route")?;
    let origins: BTreeMap<String, Pt> = view["sections"]
        .as_array()
        .context("sections")?
        .iter()
        .map(|s| (s["map"].as_str().unwrap().to_owned(), xy(s, "x", "y")))
        .collect();
    let mut g = Graph::new();
    let mut occ = BTreeSet::new();
    let mut warp = BTreeSet::new();
    let mut sight = BTreeMap::<Pt, u64>::new();
    let mut arrival = BTreeMap::<String, BTreeSet<Pt>>::new();
    let mut exit = BTreeMap::<String, BTreeSet<Pt>>::new();
    let mut links = Vec::new();
    let mut edges = Vec::new();
    let mut jumps = Vec::new();
    let mut trainer_index = 0;
    for (name, &o) in &origins {
        let m = &data.maps[name];
        let raw = geometry::room(data, name)?;
        let width = raw["width"].as_u64().unwrap() as usize;
        for (y, row) in raw["rows"].as_array().unwrap().iter().enumerate() {
            let row = row.as_str().unwrap();
            for x in 0..width {
                let mask = u8::from_str_radix(&row[x * 4 + 2..x * 4 + 4], 16)?;
                if mask & 16 == 0 {
                    continue;
                }
                let p = add(o, (x as i16, y as i16));
                g.insert(
                    p,
                    [(0, -1), (1, 0), (0, 1), (-1, 0)]
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, d)| (mask & (1 << i) != 0).then_some(add(p, d)))
                        .collect(),
                );
            }
        }
        for j in raw["jumps"].as_array().unwrap() {
            let p: [i16; 4] = serde_json::from_value(j.clone())?;
            jumps.push((add(o, (p[0], p[1])), add(o, (p[2], p[3]))));
        }
        for seam in raw["seams"].as_array().unwrap() {
            let dest = seam["to"].as_str().unwrap();
            let p = add(o, xy(seam, "x", "y"));
            if let Some(&d) = origins.get(dest) {
                edges.push((p, add(d, xy(seam, "toX", "toY"))));
            } else if ends.contains(&dest) {
                exit.entry(dest.into()).or_default().insert(p);
                links.push(json!({"kind":"seam","route":name,"local":xy(seam,"x","y"),
                                   "external":dest,"landing":xy(seam,"toX","toY")}));
            }
        }
        for w in &m.events.warps {
            if w.target_warp_id < 1 {
                warp.insert(add(o, (w.x as i16, w.y as i16)));
                continue;
            }
            let (dest, landing, permission) = resolve_warp(data, name, w)?;
            // A passive floor landing does not consume a walking edge.
            if permission != permissions::FLOOR {
                let p = add(o, (w.x as i16, w.y as i16));
                warp.insert(p);
                if ends.contains(&dest.as_str()) {
                    exit.entry(dest.clone()).or_default().insert(p);
                    links.push(json!({"kind":"warp","route":name,"local":[w.x,w.y],
                                      "external":dest,"landing":landing,"warpIndex":w.index}));
                }
            }
        }
        for (a, v) in m.objects.iter().zip(raw["actors"].as_array().unwrap()) {
            occ.insert(add(o, (a.x as i16, a.y as i16)));
            if a.object_type == "OBJECTTYPE_TRAINER" {
                ensure!(trainer_index < 64, "trainer bitset exceeds capacity");
                let b = 1u64 << trainer_index;
                trainer_index += 1;
                for r in v["sight"].as_array().unwrap() {
                    let p: [i16; 2] = serde_json::from_value(r.clone())?;
                    *sight.entry(add(o, (p[0], p[1]))).or_default() |= b;
                }
            }
        }
    }
    // Inbound seams are resolved from the actual EXTERNAL map rather than
    // assuming a reciprocal exit has the same player landing.
    for &external in ends {
        let m = &data.maps[external];
        let raw = geometry::room(data, external)?;
        for s in raw["seams"].as_array().unwrap() {
            if let Some(&o) = origins.get(s["to"].as_str().unwrap()) {
                arrival
                    .entry(external.into())
                    .or_default()
                    .insert(add(o, xy(s, "toX", "toY")));
            }
        }
        for w in &m.events.warps {
            if w.target_warp_id < 1 {
                continue;
            }
            let (dest, p, _) = resolve_warp(data, external, w)?;
            if let Some(&o) = origins.get(&dest) {
                arrival
                    .entry(external.into())
                    .or_default()
                    .insert(add(o, p));
                links.push(
                    json!({"kind":"inboundWarp","external":external,"local":[w.x,w.y],
                                  "route":dest,"landing":p,"warpIndex":w.index}),
                );
            }
        }
        ensure!(
            arrival.get(external).is_some_and(|s| !s.is_empty()),
            "{id} no inbound {external}"
        );
        ensure!(
            exit.get(external).is_some_and(|s| !s.is_empty()),
            "{id} no outbound {external}"
        );
    }
    for (a, b) in edges {
        g.get_mut(&a).context("seam origin")?.push(b);
    }
    let mut ledge = g.clone();
    for (a, b) in jumps {
        ledge.get_mut(&a).context("ledge origin")?.push(b);
    }
    let mut pairs = Vec::new();
    let mut paths = BTreeSet::new();
    for &a in ends {
        for &b in ends {
            if a == b {
                continue;
            }
            let from = &arrival[a];
            let to = &exit[b];
            let p = shortest(&g, &occ, &warp, from, to)
                .or_else(|| shortest(&ledge, &occ, &warp, from, to))
                .with_context(|| format!("{id} no dry directed crossing {a} -> {b}"))?;
            let initial = min_initial(&ledge, &occ, &warp, &sight, from, to)
                .context("minimum initial rays")?;
            let ordinary = shortest(&g, &occ, &warp, from, to).map(|p| p.len() - 1);
            paths.extend(p.iter().copied());
            pairs.push(json!({"from":a,"to":b,"ordinarySteps":ordinary,
                              "shortestWithLedgeFallback":p.len()-1,
                              "minInitialSampleRays":initial.0,"stepsAtMinInitialRays":initial.1,
                              "path":p}));
        }
    }
    // Sample actual native idle scheduler at one real shortest-path tile per
    // moving trainer, nearest its authored post. This is observed evidence,
    // not an exhaustive adversarial time-dependent movement graph.
    let mut phases = Vec::new();
    if matches!(id, "route-12" | "route-13") {
        for (name, &o) in &origins {
            let m = &data.maps[name];
            for a in &m.objects {
                if a.object_type != "OBJECTTYPE_TRAINER"
                    || !["PATROL", "WALK_", "SPIN"]
                        .iter()
                        .any(|s| a.spritemovedata.contains(*s))
                {
                    continue;
                }
                let Some(p) = paths
                    .iter()
                    .filter(|p| {
                        p.0 >= o.0
                            && p.1 >= o.1
                            && p.0 < o.0 + m.attributes.width as i16 * 2
                            && p.1 < o.1 + m.attributes.height as i16 * 2
                    })
                    .min_by_key(|p| (p.0 - o.0 - a.x as i16).abs() + (p.1 - o.1 - a.y as i16).abs())
                    .copied()
                else {
                    continue;
                };
                let tile = TilePosition::new(p.0 - o.0, p.1 - o.1);
                let Some(key) = a.object_identifier.as_deref() else {
                    continue;
                };
                let mut s = data.overworld_session(name, tile, 0)?;
                s.begin_map_object_setup();
                s.finish_map_object_setup()?;
                let mut poses = BTreeSet::new();
                let mut spotted = 0;
                for frame in 0..=512 {
                    s.frame = frame;
                    if frame > 0 {
                        s.advance_autonomous_objects_with_rng(None)?;
                    }
                    let t = s.object_runtime_tile_by_id(key)?;
                    let facing = format!("{:?}", s.object_facings.get(key));
                    poses.insert((t.x, t.y, facing));
                    if s.check_trainer_sight_checked_with_filter(|actor| actor.script == a.script)?
                        .is_some()
                    {
                        spotted += 1;
                    }
                }
                phases.push(
                    json!({"map":name,"trainer":a.script,"movement":a.spritemovedata,
                                  "probe":[tile.x,tile.y],"frames":513,"spottedFrames":spotted,
                                  "observedPoses":poses}),
                );
            }
        }
        ensure!(
            !phases.is_empty(),
            "{id} missing moving trainer phase probes"
        );
    }
    Ok(
        json!({"route":id,"trainerCount":trainer_index,"resolvedLinks":links,
              "crossings":pairs,"motionProbes":phases}),
    )
}

#[test]
#[ignore = "requires CRYSTAL_GYM_TEST_PACK and NORTHSTAR_ROUTE_GRAPH_METADATA"]
fn route_graph_gated_endpoints_and_native_patrol_evidence() -> Result<()> {
    let (_, r, _) = super::minnesota_gyms::load();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Value = serde_json::from_slice(&std::fs::read(
        repo.join("web-client/explorer/manifest.json"),
    )?)?;
    let mut rows = Vec::new();
    for (id, ends) in [
        (
            "route-12",
            &["MnBoundaryWaters", "MnMaraisCedarApproach", "MnR13C00R00"][..],
        ),
        (
            "route-13",
            &["MnBoundaryWaters", "MnR12C00R01", "MnEly"][..],
        ),
        ("route-14", &["MnItascaGatehouse", "MnBemidji"][..]),
        ("route-19", &["MnLakeItasca", "MnR19DetroitGate"][..]),
    ] {
        rows.push(audit(r.data(), &manifest, id, ends)?);
    }
    let report = json!({"packContent":r.pack_identity().content_hash,"routes":rows,
        "scope":"Dry route graph only; gate exits resolve actual native warp addresses, not permission to cross story barriers. Initial sampled sight is not total avoidability. 513 stationary idle frames per native moving trainer are observation, not proof of every dynamic path."});
    std::fs::write(
        std::env::var("NORTHSTAR_ROUTE_GRAPH_METADATA")?,
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_GYM_TEST_PACK and the native Gunflint bog candidate"]
fn route12_bog_native_crossings_preserve_pressure_rewards_and_saves() -> Result<()> {
    use crystal_core::state::OverworldMemory;
    use crystal_core::world::{map::Direction, movement::MovementMode};
    const MAP: &str = "MnR12C00R01";
    const PATCH: &[(usize, usize, u16, u16)] = &[
        (7, 3, 0x3d, 0x6e),
        (6, 4, 0x36, 0x70),
        (7, 4, 0x36, 0x71),
        (6, 5, 0x3c, 0x6f),
        (7, 5, 0x3c, 0x72),
        (20, 4, 0x3c, 0x6d),
        (21, 4, 0x36, 0x71),
        (24, 3, 0x36, 0x6e),
        (24, 4, 0x36, 0x72),
        (25, 4, 0x36, 0x70),
    ];
    let (_, runtime, _) = super::minnesota_gyms::load();
    let data = runtime.data();
    let mut old = data.clone();
    let map = &data.maps[MAP];
    // The exact preimage of these ten source blocks, with every other
    // native object, trigger, collision, warp and actor state left identical.
    let prior = old.maps.get_mut(MAP).context("original portage")?;
    for &(x, y, from, to) in PATCH {
        assert_eq!(map.blocks[y * 32 + x], to);
        prior.blocks[y * 32 + x] = from;
    }
    assert_eq!(prior.events, map.events);
    assert_eq!(prior.objects, map.objects);
    assert_eq!(prior.attributes, map.attributes);
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Value = serde_json::from_slice(&std::fs::read(
        repo.join("web-client/explorer/manifest.json"),
    )?)?;
    let ends = ["MnBoundaryWaters", "MnMaraisCedarApproach", "MnR13C00R00"];
    let before = audit(&old, &manifest, "route-12", &ends)?;
    let after = audit(data, &manifest, "route-12", &ends)?;
    for (a, b) in before["crossings"]
        .as_array()
        .unwrap()
        .iter()
        .zip(after["crossings"].as_array().unwrap())
    {
        assert_eq!(a["from"], b["from"]);
        assert_eq!(a["to"], b["to"]);
        let steps = a["ordinarySteps"]
            .as_u64()
            .context("original dry crossing")?;
        let new = b["ordinarySteps"].as_u64().context("new dry crossing")?;
        assert!(new >= steps, "shortened crossing {a} -> {b}");
        assert!(
            b["minInitialSampleRays"].as_u64().unwrap()
                >= a["minInitialSampleRays"].as_u64().unwrap(),
            "removed initial trainer pressure"
        );
        if [a["from"].as_str().unwrap(), a["to"].as_str().unwrap()]
            .contains(&"MnMaraisCedarApproach")
            && [a["from"].as_str().unwrap(), a["to"].as_str().unwrap()].contains(&"MnR13C00R00")
        {
            assert!(
                new >= steps + 10,
                "main portage should be meaningfully longer"
            );
        }
    }
    // Every changed footprint is recoverable without modifying the rest of
    // the serialized game state. Treat an old save on a new tree as migration,
    // never a reason to move unaffected checkpoints.
    let live = data.overworld_map(MAP)?;
    let tiles = data.tileset_collision(&map.attributes.tileset_name)?;
    for &(x, y, _, _) in PATCH {
        for dx in 0..2 {
            for dy in 0..2 {
                let mut state = GameState::reset_wram_for_new_game();
                let original = TilePosition::new((2 * x + dx) as i16, (2 * y + dy) as i16);
                state.overworld = OverworldMemory::Active {
                    map_name: MAP.into(),
                    tile: original,
                    facing: Direction::Right,
                    mode: MovementMode::Normal,
                };
                let mut expected = state.clone();
                data.restore_route12_bog_shore_landing(&mut state);
                let (name, land, facing, mode) = state
                    .overworld
                    .snapshot_identity()
                    .context("old save landing")?;
                assert_eq!(name, MAP);
                assert_ne!(land, original);
                assert_eq!(facing, Direction::Right);
                assert_eq!(mode, MovementMode::Normal);
                assert_eq!(
                    sample_collision(&live, &tiles, land)
                        .context("safe landing")?
                        .permission,
                    permissions::FLOOR
                );
                expected.overworld = state.overworld.clone();
                assert_eq!(state, expected, "save migration changed unrelated state");
                let once = state.clone();
                data.restore_route12_bog_shore_landing(&mut state);
                assert_eq!(state, once, "save repair is idempotent");
            }
        }
    }
    // All old actors and native interactions keep their exact placement and
    // occupied cells; check that the original south item approach is still
    // dry and physically adjacent to the historic berry ball.
    let camp = map
        .objects
        .iter()
        .find(|a| a.script == "MN_INLAND_CAMP_SUPPLY")
        .context("camp berries")?;
    assert_eq!((camp.x, camp.y), (51, 5));
    assert_eq!(
        sample_collision(&live, &tiles, TilePosition::new(51, 6))
            .context("camp approach")?
            .permission,
        permissions::FLOOR
    );
    let repel = map
        .objects
        .iter()
        .find(|a| a.script == "MN_R12_ITEM_03")
        .context("Max Repel")?;
    assert_eq!((repel.x, repel.y), (3, 7));
    let upper = &data.maps["MnR12C00R00"];
    assert!(
        upper
            .script_field_pickups
            .iter()
            .any(|p| p.source_script == "MN_OFFSHOOT_NORTH_CEDAR_MARKER"
                && p.item_id.as_deref() == Some("RARE_CANDY"))
    );
    assert_eq!(upper.events.warps, old.maps["MnR12C00R00"].events.warps);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_GYM_TEST_PACK and the native Iron Range seams"]
fn route9_iron_seams_preserve_real_crossings_and_trainers() -> Result<()> {
    use crystal_core::input::GameButton;
    use crystal_core::state::OverworldMemory;
    use crystal_core::world::{map::Direction, movement::MovementMode};
    const PATCH: &[(&str, &str, &[usize])] = &[
        ("MnR09C00R00", "MnR09C00R01", &[24, 25, 28, 29, 30]),
        ("MnR09C01R00", "MnR09C01R01", &[2, 4, 10, 11]),
    ];
    let (root, runtime, _) = super::minnesota_gyms::load();
    let data = runtime.data();
    let mut old = data.clone();
    for &(north, south, cols) in PATCH {
        let m = &data.maps[north];
        let prior = old.maps.get_mut(north).context("original seam")?;
        for &col in cols {
            assert_eq!(m.blocks[23 * 32 + col], 0xbb);
            prior.blocks[23 * 32 + col] = 0x02;
        }
        assert_eq!(m.events, prior.events);
        assert_eq!(m.objects, prior.objects);
        assert_eq!(m.attributes, prior.attributes);
        assert_eq!(m.scripts, prior.scripts);
        let before = geometry::room(&old, north)?;
        let after = geometry::room(data, north)?;
        let destination = geometry::room(data, south)?;
        assert_eq!(before["actors"], after["actors"]);
        assert_eq!(before["encounters"], after["encounters"]);
        let removed = |s: &Value| {
            s["direction"] == "south"
                && s["y"] == 47
                && cols.contains(&(s["x"].as_u64().unwrap() as usize / 2))
        };
        let expected: Vec<_> = before["seams"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| !removed(s))
            .cloned()
            .collect();
        assert_eq!(after["seams"], json!(expected));
        assert_eq!(
            before["seams"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| removed(s))
                .count(),
            cols.len() * 2
        );
        for &col in cols {
            for x in (col * 2)..(col * 2 + 2) {
                for (row, raw, role) in [
                    (47, &before, "00"),
                    (47, &after, "07"),
                    (46, &after, "00"),
                    (0, &destination, "07"),
                ] {
                    assert_eq!(&raw["rows"][row].as_str().unwrap()[x * 4..x * 4 + 2], role);
                }
                let mut state = GameState::reset_wram_for_new_game();
                state.overworld = OverworldMemory::Active {
                    map_name: north.into(),
                    tile: TilePosition::new(x as i16, 47),
                    facing: Direction::Down,
                    mode: MovementMode::Normal,
                };
                let mut expected_state = state.clone();
                expected_state.overworld = OverworldMemory::Active {
                    map_name: north.into(),
                    tile: TilePosition::new(x as i16, 46),
                    facing: Direction::Down,
                    mode: MovementMode::Normal,
                };
                data.restore_route9_iron_seam_landing(&mut state);
                assert_eq!(state, expected_state);
                data.restore_route9_iron_seam_landing(&mut state);
                assert_eq!(state, expected_state);
            }
        }
        // The real engine must stop at the visibly forested former exit.
        let x = (cols[0] * 2) as i16;
        let mut c = super::interior_life::fixture(&root, &runtime, north, (x, 46));
        for _ in 0..4 {
            super::winona::press(&mut c, GameButton::Down);
        }
        let actual = c.snapshot()?.overworld;
        assert_eq!(
            (actual.map_name.as_str(), actual.tile.x, actual.tile.y),
            (north, x, 46)
        );
    }
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Value = serde_json::from_slice(&std::fs::read(
        repo.join("web-client/explorer/manifest.json"),
    )?)?;
    let ends = ["MnBemidji", "MnGrandRapids"];
    let a = audit(&old, &manifest, "route-9", &ends)?;
    let b = audit(data, &manifest, "route-9", &ends)?;
    assert_eq!(a["trainerCount"], b["trainerCount"]);
    for (a, b) in a["crossings"]
        .as_array()
        .unwrap()
        .iter()
        .zip(b["crossings"].as_array().unwrap())
    {
        assert_eq!(a["from"], b["from"]);
        assert_eq!(a["to"], b["to"]);
        assert_eq!(
            a["shortestWithLedgeFallback"], b["shortestWithLedgeFallback"],
            "real route passage changed"
        );
        assert_eq!(a["ordinarySteps"], b["ordinarySteps"]);
        assert_eq!(a["minInitialSampleRays"], b["minInitialSampleRays"]);
    }
    // The genuine east-side north/south path remains usable in both directions.
    let mut c = super::interior_life::fixture(&root, &runtime, "MnR09C01R00", (24, 47));
    super::winona::travel(&mut c, GameButton::Down, "MnR09C01R01", (24, 0));
    super::winona::travel(&mut c, GameButton::Up, "MnR09C01R00", (24, 47));
    // The lower corner is also a genuine perpendicular crossing: never seal it.
    let a = geometry::room(data, "MnR09C00R00")?;
    let b = geometry::room(data, "MnR09C01R00")?;
    assert!(
        a["seams"].as_array().unwrap().contains(
            &json!({"x":63,"y":47,"to":"MnR09C01R00","toX":0,"toY":47,"direction":"east"})
        )
    );
    assert!(
        b["seams"].as_array().unwrap().contains(
            &json!({"x":0,"y":47,"to":"MnR09C00R00","toX":63,"toY":47,"direction":"west"})
        )
    );
    Ok(())
}
