//! Reviewed focal centers for the original Northstar 56x56 trainer portraits.
//! Coordinates describe source art only; they never change the battle front.
pub fn focus(stem: &str) -> Option<[usize; 4]> {
    let stem = stem.strip_prefix("battle-trainer:").unwrap_or(stem);
    // ICE's latest comic art has deliberately fallen/asymmetric figures.
    // Use their actual eyes, even when the face is low and off-centre.
    let comic_ice = match stem {
        "mn_portrait_ice_agent" => Some([4, 5, 28, 28]),
        "mn_portrait_ice_operative" => Some([3, 14, 28, 28]),
        "mn_portrait_ice_enforcer" => Some([3, 9, 28, 28]),
        "mn_ice_dax" => Some([2, 0, 28, 28]),
        "mn_ice_tova" => Some([5, 0, 28, 28]),
        "mn_ice_bell" => Some([3, 12, 28, 28]),
        _ => None,
    };
    if comic_ice.is_some() {
        return comic_ice;
    }
    let x: usize = match stem {
        "mn_cabin_ryan" => 25,
        "mn_cabin_adena" => 27,
        "mn_city_cyclist_f" | "mn_city_cyclist_m" => 27,
        "mn_city_cyclist_m_wardrobe_amber" => 31,
        "mn_city_cyclist_m_wardrobe_wine" => return Some([8, 13, 28, 28]),
        "mn_city_cyclist_f_wardrobe_braid" => 25,
        "mn_city_cyclist_f_wardrobe_basket" => 26,
        "mn_portrait_gentleman_wardrobe_faye" => 29,
        "mn_var_river_warden_wardrobe_noah" => 29,
        "mn_portrait_cooltrainer_f_wardrobe_sol" => 29,
        "mn_portrait_pokefan_m_wardrobe_max" => 29,
        "mn_elite_fern" => 29,
        "mn_elite_flint" => 28,
        "mn_elite_halden" => 24,
        "mn_elite_veil" => 25,
        "mn_leader_avrin" => 27,
        "mn_leader_brannic" => 29,
        "mn_leader_norek" => 28,
        "mn_leader_orlis" => 28,
        "mn_leader_saven" => 25,
        "mn_leader_sivren" => 26,
        "mn_leader_torven" => 31,
        "mn_leader_varel" => 22,
        "mn_portrait_beauty" | "mn_portrait_bird_keeper" => 30,
        "mn_portrait_blackbelt_t" => 27,
        "mn_portrait_boarder" => 35,
        "mn_portrait_bug_catcher" => 24,
        "mn_portrait_camper" => 24,
        "mn_portrait_champion" => 30,
        "mn_portrait_cooltrainer_f" => 27,
        "mn_portrait_cooltrainer_m" => 28,
        "mn_portrait_executive_m" => 27,
        "mn_portrait_firebreather" => 26,
        "mn_portrait_fisher" => 35,
        "mn_portrait_gentleman" => 22,
        "mn_portrait_guitarist" => 27,
        "mn_portrait_hiker" => 23,
        "mn_portrait_juggler" => 28,
        "mn_portrait_lass" => 24,
        "mn_portrait_lode" => 25,
        "mn_portrait_officer" => 28,
        "mn_portrait_picnicker" => 25,
        "mn_portrait_pokefan_f" | "mn_portrait_pokefan_m" => 27,
        "mn_portrait_pokemaniac" => 28,
        "mn_portrait_sailor" => 27,
        "mn_portrait_scientist" => 36,
        "mn_portrait_skier" => 23,
        "mn_portrait_super_nerd" => 28,
        "mn_portrait_swimmer_f" => 23,
        "mn_portrait_teacher" => 23,
        "mn_portrait_youngster" => 24,
        "mn_rival_reed" => 29,
        "mn_timekeeper" | "mn_trail_photographer" => 27,
        "mn_var_beekeeper" => 28,
        "mn_var_bird_keeper_cedar" | "mn_var_bird_keeper_ochre" => 29,
        "mn_var_botanist" => 28,
        "mn_var_fossil_researcher_silver" => 29,
        "mn_var_fossil_researcher_copper" => 32,
        "mn_var_bug_catcher_cedar" | "mn_var_bug_catcher_ochre" => 24,
        "mn_var_camp_cook" => 31,
        "mn_var_camper_cedar" | "mn_var_camper_ochre" => 24,
        "mn_var_canoe_guide" => 27,
        "mn_var_cooltrainer_f_cedar"
        | "mn_var_cooltrainer_f_lake"
        | "mn_var_cooltrainer_f_ochre" => 27,
        "mn_var_cooltrainer_m_cedar"
        | "mn_var_cooltrainer_m_lake"
        | "mn_var_cooltrainer_m_ochre" => 28,
        "mn_var_courier" => 28,
        "mn_var_field_ranger" | "mn_var_field_ranger_wardrobe_beck" => 31,
        "mn_var_fisher_cedar" | "mn_var_fisher_lake" | "mn_var_fisher_ochre" => 35,
        "mn_var_forager" => 26,
        "mn_var_forester" | "mn_var_fossil_researcher" | "mn_var_harbor_mechanic" => 28,
        "mn_var_hiker_cedar" | "mn_var_hiker_ochre" => 23,
        "mn_var_lass_cedar" | "mn_var_lass_ochre" => 24,
        "mn_var_miner" | "mn_var_miner_wardrobe_meg"
        | "mn_var_night_naturalist"
        | "mn_var_orchard_keeper"
        | "mn_var_photographer" => 28,
        "mn_var_picnicker_cedar" | "mn_var_picnicker_ochre" => 25,
        "mn_var_rice_harvester" => 28,
        "mn_var_rockhound"
        | "mn_var_runner"
        | "mn_var_schoolboy_copper"
        | "mn_var_schoolboy_maroon"
        | "mn_var_schoolboy_moss"
        | "mn_var_schoolboy_sand"
        | "mn_var_schoolboy_sky"
        | "mn_var_schoolboy_teal" => 27,
        "mn_var_ski_patroller" | "mn_var_snowmobile" | "mn_var_weather_watcher" => 28,
        "mn_var_youngster_cedar" | "mn_var_youngster_ochre" => 24,
        _ => return None,
    };
    Some([x.saturating_sub(14).min(28), 0, 28, 28])
}

/// The inner mouth sample coordinates for reviewed and pose-identical art.
/// Only bright pixels surrounded by existing dark outline are animated.
pub fn mouth(stem: &str) -> Option<[usize; 4]> {
    let stem = stem.strip_prefix("battle-trainer:").unwrap_or(stem);
    match stem {
        "mn_portrait_bug_catcher" | "mn_var_bug_catcher_cedar" | "mn_var_bug_catcher_ochre" => {
            Some([19, 16, 4, 2])
        }
        "mn_portrait_camper" | "mn_var_camper_cedar" | "mn_var_camper_ochre" => {
            Some([24, 19, 5, 2])
        }
        "mn_portrait_fisher"
        | "mn_var_fisher_cedar"
        | "mn_var_fisher_lake"
        | "mn_var_fisher_ochre" => Some([34, 16, 6, 2]),
        "mn_portrait_lass" | "mn_var_lass_cedar" | "mn_var_lass_ochre" => Some([21, 16, 5, 2]),
        "mn_portrait_picnicker" | "mn_var_picnicker_cedar" | "mn_var_picnicker_ochre" => {
            Some([25, 18, 5, 2])
        }
        "mn_portrait_swimmer_f" => Some([23, 16, 5, 2]),
        "mn_var_river_warden_wardrobe_noah" => Some([29,13,2,1]),
        "mn_portrait_cooltrainer_f_wardrobe_sol" => Some([30,17,1,1]),
        "mn_portrait_pokefan_m_wardrobe_max" => Some([29,13,2,1]),
        "mn_city_cyclist_m_wardrobe_wine" => Some([22,25,1,1]),
        "mn_city_cyclist_f_wardrobe_basket" => Some([26,10,1,1]),
        "mn_var_camp_cook" => Some([30,17,4,1]),
        "mn_var_miner" => Some([28,13,3,1]),
        "mn_var_field_ranger_wardrobe_beck" => Some([31,15,1,1]),
        "mn_var_fossil_researcher_copper"=>Some([31,17,1,1]),
        "mn_portrait_cooltrainer_m"
        | "mn_var_cooltrainer_m_cedar"
        | "mn_var_cooltrainer_m_lake"
        | "mn_var_cooltrainer_m_ochre"
        => Some([27, 14, 5, 2]),
        _ => None,
    }
}
