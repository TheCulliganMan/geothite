//! Body-language profiles for the volumetric Northstar field cast.
//!
//! These are acting choices tied to occupations and named story roles, not
//! appearance, skin tone or gender. No profile changes the actor's anchor,
//! facing, combat stance, interaction radius, or route.

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Profile {
    pub(super) period: f32,
    pub(super) sway: f32,
    pub(super) lean: f32,
    pub(super) glance: f32,
    pub(super) elbow: [f32; 2],
    pub(super) chest_pitch: f32,
    pub(super) head_pitch: f32,
}

const fn profile(
    period: f32,
    sway: f32,
    lean: f32,
    glance: f32,
    elbow: [f32; 2],
    chest_pitch: f32,
    head_pitch: f32,
) -> Profile {
    Profile {
        period,
        sway,
        lean,
        glance,
        elbow,
        chest_pitch,
        head_pitch,
    }
}

// Each group has a different silhouette even in a still frame: a watcher
// lifts their gaze, an investigator bends into a clue, an officer stands
// square, and a worker lets their arms hang with weight. Modest angles keep
// hands below the shoulders and clear of the original coat geometry.
const WATCH: Profile = profile(5.9, 0.008, 0.008, 0.19, [0.15, 0.23], -0.023, -0.088);
const RESEARCH: Profile = profile(5.2, 0.007, -0.012, 0.10, [0.15, 0.34], 0.065, 0.065);
const WORK: Profile = profile(6.1, 0.010, 0.024, 0.095, [0.13, 0.16], 0.044, 0.012);
const CHILD: Profile = profile(4.0, 0.014, -0.023, 0.22, [0.28, 0.14], -0.018, -0.033);
const DUTY: Profile = profile(6.3, 0.005, 0.0, 0.085, [0.14, 0.14], -0.032, -0.025);
const SERVICE: Profile = profile(5.6, 0.007, -0.006, 0.105, [0.20, 0.25], 0.018, -0.005);
const FISHER: Profile = profile(6.2, 0.008, 0.018, 0.11, [0.22, 0.28], 0.037, 0.043);
const TRAVELER: Profile = profile(4.5, 0.012, 0.026, 0.165, [0.28, 0.17], 0.018, -0.027);
const COMMAND: Profile = profile(6.4, 0.006, 0.014, 0.075, [0.20, 0.12], -0.043, -0.017);

const PERFORMANCE: Profile = profile(4.8, 0.011, -0.025, 0.17, [0.29, 0.16], -0.035, -0.049);
const SENIOR: Profile = profile(6.6, 0.006, -0.008, 0.09, [0.21, 0.27], 0.040, 0.012);
const ATHLETE: Profile = profile(4.2, 0.009, 0.021, 0.13, [0.13, 0.19], 0.040, -0.035);
const LOCAL: Profile = profile(5.8, 0.009, 0.018, 0.14, [0.22, 0.26], 0.011, -0.013);

pub(super) fn for_source(source: &str) -> Option<Profile> {
    // Recurring principals retain their own body language. In particular,
    // do not conflate Jo or Ivy with the anonymous research/medical roles.
    match source {
        "mn_rival_reed" => {
            return Some(profile(
                4.3,
                0.012,
                0.039,
                0.16,
                [0.30, 0.14],
                0.035,
                -0.037,
            ));
        }
        "mn_portrait_ice_enforcer" => {
            return Some(profile(
                6.8,
                0.004,
                0.006,
                0.065,
                [0.13, 0.16],
                -0.048,
                0.045,
            ));
        }
        "mn_story_jo" => {
            return Some(profile(
                5.1,
                0.008,
                -0.020,
                0.145,
                [0.19, 0.30],
                0.038,
                -0.015,
            ));
        }
        "mn_story_ivy" => {
            return Some(profile(
                5.7,
                0.007,
                0.012,
                0.13,
                [0.23, 0.20],
                0.025,
                -0.033,
            ));
        }
        "mn_prof_tamarack" => {
            return Some(profile(
                6.0,
                0.006,
                -0.016,
                0.09,
                [0.17, 0.31],
                0.055,
                0.022,
            ));
        }
        "mn_player_m" | "mn_player_f" => return None,
        "mn_city_cyclist_m_wardrobe_amber" => return Some(SENIOR),
        "mn_city_cyclist_f_wardrobe_basket" => return Some(TRAVELER),
        "mn_city_cyclist_m" | "mn_city_cyclist_f" | "mn_city_cyclist_m_wardrobe_wine" | "mn_city_cyclist_f_wardrobe_braid" => return Some(ATHLETE),
        "mn_trail_photographer" => return Some(WATCH),
        "mn_timekeeper" => return Some(RESEARCH),
        "mn_cabin_ryan" | "mn_cabin_adena" => return Some(LOCAL),
        "mn_nell_keeper" => return Some(WATCH),
        "mn_north_bell_captain" => return Some(COMMAND),
        "mn_north_bell_lookout" => return Some(WATCH),
        "mn_north_bell_mate" | "mn_north_bell_cadet" => return Some(DUTY),
        "mn_north_bell_cook" => return Some(SERVICE),
        "mn_north_bell_deck" | "mn_north_bell_greaser" | "mn_north_bell_loader" => {
            return Some(WORK);
        }
        _ => {}
    }
    // Variants retain their occupation's pose without reassigning their
    // model or wardrobe. Match the stable authored source token, including
    // the added local trainer types and named civilian wardrobe variants.
    let label = [
        "mn_portrait_",
        "mn_resident_",
        "mn_local_",
        "mn_var_",
        "mn_duty_",
    ]
    .iter()
    .find_map(|prefix| source.strip_prefix(*prefix));
    let family = |name: &str, names: &[&str]| {
        names.iter().any(|key| {
            name == *key
                || name
                    .strip_prefix(*key)
                    .is_some_and(|rest| rest.starts_with('_'))
        })
    };
    if let Some(name) = label {
        if family(
            name,
            &[
                "fossil_researcher",
                "scientist",
                "super_nerd",
                "botanist",
                "geologist",
                "surveyor",
                "ore_surveyor",
                "rockhound",
                "archivist",
                "reader",
                "pharmacist",
                "draftsman",
                "typesetter",
            ],
        ) {
            return Some(RESEARCH);
        }
        if family(
            name,
            &[
                "ranger",
                "field_ranger",
                "wildlife_ranger",
                "park_ranger",
                "trail",
                "bird_keeper",
                "night_naturalist",
                "weather_watcher",
                "fire_lookout",
                "river_warden",
                "backcountry_guide",
                "canoe_guide",
                "ski_patroller",
                "birder",
                "naturalist",
                "guide",
                "keeper",
                "riverwatch",
                "ski_guide",
            ],
        ) {
            return Some(WATCH);
        }
        if family(
            name,
            &[
                "miner",
                "quarry_worker",
                "tunnel_engineer",
                "prospector",
                "smelter",
                "forester",
                "works",
                "shipwright",
                "harbor_mechanic",
                "rice_harvester",
                "orchard_keeper",
                "porter",
                "artisan",
                "apprentice",
                "farmer",
                "gardener",
                "grower",
                "deckhand",
                "mason",
                "millwright",
                "net_mender",
                "orchardist",
                "press_operator",
                "printer",
                "quilter",
                "repairer",
                "seed_saver",
                "stitcher",
            ],
        ) {
            return Some(WORK);
        }
        if family(
            name,
            &[
                "schoolboy",
                "school_kid",
                "youngster",
                "gameboy_kid",
                "twin",
                "bug_catcher",
                "lass",
                "balloon_kid",
                "gift_kid",
                "juice_kid",
                "photo_kid",
                "nature_kid",
                "garden_kid",
            ],
        ) {
            return Some(CHILD);
        }
        if family(
            name,
            &[
                "officer",
                "ice_agent",
                "ice_operative",
                "dispatcher",
                "shift_lead",
            ],
        ) || (source.starts_with("mn_duty_")
            && family(name, &["city", "patrol", "ice", "rail", "harbor", "lake"]))
        {
            return Some(DUTY);
        }
        if family(
            name,
            &[
                "nurse",
                "receptionist",
                "clerk",
                "gym_guide",
                "ball_clerk",
                "tm_clerk",
                "teacher",
                "camp_cook",
                "cook",
                "baker",
                "snack_vendor",
                "outfitter",
                "night_nurse",
                "innkeeper",
            ],
        ) {
            return Some(SERVICE);
        }
        if family(
            name,
            &[
                "beauty",
                "guitarist",
                "juggler",
                "firebreather",
                "rocker",
                "kimono_girl",
                "painter",
                "potter",
                "drummer",
                "sketcher",
                "ribbon",
            ],
        ) {
            return Some(PERFORMANCE);
        }
        if family(
            name,
            &[
                "gentleman",
                "gramps",
                "granny",
                "bird_elder",
                "garden_elder",
                "net_elder",
                "grandmother",
            ],
        ) {
            return Some(SENIOR);
        }
        if family(name, &["blackbelt", "black_belt", "swimmer"]) {
            return Some(ATHLETE);
        }
        if family(
            name,
            &["pokefan", "pokemaniac", "mom", "lakeside", "spectator"],
        ) {
            return Some(LOCAL);
        }
        if family(name, &["executive", "lode"]) {
            return Some(COMMAND);
        }
        if family(
            name,
            &[
                "fisher",
                "fishing_guru",
                "ice_angler",
                "sailor",
                "angler",
                "fly_fisher",
                "lake_fisher",
            ],
        ) {
            return Some(FISHER);
        }
        if family(
            name,
            &[
                "runner",
                "courier",
                "camper",
                "picnicker",
                "hiker",
                "photographer",
                "forager",
                "cooltrainer_m",
                "cooltrainer_f",
                "skier",
                "boarder",
                "snowmobile",
                "beekeeper",
                "beachcomber",
                "canoeist",
                "cyclist",
                "daytripper",
                "fairgoer",
                "rider",
                "spelunker",
                "traveler",
                "walker",
                "winter_hiker",
            ],
        ) {
            return Some(TRAVELER);
        }
    }
    if source.starts_with("mn_leader_") || source.starts_with("mn_elite_") || source == "mn_casey" {
        return Some(COMMAND);
    }
    if source.starts_with("mn_ice_") {
        return Some(DUTY);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_civilian_families_have_distinct_resting_body_language() {
        for (family_source, expected) in [
            ("mn_var_miner", WORK),
            ("mn_var_quarry_worker", WORK),
            ("mn_var_wildlife_ranger", WATCH),
            ("mn_duty_ranger_a", WATCH),
            ("mn_var_fossil_researcher_copper", RESEARCH),
            ("mn_resident_scientist_wardrobe_river", RESEARCH),
            ("mn_portrait_schoolboy", CHILD),
            ("mn_var_schoolboy_sand", CHILD),
            ("mn_var_ice_angler_f", FISHER),
            ("mn_resident_receptionist_wardrobe_link_trade", SERVICE),
            ("mn_duty_patrol_b", DUTY),
            ("mn_var_courier", TRAVELER),
            ("mn_elite_fern", COMMAND),
            ("mn_portrait_guitarist", PERFORMANCE),
            ("mn_resident_gramps", SENIOR),
            ("mn_portrait_blackbelt_t", ATHLETE),
            ("mn_resident_mom", LOCAL),
            ("mn_var_orchard_keeper", WORK),
            ("mn_local_millwright_wardrobe_bright", WORK),
            ("mn_local_garden_kid", CHILD),
            ("mn_local_naturalist_wardrobe_senior", WATCH),
            ("mn_local_fly_fisher_wardrobe_gray", FISHER),
            ("mn_local_fairgoer_wardrobe_deep", TRAVELER),
            ("mn_local_grandmother_wardrobe_gold", SENIOR),
            ("mn_north_bell_loader", WORK),
            ("mn_north_bell_captain", COMMAND),
        ] {
            assert_eq!(for_source(family_source), Some(expected), "{family_source}");
        }
        assert_ne!(RESEARCH, WATCH);
        assert_ne!(WORK, DUTY);
        assert_ne!(CHILD, TRAVELER);
    }

    #[test]
    fn every_authored_base_and_extended_source_token_has_body_language() {
        // Direct source coverage includes regular locals, extended wardrobe
        // variants and the ship's crew. Only the player (separate custom
        // idle) and a lookup-prefix literal may intentionally be absent.
        let inputs = [
            include_str!("../../../crystal-render-api/src/northstar_cast/designs.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/extended.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/bug_catcher.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/civilian_looks.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/duty.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/field_details.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/field_details/chores.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/field_details/locals.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/heads.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/outfits.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/resident_looks.rs"),
            include_str!("../../../crystal-render-api/src/northstar_cast/route_looks.rs"),
            include_str!("../northstar_people/wardrobes.rs"),
        ];
        let tokens = inputs
            .iter()
            .flat_map(|source| source.split('"'))
            .filter(|token| {
                token.starts_with("mn_")
                    && token
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert!(
            tokens.len() >= 380,
            "unexpectedly incomplete cast inventory"
        );
        for token in tokens {
            if !matches!(token, "mn_player_m" | "mn_player_f" | "mn_duty_") {
                assert!(
                    for_source(token).is_some(),
                    "{token} would revert to the generic cast idle"
                );
            }
        }
    }
    #[test]
    fn named_people_and_quiet_families_have_bounded_non_synchronized_poses() {
        let sources = [
            "mn_rival_reed",
            "mn_portrait_ice_enforcer",
            "mn_story_jo",
            "mn_story_ivy",
            "mn_prof_tamarack",
            "mn_var_field_ranger",
            "mn_var_ore_surveyor",
            "mn_var_miner",
            "mn_var_schoolboy_moss",
            "mn_duty_city_a",
            "mn_var_camp_cook",
            "mn_var_fisher_lake",
            "mn_var_runner",
            "mn_casey",
            "mn_portrait_guitarist",
            "mn_resident_gramps",
            "mn_portrait_blackbelt_t",
            "mn_resident_mom",
        ];
        let profiles: Vec<_> = sources
            .iter()
            .map(|name| for_source(name).unwrap())
            .collect();
        for (i, p) in profiles.iter().enumerate() {
            assert!(
                !profiles[..i].contains(p),
                "{} reuses another role pose",
                sources[i]
            );
            assert!((3.7..=7.0).contains(&p.period));
            assert!(p.sway <= 0.018 && p.lean.abs() + p.sway < 0.057);
            assert!(p.glance <= 0.24);
            assert!(p.elbow.iter().all(|a| (0.10..=0.35).contains(a)));
            assert!(p.chest_pitch.abs() <= 0.07 && p.head_pitch.abs() <= 0.09);
        }
        assert_eq!(for_source("mn_player_m"), None);
        assert_eq!(for_source("mn_player_f"), None);
        assert_eq!(for_source("mn_unrecognized"), None);
    }
}
