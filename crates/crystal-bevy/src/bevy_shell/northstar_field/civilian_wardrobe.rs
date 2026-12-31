//! Reviewed civilian wardrobe. A role is not an identity: choose a distinct
//! regional design once by stable script/object label. The original remains
//! in rotation. Only the presentation changes; no NPC object or story data.
use crystal_render_api::northstar_cast::Design;
#[cfg(test)]
use crystal_render_api::northstar_cast::Mark;

pub(super) use crystal_render_api::northstar_cast::CIVILIAN_WARDROBES as DESIGNS;

use crystal_render_api::northstar_cast::CROWD_WARDROBES;
use std::{collections::BTreeMap, sync::LazyLock};

mod curated;

fn all_designs() -> impl Iterator<Item = &'static Design> {
    DESIGNS.iter().chain(CROWD_WARDROBES)
}

fn family(source: &str) -> &[&'static Design] {
    static FAMILIES: LazyLock<BTreeMap<&'static str, Vec<&'static Design>>> = LazyLock::new(|| {
        let mut result: BTreeMap<&str, Vec<&Design>> = BTreeMap::new();
        for design in all_designs() {
            result.entry(design.semantic_source()).or_default().push(design);
        }
        result
    });
    FAMILIES.get(source).map(Vec::as_slice).unwrap_or_default()
}

// The same identifiable actor may appear in a second room or on another shift.
fn stable_index(key: &str, count: usize) -> usize {
    let hash = key.bytes().fold(2166136261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    });
    (hash as usize) % count
}

fn protected(id: &str) -> bool {
    [
        "TAMARACK",
        "MN_RYAN",
        "ADENA",
        "REED",
        "JOSIE",
        "VOSS",
        "CASEY",
        "CHAMPION",
        "RIVAL",
        "LEADER",
        "MOTHER",
        "MN_MOM",
        "DOROTHY",
        "MN_ICE_",
        "NORTH_BELL",
        "MN_NELL",
        "MN_RADIO_MEDIC",
    ]
    .iter()
    .any(|part| {
        id.as_bytes()
            .windows(part.len())
            .any(|w| w.eq_ignore_ascii_case(part.as_bytes()))
    })
}

fn explicit(id: &str, script: &str) -> Option<&'static Design> {
    // Distinct local staff are assigned intentionally, not based on race or
    // gender inferred from a name. Repeated names/scripts keep the same look.
    let source = match script {
        "MnLabFossilResearcher" => "mn_resident_scientist_wardrobe_gray",
        "MnLabFossilAssistant" => "mn_resident_scientist_wardrobe_blond",
        "MN_RC_RESEARCHER" => "mn_resident_scientist_wardrobe_copper",
        "MN_RC_PATIENT" => "mn_resident_scientist_wardrobe_young",
        "MnKindlitResearchAide" => "mn_resident_scientist_wardrobe_teal",
        "MN_BOUNDARY_SURVEY_ASSISTANT" => "mn_local_surveyor_wardrobe_senior",
        "MN_BOUNDARY_SURVEY_MEDIC" => "mn_resident_scientist_wardrobe_young",
        "MnPrairieTutor" => "mn_local_botanist_wardrobe_silver",
        "MN_DL_GEOLOGIST" => "mn_local_geologist_wardrobe_copper",
        "MN_DL_SAND" => "mn_local_geologist_wardrobe_deep",
        "MN_NDRILL_ENGINEER" => "mn_local_geologist_wardrobe_amber",
        "MN_DL_MEDIC" => "mn_resident_scientist_wardrobe_scrubs",
        "MnGrandMaraisPainter" | "MnGrandMaraisArtistHouseArtist" => "mn_local_painter_wardrobe_marais_studio",
        "MN_NEIGHBOR_MARAIS_PALETTE" => "mn_local_painter_wardrobe_marais_palette",
        "MnDuluth_MN_DULUTH_ISLAND_ARTIST" => "mn_local_painter_wardrobe_island_artist",
        "MN_DL_SKETCH" => "mn_local_painter_wardrobe_duluth_sketch",
        "MN_NEIGHBOR_MARAIS_ROCKS" => "mn_resident_lass_wardrobe_shore",
        // The harbor master sends the player to a distinct lighthouse
        // keeper. Both previously inherited the identical lantern carrier.
        // Use the existing harbor-duty uniform/flag for the dock official,
        // not the west day shift's gold or the night shift's other design.
        "MnGrandMaraisHarborMaster" if id == "MNGRANDMARAIS_NPC1" => {
            "mn_duty_harbor_a_wardrobe_deep"
        }
        "MN_RC_NIGHT_NURSE" => return None,
        _ if id == "MNROCHESTERFOSSILLAB_NPC2" => "mn_local_geologist_wardrobe_deep",
        _ => return None,
    };
    all_designs().find(|d| d.source == source)
}

/// Choose only from the actor's actual role. Named story characters and
/// recurring medical identities cannot be randomized by a map reload.
/// Return None to preserve the existing design.
pub(super) fn select(base: &Design, id: &str, script: &str) -> Option<&'static Design> {
    // A moving scene instance is the same person as the resident who waits
    // at home. Keep the same stable wardrobe across both appearances.
    let (id, script) = match script {
        "MnN2SouthJoStreet" => ("MN_MP_DISPATCHER_PARTNER", "MN_MP_DISPATCHER_PARTNER"),
        "MnN2SouthEllisStreet" => ("MN_MP_RESCUED_DISPATCHER", "MN_MP_RESCUED_DISPATCHER"),
        _ => (id, script),
    };

    let script = script.strip_suffix("FieldHM").unwrap_or(script);
    if protected(id)
        || protected(script)
        || matches!(script, "MnGrandMaraisWelcome" | "MN_ROCHESTER_RECIPIENT")
    {
        return None;
    }
    if let Some(d) = explicit(id, script) {
        return Some(d);
    }
    // Keep the original baker's silhouette for the milk stall. The two
    // neighboring curd and kettle vendors have distinct authored wardrobes.
    if base.source == "mn_local_baker" && script == "MnFairMilkVendor" {
        return None;
    }
    if base.source == "mn_local_night_nurse" || script == "MN_RC_NIGHT_NURSE" {
        return None;
    }
    if let Some(source) = curated::wardrobe(base.source, id, script) {
        if let Some(design) = all_designs().find(|d| d.source == source && d.semantic_source() == base.source) {
            return Some(design);
        }
    }
    let choices = family(base.source);
    if choices.is_empty() {
        return None;
    }
    let key = if id.is_empty() { script } else { id };
    let at = stable_index(key, choices.len() + 1);
    at.checked_sub(1).and_then(|index| choices.get(index).copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn audited_wardrobes_preserve_roles_and_distinct_shore_cast() {
        assert!(curated::ASSIGNMENTS.windows(2).all(|w| (w[0].0,w[0].1)<(w[1].0,w[1].1)));
        for &(role, script, source) in curated::ASSIGNMENTS {
            assert_eq!(curated::wardrobe(role, "", script), Some(source));
            assert!(all_designs().any(|design| design.source == source && design.semantic_source() == role));
        }
        let base = crystal_render_api::northstar_cast::find("mn_local_painter").unwrap_or(&CROWD_WARDROBES[0]);
        let mut images = HashSet::new();
        for script in ["MnGrandMaraisPainter", "MN_NEIGHBOR_MARAIS_PALETTE", "MnDuluth_MN_DULUTH_ISLAND_ARTIST", "MN_DL_SKETCH", "MN_NEIGHBOR_MARAIS_ROCKS"] {
            let design = select(base, script, script).unwrap();
            assert!(images.insert(design.walking_sheet(None)[0]), "{script}");
        }
        assert_eq!(select(base,"a","MnGrandMaraisPainter").unwrap().source, select(base,"b","MnGrandMaraisArtistHouseArtist").unwrap().source);
    }

    #[test]
    fn grand_marais_harbor_master_is_not_the_lighthouse_keeper() {
        use crystal_render_api::northstar_cast::NEIGHBOR_LOOKS;
        // Match the actual neighbors::look bank, not the generic CAST/ICE lookup.
        let keeper = NEIGHBOR_LOOKS.iter().find(|d| d.source == "mn_local_keeper" && !d.female).expect("authored keeper bank");
        assert_eq!(keeper.semantic_source(), "mn_local_keeper");
        let master = select(keeper, "MNGRANDMARAIS_NPC1", "MnGrandMaraisHarborMaster").unwrap();
        assert_eq!(master.source, "mn_duty_harbor_a_wardrobe_deep");
        assert_eq!(master.semantic_source(), "mn_duty_harbor_a");
        assert_eq!(
            select(keeper, "MNGRANDMARAIS_NPC1", "MnGrandMaraisHarborMasterFieldHM").unwrap().source,
            master.source
        );
        assert!(select(keeper, "MNGRANDMARAISLIGHTHOUSE_NPC1", "MnGrandMaraisKeeper").is_none());
        assert!(select(keeper, "other_actor", "MnGrandMaraisHarborMaster").is_none());
        // These are wardrobe variants, resolved by the same inventory as select().
        let west_day = all_designs().find(|d| d.source == "mn_duty_harbor_a_wardrobe_gold").expect("authored west day bank");
        let west_night = all_designs().find(|d| d.source == "mn_duty_harbor_b_wardrobe_deep").expect("authored west night bank");
        assert_eq!(west_day.semantic_source(), "mn_duty_harbor_a");
        assert_eq!(west_night.semantic_source(), "mn_duty_harbor_b");
        let frames = master.walking_sheet(None);
        for (i, frame) in frames.iter().enumerate() {
            let pixels = frame.as_chunks::<4>().0;
            assert_eq!(pixels.len(), 16 * 16);
            assert!(pixels[15 * 16..].iter().any(|p| p[3] == 255));
            assert_ne!(*frame, keeper.walking_sheet(None)[i]);
            assert_ne!(*frame, west_day.walking_sheet(None)[i]);
            assert_ne!(*frame, west_night.walking_sheet(None)[i]);
        }
        for direction in 0..3 {
            assert_ne!(frames[direction], frames[direction + 3]);
        }
    }

    #[test]
    fn reviewed_residents_have_six_unique_poses_and_stable_ids() {
        let mut ids = HashSet::new();
        let mut poses = HashSet::new();
        for design in all_designs() {
            assert!(ids.insert(design.source), "{}", design.source);
            let frames = design.walking_sheet(None);
            for frame in frames {
                assert!(poses.insert(frame), "{} duplicate pose", design.source);
                let pixels = frame.as_chunks::<4>().0;
                assert!(pixels.iter().all(|p| p[3] == 0 || p[3] == 255));
                assert!(
                    pixels[15 * 16..].iter().any(|p| p[3] != 0),
                    "{} floating pose",
                    design.source
                );
                let first = pixels.iter().position(|p| p[3] != 0).unwrap();
                let mut visited = [false; 256];
                let mut pending = vec![first];
                while let Some(i) = pending.pop() {
                    if visited[i] || pixels[i][3] == 0 {
                        continue;
                    }
                    visited[i] = true;
                    let (x, y) = (i % 16, i / 16);
                    for row in y.saturating_sub(1)..=(y + 1).min(15) {
                        for col in x.saturating_sub(1)..=(x + 1).min(15) {
                            pending.push(row * 16 + col);
                        }
                    }
                }
                assert!(
                    pixels
                        .iter()
                        .enumerate()
                        .all(|(i, p)| p[3] == 0 || visited[i]),
                    "{} detached pixels",
                    design.source
                );
            }
            for direction in 0..3 {
                assert_ne!(
                    &frames[direction][14 * 16 * 4..],
                    &frames[direction + 3][14 * 16 * 4..],
                    "{} motion",
                    design.source
                );
            }
        }
        let nurse = crystal_render_api::northstar_cast::find("mn_resident_nurse").unwrap();
        let first = select(nurse, "MN_MP_NURSE", "MN_MP_NURSE").unwrap_or(nurse);
        let again = select(nurse, "MN_MP_NURSE", "MN_MP_NURSEFieldHM").unwrap_or(nurse);
        assert_eq!(first.source, again.source);
        let teacher = crystal_render_api::northstar_cast::find("mn_resident_teacher").unwrap();
        let home = select(teacher, "MN_MP_DISPATCHER_PARTNER", "MN_MP_DISPATCHER_PARTNER").unwrap_or(teacher);
        let scene = select(teacher, "MnN2SouthJoStreet", "MnN2SouthJoStreet").unwrap_or(teacher);
        assert_eq!(home.source, scene.source, "Jo keeps the same character across the street and home");

        assert!(protected("MN_PROF_TAMARACK"));
        let base = crystal_render_api::northstar_cast::find("mn_resident_scientist").unwrap();
        let senior = select(base, "MNROCHESTERFOSSILLAB_NPC1", "MnLabFossilResearcher").unwrap();
        let aide = select(base, "MN_W_AIDE", "MnKindlitResearchAide").unwrap();
        assert_ne!(senior.source, aide.source);
        assert!(!senior.female && aide.female);
        assert!(
            select(
                base,
                "MNGRANDMARAISFIELDSTATION_NPC1",
                "MnGrandMaraisWelcome"
            )
            .is_none()
        );
        assert!(select(base, "MN_ROCHESTER_RECIPIENT", "MN_ROCHESTER_RECIPIENT").is_none());
        let clinic = select(base, "MN_RC_PATIENT", "MN_RC_PATIENT").unwrap();
        assert!(clinic.mark == Mark::Medic);
    }
}
