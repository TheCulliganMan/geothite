//! Per-character portrait direction. Eye opening, mouth pose and gaze are
//! independent so two members of a trainer class can express different moods.
use super::Design;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Gaze {
    Bright,
    Kind,
    Sharp,
    Level,
    Wise,
    Bold,
    Closed,
    Wink,
    Curious,
    Quiet,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mouth {
    Smile,
    Grin,
    Laugh,
    Smirk,
    Calm,
    Set,
    Scowl,
    Call,
    Pout,
    Wonder,
}
pub(super) struct Expression {
    pub gaze: Gaze,
    pub mouth: Mouth,
    pub iris: u32,
    pub spacing: f32,
    pub tilt: f32,
}
impl Expression {
    pub fn for_design(d: &Design) -> Self {
        use Gaze::*;
        use Mouth::*;
        const LAKE: u32 = 0x186688;
        const BLUE: u32 = 0x4053a7;
        const MOSS: u32 = 0x327054;
        const TEAL: u32 = 0x198085;
        const PLUM: u32 = 0x864799;
        const HONEY: u32 = 0xad5c23;
        const COCOA: u32 = 0x714028;
        const RUSSET: u32 = 0x9a4033;
        const SLATE: u32 = 0x4b5a72;
        // The final two columns control eye spacing and cant in thousandths of a bind unit.
        let (gaze, mouth, iris, spacing, tilt) = match d.source {
            "mn_portrait_gentleman_wardrobe_faye" => (Wise, Smile, HONEY, 218, 7),
            "mn_var_river_warden_wardrobe_noah" => (Kind, Grin, MOSS, 226, 13),
            "mn_portrait_cooltrainer_f_wardrobe_sol" => (Sharp, Call, COCOA, 212, 31),
            "mn_portrait_pokefan_m_wardrobe_max" => (Bright, Laugh, LAKE, 214, -5),
            "mn_city_cyclist_m_wardrobe_amber" => (Wise, Calm, HONEY, 225, 6),
            "mn_city_cyclist_m_wardrobe_wine" => (Bold, Grin, COCOA, 221, 19),
            "mn_city_cyclist_f_wardrobe_braid" => (Sharp, Set, HONEY, 209, 23),
            "mn_city_cyclist_f_wardrobe_basket" => (Kind, Laugh, TEAL, 219, -6),
            _ => match d.semantic_source() {
            "mn_leader_varel" => (Sharp, Calm, 0x086a86, 209, 25),
            "mn_leader_torven" => (Closed, Grin, MOSS, 215, 6),
            "mn_leader_avrin" => (Sharp, Smirk, PLUM, 214, 31),
            "mn_leader_brannic" => (Wise, Scowl, HONEY, 227, 16),
            "mn_leader_saven" => (Bright, Laugh, TEAL, 212, 7),
            "mn_leader_sivren" => (Bold, Call, COCOA, 207, 21),
            "mn_leader_orlis" => (Kind, Smile, MOSS, 222, 8),
            "mn_leader_norek" => (Level, Set, LAKE, 230, 18),
            "mn_elite_fern" => (Kind, Smile, PLUM, 219, 16),
            "mn_elite_flint" => (Sharp, Grin, RUSSET, 211, 23),
            "mn_elite_veil" => (Wise, Smirk, SLATE, 204, -12),
            "mn_elite_halden" => (Level, Calm, TEAL, 222, 27),
            "mn_casey" => (Sharp, Smirk, BLUE, 211, 27),
            "mn_prof_tamarack" => (Kind, Laugh, TEAL, 215, -6),
            "mn_rival_reed" => (Curious, Smirk, HONEY, 227, 19),
            "mn_trail_photographer" => (Curious, Grin, TEAL, 214, 12),
            "mn_timekeeper" => (Bold, Laugh, LAKE, 211, 17),
            "mn_portrait_bug_catcher" => (Bright, Laugh, HONEY, 215, -4),
            "mn_portrait_camper" => (Bold, Grin, MOSS, 213, 14),
            "mn_portrait_picnicker" => (Bright, Call, COCOA, 219, 2),
            "mn_portrait_hiker" => (Bold, Grin, HONEY, 227, 13),
            "mn_portrait_fisher" => (Sharp, Set, MOSS, 219, 15),
            "mn_portrait_bird_keeper" => (Sharp, Smile, LAKE, 202, 20),
            "mn_portrait_sailor" => (Bold, Grin, COCOA, 221, 17),
            "mn_portrait_swimmer_f" => (Bright, Laugh, TEAL, 217, 7),
            "mn_portrait_beauty" => (Quiet, Smirk, PLUM, 217, 27),
            "mn_portrait_lass" => (Bright, Laugh, PLUM, 217, 14),
            "mn_portrait_youngster" => (Bold, Grin, LAKE, 210, 16),
            "mn_portrait_schoolboy" => (Curious, Calm, HONEY, 216, 7),
            "mn_portrait_teacher" => (Sharp, Laugh, COCOA, 210, 15),
            "mn_portrait_scientist" => (Curious, Wonder, COCOA, 218, 8),
            "mn_portrait_super_nerd" => (Bright, Call, BLUE, 215, 5),
            "mn_portrait_gentleman" => (Closed, Smile, BLUE, 220, 2),
            "mn_portrait_blackbelt_t" => (Sharp, Call, COCOA, 205, 30),
            "mn_portrait_boarder" => (Bold, Grin, PLUM, 222, 13),
            "mn_portrait_skier" => (Bright, Laugh, PLUM, 210, 8),
            "mn_portrait_cooltrainer_f" => (Sharp, Laugh, TEAL, 213, 25),
            "mn_portrait_cooltrainer_m" => (Wink, Grin, BLUE, 219, 21),
            "mn_city_cyclist_f" => (Bright, Laugh, MOSS, 213, 10),
            "mn_city_cyclist_m" => (Bold, Smile, HONEY, 212, 19),
            "mn_portrait_guitarist" => (Sharp, Laugh, RUSSET, 222, 27),
            "mn_portrait_pokefan_f" => (Wink, Laugh, PLUM, 221, 14),
            "mn_portrait_pokefan_m" => (Closed, Grin, COCOA, 230, 6),
            "mn_portrait_pokemaniac" => (Bright, Call, PLUM, 208, 19),
            "mn_portrait_juggler" => (Kind, Laugh, HONEY, 224, 9),
            "mn_portrait_firebreather" => (Bold, Grin, COCOA, 226, 28),
            "mn_portrait_officer" => (Level, Smile, BLUE, 214, 15),
            "mn_portrait_lode" => (Bold, Smirk, HONEY, 216, 12),
            "mn_portrait_executive_m" => (Wise, Scowl, SLATE, 219, 22),
            "mn_portrait_ice_agent" => (Bold, Call, BLUE, 215, 8),
            "mn_portrait_ice_operative" => (Sharp, Call, LAKE, 206, 24),
            "mn_portrait_ice_enforcer" => (Level, Scowl, SLATE, 228, 26),
            "mn_resident_officer" => (Level, Calm, HONEY, 222, 10),
            "mn_resident_fisher" => (Kind, Smirk, SLATE, 229, -6),
            "mn_resident_gramps" => (Closed, Smile, BLUE, 230, -4),
            "mn_story_ivy" => (Kind, Calm, HONEY, 214, -4),
            "mn_resident_teacher" => (Kind, Smile, MOSS, 216, 4),
            "mn_resident_pokefan_m" => (Kind, Grin, TEAL, 223, 9),
            "mn_resident_gym_guide" => (Bright, Smile, LAKE, 217, 0),
            "mn_resident_black_belt" => (Sharp, Set, COCOA, 206, 27),
            "mn_resident_clerk" => (Curious, Smile, RUSSET, 216, 4),
            "mn_resident_gentleman" => (Wise, Smile, TEAL, 221, -5),
            "mn_resident_pokefan_f" => (Bright, Grin, LAKE, 222, 7),
            "mn_resident_lass" => (Curious, Wonder, COCOA, 208, -3),
            "mn_resident_nurse" => (Kind, Smile, MOSS, 214, -3),
            "mn_resident_granny" => (Wise, Smile, TEAL, 205, -6),
            "mn_resident_scientist" => (Curious, Smirk, HONEY, 222, 13),
            "mn_resident_youngster" => (Bright, Wonder, TEAL, 224, 0),
            "mn_resident_fishing_guru" => (Wise, Calm, MOSS, 226, -9),
            "mn_resident_sailor" => (Wink, Smile, LAKE, 221, 13),
            "mn_resident_twin" => (Closed, Laugh, COCOA, 227, 3),
            "mn_resident_cooltrainer_f" => (Quiet, Smile, TEAL, 216, 16),
            "mn_resident_cooltrainer_m" => (Bold, Smirk, LAKE, 210, 20),
            "mn_resident_rocker" => (Sharp, Smirk, SLATE, 225, 23),
            "mn_resident_beauty" => (Quiet, Smile, MOSS, 210, 22),
            "mn_resident_receptionist" => (Kind, Smile, BLUE, 215, 7),
            "mn_resident_kimono_girl" => (Quiet, Calm, PLUM, 209, 10),
            "mn_resident_super_nerd" => (Level, Pout, SLATE, 220, -2),
            "mn_resident_gameboy_kid" => (Bold, Pout, BLUE, 206, 14),
            "mn_resident_mom" => (Kind, Smile, HONEY, 217, -6),
            "mn_player_m" => (Bold, Smile, LAKE, 209, 18),
            "mn_player_f" => (Bright, Smirk, TEAL, 215, 13),
            // The local crowd used to share the same bland default expression.
            // Preserve the personality of a role when its authored wardrobe
            // changes, while using its own palette and head sculpt.
            "mn_local_baker" | "mn_local_snack_vendor" => (Kind, Grin, HONEY, 220, 5),
            "mn_local_artisan" | "mn_local_printer" => (Wise, Smirk, COCOA, 228, 7),
            "mn_local_seed_saver" | "mn_local_orchardist" => (Kind, Calm, MOSS, 223, -8),
            "mn_local_naturalist" | "mn_local_birder" => (Curious, Wonder, LAKE, 216, 4),
            "mn_local_runner" | "mn_local_balloon_kid" => (Bright, Laugh, HONEY, 208, 7),
            "mn_local_ribbon" => (Bright, Grin, PLUM, 221, -5),
            "mn_local_fairgoer" | "mn_local_spectator" => (Quiet, Smile, TEAL, 212, 8),
            "mn_local_traveler" | "mn_local_walker" | "mn_local_daytripper" => {
                (Level, Smile, SLATE, 225, -2)
            }
            "mn_local_guide" | "mn_local_lakeside" | "mn_local_outfitter" => {
                (Bold, Smile, LAKE, 214, 13)
            }
            "mn_local_dispatcher" => (Level, Calm, COCOA, 227, 0),
            "mn_var_miner" | "mn_var_smelter" | "mn_var_quarry_worker" => {
                (Sharp, Set, SLATE, 224, 21)
            }
            "mn_var_camp_cook" | "mn_var_ice_angler_f" => (Kind, Grin, HONEY, 221, 8),
            "mn_var_field_ranger"
            | "mn_var_wildlife_ranger"
            | "mn_var_park_ranger"
            | "mn_var_river_warden"
            | "mn_var_backcountry_guide" => (Level, Smile, MOSS, 222, 12),
            source if source.starts_with("mn_var_schoolboy_") => (Curious, Wonder, COCOA, 216, 7),
            source if source.starts_with("mn_var_youngster_") => (Bold, Grin, BLUE, 209, 15),
            source if source.starts_with("mn_var_lass_") => (Bright, Smile, PLUM, 218, -5),
            source if source.starts_with("mn_var_scientist_") => (Curious, Smirk, HONEY, 228, 10),
            source if source.starts_with("mn_var_fisher_") => (Wise, Calm, MOSS, 229, -7),
            _ => (Kind, Smile, COCOA, 215, 0),
        },
        };
        // These twelve existing wardrobe actors receive individual
        // expressions, not a single expression inherited by a whole class.
        let (gaze, mouth, iris, spacing, tilt) = match d.source {
            "mn_portrait_gentleman_wardrobe_faye" => (Wise, Smile, HONEY, 218, 7),
            "mn_var_river_warden_wardrobe_noah" => (Kind, Grin, MOSS, 226, 13),
            "mn_portrait_cooltrainer_f_wardrobe_sol" => (Sharp, Call, COCOA, 212, 31),
            "mn_portrait_pokefan_m_wardrobe_max" => (Bright, Laugh, LAKE, 214, -5),
            "mn_var_fossil_researcher" => (Wise,Smile,HONEY,227,4),
            "mn_var_fossil_researcher_silver" => (Quiet,Smile,TEAL,219,-2),
            "mn_var_fossil_researcher_copper" => (Bright,Grin,COCOA,213,11),
            "mn_var_miner" => (Bold,Grin,COCOA,227,9),
            "mn_var_miner_wardrobe_meg" => (Curious,Smile,HONEY,214,7),
            "mn_var_field_ranger_wardrobe_beck" => (Bright,Grin,MOSS,216,12),
            "mn_var_field_ranger" => (Level,Smirk,COCOA,222,9),
            "mn_var_schoolboy_copper" => (Bright, Grin, HONEY, 213, 9),
            "mn_var_schoolboy_moss" => (Quiet, Smile, MOSS, 222, -2),
            "mn_var_schoolboy_sky" => (Curious, Wonder, LAKE, 219, 1),
            "mn_var_schoolboy_maroon" => (Bold, Smirk, COCOA, 216, 13),
            "mn_var_schoolboy_teal" => (Bright, Smile, TEAL, 208, 6),
            "mn_var_schoolboy_sand" => (Kind, Laugh, HONEY, 224, -4),
            "mn_resident_scientist_wardrobe_gray" => (Wise, Calm, SLATE, 223, -5),
            "mn_resident_scientist_wardrobe_teal" => (Curious, Smile, COCOA, 217, 10),
            "mn_resident_nurse_wardrobe_blue" => (Quiet, Calm, BLUE, 213, 3),
            "mn_resident_nurse_wardrobe_deep" => (Bright, Smile, HONEY, 220, -2),
            "mn_resident_gentleman_wardrobe_bronze" => (Kind, Smirk, MOSS, 225, 7),
            "mn_duty_ranger_b_wardrobe_deep" => (Bold, Smile, TEAL, 216, 14),
            _ => (gaze, mouth, iris, spacing, tilt),
        };
        Self {
            gaze,
            mouth,
            iris,
            spacing: spacing as f32 * 0.001,
            tilt: tilt as f32 * 0.001,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::northstar_people::Model;

    #[test]
    fn native_fair_wardrobes_keep_their_role_but_have_distinct_expressions() {
        let face = |id| Expression::for_design(Model::find(id).unwrap().design());
        let baker = face("mn_local_baker_wardrobe_gold");
        let vendor = face("mn_local_snack_vendor_wardrobe_deep");
        let runner = face("mn_local_runner_wardrobe_deep");
        let spectator = face("mn_local_spectator_wardrobe_gold");
        assert!(baker.gaze == Gaze::Kind && baker.mouth == Mouth::Grin);
        assert!(vendor.gaze == Gaze::Kind && vendor.mouth == Mouth::Grin);
        assert!(runner.gaze == Gaze::Bright && runner.mouth == Mouth::Laugh);
        assert!(spectator.gaze == Gaze::Quiet && spectator.mouth == Mouth::Smile);
        let base = face("mn_resident_gramps");
        let gray = face("mn_resident_granny_wardrobe_gray");
        assert!(base.gaze == Gaze::Closed && gray.gaze == Gaze::Wise);
    }
}
