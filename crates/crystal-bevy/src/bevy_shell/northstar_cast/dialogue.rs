//! Station conversations share the welcome portrait and the regular field box.

use bevy::prelude::{Assets, Commands, Component, Image, Sprite, Transform, default};
use crystal_runtime::RuntimeShellSnapshot;

use crate::bevy_shell::{
    self as shell, BevyRuntimeShell, RenderedTilesetArt, SceneDialogMarker, TILE_SIZE,
    keepsakes_album,
};

#[derive(Component, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell) enum Illustration {
    Memory(usize),
    Tamarack,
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
            return memory;
        }
        let text = snapshot.ui.text.as_ref()?;
        let page = shell
            .field_text_reveal
            .as_ref()
            .map_or(0, |reveal| reveal.page_index);
        let map = &snapshot.overworld.map_name;
        let selected = Self::select(map, &text.label, page, memory);
        // Some earlier editions assigned the northern station to a local
        // researcher under the same script labels.
        if selected == Some(Self::Tamarack)
            && !shell.runtime.data().maps.get(map).is_some_and(|room| {
                room.objects
                    .iter()
                    .any(|actor| actor.sprite == "SPRITE_MN_PROF_TAMARACK")
            })
        {
            return memory;
        }
        selected
    }

    fn select(map: &str, label: &str, page: usize, memory: Option<Self>) -> Option<Self> {
        // Show the partners or the stranded nest before cutting back to
        // Tamarack. The full illustrations remain available in the album.
        if page == 0 && memory.is_some() {
            memory
        } else if professor(map, label, page) {
            Some(Self::Tamarack)
        } else {
            memory
        }
    }

    pub(in crate::bevy_shell) fn spawn(
        self,
        commands: &mut Commands,
        shell: &BevyRuntimeShell,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
    ) {
        match self {
            Self::Memory(scene) => keepsakes_album::spawn(commands, art, images, scene),
            Self::Tamarack => {
                // Missing optional art must never interrupt a conversation.
                let Ok(frame) =
                    super::battle_frame(art, &shell.asset_root, super::TAMARACK, images)
                else {
                    return;
                };
                // A native 56 px portrait rests against the left side of the
                // window, clear of the central actors and the yes/no box.
                commands.spawn((art.northstar_windows.portrait(images), SceneDialogMarker));
                let (x, y) = shell::field_window_center(0.5, 5., 7., 7.);
                commands.spawn((
                    Sprite {
                        image: frame.handle,
                        custom_size: Some(
                            frame.size * (TILE_SIZE / shell::SOURCE_TILE_SIZE as f32),
                        ),
                        ..default()
                    },
                    Transform::from_xyz(x, y, 3.9),
                    SceneDialogMarker,
                    self,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Illustration;

    #[test]
    fn tamarack_portrait_follows_station_speech_and_yields_to_other_speakers() {
        let lab = "MnWinonaFieldStation";
        for (label, scene) in [("MnOverhaulTamarackIntroText", 1), ("MnWReadingsText", 2)] {
            let picture = Some(Illustration::Memory(scene));
            assert_eq!(Illustration::select(lab, label, 0, picture), picture);
            assert_eq!(
                Illustration::select(lab, label, 1, picture),
                Some(Illustration::Tamarack)
            );
            assert_eq!(
                Illustration::select(lab, label, 0, None),
                Some(Illustration::Tamarack)
            );
        }
        for (map, label) in [
            (lab, "MnWReminderText"),
            (lab, "MnNSETamarackQuestText"),
            (lab, "MnWTamarackGuideBrainerdText"),
            ("MnGrandMaraisFieldStation", "MnRewardMachinePartGivenText"),
        ] {
            assert_eq!(
                Illustration::select(map, label, 0, None),
                Some(Illustration::Tamarack)
            );
        }
        for label in [
            "MnWinonaAideReadingsText",
            "MnNSEReedArrivalText",
            "MnWBallsText",
            "MnWPokedexReceivedText",
        ] {
            assert_eq!(Illustration::select(lab, label, 0, None), None);
        }
        for (label, start) in [
            ("MnWPokedexReceivedText", 1),
            ("MN_W_TOTODILEText", 2),
            ("MnNSEEggGivenText", 3),
            ("MnWTamarackGuideRestoredVisit0YesText", 3),
        ] {
            assert_eq!(Illustration::select(lab, label, start - 1, None), None);
            assert_eq!(
                Illustration::select(lab, label, start, None),
                Some(Illustration::Tamarack)
            );
        }
        assert_eq!(
            Illustration::select("ElmsLab", "MnWReminderText", 0, None),
            None
        );
    }
}
