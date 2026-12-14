//! Station conversations share the welcome portrait and the regular field box.

use bevy::prelude::{Assets, Commands, Component, Image, Sprite, Transform, default};
use crystal_runtime::RuntimeShellSnapshot;

use crate::bevy_shell::{
    self as shell, BevyRuntimeShell, RenderedTilesetArt, SceneDialogMarker, TILE_SIZE,
    keepsakes_album, northstar_field, northstar_window::Scene,
};

#[derive(Component, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell) enum Illustration {
    Memory(usize),
    Tamarack,
    Mom(northstar_field::Skin),
    Reed,
    Speaker(&'static str),
    Partner(&'static str),
}

// Bind the speaker to the authored cue. A mention of Tamarack by the aide
// or Reed does not mean the professor is speaking.
fn professor(map: &str, label: &str, page: usize) -> bool {
    // Let the partner's action or the item receipt finish before the
    // professor starts speaking. These cues count native pages from zero.
    match (map, label) {
        (
            "MnWinonaFieldStation",
            "MnWPokedexReceivedText" | "MN_W_CHIKORITAText" | "MN_W_CYNDAQUILText",
        )
        | (
            "MnGrandMaraisFieldStation",
            "MnGrandMaraisPartnerText" | "MnMaraisPartnerAfterRepairText",
        ) => return page >= 1,
        ("MnWinonaFieldStation", "MN_W_TOTODILEText") => return page >= 2,
        ("MnWinonaFieldStation", "MnNSEEggGivenText" | "MnWTamarackGuideRestoredVisit0YesText") => {
            return page >= 3;
        }
        _ => {}
    }
    match map {
        "MnWinonaFieldStation" => {
            label.starts_with("MnWTamarackGuide")
                || matches!(
                    label,
                    "MnOverhaulTamarackIntroText"
                        | "MnWChooseText"
                        | "MnWDeclineText"
                        | "MnWVisitHomeText"
                        | "MnWReadingsText"
                        | "MnWReminderText"
                        | "MnWTamarackDeliveryReturnText"
                        | "MnWTamarackSurveyReturnText"
                        | "MnNSETamarackCaseText"
                        | "MnNSETamarackWarmText"
                        | "MnNSETamarackQuestText"
                        | "MnNSETamarackRestText"
                        | "MnNSEEggOfferText"
                        | "MnNSEEggDeclineText"
                        | "MnNSEEggFullText"
                        | "MnNSEEggAfterText"
                        | "MnArcTamarackAfterText"
                        | "MnRewardMasterIntroText"
                        | "MnRewardMasterGivenText"
                        | "MnRewardStationFullText"
                )
        }
        "MnGrandMaraisFieldStation" => matches!(
            label,
            "MnGrandMaraisWelcomeText"
                | "MnGrandMaraisReminderText"
                | "MnGrandMaraisTamarackThanksText"
                | "MnGrandMaraisTamarackThanksVisit0Text"
                | "MnGrandMaraisTamarackThanksVisit0YesText"
                | "MnGrandMaraisTamarackThanksVisit0NoText"
                | "MnMaraisGiftAfterRepairText"
                | "MnMaraisPartnerDeclinedText"
                | "MnMaraisPartnerFullText"
                | "MnMaraisPartnerBoxText"
                | "MnMaraisLighthouseRequestText"
                | "MnRewardMachinePartGivenText"
                | "MnRewardMachinePartFullText"
        ),
        _ => false,
    }
}

impl Illustration {
    pub(in crate::bevy_shell) fn visible(
        snapshot: &RuntimeShellSnapshot,
        shell: &BevyRuntimeShell,
    ) -> Option<Self> {
        let memory = keepsakes_album::visible_scene(snapshot, shell).map(Self::Memory);
        if !snapshot.ui.text_window_open
            || snapshot.battle.is_some()
            || snapshot.ui.active_pokemon_picture.is_some()
            || shell.field_notice.is_some()
            || shell.pc_notice.is_some()
            || shell.pokegear_menu_open
        {
            return None;
        }
        let text = snapshot.ui.text.as_ref()?;
        let reveal = shell.field_text_reveal.as_ref();
        let page = reveal.map_or(0, |reveal| reveal.page_index);
        let map = snapshot.overworld.map_name.as_str();
        let label = text.label.as_str();
        let pages = reveal.map_or("", |reveal| reveal.text.as_str());
        let selected = Self::select(
            map,
            label,
            page,
            memory,
            pages,
            northstar_field::family_skin(&snapshot.trainer),
        );
        // Earlier editions sometimes used a different northern researcher.
        if selected == Some(Self::Tamarack)
            && !shell.runtime.data().maps.get(map).is_some_and(|room| {
                room.objects
                    .iter()
                    .any(|actor| actor.sprite == "SPRITE_MN_PROF_TAMARACK")
            })
        {
            return None;
        }
        selected
    }

    fn select(
        map: &str,
        label: &str,
        page: usize,
        memory: Option<Self>,
        pages: &str,
        skin: northstar_field::Skin,
    ) -> Option<Self> {
        // Use complete, player-owned pages, never the partially typed line.
        // A change of sentence wrapping must not bring the cut forward.
        let reached = |word: &str| {
            pages.split('\u{1e}').take(page + 1).any(|line| {
                line.split(|c: char| !c.is_alphabetic())
                    .any(|part| part.eq_ignore_ascii_case(word))
            })
        };
        match (map, label) {
            ("MnWinonaHome1F", "MnWHomeIntroText") if memory.is_some() => {
                return if reached("boot") {
                    memory
                } else {
                    Some(Self::Mom(skin))
                };
            }
            ("MnWinonaHome1F", "MnWHomeGearReceivedText") if memory.is_some() => {
                return if reached("mom") {
                    Some(Self::Mom(skin))
                } else {
                    memory
                };
            }
            ("MnWinonaFieldStation", "MnOverhaulTamarackIntroText") if memory.is_some() => {
                return if reached("choose") || reached("partner") {
                    memory
                } else {
                    Some(Self::Tamarack)
                };
            }
            ("MnWinonaFieldStation", "MnWChooseText") => return Some(Self::Memory(1)),
            ("MnWinonaFieldStation", "MnWReadingsText") if memory.is_some() => return memory,
            ("MnWinonaFieldStation", "MN_W_CHIKORITAText") => {
                return Some(Self::Partner("POUCHID"));
            }
            ("MnWinonaFieldStation", "MN_W_CYNDAQUILText") => {
                return Some(Self::Partner("KINDLIT"));
            }
            ("MnWinonaFieldStation", "MN_W_TOTODILEText") => return Some(Self::Partner("BIRCHIT")),
            _ => {}
        }
        if memory.is_some() {
            return memory;
        }
        if professor(map, label, page) {
            return Some(Self::Tamarack);
        }
        if !map.starts_with("Mn") {
            return None;
        }
        // Only an explicit speaker prefix establishes a new voice. Don't
        // infer one from a name mentioned in the body or on a town sign.
        let name = pages
            .split('\u{1e}')
            .take(page + 1)
            .filter_map(|line| line.trim_start().split_once(':').map(|(who, _)| who))
            .last()?;
        match name {
            "REED" => Some(Self::Reed),
            "MOM" if map == "MnWinonaHome1F" => Some(Self::Mom(skin)),
            _ => [
                "JOSIE", "IVY", "MOM", "COUSIN", "AIDE", "WARDEN", "MINA", "NURSE", "CLERK",
                "GUIDE",
            ]
            .into_iter()
            .find(|who| *who == name)
            .map(Self::Speaker),
        }
    }

    pub(in crate::bevy_shell) fn spawn(
        self,
        commands: &mut Commands,
        shell: &BevyRuntimeShell,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
    ) {
        let name = match self {
            Self::Memory(scene) => {
                keepsakes_album::spawn(commands, art, images, scene);
                match scene {
                    0 => "MOM",
                    1 | 2 => "TAMARACK",
                    3 => "REED",
                    _ => return,
                }
            }
            Self::Speaker(name) => name,
            Self::Mom(skin) => {
                commands.spawn((
                    art.northstar_windows.scene(Scene::Mother(skin), images),
                    SceneDialogMarker,
                    self,
                ));
                "MOM"
            }
            Self::Partner(species) => {
                let Some(front) = shell::pokemon_frame_for_art(
                    art,
                    &shell.asset_root,
                    species,
                    shell::PokemonSpriteSide::Front,
                    false,
                    images,
                ) else {
                    return;
                };
                let frame = art.portraits.present(front, images);
                commands.spawn((
                    art.northstar_windows.scene(Scene::Station, images),
                    SceneDialogMarker,
                ));
                self.stand(commands, frame);
                species
            }
            Self::Reed | Self::Tamarack => {
                let (id, name) = if self == Self::Reed {
                    ("battle-trainer:mn_rival_reed", "REED")
                } else {
                    (super::TAMARACK, "TAMARACK")
                };
                let Ok(frame) = super::battle_frame(art, &shell.asset_root, id, images) else {
                    return;
                };
                commands.spawn((
                    art.northstar_windows.scene(Scene::Station, images),
                    SceneDialogMarker,
                ));
                self.stand(commands, frame);
                name
            }
        };
        let mut tab = commands.spawn((
            art.northstar_windows.speaker(name, images),
            SceneDialogMarker,
        ));
        if matches!(self, Self::Speaker(_)) {
            tab.insert(self);
        }
    }

    fn stand(self, commands: &mut Commands, frame: shell::SpriteFrame) {
        let scale = TILE_SIZE / shell::SOURCE_TILE_SIZE as f32;
        let size = frame.size * scale;
        commands.spawn((
            Sprite {
                image: frame.handle,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(0., shell::PLAYFIELD_TOP - 77. * scale + size.y * 0.5, 3.9),
            SceneDialogMarker,
            self,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::Illustration;

    #[test]
    fn tamarack_portrait_follows_station_speech_and_yields_to_other_speakers() {
        let lab = "MnWinonaFieldStation";
        let select =
            |map, label, page, memory| Illustration::select(map, label, page, memory, "", [0; 3]);
        let pages = "Hello!\u{1e}I study the river.\u{1e}Choose a\u{1e}partner.";
        for page in 0..4 {
            let scene = Some(Illustration::Memory(1));
            assert_eq!(
                Illustration::select(
                    lab,
                    "MnOverhaulTamarackIntroText",
                    page,
                    scene,
                    pages,
                    [0; 3]
                ),
                if page < 2 {
                    Some(Illustration::Tamarack)
                } else {
                    scene
                }
            );
        }
        for (map, label) in [
            (lab, "MnWReminderText"),
            (lab, "MnNSETamarackQuestText"),
            (lab, "MnWTamarackGuideBrainerdText"),
            ("MnGrandMaraisFieldStation", "MnRewardMachinePartGivenText"),
        ] {
            assert_eq!(select(map, label, 0, None), Some(Illustration::Tamarack));
        }
        for label in [
            "MnWinonaAideReadingsText",
            "MnNSEReedArrivalText",
            "MnWBallsText",
            "MnWPokedexReceivedText",
        ] {
            assert_eq!(select(lab, label, 0, None), None);
        }
        for (label, start) in [
            ("MnWPokedexReceivedText", 1),
            ("MnNSEEggGivenText", 3),
            ("MnWTamarackGuideRestoredVisit0YesText", 3),
        ] {
            assert_eq!(select(lab, label, start - 1, None), None);
            assert_eq!(
                select(lab, label, start, None),
                Some(Illustration::Tamarack)
            );
        }
        assert_eq!(select("ElmsLab", "MnWReminderText", 0, None), None);
    }
}
