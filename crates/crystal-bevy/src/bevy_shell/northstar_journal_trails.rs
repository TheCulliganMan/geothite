//! A route is stamped on receipt of the hidden item, even on a return visit.
//! Neither clearing a gate nor standing on the trail counts as a discovery.

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::TRAILS;

use super::super::minnesota_atlas_routes::endpoints;
use super::Landscape::{City, Harbor, Pines};
use super::{Entry, Road, Section, note};

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|id| id == TRAILS)
}

// Short, spoiler-free versions of the gated-path place names, in atlas order.
const ROUTES: [(&str, &str); 20] = [
    ("DRIFTLESS ORCHARD", "CUT"),
    ("WEST FARM HEDGEROW", "CUT"),
    ("FISHING COTTAGE PINES", "CUT"),
    ("RIVERSIDE ROSE WALK", "ROCK SMASH"),
    ("UPPER BLUFF", "CUT"),
    ("NORTHEAST THICKET", "CUT"),
    ("LEECH LAKE SOUTH BANK", "ROCK SMASH"),
    ("WEST LAKES GROVE", "CUT"),
    ("NORTH RANGE SHELF", "ROCK SMASH"),
    ("EAST OF THE MINE", "ROCK SMASH"),
    ("NORTH SHORE CEDARS", "CUT"),
    ("GUNFLINT SNOWBANK", "CUT"),
    ("LEAGUE RIDGE", "ROCK SMASH"),
    ("ITASCA OXBOW", "ROCK SMASH"),
    ("SHINER NARROWS", "CUT"),
    ("LOW BANK SOUTH BEND", "ROCK SMASH"),
    ("SOUTH OF THE FALLS", "CUT"),
    ("MILLE LACS WEST GROVE", "ROCK SMASH"),
    ("PRAIRIE SHELTERBELT", "CUT"),
    ("TAMARACK PORTAGE", "ROCK SMASH"),
];

const OUTCOMES: [(&str, &str); 12] = [
    ("PRAIRIE NOTEBOOK", "EVENT_MN_PRAIRIE_NOTEBOOK"),
    ("PRINT SHOP MAIL", "EVENT_MN_MP_PRINT_MAIL_DELIVERED"),
    ("RADIO REPORT", "EVENT_MN_SERA_RADIO_REPORTED"),
    ("LAKE SURVEY", "EVENT_MN_LAKE_OBSERVATIONS_REWARDED"),
    ("ST PAUL QUIZ", "EVENT_MN_SPX_QUIZ_REWARDED"),
    ("FAIR PASSPORT", "EVENT_MN_FAIR_PRIZE_CLAIMED"),
    ("FAIR ENCORE", "EVENT_MN_FAIR_ENCORE"),
    ("LEAGUE TITLE", "EVENT_MN_LEAGUE_CHAMPION"),
    ("DEPOT", "EVENT_MN_DEPOT_CLEARED"),
    ("LIGHTHOUSE", "EVENT_MN_LIGHTHOUSE_SIGNAL"),
    ("DISPATCH RESCUE", "EVENT_MN_ICE_CAPTIVE_RESCUED"),
    ("SURVEY RESTORED", "EVENT_MN_SURVEY_RESTORED"),
];

pub(super) const PATHS: usize = ROUTES.len();
pub(super) const PAGES: usize = PATHS + OUTCOMES.len() / 4;

pub(super) fn results(marks: &[bool], leaf: usize) -> Option<&[bool]> {
    let group = leaf.checked_sub(PATHS)?;
    let start = PATHS + group * 4;
    marks.get(start..start + 4)
}

pub(super) fn tally(marks: &[bool]) -> String {
    let (paths, goals) = marks.split_at(PATHS);
    let done = |group: &[bool]| group.iter().filter(|&&won| won).count();
    format!("PATHS {}/20  GOALS {}/12", done(paths), done(goals))
}

pub(super) fn page(flags: &BTreeSet<String>, index: usize) -> Entry {
    let mut entry = note(Pines, "", [""; 4]);
    entry.section = Section::Trails(index);
    entry.marks = (1..=ROUTES.len())
        .map(|r| flags.contains(&format!("EVENT_MN_HIDDEN_R{r:02}_PATH")))
        .chain(OUTCOMES.iter().map(|&(_, flag)| flags.contains(flag)))
        .collect();

    if let Some(&(site, gate)) = ROUTES.get(index) {
        let route = index + 1;
        let (a, b) = endpoints(route);
        entry.destination = Some(Road(route));
        entry.heading = format!("ROUTE {route:02} / {gate}");
        entry.body[0] = site.into();
        entry.body[1] = if entry.marks[index] {
            "TRAIL CACHE FOUND!".into()
        } else {
            "SEARCH THE DEAD END.".into()
        };
        // These caches have independent flags. A wider detour can still be
        // unexplored after the narrow path has earned its stamp.
        if let Some(extra) = match route {
            2 => Some("WINDBREAK"),
            5 => Some("BLUFF"),
            7 => Some("COVE"),
            9 => Some("QUARRY"),
            10 => Some("FOSSIL"),
            13 => Some("POND"),
            17 => Some("CAIRN"),
            _ => None,
        } {
            let found = flags.contains(&format!("EVENT_MN_HIDDEN_R{route:02}_{extra}"));
            let state = if found { "FOUND" } else { "OPEN" };
            entry.body[2] = format!("BONUS / {extra} {state}");
        } else if !matches!(route, 3 | 12) {
            entry.body[2] = format!("{a} >");
            entry.body[3] = b.into();
        }
        match route {
            3 => entry.body[2] = "ALSO NEEDS STRENGTH.".into(),
            9 => entry.body[3] = "ALSO NEEDS STRENGTH.".into(),
            12 => entry.body[2] = "WATCH FOR ICE.".into(),
            13 => entry.body[3] = "BRING STRENGTH. ICY!".into(),
            17 => entry.body[3] = "WATCH FOR ICE.".into(),
            _ => {}
        }
    } else {
        let group = index - ROUTES.len();
        let (view, title) = [(Pines, "FIELD WORK"), (City, "CHALLENGES"), (Harbor, "STORY")][group];
        entry.view = view;
        let marks = results(&entry.marks, index).expect("each goals page has four outcomes");
        let count = marks.iter().filter(|&&done| done).count();
        entry.heading = format!("{title} / {count} OF 4");
        for (row, line) in entry.body.iter_mut().enumerate() {
            let (title, _) = OUTCOMES[group * 4 + row];
            let state = if marks[row] { "DONE" } else { "OPEN" };
            *line = format!("{title:<18} {state}");
        }
    }
    entry
}
