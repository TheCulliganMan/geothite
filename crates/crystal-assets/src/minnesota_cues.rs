//! Score choices for live events that are independent of map background music.
use crate::{GameDataSet, ModpackAudioKind};

impl GameDataSet {
    /// Return a regional cue only for a Minnesota map in a pack containing it.
    /// Older packs and other regions retain their usual playback policy.
    pub fn minnesota_cue(&self, map: &str, cue: &'static str) -> Option<&'static str> {
        (map.starts_with("Mn")
            && self
                .audio
                .iter()
                .any(|a| a.kind == ModpackAudioKind::Music && a.id == cue))
        .then_some(cue)
    }

    /// Select the actual fight music independently of a trainer's approach cue.
    /// Returns no override for maps and packs outside the regional score.
    pub fn minnesota_trainer_theme(
        &self,
        map: &str,
        class: &str,
        id: &str,
    ) -> Option<&'static str> {
        let theme = match class {
            "CHAMPION" | "RED" => "MUSIC_MN_NORTH_STAR",
            _ if id == "MN_CHAMPION" => "MUSIC_MN_NORTH_STAR",
            "MN_ELITE_FERN" | "MN_ELITE_FLINT" | "MN_ELITE_VEIL" | "MN_ELITE_HALDEN" => {
                "MUSIC_MN_FOUR_FRONTS"
            }
            "GRUNTM" | "GRUNTF" | "EXECUTIVEM" | "EXECUTIVEF" => "MUSIC_MN_BLACK_ICE",
            "RIVAL1" | "RIVAL2" | "MN_RIVAL_REED" => "MUSIC_MN_DARE_YOU_TWICE",
            "MN_TRAIL_PHOTOGRAPHER" if id.starts_with("MN_JOSIE_") => {
                // Josie's first edition used the regional trainer theme.
                return self
                    .minnesota_cue(map, "MUSIC_MN_FRIEND_BATTLE")
                    .or_else(|| self.minnesota_cue(map, "MUSIC_MN_SPARK_PLUG"));
            }
            _ if crate::is_gym_leader_class(class) => "MUSIC_MN_NO_GROUND_GIVEN",
            _ => "MUSIC_MN_SPARK_PLUG",
        };
        self.minnesota_cue(map, theme)
    }
}
