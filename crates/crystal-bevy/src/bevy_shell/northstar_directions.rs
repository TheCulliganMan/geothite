//! Minnesota itineraries on the loaded atlas, with optional Glacier Line rides.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::minnesota_atlas_routes::{CONNECTIONS, FairGates, Stop};
use super::minnesota_town_map::TOWNS;

pub(super) struct Guide {
    pub(super) title: String,
    pub(super) subtitle: String,
    pub(super) rows: Vec<String>,
    /// Numbered roads in travel order, including a partial first or last road.
    pub(super) roads: Vec<usize>,
    /// Actual stop cursors traversed, including partial roads and the preserve spur.
    pub(super) path: Vec<usize>,
}

// Town exits in CONNECTIONS order, from planning/minnesota/world.json.
// These are the actual gates, not compass bearings between map markers.
const EXITS: [(char, char); CONNECTIONS.len()] = [
    ('W', 'E'),
    ('W', 'E'),
    ('N', 'S'),
    ('E', 'W'),
    ('N', 'S'),
    ('N', 'S'),
    ('N', 'S'),
    ('N', 'S'),
    ('E', 'W'),
    ('E', 'W'),
    ('N', 'W'),
    ('N', 'E'),
    ('S', 'N'),
    ('W', 'E'),
    ('W', 'E'),
    ('W', 'E'),
    ('N', 'S'),
    ('E', 'W'),
    ('W', 'N'),
    ('E', 'W'),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Town(usize),
    Road(usize),
    Preserve,
    Soudan,
    StateFair(FairGates),
}

impl Place {
    fn at(stop: &Stop) -> Option<Self> {
        if let Some(n) = stop.route {
            return (1..=CONNECTIONS.len())
                .contains(&n)
                .then_some(Self::Road(n));
        }
        if stop.landmark.constant == "LANDMARK_MN_BOUNDARY_SAFARI" {
            return Some(Self::Preserve);
        }
        if let Some(gates) = stop.fair {
            return Some(Self::StateFair(gates));
        }
        if stop.is_soudan() {
            return Some(Self::Soudan);
        }
        TOWNS
            .iter()
            .position(|t| t.0 == stop.landmark.name)
            .map(Self::Town)
    }

    fn touches(self, other: Self) -> bool {
        match (self, other) {
            (Self::Road(n), Self::Town(i)) | (Self::Town(i), Self::Road(n)) => {
                let (a, b) = CONNECTIONS[n - 1];
                i == a || i == b
            }
            (Self::Preserve, Self::Town(i)) | (Self::Town(i), Self::Preserve) => {
                TOWNS[i].0 == "BOUNDARY WATERS"
            }
            _ => side_path(self, other).is_some(),
        }
    }
}

fn side_path(from: Place, to: Place) -> Option<&'static str> {
    use Place::{Road, Soudan, StateFair, Town};
    match (from, to) {
        (Town(i), Soudan) if town(i) == "ELY" => Some("ELY WEST > SOUDAN MINE"),
        (Soudan, Town(i)) if town(i) == "ELY" => Some("EAST PATH > ELY"),
        (Town(i), StateFair(g)) if g.st_paul && town(i) == "ST PAUL" => {
            Some("GATE 5 N > STATE FAIR")
        }
        (StateFair(g), Town(i)) if g.st_paul && town(i) == "ST PAUL" => {
            Some("GATE 5 S > ST PAUL")
        }
        (Road(5), StateFair(g)) if g.route_5 => Some("R05 WEST > STATE FAIR"),
        (StateFair(g), Road(5)) if g.route_5 => Some("EAST GATE > ROUTE 5"),
        _ => None,
    }
}

fn town(i: usize) -> &'static str {
    match TOWNS[i].0 {
        "INTERNATIONAL FALLS" => "INT'L FALLS",
        name => name,
    }
}

fn label(stop: &Stop) -> String {
    let name = stop.landmark.name.replace('_', " ").to_ascii_uppercase();
    let label = match stop.route {
        Some(n) => format!(
            "R{n:02} {}",
            name.replace("NORTHERN ", "N. ")
                .replace(" BORDER LOOP", " LOOP")
        ),
        None => name,
    };
    label.chars().filter(char::is_ascii).take(24).collect()
}

// Roads are vertices too: starting on a route lets either end be first,
// and arriving on one must not require walking all the way to the far town.
fn path(places: &BTreeSet<Place>, from: Place, to: Place) -> Option<Vec<Place>> {
    let mut parent = BTreeMap::from([(from, from)]);
    let mut queue = VecDeque::from([from]);
    while let Some(here) = queue.pop_front() {
        if here == to {
            let mut chain = vec![here];
            let mut cursor = here;
            while cursor != from {
                cursor = parent[&cursor];
                chain.push(cursor);
            }
            chain.reverse();
            return Some(chain);
        }
        for &next in places {
            if here.touches(next)
                && let Entry::Vacant(entry) = parent.entry(next)
            {
                entry.insert(here);
                queue.push_back(next);
            }
        }
    }
    None
}

fn exit(road: usize, from: usize) -> (char, &'static str) {
    let (a, b) = CONNECTIONS[road - 1];
    let (forward, reverse) = EXITS[road - 1];
    if from == a {
        (forward, town(b))
    } else {
        (reverse, town(a))
    }
}

fn itasca_crossing(from: Place, to: Place) -> bool {
    match (from, to) {
        (Place::Town(i), Place::Road(14)) | (Place::Road(14), Place::Town(i)) => {
            town(i) == "LAKE ITASCA"
        }
        _ => false,
    }
}

fn exits(places: &BTreeSet<Place>, here: Place, itasca_gate: bool) -> Vec<String> {
    use Place::{Preserve, Road, Town};
    let mut rows = Vec::new();
    for &next in places {
        if !here.touches(next) {
            continue;
        }
        if let Some(gate) = side_path(here, next) {
            rows.push(gate.into());
            continue;
        }
        rows.push(match (here, next) {
            (Town(i), Road(n)) => {
                let (gate, other) = exit(n, i);
                format!("R{n:02} {gate} > {other}")
            }
            (Road(_), Town(i)) => format!("TO {}", town(i)),
            (Town(_), Preserve) => "NORTH > PRESERVE".into(),
            (Preserve, Town(_)) => "SOUTH > BOUNDARY WATERS".into(),
            _ => continue,
        });
        if itasca_gate && itasca_crossing(here, next) {
            rows.push("R14 VIA ITASCA GATE".into());
        }
    }
    rows
}

fn directions(chain: &[Place], itasca_gate: bool) -> Vec<String> {
    use Place::{Preserve, Road, StateFair, Town};
    let mut rows = Vec::new();
    for (i, pair) in chain.windows(2).enumerate() {
        if let Some(gate) = side_path(pair[0], pair[1]) {
            rows.push(gate.into());
            continue;
        }
        match *pair {
            [Road(n), Town(t)] if i == 0 || matches!(chain[i - 1], StateFair(_)) => {
                rows.push(format!("R{n:02} > {}", town(t)));
            }
            [Town(t), Road(n)] => {
                let (gate, other) = exit(n, t);
                if matches!(chain.get(i + 2), Some(StateFair(_))) {
                    rows.push(format!("R{n:02} {gate} AT {}", town(t)));
                } else if i + 2 == chain.len() {
                    rows.push(format!("R{n:02} {gate} AT {}", town(t)));
                    rows.push(format!("TOWARD {other}"));
                } else {
                    rows.push(format!("R{n:02} {gate} > {other}"));
                }
            }
            [Town(_), Preserve] => rows.push("NORTH VIA PINE ENTRY".into()),
            [Preserve, Town(_)] => rows.push("SOUTH > BOUNDARY WATERS".into()),
            _ => {}
        }
        if itasca_gate && itasca_crossing(pair[0], pair[1]) {
            rows.push("R14 VIA ITASCA GATE".into());
        }
    }
    rows
}

// The station at Staples is a siding on Route 15. A town and its feeder
// road can share a map constant, so resolve the actual atlas cursor first.
const STATIONS: [(&str, &str); 5] = [
    ("DETROIT LAKES", "EVENT_MN_STATION_DETROIT_LAKES_VISITED"),
    ("STAPLES", "EVENT_MN_STATION_STAPLES_VISITED"),
    ("ST CLOUD", "EVENT_MN_STATION_ST_CLOUD_VISITED"),
    ("ST PAUL", "EVENT_MN_STATION_ST_PAUL_VISITED"),
    ("WINONA", "EVENT_MN_STATION_WINONA_VISITED"),
];

/// Prefer an unlocked ride when it saves walking. Keep the full walking
/// directions as an alternative and leave their map highlight intact.
pub(super) fn add_rail(
    trip: &mut Guide,
    stops: &[Stop],
    home_trip: bool,
    visited: impl Fn(&str) -> bool,
) {
    let (Some(&from), Some(&to)) = (trip.path.first(), trip.path.last()) else {
        return;
    };
    let home_only = home_trip && !visited("EVENT_MN_STATION_WINONA_VISITED");
    let open: Vec<_> = STATIONS
        .iter()
        .filter(|&&(name, flag)| visited(flag) || (home_only && name == "WINONA"))
        .filter_map(|&(name, _)| {
            let stop = stops.iter().find(|s| match name {
                "STAPLES" => s.route == Some(15),
                _ => s.route.is_none() && s.landmark.name == name,
            })?;
            Some((name, stop.cursor))
        })
        .collect();
    if open.len() < 2 {
        return;
    }
    // Each walking leg depends on just one station. Compute it once even
    // when several train connections share the same destination.
    let legs = |boarding: bool| {
        open.iter()
            .filter(|&&(name, _)| !(boarding && home_only && name == "WINONA"))
            .filter_map(|&(name, station)| {
                let (a, b) = if boarding {
                    (from, station)
                } else {
                    (station, to)
                };
                let leg = guide(stops, a, b)?;
                (a == b || !leg.path.is_empty()).then_some((name, station, leg))
            })
            .collect::<Vec<_>>()
    };
    let arrivals = legs(false);
    let departures = legs(true);
    let mut best = trip.path.len() - 1;
    let mut ride = None;
    for (board, start, before) in &departures {
        for (alight, end, after) in &arrivals {
            if home_only && *alight == "WINONA" && *board != "ST PAUL" {
                continue;
            }
            let walk = before.path.len().saturating_sub(1) + after.path.len().saturating_sub(1);
            if start != end && walk < best {
                best = walk;
                ride = Some((board, *start, before, alight, *end, after));
            }
        }
    }
    if let Some((board, start, before, alight, end, after)) = ride {
        let mut alternative = Vec::new();
        if from != start {
            alternative.extend(before.rows.iter().cloned());
        }
        alternative.push(format!("TRAIN AT {board}"));
        alternative.push(format!("RIDE TO {alight}"));
        if end != to {
            alternative.extend(after.rows.iter().cloned());
        }
        alternative.push("OR WALK ALL THE WAY".into());
        trip.rows.splice(0..0, alternative);
    }
}

/// Resolves two atlas cursors. An unknown cursor returns None. A legitimate
/// landmark outside the numbered network gets a readable fallback instead.
pub(super) fn guide(stops: &[Stop], here: usize, selected: usize) -> Option<Guide> {
    let start = stops.iter().find(|s| s.cursor == here)?;
    let end = stops.iter().find(|s| s.cursor == selected)?;
    let mut result = Guide {
        title: label(end),
        subtitle: if here == selected {
            "YOU ARE HERE".into()
        } else if let Some(n) = start.route {
            format!("FROM ROUTE {n}")
        } else {
            format!("FROM {}", label(start)).chars().take(24).collect()
        },
        rows: vec!["NO MAPPED ROAD".into()],
        roads: Vec::new(),
        path: Vec::new(),
    };
    let (Some(from), Some(to)) = (Place::at(start), Place::at(end)) else {
        return Some(result);
    };
    let mut places: BTreeSet<_> = stops.iter().filter_map(Place::at).collect();
    let itasca_gate = stops.iter().any(|s| s.itasca_gate);
    if from == to {
        let rows = exits(&places, from, itasca_gate);
        if !rows.is_empty() {
            result.rows = rows;
        }
    } else {
        // The optional border loop involves a ski transfer. Prefer walking
        // via Duluth for through trips, retaining the crossing for the Falls.
        let at_border = |p| {
            matches!(p, Place::Road(20))
                || matches!(p, Place::Town(i) if TOWNS[i].0 == "INTERNATIONAL FALLS")
        };
        let skip_pass = !at_border(from) && !at_border(to) && places.remove(&Place::Road(20));
        let Some(chain) = path(&places, from, to).or_else(|| {
            if !skip_pass {
                return None;
            }
            places.insert(Place::Road(20));
            path(&places, from, to)
        }) else {
            return Some(result);
        };
        result.rows = directions(&chain, itasca_gate);
        result.path = chain
            .iter()
            .filter_map(|place| stops.iter().find(|s| Place::at(s) == Some(*place)))
            .map(|s| s.cursor)
            .collect();
        result.roads = chain
            .into_iter()
            .filter_map(|p| match p {
                Place::Road(n) => Some(n),
                _ => None,
            })
            .collect();
    }
    if result.roads.contains(&20) || to == Place::Road(20) {
        result.rows.push("R20 ASK THE SKI GUIDE".into());
    }
    if result.roads.contains(&19) || to == Place::Road(19) {
        result.rows.push("R19 VIA DETROIT GATE".into());
    }
    if to == Place::Preserve {
        result.rows.push("CHECK IN AT BASECAMP".into());
    }
    if to == Place::Soudan {
        result.rows.push("ENTER THE DRY HOUSE".into());
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::display_metadata::PokegearLandmark;

    fn stop(cursor: usize, name: &str, route: Option<usize>) -> Stop {
        Stop {
            cursor,
            route,
            fair: None,
            itasca_gate: route == Some(14),
            landmark: PokegearLandmark {
                id: 100,
                constant: "LANDMARK_MN_TWIN_CITIES".into(),
                label: "TWIN_CITIES".into(),
                name: name.into(),
                x: 48,
                y: 50,
                region: "JOHTO".into(),
            },
        }
    }

    fn atlas() -> Vec<Stop> {
        // Deliberately overlap caught-location IDs. Only cursors identify
        // distinct road and town markers.
        let mut stops: Vec<_> = TOWNS
            .iter()
            .enumerate()
            .map(|(i, town)| stop(i, town.0, None))
            .collect();
        for n in 1..=CONNECTIONS.len() {
            stops.push(stop(100 + n, "NORTHERN LAKE CIRCUIT", Some(n)));
        }
        let mut preserve = stop(200, "BOUNDARY PRESERVE", None);
        preserve.landmark.constant = "LANDMARK_MN_BOUNDARY_SAFARI".into();
        stops.push(preserve);
        let mut fair = stop(201, "STATE FAIR", None);
        fair.fair = Some(FairGates {
            st_paul: true,
            route_5: false,
        });
        stops.push(fair);
        stops
    }

    #[test]
    fn soudan_is_a_walking_branch_from_ely_in_both_directions() {
        let mut stops = atlas();
        stops.push(stop(202, "SOUDAN BATTLE MINE", None));
        let approach = guide(&stops, 113, 202).expect("Route 13 to Soudan");
        assert_eq!(approach.path, [113, 13, 202]);
        assert_eq!(
            approach.rows,
            ["R13 > ELY", "ELY WEST > SOUDAN MINE", "ENTER THE DRY HOUSE"]
        );
        let back = guide(&stops, 202, 13).expect("return to Ely");
        assert_eq!(back.rows, ["EAST PATH > ELY"]);
    }

    #[test]
    fn state_fair_walks_use_the_installed_gate_in_each_direction() {
        let mut stops = atlas();
        let enter = guide(&stops, 4, 201).expect("St Paul to the fair");
        assert_eq!(enter.path, [4, 201]);
        assert_eq!(enter.rows, ["GATE 5 N > STATE FAIR"]);
        let exits = guide(&stops, 201, 201).expect("fair gates");
        assert_eq!(exits.rows, ["GATE 5 S > ST PAUL"]);
        let inbound = guide(&stops, 105, 201).expect("Route 5 to the fair");
        assert_eq!(inbound.path, [105, 3, 104, 4, 201]);
        assert_eq!(
            inbound.rows,
            ["R05 > MINNEAPOLIS", "R04 E > ST PAUL", "GATE 5 N > STATE FAIR"]
        );
        let outbound = guide(&stops, 201, 5).expect("fair to St Cloud");
        assert_eq!(outbound.path, [201, 4, 104, 3, 105, 5]);
        assert_eq!(
            outbound.rows,
            ["GATE 5 S > ST PAUL", "R04 W > MINNEAPOLIS", "R05 N > ST CLOUD"]
        );
        let gates = stops.iter_mut().find_map(|s| s.fair.as_mut()).expect("fair");
        gates.st_paul = false;
        let disconnected = guide(&stops, 105, 201).expect("no Gate 5");
        assert!(disconnected.path.is_empty());
        assert_eq!(disconnected.rows, ["NO MAPPED ROAD"]);
    }

    #[test]
    fn older_road_only_packs_use_their_installed_connection() {
        let mut stops = atlas();
        let gates = stops.iter_mut().find_map(|s| s.fair.as_mut()).expect("fair");
        gates.st_paul = false;
        gates.route_5 = true;
        let inbound = guide(&stops, 4, 201).expect("from St Paul");
        assert_eq!(inbound.path, [4, 104, 3, 105, 201]);
        let outbound = guide(&stops, 201, 5).expect("to St Cloud");
        assert_eq!(outbound.rows, ["EAST GATE > ROUTE 5", "R05 > ST CLOUD"]);
    }

    #[test]
    fn only_the_lake_end_of_route_14_uses_itasca_gate() {
        let stops = atlas();
        let west = guide(&stops, 8, 119).expect("Bemidji to Route 19");
        assert_eq!(west.path, [8, 114, 14, 119]);
        assert_eq!(&west.rows[..2], ["R14 W > LAKE ITASCA", "R14 VIA ITASCA GATE"]);
        let east = guide(&stops, 119, 8).expect("Route 19 to Bemidji");
        assert_eq!(east.path, [119, 14, 114, 8]);
        assert_eq!(&east.rows[1..3], ["R14 E > BEMIDJI", "R14 VIA ITASCA GATE"]);
        let local = guide(&stops, 14, 14).expect("lake exits");
        assert_eq!(
            local.rows,
            ["R14 E > BEMIDJI", "R14 VIA ITASCA GATE", "R19 W > DETROIT LAKES"]
        );
        let road = guide(&stops, 114, 8).expect("Route 14 to Bemidji");
        assert_eq!(road.rows, ["R14 > BEMIDJI"]);
    }

    #[test]
    fn directions_choose_the_near_end_and_use_real_town_exits() {
        let stops = atlas();
        let west = guide(&stops, 0, 2).expect("Winona to Mankato");
        assert_eq!(west.roads, [1, 2]);
        assert_eq!(west.rows, ["R01 W > ROCHESTER", "R02 W > MANKATO"]);
        let east = guide(&stops, 102, 101).expect("Farm Road to Driftless Trail");
        assert_eq!(east.roads, [2, 1]);
        assert_eq!(east.path, [102, 1, 101]);
        assert_eq!(
            east.rows,
            ["R02 > ROCHESTER", "R01 E AT ROCHESTER", "TOWARD WINONA"]
        );
        let local = guide(&stops, 104, 104).expect("on Route 4");
        assert!(local.roads.is_empty());
        assert_eq!(local.rows, ["TO MINNEAPOLIS", "TO ST PAUL"]);
        let junction = guide(&stops, 6, 6).expect("Brainerd exits");
        assert_eq!(junction.rows.len(), 4);
        assert!(junction.rows.contains(&"R15 W > DETROIT LAKES".to_owned()));
    }

    #[test]
    fn train_requires_visited_stops_and_leaves_the_walk_available() {
        let stops = atlas();
        let mut trip = guide(&stops, 4, 5).expect("St Paul to St Cloud");
        let path = trip.path.clone();
        add_rail(&mut trip, &stops, false, |flag| flag.contains("ST_PAUL"));
        assert_eq!(trip.rows.len(), 2);
        add_rail(&mut trip, &stops, false, |_| true);
        assert_eq!(trip.rows[0..2], ["TRAIN AT ST PAUL", "RIDE TO ST CLOUD"]);
        assert_eq!(trip.path, path);
        assert!(trip.rows.last().is_some_and(|last| last.contains("R05")));
        let mut trip = guide(&stops, 0, 115).expect("Winona to Staples");
        add_rail(&mut trip, &stops, false, |_| true);
        assert_eq!(trip.rows[1], "RIDE TO STAPLES");
    }

    #[test]
    fn town_visit_only_adds_the_ride_home_from_union_depot() {
        let stops = atlas();
        let mut home = guide(&stops, 4, 0).expect("St Paul to Winona");
        add_rail(&mut home, &stops, true, |flag| flag.contains("ST_PAUL"));
        assert_eq!(home.rows[..2], ["TRAIN AT ST PAUL", "RIDE TO WINONA"]);
        for (from, to, hall) in [(0, 4, "ST_PAUL"), (5, 0, "ST_CLOUD")] {
            let mut trip = guide(&stops, from, to).expect("walking route");
            let walk = trip.rows.clone();
            add_rail(&mut trip, &stops, true, |flag| flag.contains(hall));
            assert_eq!(trip.rows, walk);
        }
    }

    #[test]
    fn through_travel_avoids_the_ski_transfer_and_reaches_the_preserve() {
        let stops = atlas();
        let preserve = guide(&stops, 8, 200).expect("Bemidji to Preserve");
        assert_eq!(preserve.roads, [9, 10, 11, 12]);
        assert_eq!(
            preserve.rows.last().expect("admission note"),
            "CHECK IN AT BASECAMP"
        );
        let falls = guide(&stops, 17, 12).expect("Falls to Boundary Waters");
        assert_eq!(falls.roads, [20]);
        assert!(falls.rows.iter().any(|row| row.contains("GUIDE")));
    }

    #[test]
    fn incomplete_catalog_does_not_invent_a_road() {
        let mut stops = atlas();
        stops.retain(|stop| stop.route != Some(1));
        let trip = guide(&stops, 0, 1).expect("disconnected towns");
        assert!(trip.roads.is_empty());
        assert_eq!(trip.rows, ["NO MAPPED ROAD"]);
        assert!(guide(&stops, 0, 101).is_none());
    }

    #[test]
    fn every_pair_has_an_itinerary_that_fits_the_lcd() {
        let stops = atlas();
        for start in &stops {
            for end in &stops {
                let trip = guide(&stops, start.cursor, end.cursor).expect("known pair");
                assert!(!trip.rows.is_empty());
                assert_ne!(trip.rows[0], "NO MAPPED ROAD");
                for row in [&trip.title, &trip.subtitle].into_iter().chain(&trip.rows) {
                    assert!(row.is_ascii() && row.len() <= 24, "invalid LCD line: {row}");
                }
            }
        }
    }
}
