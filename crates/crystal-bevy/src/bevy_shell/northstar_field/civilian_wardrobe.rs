//! Reviewed civilian wardrobe. A role is not an identity: choose a distinct
//! regional design once by stable script/object label. The original remains
//! in rotation. Only the presentation changes; no NPC object or story data.
use crystal_render_api::northstar_cast::Design;
#[cfg(test)]
use crystal_render_api::northstar_cast::Mark;

pub(super) use crystal_render_api::northstar_cast::CIVILIAN_WARDROBES as DESIGNS;

fn family(source: &str) -> &[Design] {
    match source {
        "mn_resident_scientist" => &DESIGNS[0..6],
        "mn_local_geologist" => &DESIGNS[6..9],
        "mn_local_surveyor" => &DESIGNS[9..12],
        "mn_local_botanist" => &DESIGNS[12..15],
        "mn_resident_nurse" => &DESIGNS[15..19],
        "mn_local_pharmacist" => &DESIGNS[19..21],
        "mn_resident_clerk" => &DESIGNS[21..24],
        "mn_resident_receptionist" => &DESIGNS[24..26],
        "mn_resident_teacher" => &DESIGNS[26..30],
        "mn_resident_gentleman" => &DESIGNS[30..34],
        "mn_resident_pokefan_m" => &DESIGNS[34..38],
        "mn_resident_pokefan_f" => &DESIGNS[38..41],
        "mn_resident_lass" => &DESIGNS[41..45],
        "mn_resident_youngster" => &DESIGNS[45..49],
        "mn_resident_granny" => &DESIGNS[49..52],
        "mn_resident_gramps" => &DESIGNS[52..55],
        "mn_resident_twin" => &DESIGNS[55..58],
        "mn_resident_super_nerd" => &DESIGNS[58..61],
        "mn_resident_sailor" => &DESIGNS[61..64],
        "mn_resident_gym_guide" => &DESIGNS[64..67],
        "mn_resident_fisher" => &DESIGNS[67..70],
        "mn_resident_fishing_guru" => &DESIGNS[70..72],
        "mn_resident_cooltrainer_m" => &DESIGNS[72..74],
        "mn_resident_cooltrainer_f" => &DESIGNS[74..76],
        "mn_resident_beauty" => &DESIGNS[76..78],
        "mn_local_daytripper" => &DESIGNS[78..80],
        "mn_local_traveler" => &DESIGNS[80..82],
        "mn_local_naturalist" => &DESIGNS[82..84],
        "mn_local_nature_kid" => &DESIGNS[84..86],
        "mn_local_school_kid" => &DESIGNS[86..88],
        "mn_local_walker" => &DESIGNS[88..90],
        "mn_local_birder" => &DESIGNS[90..92],
        "mn_local_runner" => &DESIGNS[92..94],
        "mn_local_millwright" => &DESIGNS[94..96],
        "mn_local_camper" => &DESIGNS[96..98],
        "mn_local_spectator" => &DESIGNS[98..100],
        "mn_local_apprentice" => &DESIGNS[100..102],
        "mn_local_lakeside" => &DESIGNS[102..104],
        "mn_local_archivist" => &DESIGNS[104..106],
        "mn_local_fairgoer" => &DESIGNS[106..108],
        "mn_local_angler" => &DESIGNS[108..110],
        "mn_local_reader" => &DESIGNS[110..112],
        "mn_local_artisan" => &DESIGNS[112..114],
        "mn_local_outfitter" => &DESIGNS[114..116],
        "mn_local_ribbon" => &DESIGNS[116..118],
        "mn_local_deckhand" => &DESIGNS[118..120],
        "mn_local_baker" => &DESIGNS[120..122],
        "mn_local_guide" => &DESIGNS[122..124],
        "mn_local_gardener" => &DESIGNS[124..126],
        "mn_local_painter" => &DESIGNS[126..128],
        "mn_local_spelunker" => &DESIGNS[128..130],
        "mn_local_fly_fisher" => &DESIGNS[130..132],
        "mn_local_seed_saver" => &DESIGNS[132..134],
        "mn_local_garden_elder" => &DESIGNS[134..136],
        "mn_local_shipwright" => &DESIGNS[136..138],
        "mn_local_porter" => &DESIGNS[138..140],
        "mn_local_trail_elder" => &DESIGNS[140..142],
        "mn_local_riverwatch" => &DESIGNS[142..144],
        "mn_local_grandmother" => &DESIGNS[144..146],
        "mn_local_quilter" => &DESIGNS[146..148],
        "mn_local_snack_vendor" => &DESIGNS[148..150],
        "mn_local_grower" => &DESIGNS[150..152],
        "mn_duty_ranger_a" => &DESIGNS[152..154],
        "mn_duty_ranger_b" => &DESIGNS[154..156],
        "mn_duty_city_a" => &DESIGNS[156..158],
        "mn_duty_city_b" => &DESIGNS[158..160],
        "mn_duty_patrol_a" => &DESIGNS[160..162],
        "mn_duty_patrol_b" => &DESIGNS[162..164],
        "mn_duty_works_a" => &DESIGNS[164..166],
        "mn_duty_works_b" => &DESIGNS[166..168],
        "mn_duty_trail_a" => &DESIGNS[168..170],
        "mn_duty_trail_b" => &DESIGNS[170..172],
        "mn_duty_lake_a" => &DESIGNS[172..174],
        "mn_duty_lake_b" => &DESIGNS[174..176],
        "mn_duty_harbor_a" => &DESIGNS[176..178],
        "mn_duty_harbor_b" => &DESIGNS[178..180],
        "mn_duty_rail_a" => &DESIGNS[180..182],
        "mn_duty_rail_b" => &DESIGNS[182..184],
        _ => &[],
    }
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
        "MN_RC_NIGHT_NURSE" => return None,
        _ if id == "MNROCHESTERFOSSILLAB_NPC2" => "mn_local_geologist_wardrobe_deep",
        _ => return None,
    };
    DESIGNS.iter().find(|d| d.source == source)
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
    if base.source == "mn_local_night_nurse" || script == "MN_RC_NIGHT_NURSE" {
        return None;
    }
    let choices = family(base.source);
    if choices.is_empty() {
        return None;
    }
    let key = if id.is_empty() { script } else { id };
    let at = stable_index(key, choices.len() + 1);
    at.checked_sub(1).map(|index| &choices[index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn reviewed_residents_have_six_unique_poses_and_stable_ids() {
        let mut ids = HashSet::new();
        let mut poses = HashSet::new();
        for design in DESIGNS {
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
