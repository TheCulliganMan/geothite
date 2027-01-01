//! Repeat battles use ordinary compiled scripts and the authoritative trainer engine.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use crystal_core::battle::double_trainers;
use crystal_core::{
    battle::start::{
        TrainerBattleRequest, TrainerBattleStartStatus, trainer_battle_start_from_trainer,
    },
    models::{LearnedMove, Party, Pokemon, Trainer},
    state::{GameState, ScriptReturnFrame},
    world::session::{OverworldInteraction, OverworldInteractionTarget},
};
use serde_json::{Value, json};

use crate::{CompiledGamePack, GameDataSet};

#[cfg(test)]
#[path = "double_trainer_tests.rs"]
mod double_trainer_tests;

pub const TRAINER_REMATCHES_MANIFEST_ID: &str = "trainer-rematches";
const SCRIPT_PREFIX: &str = "GeothiteRematch_";
const TALK_PREFIX: &str = "GeothiteRematch_Talk_";

fn script_label(map: &str, trainer: &str) -> String {
    format!("{SCRIPT_PREFIX}{map}_{trainer}")
}

pub(crate) fn talk_script_label(map: &str, trainer: &str, original: &str) -> String {
    format!("{TALK_PREFIX}{map}_{trainer}_{original}")
}

pub(crate) fn win_key(map: &str, trainer: &str) -> String {
    format!("GEOTHITE_TRAINER_WON_{map}_{trainer}")
}

pub(crate) fn command(name: &str, args: &[&str]) -> Value {
    json!({"command": name, "args": args})
}

fn rematch_text([first, second]: [&str; 2]) -> Value {
    json!([
        command("text", &[&format!("\"{first}\"")]),
        command("line", &[&format!("\"{second}\"")]),
        command("done", &[]),
    ])
}

/// Compose with a verified native, browser, or TUI pack without copying source content.
pub fn build_trainer_rematches_modpack(base: &CompiledGamePack) -> Result<CompiledGamePack> {
    crate::verify_compiled_game_pack_for_runtime(base)?;
    ensure!(
        !base.data.trainer_rematches,
        "base already enables trainer rematches"
    );
    let mut pack = base.clone();
    let map_names = pack.data.map_name_by_constant_from_attributes()?;
    for (map, module) in &mut pack.data.maps {
        let requests: BTreeMap<_, _> = module
            .trainer_scripts
            .values()
            .chain(
                module
                    .scripted_trainer_battles
                    .iter()
                    .map(|battle| &battle.request),
            )
            .map(|request| (request.trainer_id.clone(), request.clone()))
            .collect();
        if requests.is_empty() {
            continue;
        }
        let victory = format!("{SCRIPT_PREFIX}{map}_WinText");
        let loss = format!("{SCRIPT_PREFIX}{map}_LossText");
        let mut scripts = BTreeMap::new();
        for (label, lines) in [
            (&victory, ["You win again!", "Come back anytime!"]),
            (&loss, ["Training paid off!", "Try again anytime!"]),
        ] {
            scripts.insert(label.clone(), rematch_text(lines));
        }
        for request in requests.values() {
            let (intro, lines) = if double_trainers::is_double_trainer(
                &request.trainer_class,
                &request.trainer_id,
            ) {
                ("DoublesIntroText", ["Two on two again!", "Here we go!"])
            } else {
                ("IntroText", ["I've trained hard!", "Let's go again!"])
            };
            let challenge = format!("{SCRIPT_PREFIX}{map}_{intro}");
            scripts
                .entry(challenge.clone())
                .or_insert_with(|| rematch_text(lines));
            let label = script_label(map, &request.trainer_id);
            ensure!(
                !module.scripts.contains_key(&label),
                "rematch script collision: {label}"
            );
            scripts.insert(
                label,
                json!([
                    command("faceplayer", &[]),
                    command("opentext", &[]),
                    command("writetext", &[&challenge]),
                    command("waitbutton", &[]),
                    command("closetext", &[]),
                    command("winlosstext", &[&victory, &loss]),
                    command(
                        "loadtrainer",
                        &[&request.trainer_class, &request.trainer_id]
                    ),
                    command("startbattle", &[]),
                    command("reloadmapafterbattle", &[]),
                    command("end", &[]),
                ]),
            );
        }
        // Call the existing conversation as a subroutine. Its normal end (or
        // jumptext return) resumes here only after every authored text page
        // and prompt has finished. No original command indexes are changed.
        let roots: BTreeSet<_> = module
            .objects
            .iter()
            .map(|object| object.script.as_str())
            .chain(
                module
                    .trainer_scripts
                    .values()
                    .map(|request| request.source_script.as_str()),
            )
            .chain(
                module
                    .scripted_trainer_battles
                    .iter()
                    .map(|battle| battle.source_script.as_str()),
            )
            .collect();
        for root in roots {
            let closure = crate::runtime_module_script_subset(&module.scripts, [root], false);
            for request in module.trainer_scripts.values().chain(
                module
                    .scripted_trainer_battles
                    .iter()
                    .map(|battle| &battle.request),
            ) {
                if !closure.contains_key(&request.source_script) {
                    continue;
                }
                let label = talk_script_label(map, &request.trainer_id, root);
                ensure!(
                    !module.scripts.contains_key(&label),
                    "rematch conversation collision: {label}"
                );
                scripts.insert(
                    label,
                    json!([
                        command("scall", &[root]),
                        command("sjump", &[&script_label(map, &request.trainer_id)]),
                    ]),
                );
            }
        }
        // Compile only the added scripts. Original scripts and their command
        // indexes remain intact, including all story rewards and callbacks.
        module
            .scripted_trainer_battles
            .extend(crate::parse_scripted_trainer_battles(map, &scripts)?);
        module
            .script_object_commands
            .extend(crate::parse_script_object_commands(map, &scripts)?);
        module
            .script_text_commands
            .extend(crate::parse_script_text_commands(map, &scripts)?);
        module
            .script_text_bodies
            .extend(crate::parse_script_text_bodies(map, &scripts)?);
        module
            .script_map_commands
            .extend(crate::parse_script_map_commands(map, &scripts, &map_names)?);
        // Calls into the original conversation need its labels in the
        // resolver, while only newly added commands belong in the overlay.
        let mut control_sources = module.scripts.clone();
        control_sources.extend(scripts.clone());
        module.script_control_commands.extend(
            crate::parse_script_control_commands(map, &control_sources)?
                .into_iter()
                .filter(|entry| scripts.contains_key(&entry.source_script)),
        );
        module
            .script_runtime_commands
            .extend(crate::parse_script_runtime_commands(map, &scripts)?);
        module.scripts.extend(scripts);
    }
    pack.data.trainer_rematches = true;
    pack.report
        .manifests
        .push(TRAINER_REMATCHES_MANIFEST_ID.into());
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(&pack)?;
    Ok(pack)
}

impl GameDataSet {
    pub fn is_trainer_rematch_script(&self, source: &str) -> bool {
        crate::gear_rematches::script(source)
            || (self.trainer_rematches && source.starts_with(SCRIPT_PREFIX))
    }

    pub(crate) fn uses_scaled_trainer(&self, source: &str, trainer: &str) -> bool {
        self.is_trainer_rematch_script(source)
            || (self.minnesota_trainer_scaling && trainer.starts_with("MN_"))
    }

    pub(crate) fn record_trainer_rematch_win(
        &self,
        state: &mut GameState,
        map: &str,
        trainer: &str,
    ) {
        self.field_win(state, map, trainer);
        if self.trainer_rematches || crate::ryans_challenge::is_challenger(trainer) {
            // Script memory is persisted in ordinary saves, like the PvE counters.
            state
                .script_runtime
                .memory
                .insert(win_key(map, trainer), "1".into());
        }
    }

    /// Only explicit object conversations enter this route. Sight, coordinate
    /// events, phone calls, and post-battle callbacks retain their authored flow.
    pub(crate) fn trainer_rematch_interaction(
        &self,
        state: &GameState,
        interaction: &OverworldInteraction,
    ) -> Result<Option<String>> {
        if self.maps.get(&interaction.map_name).is_some_and(|room| {
            room.scripts.contains_key(&format!("MnFieldReturn_{}", interaction.script))
        }) {
            return Ok(self.field_talk(state, interaction));
        }
        if !self.trainer_rematches
            || !matches!(
                &interaction.target,
                OverworldInteractionTarget::Object { .. }
            )
        {
            return Ok(None);
        }
        let module = self.map_module(&interaction.map_name)?;
        let closure = crate::runtime_module_script_subset(
            &module.scripts,
            [interaction.script.as_str()],
            false,
        );
        // Finish deferred story rewards (notably Whitney's/Clair's badges
        // and bag-full TM retries) before appending a leader's rematch.
        for flag in module.script_flag_commands.iter().filter(|flag| {
            closure.contains_key(&flag.source_script) && flag.command.starts_with("set")
        }) {
            // League defeat flags reset for each challenge. Let the authored
            // battle open its doors again before offering optional rematches.
            if flag.flag_id.starts_with("EVENT_BEAT_")
                && module.script_flag_commands.iter().any(|check| {
                    check.command == "checkevent"
                        && check.flag_id == flag.flag_id
                        && closure.contains_key(&check.source_script)
                })
                && !state
                    .flags
                    .is_event_flag_set(&flag.flag_id)
                    .unwrap_or(false)
            {
                return Ok(None);
            }
            if crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS
                .contains(&flag.flag_id.as_str())
                && !state
                    .flags
                    .is_engine_flag_set(&flag.flag_id)
                    .unwrap_or(false)
            {
                return Ok(None);
            }
            if (flag.flag_id.starts_with("EVENT_GOT_TM")
                || flag.flag_id.starts_with("EVENT_RECEIVED_TM"))
                && !state
                    .flags
                    .is_event_flag_set(&flag.flag_id)
                    .unwrap_or(false)
            {
                return Ok(None);
            }
        }
        let mut seen = BTreeSet::new();
        let mut eligible = Vec::new();
        for request in module.trainer_scripts.values().chain(
            module
                .scripted_trainer_battles
                .iter()
                .map(|battle| &battle.request),
        ) {
            if !closure.contains_key(&request.source_script) || !seen.insert(&request.trainer_id) {
                continue;
            }
            let recorded = state
                .script_runtime
                .memory
                .contains_key(&win_key(&interaction.map_name, &request.trainer_id));
            let flag = if !request.event_flag.is_empty() {
                request.event_flag.clone()
            } else {
                // Leaders' scripted requests have no event flag; their original
                // scripts own EVENT_BEAT_<class>. Respect existing progression.
                format!("EVENT_BEAT_{}", request.trainer_class)
            };
            let defeated = state.flags.is_event_flag_set(&flag).unwrap_or(false)
                || (request.event_flag.is_empty() && recorded);
            if defeated {
                // Keep the ordinary post-battle conversation available even
                // when the player cannot field both partners for a rematch.
                if double_trainers::is_double_trainer(&request.trainer_class, &request.trainer_id)
                    && !state.can_start_double_battle()
                {
                    continue;
                }
                let trainer = self
                    .trainers
                    .get(&request.trainer_id)
                    .context("rematch trainer missing")?;
                eligible.push((
                    trainer.party.iter().map(|p| p.level).max().unwrap_or(0),
                    &request.trainer_id,
                ));
            }
        }
        // Phone trainers and rivals can have several authored teams. Use the
        // strongest team actually beaten, never a future story team's roster.
        eligible.sort_unstable();
        Ok(eligible
            .last()
            .map(|(_, id)| talk_script_label(&interaction.map_name, id, &interaction.script)))
    }

    /// If an authored conversation itself offers a battle (for example a
    /// ready phone trainer), finish its dialogue at startbattle and resume
    /// the wrapper's appended line. The runtime unwinds through ordinary
    /// recorded call-stack mutations, so only one scaled battle starts and
    /// no original battle rewards/continuations are replayed.
    pub fn trainer_rematch_dialogue_return(&self, state: &GameState) -> Option<ScriptReturnFrame> {
        if !self.trainer_rematches {
            return None;
        }
        state
            .script_runtime
            .call_stack
            .iter()
            .rev()
            .find(|frame| {
                frame.source_script.starts_with(TALK_PREFIX) && frame.next_command_index == 1
            })
            .cloned()
    }

    pub(crate) fn custom_trainer_battle_start(
        &self,
        state: &GameState,
        request: TrainerBattleRequest,
    ) -> Result<TrainerBattleStartStatus> {
        let scaling = self
            .uses_scaled_trainer(&request.source_script, &request.trainer_id)
            .then_some(state);
        let team = self.prepared_trainer_team(&request, &state.storage.party, scaling)?;
        let mut start = trainer_battle_start_from_trainer(
            &team,
            &self.pokemon,
            &self.learnsets,
            &self.moves,
            &self.growth_rates,
            request,
        )?;
        if crate::ryans_challenge::is_challenger(&start.trainer_id) {
            crate::ryans_challenge::apply_training(&mut start);
        }
        Ok(TrainerBattleStartStatus::Started(start))
    }

    /// Predict the lead art for an ordinary Minnesota trainer on a worker.
    /// Special battles and collection-scaled teams need more than the party
    /// level, so leave those to the confirmed encounter. A failed prediction
    /// never changes battle eligibility or the authoritative lineup.
    pub fn minnesota_trainer_lead_hint(
        &self,
        request: &TrainerBattleRequest,
        party: &Party,
    ) -> Option<String> {
        if !request.trainer_id.starts_with("MN_")
            || request.trainer_id.starts_with("MN_JOSIE_")
            || self.uses_scaled_trainer(&request.source_script, &request.trainer_id)
        {
            return None;
        }
        let team = self.prepared_trainer_team(request, party, None).ok()?;
        Some(team.party.into_iter().next()?.species)
    }

    fn prepared_trainer_team(
        &self,
        request: &TrainerBattleRequest,
        party: &Party,
        scaling: Option<&GameState>,
    ) -> Result<Trainer> {
        let trainer = self
            .trainers
            .get(&request.trainer_id)
            .context("custom trainer missing")?;
        let revised = crate::operations_guard::replacement(self, trainer)?;
        let trainer = revised.as_ref().unwrap_or(trainer);
        let mut team = if let Some(state) = scaling {
            let ace = if crate::gear_rematches::script(&request.source_script) {
                self.field_ace(state, request)?
            } else {
                self.scaled_trainer_level(state, trainer)?
            };
            self.rematch_trainer_at_ace(trainer, ace)?
        } else if let Some(journey) = self.journey_team(&request.trainer_id) {
            let mut team = journey.prepare(self, trainer)?;
            crate::journey_lessons::adjust(self, trainer, &mut team);
            team
        } else if let Some(lesson) = self.campaign_battle(&request.trainer_id) {
            let mut team = trainer.clone();
            lesson.prepare(self, &mut team, lesson.ace(party))?;
            crate::journey_lessons::adjust(self, trainer, &mut team);
            team
        } else {
            trainer.clone()
        };
        if request.trainer_id.starts_with("MN_JOSIE_") {
            self.adapt_friend_team(&mut team, party)?;
        }
        crate::gym_specialties::prepare(self, &mut team)?;
        crate::battle_quality::prepare(self, &mut team)?;
        crate::local_trainer_ecology::prepare(self, &mut team)?;
        crate::local_trainer_ecology::refine(self, &mut team)?;
        crate::local_trainer_ecology::seasonal_refine(self, &mut team)?;
        crate::local_trainer_ecology::identity_refine(self, &mut team)?;
        Ok(team)
    }

    fn scaled_trainer_level(&self, state: &GameState, trainer: &Trainer) -> Result<u8> {
        let authored_ace = trainer
            .party
            .iter()
            .map(|p| p.level)
            .max()
            .context("empty trainer team")?;
        // Minnesota difficulty follows the current collection, so depositing
        // a strong Pokemon or swapping the active team cannot lower opponents.
        // Stock rematches retain their existing active-party scaling.
        let collection_scaling =
            self.minnesota_trainer_scaling && trainer.trainer_id.starts_with("MN_");
        let stored = state
            .storage
            .pc_boxes
            .iter()
            .filter(|_| collection_scaling)
            .flat_map(|pc_box| pc_box.pokemon.iter());
        let mut levels: Vec<_> = state
            .storage
            .party
            .pokemon
            .iter()
            .chain(stored)
            .flatten()
            .filter(|p| !p.is_egg)
            .map(|p| u16::from(p.level))
            .collect();
        levels.sort_unstable_by(|a, b| b.cmp(a));
        levels.truncate(3);
        let anchor = if levels.is_empty() {
            authored_ace
        } else if collection_scaling {
            // The maximum is monotone as the collection grows. An average can
            // drop when a weak catch fills a previously empty top-three slot.
            levels[0] as u8
        } else {
            ((levels.iter().sum::<u16>() + levels.len() as u16 / 2) / levels.len() as u16) as u8
        };
        Ok(anchor.max(authored_ace).clamp(1, 100))
    }

    pub(crate) fn rematch_trainer_at_ace(&self, trainer: &Trainer, ace: u8) -> Result<Trainer> {
        let authored_ace = trainer
            .party
            .iter()
            .map(|p| p.level)
            .max()
            .context("empty trainer team")?;
        ensure!((authored_ace..=100).contains(&ace), "invalid rematch level");
        if crate::ryans_challenge::is_challenger(&trainer.trainer_id) {
            // Both cabin teams are already at the cap. Keep their custom moves.
            return Ok(trainer.clone());
        }
        let original = crate::materialize_trainer_party(
            trainer,
            &self.pokemon,
            &self.learnsets,
            &self.moves,
            &self.growth_rates,
        )?;
        let mut scaled = trainer.clone();
        for (slot, original) in scaled.party.iter_mut().zip(original) {
            let authored_level = slot.level;
            slot.level += ace - authored_ace;
            if self.minnesota_trainer_scaling && trainer.trainer_id.starts_with("MN_") {
                slot.species = self.rematch_evolved_species(&slot.species, slot.level)?;
            }
            slot.moves =
                self.rematch_moves(&original, authored_level, slot.level, &slot.species)?;
        }
        self.retain_gym_prize_move(trainer, &mut scaled)?;
        Ok(scaled)
    }

    // A Minnesota leader demonstrates the TM they hand over after this match.
    // Read the reward from the same gym script the player will actually run.
    fn retain_gym_prize_move(&self, authored: &Trainer, scaled: &mut Trainer) -> Result<()> {
        // Brannic's two opening orders share the Capitol Badge and prize.
        let challenge_id = match authored.trainer_id.as_str() {
            "MN_GYM_4_WORKSHOP" => "MN_GYM_4",
            id => id,
        };
        if !self.minnesota_trainer_scaling
            || !challenge_id
                .strip_prefix("MN_GYM_")
                .is_some_and(|id| matches!(id.as_bytes(), [b'1'..=b'8']))
        {
            return Ok(());
        }
        let prize = self
            .maps
            .values()
            .filter(|m| m.id.starts_with("Mn") && m.id.ends_with("Gym"))
            .find_map(|gym| {
                let challenge = gym
                    .scripted_trainer_battles
                    .iter()
                    .find(|b| b.request.trainer_id == challenge_id)?;
                let reward = format!("{}Reward", challenge.source_script);
                gym.script_item_grants
                    .iter()
                    .filter(|g| g.source_script == reward)
                    .find_map(|g| self.items.get(&g.item_id)?.tmhm_move.as_deref())
            });
        let Some(prize) = prize else { return Ok(()) };
        if scaled
            .party
            .iter()
            .any(|p| p.moves.iter().any(|m| m.name == prize))
        {
            return Ok(());
        }
        if let Some((_, carrier)) = authored
            .party
            .iter()
            .zip(&mut scaled.party)
            .find(|(p, _)| p.moves.iter().any(|m| m.name == prize))
        {
            // Keep the newest level-up moves. The usual four-slot FIFO has
            // already dropped this TM; give it the oldest remaining slot.
            let pp = self.moves.get(prize).context("gym prize move missing")?.pp;
            let lesson = LearnedMove {
                name: prize.to_owned(),
                current_pp: pp,
                pp_ups: 0,
            };
            if carrier.moves.len() == 4 {
                carrier.moves[0] = lesson;
            } else {
                carrier.moves.push(lesson);
            }
        }
        Ok(())
    }

    /// Only level-triggered evolutions are implied by training. Stones, trades,
    /// friendship and branching choices remain part of the authored roster.
    /// Returns an error on a cycle or a missing evolution target.
    pub(crate) fn rematch_evolved_species(&self, species: &str, level: u8) -> Result<String> {
        let mut species = species.to_owned();
        let mut visited = BTreeSet::new();
        while visited.insert(species.clone()) {
            let next = self.evolutions.0.get(&species).and_then(|entries| {
                entries.iter().find(|entry| {
                    entry.method == "LEVEL" && entry.level.is_some_and(|required| required <= level)
                })
            });
            let Some(next) = next else {
                return Ok(species);
            };
            ensure!(
                self.pokemon.contains_key(&next.species),
                "trainer evolution target missing"
            );
            species.clone_from(&next.species);
        }
        anyhow::bail!("cycle in trainer evolution family: {species}")
    }

    fn rematch_moves(
        &self,
        original: &Pokemon,
        authored: u8,
        level: u8,
        species: &str,
    ) -> Result<Vec<LearnedMove>> {
        let mut moves: Vec<_> = original.moves.iter().map(|m| m.name.clone()).collect();
        for entry in self
            .learnsets
            .get(species)
            .context("rematch learnset missing")?
            .iter()
            .filter(|entry| {
                entry.0 <= level && (species != original.species.id || entry.0 > authored)
            })
        {
            if !moves.contains(&entry.1) {
                if moves.len() == 4 {
                    moves.remove(0);
                }
                moves.push(entry.1.clone());
            }
        }
        moves
            .into_iter()
            .map(|name| {
                let pp = self.moves.get(&name).context("rematch move missing")?.pp;
                Ok(LearnedMove {
                    name,
                    current_pp: pp,
                    pp_ups: 0,
                })
            })
            .collect()
    }
}
