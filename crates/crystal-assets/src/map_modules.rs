#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapModule {
    pub id: String,
    pub attributes: MapAttributes,
    pub scripts: MapScripts,
    pub trainer_scripts: BTreeMap<String, TrainerBattleRequest>,
    pub scripted_trainer_battles: Vec<ScriptedTrainerBattle>,
    pub scripted_wild_battles: Vec<ScriptedWildBattle>,
    pub script_item_grants: Vec<ScriptItemGrant>,
    pub script_item_checks: Vec<ScriptItemAccess>,
    pub script_item_takes: Vec<ScriptItemAccess>,
    pub script_economy_commands: Vec<ScriptEconomyCommand>,
    pub gift_pokemon_scripts: Vec<GiftPokemonScript>,
    pub script_flag_commands: Vec<ScriptFlagCommand>,
    pub script_scene_commands: Vec<ScriptSceneCommand>,
    pub script_audio_commands: Vec<ScriptAudioCommand>,
    pub script_block_changes: Vec<ScriptBlockChange>,
    pub script_object_commands: Vec<ScriptObjectCommand>,
    pub script_movements: Vec<ScriptMovement>,
    pub script_map_commands: Vec<ScriptMapCommand>,
    pub script_text_commands: Vec<ScriptTextCommand>,
    pub script_text_bodies: BTreeMap<String, ScriptTextBody>,
    pub script_menu_definitions: BTreeMap<String, ScriptMenuDefinition>,
    pub script_vertical_menus: BTreeMap<String, ScriptVerticalMenuDefinition>,
    pub script_elevators: BTreeMap<String, ScriptElevatorDefinition>,
    pub script_variable_commands: Vec<ScriptVariableCommand>,
    pub script_control_commands: Vec<ScriptControlCommand>,
    pub script_field_pickups: Vec<ScriptFieldPickup>,
    pub script_shop_commands: Vec<ScriptShopCommand>,
    pub script_phone_commands: Vec<ScriptPhoneCommand>,
    pub script_runtime_commands: Vec<ScriptRuntimeCommand>,
    pub script_swarm_commands: Vec<ScriptSwarmCommand>,
    pub map_script_section_commands: Vec<MapScriptSectionCommand>,
    pub map_event_section_commands: Vec<MapEventSectionCommand>,
    pub scenes: MapSceneTable,
    pub events: MapEvents,
    pub objects: Vec<ObjectEvent>,
    pub blocks: Vec<u16>,
}

impl GameDataSet {
    /// Compact assembled maps for standalone play after verification and patching.
    ///
    /// Removes split dimension records only when the module already contains
    /// both values and the record carries no other information. Do not use the
    /// resulting dataset to rebuild or rehash a content pack.
    pub fn compact_maps(&mut self) {
        for map in self.maps.values_mut() {
            let attributes = &map.attributes;
            if let Some(constant) = attributes.map_constant.as_deref()
                && let Some(Value::Object(size)) = self.map_dimensions.get(constant)
                && size.len() == 2
                && size.get("width").and_then(Value::as_u64) == Some(u64::from(attributes.width))
                && size.get("height").and_then(Value::as_u64) == Some(u64::from(attributes.height))
            {
                self.map_dimensions.remove(constant);
            }
            map.trim_storage();
        }
        // Connection and warp resolution still consult the split attributes.
        // changemapblocks can also request an alternate block payload by label.
        for attributes in self.map_attributes.values_mut() {
            attributes.connections.shrink_to_fit();
        }
        for encoded in self.map_blocks.values_mut() {
            encoded.shrink_to_fit();
        }
    }
}

impl MapModule {
    fn trim_storage(&mut self) {
        self.blocks.shrink_to_fit();
        self.attributes.connections.shrink_to_fit();
        self.objects.shrink_to_fit();
        self.events.warps.shrink_to_fit();
        self.events.coord_events.shrink_to_fit();
        self.events.bg_events.shrink_to_fit();
        self.scenes.scenes.shrink_to_fit();

        // Small maps can carry dozens of short typed command lists. Retain
        // their exact order and contents without the builder's growth space.
        self.scripted_trainer_battles.shrink_to_fit();
        self.scripted_wild_battles.shrink_to_fit();
        self.script_item_grants.shrink_to_fit();
        self.script_item_checks.shrink_to_fit();
        self.script_item_takes.shrink_to_fit();
        self.script_economy_commands.shrink_to_fit();
        self.gift_pokemon_scripts.shrink_to_fit();
        self.script_flag_commands.shrink_to_fit();
        self.script_scene_commands.shrink_to_fit();
        self.script_audio_commands.shrink_to_fit();
        self.script_block_changes.shrink_to_fit();
        self.script_object_commands.shrink_to_fit();
        self.script_movements.shrink_to_fit();
        self.script_map_commands.shrink_to_fit();
        self.script_text_commands.shrink_to_fit();
        self.script_variable_commands.shrink_to_fit();
        self.script_control_commands.shrink_to_fit();
        self.script_field_pickups.shrink_to_fit();
        self.script_shop_commands.shrink_to_fit();
        self.script_phone_commands.shrink_to_fit();
        self.script_runtime_commands.shrink_to_fit();
        self.script_swarm_commands.shrink_to_fit();
        self.map_script_section_commands.shrink_to_fit();
        self.map_event_section_commands.shrink_to_fit();
        for movement in &mut self.script_movements {
            movement.steps.shrink_to_fit();
        }
        for body in self.script_text_bodies.values_mut() {
            body.commands.shrink_to_fit();
            for command in &mut body.commands {
                command.args.shrink_to_fit();
            }
        }
        for command in &mut self.map_script_section_commands {
            command.args.shrink_to_fit();
        }
        for command in &mut self.map_event_section_commands {
            command.args.shrink_to_fit();
        }
    }
}

/// Typed command indexes for ASM scripts shared by every map. Standard and
/// phone scripts are exported as bank-level objects rather than map modules,
/// but execute through the same script engine and therefore need the same
/// definitive command metadata without duplicating them into every compiled
/// map. `definitions` retains referenced CPU/data bodies while `scripts`
/// contains the labels addressable by the compiled script cursor.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalScriptModule {
    pub scripts: MapScripts,
    pub definitions: BTreeMap<String, Value>,
    pub script_item_grants: Vec<ScriptItemGrant>,
    pub script_item_checks: Vec<ScriptItemAccess>,
    pub script_item_takes: Vec<ScriptItemAccess>,
    pub script_economy_commands: Vec<ScriptEconomyCommand>,
    pub script_flag_commands: Vec<ScriptFlagCommand>,
    pub script_scene_commands: Vec<ScriptSceneCommand>,
    pub script_audio_commands: Vec<ScriptAudioCommand>,
    pub script_block_changes: Vec<ScriptBlockChange>,
    pub script_object_commands: Vec<ScriptObjectCommand>,
    pub script_movements: Vec<ScriptMovement>,
    pub script_map_commands: Vec<ScriptMapCommand>,
    pub script_text_commands: Vec<ScriptTextCommand>,
    pub script_text_bodies: BTreeMap<String, ScriptTextBody>,
    pub script_menu_definitions: BTreeMap<String, ScriptMenuDefinition>,
    pub script_vertical_menus: BTreeMap<String, ScriptVerticalMenuDefinition>,
    pub script_elevators: BTreeMap<String, ScriptElevatorDefinition>,
    pub script_variable_commands: Vec<ScriptVariableCommand>,
    pub script_control_commands: Vec<ScriptControlCommand>,
    pub script_shop_commands: Vec<ScriptShopCommand>,
    pub script_phone_commands: Vec<ScriptPhoneCommand>,
    pub script_runtime_commands: Vec<ScriptRuntimeCommand>,
    pub script_swarm_commands: Vec<ScriptSwarmCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptVerticalMenuDefinition {
    pub source_script: String,
    pub loadmenu_command_index: usize,
    pub verticalmenu_command_index: usize,
    pub header_label: String,
    pub data_label: Option<String>,
    pub options: Vec<String>,
    #[serde(default)]
    pub two_dimensional: bool,
    #[serde(default)]
    pub rows: Option<usize>,
    #[serde(default)]
    pub columns: Option<usize>,
    #[serde(default)]
    pub spacing: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptElevatorDefinition {
    pub source_script: String,
    pub elevator_command_index: usize,
    pub data_label: String,
    pub floors: Vec<ScriptRuntimeElevatorFloor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptedWildBattle {
    pub source_script: String,
    pub loadwildmon_command_index: usize,
    pub startbattle_command_index: usize,
    pub request: StaticWildBattleRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptedTrainerBattle {
    pub source_script: String,
    pub loadtrainer_command_index: usize,
    pub startbattle_command_index: usize,
    pub request: TrainerBattleRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModpackCompileOptions {
    pub playability: PlayabilityRules,
}

impl Default for ModpackCompileOptions {
    fn default() -> Self {
        Self {
            playability: PlayabilityRules::default(),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayabilityRules {
    /// Eventual traversal capabilities used for physical topology only.
    /// These do not grant moves, badges, items, or flags to a new game.
    #[serde(default, deserialize_with = "required_pack_token_vec")]
    pub topology_traversal_modes: Vec<String>,
    #[serde(default)]
    pub topology_script_block_changes: bool,
    /// Authored inactive map data retained for rendering and asset validation.
    #[serde(default, deserialize_with = "required_pack_token_vec")]
    pub dormant_maps: Vec<String>,
    /// Source-annotated inaccessible ingress, checked against loaded collision geometry.
    #[serde(default)]
    pub inaccessible_dormant_warps: BTreeMap<String, Vec<i32>>,
    /// Retired G/S warp pairs whose origin or destination is physically blocked.
    #[serde(default)]
    pub retired_gs_warps: BTreeMap<String, Vec<i32>>,
    /// Blocked border artwork connections whose authored gameplay route uses warps.
    #[serde(default)]
    pub connection_warp_routes: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub start_maps: Vec<String>,
    pub start_tiles: Vec<PlayabilityStart>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub initial_events: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub initial_items: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub goal_maps: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub goal_events: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub goal_items: Vec<String>,
    pub progression_rules: Vec<ProgressionRule>,
    pub map_access: Vec<MapAccessRule>,
    pub require_all_maps_reachable: bool,
    pub require_walkable_maps: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayabilityStart {
    #[serde(deserialize_with = "required_pack_token")]
    pub map: String,
    pub tile: TilePosition,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionRequirements {
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub events: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub items: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub maps: Vec<String>,
}

impl ProgressionRequirements {
    fn is_empty(&self) -> bool {
        self.events.is_empty() && self.items.is_empty() && self.maps.is_empty()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionGrants {
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub events: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub items: Vec<String>,
    #[serde(deserialize_with = "required_pack_token_vec")]
    pub maps: Vec<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionRule {
    #[serde(deserialize_with = "required_progression_rule_id")]
    pub id: String,
    pub requires: ProgressionRequirements,
    pub grants: ProgressionGrants,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapAccessRule {
    #[serde(deserialize_with = "required_pack_token")]
    pub map: String,
    pub requires: ProgressionRequirements,
}

fn required_pack_token<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    if !is_exact_pack_token(&value) {
        return Err(serde::de::Error::custom(format!(
            "pack token must be exact ASCII alphanumeric/underscore, found {value:?}"
        )));
    }
    validate_no_reserved_payload_token(&value, "pack token").map_err(serde::de::Error::custom)?;
    Ok(value)
}

fn required_crystal_word_i16<'de, D>(deserializer: D) -> Result<i16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    i16::deserialize(deserializer)
}

fn required_pack_token_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values = Vec::<String>::deserialize(deserializer)?;
    for value in &values {
        if !is_exact_pack_token(value) {
            return Err(serde::de::Error::custom(format!(
                "pack token must be exact ASCII alphanumeric/underscore, found {value:?}"
            )));
        }
        validate_no_reserved_payload_token(value, "pack token")
            .map_err(serde::de::Error::custom)?;
    }
    Ok(values)
}

fn required_progression_rule_id<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    if !is_exact_progression_rule_id(&value) {
        return Err(serde::de::Error::custom(format!(
            "progression rule id must be exact ASCII label token, found {value:?}"
        )));
    }
    validate_no_reserved_payload_token(&value, "progression rule id")
        .map_err(serde::de::Error::custom)?;
    Ok(value)
}

fn is_exact_pack_token(value: &str) -> bool {
    !value.is_empty()
        && value.trim() == value
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn is_exact_progression_rule_id(value: &str) -> bool {
    !value.is_empty()
        && value.trim() == value
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'.' | b'@' | b'-')
        })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledModpack {
    data: GameDataSet,
    compiled_audio: BTreeMap<String, Vec<u8>>,
    audio_manifest: ModpackAudioManifest,
    /// Non-audio presentation files needed by the native renderer.  PCM audio
    /// lives in `compiled_audio` and is compressed when the binary pack is
    /// serialized.
    runtime_files: BTreeMap<String, Vec<u8>>,
    report: ModpackCompileReport,
    identity: CompiledGamePackIdentity,
}

impl CompiledModpack {
    pub fn data(&self) -> &GameDataSet {
        &self.data
    }

    pub fn report(&self) -> &ModpackCompileReport {
        &self.report
    }

    pub fn identity(&self) -> &CompiledGamePackIdentity {
        &self.identity
    }

    pub fn into_game_pack(self) -> CompiledGamePack {
        CompiledGamePack {
            format_version: COMPILED_GAME_PACK_FORMAT_VERSION,
            data: self.data,
            compiled_audio: self.compiled_audio,
            audio_manifest: self.audio_manifest,
            audio_compression: None,
            runtime_files: self.runtime_files,
            report: self.report,
            identity: self.identity,
        }
    }

    pub fn write_game_pack(&self, path: impl AsRef<Path>) -> Result<()> {
        write_compiled_game_pack(
            path,
            &CompiledGamePack {
                format_version: COMPILED_GAME_PACK_FORMAT_VERSION,
                data: self.data.clone(),
                compiled_audio: self.compiled_audio.clone(),
                audio_manifest: self.audio_manifest.clone(),
                audio_compression: None,
                runtime_files: self.runtime_files.clone(),
                report: self.report.clone(),
                identity: self.identity.clone(),
            },
        )
    }

    pub fn write_browser_game_pack(&self, path: impl AsRef<Path>) -> Result<()> {
        write_compiled_game_pack_with_midi_audio(
            path,
            &CompiledGamePack {
                format_version: COMPILED_GAME_PACK_FORMAT_VERSION,
                data: self.data.clone(),
                compiled_audio: self.compiled_audio.clone(),
                audio_manifest: self.audio_manifest.clone(),
                audio_compression: None,
                runtime_files: self.runtime_files.clone(),
                report: self.report.clone(),
                identity: self.identity.clone(),
            },
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledGamePack {
    format_version: u16,
    data: GameDataSet,
    compiled_audio: BTreeMap<String, Vec<u8>>,
    #[serde(default)]
    audio_manifest: ModpackAudioManifest,
    #[serde(default)]
    audio_compression: Option<String>,
    #[serde(default)]
    runtime_files: BTreeMap<String, Vec<u8>>,
    report: ModpackCompileReport,
    identity: CompiledGamePackIdentity,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledGamePackIdentity {
    pub format_version: u16,
    pub runtime_modpack_id: String,
    pub content_hash: String,
    pub pokemon_species: usize,
    pub maps: usize,
    pub items: usize,
    pub moves: usize,
    pub music: usize,
    pub sound_effects: usize,
    pub cries: usize,
}

fn derive_compiled_game_pack_identity(
    format_version: u16,
    data: &GameDataSet,
    compiled_audio: &BTreeMap<String, Vec<u8>>,
    runtime_files: &BTreeMap<String, Vec<u8>>,
    report: &ModpackCompileReport,
) -> Result<CompiledGamePackIdentity> {
    let manifest = ModpackAudioManifest::from_assets(&data.audio, compiled_audio)?;
    derive_compiled_game_pack_identity_from_manifest(
        format_version,
        data,
        &manifest,
        runtime_files,
        report,
    )
}

fn derive_compiled_game_pack_identity_from_manifest(
    format_version: u16,
    data: &GameDataSet,
    manifest: &ModpackAudioManifest,
    runtime_files: &BTreeMap<String, Vec<u8>>,
    report: &ModpackCompileReport,
) -> Result<CompiledGamePackIdentity> {
    let content_hash = cbor_identity_hash::pack_hash(
        format_version, data, manifest, runtime_files, report,
    )?;
    Ok(CompiledGamePackIdentity {
        format_version,
        runtime_modpack_id: compiled_game_pack_runtime_modpack_id(report)?,
        content_hash,
        pokemon_species: data.pokemon.len(),
        maps: data.maps.len(),
        items: data.items.len(),
        moves: data.moves.len(),
        music: manifest.music.len(),
        sound_effects: manifest.sound_effects.len(),
        cries: manifest.cries.len(),
    })
}

#[cfg(any(test, feature = "test-fixtures"))]
fn unchecked_compiled_game_pack_identity_for_tests(
    format_version: u16,
    data: &GameDataSet,
    compiled_audio: &BTreeMap<String, Vec<u8>>,
    runtime_files: &BTreeMap<String, Vec<u8>>,
    report: &ModpackCompileReport,
) -> CompiledGamePackIdentity {
    derive_compiled_game_pack_identity(format_version, data, compiled_audio, runtime_files, report)
        .unwrap_or_else(|_| CompiledGamePackIdentity {
            format_version,
            runtime_modpack_id: "invalid-test-pack".to_string(),
            content_hash: "0".repeat(64),
            pokemon_species: data.pokemon.len(),
            maps: data.maps.len(),
            items: data.items.len(),
            moves: data.moves.len(),
            music: data
                .audio
                .iter()
                .filter(|asset| asset.kind == ModpackAudioKind::Music)
                .count(),
            sound_effects: data
                .audio
                .iter()
                .filter(|asset| asset.kind == ModpackAudioKind::SoundEffect)
                .count(),
            cries: data
                .audio
                .iter()
                .filter(|asset| asset.kind == ModpackAudioKind::Cry)
                .count(),
        })
}

#[cfg(any(test, feature = "test-fixtures"))]
fn canonicalize_core_modular_test_report(
    data: &GameDataSet,
    report: ModpackCompileReport,
) -> ModpackCompileReport {
    if report.manifests == ["core-modular".to_string()] {
        ModpackCompileReport {
            maps: data.maps.len(),
            pokemon: data.pokemon.len(),
            moves: data.moves.len(),
            items: data.items.len(),
            ..report
        }
    } else {
        report
    }
}

impl CompiledGamePack {
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn new_unchecked_for_tests(mut data: GameDataSet, report: ModpackCompileReport) -> Self {
        normalize_test_pcm_audio_metadata(&mut data);
        let compiled_audio = synthetic_compiled_audio_for_tests(&data);
        let runtime_files = BTreeMap::new();
        let report = canonicalize_core_modular_test_report(&data, report);
        let identity = unchecked_compiled_game_pack_identity_for_tests(
            COMPILED_GAME_PACK_FORMAT_VERSION,
            &data,
            &compiled_audio,
            &runtime_files,
            &report,
        );
        let audio_manifest =
            ModpackAudioManifest::from_assets(&data.audio, &compiled_audio).unwrap_or_default();
        Self {
            format_version: COMPILED_GAME_PACK_FORMAT_VERSION,
            data,
            compiled_audio,
            audio_compression: None,
            audio_manifest,
            runtime_files,
            report,
            identity,
        }
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn with_runtime_files_for_tests(
        mut self,
        runtime_files: BTreeMap<String, Vec<u8>>,
    ) -> Self {
        self.runtime_files = runtime_files;
        self.identity = unchecked_compiled_game_pack_identity_for_tests(
            self.format_version,
            &self.data,
            &self.compiled_audio,
            &self.runtime_files,
            &self.report,
        );
        self
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn new_unchecked_with_audio_for_tests(
        mut data: GameDataSet,
        compiled_audio: BTreeMap<String, Vec<u8>>,
        report: ModpackCompileReport,
    ) -> Self {
        normalize_test_pcm_audio_metadata(&mut data);
        let runtime_files = BTreeMap::new();
        let report = canonicalize_core_modular_test_report(&data, report);
        let identity = unchecked_compiled_game_pack_identity_for_tests(
            COMPILED_GAME_PACK_FORMAT_VERSION,
            &data,
            &compiled_audio,
            &runtime_files,
            &report,
        );
        let audio_manifest =
            ModpackAudioManifest::from_assets(&data.audio, &compiled_audio).unwrap_or_default();
        Self {
            format_version: COMPILED_GAME_PACK_FORMAT_VERSION,
            data,
            compiled_audio,
            audio_compression: None,
            audio_manifest,
            runtime_files,
            report,
            identity,
        }
    }

    pub fn format_version(&self) -> u16 {
        self.format_version
    }

    pub fn data(&self) -> &GameDataSet {
        &self.data
    }

    pub fn compiled_audio(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.compiled_audio
    }

    pub fn runtime_files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.runtime_files
    }

    pub fn audio_manifest(&self) -> Result<ModpackAudioManifest> {
        ModpackAudioManifest::from_assets(&self.data.audio, &self.compiled_audio)
    }

    pub fn report(&self) -> &ModpackCompileReport {
        &self.report
    }

    pub fn runtime_modpack_id(&self) -> Result<String> {
        compiled_game_pack_runtime_modpack_id(&self.report)
    }

    pub fn identity(&self) -> Result<CompiledGamePackIdentity> {
        validate_compiled_game_pack_identity(self)?;
        Ok(self.identity.clone())
    }

    pub fn into_parts(
        self,
    ) -> (
        u16,
        GameDataSet,
        BTreeMap<String, Vec<u8>>,
        ModpackAudioManifest,
        Option<String>,
        BTreeMap<String, Vec<u8>>,
        ModpackCompileReport,
        CompiledGamePackIdentity,
    ) {
        (
            self.format_version,
            self.data,
            self.compiled_audio,
            self.audio_manifest,
            self.audio_compression,
            self.runtime_files,
            self.report,
            self.identity,
        )
    }
}
