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
