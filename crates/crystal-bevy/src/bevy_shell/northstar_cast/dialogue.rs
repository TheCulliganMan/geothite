//! Station conversations share the welcome portrait and the regular field box.
mod portrait;
#[cfg(feature = "voxel-view")]
mod studio;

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
    Visitor(&'static str, &'static str, Reaction),
    Speaker(&'static str),
    Trainer(usize, Reaction, bool),
    Partner(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell) enum Reaction {
    Listening,
    Question,
    Emphasis,
    Warm,
    Concern,
    Resolve,
}

impl Reaction {
    fn for_page(text: &str, label: &str) -> Self {
        let has = |words: &[&str]| {
            text.split(|c: char| !c.is_alphabetic())
                .any(|word| words.iter().any(|cue| word.eq_ignore_ascii_case(cue)))
        };
        if text.contains('?') {
            Self::Question
        } else if has(&["sorry", "hurt", "danger", "trapped", "worried", "shaking"]) {
            Self::Concern
        } else if has(&[
            "thanks",
            "thank",
            "glad",
            "congratulations",
            "proud",
            "welcome",
        ]) {
            Self::Warm
        } else if text.contains('!') {
            Self::Emphasis
        } else if label.ends_with("LostText") || text.contains("...") || text.contains('…') {
            Self::Concern
        } else if label.ends_with("WonText") || label.ends_with("GiftText") {
            Self::Warm
        } else if ["SeenText", "BeforeText", "RematchText"]
            .iter()
            .any(|end| label.ends_with(*end))
        {
            Self::Resolve
        } else {
            Self::Listening
        }
    }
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

// Exact label lookup for an ordinary trainer's greeting, battle result and
// repeat conversation. Scripted trainers use the same compiled battle request
// and direct speech commands prior to their own battle. Ambiguous speakers
// are omitted rather than putting the wrong person over a system message.
fn trainer_speaker(
    room: &crystal_assets::MapModule,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    label: &str,
    page: &str,
) -> Option<usize> {
    if label.is_empty() || !room.id.starts_with("Mn") {
        return None;
    }
    if page.lines().any(|line| {
        let line = line.trim_start().to_ascii_uppercase();
        [
            "RECEIVED ",
            "OBTAINED ",
            "GOT ",
            "YOU RECEIVED ",
            "YOU OBTAINED ",
            "PUT THE ",
            "YOUR POKéMON",
            "THE BAG IS",
        ]
        .iter()
        .any(|p| line.starts_with(p))
    }) {
        return None;
    }
    let direct = |r: &crystal_core::battle::start::TrainerBattleRequest| {
        [
            r.seen_text.as_str(),
            r.win_text.as_str(),
            r.loss_text.as_str(),
        ]
        .contains(&label)
    };
    let callback_speaks = |r: &crystal_core::battle::start::TrainerBattleRequest| {
        !r.callback.is_empty()
            && room.script_text_commands.iter().any(|cmd| {
                cmd.source_script == r.callback
                    && cmd.command == "jumptextfaceplayer"
                    && cmd.text_label.as_deref() == Some(label)
            })
    };
    let ordinary = room
        .trainer_scripts
        .values()
        .filter(|r| direct(r) || callback_speaks(r));
    let scripted = room
        .scripted_trainer_battles
        .iter()
        .filter(|b| {
            direct(&b.request)
                || (room.objects.iter().any(|a| a.script == b.source_script)
                    && room.script_text_commands.iter().any(|cmd| {
                        cmd.source_script == b.source_script
                            && cmd.command_index < b.loadtrainer_command_index
                            && cmd.text_label.as_deref() == Some(label)
                            && matches!(
                                cmd.command.as_str(),
                                "writetext" | "jumptextfaceplayer" | "jumptext"
                            )
                    }))
        })
        .map(|b| &b.request);
    let mut candidate = None;
    for request in ordinary.chain(scripted) {
        let index = snapshot
            .trainers
            .iter()
            .position(|t| t.trainer_id == request.trainer_id)?;
        let trainer = &snapshot.trainers[index];
        let asset = shell
            .runtime
            .trainer_portrait(&trainer.trainer_id, &trainer.trainer_class);
        if !asset.starts_with("mn_") {
            continue;
        }
        // Explicit speakers (including a leader speaking to another person)
        // must agree with this trainer's actual name.
        if let Some(speaker) = page
            .lines()
            .filter_map(|l| l.trim_start().split_once(':').map(|(who, _)| who.trim()))
            .next()
            && !speaker.eq_ignore_ascii_case(&trainer.name)
        {
            continue;
        }
        if let Some((_, old_name, old_asset)) = &candidate {
            if old_name != &trainer.name || old_asset != &asset {
                return None;
            }
        } else {
            candidate = Some((index, trainer.name.clone(), asset));
        }
    }
    candidate.map(|(index, _, _)| index)
}

impl Illustration {
    pub(in crate::bevy_shell) fn visible(
        snapshot: &RuntimeShellSnapshot,
        shell: &BevyRuntimeShell,
    ) -> Option<Self> {
        // Ordinary map trainers use a native field-notice printer while the
        // encounter intro is pending, not the script text-window snapshot.
        // The pending intro records its exact map and source object script.
        // All other field notices stay deliberately portrait-free.
        if let (Some(intro), Some(_)) = (&shell.pending_trainer_intro, &shell.field_notice)
            && snapshot.overworld.map_name == intro.origin_map_name
            && snapshot.battle.is_none()
            && snapshot.pending_shop.is_none()
            && snapshot.ui.active_pokemon_picture.is_none()
            && shell.pc_notice.is_none()
            && !shell.pokegear_menu_open
        {
            let room = shell.runtime.data().maps.get(&intro.origin_map_name)?;
            let request = room.trainer_scripts.get(&intro.source_script)?;
            let index = snapshot
                .trainers
                .iter()
                .position(|t| t.trainer_id == request.trainer_id)?;
            let trainer = &snapshot.trainers[index];
            let asset = shell
                .runtime
                .trainer_portrait(&trainer.trainer_id, &trainer.trainer_class);
            if !asset.starts_with("mn_") || !room.id.starts_with("Mn") {
                return None;
            }
            let pages = shell::visible_field_dialog_pages(snapshot, shell)?;
            let reveal = shell.field_text_reveal.as_ref();
            let page = reveal.map_or(0, |r| r.page_index);
            let current = pages.get(page).map_or("", String::as_str);
            if current.trim() == "DOUBLE BATTLE" {
                return None;
            }
            let speaking = reveal.is_some_and(|r| {
                r.visible_chars < current.chars().count() && (r.visible_chars / 3) % 2 == 1
            });
            return Some(Self::Trainer(
                index,
                Reaction::for_page(current, &request.seen_text),
                speaking,
            ));
        }
        let memory = keepsakes_album::visible_scene(snapshot, shell).map(Self::Memory);
        if !snapshot.ui.text_window_open
            || snapshot.battle.is_some()
            || snapshot.ui.active_pokemon_picture.is_some()
            || shell.field_notice.is_some()
            || shell.pc_notice.is_some()
            || shell.pokegear_menu_open
            || snapshot.pending_shop.is_some()
        {
            return None;
        }
        // A field choice anchored at the top left covers the speaker's face.
        // Keep the scene visible until the player returns to the conversation.
        if snapshot.ui.menu.as_ref().is_some_and(|menu| {
            menu.window_open
                && !menu.layout.vertical_menus.is_empty()
                && matches!(menu.coords.or(menu.layout.declared_coords), Some([0, 0, ..]))
        }) {
            return memory;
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
            && map == "MnGrandMaraisFieldStation"
            && !shell.runtime.data().maps.get(map).is_some_and(|room| {
                room.objects
                    .iter()
                    .any(|actor| actor.sprite == "SPRITE_MN_PROF_TAMARACK")
            })
        {
            return None;
        }
        let dynamic = (|| {
            // Match compiled trainer speaker bindings, not a name guessed
            // from a nearby sprite or a word in a narrator's message.
            let room = shell.runtime.data().maps.get(map)?;
            let current = pages.split('\u{1e}').nth(page).unwrap_or_default();
            let index = trainer_speaker(room, snapshot, shell, label, current)?;
            let speaking = reveal.is_some_and(|r| {
                r.visible_chars < current.chars().count() && (r.visible_chars / 3) % 2 == 1
            });
            Some(Self::Trainer(
                index,
                Reaction::for_page(current, label),
                speaking,
            ))
        })();
        if let (Some(Self::Visitor(_, old, _)), Some(Self::Trainer(index, _, _))) =
            (selected, dynamic)
        {
            let trainer = snapshot.trainers.get(index)?;
            let asset = shell
                .runtime
                .trainer_portrait(&trainer.trainer_id, &trainer.trainer_class);
            if old.strip_prefix("battle-trainer:") != Some(asset.as_str()) {
                return dynamic;
            }
        }
        selected.or(dynamic)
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
            ("MnWinonaHome1F", "MnWHomeIntroText") => return Some(Self::Mom(skin)),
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
        if !map.starts_with("Mn") {
            return None;
        }
        // An explicit voice takes precedence over legacy station labels.
        // Gale now staffs Grand Marais in the current edition.
        let speaker = pages
            .split('\u{1e}')
            .take(page + 1)
            .flat_map(str::lines)
            .filter_map(|line| line.trim_start().split_once(':').map(|(who, _)| who.trim()))
            .last();
        if speaker.is_none() && professor(map, label, page) {
            return Some(Self::Tamarack);
        }
        let name = speaker?;
        if name.eq_ignore_ascii_case("TAMARACK") {
            return Some(Self::Tamarack);
        }
        let current = pages.split('\u{1e}').nth(page).unwrap_or_default();
        if map == "MnRyansHouse" && name.eq_ignore_ascii_case("ADENA") {
            let reaction = match (label, page) {
                ("MnAdenaChallengeText", 0 | 4) => Reaction::Resolve,
                ("MnAdenaAfterText", 2) => Reaction::Warm,
                _ => Reaction::for_page(current, label),
            };
            return Some(Self::Visitor("ADENA", super::CABIN_ADENA, reaction));
        }
        if map == "MnRyansHouse" && name.eq_ignore_ascii_case("RYAN") {
            let reaction = match (label, page) {
                ("MnRyanChampionText", 0 | 4 | 5) => Reaction::Resolve,
                ("MnRyanAfterText", 3) => Reaction::Warm,
                _ => Reaction::for_page(current, label),
            };
            return Some(Self::Visitor("RYAN", super::CABIN_RYAN, reaction));
        }
        if let Some(&(speaker, id)) = portrait::CAST
            .iter()
            .find(|(who, _)| who.eq_ignore_ascii_case(name))
        {
            let reaction = Reaction::for_page(current, label);
            return Some(Self::Visitor(speaker, id, reaction));
        }
        match name {
            "MOM" if map == "MnWinonaHome1F" => Some(Self::Mom(skin)),
            _ => ["MOM", "AIDE", "WARDEN", "NURSE", "CLERK", "GUIDE"]
                .into_iter()
                .find(|who| *who == name)
                .map(Self::Speaker),
        }
    }

    pub(in crate::bevy_shell) fn spawn(
        self,
        commands: &mut Commands,
        snapshot: &RuntimeShellSnapshot,
        shell: &BevyRuntimeShell,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
    ) {
        #[cfg(feature = "voxel-view")]
        if art.portraits.enabled && self.model(commands, snapshot, shell, art, images) {
            return;
        }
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
                    art.northstar_windows.scene(
                        super::super::northstar_window::Starter::scene(species),
                        images,
                    ),
                    SceneDialogMarker,
                ));
                self.stand(commands, frame);
                species
            }
            Self::Trainer(index, reaction, speaking) => {
                let Some(trainer) = snapshot.trainers.get(index) else {
                    return;
                };
                let asset = shell
                    .runtime
                    .trainer_portrait(&trainer.trainer_id, &trainer.trainer_class);
                let asset = format!("battle-trainer:{asset}");
                let map = &snapshot.overworld.map_name;
                let slot = speaking as usize;
                if let Some((place, actor, sprite, transform)) =
                    &art.northstar_windows.trainer_talk[slot]
                    && actor == &self
                    && place == map
                    && images.contains(&sprite.image)
                {
                    commands.spawn(((sprite.clone(), *transform), SceneDialogMarker, self));
                } else if let Ok(frame) =
                    super::battle_frame(art, &shell.asset_root, &asset, images)
                    && let Some(source) = images.get(&frame.handle)
                    && let Some(pixels) = source.data.as_deref()
                    && pixels.len() == 56 * 56 * 4
                {
                    let card = portrait::trainer_card(
                        snapshot,
                        &asset,
                        &trainer.name,
                        reaction,
                        speaking,
                        pixels,
                    );
                    let (sprite, transform) = card.sprite(images, &mut None, 4., 20., 3.9);
                    art.northstar_windows.trainer_talk[slot] =
                        Some((map.clone(), self, sprite.clone(), transform));
                    commands.spawn(((sprite, transform), SceneDialogMarker, self));
                } else {
                    return;
                }
                return;
            }
            Self::Visitor(name, id, reaction) => {
                let map = &snapshot.overworld.map_name;
                if let Some((place, actor, sprite, transform)) = &art.northstar_windows.visitor
                    && actor == &self
                    && place == map
                    && images.contains(&sprite.image)
                {
                    commands.spawn(((sprite.clone(), *transform), SceneDialogMarker, self));
                    return;
                } else if let Ok(frame) = super::battle_frame(art, &shell.asset_root, id, images)
                    && let Some(source) = images.get(&frame.handle)
                    && let Some(pixels) = source.data.as_deref()
                    && pixels.len() == 56 * 56 * 4
                {
                    let card = portrait::card(snapshot, name, reaction, pixels);
                    let (sprite, transform) = card.sprite(images, &mut None, 4., 20., 3.9);
                    art.northstar_windows.visitor =
                        Some((map.clone(), self, sprite.clone(), transform));
                    commands.spawn(((sprite, transform), SceneDialogMarker, self));
                    return;
                }
                name
            }
            Self::Tamarack => {
                let Ok(frame) =
                    super::battle_frame(art, &shell.asset_root, super::TAMARACK, images)
                else {
                    return;
                };
                commands.spawn((
                    art.northstar_windows.scene(Scene::Station, images),
                    SceneDialogMarker,
                ));
                self.stand(commands, frame);
                "TAMARACK"
            }
        };
        let mut tab = commands.spawn((
            art.northstar_windows.speaker(name, images),
            SceneDialogMarker,
        ));
        if matches!(
            self,
            Self::Speaker(_) | Self::Visitor(..) | Self::Trainer(..)
        ) {
            tab.insert(self);
        }
    }

    fn stand(self, commands: &mut Commands, frame: shell::SpriteFrame) {
        let scale = TILE_SIZE / shell::SOURCE_TILE_SIZE as f32;
        let size = frame.size * scale;
        let mut picture = commands.spawn((
            Sprite {
                image: frame.handle,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(0., shell::PLAYFIELD_TOP - 77. * scale + size.y * 0.5, 3.9),
            SceneDialogMarker,
            self,
        ));
        if matches!(self, Self::Partner(_)) {
            picture.insert(shell::menu_pokemon::Portrait);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Illustration;

    #[test]
    fn explicit_dialogue_cues_switch_on_either_line() {
        let clinic = "MnRochesterPokecenter1F";
        let call = "ELLIS: TEAM ICE!\u{1e}Click.\nIVY: VOSS!\u{1e}He runs TEAM ICE.";
        for (page, expected) in ["ELLIS", "IVY", "IVY"].into_iter().enumerate() {
            assert!(matches!(
                Illustration::select(clinic, "MnLifeCutText", page, None, call, [0; 3]),
                Some(Illustration::Visitor(name, _, _)) if name == expected
            ));
        }
        assert!(matches!(
            Illustration::select(
                "MnGrandMaraisFieldStation",
                "MnGrandMaraisWelcomeText",
                0,
                None,
                "GALE: BIRCHIT sits",
                [0; 3],
            ),
            Some(Illustration::Visitor("GALE", _, _))
        ));
    }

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
