/// Battle styles share the same public information and turn simulation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TrainerBattleProfile {
    #[default]
    Balanced,
    Offensive,
    Setup,
    Disruption,
    Endurance,
    Switching,
    /// Ryan's post-League singles team, selected by the persistent trainer ID.
    Ryan,
    /// Adena's post-League singles team, with a preference for protected attacks.
    Adena,
}

impl TrainerBattleProfile {
    pub const ALL: [Self; 8] = [
        Self::Balanced,
        Self::Offensive,
        Self::Setup,
        Self::Disruption,
        Self::Endurance,
        Self::Switching,
        Self::Ryan,
        Self::Adena,
    ];

    pub(crate) fn is_cabin(self) -> bool {
        matches!(self, Self::Ryan | Self::Adena)
    }

    pub(crate) fn for_trainer(id: &str, class: &str) -> Self {
        match id {
            crate::ryans_challenge::TRAINER => Self::Ryan,
            crate::ryans_challenge::ADENA_TRAINER => Self::Adena,
            _ => Self::for_class(class),
        }
    }

    pub fn for_class(class: &str) -> Self {
        match class {
            "MN_LEADER_VAREL" => Self::Disruption,
            "MN_ELITE_FLINT" | "MN_LEADER_TORVEN" => Self::Endurance,
            "MN_LEADER_AVRIN" => Self::Setup,
            "MN_LEADER_BRANNIC" => Self::Endurance,
            "MN_LEADER_SAVEN" => Self::Switching,
            "MN_LEADER_SIVREN" => Self::Offensive,
            "MN_LEADER_ORLIS" => Self::Setup,
            "MN_LEADER_NOREK" => Self::Endurance,
            // The regional roster uses bespoke classes rather than generic
            // Bug Catcher/Bird Keeper clones. Give those identities a battle
            // preference without changing the planner or its search budget.
            "MN_ELITE_FERN"
            | "MN_ICE_TOVA"
            | "MN_VAR_BOTANIST"
            | "MN_VAR_FOSSIL_RESEARCHER"
            | "MN_VAR_WEATHER_WATCHER"
            | "MN_VAR_ORE_SURVEYOR"
            | "MN_VAR_TUNNEL_ENGINEER"
            | "MN_VAR_HARBOR_MECHANIC"
            | "MN_VAR_FORESTER"
            | "MN_VAR_ORCHARD_KEEPER" => Self::Setup,
            "MN_ELITE_HALDEN"
            | "MN_ICE_DAX"
            | "MN_VAR_RUNNER"
            | "MN_VAR_SNOWMOBILE"
            | "MN_VAR_SKI_PATROLLER"
            | "MN_VAR_SMELTER"
            | "MN_VAR_QUARRY_WORKER" => Self::Offensive,
            "MN_ICE_BELL"
            | "MN_VAR_BEEKEEPER"
            | "MN_VAR_NIGHT_NATURALIST"
            | "MN_VAR_FORAGER"
            | "MN_VAR_PHOTOGRAPHER" => Self::Disruption,
            "MN_VAR_MINER"
            | "MN_VAR_ROCKHOUND"
            | "MN_VAR_PROSPECTOR"
            | "MN_VAR_ICE_ANGLER"
            | "MN_VAR_ICE_ANGLER_F"
            | "MN_VAR_CAMP_COOK"
            | "MN_VAR_RICE_HARVESTER" => Self::Endurance,
            "MN_RIVAL_REED"
            | "MN_VAR_CANOE_GUIDE"
            | "MN_VAR_RIVER_WARDEN"
            | "MN_VAR_BACKCOUNTRY_GUIDE"
            | "MN_VAR_FIELD_RANGER"
            | "MN_VAR_PARK_RANGER"
            | "MN_VAR_WILDLIFE_RANGER"
            | "MN_VAR_FIRE_LOOKOUT"
            | "MN_VAR_COURIER" => Self::Switching,
            "YOUNGSTER" | "LASS" | "SAILOR" | "BLACKBELT_T" | "KARATE_KING" | "CHUCK" | "BRUNO"
            | "LT_SURGE" | "BLAINE" | "BROCK" | "PRYCE" | "FALKNER" | "CAL" => Self::Offensive,
            "MN_ELITE_VEIL" | "PSYCHIC_T" | "SAGE" | "MEDIUM" | "SCIENTIST" | "SUPER_NERD"
            | "WILL" | "SABRINA" | "CLAIR" => Self::Setup,
            "BUG_CATCHER" | "BUGSY" | "KOGA" | "JANINE" | "ROCKET" | "POKEMANIAC" | "JUGGLER"
            | "JUGGLER_T" | "KAREN" => Self::Disruption,
            "FISHER" | "HIKER" | "POKEFANM" | "POKEFANF" | "POKEFAN_M" | "POKEFAN_F" | "BEAUTY"
            | "SWIMMERM" | "SWIMMERF" | "SWIMMER_M" | "SWIMMER_F" | "ERIKA" | "JASMINE"
            | "WHITNEY" | "MISTY" | "GENTLEMAN" => Self::Endurance,
            "BIRD_KEEPER" | "PICNICKER" | "CAMPER" | "BIKER" | "FIREBREATHER" | "BOARDER"
            | "SKIER" | "GRUNTM" | "GRUNTF" | "EXECUTIVEM" | "EXECUTIVEF" | "GRUNT_M"
            | "GRUNT_F" | "EXECUTIVE_M" | "EXECUTIVE_F" | "BLUE" => Self::Switching,
            // Other rivals, Cooltrainers, the Champion, RED, Battle Tower opponents,
            // and new/custom classes retain the full-strength balanced policy.
            _ => Self::Balanced,
        }
    }
}
