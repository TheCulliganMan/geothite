//! Score choices for live events that are independent of map background music.
use crate::{GameDataSet, MinnesotaTune, ModpackAudioAsset, ModpackAudioKind};

// Either outdoor recording identifies the regional score in older packs.
pub(crate) fn has_wild_music(assets: &[ModpackAudioAsset]) -> bool {
    assets.iter().any(|asset| {
        asset.kind == ModpackAudioKind::Music
            && (asset.id == MinnesotaTune::TALL_GRASS.id
                || asset.id == MinnesotaTune::OWL_HOUR.id
                || crate::music_revisions::wild_theme(&asset.id).is_some())
    })
}

// The post-League challenge originally used the Champion recording.
pub(crate) fn has_cabin_music(assets: &[ModpackAudioAsset]) -> bool {
    assets.iter().any(|asset| {
        asset.kind == ModpackAudioKind::Music
            && (asset.id == MinnesotaTune::NORTH_STAR.id
                || asset.id == MinnesotaTune::RYAN_BATTLE.id
                || asset.id == MinnesotaTune::ADENA_BATTLE.id)
    })
}

struct TrainerMusic {
    approach: &'static str,
    battle: &'static str,
}

fn trainer_music(class: &str) -> Option<TrainerMusic> {
    match class {
        "FISHER" | "SAILOR" | "SWIMMERF" | "SWIMMERM" => Some(TrainerMusic {
            approach: "MUSIC_MN_TIGHT_LINE",
            battle: "MUSIC_MN_WHITECAPS",
        }),
        "HIKER" | "BOARDER" | "SKIER" | "BLACKBELT_T" => Some(TrainerMusic {
            approach: "MUSIC_MN_LOOSE_ROCK",
            battle: "MUSIC_MN_SWITCHBACK",
        }),
        "CAMPER" | "BIRD_KEEPER" | "BUG_CATCHER" => Some(TrainerMusic {
            approach: "MUSIC_MN_ON_YOUR_MARK",
            battle: "MUSIC_MN_JACKRABBIT",
        }),
        _ => None,
    }
}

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

    /// Select music for a trainer's walk and challenge dialogue.
    /// Older packs keep their regional approaches. Returns `None` to retain
    /// the original encounter music, including custom cues.
    pub fn minnesota_trainer_approach(
        &self,
        map: &str,
        class: &str,
        id: &str,
        cue: &str,
    ) -> Option<&'static str> {
        if class == "MN_RIVAL_REED" || id.starts_with("MN_REED_") || cue == "MUSIC_RIVAL_ENCOUNTER"
        {
            return self.minnesota_cue(map, "MUSIC_MN_REED");
        }
        let fallback = match cue {
            "MUSIC_YOUNGSTER_ENCOUNTER" | "MUSIC_LASS_ENCOUNTER" | "MUSIC_BEAUTY_ENCOUNTER" => {
                "MUSIC_MN_EYES_UP"
            }
            "MUSIC_HIKER_ENCOUNTER"
            | "MUSIC_ROCKET_ENCOUNTER"
            | "MUSIC_POKEMANIAC_ENCOUNTER"
            | "MUSIC_SAGE_ENCOUNTER"
            | "MUSIC_OFFICER_ENCOUNTER" => "MUSIC_MN_CHALLENGE",
            _ => return None,
        };
        trainer_music(class)
            .and_then(|music| self.minnesota_cue(map, music.approach))
            .or_else(|| self.minnesota_cue(map, fallback))
    }

    /// Select the actual fight music independently of a trainer's approach cue.
    /// Returns no override for maps and packs outside the regional score.
    pub fn minnesota_trainer_theme(
        &self,
        map: &str,
        class: &str,
        id: &str,
    ) -> Option<&'static str> {
        let cabin_theme = match id {
            crate::ryans_challenge::TRAINER => Some(MinnesotaTune::RYAN_BATTLE.id),
            crate::ryans_challenge::ADENA_TRAINER => Some(MinnesotaTune::ADENA_BATTLE.id),
            _ => None,
        };
        if let Some(theme) = cabin_theme {
            return (map.starts_with("Mn") && has_cabin_music(&self.audio)).then_some(theme);
        }
        let theme = match class {
            "CHAMPION" | "RED" => MinnesotaTune::NORTH_STAR.id,
            _ if id == "MN_CHAMPION" => MinnesotaTune::NORTH_STAR.id,
            "MN_ELITE_FERN" | "MN_ELITE_FLINT" | "MN_ELITE_VEIL" | "MN_ELITE_HALDEN" => {
                "MUSIC_MN_FOUR_FRONTS"
            }
            "GRUNTM" | "GRUNTF" | "EXECUTIVEM" | "EXECUTIVEF" => "MUSIC_MN_BLACK_ICE",
            "RIVAL1" | "RIVAL2" | "MN_RIVAL_REED" => "MUSIC_MN_DARE_YOU_TWICE",
            "MN_TRAIL_PHOTOGRAPHER" if id.starts_with("MN_JOSIE_") => {
                // Lena's first edition used the regional trainer theme.
                return self
                    .minnesota_cue(map, "MUSIC_MN_FRIEND_BATTLE")
                    .or_else(|| self.minnesota_cue(map, "MUSIC_MN_SPARK_PLUG"));
            }
            _ if crate::is_gym_leader_class(class) => "MUSIC_MN_NO_GROUND_GIVEN",
            _ => {
                return trainer_music(class)
                    .and_then(|music| self.minnesota_cue(map, music.battle))
                    .or_else(|| self.minnesota_cue(map, "MUSIC_MN_SPARK_PLUG"));
            }
        };
        self.minnesota_cue(map, theme)
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::models::display_metadata::PokegearLandmark;
    use crystal_core::world::encounters::{EncounterSurface, TimeOfDay};
    use crystal_core::world::map::RuntimeMapMetadata;

    use crate::{GameDataSet, MinnesotaTune, ModpackAudioAsset, WildMusic};

    fn with_music(ids: &[&str]) -> GameDataSet {
        let mut data = GameDataSet::default();
        for &id in ids {
            data.audio.push(
                ModpackAudioAsset::music(id, format!("mods/test/music/{id}.pcm"))
                    .expect("valid music reference"),
            );
        }
        data
    }

    #[test]
    fn wild_themes_follow_encounter_and_map_in_a_two_theme_pack() -> anyhow::Result<()> {
        let mut data = with_music(&[
            MinnesotaTune::TALL_GRASS.id,
            MinnesotaTune::OWL_HOUR.id,
            "MUSIC_JOHTO_WILD_BATTLE",
            "MUSIC_JOHTO_WILD_BATTLE_NIGHT",
        ]);
        data.pokegear_landmarks.landmarks.push(PokegearLandmark {
            id: 1,
            constant: "LANDMARK_TEST".into(),
            label: "Test".into(),
            name: "Test".into(),
            x: 1,
            y: 1,
            region: "JOHTO".into(),
        });
        for (name, environment) in [
            ("MnMine", "CAVE"),
            ("MnCaveApproach", "ROUTE"),
            ("UnionCave1F", "CAVE"),
        ] {
            data.pokegear_landmarks
                .map_to_landmark
                .insert(name.into(), "LANDMARK_TEST".into());
            data.runtime_map_metadata.insert(
                name.into(),
                RuntimeMapMetadata {
                    constant: name.into(),
                    name: name.into(),
                    group_name: "TEST".into(),
                    group_id: 1,
                    map_id: 1,
                    width: 1,
                    height: 1,
                    environment: environment.into(),
                    phone_service: 0,
                },
            );
        }
        for time in [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night] {
            let (outside, johto) = match time {
                TimeOfDay::Night => (MinnesotaTune::OWL_HOUR.id, "MUSIC_JOHTO_WILD_BATTLE_NIGHT"),
                _ => (MinnesotaTune::TALL_GRASS.id, "MUSIC_JOHTO_WILD_BATTLE"),
            };
            assert_eq!(
                data.wild_battle_music_for_map_time("MnMine", time)?,
                MinnesotaTune::CAVE_BATTLE.id
            );
            for (kind, cue) in [
                (WildMusic::for_step(EncounterSurface::Grass), outside),
                (
                    WildMusic::for_step(EncounterSurface::Water),
                    MinnesotaTune::CANOE_BATTLE.id,
                ),
                (WildMusic::Fishing, MinnesotaTune::FISHING_BATTLE.id),
                (WildMusic::Headbutt, MinnesotaTune::TREE_BATTLE.id),
            ] {
                assert_eq!(data.wild_battle_music("MnCaveApproach", time, kind)?, cue);
                assert_eq!(data.wild_battle_music("UnionCave1F", time, kind)?, johto);
            }
            assert_eq!(
                data.wild_battle_music("MnMine", time, WildMusic::Fishing)?,
                MinnesotaTune::FISHING_BATTLE.id
            );
        }
        Ok(())
    }

    #[test]
    fn ryans_challenge_has_its_own_theme_in_existing_and_new_packs() {
        for packed in [false, true] {
            let mut ids = vec![MinnesotaTune::NORTH_STAR.id, MinnesotaTune::WHITECAPS.id];
            if packed {
                ids.push(MinnesotaTune::RYAN_BATTLE.id);
            }
            let data = with_music(&ids);
            let theme = |map, class, id| data.minnesota_trainer_theme(map, class, id);
            let ryan = crate::ryans_challenge::TRAINER;
            let adena = crate::ryans_challenge::ADENA_TRAINER;
            assert_eq!(
                theme("MnRyansHouse", "COOLTRAINERF", adena),
                Some(MinnesotaTune::ADENA_BATTLE.id)
            );
            assert_eq!(theme("Route29", "COOLTRAINERF", adena), None);
            assert_eq!(
                theme("MnRyansHouse", "FISHER", ryan),
                Some(MinnesotaTune::RYAN_BATTLE.id)
            );
            assert_eq!(
                theme("MnRyansHouse", "FISHER", "MN_OTHER"),
                Some(MinnesotaTune::WHITECAPS.id)
            );
            assert_eq!(
                theme("MnLeague", "CHAMPION", "MN_CHAMPION"),
                Some(MinnesotaTune::NORTH_STAR.id)
            );
            assert_eq!(theme("Route29", "FISHER", ryan), None);
        }
    }

    #[test]
    fn trainer_classes_pair_their_approach_and_battle_only_in_minnesota() {
        for (classes, cue, approach, battle) in [
            (
                &["FISHER", "SAILOR", "SWIMMERF", "SWIMMERM"][..],
                "MUSIC_HIKER_ENCOUNTER",
                "MUSIC_MN_TIGHT_LINE",
                "MUSIC_MN_WHITECAPS",
            ),
            (
                &["HIKER", "BOARDER", "SKIER", "BLACKBELT_T"][..],
                "MUSIC_HIKER_ENCOUNTER",
                "MUSIC_MN_LOOSE_ROCK",
                "MUSIC_MN_SWITCHBACK",
            ),
            (
                &["CAMPER", "BIRD_KEEPER", "BUG_CATCHER"][..],
                "MUSIC_YOUNGSTER_ENCOUNTER",
                "MUSIC_MN_ON_YOUR_MARK",
                "MUSIC_MN_JACKRABBIT",
            ),
            (
                &["PICNICKER", "YOUNGSTER", "LASS"][..],
                "MUSIC_LASS_ENCOUNTER",
                "MUSIC_MN_EYES_UP",
                "MUSIC_MN_SPARK_PLUG",
            ),
        ] {
            let data = with_music(&[
                "MUSIC_MN_EYES_UP",
                "MUSIC_MN_CHALLENGE",
                "MUSIC_MN_SPARK_PLUG",
                approach,
                battle,
            ]);
            for &class in classes {
                assert_eq!(
                    data.minnesota_trainer_approach("MnWinona", class, "", cue),
                    Some(approach),
                    "{class}"
                );
                assert_eq!(
                    data.minnesota_trainer_theme("MnWinona", class, ""),
                    Some(battle),
                    "{class}"
                );
                assert_eq!(
                    data.minnesota_trainer_approach("Route29", class, "", cue),
                    None
                );
                assert_eq!(data.minnesota_trainer_theme("Route29", class, ""), None);
            }
        }
    }

    #[test]
    fn older_packs_keep_their_trainer_approaches_and_spark_plug() {
        let data = with_music(&[
            "MUSIC_MN_EYES_UP",
            "MUSIC_MN_CHALLENGE",
            "MUSIC_MN_SPARK_PLUG",
        ]);
        for cue in [
            "MUSIC_YOUNGSTER_ENCOUNTER",
            "MUSIC_LASS_ENCOUNTER",
            "MUSIC_BEAUTY_ENCOUNTER",
        ] {
            assert_eq!(
                data.minnesota_trainer_approach("MnWinona", "PICNICKER", "", cue),
                Some("MUSIC_MN_EYES_UP")
            );
        }
        for cue in [
            "MUSIC_HIKER_ENCOUNTER",
            "MUSIC_ROCKET_ENCOUNTER",
            "MUSIC_POKEMANIAC_ENCOUNTER",
            "MUSIC_OFFICER_ENCOUNTER",
            "MUSIC_SAGE_ENCOUNTER",
        ] {
            assert_eq!(
                data.minnesota_trainer_approach("MnWinona", "FISHER", "", cue),
                Some("MUSIC_MN_CHALLENGE")
            );
        }
        assert_eq!(
            data.minnesota_trainer_theme("MnWinona", "HIKER", "MN_R05_T01"),
            Some("MUSIC_MN_SPARK_PLUG")
        );
    }

    #[test]
    fn minnesota_trainer_approaches_prioritize_reed_and_preserve_custom_cues() {
        let data = with_music(&[
            "MUSIC_MN_REED",
            "MUSIC_MN_LOOSE_ROCK",
            "MUSIC_MN_SWITCHBACK",
            "MUSIC_MN_EYES_UP",
            "MUSIC_MN_SPARK_PLUG",
        ]);
        for (class, id, cue) in [
            ("MN_RIVAL_REED", "", "MUSIC_HIKER_ENCOUNTER"),
            ("HIKER", "MN_REED_WINONA", "MUSIC_LASS_ENCOUNTER"),
            ("HIKER", "", "MUSIC_RIVAL_ENCOUNTER"),
        ] {
            assert_eq!(
                data.minnesota_trainer_approach("MnWinona", class, id, cue),
                Some("MUSIC_MN_REED")
            );
        }
        assert_eq!(
            data.minnesota_trainer_approach("MnWinona", "HIKER", "", "MUSIC_CUSTOM"),
            None
        );
        assert_eq!(
            data.minnesota_trainer_theme("MnWinona", "YOUNGSTER", "MN_R01_T01"),
            Some("MUSIC_MN_SPARK_PLUG")
        );
    }
}
