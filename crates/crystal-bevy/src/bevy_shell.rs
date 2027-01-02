mod afterglow;
mod ball_art;
mod battle_level_up;
mod battle_move_learning;
mod battle_panel;
mod battle_reward_dialogue;
mod double_battle;
mod double_motion;
mod boot_font;
mod canoe_cast;
mod canoe_motion;
mod fishing_art;
mod canoe_shore;
#[cfg(feature = "location-tester")]
mod mounted_still;
#[cfg(feature = "location-tester")]
pub use mounted_still::PreviewMount;
mod capture_art;
mod casino;
mod northstar_frontier;
mod outings;
mod evolution_dex_finalization;
mod glacier_classic;
mod glacier_coach;
mod glacier_ride;
#[cfg(feature = "voxel-view")]
mod gym_alert;
mod keepsakes_album;
mod keepsakes_illustrations;
mod keepsakes_lake;
mod keepsakes_movie;
mod keepsakes_phone;
mod keepsakes_runners;
mod keepsakes_score;
mod keepsakes_sunset;
mod keepsakes_tactics;
mod keyboard_bindings;
mod menu_pokemon;
mod minnesota_atlas_routes;
mod minigame_music;
mod minnesota_badges;
mod minnesota_battle;
mod minnesota_battle_backdrop;
mod minnesota_battle_party;
mod minnesota_field_ink;
mod minnesota_grass_priority;
mod minnesota_town_map;
mod name_entry_text;
#[cfg(not(target_arch = "wasm32"))]
mod native_samples;
mod northstar_cast;
mod northstar_controls;
mod northstar_dex;
mod northstar_dex_area;
mod northstar_dex_art;
mod northstar_dex_matchups;
mod northstar_directions;
mod northstar_evolution;
mod northstar_field;
mod northstar_field_audio;
mod northstar_gear;
mod northstar_journal;
mod northstar_lcd;
mod northstar_menu;
mod northstar_postcard;
mod northstar_models;
mod northstar_name;
mod northstar_pc;
mod northstar_radio;
mod northstar_rescue;
mod northstar_shop;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
mod bakery_capture;
mod northstar_stats;
mod northstar_window;
mod npc_trade;
mod party_follower;
mod player_creator;
mod player_field;
#[cfg(not(target_arch = "wasm32"))]
mod preview_audio_policy;
mod regional_dex_areas;
mod renderer_policy;
mod ring_toss;
mod save_prompt_pages;
mod wading_waterline;
pub use renderer_policy::{runtime_defaults_to_voxel_view, runtime_supports_voxel_view};
#[cfg(any(test, feature = "intro-certification"))]
mod intro_certification;
#[cfg(any(test, feature = "intro-certification"))]
pub use intro_certification::certify_source_intro_timeline;
mod battle_anim_graphics;
#[cfg(feature = "dev-tools")]
mod dev_tools;
mod elevator_menu;
#[cfg(feature = "voxel-view")]
mod field_ambience;
mod field_fly;
mod field_life;
mod field_pickups;
mod field_move_prompt_projection;
mod field_notice_effects;
mod field_waterfall;
#[cfg(feature = "location-tester")]
mod model_preview;
#[cfg(not(target_arch = "wasm32"))]
mod native_tasks;
mod northstar_battle_motion;
mod outdoor_precipitation;
mod bell_gust;
mod outdoor_weather_policy;
mod overworld_step_events;
#[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
mod performance_audit;
#[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
mod walk_diagnostics;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
mod render_measure_validation;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
mod render_record;
#[cfg(feature = "location-tester")]
mod render_walk;
#[cfg(all(feature = "location-tester", target_os = "windows", not(target_arch = "wasm32")))]
mod render_pipeline_diagnostic;
#[cfg(all(
    feature = "location-tester",
    feature = "voxel-view",
    not(target_arch = "wasm32")
))]
mod visibility_census;
use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Display;
use std::hash::{Hash, Hasher};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

// Shadow Bevy's ContextExt with anyhow's error context for runtime loading.
use anyhow::{Context as ContextExt, Result};
use bevy::asset::RenderAssetUsages;
use bevy::ecs::query::QueryFilter;
use bevy::ecs::system::SystemParam;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
#[cfg(feature = "location-tester")]
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
use bevy::render::{Render, RenderApp, RenderSystems};
#[cfg(feature = "location-tester")]
use bevy::window::PrimaryWindow;
use bevy::window::{PresentMode, WindowFocused, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
#[path = "bevy_shell/pokemon_overworld_art.rs"]
mod pokemon_overworld_art;
mod source_sprite_renderer;
#[cfg(not(target_arch = "wasm32"))]
mod source_view_schedule;
#[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
pub mod native_profile;
#[cfg(test)]
mod sprite_sync_tests;
#[cfg(not(target_arch = "wasm32"))]
use chrono::{Datelike, Local as ChronoLocal, Timelike};
use crystal_assets::{
    AuthoredTileAnimation, RuntimeBadgeRegion, RuntimeBugContestAction, RuntimeCurrencyAccount,
    RuntimeDayCareAction, RuntimeDayCareCaretaker, RuntimeGameCornerService,
    RuntimeGenderMenuDefinition, RuntimeGraphicsSpecial, RuntimeHappinessServiceRoutine,
    RuntimeIntroFrameClock, RuntimeIntroInterruptTiming, RuntimeIntroPresentationParameters,
    RuntimeIntroSpriteSchedulerFrameCrossing, RuntimeLinkBattleResult, RuntimeMysteryGiftAction,
    RuntimePartyCheckSpecial, RuntimePhoneRandomSpecial, RuntimePresentation2bppTransferMode,
    RuntimePresentationInterpreter, RuntimePresentationPhaseMachine, RuntimePresentationPhaseRun,
    RuntimePresentationProgram, RuntimePresentationStep, RuntimePresentationSubprogramInterpreter,
    RuntimePresentationTimedPhaseCursor, RuntimeShuckieAction, RuntimeStoryGateSpecial,
    RuntimeTitleMainMenuDefinition, RuntimeTitleMainMenuItem, RuntimeTitlePresentationParameters,
};

use self::battle_level_up::VisibleBattleLevelStats;
use self::battle_reward_dialogue::AfterMove;
use crate::assets::{
    ModpackAudioKind, ModpackAudioPlaybackMode, RuntimeMutationOutcome, RuntimeMutationResult,
    RuntimePendingScriptRequestKind, RuntimeScriptEventQueue, RuntimeScriptRuntimeFlag,
    RuntimeScriptRuntimeFlagValue, RuntimeScriptRuntimeMemoryEntry,
    RuntimeScriptRuntimeMemoryValue, RuntimeScriptRuntimeQueue,
    RuntimeScriptRuntimeQueueDrainResult,
};
use crate::audio::{AudioKind, AudioPcmFormat, AudioProgramSource};
use crate::core::battle::start::LinkBattleStart;
use crate::core::battle::turn::{BattleAction, active_battle_combat_state};
use crate::core::input::GameButton;
use crate::core::models::Dv;
use crate::core::multiplayer::{
    BattleActionFrame, DeterministicInputJournal, DeterministicInputJournalFrame,
    DeterministicReplayBundle, LinkBattleRngFrame, LinkMessage, LinkPartyFrame, LockstepFrame,
    MenuChoiceFrame, MenuChoiceResultFrame, PlayerInputFrame, SaveResumeReplayBundle,
    SessionRuntimeCommandFrame, SessionRuntimeCommandResultFrame, SessionSaveCheckpointFrame,
    StateChecksum, StateChecksumFrame, TradeConfirmation, TradeOffer, TradeSyncBuffer,
    encode_link_message_bytes,
};
use crate::core::random::BattleRandomSource;
#[cfg(test)]
use crate::core::state::SlotMachineState;
use crate::core::state::{
    BattleScene, BattleStyle, CardFlipInput, CardFlipPhase, FrameType, MenuAccount,
    PLAYER_GENDER_FEMALE, PLAYER_GENDER_MALE, PrintOption, ScriptFadeColor, ScriptFadeDirection,
    SlotMachineInput, SlotMachinePhase, Sound, TextSpeed,
};
use crate::core::systems::battle_items::{
    BattleItemError, BattleItemOutcome, ITEM_EFFECT_BEHAVIOR_EVOLUTION_STONE,
    ITEM_EFFECT_BEHAVIOR_RARE_CANDY,
};
use crate::core::systems::battle_rewards::BattleRewardError;
use crate::core::systems::evolution::EvolutionReport;
use crate::core::systems::field_items::FieldItemPickupOutcome;
use crate::core::systems::field_moves::FieldMoveError;
use crate::core::systems::phone::ScriptPhoneInputs;
use crate::core::systems::script_control::ScriptControlAction;
use crate::core::systems::script_runtime::ScriptRuntimeInputs;
use crate::core::systems::script_warps::map_setup_callback_kinds;
use crate::core::systems::shop::format_price;
use crate::core::systems::special_routines::SpecialRoutineEffect;
use crate::core::systems::time::{ClockTime, DAY_HOUR, GameDate, MORN_HOUR, NITE_HOUR};
use crate::core::systems::tmhm::TmHmLearnError;
use crate::core::timing::{Frame, GB_FRAME_DURATION_SECONDS};
use crate::core::world::fishing::FishingError;
use crate::core::world::map::{Direction, METATILE_WIDTH, TilePosition};
use crate::core::world::movement::{
    LedgeJumpOutcome, MovementMode, StepOptions, StepOutcome, checked_move_by_stride,
};
use crate::core::world::session::{
    background_event_tile_position_checked, coord_event_tile_position_checked,
    object_event_initial_facing, object_tile_position_checked, warp_tile_position_checked,
};
use crate::{
    CrystalRuntime, RuntimeBagItemSnapshot, RuntimeBattleKind, RuntimeCompiledScriptCursor,
    RuntimeElevatorSnapshot, RuntimeFlyDestinationKey, RuntimeGameShell,
    RuntimeLinkSessionDescriptor, RuntimeMapCatalogSnapshot, RuntimeMenuLayoutSnapshot,
    RuntimeMenuSnapshot, RuntimeMenuSource, RuntimePendingScriptRequest,
    RuntimeResolvedAudioPlaybackKind, RuntimeRtcSample, RuntimeShellPhase, RuntimeShellSnapshot,
    RuntimeTextSnapshot, RuntimeTextSource, RuntimeVerticalMenuSnapshot, assets::AssetRoot,
};

mod intro_renderer;
#[path = "bevy_shell/northstar_opening.rs"]
mod northstar_opening;
#[path = "bevy_shell/northstar_opening_art.rs"]
mod northstar_opening_art;
mod northstar_portrait;
mod northstar_shore;
#[path = "bevy_shell/northstar_title_creature.rs"]
mod northstar_title_creature;
#[path = "bevy_shell/northstar_title_scene.rs"]
mod northstar_title_scene;
#[path = "bevy_shell/northstar_title_stage.rs"]
mod northstar_title_stage;
#[path = "bevy_shell/northstar_title_water.rs"]
mod northstar_title_water;
mod northstar_transition;
mod northstar_volume;
mod startup_policy;
#[path = "bevy_shell/static_title.rs"]
mod static_title;

const GAME_TICK_SECONDS: f32 = GB_FRAME_DURATION_SECONDS as f32;
// One projection choice for the camera, world, UI and pointer hit tests.
#[cfg(any(feature = "fullscreen-scaling", feature = "standalone"))]
#[derive(Resource, Default)]
struct ExpandedField(bool);

const VIEWPORT_TILES_X: i16 = 20;
const VIEWPORT_TILES_Y: i16 = 18;
// The browser scales one LCD to its canvas at every device pixel ratio.
// A ledge jump scrolls up to 32 source pixels. Keep another 32 for artwork
// and sprites whose origin is outside the moving screen. Expanded native
// cameras still need terrain across the full display.
const CLASSIC_SCROLL_HALO_TILES: i16 = if !cfg!(feature = "fullscreen-scaling") {
    RENDER_TILES_PER_RUNTIME_TILE
} else if cfg!(target_arch = "wasm32") {
    2 * RENDER_METATILE_WIDTH
} else {
    48
};
// Both views use the same LCD for titles, menus and battle panels.
const RETAINED_2D_SURFACES: bool = cfg!(any(target_arch = "wasm32", feature = "standalone"));
const CLASSIC_SCROLL_TILES_X: i16 = VIEWPORT_TILES_X + CLASSIC_SCROLL_HALO_TILES * 2;
const CLASSIC_SCROLL_TILES_Y: i16 = VIEWPORT_TILES_Y + CLASSIC_SCROLL_HALO_TILES * 2;
#[cfg(feature = "voxel-view")]
// Keep 48 gameplay cells of terrain beyond each LCD edge. The outer band
// covers movement while the next complete window warms in the background.
const VISUAL_WORLD_HALO_TILES: i16 = 96;
#[cfg(not(feature = "voxel-view"))]
const VISUAL_WORLD_HALO_TILES: i16 = CLASSIC_SCROLL_HALO_TILES;
mod bridge_source_overlay;
mod connected_world_sources;
mod prairie_passage;
#[cfg(feature = "voxel-view")]
mod retained_animation;
#[cfg(feature = "voxel-view")]
mod source_window;
const VISUAL_WORLD_TILES_X: i16 = VIEWPORT_TILES_X + VISUAL_WORLD_HALO_TILES * 2;
const VISUAL_WORLD_TILES_Y: i16 = VIEWPORT_TILES_Y + VISUAL_WORLD_HALO_TILES * 2;
// The Game Boy Color LCD is exactly 20 by 18 tiles.  Render source tiles at a
// uniform 4x integer scale so every game surface occupies the 640 by 576
// window; using 3x left an exposed, non-Game-Boy backing area around screens.
const TILE_SIZE: f32 = 32.0;
const PLAYFIELD_LEFT: f32 = -320.0;
const PLAYFIELD_TOP: f32 = 288.0;
const PLAYFIELD_WIDTH: f32 = VIEWPORT_TILES_X as f32 * TILE_SIZE;
const PLAYFIELD_HEIGHT: f32 = VIEWPORT_TILES_Y as f32 * TILE_SIZE;
const CLASSIC_SCROLL_WIDTH: f32 = CLASSIC_SCROLL_TILES_X as f32 * TILE_SIZE;
const CLASSIC_SCROLL_HEIGHT: f32 = CLASSIC_SCROLL_TILES_Y as f32 * TILE_SIZE;
const EVENT_LOG_LIMIT: usize = 192;
const RECENT_OVERWORLD_INPUT_LIMIT: usize = 2048;
const WALK_FRAME_HOLD_TICKS: u8 = 8;
const OVERWORLD_TURN_HOLD_TICKS: u8 = 4;
// Crystal advances a walking tile over several VBlanks.  The core session
// operates on completed tiles, so the real-time host must gate held movement
// instead of applying a full tile at every 60 Hz input sample.
const OVERWORLD_STEP_REPEAT_TICKS: u8 = 8;
// Match TypeScript's five-frame accumulator: ordinary 20-60 Hz host updates
// retain the Game Boy's 60 Hz wall-clock pace, while a real stall still cannot
// turn into an unbounded burst of gameplay or buffered joypad commands.
const MAX_RUNTIME_CATCH_UP_TICKS: u32 = 5;
// Presentation sequences must preserve their 60 Hz wall-clock duration even
// when a composed frame briefly costs more than one VBlank. Twelve frames is
// a bounded 200ms recovery window: it prevents an eight-frame fade from being
// stretched into seconds of black while still rejecting the unbounded bursts
// that made title/credits instantly disappear after a real stall.
const MAX_VISIBLE_SEQUENCE_CATCH_UP_FRAMES: usize = 12;
const LOCAL_PLAYER_ID: u64 = 1;
const DEFAULT_MALE_PLAYER_NAME: &str = "CHRIS";
const DEFAULT_FEMALE_PLAYER_NAME: &str = "KRIS";
const SCENE_MENU_VISIBLE_ROWS: usize = 6;
const SCENE_DIALOG_TEXT_CHARS: usize = 18;
const BATTLE_MAIN_MENU_LABELS: [&str; 4] = ["FIGHT", "<PKMN>", "PACK", "RUN"];
const BATTLE_MAIN_MENU_LEFT_TILE: f32 = 8.0;
const BATTLE_MAIN_MENU_TOP_TILE: f32 = 12.0;
const BATTLE_MAIN_MENU_WIDTH_TILES: f32 = 12.0;
const BATTLE_MAIN_MENU_HEIGHT_TILES: f32 = 6.0;
const BATTLE_MAIN_MENU_ORIGIN_TILE_X: f32 = BATTLE_MAIN_MENU_LEFT_TILE + 1.0;
const BATTLE_MAIN_MENU_ORIGIN_TILE_Y: f32 = BATTLE_MAIN_MENU_TOP_TILE + 1.0;
const BATTLE_MAIN_MENU_COLUMN_SPACING_TILES: f32 = 6.0;
const BATTLE_MAIN_MENU_ROW_SPACING_TILES: f32 = 2.0;
const BATTLE_MOVE_SELECTION_LEFT_TILE: f32 = 4.0;
const BATTLE_MOVE_SELECTION_TOP_TILE: f32 = 12.0;
const BATTLE_MOVE_SELECTION_WIDTH_TILES: f32 = 16.0;
const BATTLE_MOVE_SELECTION_HEIGHT_TILES: f32 = 6.0;
const BATTLE_MOVE_INFO_LEFT_TILE: f32 = 0.0;
const BATTLE_MOVE_INFO_TOP_TILE: f32 = 8.0;
const BATTLE_MOVE_INFO_WIDTH_TILES: f32 = 11.0;
const BATTLE_MOVE_INFO_HEIGHT_TILES: f32 = 5.0;
const BATTLE_TEXT_BOX_LEFT_TILE: f32 = 0.0;
const BATTLE_TEXT_BOX_TOP_TILE: f32 = 12.0;
const BATTLE_TEXT_BOX_WIDTH_TILES: f32 = 20.0;
const BATTLE_TEXT_BOX_HEIGHT_TILES: f32 = 6.0;
const FIELD_TEXT_BOX_LEFT_TILE: f32 = 0.0;
const FIELD_TEXT_BOX_TOP_TILE: f32 = 12.0;
const FIELD_TEXT_BOX_WIDTH_TILES: f32 = 20.0;
const FIELD_TEXT_BOX_HEIGHT_TILES: f32 = 6.0;
const FIELD_TEXT_BOX_TEXT_LEFT_TILE: f32 = FIELD_TEXT_BOX_LEFT_TILE + 1.0;
// `PrintText` begins at TEXTBOX_INNERY (TEXTBOX_Y + BORDER_WIDTH), and
// `LineChar` moves to TEXTBOX_INNERY + 2. The four-tile-high interior thus
// contains two text baselines separated by one tile row, not four lines.
const FIELD_TEXT_BOX_TEXT_TOP_TILE: f32 = FIELD_TEXT_BOX_TOP_TILE + 2.0;
// ASM `YesNoBox` in home/menu.asm: menu_coords 14, 7, 19, 11.
const FIELD_YES_NO_LEFT_TILE: f32 = 14.0;
const FIELD_YES_NO_TOP_TILE: f32 = 7.0;
const FIELD_YES_NO_WIDTH_TILES: f32 = 6.0;
// _YesNoBox adds four to the top border coordinate. Inclusive rows7..=11
// form a five-row window; PlaceVerticalMenuItems prints on rows8 and10.
const FIELD_YES_NO_HEIGHT_TILES: f32 = 5.0;
const FIELD_TEXT_BOX_ROW_SPACING_TILES: f32 = 2.0;
const FIELD_TEXT_BOX_VISIBLE_ROWS: usize = 2;
const START_MENU_LEFT_TILE: f32 = 9.0;
const START_MENU_TOP_TILE: f32 = 0.0;
const START_MENU_RIGHT_TILE: f32 = 19.0;
const START_MENU_MIN_HEIGHT_TILES: f32 = 3.0;
const START_MENU_CURSOR_TILE_X: f32 = START_MENU_LEFT_TILE + 1.0;
const START_MENU_LABEL_TILE_X: f32 = START_MENU_LEFT_TILE + 2.0;
const START_MENU_FIRST_ROW_TILE_Y: f32 = START_MENU_TOP_TILE + 1.0;
const OPTIONS_MENU_LEFT_TILE: f32 = 0.0;
const OPTIONS_MENU_TOP_TILE: f32 = 0.0;
const OPTIONS_MENU_WIDTH_TILES: usize = 20;
const OPTIONS_MENU_HEIGHT_TILES: usize = 18;
const OPTIONS_MENU_CURSOR_TILE_X: f32 = 1.0;
const OPTIONS_MENU_LABEL_TILE_X: f32 = 2.0;
const OPTIONS_MENU_VALUE_TILE_X: f32 = 11.0;
const OPTIONS_MENU_FRAME_VALUE_TILE_X: f32 = 16.0;
const OPTIONS_MENU_FIRST_ROW_TILE_Y: f32 = 2.0;
const OPTIONS_MENU_ROW_SPACING_TILES: f32 = 2.0;
const BATTLE_SUBMENU_ORIGIN_TILE_X: f32 = BATTLE_TEXT_BOX_LEFT_TILE + 1.0;
const BATTLE_SUBMENU_ORIGIN_TILE_Y: f32 = BATTLE_TEXT_BOX_TOP_TILE + 1.0;
const BATTLE_SUBMENU_ROW_SPACING_TILES: f32 = 1.0;
const BATTLE_SUBMENU_COLUMN_SPACING_TILES: f32 = 9.0;
const BATTLE_MOVE_MENU_ORIGIN_TILE_X: f32 = 6.0;
const BATTLE_MOVE_MENU_ORIGIN_TILE_Y: f32 = 13.0;
const BATTLE_MOVE_MENU_ROW_SPACING_TILES: f32 = 1.0;
const BATTLE_HUD_HP_BAR_LENGTH_PX: u16 = 48;
const BATTLE_HUD_HP_BAR_LENGTH_TILES: f32 = 6.0;
const BATTLE_HUD_SCALE: f32 = TILE_SIZE / SOURCE_TILE_SIZE as f32;
const VISIBLE_NAME_ENTRY_MAX_LENGTH: usize = 7;
const SOURCE_TILE_SIZE: usize = 8;
const BITMAP_FONT_GLYPH_SIZE: f32 = TILE_SIZE;
const BITMAP_FONT_ADVANCE: f32 = TILE_SIZE;
const BITMAP_FONT_TILE_SIZE: usize = 8;
const RENDER_METATILE_WIDTH: i16 = 4;
const RENDER_TILES_PER_RUNTIME_TILE: i16 = RENDER_METATILE_WIDTH / METATILE_WIDTH;
const METATILE_TILE_COUNT: usize = RENDER_METATILE_WIDTH as usize * RENDER_METATILE_WIDTH as usize;
const START_MENU_SURFACE_ID: &str = "shell:start-menu";
const ENGINE_POKEDEX_FLAG: &str = "ENGINE_POKEDEX";
const ENGINE_POKEGEAR_FLAG: &str = "ENGINE_POKEGEAR";
const FIELD_PACK_POCKETS: &[FieldPackPocket] = &[
    FieldPackPocket::Items,
    FieldPackPocket::Balls,
    FieldPackPocket::KeyItems,
    FieldPackPocket::TmHm,
];
const OPTIONS_MENU_ITEMS: &[OptionsMenuItem] = &[
    OptionsMenuItem::TextSpeed,
    OptionsMenuItem::BattleScene,
    OptionsMenuItem::BattleStyle,
    OptionsMenuItem::Sound,
    OptionsMenuItem::Print,
    OptionsMenuItem::MenuAccount,
    OptionsMenuItem::Frame,
    #[cfg(all(feature = "standalone", not(target_arch = "wasm32")))]
    OptionsMenuItem::Desktop,
    OptionsMenuItem::Cancel,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BevyShellStart {
    NewGame {
        spawn_identifier: u16,
    },
    #[cfg(any(test, feature = "location-tester"))]
    NewGameAtRuntimeTile {
        spawn_identifier: u16,
        map_name: String,
        tile_x: i16,
        tile_y: i16,
    },
    LoadSave {
        save_path: PathBuf,
    },
    Title {
        spawn_identifier: u16,
        save_path: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BevyMultiplayerConfig {
    Hosted(BevyHostedMultiplayerConfig),
    Meshtastic(BevyMeshtasticConfig),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BevyHostedMultiplayerConfig {
    pub server_url: String,
    pub server_token: Option<String>,
    pub world_id: String,
    pub player_id: u64,
    pub display_name: String,
    pub rating: i32,
    pub rating_range: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BevyMeshtasticConfig {
    pub connection: BevyMeshtasticConnection,
    pub channel: u8,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BevyMeshtasticConnection {
    Serial(String),
    Tcp(String),
    Ble(String),
    Browser,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BevyShellConfig {
    /// Disposable, offscreen performance scenario; never writes a player save.
    #[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
    pub performance_audit: Option<crate::performance_audit::AuditRequest>,
    pub quick_save_path: Option<PathBuf>,
    pub smoke_player_name: Option<String>,
    /// Explicit initial view for tools and clients. Local Minnesota builds
    /// start in 3D. Downloads use the player's preference, initially 2D.
    pub voxel_view_enabled: Option<bool>,
    /// Optional preview framing: zoom step and signed 22.5-degree orbit steps.
    pub voxel_camera: Option<(u8, i8)>,
    pub window_title: Option<String>,
    pub multiplayer: Option<BevyMultiplayerConfig>,
    #[cfg(feature = "location-tester")]
    pub render_test_screenshot: Option<PathBuf>,
    /// Capture the other presentation in the same GPU/runtime session.
    #[cfg(feature = "location-tester")]
    pub render_test_second_screenshot: Option<PathBuf>,
    #[cfg(feature = "location-tester")]
    pub render_test_live: bool,
    #[cfg(feature = "location-tester")]
    pub render_test_walk: Option<String>,
    /// Fresh legal party only; the native review must earn every League flag.
    #[cfg(feature = "location-tester")]
    pub render_test_league: bool,
    /// Explicit developer capture viewport; normal play keeps its window settings.
    #[cfg(feature = "location-tester")]
    pub render_test_window_size: Option<(u32, u32)>,
    #[cfg(feature = "location-tester")]
    pub render_test_guide_overview: Option<(u32,u32)>,
    /// Native developer-only game-frame recording: output directory and seconds.
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    pub render_test_record: Option<(PathBuf, u32)>,
    /// Fresh native 3D field recorder, including a stationary location.
    /// Require a complete GPU-visible world before recording time starts.
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    pub render_test_record_field: bool,
    /// Arm recording until the first actually presented battle move; never drives input.
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    pub render_test_record_on_move: bool,
    /// Arm until the first actually presented Capture/Deflect cue; never drives input.
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    pub render_test_record_on_capture: bool,
    /// Native frame/position measurement without GPU screenshots.
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    pub render_test_measure: Option<(PathBuf, u32)>,
    /// Fixed 24-hour clock used by deterministic tests and location screenshots.
    /// Normal play continues to use the live/new-game clock path.
    #[cfg(any(test, feature = "location-tester"))]
    pub render_test_hour: Option<u8>,
    /// Optional fixed date, restricted to fresh location fixtures.
    #[cfg(any(test,feature="location-tester"))]
    pub render_test_date: Option<GameDate>,
    /// Disposable location fixture only: seed comma-separated verified flags and
    /// rerun normal entry callbacks. This is visual-state evidence, not progression.
    #[cfg(feature = "location-tester")]
    pub render_test_preview_flag: Option<String>,
    /// Select an owned doll through the normal decoration mutation in a
    /// disposable bedroom screenshot. Never reads or writes a player's save.
    #[cfg(feature = "location-tester")]
    pub render_test_preview_doll: Option<String>,
    /// A bicycle or canoe in a fresh location screenshot. Only a 3D canoe
    /// preview can include a short directional route.
    #[cfg(feature = "location-tester")]
    pub render_test_preview_mount: Option<(TilePosition, PreviewMount)>,
    /// Seed the location renderer's fresh session for incidental encounters.
    #[cfg(feature = "location-tester")]
    pub render_test_party: bool,
    /// Fresh disposable Route36 battle preview; never used for normal play.
    #[cfg(feature = "location-tester")]
    pub render_test_battle: bool,
    /// Fresh Route36 field setup; the ordinary registered-item input starts battle.
    #[cfg(feature = "location-tester")]
    pub render_test_route36_encounter: bool,
    /// Fresh checked shoreline setup; the ordinary rod input commits the cast.
    #[cfg(feature = "location-tester")]
    pub render_test_fishing_encounter: bool,
    /// Fresh Route44 shore; ordinary A/Yes mounts Surf, then movement rolls water.
    #[cfg(feature = "location-tester")]
    pub render_test_surf_encounter: bool,
    /// Fresh source grass edge; ordinary movement rolls the encounter.
    #[cfg(feature = "location-tester")]
    pub render_test_walking_encounter: bool,
    /// Fresh UnionCave1F floor; ordinary movement rolls the land encounter.
    #[cfg(feature = "location-tester")]
    pub render_test_cave_encounter: bool,
    /// Fresh IcePath1F ordinary floor; ice sliding remains outside this fixture.
    #[cfg(feature = "location-tester")]
    pub render_test_ice_encounter: bool,
    /// Fresh Violet Gym field setup; ordinary movement triggers trainer sight.
    #[cfg(feature = "location-tester")]
    pub render_test_gym_encounter: bool,
    /// Fresh Violet Gym side contact; ordinary A runs Falkner's authored script.
    #[cfg(feature = "location-tester")]
    pub render_test_falkner_encounter: bool,
    /// Fresh Cherrygrove source scene; Right triggers the authored rival event.
    #[cfg(feature = "location-tester")]
    pub render_test_rival_encounter: bool,
    /// Legal Gengar/TM30 fixture in the disposable battle preview only.
    #[cfg(feature = "location-tester")]
    pub render_test_shadow_ball: bool,
    /// Legal Kadabra/TM29 fixture in the disposable battle preview only.
    #[cfg(feature = "location-tester")]
    pub render_test_psychic: bool,
    /// Legal Raticate/TM15 fixture in the disposable battle preview only.
    #[cfg(feature = "location-tester")]
    pub render_test_hyper_beam: bool,
    /// Legal Totodile/HM03 fixture in the disposable battle preview only.
    #[cfg(feature = "location-tester")]
    pub render_test_surf: bool,
    /// Legal level-25 Pidgeotto fixture for articulated wing playback.
    #[cfg(feature = "location-tester")]
    pub render_test_pidgeotto: bool,
    /// Fresh Route44 fixture: Vance's legal Pidgeotto uses enemy-side Gust.
    #[cfg(feature = "location-tester")]
    pub render_test_enemy_gust: bool,
    /// Optional authored species in the disposable Vance model preview.
    /// Uses real level-25 learnsets; the existing Meganium showcase retains level-32 moves.
    #[cfg(feature = "location-tester")]
    pub render_test_battle_starter: Option<String>,
    /// Native ordinary regional trainer-table request for a disposable preview.
    #[cfg(feature = "location-tester")]
    pub render_test_regional_trainer: Option<String>,
    /// Explicitly paired wild opponent in a disposable regional visual fixture.
    #[cfg(feature = "location-tester")]
    pub render_test_regional_opponent: Option<String>,
    /// Optional legal level for a fresh disposable explicit regional wild preview.
    #[cfg(feature = "location-tester")]
    pub render_test_regional_lead_level: Option<u8>,
    /// Play one pack-authored visual program in an isolated regional battle recording.
    #[cfg(feature = "location-tester")]
    pub render_test_study_move: Option<String>,
    /// One exact real controller turn for the disposable Kettlurk/Mothosaic recorder.
    #[cfg(feature = "location-tester")]
    pub render_test_controller_move: Option<String>,
    #[cfg(feature = "location-tester")]
    pub render_test_battle_shiny: bool,
    /// One-based A..Z DVs for the disposable Unown model preview.
    #[cfg(feature = "location-tester")]
    pub render_test_unown_form: Option<u8>,
    /// One deterministic ordinary failed throw in the fresh Route36 preview.
    /// Supplies hardware DIV samples only; the real PACK action resolves capture.
    #[cfg(feature = "location-tester")]
    pub render_test_poke_ball_failure: bool,
    /// Disposable legal Diglett/Onix size-comparison fixture.
    #[cfg(feature = "location-tester")]
    pub render_test_size_comparison: bool,
    /// Reduce only modeled battle palette contrast and object palette cycling.
    #[cfg(feature = "voxel-view")]
    pub battle_reduced_flashes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellStartMenuSmoke {
    pub initial_map: String,
    pub initial_tile_x: i16,
    pub initial_tile_y: i16,
    pub start_menu_entries: Vec<String>,
    pub party_entries: Vec<String>,
    pub pack_entries: Vec<String>,
    pub trainer_entries: Vec<String>,
    pub save_entries: Vec<String>,
    pub saved_frame: u64,
    pub save_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellTitleSmoke {
    pub title_entries: Vec<String>,
    pub selected: String,
    pub map: String,
    pub tile_x: i16,
    pub tile_y: i16,
    pub state_hash: StateChecksum,
    pub saved_frame: Option<u64>,
    pub save_path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellTitleNameInputSmoke {
    pub title_entries: Vec<String>,
    pub initial_name_entries: Vec<String>,
    pub typed_name_entries: Vec<String>,
    pub selected: String,
    pub trainer_name: String,
    pub map: String,
    pub tile_x: i16,
    pub tile_y: i16,
    pub state_hash: StateChecksum,
    pub saved_frame: Option<u64>,
    pub save_path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellPartySmoke {
    pub initial_entries: Vec<String>,
    pub action_entries: Vec<String>,
    pub summary_entries: Vec<String>,
    pub switch_entries: Vec<String>,
    pub final_entries: Vec<String>,
    pub lead_before: String,
    pub lead_after: String,
    pub state_hash: StateChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellBattleSmokeRef {
    pub map_name: String,
    pub source_script: String,
    pub command_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellBattleSmoke {
    pub wild_species: String,
    pub wild_level: u8,
    pub action_entries: Vec<String>,
    pub switch_entries: Vec<String>,
    pub pack_entries: Vec<String>,
    pub ball_entries: Vec<String>,
    pub move_entries: Vec<String>,
    pub after_entries: Vec<String>,
    pub active_battle_after: bool,
    pub state_hash: StateChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellTrainerBattleSmoke {
    pub trainer_class: String,
    pub trainer_id: String,
    pub trainer_name: String,
    pub initial_entries: Vec<String>,
    pub first_move_entries: Vec<String>,
    pub shift_prompt_entries: Vec<String>,
    pub shift_prompt_count: usize,
    pub kept_current_after_shift_prompt: bool,
    pub switched_after_shift_prompt: bool,
    pub turns: usize,
    pub trainer_defeated: bool,
    pub final_entries: Vec<String>,
    pub active_battle_after: bool,
    pub state_hash: StateChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellOverworldSmoke {
    pub start_map: String,
    pub start_tile_x: i16,
    pub start_tile_y: i16,
    pub start_scene: Option<String>,
    pub final_map: String,
    pub final_tile_x: i16,
    pub final_tile_y: i16,
    pub final_scene: Option<String>,
    pub frames: usize,
    pub interactions: usize,
    pub coord_events: usize,
    pub trainer_sight_events: usize,
    pub warps: usize,
    pub connections: usize,
    pub wild_battles: usize,
    pub last_movement: Option<String>,
    pub frame_events: Vec<String>,
    pub active_music: Option<String>,
    pub audio_events: Vec<String>,
    pub pending_audio: usize,
    pub final_party_species: Vec<String>,
    pub final_bag_items: Vec<RuntimeBagItemSnapshot>,
    pub state_hash: StateChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellSmokePokemon {
    pub species_id: String,
    pub level: u8,
    pub held_item_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleShellSmokeItem {
    pub item_id: String,
    pub quantity: u16,
}

/// Renderer-neutral owner of the production visible game controller.
///
/// The Bevy window and the terminal frontend must both send original Game Boy
/// buttons through this controller.  `RuntimeGameShell::tick` is deliberately
/// lower-level and does not own title/new-game flow, script continuation,
/// map arrivals, battles, or the rich menu surfaces.
pub struct VisibleShellController {
    shell: BevyRuntimeShell,
}

// Text and MCP controllers have no Bevy update schedule. Sample local time at
// their input and observation boundaries for Minnesota games.
fn sync_visible_controller_host_clock(shell: &mut BevyRuntimeShell) -> Result<()> {
    if startup_policy::is_minnesota(&shell.runtime) {
        let sample = NativeRtcSource::system_local().sample();
        #[cfg(test)]
        let sample = shell.test_controller_rtc_sample.unwrap_or(sample);
        let clock = &shell.shell.session().state().time;
        if clock.current_date != sample.date
            || clock.registers.hours != sample.hour
            || clock.registers.minutes != sample.minute
            || clock.registers.seconds != sample.second
            || clock.start_time != ClockTime::default()
        {
            let old_water = shell.shell.session().overworld().map.seasonal_water;
            shell.shell.update_clock_from_datetime(
                sample.date,
                sample.hour,
                sample.minute,
                sample.second,
            )?;
            // The renderer and controller share cached semantic source
            // snapshots. A real freeze/thaw changes traversal and visible
            // fisherman/swimmer eligibility, even while the player stands.
            if shell.shell.session().overworld().map.seasonal_water != old_water {
                mark_runtime_snapshot_dirty(shell);
            }
        }
    }
    Ok(())
}

pub use crystal_tui_view::{
    VisibleBattleReplay, VisibleBattleReplayFrame, VisibleBattleReplayPiece,
};

impl VisibleShellController {
    /// Start a complete new game, using the same controller as the graphical
    /// frontend. The terminal currently supplies its trainer name up front;
    /// gender, clock, Oak's introduction, naming return, and first-map arrival
    /// still execute through the production controller before control is
    /// returned to the player.
    pub fn new_game(
        asset_root: AssetRoot,
        runtime: CrystalRuntime,
        player_name: &str,
        quick_save_path: Option<PathBuf>,
    ) -> Result<Self> {
        anyhow::ensure!(
            !player_name.trim().is_empty(),
            "player name cannot be empty"
        );
        let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
        let mut shell = initialize_bevy_runtime_shell(
            asset_root,
            runtime,
            BevyShellStart::NewGame { spawn_identifier },
            BevyShellConfig {
                quick_save_path,
                smoke_player_name: Some(player_name.to_string()),
                ..Default::default()
            },
        )?;
        complete_visible_smoke_player_name_if_needed(&mut shell, Some(player_name))?;
        sync_visible_controller_host_clock(&mut shell)?;
        settle_visible_shell_until_input(&mut shell)?;
        Ok(Self { shell })
    }

    pub fn load_save(
        asset_root: AssetRoot,
        runtime: CrystalRuntime,
        save_path: PathBuf,
        quick_save_path: Option<PathBuf>,
    ) -> Result<Self> {
        let mut shell = initialize_bevy_runtime_shell(
            asset_root,
            runtime,
            BevyShellStart::LoadSave { save_path },
            BevyShellConfig {
                quick_save_path,
                ..Default::default()
            },
        )?;
        sync_visible_controller_host_clock(&mut shell)?;
        settle_visible_shell_until_input(&mut shell)?;
        Ok(Self { shell })
    }

    pub fn snapshot(&mut self) -> Result<RuntimeShellSnapshot> {
        sync_visible_controller_host_clock(&mut self.shell)?;
        visible_controller_snapshot(&mut self.shell)
    }

    /// Frozen presentation provenance for the pending or displayed battle.
    /// Reading this never advances gameplay, RNG or visual interpolation.
    pub fn battle_presentation_origin(&self) -> Option<&BattlePresentationOrigin> {
        self.shell.battle_origin.published().map(Arc::as_ref)
    }

    pub fn presentation_snapshot(&mut self) -> Result<RuntimeShellSnapshot> {
        self.snapshot()
    }

    /// Read the production menu and yes/no selections for a text presentation.
    ///
    /// Returns `(menu_index, yes_no_index)`, using zero for inactive surfaces.
    /// This only mirrors cursors; it never advances input or changes gameplay.
    pub fn text_view_selection_indices(&self, snapshot: &RuntimeShellSnapshot) -> (usize, usize) {
        if let Some(prompt) = &snapshot.safari_prompt {
            return (0, usize::from(!prompt.selected_yes));
        }
        if let Some(presentation) = &snapshot.safari_catch_presentation {
            match presentation.stage {
                crate::core::systems::safari_catch_presentation::SafariCatchStage::NicknamePrompt => return (0, usize::from(!presentation.selected_yes)),
                crate::core::systems::safari_catch_presentation::SafariCatchStage::Naming => return (presentation.name_draft.cursor_row, 0),
                _ => {}
            }
        }
        if let Some(session) = &snapshot.safari
            && matches!(
                session.phase,
                crate::core::systems::safari::SafariPhase::Encounter(_)
            )
        {
            return (usize::from(session.command_cursor), 0);
        }
        let menu_index = snapshot
            .ui
            .menu
            .as_ref()
            .and_then(|menu| {
                menu.layout.vertical_menus.first().and_then(|vertical| {
                    strict_readonly_cursor_index(
                        &self.shell.menu_cursor,
                        &vertical_menu_surface_id(menu, vertical),
                        vertical.options.len(),
                    )
                })
            })
            .unwrap_or(0);
        let yes_no_index =
            strict_readonly_cursor_index(&self.shell.yes_no_cursor, "ui:yes-no", 2).unwrap_or(0);
        (menu_index, yes_no_index)
    }

    pub fn set_runtime_journal_enabled(&mut self, enabled: bool) {
        self.shell.shell.set_runtime_journal_enabled(enabled);
    }

    pub fn has_pending_script_work(&self) -> bool {
        self.shell.shell.has_pending_script_work()
            || self.shell.active_script_cursor.is_some()
            || self.shell.pending_scene_script.is_some()
            || self.shell.visible_walk_warp_phase.is_some()
    }

    /// Save gameplay and the current ordinary script dialogue page.
    ///
    /// Saving preserves the live controller and printer. Later dialogue pages
    /// are restored by Continue alongside their native script continuation.
    ///
    /// # Errors
    /// Returns checkpoint encoding, native validation or filesystem errors.
    pub fn save(&mut self, path: impl AsRef<Path>) -> Result<()> {
        anyhow::ensure!(!northstar_evolution::blocks_save(&self.shell), "finish the evolution before saving");
        field_dialogue_resume::save(&mut self.shell, path.as_ref())
    }

    /// SRAM saves do not serialize frontend cursors or an unfinished authored
    /// scene. Automatic reconnect checkpoints must therefore be taken only at
    /// an input-ready overworld boundary, never halfway through Mom or rewards.
    /// Explicit production SAVE remains unchanged.
    pub fn autosave(&mut self, path: impl AsRef<Path>) -> Result<bool> {
        let snapshot = self.snapshot()?;
        if northstar_evolution::blocks_save(&self.shell)
            || snapshot.phase != RuntimeShellPhase::Overworld
            || snapshot.battle.is_some()
            || snapshot.ui.menu.is_some()
            || snapshot.ui.text_window_open
            || snapshot.ui.pending_text_wait.is_some()
            || snapshot.ui.pending_yes_no.is_some()
            || self.has_pending_script_work()
        {
            return Ok(false);
        }
        self.save(path)?;
        Ok(true)
    }

    pub fn press(&mut self, button: GameButton) -> Result<()> {
        self.press_buttons([button])
    }

    /// Apply a simultaneous joypad chord through the production input owner.
    pub fn press_buttons(&mut self, buttons: impl IntoIterator<Item = GameButton>) -> Result<()> {
        sync_visible_controller_host_clock(&mut self.shell)?;
        safari_catch_visible::restore(&mut self.shell)?;
        if advance_visible_controller_fishing_clock(&mut self.shell) {
            return Ok(());
        }
        let mut buttons: Vec<_> = buttons.into_iter().collect();
        if self.shell.visible_evolution.is_some() {
            northstar_evolution::advance(&mut self.shell, 1, buttons.contains(&GameButton::B))?;
            return Ok(());
        }
        if !buttons.is_empty()
            && let Some(replays) = self.shell.text_battle_replays.as_mut()
        {
            replays.clear();
        }
        // Match the graphical credits owner: only A/B reach its handlers;
        // directions and Start must never fall through to the runtime map.
        if self.shell.credits_screen.is_some() {
            buttons.retain(|button| matches!(button, GameButton::A | GameButton::B));
        }
        if self.shell.field_notice.is_none() && self.shell.visible_waterfall_animation.is_some() {
            // Acknowledged native climbs own input until their shared clock
            // completes. Empty input still advances that production clock.
            buttons.clear();
        }
        if self.shell.visible_fly_animation.is_some() {
            // Departure and arrival own input until the shared Fly clock ends.
            buttons.clear();
        }
        // The two flippers can fire together. Outside a live ball, a modal B
        // dismissal owns the chord and cannot move the player after closing.
        if casino::flippers_active(&self.shell)
            && buttons.iter().any(|b| matches!(b, GameButton::Left | GameButton::B))
            && buttons.iter().any(|b| matches!(b, GameButton::Right | GameButton::A))
        {
            buttons.clear();
            buttons.push(GameButton::Down);
        } else if buttons.contains(&GameButton::B) && has_visible_shell_b_action(&mut self.shell) {
            buttons.retain(|button| *button == GameButton::B);
            buttons.truncate(1);
        }
        outings::text_turn(&mut self.shell);
        let outcome = apply_visible_shell_smoke_frame(&mut self.shell, &buttons)?;
        if !buttons.is_empty() && self.shell.casino.is_some() {
            casino::text_turn(&mut self.shell);
        }
        self.complete_overworld_outcome(outcome)?;
        // Text clients already have the outcome in the script boundary.
        // Do not require an extra press to skip an invisible exchange.
        npc_trade::finish_text_reveal(&mut self.shell);
        field_fly::advance(&mut self.shell, 1)?;
        // Text/MCP hosts have no Bevy update schedule. Advance the same native
        // minigame clocks once per input frame, including neutral wait frames.
        if self.shell.visible_slot_machine.is_some() {
            advance_visible_slot_machine_animation(&mut self.shell)?;
        }
        if self.shell.visible_card_flip.is_some() {
            advance_visible_card_flip_animation(&mut self.shell)?;
        }
        // Native presentation advances credits once per input-clock frame.
        // Renderer-neutral hosts have no Bevy Time system, so advance that
        // same production sequence here, without draining past its A/B waits.
        if self.shell.credits_screen.is_some() {
            tick_visible_credits_screen(&mut self.shell);
            if let Some(error) = self.shell.last_error.as_ref() {
                anyhow::bail!("advance credits presentation: {error}");
            }
        }
        settle_visible_shell_until_input(&mut self.shell)
    }

    pub fn take_battle_replays(&mut self) -> Vec<VisibleBattleReplay> {
        self.shell
            .text_battle_replays
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }
    pub fn set_battle_replay_enabled(&mut self, enabled: bool) {
        self.shell.text_battle_replays = enabled.then(Vec::new);
    }

    pub fn wait_frames(&mut self, frames: usize) -> Result<()> {
        for _ in 0..frames {
            self.press_buttons(std::iter::empty())?;
        }
        Ok(())
    }

    fn complete_overworld_outcome(&mut self, outcome: VisibleShellSmokeFrameOutcome) -> Result<()> {
        let Some(frame) = outcome.frame else {
            return Ok(());
        };
        if frame.coord_event.is_some() {
            execute_last_coord_event_script(&mut self.shell)?;
        }
        if frame.trainer_sight.is_some() {
            execute_last_trainer_sight_script(&mut self.shell)?;
        }
        if frame.warp.is_some() || frame.connection.is_some() {
            settle_visible_overworld_frame_arrival(&mut self.shell)?;
        }
        if frame.wild_battle.is_some() {
            prepare_visible_battle_entry(&mut self.shell)?;
            settle_visible_battle_after_action(&mut self.shell)?;
            sync_visible_battle_action_cursor(&mut self.shell);
        }
        overworld_step_events::present(&mut self.shell, &frame)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTrainerCardPage {
    Designer(player_creator::Designer),
    Journal(northstar_journal::Section),
    Info,
    JohtoBadges,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleBalanceOverlay {
    MoneyTopRight { money: u32 },
    MoneyAndCoins { money: u32, coins: u16 },
    CoinsTopRight { coins: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleMomBankPhase {
    InitializeQuestion,
    AccessQuestion,
    Menu,
    Withdraw,
    Deposit,
    ChangeQuestion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleBlackoutPhase {
    AwaitText,
    FadeOut,
    WhiteHold { frames_remaining: u8 },
    FadeIn,
}

const WHITEOUT_POST_FADE_HOLD_FRAMES: u8 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleWalkWarpPhase {
    FadeOut,
    FadeIn,
    ScriptFadeIn,
    MapReloadFadeIn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PendingOverworldStepBoundary {
    Arrival,
    TrainerSight,
    CoordEvent,
    PhoneCall,
    WildBattle,
    PoisonBlackout(crate::core::systems::step_events::StepEventResult),
    StepEvent(crate::core::systems::step_events::StepEventResult),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleScriptMovementPhase {
    Sound {
        audio_id: String,
    },
    Move {
        from: TilePosition,
        to: TilePosition,
        direction: Direction,
        duration: u8,
        jump: bool,
        update_facing: bool,
        standing_frame: bool,
    },
    Hold {
        duration: u16,
    },
    TreeShake {
        duration: u16,
    },
    Visibility {
        hidden: bool,
    },
    Stationary {
        duration: u16,
        effect: VisibleStationaryMovementEffect,
    },
    ScreenShake {
        parameter: u16,
    },
    Turn {
        direction: Direction,
        duration: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleStationaryMovementEffect {
    TeleportSpin,
    TeleportRise,
    TeleportWait,
    TeleportDescent,
    SkyfallWait,
    SkyfallFall,
    SkyfallTop,
    DigSpin,
    RockSmash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleFieldTravelAnimation {
    DigOut,
    DigReturn,
    TeleportFrom,
    TeleportTo,
    Pitfall,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleScriptMovement {
    object_id: String,
    phases: VecDeque<VisibleScriptMovementPhase>,
    pending_programs: VecDeque<VisibleScriptMovementProgram>,
    hold_frames_remaining: u16,
    active_jump_duration: Option<u8>,
    active_uses_standing_frame: bool,
    active_tree_shake_duration: Option<u16>,
    active_stationary_effect: Option<VisibleStationaryMovementEffect>,
    active_stationary_duration: u16,
    stationary_y_offset: i16,
    stationary_initial_facing: Direction,
    follower_object_id: Option<String>,
    follower_queued_step: Option<VisibleFollowerStep>,
    follower_active_jump_duration: Option<u8>,
    follower_active_uses_standing_frame: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleFollowerStep {
    direction: Direction,
    stride: u8,
    duration: u8,
    jump: bool,
    standing_frame: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleFollowerWalk {
    object_id: String,
    from: TilePosition,
    to: TilePosition,
    direction: Direction,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleScriptMovementProgram {
    object_id: String,
    previous_tile: TilePosition,
    previous_facing: Direction,
    previous_hidden: bool,
    phases: VecDeque<VisibleScriptMovementPhase>,
    follower_object_id: Option<String>,
    follower_queued_step: Option<VisibleFollowerStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMomBank {
    phase: VisibleMomBankPhase,
    menu_index: usize,
    yes_no_index: usize,
    amount: u32,
    digit: u8,
    messages: VecDeque<String>,
    close_after_messages: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleDecorationEntry {
    id: String,
    display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleDecorationMenuPhase {
    Categories {
        categories: Vec<crystal_assets::DecorationCategory>,
        cursor: MenuCursor,
    },
    Decorations {
        category: crystal_assets::DecorationCategory,
        decorations: Vec<VisibleDecorationEntry>,
        cursor: MenuCursor,
    },
    Side {
        category: crystal_assets::DecorationCategory,
        decoration_id: Option<String>,
        item_cursor_index: usize,
        cursor: MenuCursor,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleDecorationMenu {
    phase: VisibleDecorationMenuPhase,
    changed: bool,
    notice_queue: VecDeque<String>,
}

#[derive(Resource)]
struct BevyRuntimeShell {
    /// Successful field actions, observed by the optional Flygon reward adapter.
    flygon_field_actions: std::collections::BTreeSet<String>,
    /// Presentation-time Game Boy frame. Unlike the semantic save checksum,
    /// this advances while the player stands still so LCD animations continue.
    lcd_animation_frame: u64,
    ambient_tileset_animation_active: bool,
    ambient_tileset_animation_schedule: Vec<(u64, u64)>,
    battle_lcd_animation_active: bool,
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    shell: RuntimeGameShell,
    // Session-local presentation only. It is never stored in a save or
    // shared with a second native runtime in the same process.
    link_peer_look: Option<crate::core::player_appearance::PlayerAppearance>,
    latest_rtc_sample: Option<RuntimeRtcSample>,
    // Only in native tests: deterministic local RTC for an explicit field
    // controller fixture. Release controllers always sample the host clock.
    #[cfg(test)]
    test_controller_rtc_sample: Option<RuntimeRtcSample>,
    splash_screen: Option<VisibleSplashScreen>,
    intro_screen: Option<VisibleIntroScreen>,
    intro_audio_clock: Option<VisibleIntroSourceAudioClock>,
    intro_completion_clock: Option<RuntimeIntroFrameClock>,
    intro_completed_input_boundaries: VecDeque<VisibleIntroSourceInputBoundary>,
    /// LCD-visible intro state from the preceding VBlank. CrystalIntro writes
    /// registers and VRAM during the current CPU frame; those writes are not
    /// the frame the hardware has just finished presenting.
    intro_display_screen: Option<VisibleIntroScreen>,
    intro_sprite_bundle: Option<SpriteAnimRuntimeBundle>,
    title_menu: Option<TitleMenu>,
    /// NewGame has executed ResetWRAM but has not yet reached the first
    /// playable overworld boundary. VBlank_Normal remains authoritative
    /// throughout gender, clock, Oak, and naming presentation.
    new_game_pre_overworld: bool,
    visible_continue_screen: Option<VisibleContinueScreen>,
    credits_screen: Option<VisibleCreditsScreen>,
    last_error: Option<String>,
    #[cfg(feature = "location-tester")]
    render_test_error: Option<String>,
    #[cfg(feature = "location-tester")]
    render_test_guide_overview: bool,
    last_action_status: Option<String>,
    last_audio_events: Vec<String>,
    pending_audio: Vec<BevyAudioCommand>,
    audio_source_cache: HashMap<BevyAudioCacheKey, CachedPcmAudio>,
    pending_music_stop: bool,
    pending_full_audio_reset: bool,
    pending_victory_music_delay: bool,
    victory_music_after_messages: Option<(usize, String)>,
    transient_audio_playing: bool,
    active_transient_kind: Option<ModpackAudioKind>,
    current_sfx_priority: u8,
    active_music: Option<String>,
    faded_music: Option<String>,
    music_volume: u8,
    music_fade: Option<VisibleMusicFade>,
    last_battle_cry_key: Option<String>,
    pending_battle_cries_after_messages: VecDeque<(String, String, String)>,
    battle_enemy_send_out_pending: bool,
    battle_player_send_out_pending: bool,
    battle_enemy_hp_at_player_send_out: Option<u16>,
    pending_battle_scenes_after_message: VecDeque<(String, Arc<RuntimeShellSnapshot>)>,
    pending_plain_battle_map_reload: bool,
    last_overworld_input: Option<VisibleOverworldInputRecord>,
    overworld_interaction_consumed_a: bool,
    field_text_consumed_a: bool,
    field_text_consumed_b: bool,
    // Authoritative movement commits at a tile boundary. Retain its previous
    // tile so presentation can cross that boundary over real LCD frames.
    natural_movement: natural_movement::NaturalMovement,
    player_walk_from: Option<TilePosition>,
    party_crossing: Option<party_follower::Crossing>,
    player_canoe_shore_step: Option<canoe_shore::CanoeShoreStep>,
    player_walk_frame_ticks: u8,
    player_walk_total_ticks: u8,
    player_walk_stride: bool,
    player_walk_mirror_stride: bool,
    player_walk_direction_phases: HashMap<Direction, u8>,
    object_walk_frame_ticks: u8,
    object_walk_total_ticks: u8,
    object_walk_frame_ticks_by_id: BTreeMap<String, u8>,
    object_walk_total_ticks_by_id: BTreeMap<String, u8>,
    object_walk_stride: bool,
    // Core commits autonomous object tiles atomically. Retain their prior
    // tiles while the shell presents Crystal's eight-frame walk.
    object_walk_from: BTreeMap<String, TilePosition>,
    // A player-led follower consumes its queued step only when the player's
    // visible stride lands. TypeScript/Crystal keep this distinct from an
    // autonomous object stride so the follower remains one full step behind.
    pending_follower_walks: VecDeque<VisibleFollowerWalk>,
    follower_visible_tile_overrides: BTreeMap<String, TilePosition>,
    object_walk_phases: BTreeMap<String, u8>,
    object_walk_direction_phases: HashMap<(String, Direction), u8>,
    trainer_walk_from: Option<(String, TilePosition)>,
    pending_overworld_step_boundary: Option<PendingOverworldStepBoundary>,
    pending_overworld_warp_scene: Option<Arc<RuntimeShellSnapshot>>,
    visible_script_movement: Option<VisibleScriptMovement>,
    visible_script_movement_scene: Option<Arc<RuntimeShellSnapshot>>,
    // OBJECT_SPRITE_Y_OFFSET survives the end of a movement program. This is
    // observable between skyfall_top/teleport_from and the map load that
    // follows them, so it cannot live only inside the active animation.
    visible_player_sprite_y_offset: i16,
    overworld_direction_repeat_ticks: u8,
    overworld_held_direction: Option<GameButton>,
    overworld_held_directions: VecDeque<GameButton>,
    overworld_buffered_direction: Option<GameButton>,
    pending_overworld_direction_press: Option<GameButton>,
    pending_overworld_a_press: bool,
    pending_ui_button_presses: VecDeque<KeyCode>,
    ui_held_direction: Option<GameButton>,
    ui_direction_repeat_ticks: u8,
    // JoyTextDelay uses held directions only while hInMenu is nonzero. Credits
    // writes TRUE and, in the original game, deliberately fails to restore it.
    h_in_menu: u8,
    recent_overworld_inputs: VecDeque<VisibleOverworldInputRecord>,
    deterministic_session_start: StateChecksum,
    deterministic_session_checkpoint: Option<SessionSaveCheckpointFrame>,
    deterministic_input_frames: VecDeque<PlayerInputFrame>,
    deterministic_battle_actions: VecDeque<BattleActionFrame>,
    pending_link_battle_action: Option<BattleAction>,
    pending_link_battle_replacement: Option<usize>,
    deterministic_menu_results: VecDeque<MenuChoiceResultFrame>,
    last_runtime_action: Option<VisibleRuntimeActionRecord>,
    quick_save_path: Option<PathBuf>,
    active_script_cursor: Option<ActiveScriptCursor>,
    map_reload_return_cursor: Option<RuntimeCompiledScriptCursor>,
    pending_scene_script: Option<String>,
    deferred_script_warp_arrival_scripts: bool,
    script_command_cursor: usize,
    start_menu_cursor: Option<MenuCursor>,
    keybindings_open: bool,
    menu_cursor: Option<MenuCursor>,
    sell_cursor: Option<MenuCursor>,
    shop_top_cursor: Option<MenuCursor>,
    shop_quantity: Option<VisibleShopQuantity>,
    shop_notice: Option<String>,
    shop_welcome_seen: bool,
    shop_return_to_top_after_notice: bool,
    shop_close_after_notice: bool,
    elevator_cursor: Option<MenuCursor>,
    yes_no_cursor: Option<MenuCursor>,
    pending_phone_prompt: Option<PendingPhonePrompt>,
    pending_remember_password: Option<PendingRememberPasswordPrompt>,
    pending_day_of_week: Option<PendingDayOfWeekPrompt>,
    pending_trainer_sight: Option<PendingTrainerSight>,
    pending_trainer_intro: Option<PendingTrainerIntro>,
    visible_map_name_sign: Option<VisibleMapNameSign>,
    pending_delete_save: Option<VisibleDeleteSaveScreen>,
    pending_clock_reset: Option<VisibleClockResetScreen>,
    pending_mystery_gift: Option<VisibleMysteryGiftScreen>,
    pending_time_set: Option<VisibleTimeSetScreen>,
    pending_oak_intro: Option<VisibleOakIntroSequence>,
    pending_gender_selection: Option<VisibleGenderSelection>,
    screen_fade: Option<VisibleScreenFade>,
    visible_blackout_phase: Option<VisibleBlackoutPhase>,
    poison_blackout_recovery: bool,
    pending_poison_blackout: bool,
    visible_walk_warp_phase: Option<VisibleWalkWarpPhase>,
    field_text_reveal: Option<VisibleFieldTextReveal>,
    field_text_timing: Option<field_text_program::TextTiming>,
    /// Last fully printed field-text page whose glyph update was accepted by
    /// the Bevy renderer. Autonomous script fences must not replace a page
    /// until this identity has been acknowledged.
    rendered_field_text_identity: Option<(String, usize)>,
    dialogue_log_identity: Option<(String, usize)>,
    dialogue_log_events: VecDeque<String>,
    movement_log_events: VecDeque<String>,
    input_log_events: VecDeque<String>,
    selected_player_gender: Option<VisiblePlayerGender>,
    pending_name_input: Option<PendingNameInput>,
    pending_mail_input: Option<PendingMailInput>,
    pending_mail_read: Option<VisibleMailRead>,
    pending_name_choice: Option<VisibleNameChoice>,
    pending_player_name_return: Option<PlayerNameReturn>,
    pending_standard_capture: Option<PendingStandardCapture>,
    visible_bug_contest_replacement: Option<VisibleBugContestReplacement>,
    pending_gift_pokemon_nickname: Option<PendingGiftPokemonNickname>,
    pending_gift_pokemon_pc_notice: bool,
    pending_egg_hatch_nickname: Option<PendingEggHatchNickname>,
    visible_field_item_notice: Option<VisibleFieldItemNotice>,
    party_menu_open: bool,
    party_return_start_menu_cursor: Option<MenuCursor>,
    party_summary_open: bool,
    party_summary_page: u8,
    party_cursor: usize,
    party_action_cursor: Option<MenuCursor>,
    party_give_take_cursor: Option<MenuCursor>,
    party_mail_take_stage: Option<u8>,
    party_held_item_give_target: Option<usize>,
    held_item_swap_prompt: bool,
    pending_contextual_field_move: Option<PartyFieldMove>,
    pending_script_party_selection: Option<PendingScriptPartySelection>,
    pending_link_trade_party_slot: Option<Option<usize>>,
    pending_link_trade_confirmation: Option<bool>,
    pending_link_trade_save: bool,
    pending_link_room_selection: Option<u8>,
    pending_linked_friend_wait: bool,
    pending_link_room_session: bool,
    pending_npc_trade_commit: Option<PendingNpcTradeCommit>,
    npc_trade_reveal: Option<npc_trade::Reveal>,
    pending_photo_studio_commit: Option<usize>,
    kurt_apricorn_cursor: Option<MenuCursor>,
    kurt_apricorn_quantity: Option<u16>,
    buena_prize_cursor: Option<MenuCursor>,
    visible_buena_password: Option<VisibleBuenaPassword>,
    visible_battle_tower_challenge_menu: Option<VisibleBattleTowerChallengeMenu>,
    visible_battle_tower_room_menu: Option<VisibleBattleTowerRoomMenu>,
    visible_unown_puzzle: Option<VisibleUnownPuzzle>,
    visible_unown_printer: Option<VisibleUnownPrinter>,
    visible_slot_machine: Option<VisibleSlotMachine>,
    visible_card_flip: Option<VisibleCardFlip>,
    ring_toss: Option<ring_toss::Game>,
    casino: Option<casino::Session>,
    outings: Option<outings::Session>,
    show: Option<outings::show::Show>,
    frontier: Option<northstar_frontier::Session>,
    visible_heal_machine: Option<VisibleHealMachine>,
    visible_magnet_train: Option<VisibleMagnetTrain>,
    visible_unown_words: Option<String>,
    visible_diploma: Option<u8>,
    battle_origin: VisibleBattleOriginState,
    visible_battle_transition: Option<VisibleBattleTransition>,
    wild_entry_hold: northstar_transition::WildHold,
    visible_battle_sliding_intro: Option<u8>,
    visible_catch_tutorial: Option<VisibleCatchTutorial>,
    visible_capture_animation: Option<VisibleCaptureAnimation>,
    visible_move_animations: VecDeque<VisibleMoveAnimation>,
    double_motion: double_motion::Timeline,
    // Presentation-owned source audio frames, independent of device/mute state.
    visible_move_audio_wait: Option<u16>,
    text_battle_replays: Option<Vec<VisibleBattleReplay>>,
    battle_fainted_hud: [bool; 2],
    battle_retained_text: Vec<String>,
    visible_send_out_animation: Option<VisibleSendOutAnimation>,
    visible_trainer_exit_animation: Option<VisibleTrainerExitAnimation>,
    visible_frontpic_animation: Option<VisibleFrontpicAnimation>,
    visible_fishing_animation: Option<VisibleFishingAnimation>,
    visible_egg_hatch: Option<VisibleEggHatch>,
    heal_music_active: bool,
    josie_heal: Option<northstar_field_audio::JosieHeal>,
    party_move_reorder_open: bool,
    party_move_reorder_origin: Option<usize>,
    party_switch_cursor: Option<MenuCursor>,
    party_hp_transfer_source: Option<usize>,
    party_hp_transfer_move: Option<PartyFieldMove>,
    pokedex_menu_open: bool,
    pokedex_detail_open: bool,
    pokedex_detail_page: usize,
    pokedex_scripted_entry: bool,
    pokedex_cursor: usize,
    pokedex_scroll: usize,
    pokedex_controls: VisiblePokedexControls,
    pokegear_menu_open: bool,
    pokegear_exit: Option<VisiblePokegearExitPhase>,
    pokegear_exit_input_blocked: bool,
    pokegear_standalone_map: bool,
    pokegear_map_radio_delay: Option<u16>,
    pokegear_return_start_menu_cursor: Option<MenuCursor>,
    pokegear_cursor: usize,
    minnesota_atlas: Vec<minnesota_atlas_routes::Stop>,
    northstar_gear: northstar_gear::Gear,
    pokegear_map_animation_frame: u8,
    pokegear_phone_cursor: usize,
    pokegear_phone_scroll: usize,
    pokegear_phone_menu: Option<VisiblePokegearPhoneMenu>,
    pokegear_phone_delete_question_retained: bool,
    pokegear_phone_status: Option<String>,
    pokegear_phone_call: Option<VisiblePokegearPhoneCall>,
    incoming_phone_sequence: Option<VisibleIncomingPhoneSequence>,
    incoming_phone_contact: Option<String>,
    pokegear_page: PokegearPage,
    pokegear_radio_station: Option<String>,
    pokegear_radio_broadcast: Option<crate::assets::radio_broadcast::RadioBroadcast>,
    pokegear_radio_input_blocked: bool,
    pokegear_joypad: crate::core::input::JoyTextDelay,
    pokegear_joypad_prepared: bool,
    pokegear_opening_buttons: u8,
    pokegear_radio_tuning_knob: u8,
    active_pokegear_radio: Option<(String, String)>,
    battle_tactics: keepsakes_tactics::View,
    keepsakes_line: Option<keepsakes_phone::Line>,
    keepsakes_notified: Option<&'static str>,
    trainer_card_open: bool,
    trainer_card_return_start_menu_cursor: Option<MenuCursor>,
    trainer_card_page: VisibleTrainerCardPage,
    journal_trip_bookmark: Option<usize>,
    trainer_card_colon_visible: bool,
    trainer_card_colon_ticks: u8,
    trainer_card_badge_frame: u8,
    trainer_card_badge_ticks: u8,
    options_menu_open: bool,
    #[cfg(all(feature = "standalone", not(target_arch = "wasm32")))]
    desktop_settings_requested: bool,
    options_cursor: usize,
    save_menu_open: bool,
    save_flow: Option<VisibleSaveFlow>,
    special_boundary: Option<SpecialBoundaryDisplay>,
    visible_wait_sfx_boundary: bool,
    // `WaitPlaySFX` is a play-then-wait primitive, so a source loop must
    // promote only one transient command after the preceding cue finishes.
    pending_wait_play_sfx: VecDeque<String>,
    wait_play_sfx_completion: Option<VisibleWaitPlaySfxCompletion>,
    special_boundary_queue: VecDeque<SpecialBoundaryDisplay>,
    visible_special_text_pause_frames: Option<u8>,
    visible_internal_special_delay_frames: Option<u8>,
    pending_special_cry: Option<String>,
    pending_special_sound: Option<String>,
    visible_balance_overlay: Option<VisibleBalanceOverlay>,
    visible_mom_bank: Option<VisibleMomBank>,
    visible_overworld_emote: Option<VisibleOverworldEmote>,
    visible_earthquake: Option<VisibleEarthquake>,
    visible_ledge_jump: Option<VisibleLedgeJump>,
    visible_grass_rustle: Option<VisibleGrassRustle>,
    visible_strength_boulder_dust: Option<VisibleStrengthBoulderDust>,
    visible_script_delay_frames: Option<u16>,
    poison_flash_frames_remaining: u8,
    field_pack_pocket: Option<FieldPackPocket>,
    pack_item_switch_origin: Option<(FieldPackPocket, usize)>,
    last_field_pack_pocket: FieldPackPocket,
    field_pack_cursor_positions: [usize; 4],
    field_pack_scroll_positions: [usize; 4],
    field_pack_action_cursor: Option<MenuCursor>,
    field_pack_target_mode: Option<FieldPackTargetMode>,
    tmhm_teach_prompt_cursor: Option<MenuCursor>,
    pending_tmhm_text_stage: Option<VisibleTmHmTextStage>,
    tmhm_decision_prompt_cursor: Option<MenuCursor>,
    tmhm_decision: Option<VisibleTmHmDecision>,
    tmhm_forget_menu_open: bool,
    move_learn_decision_cursor: Option<MenuCursor>,
    move_learn_decision: Option<VisibleTmHmDecision>,
    move_learn_forget_menu_open: bool,
    // Core can already have promoted the next learner during the result pages.
    move_learn_result: Option<crystal_runtime::RuntimePendingMoveLearnSnapshot>,
    battle_pack_target_mode: Option<BattlePackTargetMode>,
    pack_toss: Option<VisiblePackToss>,
    battle_messages: VecDeque<String>,
    after_move: VecDeque<AfterMove>,
    battle_text_reveal: Option<VisibleBattleTextReveal>,
    battle_fanfare_messages: VecDeque<String>,
    battle_evolution_cries: VecDeque<(String, String)>,
    battle_evolution_cancellations: VecDeque<VisibleEvolutionCancellation>,
    field_evolution_cancellation: Option<VisibleEvolutionCancellation>,
    visible_evolution: Option<northstar_evolution::Scene>,
    battle_sounds_after_messages: VecDeque<(String, String)>,
    battle_entry_messages_remaining: usize,
    battle_trainer_result: Option<(String, u8)>,
    // Animation redraws and message queues share immutable scenes; cloning a
    // complete snapshot here copies party/storage/map state every frame.
    battle_message_scene: Option<Arc<RuntimeShellSnapshot>>,
    battle_message_scenes: VecDeque<Arc<RuntimeShellSnapshot>>,
    battle_hp_tween: Option<VisibleBattleHpTween>,
    battle_exp_tween: Option<VisibleBattleExpTween>,
    pending_battle_exp_tweens: VecDeque<VisibleBattleExpTween>,
    battle_level_stats: VecDeque<VisibleBattleLevelStats>,
    bag_cursor: Option<MenuCursor>,
    key_item_cursor: Option<MenuCursor>,
    ball_cursor: Option<MenuCursor>,
    tmhm_cursor: Option<MenuCursor>,
    custom_item_cursor: Option<MenuCursor>,
    storage_cursor: Option<MenuCursor>,
    pc_list_scroll: usize,
    pc_item_cursor: Option<MenuCursor>,
    pc_item_switch_origin: Option<usize>,
    pc_item_move_sequence: Option<VisiblePcItemMoveSequence>,
    pc_item_scroll: usize,
    pc_item_row: usize,
    pc_item_action: Option<VisiblePlayerPcAction>,
    pc_item_quantity: Option<VisiblePcItemQuantity>,
    pc_joypad: crate::core::input::JoyTextDelay,
    pc_joypad_vblank_prepared: bool,
    pc_menu_input_wait_frames: u32,
    pc_hub_session_open: bool,
    pc_hub_cursor: Option<MenuCursor>,
    hall_of_fame_pc_index: Option<usize>,
    player_pc_action_cursor: Option<MenuCursor>,
    decoration_menu: Option<VisibleDecorationMenu>,
    mailbox_cursor: Option<MenuCursor>,
    mailbox_scroll: usize,
    mailbox_action_cursor: Option<MenuCursor>,
    mailbox_attach_index: Option<usize>,
    mailbox_attach_return_index: Option<usize>,
    mailbox_confirmation_response: Option<bool>,
    pc_confirmation: Option<VisiblePcConfirmation>,
    bill_pc_session_open: bool,
    bill_pc_action_cursor: Option<MenuCursor>,
    bill_pc_box_cursor: Option<MenuCursor>,
    bill_pc_box_action_cursor: Option<MenuCursor>,
    bill_pc_move_open: bool,
    bill_pc_move_party_open: bool,
    bill_pc_move_loaded_box: usize,
    bill_pc_move_source: Option<VisiblePcMoveSource>,
    bill_pc_move_save: Option<VisibleBillPcMoveSave>,
    bill_pc_pokemon_action_cursor: Option<MenuCursor>,
    bill_pc_pokemon_summary: Option<VisiblePcPokemonSummary>,
    bill_pc_deposit_open: bool,
    pending_pc_release: Option<VisiblePcReleasePrompt>,
    pc_release_sequence: Option<VisiblePcReleaseSequence>,
    pc_transfer_sequence: Option<VisiblePcTransferSequence>,
    pc_notice: Option<String>,
    bell_cue: bool,
    bell_cut: Option<bell_gust::Cut>,
    field_notice: Option<String>,
    field_notice_queue: VecDeque<String>,
    pending_item_notification: Option<String>,
    field_notice_scene: Option<Arc<RuntimeShellSnapshot>>,
    pending_field_travel_arrival: bool,
    pending_field_travel_delay_frames: Option<u16>,
    visible_field_travel_animation: Option<VisibleFieldTravelAnimation>,
    pending_field_notice_sound: Option<String>,
    pending_field_notice_cry: Option<String>,
    pending_field_battle_entry: bool,
    pending_field_notice_effect_frames: Option<u8>,
    visible_cut_animation: Option<VisibleCutAnimation>,
    pending_whirlpool_sound_wait: bool,
    visible_headbutt_animation: Option<VisibleHeadbuttAnimation>,
    visible_flash_animation: Option<VisibleFlashAnimation>,
    visible_fly_animation: Option<VisibleFlyAnimation>,
    visible_waterfall_animation: Option<VisibleWaterfallAnimation>,
    pending_surf_start_from: Option<TilePosition>,
    fly_cursor: Option<MenuCursor>,
    battle_action_cursor: Option<MenuCursor>,
    battle_move_cursor: Option<MenuCursor>,
    battle_move_swap_origin: Option<usize>,
    battle_shift_prompt_cursor: Option<MenuCursor>,
    battle_faint_prompt_cursor: Option<MenuCursor>,
    battle_switch_cursor: Option<MenuCursor>,
    battle_party_action_cursor: Option<MenuCursor>,
    battle_party_summary_open: bool,
    pending_battle_move_switch_slot: Option<usize>,
    party_move_cursor: Option<MenuCursor>,
    snapshot_revision: u64,
    cached_snapshot: Option<(u64, Arc<RuntimeShellSnapshot>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisibleSaveFlowStage {
    Prompt,
    OverwritePrompt,
    Saving,
    Saved,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisibleSaveFlowOrigin {
    StartMenu,
    BillsPcMove,
    BillsPcChangeBox { box_index: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleShopQuantity {
    item_id: String,
    selling: bool,
    quantity: u16,
    max_quantity: u16,
    unit_price: u16,
    confirmation: Option<bool>,
}

fn visible_shop_quantity_total(quantity: &VisibleShopQuantity) -> u32 {
    let total = u32::from(quantity.unit_price) * u32::from(quantity.quantity);
    if quantity.selling { total / 2 } else { total }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePackToss {
    item_id: String,
    quantity: u16,
    max_quantity: u16,
    confirming: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcReleasePrompt {
    location: VisiblePcPokemonLocation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePcPokemonLocation {
    Party(usize),
    Box { box_index: usize, box_slot: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePcReleasePhase {
    Released,
    Bye,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcReleaseSequence {
    box_index: usize,
    species_name: String,
    retained_names: Vec<String>,
    phase: VisiblePcReleasePhase,
    frames_remaining: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePcItemMovePhase {
    WaitPreviousSound,
    WaitFirstSound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisiblePcItemMoveSequence {
    target: usize,
    phase: VisiblePcItemMovePhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePcTransferKind {
    Deposit,
    Withdraw,
    BoxPrint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePcTransferPhase {
    SuccessWaitCry,
    SuccessHold,
    RefusalWaitSfx,
    RefusalHold,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcTransferSequence {
    kind: VisiblePcTransferKind,
    box_index: usize,
    phase: VisiblePcTransferPhase,
    frames_remaining: u8,
    close_submenu_after_hold: bool,
    success: Option<VisiblePcTransferSuccess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcTransferSuccess {
    names: Vec<String>,
    pokemon: VisiblePcPokemonInfo,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcPokemonInfo {
    species_id: String,
    nickname: String,
    frontpic_asset_id: String,
    level: u8,
    is_egg: bool,
    is_shiny: bool,
    gender: Option<char>,
    held_item: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcPokemonSummary {
    location: VisiblePcPokemonLocation,
    page: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTmHmDecision {
    ForgetMove,
    StopLearning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTmHmTextStage {
    Boot,
    Contained,
    Decision(VisibleTmHmDecision),
    RestoreMovePrompt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleSaveFlow {
    stage: VisibleSaveFlowStage,
    origin: VisibleSaveFlowOrigin,
    save_exists: bool,
    yes_no_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleBillPcMoveSavePhase {
    BeforeMove,
    AfterSave,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcMoveSource {
    location: crystal_assets::RuntimePokemonStorageLocation,
    scroll: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcMovePresentation {
    names: Vec<String>,
    pokemon: VisiblePcPokemonInfo,
    cursor: MenuCursor,
    scroll: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBillPcMoveSave {
    presentation: VisiblePcMovePresentation,
    source: crystal_assets::RuntimePokemonStorageLocation,
    source_scroll: usize,
    target: crystal_assets::RuntimePokemonStorageLocation,
    phase: VisibleBillPcMoveSavePhase,
    frames_remaining: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMapNameSign {
    landmark: String,
    label: String,
    postcard: Option<String>,
    frames_remaining: u8,
}

impl VisibleMapNameSign {
    fn is_visible(&self) -> bool {
        // Classic signs have two setup ticks. A postcard is ready on entry.
        self.postcard.is_some() || self.frames_remaining <= 58
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMusicFade {
    target_music: String,
    rate: u8,
    count: u8,
    fading_in: bool,
}

const SAVE_TEXT_WOULD_YOU_LIKE: &str = "_WouldYouLikeToSaveTheGameText";
const SAVE_TEXT_MOVE_MON_WITHOUT_MAIL: &str = "_MoveMonWOMailSaveText";
const SAVE_TEXT_CHANGE_BOX: &str = "_ChangeBoxSaveText";
const SAVE_TEXT_ALREADY_EXISTS: &str = "_AlreadyASaveFileText";
const SAVE_TEXT_SAVING: &str = "_SavingDontTurnOffThePowerText";
const SAVE_TEXT_SAVED: &str = "_SavedTheGameText";
const SAVE_TEXT_CORRUPTED: &str = "_SaveFileCorruptedText";

fn music_volume_during_transient(volume: f32, transient_id: Option<&str>) -> f32 {
    // audio/sfx.asm: these effects occupy channels 5–8, or explicitly set
    // sfx_priority_on. The ASM music clock keeps advancing while inaudible.
    let suppresses_music = matches!(
        transient_id,
        Some(
            "SFX_FANFARE"
                | "SFX_FANFARE_2"
                | "SFX_ELEVATOR"
                | "SFX_LEVEL_UP"
                | "SFX_DEX_FANFARE_50_79"
                | "SFX_KEY_ITEM"
                | "SFX_DEX_FANFARE_20_49"
                | "SFX_ITEM"
                | "SFX_CAUGHT_MON"
                | "SFX_DEX_FANFARE_80_109"
                | "SFX_REGISTER_PHONE_NUMBER"
                | "SFX_GET_EGG"
                | "SFX_GET_EGG_UNUSED"
                | "SFX_MOVE_DELETED"
                | "SFX_2ND_PLACE"
                | "SFX_1ST_PLACE"
                | "SFX_CHOOSE_A_CARD"
                | "SFX_GET_TM"
                | "SFX_GET_BADGE"
                | "SFX_QUIT_SLOTS"
                | "SFX_DEX_FANFARE_LESS_THAN_20"
                | "SFX_DEX_FANFARE_140_169"
                | "SFX_DEX_FANFARE_170_199"
                | "SFX_DEX_FANFARE_200_229"
                | "SFX_DEX_FANFARE_230_PLUS"
        )
    );
    if suppresses_music { 0.0 } else { volume }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
struct NativeAudioBackend {
    output: NativeAudioOutput,
    /// Silence capture tools while retaining source playback timing.
    preview_muted: bool,
    music_sink: Option<rodio::Sink>,
    music_volume: f32,
    master_volume: f32,
    transient_sinks: Vec<rodio::Sink>,
    transient_audio_id: Option<String>,
    transient_deadline: Option<Instant>,
    preparations: HashMap<BevyAudioCacheKey, NativeAudioPreparation>,
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
struct NativeAudioPreparation {
    started_at: Instant,
    receiver: Receiver<std::result::Result<CachedPcmAudio, String>>,
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
enum NativeAudioOutput {
    Device {
        _stream: rodio::OutputStream,
        handle: rodio::OutputStreamHandle,
    },
    NoDevice,
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
macro_rules! native_audio_trace {
    ($($argument:tt)*) => {
        if std::env::var_os("CRYSTAL_AUDIO_TRACE").is_some() {
            eprintln!($($argument)*);
        }
    };
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl NativeAudioBackend {
    fn new() -> Result<Self> {
        // Validate the explicit capture policy before opening any OS audio
        // device. A silent location/preview runner can operate without audio
        // hardware; real audible gameplay still requires a working device.
        let preview_muted = preview_audio_policy::muted(
            cfg!(any(feature = "location-tester", feature = "dev-tools")),
            std::env::var_os("CRYSTAL_PREVIEW_MUTE").is_some(),
            std::env::var("CRYSTAL_PREVIEW_AUDIO").ok().as_deref(),
        )?;
        // CoreAudio/device enumeration can block for hundreds of milliseconds.
        // Open the stream before app.run(), so first music playback cannot
        // freeze a presented game frame. Keep the stream on its owning thread.
        let output = if preview_muted {
            NativeAudioOutput::NoDevice
        } else {
            match rodio::OutputStream::try_default() {
                Ok((stream, handle)) => NativeAudioOutput::Device {
                    _stream: stream,
                    handle,
                },
                #[cfg(feature = "native-2d-profile")]
                Err(rodio::StreamError::NoDevice) if native_profile::enabled() => {
                    native_profile::stage("audio.no_device", true);
                    NativeAudioOutput::NoDevice
                }
                Err(error) => return Err(error).context("open native audio output stream"),
            }
        };
        Ok(Self {
            output,
            preview_muted,
            music_sink: None,
            music_volume: 1.0,
            master_volume: 1.0,
            transient_sinks: Vec::new(),
            transient_audio_id: None,
            transient_deadline: None,
            preparations: HashMap::new(),
        })
    }

    fn poll_preparation(
        &mut self,
        cache_key: &BevyAudioCacheKey,
        command: &BevyAudioCommand,
        runtime: &CrystalRuntime,
    ) -> Result<Option<CachedPcmAudio>> {
        if let Some(preparation) = self.preparations.get(cache_key) {
            return match preparation.receiver.try_recv() {
                Ok(result) => {
                    let preparation = self
                        .preparations
                        .remove(cache_key)
                        .expect("completed audio preparation exists");
                    let elapsed = preparation.started_at.elapsed();
                    native_audio_trace!(
                        "crystal-bevy audio prepared {:?} {} worker_ms={}",
                        command.kind,
                        command.audio_id,
                        elapsed.as_millis()
                    );
                    result.map(Some).map_err(anyhow::Error::msg)
                }
                Err(TryRecvError::Empty) => Ok(None),
                Err(TryRecvError::Disconnected) => {
                    self.preparations.remove(cache_key);
                    anyhow::bail!(
                        "audio preparation worker disconnected for {}",
                        command.audio_id
                    )
                }
            };
        }

        // Resolve the verified program once on the same worker as decoding.
        // Later frames only poll this job, even for a long uncached track.
        let runtime = runtime.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        let thread_command = command.clone();
        std::thread::Builder::new()
            .name(format!("audio-prepare-{}", command.audio_id))
            .spawn(move || {
                #[cfg(feature = "operation-trace")]
                let _span = bevy::log::info_span!("crystal_audio_prepare").entered();
                #[cfg(feature = "voxel-view")]
                let _trace = crystal_voxel_view::loading_trace::span("audio.prepare", || {
                    serde_json::json!({"asset": thread_command.audio_id})
                });
                let result = source_for_visible_audio_command(&runtime, &thread_command)
                    .context("resolve queued audio program from verified pack")
                    .and_then(|source| decoded_audio_program_source(&thread_command, source))
                    .map_err(|error| format!("{error:#}"));
                let _ = sender.send(result);
            })
            .with_context(|| format!("spawn audio preparation worker for {}", command.audio_id))?;
        native_audio_trace!(
            "crystal-bevy audio queued preparation {:?} {}",
            command.kind,
            command.audio_id
        );
        self.preparations.insert(
            cache_key.clone(),
            NativeAudioPreparation {
                started_at: Instant::now(),
                receiver,
            },
        );
        Ok(None)
    }

    fn stop_music(&mut self) {
        if let Some(sink) = self.music_sink.take() {
            sink.stop();
        }
    }

    fn set_music_volume(&mut self, volume: u8) {
        self.music_volume = f32::from(volume.min(7)) / 7.0;
        self.refresh_music_volume();
    }

    fn set_master_volume(&mut self, volume: f32) {
        let volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            1.0
        };
        if self.master_volume == volume {
            return;
        }
        self.master_volume = volume;
        self.refresh_music_volume();
        for sink in &self.transient_sinks {
            sink.set_volume(self.output_volume());
        }
        native_audio_trace!(
            "crystal-bevy master volume={} music_sink_volume={:?}",
            self.output_volume(),
            self.music_sink.as_ref().map(rodio::Sink::volume)
        );
    }

    fn output_volume(&self) -> f32 {
        if self.preview_muted {
            0.0
        } else {
            self.master_volume
        }
    }

    fn refresh_music_volume(&self) {
        if let Some(sink) = self.music_sink.as_ref() {
            sink.set_volume(music_volume_during_transient(
                self.music_volume * self.output_volume(),
                self.transient_audio_id.as_deref(),
            ));
        }
    }

    fn stop_transient(&mut self) {
        for sink in self.transient_sinks.drain(..) {
            sink.stop();
        }
        self.transient_audio_id = None;
        self.transient_deadline = None;
        self.refresh_music_volume();
    }

    fn transient_finished(&mut self) -> bool {
        self.transient_sinks.retain(|sink| !sink.empty());
        if one_shot_playback_finished(
            self.transient_sinks.is_empty(),
            self.transient_deadline,
            Instant::now(),
        ) {
            if let Some(audio_id) = self.transient_audio_id.as_deref() {
                native_audio_trace!("crystal-bevy audio completed transient {audio_id}");
            }
            self.stop_transient();
            return true;
        }
        false
    }

    fn play(
        &mut self,
        command: &BevyAudioCommand,
        audio: &CachedPcmAudio,
        sound: Sound,
    ) -> Result<()> {
        use rodio::Source as _;

        let dispatch_started_at = Instant::now();
        #[cfg(feature = "voxel-view")]
        let _trace = crystal_voxel_view::loading_trace::span("frame.audio_dispatch", || {
            serde_json::json!({"id": command.audio_id, "samples": audio.samples.len()})
        });
        // Stop the previous channel before decoding/starting the replacement.
        // Starting first leaves a real overlap window on the native backend,
        // which is especially audible when a queued map transition contains
        // several events in one Bevy update.
        if matches!(command.kind, ModpackAudioKind::Music) {
            self.stop_music();
        } else {
            self.stop_transient();
        }
        self.transient_sinks.retain(|sink| !sink.empty());
        let sink = match &self.output {
            NativeAudioOutput::Device { handle, .. } => {
                rodio::Sink::try_new(handle).context("create native audio sink")?
            }
            // Retain the real decoded sources and one-shot deadlines without a device.
            NativeAudioOutput::NoDevice => rodio::Sink::new_idle().0,
        };
        if matches!(command.kind, ModpackAudioKind::Music) {
            sink.set_volume(music_volume_during_transient(
                self.music_volume * self.output_volume(),
                self.transient_audio_id.as_deref(),
            ));
        } else {
            sink.set_volume(self.output_volume());
        }
        let samples = native_samples::Samples::for_command(pcm_i16_samples(audio)?, sound, command);
        let channels = u16::from(audio.format.channels);
        let sample_rate = audio.format.sample_rate_hz;
        let frame_count = samples.len() / usize::from(channels);
        let playback_duration =
            Duration::from_secs_f64(frame_count as f64 / f64::from(sample_rate));
        if let Some((loop_start_sample, loop_end_sample)) = audio.loop_range {
            sink.append(PcmLoopSource::new(
                samples,
                channels,
                sample_rate,
                loop_start_sample,
                loop_end_sample,
            )?);
        } else if native_audio_repeats_without_pcm_loop(command) {
            sink.append(
                PcmOneShotSource::new(samples, channels, sample_rate)?
                    .repeat_infinite(),
            );
        } else {
            sink.append(PcmOneShotSource::new(samples, channels, sample_rate)?);
        }
        sink.play();
        if matches!(command.kind, ModpackAudioKind::Music) {
            native_audio_trace!(
                "crystal-bevy audio started music {} frames={} sample_rate={} duration_ms={} dispatch_ms={} volume={}",
                command.audio_id,
                frame_count,
                sample_rate,
                playback_duration.as_millis(),
                dispatch_started_at.elapsed().as_millis(),
                sink.volume()
            );
            self.music_sink = Some(sink);
        } else {
            let started_at = Instant::now();
            self.transient_audio_id = Some(command.audio_id.clone());
            self.transient_deadline = (!command.looped)
                .then(|| started_at.checked_add(playback_duration))
                .flatten();
            native_audio_trace!(
                "crystal-bevy audio started transient {} frames={} sample_rate={} duration_ms={} dispatch_ms={} volume={}",
                command.audio_id,
                frame_count,
                sample_rate,
                playback_duration.as_millis(),
                dispatch_started_at.elapsed().as_millis(),
                sink.volume()
            );
            self.transient_sinks.push(sink);
            self.refresh_music_volume();
        }
        Ok(())
    }
}

#[cfg(all(not(test), target_arch = "wasm32"))]
struct BrowserAudioBackend {
    context: Option<web_sys::AudioContext>,
    music: Option<(web_sys::AudioBufferSourceNode, web_sys::GainNode)>,
    opening_ends_at: Option<f64>,
    music_volume: f32,
    master_gain: Option<web_sys::GainNode>,
    transient: Option<(web_sys::AudioBufferSourceNode, f64)>,
    transient_audio_id: Option<String>,
}

#[cfg(all(not(test), target_arch = "wasm32"))]
impl BrowserAudioBackend {
    fn new() -> Self {
        Self {
            context: None,
            music: None,
            opening_ends_at: None,
            music_volume: 1.0,
            master_gain: None,
            transient: None,
            transient_audio_id: None,
        }
    }

    fn opening_is_playing(&self) -> bool {
        self.opening_ends_at.is_some_and(|end| {
            self.context.as_ref().is_some_and(|context| {
                context.state() == web_sys::AudioContextState::Running
                    && context.current_time() < end
            })
        })
    }

    fn stop_music(&mut self) {
        self.opening_ends_at = None;
        if let Some((source, gain)) = self.music.take() {
            let _ = source.stop_with_when(0.0);
            let _ = source.disconnect();
            let _ = gain.disconnect();
        }
    }

    fn set_music_volume(&mut self, volume: u8) {
        self.music_volume = f32::from(volume.min(7)) / 7.0;
        self.refresh_music_volume();
    }

    fn refresh_music_volume(&self) {
        if let Some((_, gain)) = self.music.as_ref() {
            gain.gain().set_value(music_volume_during_transient(
                self.music_volume,
                self.transient_audio_id.as_deref(),
            ));
        }
    }

    fn stop_transient(&mut self) {
        if let Some((source, _)) = self.transient.take() {
            let _ = source.stop_with_when(0.0);
            let _ = source.disconnect();
        }
        self.transient_audio_id = None;
        self.refresh_music_volume();
    }

    fn transient_finished(&mut self) -> bool {
        let finished = self
            .transient
            .as_ref()
            .is_none_or(|(_, deadline)| js_sys::Date::now() >= *deadline);
        if finished {
            self.stop_transient();
        }
        finished
    }

    fn play(
        &mut self,
        command: &BevyAudioCommand,
        audio: &CachedPcmAudio,
        sound: Sound,
        opening_offset: Option<f64>,
    ) -> Result<()> {
        if matches!(command.kind, ModpackAudioKind::Music) {
            self.stop_music();
        } else {
            self.stop_transient();
        }
        if self.context.is_none() {
            self.context = BROWSER_AUDIO_CONTEXT.with(|slot| slot.borrow().clone());
        }
        let context = self
            .context
            .as_ref()
            .expect("browser audio context initialized");
        if self.master_gain.is_none() {
            let gain = context
                .create_gain()
                .map_err(|error| anyhow::anyhow!("create master gain: {error:?}"))?;
            gain.connect_with_audio_node(&context.destination())
                .map_err(|error| anyhow::anyhow!("connect master gain: {error:?}"))?;
            BROWSER_MASTER_GAIN.with(|master| *master.borrow_mut() = Some(gain.clone()));
            gain.gain()
                .set_value(BROWSER_MUTED.with(|muted| if muted.get() { 0.0 } else { 1.0 }));
            self.master_gain = Some(gain);
        }
        let destination = self.master_gain.as_ref().expect("master gain initialized");
        let samples = pcm_samples_for_audio_command(&pcm_i16_samples(audio)?, sound, command);
        let channels = usize::from(audio.format.channels);
        let frame_count = samples.len() / channels;
        let buffer = context
            .create_buffer(
                u32::from(audio.format.channels),
                u32::try_from(frame_count).context("PCM frame count exceeds WebAudio limit")?,
                audio.format.sample_rate_hz as f32,
            )
            .map_err(|error| anyhow::anyhow!("create browser PCM AudioBuffer: {error:?}"))?;
        for channel in 0..channels {
            let planar = samples
                .iter()
                .skip(channel)
                .step_by(channels)
                .map(|sample| f32::from(*sample) / 32768.0)
                .collect::<Vec<_>>();
            buffer
                .copy_to_channel(&planar, channel as i32)
                .map_err(|error| anyhow::anyhow!("copy PCM channel to WebAudio: {error:?}"))?;
        }
        let source = context
            .create_buffer_source()
            .map_err(|error| anyhow::anyhow!("create browser PCM source: {error:?}"))?;
        source.set_buffer(Some(&buffer));
        if command.looped && audio.loop_range.is_some() {
            source.set_loop(true);
            if let Some((start, end)) = audio.loop_range {
                let rate = f64::from(audio.format.sample_rate_hz);
                source.set_loop_start(start as f64 / rate);
                source.set_loop_end(end as f64 / rate);
            }
        }
        let music_gain = if matches!(command.kind, ModpackAudioKind::Music) {
            let gain = context
                .create_gain()
                .map_err(|error| anyhow::anyhow!("create browser music gain: {error:?}"))?;
            gain.gain().set_value(music_volume_during_transient(
                self.music_volume,
                self.transient_audio_id.as_deref(),
            ));
            source
                .connect_with_audio_node(&gain)
                .map_err(|error| anyhow::anyhow!("connect browser music source: {error:?}"))?;
            gain.connect_with_audio_node(destination)
                .map_err(|error| anyhow::anyhow!("connect browser music gain: {error:?}"))?;
            Some(gain)
        } else {
            source
                .connect_with_audio_node(destination)
                .map_err(|error| anyhow::anyhow!("connect browser PCM source: {error:?}"))?;
            None
        };
        if let Some(offset) = opening_offset {
            // A late browser unlock can leave a queued cue behind the picture.
            // Use the same audio clock for the start and the natural handoff.
            let at = context.current_time();
            source
                .start_with_when_and_grain_offset(at, offset)
                .map_err(|error| anyhow::anyhow!("start browser opening: {error:?}"))?;
            self.opening_ends_at = Some(at + buffer.duration() - offset);
        } else {
            source
                .start()
                .map_err(|error| anyhow::anyhow!("start browser PCM source: {error:?}"))?;
        }
        if matches!(command.kind, ModpackAudioKind::Music) {
            self.music = Some((source, music_gain.expect("music gain was created")));
        } else {
            self.transient = Some((source, js_sys::Date::now() + buffer.duration() * 1_000.0));
            self.transient_audio_id = Some(command.audio_id.clone());
            self.refresh_music_volume();
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn one_shot_playback_finished(
    sink_finished: bool,
    deadline: Option<Instant>,
    now: Instant,
) -> bool {
    sink_finished || deadline.is_some_and(|deadline| now >= deadline)
}

fn low_power_unfocused_game_winit_settings() -> WinitSettings {
    let game_tick = Duration::from_secs_f64(f64::from(GAME_TICK_SECONDS));
    WinitSettings {
        // Focused presentation stays synchronized to requestAnimationFrame.
        // Timer-driven redraws visibly expose the moving LCD surface edge on
        // some browser/display combinations during camera interpolation.
        // Snapshot caching keeps these display-only frames inexpensive.
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::reactive_low_power(game_tick),
    }
}

fn low_latency_game_window(title: String) -> Window {
    Window {
        title,
        resolution: if cfg!(feature = "fullscreen-scaling") {
            WindowResolution::new(1280, 800)
        } else {
            WindowResolution::new(640, 576)
        },
        // Keep presentation synchronized while permitting CPU/GPU overlap.
        // wgpu documents that a one-frame limit can serialize both processors
        // in get_current_texture. Two bounds buffering without starving the
        // GPU each time the next frame is acquired.
        present_mode: PresentMode::AutoVsync,
        desired_maximum_frame_latency: NonZeroU32::new(2),
        // Fullscreen scaling and browser play follow the host dimensions.
        // The unmodded native client retains the fixed 4x LCD window.
        resizable: cfg!(any(target_arch = "wasm32", feature = "fullscreen-scaling")),
        #[cfg(target_arch = "wasm32")]
        canvas: Some("#crystal-canvas".to_string()),
        #[cfg(target_arch = "wasm32")]
        fit_canvas_to_parent: true,
        ..default()
    }
}

const fn classic_pixel_art_msaa() -> Msaa {
    // Every classic surface is nearest-sampled pixel art aligned to the LCD
    // coordinate system. Multisampling cannot improve those hard texel edges;
    // it only shades and resolves the complete 640x576 frame four times.
    Msaa::Off
}

fn visible_effect_frames_after_ticks(frames_remaining: u16, elapsed_ticks: u32) -> u16 {
    frames_remaining.saturating_sub(elapsed_ticks.min(u32::from(u16::MAX)) as u16)
}

fn native_audio_repeats_without_pcm_loop(command: &BevyAudioCommand) -> bool {
    // A rendered PCM asset is finite unless the exporter supplied exact loop
    // sample bounds.  Repeating the whole file restarts one-shot score cues
    // such as the Crystal opening and makes them play forever.
    let _ = command;
    false
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
struct PcmLoopSource {
    samples: native_samples::Samples,
    position: usize,
    loop_start: usize,
    loop_end: usize,
    channels: u16,
    sample_rate: u32,
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl PcmLoopSource {
    fn new(
        samples: native_samples::Samples,
        channels: u16,
        sample_rate: u32,
        loop_start_sample: usize,
        loop_end_sample: usize,
    ) -> Result<Self> {
        let channels_usize = usize::from(channels);
        if channels_usize == 0 || samples.len() % channels_usize != 0 {
            anyhow::bail!("decoded PCM loop source has an invalid channel layout");
        }
        let frame_count = samples.len() / channels_usize;
        if loop_start_sample >= loop_end_sample || loop_end_sample > frame_count {
            anyhow::bail!(
                "decoded PCM loop range [{loop_start_sample}, {loop_end_sample}) is outside {frame_count} frames"
            );
        }
        Ok(Self {
            samples,
            position: 0,
            loop_start: loop_start_sample * channels_usize,
            loop_end: loop_end_sample * channels_usize,
            channels,
            sample_rate,
        })
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
struct PcmOneShotSource {
    samples: native_samples::Samples,
    position: usize,
    channels: u16,
    sample_rate: u32,
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl PcmOneShotSource {
    fn new(samples: native_samples::Samples, channels: u16, sample_rate: u32) -> Result<Self> {
        if channels == 0 || samples.len() % usize::from(channels) != 0 {
            anyhow::bail!("decoded PCM source has an invalid channel layout");
        }
        Ok(Self {
            samples,
            position: 0,
            channels,
            sample_rate,
        })
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl Iterator for PcmOneShotSource {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.samples.get(self.position);
        self.position += usize::from(sample.is_some());
        sample
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.samples.len().saturating_sub(self.position);
        (remaining, Some(remaining))
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl ExactSizeIterator for PcmOneShotSource {}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl rodio::Source for PcmOneShotSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.position))
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() / usize::from(self.channels);
        Some(Duration::from_secs_f64(
            frames as f64 / f64::from(self.sample_rate),
        ))
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl Iterator for PcmLoopSource {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.loop_end {
            self.position = self.loop_start;
        }
        let sample = self.samples.get(self.position);
        self.position += 1;
        sample
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
impl rodio::Source for PcmLoopSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleOverworldInputRecord {
    frame: u64,
    input_mask: u8,
    pressed_mask: u8,
    player_moved: bool,
    state_checksum: StateChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleRuntimeActionRecord {
    action: String,
    frame: u64,
    state_hash: u32,
}

fn deterministic_input_frame_from_post_tick_checksum(
    state_checksum: &StateChecksum,
) -> Result<u64> {
    state_checksum.frame().checked_sub(1).with_context(|| {
        format!(
            "visible runtime cannot derive deterministic input frame before post-tick frame {}",
            state_checksum.frame()
        )
    })
}

fn record_visible_overworld_input(
    runtime_shell: &mut BevyRuntimeShell,
    input: VisibleOverworldInputRecord,
) -> Result<()> {
    let deterministic_frame = PlayerInputFrame::new(
        LOCAL_PLAYER_ID,
        Frame(input.frame),
        input.input_mask,
    )
    .with_context(|| {
        format!(
            "visible runtime produced invalid deterministic joypad mask {:#010b} at frame {}",
            input.input_mask, input.frame
        )
    })?;
    runtime_shell.last_overworld_input = Some(input.clone());
    bevy::log::debug!(
        target: "crystal_bevy::script_trace",
        frame = input.frame,
        input_mask = input.input_mask,
        pressed_mask = input.pressed_mask,
        player_moved = input.player_moved,
        state_hash = input.state_checksum.hash(),
        "visible overworld input"
    );
    runtime_shell.recent_overworld_inputs.push_back(input);
    while runtime_shell.recent_overworld_inputs.len() > RECENT_OVERWORLD_INPUT_LIMIT {
        runtime_shell.recent_overworld_inputs.pop_front();
    }
    runtime_shell
        .deterministic_input_frames
        .push_back(deterministic_frame);
    Ok(())
}

fn record_visible_runtime_action(
    runtime_shell: &mut BevyRuntimeShell,
    action: impl Into<String>,
) -> Result<()> {
    let state_checksum = runtime_shell.shell.state_checksum()?;
    let action = action.into();
    bevy::log::debug!(
        target: "crystal_bevy::script_trace",
        frame = state_checksum.frame(),
        state_hash = state_checksum.hash(),
        action = %action,
        "visible runtime action"
    );
    runtime_shell.last_runtime_action = Some(VisibleRuntimeActionRecord {
        action,
        frame: state_checksum.frame(),
        state_hash: state_checksum.hash(),
    });
    Ok(())
}

fn set_visible_runtime_action_from_checksum(
    runtime_shell: &mut BevyRuntimeShell,
    action: impl Into<String>,
    state_checksum: &StateChecksum,
) {
    let action = action.into();
    bevy::log::debug!(
        target: "crystal_bevy::script_trace",
        frame = state_checksum.frame(),
        state_hash = state_checksum.hash(),
        action = %action,
        "visible runtime action"
    );
    runtime_shell.last_runtime_action = Some(VisibleRuntimeActionRecord {
        action,
        frame: state_checksum.frame(),
        state_hash: state_checksum.hash(),
    });
}

fn record_visible_runtime_error(runtime_shell: &mut BevyRuntimeShell, error: &anyhow::Error) {
    #[cfg(feature = "location-tester")]
    runtime_shell
        .render_test_error
        .get_or_insert_with(|| format!("{error:#}"));
    bevy::log::error!(target: "crystal_bevy::script_trace", error = %error, "visible runtime error");
    let action = format!("runtime:error:{error}");
    if let Ok(snapshot) = runtime_shell.shell.snapshot() {
        set_visible_runtime_action_from_checksum(runtime_shell, action, &snapshot.state_checksum);
    } else {
        runtime_shell.last_runtime_action = Some(VisibleRuntimeActionRecord {
            action,
            frame: 0,
            state_hash: 0,
        });
    }
}

fn record_visible_runtime_system_error(runtime_shell: &mut BevyRuntimeShell, error: anyhow::Error) {
    record_visible_runtime_error(runtime_shell, &error);
    runtime_shell.last_error = Some(format!("{error:#?}"));
}

fn record_visible_battle_action_frame(
    runtime_shell: &mut BevyRuntimeShell,
    action: BattleAction,
) -> Result<()> {
    let snapshot = runtime_shell.shell.snapshot()?;
    let state_hash = format!("{:08x}", snapshot.state_checksum.hash());
    let action_frame = BattleActionFrame::new(
        LOCAL_PLAYER_ID,
        snapshot.state_checksum.frame(),
        action,
        state_hash,
    )
    .context("visible runtime produced invalid deterministic battle action")?;
    runtime_shell
        .deterministic_battle_actions
        .push_back(action_frame);
    Ok(())
}

fn queue_visible_link_battle_action(
    runtime_shell: &mut BevyRuntimeShell,
    action: BattleAction,
) -> Result<()> {
    anyhow::ensure!(
        runtime_shell.pending_link_battle_action.is_none(),
        "a Colosseum action is already waiting for the peer"
    );
    let combat = active_battle_combat_state(runtime_shell.shell.session().state())?;
    let turn = u64::from(combat.turn).saturating_add(1);
    let snapshot = runtime_shell.shell.snapshot()?;
    let action_frame = BattleActionFrame::new(
        LOCAL_PLAYER_ID,
        turn,
        action.clone(),
        format!("{:08x}", snapshot.state_checksum.hash()),
    )
    .context("visible runtime produced invalid Colosseum action")?;
    runtime_shell
        .deterministic_battle_actions
        .push_back(action_frame);
    runtime_shell.pending_link_battle_action = Some(action);
    reset_visible_battle_action_cursors(runtime_shell);
    set_shell_action_status(runtime_shell, "WAITING FOR LINK OPPONENT");
    mark_runtime_snapshot_dirty(runtime_shell);
    Ok(())
}

fn queue_visible_link_battle_replacement(
    runtime_shell: &mut BevyRuntimeShell,
    party_index: usize,
) -> Result<()> {
    anyhow::ensure!(
        runtime_shell.pending_link_battle_replacement.is_none(),
        "a Colosseum replacement is already waiting to be sent"
    );
    let combat = active_battle_combat_state(runtime_shell.shell.session().state())?;
    let snapshot = runtime_shell.shell.snapshot()?;
    let action_frame = BattleActionFrame::new(
        LOCAL_PLAYER_ID,
        u64::from(combat.turn),
        BattleAction::Switch { party_index },
        format!("{:08x}", snapshot.state_checksum.hash()),
    )
    .context("visible runtime produced invalid Colosseum replacement")?;
    runtime_shell
        .deterministic_battle_actions
        .push_back(action_frame);
    runtime_shell.pending_link_battle_replacement = Some(party_index);
    set_shell_action_status(runtime_shell, "WAITING FOR LINK REPLACEMENT");
    mark_runtime_snapshot_dirty(runtime_shell);
    Ok(())
}

fn record_visible_battle_item_action_frame(
    runtime_shell: &mut BevyRuntimeShell,
    item_id: &str,
) -> Result<()> {
    record_visible_battle_action_frame(
        runtime_shell,
        BattleAction::Item {
            item_id: item_id.to_string(),
        },
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TitleMenu {
    northstar_opening: Option<northstar_opening::Opening>,
    static_title_image: Option<String>,
    spawn_identifier: u16,
    save_path: Option<PathBuf>,
    cursor: MenuCursor,
    presentation_machine: RuntimePresentationPhaseMachine,
    title_teardown: Option<RuntimePresentationTimedPhaseCursor>,
    main_menu_entry_interpreter: Option<RuntimePresentationInterpreter>,
    main_menu_phase_interpreter: Option<RuntimePresentationSubprogramInterpreter>,
    main_menu_waiting_for_input: bool,
    main_menu: RuntimeTitleMainMenuDefinition,
    timeout_fade_rate: u8,
    timeout_fade_register: String,
    timeout_fade_audio: String,
    entrance_start_scx: u8,
    entrance_scroll_step: u8,
    crystal_oam_target: String,
    crystal_initial_y: u8,
    suicune_iterator_operation_index: usize,
    teardown_start_operation_index: usize,
    teardown_dispatch_operation_index: usize,
    suicune_frames: Vec<u8>,
    suicune_selector_mask: u8,
    suicune_selector_shift_left: u8,
    suicune_selector_swap_nibbles: bool,
    joypad_mask: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleContinueScreen {
    remaining_delay_frames: u16,
    save_path: PathBuf,
    player_name: String,
    badge_count: usize,
    pokedex_count: Option<usize>,
    hours: u16,
    minutes: u8,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct VisibleIntroInstructionSegment {
    machine_cycles: Vec<u64>,
    lcd_callback_pointer_after: Option<u8>,
    memory_updates_after: BTreeMap<String, u16>,
    memory_update_instruction_index: Option<usize>,
    audio_after: Vec<String>,
    audio_return_machine_cycles: Vec<u64>,
    sfx_channel_clears: Vec<(usize, u8)>,
    delay_frames_after: u16,
    delay_frame_calls_after: u16,
    joy_text_delay_after: bool,
    request_after: Option<crystal_assets::RuntimePresentationOperation>,
}

impl Hash for VisibleIntroInstructionSegment {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.machine_cycles.hash(state);
        self.lcd_callback_pointer_after.hash(state);
        self.memory_updates_after.hash(state);
        self.memory_update_instruction_index.hash(state);
        self.audio_after.hash(state);
        self.audio_return_machine_cycles.hash(state);
        self.sfx_channel_clears.hash(state);
        self.delay_frames_after.hash(state);
        self.delay_frame_calls_after.hash(state);
        self.joy_text_delay_after.hash(state);
        self.request_after.is_some().hash(state);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleIntroSourceInputBoundary {
    clock: RuntimeIntroFrameClock,
    dispatcher_entry: usize,
    dispatch_tick: u16,
    scene_frame_counter: u8,
    scene_timer: u8,
    text_delay_frames: u8,
}

struct VisibleIntroSourceAudioClock {
    clock: crystal_audio::synth::SourceAudioClock,
    current_sfx_priority: u8,
}

impl VisibleIntroSourceAudioClock {
    fn new() -> Result<Self> {
        Ok(Self {
            clock: crystal_audio::synth::SourceAudioClock::new()?,
            current_sfx_priority: 0,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroScreen {
    keepsakes_frame: Option<u32>,
    callable_memory: BTreeMap<String, u16>,
    symbolic_memory: BTreeMap<String, String>,
    saved_register_slots: BTreeMap<usize, String>,
    saved_register_bytes: BTreeMap<usize, u16>,
    cleanup_cursor: Option<RuntimePresentationTimedPhaseCursor>,
    scene_setup_cursor: Option<RuntimePresentationTimedPhaseCursor>,
    source_pending_dispatch_return: Option<(usize, u16, bool)>,
    scene_setup_audio: Vec<String>,
    scene_setup_sprite_instances: Vec<String>,
    cleanup_exit_reason: Option<&'static str>,
    tilemap_cleared: bool,
    scene_count: usize,
    scene_labels: Vec<String>,
    scene_operation_offsets: Vec<usize>,
    completion_wait_frames: Vec<u8>,
    sprite_scheduler_frame_crossings: Vec<RuntimeIntroSpriteSchedulerFrameCrossing>,
    interrupt_timing: RuntimeIntroInterruptTiming,
    frame_clock: RuntimeIntroFrameClock,
    cpu_work_machine_cycles: u64,
    source_instruction_segments: Vec<VisibleIntroInstructionSegment>,
    source_clock_memory: BTreeMap<String, u16>,
    source_regions: BTreeMap<String, Vec<u8>>,
    source_sprite_callback_machine_cycles: Vec<Vec<u64>>,
    source_pending_sprite_slots: VecDeque<usize>,
    source_input_boundaries: VecDeque<VisibleIntroSourceInputBoundary>,
    jumptable_index: usize,
    scene_dispatch_tick: u16,
    scene_frame_counter: u8,
    next_scene_frame_counter: Option<u8>,
    scene_block_frames: u8,
    scene_delay_frames: u8,
    scene_timer: u8,
    scroll_x: u8,
    scroll_y: u8,
    window_x: u8,
    window_y: u8,
    ly_overrides: Vec<u8>,
    lcdc_pointer: u8,
    global_anim_x_offset: u8,
    sprite_count: u8,
    sprites: Vec<VisibleIntroSprite>,
    background_binding: Option<VisibleIntroBackgroundBinding>,
    attrmap_palette_overrides: Vec<VisibleIntroAttrmapFill>,
    tile_override: Option<VisibleIntroTileOverride>,
    tilemap_xor_mask: u8,
    palette_effect: VisibleIntroPaletteEffect,
    finished: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroBackgroundBinding {
    dispatcher_entry: usize,
    tilemap_resource: String,
    attrmap_resource: String,
    palette_resource: String,
    tile_bindings: Vec<VisibleIntroBgTileBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroBgTileBinding {
    tile_id_start: u8,
    tile_id_end: u8,
    target_vram_bank: u8,
    resource: String,
    resource_tile_start: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroAttrmapFill {
    start: usize,
    end: usize,
    value: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroTileOverride {
    tile_id_start: u8,
    tile_count: u8,
    target_vram_bank: u8,
    resource: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleIntroPaletteEffect {
    None,
    UnownFade {
        palette_idx: u8,
        colors: [[u8; 3]; 3],
    },
    AppearUnown {
        palette_resource: String,
        revealed: u8,
    },
    Scene24Fade {
        colors: [[u8; 3]; 4],
    },
    CrystalWordFade {
        palette_colors: [Option<[[u8; 3]; 2]>; 8],
    },
    ClearBg {
        color: [u8; 3],
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleIntroSprite {
    source_slot: Option<usize>,
    x: i16,
    y: i16,
    tile_id: u8,
    oam_attr: u8,
    gfx_name: String,
    gfx_tile_base: u8,
    jumptable_index: u8,
    frame_timer: u8,
    frameset_step: i16,
    start_delay: u8,
    x_offset: i16,
    y_offset: i16,
    var1: u8,
    var2: u8,
    frameset_name: String,
    object_name: String,
    anim_function: String,
    current_oam_set: Option<String>,
    attr_flags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTimeSetPhase {
    StartupDelay,
    StartupFadeOut,
    StartupLoad,
    StartupFadeIn,
    WakeDialogue,
    SetHour,
    HourConfirm,
    SetMinute,
    MinuteConfirm,
    FinalReaction,
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleTimeSetScreen {
    phase: VisibleTimeSetPhase,
    next: VisibleTimeSetNext,
    saved_h_in_menu: u8,
    startup_gender: VisibleGenderSelection,
    startup_frames_remaining: u8,
    startup_palette_step: u8,
    startup_delay_frames: u8,
    startup_palette_steps: u8,
    startup_palette_step_frames: u8,
    startup_load_frames: u8,
    wake_index: usize,
    wake_pages: Vec<String>,
    hour_prompt: String,
    hour_confirm_lead: String,
    hour_confirm_tail: String,
    minute_prompt: String,
    minute_confirm_lead: String,
    minute_confirm_tail: String,
    hour: u8,
    hour_min: u8,
    hour_max: u8,
    minute: u8,
    minute_min: u8,
    minute_max: u8,
    selection_delay_frames: u8,
    direction_first_repeat_frames: u8,
    direction_later_repeat_frames: u8,
    input_delay_frames: u8,
    visible_chars: usize,
    text_timer: u8,
    yes_no_index: usize,
    reaction_pages: Vec<String>,
    reaction_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTimeSetNext {
    OakIntro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTimeSetDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleOakIntroMode {
    Intro,
    Final,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleOakIntroPhase {
    FadeIn,
    WipeIn,
    Text,
    TextOne,
    Cry,
    TextTwo,
    FadeOut,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleOakFadeDirection {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleOakIntroSequence {
    mode: VisibleOakIntroMode,
    scene_index: usize,
    scene_state: String,
    scene_phase: VisibleOakIntroPhase,
    current_sprite: Option<String>,
    wooper_cry_queued: bool,
    scene_fade_out_steps: u8,
    scene_fade_out_frames_per_step: u16,
    fade_active: bool,
    fade_direction: VisibleOakFadeDirection,
    fade_total_frames: u16,
    fade_elapsed: u16,
    fade_alpha: u8,
    wipe_active: bool,
    wipe_window_x: u16,
    wipe_delta: i16,
    wipe_stop_before: i16,
    wipe_initial_wait: bool,
    text_queue: Vec<String>,
    post_cry_text_queue: Vec<String>,
    post_cry_requires_prompt: bool,
    current_text: String,
    visible_chars: usize,
    text_timer: u8,
    waiting_for_input: bool,
    blink_timer: u8,
    finished: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleTitlePhase {
    Entrance,
    Timer,
    PressStart,
    MainMenu,
    FadeOut,
    Teardown,
    Unknown(u16),
}

impl TitleMenu {
    fn source_scx(&self) -> u8 {
        u8::try_from(
            *self
                .presentation_machine
                .memory
                .get("hSCX")
                .expect("validated title presentation memory must contain hSCX"),
        )
        .expect("validated title hSCX must fit in one byte")
    }

    fn source_title_timer(&self) -> u16 {
        *self
            .presentation_machine
            .memory
            .get("wTitleScreenTimer")
            .expect("validated title presentation memory must contain wTitleScreenTimer")
    }

    fn source_suicune_frame(&self) -> u8 {
        u8::try_from(
            *self
                .presentation_machine
                .values
                .get("title_suicune_frame")
                .expect("validated title presentation values must contain title_suicune_frame"),
        )
        .expect("validated title Suicune frame must fit in one byte")
    }

    fn source_clock_reset_trigger(&self) -> bool {
        *self
            .presentation_machine
            .memory
            .get("hClockResetTrigger")
            .expect("validated title presentation memory must contain hClockResetTrigger")
            == 0x34
    }

    fn source_phase(&self) -> VisibleTitlePhase {
        if self.title_teardown.is_some() {
            return VisibleTitlePhase::Teardown;
        }
        let Some(scene) = self
            .presentation_machine
            .memory
            .get("wJumptableIndex")
            .copied()
        else {
            return VisibleTitlePhase::Unknown(u16::MAX);
        };
        if scene & 0x80 != 0
            && self
                .presentation_machine
                .memory
                .get("wTitleScreenSelectedOption")
                == Some(&0)
        {
            return VisibleTitlePhase::MainMenu;
        }
        match scene & 0x7f {
            0 => VisibleTitlePhase::Entrance,
            1 => VisibleTitlePhase::Timer,
            2 => VisibleTitlePhase::PressStart,
            3 => VisibleTitlePhase::FadeOut,
            value => VisibleTitlePhase::Unknown(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCreditsScreen {
    hall_of_fame: Option<VisibleHallOfFame>,
    program: VisibleCreditsProgram,
    allow_skip: bool,
    resume_game_timer_on_exit: bool,
    frame: u32,
    consumed_bytes: u16,
    awaiting_exit: bool,
    scene_index: u8,
    timer: u8,
    bg_map_mode: u8,
    bg_map_third: u8,
    music_start_delay_frames: u8,
    script_index: usize,
    jumptable_index: u8,
    lines: Vec<VisibleCreditsLine>,
    displayed_text_rows: BTreeMap<usize, VisibleCreditsTextRow>,
    border_frame_counter: Option<u8>,
    border_frame_top: Option<VisibleCreditsBorderFrame>,
    border_frame_bottom: Option<VisibleCreditsBorderFrame>,
    border_frame_pending: Option<VisibleCreditsBorderFrame>,
    border_frame_pending_blank: bool,
    border_mon_index: u8,
    ly_override: u8,
    show_the_end: bool,
    displayed_show_the_end: bool,
    script_complete: bool,
    exit_clear_frames_remaining: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCreditsProgram {
    ops: Vec<VisibleCreditsOp>,
    constant_indices: BTreeMap<String, usize>,
    strings: Vec<String>,
    string_tiles: Vec<Vec<Vec<u16>>>,
    skip_position_threshold: u16,
    end_music_target: String,
    end_music_fade_rate: u8,
    menu_state_value: u8,
    exit_clear_frames: u8,
    exit_clear_color: [u8; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleCreditsBorderFrame {
    mon_index: u8,
    frame_index: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCreditsLine {
    token: String,
    text: String,
    tiles: Vec<Vec<u16>>,
    line_index: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCreditsTextRow {
    token: String,
    tiles: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleDeleteSaveScreen {
    selected_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMysteryGiftScreen {
    message: String,
    awaiting_exchange: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
struct VisibleClockResetScreen {
    time_division: usize,
    phase: VisibleClockResetPhase,
    confirm_selection: usize,
    day: u8,
    hour: u8,
    minute: u8,
    password_digits: [u8; 5],
    password_cursor: usize,
    expected_password: Option<u16>,
    saved_state_hash: Option<u32>,
    continue_save_path: Option<PathBuf>,
    prompt_pages: Vec<String>,
    prompt_page: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleClockResetPhase {
    #[default]
    Confirm,
    Password,
    WrongPassword,
    Requested,
    TimeWarning,
    TimeConfirm,
    TimeResetDone,
    SetDay,
    SetHour,
    SetMinute,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleCreditsOp {
    String { token: String, line_index: u8 },
    Wait(u8),
    Wait2(u8),
    Scene(u8),
    Clear,
    Music,
    TheEnd,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleGenderSelection {
    designer: Option<player_creator::Designer>,
    definition: RuntimeGenderMenuDefinition,
    selected_index: usize,
    confirmed: bool,
    confirm_countdown: u8,
    fade_counter: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePlayerGender {
    Boy,
    Girl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActiveScriptCursor {
    origin_map_name: String,
    source_script: String,
    next_command_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MenuCursor {
    surface_id: String,
    option_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePokegearPhoneMenu {
    contact_id: String,
    can_delete: bool,
    cursor: usize,
    delete_confirmation: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingPhonePrompt {
    source_script: String,
    command_index: usize,
    contact_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PendingRememberPasswordPrompt {
    closing_frames: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingDayOfWeekPrompt {
    origin_map_name: String,
    source_script: String,
    command_index: usize,
    selected_day: u8,
    confirming: bool,
    yes_no_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingNameInput {
    label: String,
    value: String,
    max_length: usize,
    cursor_column: usize,
    cursor_row: usize,
    case: NameInputCase,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingMailInput {
    item_id: String,
    party_index: usize,
    value: String,
    cursor_column: usize,
    cursor_row: usize,
    case: NameInputCase,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMailRead {
    mail: crate::core::models::pokemon::MailData,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PendingStandardCapture {
    outcome: crate::core::battle::capture::CaptureOutcome,
    scripted_static_wild: Option<VisibleStaticWildOrigin>,
    default_name: String,
    prompt_for_nickname: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleBugContestReplacementPhase {
    AlreadyCaughtText,
    StatsPrompt,
    CaughtText,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleBugContestReplacement {
    previous: crate::core::models::Pokemon,
    candidate: crate::core::models::Pokemon,
    phase: VisibleBugContestReplacementPhase,
    scripted_static_wild: Option<VisibleStaticWildOrigin>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingGiftPokemonNickname {
    default_name: String,
    location: crate::core::models::CaptureStorageLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingEggHatchNickname {
    party_index: usize,
    default_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleFieldItemPhase {
    FoundText,
    FanfarePause { frames_remaining: u8 },
    SpecialSoundWait,
    AwaitingPrompt,
    PromptEachQueuedPage,
    PocketText,
    BagFullFoundText,
    BagFullText,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleFieldItemPresentation {
    ItemBall,
    HiddenItem { sound_id: Option<String> },
    FruitTree { sound_id: Option<String> },
    VerboseGrant { sound_id: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleFieldItemNotice {
    sound_trigger_text: String,
    pocket_text: String,
    presentation: VisibleFieldItemPresentation,
    phase: VisibleFieldItemPhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PendingScriptPartySelection {
    LinkTrade,
    BillsGrandfather,
    ReturnShuckie,
    CheckMagikarpLength,
    PhotoStudio,
    PokeSeer,
    NameRater,
    OlderHaircutBrother,
    YoungerHaircutBrother,
    DaisysGrooming,
    DayCareDeposit {
        caretaker: String,
    },
    MoveTutor {
        move_id: String,
        party_index: Option<usize>,
        reminder: bool,
    },
    MoveReminder {
        party_index: Option<usize>,
        moves: Vec<String>,
    },
    MoveDeletion {
        party_index: Option<usize>,
    },
    CheckPokeMail {
        origin_map_name: String,
        source_script: String,
        command_index: usize,
    },
    NpcTrade {
        origin_map_name: String,
        source_script: String,
        command_index: usize,
        trade_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingNpcTradeCommit {
    origin_map_name: String,
    source_script: String,
    command_index: usize,
    trade_id: String,
    party_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleNameChoice {
    nickname_pages: VecDeque<String>,
    options: Vec<String>,
    selected: usize,
    player_menu: Option<VisiblePlayerNameMenuDefinition>,
    player_phase: Option<VisiblePlayerNameChoicePhase>,
    motion_step: u8,
    motion_frames_remaining: u8,
    pending_player_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePlayerNameChoicePhase {
    SlideRight,
    Menu,
    SlideLeft,
    CustomFadeOut,
    CustomBgMapWait,
    CustomFadeIn,
}

/// The keyboard borrows input from exactly one screen. Keep the entire draft
/// here so backing out also restores its cursor, base and undo history.
enum PlayerNameReturn {
    Menu(VisiblePlayerNameMenuDefinition),
    Creator(VisibleGenderSelection),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePlayerNameMenuDefinition {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
    title: String,
    title_indent: usize,
    motion_steps: u8,
    motion_frames_per_step: u8,
    custom_fade_out_frames: u8,
    custom_fade_out_steps: u8,
    custom_fade_out_frames_per_step: u8,
    custom_bg_map_wait_frames: u8,
    custom_fade_in_frames: u8,
    custom_fade_in_steps: u8,
    custom_fade_in_frames_per_step: u8,
    custom_player_x: usize,
    custom_player_y: usize,
    custom_player_width: usize,
    custom_player_height: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum NameInputCase {
    Upper,
    Lower,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SpecialBoundaryDisplay {
    label: String,
    details: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleWaitPlaySfxCompletion {
    FieldNotice(String),
    FieldItemPocketText,
    VerboseItemPrompt,
    SpecialBoundary(SpecialBoundaryDisplay),
    FlashFieldMove,
    WhirlpoolFieldMove,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleUnownPuzzle {
    puzzle_id: String,
    layout: [[u8; 6]; 6],
    holding_piece: Option<u8>,
    cursor_x: usize,
    cursor_y: usize,
    solved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleUnownPrinter {
    selected: u8,
    letters: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBuenaPassword {
    cursor: MenuCursor,
    category_type: String,
    options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBattleTowerChallengeMenu {
    cursor: MenuCursor,
    english: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBattleTowerRoomMenu {
    cursor: MenuCursor,
    level_groups: Vec<u8>,
    phase: VisibleBattleTowerRoomMenuPhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleBattleTowerRoomMenuPhase {
    PickLevel,
    ConfirmCancel { yes_no_index: usize },
    Rejection { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleSlotMachine {
    phase: VisibleSlotMachinePhase,
    animation: VisibleSlotMachineAnimation,
    yes_no_index: usize,
    bet: u8,
    coins: u16,
    payout: u16,
    offsets: [usize; 3],
    spin_ticks: [u8; 3],
    spinning: [bool; 3],
    next_reel: u8,
    actor: Option<VisibleSlotActor>,
    secondary_actor: Option<VisibleSlotActor>,
    background_y_offset: i8,
    windows: [[String; 3]; 3],
    message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotMachinePhase {
    Betting,
    Spinning,
    Result,
    PlayAgain,
    RanOut,
    Quitting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotMachineAnimation {
    None,
    Spinning {
        start_delay: u8,
        requested_stop: bool,
    },
    Stopping {
        reel: u8,
        mode: VisibleSlotStopMode,
        target: usize,
        pause: u16,
        steps: u16,
        minimum_steps: u16,
        terminal_delay: u8,
    },
    SpecialPrepare {
        mode: VisibleSlotStopMode,
        target: usize,
        start_offset: usize,
        count: u8,
    },
    SpecialWait {
        mode: VisibleSlotStopMode,
        target: usize,
        count: u8,
        frames_remaining: u8,
    },
    SlowAdvance {
        target: usize,
        steps_remaining: u8,
        frames_until_step: u8,
    },
    Golem {
        target: usize,
        remaining: u8,
        phase: VisibleSlotGolemPhase,
        phase_frame: u8,
    },
    Chansey {
        target: usize,
        remaining_eggs: u8,
        phase: VisibleSlotChanseyPhase,
        phase_frame: u8,
    },
    FlashResult {
        frames_remaining: u8,
    },
    QuitWaitBefore,
    QuitWaitAfter,
    RanOutDelay {
        frames_remaining: u8,
    },
    WaitStart {
        payout: u16,
        result_sound: Option<&'static str>,
    },
    WaitResult {
        payout: u16,
    },
    Payout {
        remaining: u16,
        frames_until_coin: u8,
        delay_counter: u16,
    },
    AwaitResult,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotStopMode {
    Normal,
    SkipToSeven,
    Slow,
    Golem,
    Chansey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotGolemPhase {
    Init,
    Fall,
    Roll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotChanseyPhase {
    Walk,
    PrepareEgg,
    Egg,
    DropReel,
    CheckMatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleSlotActor {
    Golem {
        x: i16,
        y_offset: i16,
        frame: u8,
        frame_tick: u8,
        flip_x: bool,
        flip_y: bool,
    },
    Chansey {
        x: i16,
        frame: u8,
        frame_tick: u8,
        finishing: bool,
    },
    Egg {
        x: i16,
        y_offset: i16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleCardFlipPhase {
    AskPlay,
    ChooseCard,
    PlaceBet,
    Result,
    PlayAgain,
    Shuffled,
    NotEnoughCoins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleCardFlipAnimation {
    None,
    WaitStake,
    Deal {
        frame: u8,
    },
    Cycle {
        frames_until_toggle: u8,
    },
    SelectFlash {
        frame: u8,
    },
    WaitBeforeReveal,
    WaitReveal,
    Turn {
        frame: u8,
    },
    WaitResult {
        payout: u16,
    },
    Payout {
        remaining: u16,
        frames_until_coin: u8,
    },
    AwaitResult,
    QuitWaitBefore,
    QuitWaitAfter,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCardFlip {
    phase: VisibleCardFlipPhase,
    animation: VisibleCardFlipAnimation,
    yes_no_index: usize,
    which_card: usize,
    bet_x: usize,
    bet_y: usize,
    round: usize,
    face_card: Option<(String, u8)>,
    coins: u16,
    payout: u16,
    deck: Vec<String>,
    revealed: Vec<bool>,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleOverworldEmote {
    emote: String,
    object: String,
    frames_remaining: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCutAnimation {
    target_tile: TilePosition,
    facing: Direction,
    variant: String,
    frame: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleHeadbuttAnimation {
    target_tile: TilePosition,
    facing: Direction,
    frame: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleFlashAnimation {
    frame: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleWaterfallAnimation {
    from_tile: TilePosition,
    to_tile: TilePosition,
    steps: u16,
    frame: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleFlyAnimationPhase {
    From,
    To,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleFlyAnimation {
    phase: VisibleFlyAnimationPhase,
    frame: u8,
    actor_party_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleHealMachine {
    kind: u8,
    party_count: u8,
    frame: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleMagnetTrain {
    direction: i16,
    hold_position: i16,
    final_position: i16,
    position: i16,
    offset: i16,
    player_x: i16,
    player_sprite_visible: bool,
    player_sprite_frame: u8,
    player_sprite_duration: u8,
    wait_counter: u16,
    phase: u8,
    arrival_sfx_played: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleBattleTransition {
    frame: u16,
    stronger_enemy: bool,
    cave_environment: bool,
    trainer_battle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleCaptureAnimation {
    trigger_message: String,
    ball_id: String,
    animation_shakes: u8,
    blocked: bool,
    caught: bool,
    started: bool,
    complete: bool,
    sprites_cleared: bool,
    frame: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMoveAnimation {
    trigger_message: String,
    move_id: String,
    animation_label: String,
    player_move: bool,
    started: bool,
    waiting_for_hp: bool,
    frame: u16,
    total_frames: u16,
    sound_events: Vec<(u16, VisibleMoveSound)>,
    next_sound_event: usize,
    cry_events: Vec<(u16, u8)>,
    next_cry_event: usize,
    object_events: Vec<VisibleMoveObjectEvent>,
    bg_events: Vec<VisibleMoveBgEvent>,
    actor_species_override: Option<String>,
    actor_shiny_override: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMoveObjectEvent {
    frame: u16,
    command: VisibleMoveObjectCommand,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisibleMoveObjectCommand {
    Spawn {
        object_id: String,
        x: i16,
        y: i16,
        param: u8,
    },
    Clear,
    Increment {
        index: u8,
    },
    Set {
        index: u8,
        value: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleMoveBgEvent {
    frame: u16,
    effect_id: String,
    duration: u16,
    target: String,
    param: u8,
    incremented: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisibleBattlerArtOverride {
    Unchanged,
    Pokemon,
    Transform,
    Substitute,
    Minimize,
    Falling(u16),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleSendOutAnimation {
    side: crate::core::battle::turn::BattleSide,
    frame: u8,
    shiny: bool,
}

impl VisibleSendOutAnimation {
    const NORMAL_FRAMES: u8 = 36;
    const SHINY_FRAMES: u8 = 64;

    fn total_frames(&self) -> u8 {
        Self::NORMAL_FRAMES + if self.shiny { Self::SHINY_FRAMES } else { 0 }
    }

    fn battler_scale(&self) -> f32 {
        if self.frame < 4 { 0.0 } else { 1.0 }
    }

    fn battler_clip_tiles(&self) -> Option<u8> {
        if self.frame < 4 {
            return None;
        }
        match (self.side, self.frame - 4) {
            (crate::core::battle::turn::BattleSide::Player, 0) => Some(2),
            (crate::core::battle::turn::BattleSide::Player, 1) => Some(4),
            (crate::core::battle::turn::BattleSide::Enemy, 0) => Some(3),
            (crate::core::battle::turn::BattleSide::Enemy, 1) => Some(5),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleTrainerExitAnimation {
    side: crate::core::battle::turn::BattleSide,
    frame: u8,
    send_out_after: bool,
}

impl VisibleTrainerExitAnimation {
    fn total_frames(&self) -> u8 {
        match self.side {
            crate::core::battle::turn::BattleSide::Player => 27,
            crate::core::battle::turn::BattleSide::Enemy => 24,
        }
    }

    fn x_offset(&self) -> f32 {
        let steps = self.frame / 3 + 1;
        let pixels = f32::from(steps) * TILE_SIZE;
        match self.side {
            crate::core::battle::turn::BattleSide::Player => -pixels,
            crate::core::battle::turn::BattleSide::Enemy => pixels,
        }
    }
}

impl VisibleCaptureAnimation {
    // Capture starts at command tick zero. Loading anim_wait N yields once,
    // then each of its N timer ticks yields again, including decrement to zero.
    // These are script waits only; item/text/audio wrapper delays are unchanged.
    const fn wait_ticks(delay: u16) -> u16 {
        delay + 1
    }

    fn object_events(&self) -> Vec<VisibleMoveObjectEvent> {
        use VisibleMoveObjectCommand::{Increment, Set, Spawn};
        let master = self.ball_id.eq_ignore_ascii_case("MASTER_BALL");
        let mut events = vec![VisibleMoveObjectEvent {
            frame: 0,
            command: Spawn {
                object_id: if self.blocked {
                    "BATTLE_ANIM_OBJ_POKE_BALL_BLOCKED"
                } else {
                    "BATTLE_ANIM_OBJ_POKE_BALL"
                }
                .into(),
                x: if self.blocked || master { 64 } else { 68 },
                y: 92,
                param: if self.blocked || master { 0x20 } else { 0x40 },
            },
        }];
        let mut push = |frame, command| events.push(VisibleMoveObjectEvent { frame, command });
        if self.blocked {
            push(
                self.blocked_hit_frame(),
                Spawn {
                    object_id: "BATTLE_ANIM_OBJ_HIT_YFIX".into(),
                    x: 112,
                    y: 40,
                    param: 0,
                },
            );
            return events;
        }
        // Keep the retained lower half and the opening lid as separate
        // objects. The shared object machine owns motion and framesets.
        push(
            self.opening_lid_frame(),
            Spawn {
                object_id: "BATTLE_ANIM_OBJ_POKE_BALL".into(),
                x: 136,
                y: 65,
                param: 0,
            },
        );
        push(self.opening_lid_frame(), Set { index: 2, value: 7 });
        push(
            self.initial_poof_frame(),
            Spawn {
                object_id: "BATTLE_ANIM_OBJ_BALL_POOF".into(),
                x: 136,
                y: 64,
                param: 0x10,
            },
        );
        if let Some(frame) = self.master_ball_special_frame() {
            for index in 0..8 {
                push(
                    frame,
                    Spawn {
                        object_id: "BATTLE_ANIM_OBJ_MASTER_BALL_SPARKLE".into(),
                        x: 136,
                        y: 56,
                        param: 0x30 + index,
                    },
                );
            }
        }
        push(self.lid_increment_frame(), Increment { index: 2 });
        push(self.change_dex_sound_frame(), Increment { index: 1 });
        for check in 0..self.visible_wobbles() {
            push(self.shake_check_frame(check), Increment { index: 1 });
        }
        if !self.caught {
            let frame = self.break_free_frame();
            push(
                frame,
                Set {
                    index: 1,
                    value: 11,
                },
            );
            push(
                frame,
                Spawn {
                    object_id: "BATTLE_ANIM_OBJ_BALL_POOF".into(),
                    x: 136,
                    y: 64,
                    param: 0x10,
                },
            );
        }
        events.sort_by_key(|event| event.frame);
        events
    }

    fn throw_active(&self) -> bool {
        self.started && !self.complete
    }

    #[cfg(test)]
    fn ball_visible(&self) -> bool {
        self.throw_active() || (self.complete && self.caught && !self.sprites_cleared)
    }

    fn retained_objects_visible(&self) -> bool {
        self.throw_active() || (self.complete && !self.sprites_cleared)
    }

    fn blocked_hit_frame(&self) -> u16 {
        Self::wait_ticks(20)
    }

    fn opening_lid_frame(&self) -> u16 {
        Self::wait_ticks(36)
    }

    fn initial_poof_frame(&self) -> u16 {
        self.opening_lid_frame() + Self::wait_ticks(16)
    }

    fn master_ball_special_frame(&self) -> Option<u16> {
        self.ball_id
            .eq_ignore_ascii_case("MASTER_BALL")
            .then(|| self.initial_poof_frame() + Self::wait_ticks(24))
    }

    fn shake_entry_frame(&self) -> u16 {
        // Master branches directly from the poof into its sparkle waits;
        // the ordinary post-poof wait does not run on that branch.
        match self.master_ball_special_frame() {
            Some(sparkles) => sparkles + Self::wait_ticks(64),
            None => self.initial_poof_frame() + Self::wait_ticks(16),
        }
    }

    fn lid_increment_frame(&self) -> u16 {
        self.shake_entry_frame() + Self::wait_ticks(8)
    }

    fn change_dex_sound_frame(&self) -> u16 {
        self.lid_increment_frame() + Self::wait_ticks(16)
    }

    fn bounce_sound_frame(&self) -> u16 {
        self.change_dex_sound_frame() + Self::wait_ticks(32)
    }

    fn shake_setup_frame(&self) -> u16 {
        self.bounce_sound_frame() + 3 * Self::wait_ticks(32) + Self::wait_ticks(8)
    }

    fn first_shake_check_frame(&self) -> u16 {
        self.shake_setup_frame() + Self::wait_ticks(48)
    }

    fn shake_check_frame(&self, check: u8) -> u16 {
        self.first_shake_check_frame() + Self::wait_ticks(48) * u16::from(check)
    }

    fn visible_wobbles(&self) -> u8 {
        if self.caught {
            self.animation_shakes.saturating_sub(1)
        } else {
            self.animation_shakes
        }
    }

    fn break_free_frame(&self) -> u16 {
        self.shake_check_frame(self.animation_shakes)
    }

    fn expansion_start_frame(&self) -> u16 {
        self.break_free_frame() + Self::wait_ticks(2)
    }

    fn return_frame(&self) -> u16 {
        if self.blocked {
            self.blocked_hit_frame() + Self::wait_ticks(32)
        } else if self.caught {
            self.shake_check_frame(self.animation_shakes.max(1) - 1)
        } else {
            self.expansion_start_frame() + Self::wait_ticks(32)
        }
    }

    fn total_frames(&self) -> u16 {
        // anim_ret still processes BG/OAM for this tick. Completion is the
        // exclusive next boundary, where the existing result handoff runs.
        self.return_frame() + 1
    }

    fn object_frame(&self) -> u16 {
        // Retained capture extraction must not run a callback after anim_ret.
        // The kept OAM's source palette reset remains a separate concern.
        self.frame.min(self.return_frame())
    }

    fn sound_at_frame(&self, frame: u16) -> Option<&'static str> {
        if self.blocked {
            return None;
        }
        if self.master_ball_special_frame() == Some(frame) {
            Some("SFX_MASTER_BALL")
        } else if frame == self.initial_poof_frame() {
            Some("SFX_BALL_POOF")
        } else if frame == self.change_dex_sound_frame() {
            Some("SFX_CHANGE_DEX_MODE")
        } else if frame == self.bounce_sound_frame() {
            Some("SFX_BALL_BOUNCE")
        } else if frame >= self.first_shake_check_frame()
            && (frame - self.first_shake_check_frame()) % Self::wait_ticks(48) == 0
        {
            let check = (frame - self.first_shake_check_frame()) / Self::wait_ticks(48);
            if check < u16::from(self.visible_wobbles()) {
                Some("SFX_BALL_WOBBLE")
            } else if !self.caught && check == u16::from(self.animation_shakes) {
                Some("SFX_BALL_POOF")
            } else {
                None
            }
        } else {
            None
        }
    }

    fn enemy_hidden_frame(&self) -> u16 {
        self.shake_entry_frame() + 12
    }

    fn enemy_hidden(&self) -> bool {
        if (!self.started && !self.complete)
            || self.blocked
            || self.frame < self.enemy_hidden_frame()
        {
            return false;
        }
        self.caught || self.frame < self.expansion_start_frame()
    }

    fn enemy_clip_tiles(&self) -> Option<u8> {
        let shake_entry = self.shake_entry_frame();
        if (!self.started && !self.complete) || self.blocked || self.frame < shake_entry {
            return None;
        }
        if self.frame < self.enemy_hidden_frame() {
            return match (self.frame - shake_entry) / 4 {
                0 => Some(7),
                1 => Some(5),
                _ => Some(3),
            };
        }
        if self.caught || self.frame < self.expansion_start_frame() {
            return None;
        }
        match (self.frame - self.expansion_start_frame()) / 4 {
            0 => Some(3),
            1 => Some(5),
            2 => Some(7),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingTrainerSight {
    interaction: crate::core::world::session::OverworldInteraction,
    object_id: String,
    direction: Direction,
    steps_remaining: u16,
    frames_until_step: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PendingTrainerIntro {
    origin_map_name: String,
    source_script: String,
    command_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleEarthquake {
    intensity: u16,
    frames_remaining: u16,
    shake_frames_remaining: u16,
}

impl VisibleEarthquake {
    fn from_script(parameter: u16, shake_frames: u16, sleep_frames: u16) -> Self {
        Self {
            intensity: 1_u16 << ((parameter >> 6) & 0x3),
            frames_remaining: shake_frames + sleep_frames,
            shake_frames_remaining: shake_frames,
        }
    }

    fn screen_shake(parameter: u16) -> Self {
        let frames = crate::core::timing::wrapping_byte_counter_ticks((parameter & 0x3f) as u8);
        Self {
            intensity: 1_u16 << ((parameter >> 6) & 0x3),
            frames_remaining: frames,
            shake_frames_remaining: frames,
        }
    }

    fn advance(&mut self, frames: u32) {
        self.frames_remaining = visible_effect_frames_after_ticks(self.frames_remaining, frames);
        self.shake_frames_remaining =
            visible_effect_frames_after_ticks(self.shake_frames_remaining, frames);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct VisibleLedgeJump {
    from: TilePosition,
    to: TilePosition,
    frame: u8,
    // Last continuous foot position relative to the departure tile in
    // playfield pixels. A grid step always starts at the center.
    departure: Vec2,
}

impl VisibleLedgeJump {
    fn progress(self, subframe: f32) -> f32 {
        (f32::from(self.frame) + subframe.clamp(0., 1.)) / 16.
    }

    /// Correction from the LCD's integer-tick position to the modeled
    /// foot. Both paths meet at the exact same landing.
    fn ground_offset(self, subframe: f32) -> Vec2 {
        let span = Vec2::new(f32::from(self.to.x - self.from.x), f32::from(self.from.y - self.to.y))
            * (TILE_SIZE * f32::from(RENDER_TILES_PER_RUNTIME_TILE));
        let p = self.progress(subframe);
        self.departure * (1. - p) + span * (p - self.progress(0.))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleGrassRustle {
    tile: TilePosition,
    frames_remaining: u8,
    age: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleStrengthBoulderDust {
    object_id: String,
    direction: Direction,
    frames_remaining: u8,
    age: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleBattleHpTween {
    player_hp: u16,
    player_target_hp: u16,
    player_max_hp: u16,
    player_pixels: u16,
    player_target_pixels: u16,
    player_frames_until_step: u8,
    enemy_pixels: u16,
    enemy_target_pixels: u16,
    enemy_frames_until_step: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBattleExpTween {
    trigger_message: String,
    started: bool,
    pixels: u16,
    level: u8,
    target_pixels: u16,
    remaining_targets: VecDeque<u16>,
    frames_until_step: u8,
    steps_in_segment: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleEvolutionCancellation {
    party_index: usize,
    trigger_message: String,
    evolved_message: String,
    pending_move_messages: Vec<String>,
    report: EvolutionReport,
    accepted: bool,
}

#[derive(Component)]
struct MainCameraMarker;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PokegearPage {
    Clock,
    Map,
    Phone,
    Radio,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePokegearPhoneCall {
    contact_id: String,
    phase: VisiblePokegearPhoneCallPhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePokegearPhoneCallPhase {
    NoServicePrompt,
    Ringing { rings_started: u8 },
    Calling,
    FinishDelay { frames_remaining: u8 },
    AwaitHangup,
    HangingUp { frames_remaining: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleIncomingPhoneSequence {
    RingTwice {
        frames_remaining: u16,
        second_ring_started: bool,
    },
    HangUp {
        frames_remaining: u16,
    },
}

const VISIBLE_POKEGEAR_RADIO_STATIONS: [(u8, &str); 9] = [
    (16, "PKMNTalkAndPokedexShow"),
    (28, "PokemonMusic"),
    (32, "LuckyChannel"),
    (40, "BuenasPassword"),
    (52, "RuinsOfAlphRadio"),
    (64, "PlacesAndPeople"),
    (72, "LetsAllSing"),
    (78, "PokeFluteRadio"),
    (80, "EvolutionRadio"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartMenuOption {
    Journal,
    Outings,
    Personalization,
    Pokedex,
    Pokemon,
    Pack,
    Pokegear,
    TrainerCard,
    Save,
    QuitContest,
    Options,
    Controls,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisiblePcHubAction {
    BillsPc,
    PlayerPc,
    OakPc,
    HallOfFame,
    TurnOff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisibleBillPcAction {
    Withdraw,
    Deposit,
    ChangeBox,
    MoveWithoutMail,
    SeeYa,
}

const VISIBLE_BILL_PC_ACTIONS: [VisibleBillPcAction; 5] = [
    VisibleBillPcAction::Withdraw,
    VisibleBillPcAction::Deposit,
    VisibleBillPcAction::ChangeBox,
    VisibleBillPcAction::MoveWithoutMail,
    VisibleBillPcAction::SeeYa,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisiblePlayerPcAction {
    WithdrawItem,
    DepositItem,
    TossItem,
    MailBox,
    Decoration,
    LogOff,
    TurnOff,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VisiblePcConfirmation {
    LinkTrade,
    OakRating,
    TossItem {
        item_id: String,
        stack_index: usize,
        quantity: u16,
    },
    PutMailInPack(usize),
    NpcTrade(PendingScriptPartySelection),
    NpcTradeExchange(PendingNpcTradeCommit),
    ScriptPartyIntro(PendingScriptPartySelection),
    NameRaterRename,
    MoveDeletion {
        party_index: usize,
        move_index: usize,
    },
    MoveTutorForget {
        move_id: String,
        party_index: usize,
        reminder: bool,
    },
    MoveTutorStop {
        move_id: String,
        party_index: usize,
        reminder: bool,
    },
    BuenaPrize {
        item_id: String,
    },
    DayCareWithdraw {
        caretaker: String,
        confirm_withdrawal: bool,
    },
    DayCareEggPickup,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisiblePcItemQuantity {
    action: VisiblePlayerPcAction,
    item_id: String,
    stack_index: usize,
    quantity: u16,
    maximum: u16,
}

const VISIBLE_PLAYER_PC_ACTIONS: [VisiblePlayerPcAction; 5] = [
    VisiblePlayerPcAction::WithdrawItem,
    VisiblePlayerPcAction::DepositItem,
    VisiblePlayerPcAction::TossItem,
    VisiblePlayerPcAction::MailBox,
    VisiblePlayerPcAction::LogOff,
];

const VISIBLE_PLAYERS_HOUSE_PC_ACTIONS: [VisiblePlayerPcAction; 6] = [
    VisiblePlayerPcAction::WithdrawItem,
    VisiblePlayerPcAction::DepositItem,
    VisiblePlayerPcAction::TossItem,
    VisiblePlayerPcAction::MailBox,
    VisiblePlayerPcAction::Decoration,
    VisiblePlayerPcAction::TurnOff,
];

const VISIBLE_MAILBOX_ACTIONS: [&str; 4] = ["READ MAIL", "PUT IN PACK", "ATTACH MAIL", "CANCEL"];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum FieldPackPocket {
    Items,
    Balls,
    KeyItems,
    TmHm,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum FieldPackAction {
    Use,
    Info,
    Calendar,
    Give,
    Toss,
    Select,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum FieldPackTargetMode {
    PartyPokemon,
    PartyMove,
    TmHmPokemon,
    HeldItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum BattlePackTargetMode {
    PartyPokemon,
    PartyMove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisibleBattleAction {
    Fight,
    Pokemon,
    Pack,
    Run,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptionsMenuItem {
    TextSpeed,
    BattleScene,
    BattleStyle,
    Sound,
    Print,
    MenuAccount,
    Frame,
    #[cfg(all(feature = "standalone", not(target_arch = "wasm32")))]
    Desktop,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartyAction {
    Summary,
    Switch,
    Move,
    Item,
    Cancel,
    FieldMove(PartyFieldMove),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PartyFieldMove {
    Surf,
    Cut,
    Fly,
    Strength,
    Flash,
    Waterfall,
    Dig,
    Teleport,
    Headbutt,
    Whirlpool,
    RockSmash,
    SweetScent,
    Softboiled,
    MilkDrink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BevyAudioCommand {
    battle_sound: Option<BattleSoundPlayback>,
    cry_parameters: Option<crystal_audio::pcm::CrySynthesisParameters>,
    audio_id: String,
    kind: ModpackAudioKind,
    mode: ModpackAudioPlaybackMode,
    looped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct BevyAudioCacheKey {
    cry_parameters: Option<crystal_audio::pcm::CrySynthesisParameters>,
    audio_id: String,
    kind: &'static str,
    mode: &'static str,
    looped: bool,
}

use crystal_audio::pcm::DecodedPcmAudio as CachedPcmAudio;

impl BevyAudioCacheKey {
    fn from_command(command: &BevyAudioCommand) -> Self {
        Self {
            cry_parameters: command.cry_parameters,
            audio_id: command.audio_id.clone(),
            kind: match command.kind {
                ModpackAudioKind::Music => "music",
                ModpackAudioKind::SoundEffect => "sound_effect",
                ModpackAudioKind::Cry => "cry",
            },
            mode: match command.mode {
                ModpackAudioPlaybackMode::RawPcm => "raw_pcm",
            },
            looped: command.looped,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BevyAudioAction {
    StopMusic { audio_id: String },
    Play(BevyAudioCommand),
    FadeMusic { audio_id: String, fade_frames: u16 },
    WaitForSoundEffect,
}

fn enqueue_bevy_audio_command(queue: &mut Vec<BevyAudioCommand>, command: BevyAudioCommand) {
    queue.push(command);
}

fn clear_pending_music_commands(queue: &mut Vec<BevyAudioCommand>) {
    queue.retain(|pending| !matches!(pending.kind, ModpackAudioKind::Music));
}

fn source_ordered_pending_audio(
    pending: Vec<BevyAudioCommand>,
    active_transient_kind: Option<ModpackAudioKind>,
    current_sfx_priority: u8,
    sfx_priorities: &BTreeMap<String, u8>,
) -> Result<Vec<BevyAudioCommand>> {
    // A page advance and the first animation tick can share an update. Both
    // backends have one transient voice, so even a click queued *after* the
    // cast would immediately silence it. Keep scripted uses of the same IDs.
    let battle_cue_due = pending.iter().any(|command| command.battle_sound.is_some());
    let mut accepted = Vec::with_capacity(pending.len());
    let mut transient_active = active_transient_kind.is_some();
    let mut sfx_priority_register = current_sfx_priority;
    for command in pending {
        match command.kind {
            ModpackAudioKind::Music if command.audio_id == "MUSIC_NONE" => anyhow::bail!(
                "MUSIC_NONE reached the playback queue instead of the _InitSound reset boundary"
            ),
            ModpackAudioKind::Music => accepted.push(command),
            ModpackAudioKind::Cry => {
                transient_active = true;
                accepted.push(command);
            }
            ModpackAudioKind::SoundEffect => {
                if battle_cue_due
                    && command.battle_sound.is_none()
                    && matches!(command.audio_id.as_str(), "SFX_READ_TEXT_2" | "SFX_MENU")
                {
                    continue;
                }
                let priority = sfx_priorities
                    .get(&command.audio_id)
                    .copied()
                    .with_context(|| {
                        format!(
                            "queued sound effect {} has no ASM priority byte",
                            command.audio_id
                        )
                    })?;
                // anim_sound owns its frame. A previous click must yield to
                // the cast, and a long cast must yield to the impact. Keep
                // the actual pack priority for subsequent ordinary effects.
                if command.battle_sound.is_some()
                    || !transient_active
                    || priority <= sfx_priority_register
                {
                    transient_active = true;
                    sfx_priority_register = priority;
                    accepted.push(command);
                }
            }
        }
    }
    Ok(accepted)
}

#[derive(Resource)]
struct RuntimeTickTimer {
    step_seconds: f64,
    accumulated_seconds: f64,
    finished_vblanks: u32,
    finished_ticks: u32,
    presentation_ticks: u32,
    activity_delta: std::time::Duration,
    activity_phase: u64,
    field_game_phase: u64,
    field_game_ticks: u32,
}

impl RuntimeTickTimer {
    fn new(step_seconds: f64) -> Self {
        Self {
            step_seconds,
            accumulated_seconds: 0.0,
            finished_vblanks: 0,
            finished_ticks: 0,
            presentation_ticks: 0,
            activity_delta: std::time::Duration::ZERO,
            activity_phase: 0,
            field_game_phase: 0,
            field_game_ticks: 0,
        }
    }

    fn tick(&mut self, delta_seconds: f64) {
        if self.step_seconds <= 0.0 {
            self.finished_vblanks = self.finished_vblanks.saturating_add(1);
            self.finished_ticks = self.finished_ticks.saturating_add(1);
            return;
        }
        self.accumulated_seconds += delta_seconds.max(0.0);
        let ticks = (self.accumulated_seconds / self.step_seconds).floor() as u32;
        if ticks > 0 {
            // GameTimer runs on every elapsed VBlank. Gameplay/input catch-up
            // remains deliberately bounded so a host stall cannot fast-
            // forward movement or consume buffered joypad commands.
            self.finished_vblanks = self.finished_vblanks.saturating_add(ticks);
            self.finished_ticks = self
                .finished_ticks
                .saturating_add(ticks.min(MAX_RUNTIME_CATCH_UP_TICKS));
            self.accumulated_seconds -= self.step_seconds * f64::from(ticks);
        }
    }

    fn take_ticks(&mut self) -> u32 {
        std::mem::take(&mut self.finished_ticks)
    }

    fn take_vblanks(&mut self) -> u32 {
        std::mem::take(&mut self.finished_vblanks)
    }

    fn has_tick(&self) -> bool {
        self.finished_ticks > 0
    }

    fn presentation_subframe(&self) -> f32 {
        if self.step_seconds <= 0.0 {
            return 0.0;
        }
        (self.accumulated_seconds / self.step_seconds).clamp(0.0, 1.0) as f32
    }

    fn stage_presentation_ticks(&mut self, ticks: u32) {
        // This is a same-update handoff from the authoritative frame system
        // to the modal/hotkey system. Overwrite instead of accumulating so a
        // presentation early return can never queue input work for a later
        // host update.
        self.presentation_ticks = ticks;
    }

    fn take_presentation_ticks(&mut self) -> u32 {
        std::mem::take(&mut self.presentation_ticks)
    }

    /// Use wall time rather than the RPG's speed control. Never simulate a
    /// hidden tab's backlog or consume a whole reaction window in one update.
    fn stage_activity_time(&mut self, wall: std::time::Duration, field_rate: u64) {
        self.activity_delta = wall;
        if field_rate == 0 {
            self.field_game_phase = 0;
            self.field_game_ticks = 0;
        } else {
            let steps = Self::wall_steps(&mut self.field_game_phase, self.activity_delta, field_rate);
            self.field_game_ticks = (self.field_game_ticks + steps).min(3);
        }
    }

    fn wall_steps(phase: &mut u64, dt: std::time::Duration, hz: u64) -> u32 {
        if dt > std::time::Duration::from_millis(100) {
            *phase = 0;
            return u32::from(dt < std::time::Duration::from_millis(250));
        }
        *phase += dt.as_nanos().min(67_000_000) as u64 * hz;
        let ticks = *phase / 1_000_000_000;
        *phase %= 1_000_000_000;
        ticks as u32
    }

    fn outing_steps(&mut self) -> usize {
        Self::wall_steps(&mut self.activity_phase, self.activity_delta, 60) as usize
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
enum NativeRtcSource {
    Server,
    SystemLocal,
    Fixed(RuntimeRtcSample),
}

impl NativeRtcSource {
    fn system_local() -> Self {
        Self::SystemLocal
    }

    #[cfg(any(test, feature = "location-tester"))]
    fn fixed(sample: RuntimeRtcSample) -> Self {
        Self::Fixed(sample)
    }

    fn try_sample(self) -> Option<RuntimeRtcSample> {
        if self != Self::Server {
            return Some(self.sample());
        }
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::{JsCast, JsValue};
            let function = js_sys::Reflect::get(
                &js_sys::global(),
                &JsValue::from_str("__crystalServerClock"),
            )
            .ok()?
            .dyn_into::<js_sys::Function>()
            .ok()?;
            let millis = function.call0(&JsValue::NULL).ok()?.as_f64()?;
            if !millis.is_finite() {
                return None;
            }
            let now = js_sys::Date::new(&JsValue::from_f64(millis));
            Some(RuntimeRtcSample {
                date: GameDate::new(
                    now.get_utc_full_year() as i32,
                    (now.get_utc_month() + 1) as u8,
                    now.get_utc_date() as u8,
                ),
                hour: now.get_utc_hours() as u8,
                minute: now.get_utc_minutes() as u8,
                second: now.get_utc_seconds() as u8,
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            None
        }
    }

    fn sample(self) -> RuntimeRtcSample {
        match self {
            Self::Server => panic!("server clock must be sampled through try_sample"),
            Self::SystemLocal => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let now = ChronoLocal::now();
                    RuntimeRtcSample {
                        date: GameDate::new(now.year(), now.month() as u8, now.day() as u8),
                        hour: now.hour() as u8,
                        minute: now.minute() as u8,
                        second: now.second() as u8,
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let now = js_sys::Date::new_0();
                    RuntimeRtcSample {
                        date: GameDate::new(
                            now.get_full_year() as i32,
                            (now.get_month() + 1) as u8,
                            now.get_date() as u8,
                        ),
                        hour: now.get_hours() as u8,
                        minute: now.get_minutes() as u8,
                        second: now.get_seconds() as u8,
                    }
                }
            }
            Self::Fixed(sample) => sample,
        }
    }
}

fn requires_native_server_clock(server_clock: bool, minnesota: bool) -> bool {
    server_clock && !minnesota
}

// An explicitly configured location-test clock is deterministic even when the
// external pack is the hosted browser variant. Other hosted games still
// require their synchronized server clock rather than falling back to local time.
fn select_native_rtc_source(
    requires_server: bool,
    configured: NativeRtcSource,
) -> Result<NativeRtcSource> {
    #[cfg(any(test, feature = "location-tester"))]
    if matches!(configured, NativeRtcSource::Fixed(_)) {
        return Ok(configured);
    }
    if requires_server {
        anyhow::ensure!(
            NativeRtcSource::Server.try_sample().is_some(),
            "real-time clock modpack requires a synchronized hosted server clock"
        );
        Ok(NativeRtcSource::Server)
    } else {
        Ok(configured)
    }
}

fn required_native_rtc_sample(runtime_shell: &BevyRuntimeShell) -> Result<RuntimeRtcSample> {
    runtime_shell
        .latest_rtc_sample
        .context("native RTC sample is required before changing the in-game clock")
}

#[derive(Resource)]
struct VisibleSequenceTickClock {
    accumulated_seconds: f32,
    step_seconds: f32,
}

impl VisibleSequenceTickClock {
    fn realtime() -> Self {
        Self {
            accumulated_seconds: 0.0,
            step_seconds: GAME_TICK_SECONDS,
        }
    }

    fn deterministic_test() -> Self {
        Self {
            accumulated_seconds: 0.0,
            step_seconds: 0.0,
        }
    }

    fn consume_frames(&mut self, delta_seconds: f32) -> usize {
        if self.step_seconds <= 0.0 {
            return 1;
        }
        self.accumulated_seconds += delta_seconds.max(0.0);
        let frames = (self.accumulated_seconds / self.step_seconds).floor() as usize;
        if frames == 0 {
            return 0;
        }
        // Visible title/Oak/credits animation is presentation, not a replay
        // catch-up loop. Keep a small bounded catch-up so a 20-30 Hz host
        // still displays the original 60 Hz sequence duration, while a long
        // stall cannot fast-forward through an entire fade or page of text.
        self.accumulated_seconds -= self.step_seconds * frames as f32;
        frames.min(MAX_VISIBLE_SEQUENCE_CATCH_UP_FRAMES)
    }
}

#[derive(Resource, Default)]
struct RenderedViewport {
    rooms: room_surfaces::Cache,
    map_name: Option<String>,
    arrivals: northstar_postcard::Arrivals,
    building_pixels: building_pixels::Cache,
    water_motion: minnesota_field_ink::Motion,
    cave_pixels: cave_pixels::Cache,
    connected_blocks: connected_world_sources::BlockIdentity,
    /// Effective palette period of the retained successfully rendered map.
    visual_lighting: crystal_render_api::VisualWorldLighting,
    visual_clock_enabled: bool,
    /// Controller-owned sub-cell displacement used by the published player.
    /// This receipt validates contact against the actual retained field pose.
    visual_player_displacement: Vec2,
    /// Controller-owned heading recorded with the same published player pose.
    #[cfg(any(test, feature = "voxel-view"))]
    visual_player_facing: Option<Vec2>,
    tile: Option<TilePosition>,
    map_texture: Option<Handle<Image>>,
    map_priority_texture: Option<Handle<Image>>,
    /// Optional opaque bridge surface between Surf and ordinary Foot OAM.
    map_bridge_texture: Option<Handle<Image>>,
    bridge_scene: bool,
    transition_tiles: Vec<BattleTransitionTile>,
    transition_texture: Option<Handle<Image>>,
    transition_priority_texture: Option<Handle<Image>>,
    transition_bridge_texture: Option<Handle<Image>>,
    transition_bridge_mask: Vec<bool>,
    /// Read-only presentation metadata for an optional overworld renderer.
    /// These cells describe the same 20x18 source-tile viewport as
    /// `map_texture`; they never participate in collision or movement.
    #[cfg(any(test, feature = "voxel-view"))]
    visual_tiles: Vec<crystal_render_api::VisualTile>,
    /// Source-order offsets into the retained grid. Its animation families
    /// stay fixed until the terrain is rebuilt.
    #[cfg(any(test, feature = "voxel-view"))]
    visual_animation_indices: Vec<usize>,
    /// Changes with the source grid or its live textures, independently of
    /// camera and actor updates to the same viewport.
    #[cfg(any(test, feature = "voxel-view"))]
    visual_animation_revision: u64,
    #[cfg(feature = "voxel-view")]
    visual_animation_groups: Option<retained_animation::Groups>,
    #[cfg(any(test, feature = "voxel-view"))]
    visual_source_regions: std::sync::Arc<[crystal_render_api::VisualSourceRegion]>,
    #[cfg(any(test, feature = "voxel-view"))]
    visual_jump_ledges: std::sync::Arc<[crystal_render_api::VisualJumpLedge]>,
    #[cfg(any(test, feature = "voxel-view"))]
    visual_terrace_datum: Option<std::sync::Arc<crystal_render_api::VisualTerraceDatum>>,
    #[cfg(any(test, feature = "voxel-view"))]
    pending_terrace: Option<crystal_render_api::TerraceJob>,
    /// Validated terrain identity, rebuilt with the tile grid rather than
    /// rehashing every source tile during camera/actor interpolation.
    visual_tiles_revision: Option<u64>,
    /// Actual map extent recorded alongside the successfully built visual grid.
    /// This follows the rendered scene even while the live session transitions.
    source_map_size_core_tiles: Option<UVec2>,
    /// Feature-gated terrain surface extending beyond the Game Boy viewport.
    /// It is consumed only by the optional voxel renderer and never displayed
    /// or consulted by the faithful 2D path.
    #[cfg(feature = "voxel-view")]
    visual_world_texture: Option<Handle<Image>>,
    #[cfg(feature = "voxel-view")]
    visual_world_texture_usage: marais_atlas::Usage,
    /// Previous terrain revision and the scroll awaiting 3D publication.
    #[cfg(feature = "voxel-view")]
    visual_pending_slide: Option<(u64, source_window::Slide)>,
    /// Published grid hidden by a battle. Invalidated on every source rebuild.
    #[cfg(feature = "voxel-view")]
    covered_visual_tiles: Vec<crystal_render_api::VisualTile>,
    #[cfg(feature = "voxel-view")]
    visual_world_grid_size: UVec2,
    #[cfg(feature = "voxel-view")]
    visual_world_grid_origin: IVec2,
    /// Whether the retained scene contains the optional 3D terrain grid.
    #[cfg(feature = "voxel-view")]
    visual_world_enabled: bool,
    // The 3D renderer can prepare its first frame behind a live classic field.
    #[cfg(feature = "voxel-view")]
    classic_field_visible: bool,
    #[cfg(feature = "voxel-view")]
    transition_modeled: bool,
    viewport_origin: Option<(i16, i16)>,
    /// The viewport origin shown immediately before a committed walking step.
    /// Retaining it lets the renderer scroll the replacement texture over the
    /// same LCD frames as the player sprite instead of snapping the camera.
    walk_viewport_origin: Option<(i16, i16)>,
    map_visual_key: Option<u64>,
    /// Exact ordered identity of the source images in the retained base,
    /// priority, and optional visual-world composites. Ambient animation
    /// schedules can tick even when none of their animated tiles are visible;
    /// this key prevents rebuilding identical multi-megabyte textures.
    tile_frame_key: Option<u64>,
    world_key: Option<u64>,
    position_key: Option<u64>,
    appearance_key: Option<u64>,
    state_hash: Option<u32>,
    /// Stable visual identity for the dialog layer.  Runtime checksums also
    /// change while scripts wait/advance, but the dialog pixels often do not;
    /// retaining this key avoids despawning and recreating every glyph entity
    /// on those bookkeeping-only frames.
    dialog_key: Option<u64>,
    shell_render_key: Option<u64>,
    evolution_canvas: Option<u16>,
    snapshot_revision: Option<u64>,
    title_active: bool,
    /// Direction used to construct the currently retained player frames.
    /// A transform can be interpolated in place, but its texture must be
    /// rebuilt when the authoritative facing changes.
    player_sprite_facing: Option<Direction>,
    player_sprite_mode: Option<MovementMode>,
    player_sprite_walking: Option<bool>,
    object_sprite_walking: Option<bool>,
    /// True while at least one retained object transform is interpolating
    /// from its pre-command tile. The semantic snapshot already contains the
    /// destination, so its ordinary world key cannot identify the landing.
    object_motion_active: bool,
    #[cfg(test)]
    terrain_scan_count: u64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteAnimRuntimeBundle {
    oam_sets: BTreeMap<String, SpriteAnimOamSet>,
    framesets: BTreeMap<String, SpriteAnimFrameset>,
    objects: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteAnimOamSet {
    name: String,
    tile_offset: i16,
    pieces: Vec<SpriteAnimOamPiece>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteAnimOamPiece {
    x: i16,
    y: i16,
    tile: i16,
    attributes: u8,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteAnimFrameset {
    name: String,
    steps: Vec<SpriteAnimFrameStep>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteAnimFrameStep {
    oam_set: Option<String>,
    duration: u16,
    attr_flags: u8,
    command: String,
}

struct MagnetTrainBase {
    rgba: Vec<u8>,
    palette_indices: Vec<u8>,
}

struct MagnetTrainPlayerFrames {
    standing: Vec<u8>,
    walking: Vec<u8>,
}

#[derive(Resource, Default)]
struct RenderedTilesetArt {
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    battle_models: battle_species_prewarm::Entry,
    #[cfg(feature = "voxel-view")]
    terrace_cache: terrain_ledges::TerraceCache,
    #[cfg(feature = "voxel-view")]
    arrival_art: destination_preload::ArrivalArt,
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    tileset_jobs: tileset_images::preload::Queue,
    #[cfg(feature = "voxel-view")]
    visual_seasonal: minnesota_field_ink::VisualSeasonCache,
    angler: fishing_art::Cache,
    battle_panels: battle_panel::BattlePanels,
    northstar_windows: northstar_window::Windows,
    expanded_choices: bool,
    portraits: menu_pokemon::Portraits,
    evolution_stage: Option<northstar_evolution::Stage>,
    northstar_portrait: Option<northstar_portrait::Portrait>,
    northstar_opening_art: Option<northstar_opening_art::Art>,
    keepsakes_movie: Option<keepsakes_movie::Movie>,
    cache: HashMap<TilesetArtKey, Arc<TilesetArt>>,
    errors: HashMap<TilesetArtKey, String>,
    sprite_cache: HashMap<SpriteArtKey, SpriteArt>,
    northstar_field: northstar_field::Cache,
    player_art: player_field::Cache,
    sprite_errors: HashMap<SpriteArtKey, String>,
    emote_cache: HashMap<String, SpriteFrame>,
    emote_errors: HashMap<String, String>,
    ledge_shadow: Option<SpriteFrame>,
    ledge_shadow_error: Option<String>,
    grass_rustle_cache: HashMap<(String, String), [SpriteFrame; 2]>,
    grass_rustle_errors: HashMap<(String, String), String>,
    boulder_dust_cache: HashMap<String, [SpriteFrame; 2]>,
    boulder_dust_errors: HashMap<String, String>,
    field_move_tile_cache: HashMap<(String, String, u8), SpriteFrame>,
    heal_machine_ball_cache: Option<[SpriteFrame; 4]>,
    heal_machine_lamp_cache: Option<[SpriteFrame; 4]>,
    heal_machine_ball_error: Option<String>,
    magnet_train_base_cache: HashMap<String, MagnetTrainBase>,
    magnet_train_player_cache: HashMap<(bool, String), MagnetTrainPlayerFrames>,
    magnet_train_base_error: Option<String>,
    diploma_base_cache: Option<Vec<u8>>,
    diploma_base_error: Option<String>,
    slot_machine_sources: Option<SlotMachineRenderSources>,
    slot_machine_source_error: Option<String>,
    card_flip_sources: Option<CardFlipRenderSources>,
    card_flip_source_error: Option<String>,
    unown_puzzle_sources: Option<UnownPuzzleRenderSources>,
    unown_puzzle_source_error: Option<String>,
    map_name_sign_cache: HashMap<String, Vec<SpriteFrame>>,
    map_name_sign_errors: HashMap<String, String>,
    party_icon_cache: HashMap<String, [SpriteFrame; 2]>,
    party_icon_errors: HashMap<String, String>,
    party_icon_overlay_cache: HashMap<String, SpriteFrame>,
    party_icon_overlay_errors: HashMap<String, String>,
    move_description_cache: Option<HashMap<String, String>>,
    move_description_error: Option<String>,
    battle_hud_border_cache: Option<HashMap<u8, SpriteFrame>>,
    battle_hud_border_error: Option<String>,
    battle_exp_bar_cache: Option<HashMap<u8, SpriteFrame>>,
    battle_exp_bar_error: Option<String>,
    battle_hp_bar_cache: Option<HashMap<(u8, u8), SpriteFrame>>,
    battle_hp_bar_error: Option<String>,
    battle_party_ball_cache: Option<[SpriteFrame; 4]>,
    battle_party_ball_error: Option<String>,
    battle_send_out_poof_cache: HashMap<String, [SpriteFrame; 4]>,
    battle_send_out_poof_error: Option<String>,
    battle_anim_bundle_cache: Option<Arc<serde_json::Value>>,
    battle_object_runtime: Option<VisibleBattleObjects>,
    battle_anim_bundle_error: Option<String>,
    battle_anim_object_cache: HashMap<String, BattleAnimRenderedFrame>,
    battle_anim_object_errors: HashMap<String, String>,
    battle_battler_overlay_cache: HashMap<(AssetId<Image>, [u8; 3]), SpriteFrame>,
    #[cfg(feature = "voxel-view")]
    battle_source_picture_cache: HashMap<(AssetId<Image>, Vec<u8>), SpriteFrame>,
    battle_battler_bgp_cache: HashMap<(AssetId<Image>, u8), SpriteFrame>,
    #[cfg(feature = "voxel-view")]
    battle_source_palette_cache: HashMap<AssetId<Image>, [[f32; 4]; 4]>,
    battle_source_bounds_cache: HashMap<AssetId<Image>, Rect>,
    fishing_rod_cache: Option<[SpriteFrame; 3]>,
    fishing_rod_error: Option<String>,
    fishing_player_cache: HashMap<String, SpriteFrame>,
    fishing_player_errors: HashMap<String, String>,
    egg_hatch_tile_cache: Option<[SpriteFrame; 2]>,
    egg_hatch_tile_error: Option<String>,
    battle_substitute_cache: Option<[SpriteFrame; 2]>,
    battle_substitute_error: Option<String>,
    battle_minimize_cache: Option<SpriteFrame>,
    battle_minimize_error: Option<String>,
    title_cache: HashMap<TitleArtKey, SpriteFrame>,
    title_errors: HashMap<TitleArtKey, String>,
    town_map_cache: HashMap<(String, u8), SpriteFrame>,
    town_map_errors: HashMap<(String, u8), String>,
    // The title menu is redrawn as its cursor/clock changes, but its source
    // font and frame PNGs never change. Keep the decoded sources resident so
    // an animated title does not hit the filesystem and PNG decoder every
    // host frame.
    title_menu_font_source: Option<image::RgbaImage>,
    title_menu_frame_source: Option<image::RgbaImage>,
    title_screen_cache: HashMap<TitleScreenArtKey, SpriteFrame>,
    title_screen_errors: HashMap<TitleScreenArtKey, String>,
    /// Immutable credits art decoded once for the whole sequence. Credits
    /// advance at LCD cadence; reopening PNGs and palette files for every
    /// animation frame caused visible stalls even after the output texture
    /// itself became retained.
    credits_sources: Option<CreditsRenderSources>,
    credits_source_error: Option<String>,
    /// One GPU texture for every complete 160x144 title/full-screen LCD.
    /// Intro, title, new-game setup, and credits all commit into this same
    /// allocation so a screen handoff can never expose the window clear color.
    /// The historical field name is retained because tests and the standalone
    /// intro compositor inspect it directly.
    intro_presented_surface: Option<SpriteFrame>,
    /// The ECS sprite presenting `intro_presented_surface`, while a full-screen
    /// scene is active. The image allocation remains resident after the entity
    /// is removed on a successfully staged overworld frame, ready for the next
    /// title/credits sequence without mutating any cached source image.
    presented_fullscreen_entity: Option<Entity>,
    /// A cold title/full-screen -> field handoff keeps the presenter through
    /// one extraction containing both newly spawned map layers. The next
    /// update retires it only after those layers are query-visible.
    presented_fullscreen_release_pending: bool,
    intro_scene_errors: HashMap<IntroSceneArtKey, String>,
    intro_source_cache: HashMap<String, image::RgbaImage>,
    intro_palette_cache: HashMap<String, Vec<Palette>>,
    intro_sprite_bundle_cache: Option<SpriteAnimRuntimeBundle>,
    pokemon_cache: HashMap<PokemonArtKey, SpriteFrame>,
    pokemon_errors: HashMap<PokemonArtKey, String>,
    pokepic_cache: HashMap<String, SpriteFrame>,
    pokepic_errors: HashMap<String, String>,
    player_portrait_design: Option<crystal_core::player_appearance::PlayerAppearance>,
    intro_cache: HashMap<IntroArtKey, SpriteFrame>,
    cast_portraits: northstar_cast::Portraits,
    intro_errors: HashMap<IntroArtKey, String>,
    oak_intro_cache: HashMap<OakIntroArtKey, SpriteFrame>,
    oak_intro_errors: HashMap<OakIntroArtKey, String>,
    oak_intro_cache_order: VecDeque<OakIntroArtKey>,
    name_choice_cache: HashMap<NameChoiceArtKey, SpriteFrame>,
    name_choice_errors: HashMap<NameChoiceArtKey, String>,
    name_entry_cache: HashMap<NameEntryArtKey, SpriteFrame>,
    name_entry_errors: HashMap<NameEntryArtKey, String>,
    name_entry_cache_order: VecDeque<NameEntryArtKey>,
    mail_entry_cache: HashMap<MailEntryArtKey, SpriteFrame>,
    mail_entry_errors: HashMap<MailEntryArtKey, String>,
    mail_entry_cache_order: VecDeque<MailEntryArtKey>,
    mail_read_cache: HashMap<VisibleMailRead, SpriteFrame>,
    mail_read_errors: HashMap<VisibleMailRead, String>,
    mail_read_cache_order: VecDeque<VisibleMailRead>,
    gender_cache: HashMap<GenderArtKey, SpriteFrame>,
    gender_errors: HashMap<GenderArtKey, String>,
    time_set_cache: HashMap<TimeSetArtKey, SpriteFrame>,
    time_set_errors: HashMap<TimeSetArtKey, String>,
    time_set_cache_order: VecDeque<TimeSetArtKey>,
    keepsakes_pictures: HashMap<usize, Handle<Image>>,
    trainer_card_cache: HashMap<TrainerCardArtKey, SpriteFrame>,
    trainer_card_errors: HashMap<TrainerCardArtKey, String>,
    trainer_card_cache_order: VecDeque<TrainerCardArtKey>,
    window_frame_cache: HashMap<u8, WindowFrameArt>,
    pc_window_frame_cache: HashMap<(u8, Palette), WindowFrameArt>,
    window_frame_errors: HashMap<u8, String>,
    selected_window_frame_id: u8,
    font_cache: Option<BitmapFontArt>,
    font_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TilesetArtKey {
    tileset_id: String,
    time_of_day: String,
    // Exact palette remapping is part of the cached art's identity, including
    // the immutable animation family emitted to optional renderers.
    palette_map: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SpriteArtKey {
    sprite_id: String,
    palette_id: u8,
    time_of_day: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TitleArtKey {
    asset_id: String,
    palette_id: u8,
    transparent_zero: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TitleScreenArtKey {
    scx: u8,
    frame: u32,
    show_version_window: bool,
    teardown: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct IntroSceneArtKey {
    scene_index: usize,
    scene_frame_counter: u8,
    scene_timer: u8,
    scroll_x: u8,
    scroll_y: u8,
    ly_overrides_hash: u64,
    lcdc_pointer: u8,
    background_effect_hash: u64,
    tilemap_cleared: bool,
    global_anim_x_offset: u8,
    sprite_hash: u64,
    palette_effect: VisibleIntroPaletteEffect,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PokemonArtKey {
    species_id: String,
    side: PokemonSpriteSide,
    shiny: bool,
    frame: u16,
}

type VisibleFrontpicAnimation = crystal_runtime::frontpic_animation::FrontpicAnimation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleFishingPhase {
    Cast,
    Hook,
    Pause,
    AwaitText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisibleFishingAnimation {
    #[cfg(feature = "voxel-view")]
    water: IVec2,
    #[cfg(feature = "voxel-view")]
    rod: crystal_voxel_view::shorecast::Rod,
    phase: VisibleFishingPhase,
    frame: u8,
    facing_up: bool,
    bite: bool,
    starts_battle: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum VisibleEggHatchPhase {
    HuhText,
    EggHold,
    Wobble,
    Shell,
    Reveal,
    HatchText,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleEggHatch {
    party_index: usize,
    species_id: String,
    phase: VisibleEggHatchPhase,
    frame: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct IntroArtKey {
    asset_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct OakIntroArtKey {
    appearance: Option<crystal_core::player_appearance::PlayerAppearance>,
    northstar_view: northstar_volume::View,
    mode: VisibleOakIntroMode,
    scene_state: String,
    scene_phase: VisibleOakIntroPhase,
    current_sprite: Option<String>,
    player_gender: u8,
    current_text: String,
    visible_chars: usize,
    waiting_for_input: bool,
    blink_visible: bool,
    wipe_active: bool,
    wipe_window_x: u16,
    fade_active: bool,
    fade_alpha: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct NameEntryPokemonArt {
    icon_id: String,
    gender: Option<char>,
    frame: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct NameEntryArtKey {
    pokemon: Option<NameEntryPokemonArt>,
    cursor_visible: bool,
    northstar: bool,
    input: PendingNameInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct NameChoiceArtKey {
    player_gender: u8,
    appearance: Option<crystal_core::player_appearance::PlayerAppearance>,
    phase: VisiblePlayerNameChoicePhase,
    motion_step: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MailEntryArtKey {
    value: String,
    cursor_column: usize,
    cursor_row: usize,
    case: NameInputCase,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct GenderArtKey {
    selected_index: usize,
    confirmed: bool,
    fade_counter: u8,
}

#[derive(Debug, Clone, Copy)]
struct VisibleScreenFade {
    color: ScriptFadeColor,
    direction: ScriptFadeDirection,
    total_frames: u16,
    elapsed_frames: u16,
    accumulated_seconds: f32,
    alpha: u8,
    terminal_frame_presented: bool,
}

/// The Game Boy prints field dialogue progressively.  This is kept in the
/// presentation shell rather than the persistent game state: it controls how
/// an already-emitted ASM text page is revealed, not which script command has
/// executed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct VisibleFieldTextReveal {
    /// Identity of the complete script text, including page boundaries.
    text: String,
    /// `para`/`next` split a field message into pages. The source script does
    /// not advance until the player acknowledges the fully printed page.
    page_index: usize,
    visible_chars: usize,
    frames_until_next_char: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VisibleBattleTextReveal {
    text: String,
    page_index: usize,
    visible_chars: usize,
    frames_until_next_char: u8,
}

fn visible_text_frames_per_char(speed: TextSpeed) -> u8 {
    match speed {
        TextSpeed::Fast => 1,
        // `PrintLetterDelay` consumes the wOptions low bits directly:
        // TEXT_DELAY_FAST=$01, TEXT_DELAY_MED=$03, TEXT_DELAY_SLOW=$05.
        TextSpeed::Mid => 3,
        TextSpeed::Slow => 5,
    }
}

impl VisibleScreenFade {
    fn new(color: ScriptFadeColor, direction: ScriptFadeDirection, total_frames: u16) -> Self {
        Self {
            color,
            direction,
            total_frames: total_frames.max(1),
            elapsed_frames: 0,
            accumulated_seconds: 0.0,
            alpha: match direction {
                ScriptFadeDirection::Out => 0,
                ScriptFadeDirection::In => 255,
            },
            terminal_frame_presented: false,
        }
    }

    fn advance(&mut self, delta_seconds: f32) {
        let frames = take_visible_sequence_frames(&mut self.accumulated_seconds, delta_seconds);
        if frames == 0 {
            return;
        }
        self.elapsed_frames = self
            .elapsed_frames
            .saturating_add(frames)
            .min(self.total_frames);
        let progress = u32::from(self.elapsed_frames);
        let total = u32::from(self.total_frames);
        self.alpha = match self.direction {
            ScriptFadeDirection::Out => ((255 * progress) / total) as u8,
            ScriptFadeDirection::In => ((255 * (total - progress)) / total) as u8,
        };
        if self.elapsed_frames >= self.total_frames {
            self.alpha = match self.direction {
                ScriptFadeDirection::Out => 255,
                ScriptFadeDirection::In => 0,
            };
        }
    }
}

fn take_visible_sequence_frames(accumulated_seconds: &mut f32, delta_seconds: f32) -> u16 {
    *accumulated_seconds += delta_seconds.max(0.0);
    let frames = (*accumulated_seconds / GAME_TICK_SECONDS).floor() as u16;
    *accumulated_seconds -= GAME_TICK_SECONDS * f32::from(frames);
    frames.min(MAX_VISIBLE_SEQUENCE_CATCH_UP_FRAMES as u16)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TimeSetArtKey {
    phase: VisibleTimeSetPhase,
    startup_palette_step: u8,
    hour: u8,
    minute: u8,
    visible_dialog: String,
    yes_no_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TrainerCardArtKey {
    appearance: Option<crystal_core::player_appearance::PlayerAppearance>,
    page: VisibleTrainerCardPage,
    journal: Option<northstar_journal::Entry>,
    minnesota: bool,
    owned_badges: [bool; 8],
    badge_frame: u8,
    player_name: String,
    player_id: u16,
    player_gender: u8,
    money: u32,
    has_pokedex: bool,
    pokedex_owned: usize,
    game_time_hours: u16,
    game_time_minutes: u8,
    colon_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PokemonSpriteSide {
    Front,
    Back,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleTransitionTile {
    priority_from_row: Option<u8>,
    indices: [u8; 64],
    palette: Palette,
}

#[derive(Clone)]
struct TilesetArt {
    rooms: timber_rooms::Cache,
    metatile_layout: Vec<u8>,
    transition_tiles: Vec<BattleTransitionTile>,
    tile_handles: Vec<Handle<Image>>,
    priority_tile_handles: Vec<Handle<Image>>,
    animated_tiles: HashMap<usize, TilesetAnimatedTile>,
    render_flags: metatile_render_flags::MetatileRenderFlags,
}

#[derive(Clone)]
struct TilesetAnimatedTile {
    // Allocate once when the art is loaded; every visual cell shares this same
    // authoritative family instead of building a second per-cell phase list.
    frames: Arc<[Handle<Image>]>,
    frame_ticks: u64,
    phase_offset: u64,
    requires_forest_restless: bool,
    cave_water_composite: bool,
    advance_on_phase_offset: bool,
    additional_schedule: Vec<(u64, u64)>,
}

#[derive(Clone)]
struct SpriteFrame {
    handle: Handle<Image>,
    size: Vec2,
}

#[derive(Clone, Copy)]
enum PresentedFullscreenFrameSource {
    /// The source frame was created solely for this presentation commit. Move
    /// its image into the retained surface (or remove it after copying).
    Transient,
    /// The source handle belongs to an art cache and must remain immutable.
    Cached,
}

const PRESENTED_FULLSCREEN_BASE_Z: f32 = 0.9;

/// Reuse the render world's texture and upload only changed pixels in 2D.
/// The CPU surface stays readable for transitions and sprite composition.
fn prepare_lcd_texture(image: &mut Image) {
    if RETAINED_2D_SURFACES {
        crystal_render_api::stream_composed_image(image);
    } else {
        image.sampler = ImageSampler::nearest();
    }
}

/// Commit one complete native LCD image into the stable title/full-screen
/// texture. All supported screens are exactly 160x144 RGBA, so replacing the
/// asset value under the existing handle is an atomic whole-frame update from
/// Bevy's render extraction point of view. Cached source handles are cloned,
/// never mutated; transient frame assets are consumed immediately.
fn present_fullscreen_frame(
    rendered_art: &mut RenderedTilesetArt,
    frame: &SpriteFrame,
    source: PresentedFullscreenFrameSource,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let expected_width = (VIEWPORT_TILES_X as usize * SOURCE_TILE_SIZE) as u32;
    let expected_height = (VIEWPORT_TILES_Y as usize * SOURCE_TILE_SIZE) as u32;
    let source_id = frame.handle.id();

    if rendered_art
        .intro_presented_surface
        .as_ref()
        .is_some_and(|surface| surface.handle.id() == source_id)
    {
        return Ok(rendered_art
            .intro_presented_surface
            .as_ref()
            .expect("presented surface checked above")
            .clone());
    }

    let mut next_image = match source {
        PresentedFullscreenFrameSource::Transient => images
            .remove(source_id)
            .context("transient full-screen frame image is unavailable")?,
        PresentedFullscreenFrameSource::Cached => images
            .get(source_id)
            .context("cached full-screen frame image is unavailable")?
            .clone(),
    };
    let size = next_image.texture_descriptor.size;
    if size.width != expected_width
        || size.height != expected_height
        || size.depth_or_array_layers != 1
        || next_image.texture_descriptor.dimension != TextureDimension::D2
        || next_image.texture_descriptor.format != TextureFormat::Rgba8UnormSrgb
        || next_image.data.as_ref().expect("CPU image pixels").len()
            != expected_width as usize * expected_height as usize * 4
    {
        anyhow::bail!(
            "full-screen LCD frame must be {}x{} RGBA8, got {}x{} {:?} with {} bytes",
            expected_width,
            expected_height,
            size.width,
            size.height,
            next_image.texture_descriptor.format,
            next_image.data.as_ref().expect("CPU image pixels").len(),
        );
    }
    prepare_lcd_texture(&mut next_image);

    if let Some(surface) = rendered_art.intro_presented_surface.as_ref() {
        if images.get(&surface.handle).is_some_and(|image| {
            crystal_render_api::is_streamed_image(image)
                && image.texture_descriptor.size == size
                && image.data == next_image.data
        }) {
            return Ok(surface.clone());
        }
        if let Some(mut image) = images.get_mut(&surface.handle) {
            *image = next_image;
        } else {
            // A retained strong handle should keep this asset alive. Reinsert
            // defensively under the same id so the visible sprite never has to
            // swap handles if an external asset operation removed it.
            images
                .insert(surface.handle.id(), next_image)
                .context("restore retained fullscreen image")?;
        }
        return Ok(surface.clone());
    }

    let surface = SpriteFrame {
        handle: images.add(next_image),
        size: Vec2::new(expected_width as f32, expected_height as f32),
    };
    rendered_art.intro_presented_surface = Some(surface.clone());
    Ok(surface)
}

fn ensure_presented_fullscreen_entity(
    commands: &mut Commands,
    rendered_art: &mut RenderedTilesetArt,
    frame: &SpriteFrame,
    z: f32,
) {
    if let Some(entity) = rendered_art.presented_fullscreen_entity {
        // Some field-owned full-screen surfaces (notably naming) must cover
        // overworld actors, while title options must remain above the title
        // LCD. Reuse the one presenter, but replace its frame as well as its
        // layer. Updating only the transform leaves furniture Town Map and
        // other later full-screen surfaces showing the preceding screen.
        commands.entity(entity).insert((
            Sprite {
                image: frame.handle.clone(),
                custom_size: Some(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, z),
        ));
        return;
    }
    let entity = commands
        .spawn((
            (
                Sprite {
                    image: frame.handle.clone(),
                    custom_size: Some(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, z),
            ),
            TitleScreenMarker,
            VisibleIntroSurface,
        ))
        .id();
    rendered_art.presented_fullscreen_entity = Some(entity);
}

fn commit_presented_fullscreen_frame(
    commands: &mut Commands,
    rendered_art: &mut RenderedTilesetArt,
    frame: &SpriteFrame,
    source: PresentedFullscreenFrameSource,
    z: f32,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let frame = present_fullscreen_frame(rendered_art, frame, source, images)?;
    ensure_presented_fullscreen_entity(commands, rendered_art, &frame, z);
    rendered_art.presented_fullscreen_release_pending = false;
    Ok(frame)
}

/// Stage a solid LCD backdrop in the same retained allocation used by raster
/// full-screen scenes. The transient asset is consumed immediately, so menu
/// cursor updates neither recreate a visible ECS surface nor accumulate image
/// assets while their independently retained glyphs are rebuilt above it.
fn commit_presented_fullscreen_solid(
    commands: &mut Commands,
    rendered_art: &mut RenderedTilesetArt,
    rgba: [u8; 4],
    z: f32,
    images: &mut Assets<Image>,
) -> Result<()> {
    let width = VIEWPORT_TILES_X as usize * SOURCE_TILE_SIZE;
    let height = VIEWPORT_TILES_Y as usize * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel.copy_from_slice(&rgba);
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    let frame = SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    };
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        z,
        images,
    )?;
    Ok(())
}

const DYNAMIC_FULLSCREEN_FRAME_CACHE_LIMIT: usize = 16;

/// Bound caches whose keys contain live user/runtime values (typed names,
/// clock values, money, animation cursors). The shared presenter owns a copy
/// of the visible pixels, so evicting an old source frame cannot invalidate
/// the LCD currently on screen.
fn retain_bounded_fullscreen_art_key<K>(
    cache: &mut HashMap<K, SpriteFrame>,
    errors: &mut HashMap<K, String>,
    order: &mut VecDeque<K>,
    key: K,
    images: &mut Assets<Image>,
) where
    K: Clone + Eq + std::hash::Hash,
{
    order.push_back(key);
    while order.len() > DYNAMIC_FULLSCREEN_FRAME_CACHE_LIMIT {
        let Some(evicted_key) = order.pop_front() else {
            break;
        };
        if let Some(frame) = cache.remove(&evicted_key) {
            images.remove(frame.handle.id());
        }
        errors.remove(&evicted_key);
    }
}

fn remove_presented_fullscreen_entity(
    commands: &mut Commands,
    rendered_art: &mut RenderedTilesetArt,
) {
    if let Some(entity) = rendered_art.presented_fullscreen_entity.take() {
        commands.entity(entity).despawn();
    }
    rendered_art.presented_fullscreen_release_pending = false;
}

#[derive(Clone)]
struct BattleAnimRenderedFrame {
    sprite: SpriteFrame,
    offset_x: i16,
    offset_y: i16,
}

struct SpriteArt {
    down: OverworldDirectionArt,
    up: OverworldDirectionArt,
    left: OverworldDirectionArt,
    right: OverworldDirectionArt,
}

#[derive(Clone)]
struct OverworldDirectionArt {
    standing: SpriteFrame,
    walking: Option<SpriteFrame>,
    alternate_walking: Option<SpriteFrame>,
}

impl OverworldDirectionArt {
    fn frame(&self, walking: bool) -> SpriteFrame {
        if walking {
            if let Some(frame) = &self.walking {
                return frame.clone();
            }
        }
        self.standing.clone()
    }
}

struct BitmapFontArt {
    glyphs: HashMap<char, SpriteFrame>,
}

#[derive(Clone)]
struct WindowFrameArt {
    top_left: SpriteFrame,
    top_edge: SpriteFrame,
    top_right: SpriteFrame,
    side_edge: SpriteFrame,
    bottom_left: SpriteFrame,
    bottom_right: SpriteFrame,
}

struct CreditsFontTiles {
    levels: BTreeMap<u16, Vec<u8>>,
}

/// Decoded, palette-indexed credits inputs. The compositor still assembles a
/// fresh LCD byte buffer for each semantic frame, but all filesystem and PNG
/// work is paid once when the sequence first becomes visible.
struct CreditsRenderSources {
    palette_sets: Vec<[Palette; 3]>,
    mon_frames: Vec<Vec<u8>>,
    border_tiles: Vec<Vec<u8>>,
    font: CreditsFontTiles,
    copyright_tiles: Vec<Vec<u8>>,
    the_end_levels: Vec<u8>,
}

struct SlotMachineRenderSources {
    base: Vec<u8>,
    symbols: image::RgbaImage,
    actors: image::RgbaImage,
    palettes: Vec<Palette>,
}

struct CardFlipRenderSources {
    base: Vec<u8>,
    background_tiles: image::RgbaImage,
    face_tiles: image::RgbaImage,
    object_tiles: image::RgbaImage,
    font: image::RgbaImage,
    light_on: image::RgbaImage,
    palettes: Vec<Palette>,
}

struct UnownPuzzleRenderSources {
    pieces: HashMap<String, Vec<image::RgbaImage>>,
    cursor: image::RgbaImage,
    start_cancel: image::RgbaImage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource)]
enum HudMode {
    Status,
    Party,
    Bag,
    Battle,
    Ui,
    Progress,
    Storage,
    Map,
    Scripts,
    Audio,
    Special,
}

impl HudMode {
    const fn next(self) -> Self {
        match self {
            Self::Status => Self::Party,
            Self::Party => Self::Bag,
            Self::Bag => Self::Battle,
            Self::Battle => Self::Ui,
            Self::Ui => Self::Progress,
            Self::Progress => Self::Storage,
            Self::Storage => Self::Map,
            Self::Map => Self::Scripts,
            Self::Scripts => Self::Audio,
            Self::Audio => Self::Special,
            Self::Special => Self::Status,
        }
    }
}

#[derive(Component)]
struct StatusText;

#[derive(Component)]
struct DialogText;

#[derive(Component)]
struct BattleText;

#[derive(Component)]
struct DialogPanel;

#[derive(Component)]
struct BattlePanel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BattleHpSide {
    Enemy,
    Player,
}

#[derive(Component)]
struct PlayfieldTile;

#[derive(Component)]
struct PlayfieldPriorityTile;

#[derive(Component)]
struct PlayfieldBridgeTile;

#[derive(Component)]
struct PlayerMarker;

#[derive(Component)]
struct MultiplayerGhost {
    user_id: String,
    display_tile: Vec2,
    /// The actual sprite chosen by the presentation compositor, including
    /// gender and riding mode. Optional renderers must never guess it.
    source_id: Arc<str>,
    facing: Direction,
}

/// The player has one retained entity; walking animation swaps its texture
/// instead of forcing `render_playfield` to rebuild the complete map.
#[derive(Component)]
struct PlayerSpriteFrames {
    /// Presentation identity of the sprite already selected by the host.
    source_id: Arc<str>,
    #[cfg(feature = "voxel-view")]
    directional_frames: Vec<(Handle<Image>, Handle<Image>)>,
    standing: Handle<Image>,
    walking: Option<Handle<Image>>,
    strides: Option<player_field::VerticalStrides>,
    mirror_walking: bool,
}

#[derive(Component)]
struct PlayerFacingMarker;

#[derive(Component)]
struct JumpShadowMarker {
    actor_id: String,
}

#[derive(Component)]
struct GrassRustleMarker;

#[derive(Component)]
struct BoulderDustMarker;

#[derive(Component, Clone, PartialEq, Eq)]
struct MapNameSignMarker {
    map: String,
    landmark: String,
    label: String,
    palette: String,
}

#[derive(Component)]
struct ObjectMarker;

/// Stable identity for an overworld object sprite.  Keeping this separate
/// from the marker lets the renderer move an NPC in place when only its tile
/// changed, instead of despawning and recreating every visible sprite.
#[derive(Component)]
struct VisibleObjectSprite {
    #[cfg(any(test, feature = "voxel-view"))]
    directional_frames: Vec<(Handle<Image>, Option<Handle<Image>>, Option<Handle<Image>>)>,
    world_facing: Direction,
    /// Original visible-object index, stable even when ASM leaves the object
    /// identifier blank.  Identifiers are useful for runtime lookups, but
    /// cannot be the renderer's identity because anonymous objects are valid.
    object_index: usize,
    object_identifier: Option<String>,
    source_id: Arc<str>,
    /// Retain the actual 2D costume across idle frames. A model can serve
    /// several people with different jobs, palettes and equipment.
    field_design: Option<&'static crystal_render_api::northstar_cast::Design>,
    model_palette: Option<crystal_render_api::VisualPokemonModelPalette>,
    above_priority: bool,
    standing: Handle<Image>,
    walking: Option<Handle<Image>>,
    alternate_walking: Option<Handle<Image>>,
    strides: Option<player_field::VerticalStrides>,
    mirror_walking: bool,
    animated: bool,
}

#[derive(Component)]
struct EventMarker;

#[derive(Component)]
struct FieldPromptMarker;

#[derive(Component)]
struct FieldCommandMarker;

#[derive(Component)]
struct FieldCommandWindowFrameMarker;

#[derive(Component, Clone)]
struct SceneDialogMarker;

#[derive(Component)]
struct YesNoPromptMarker;

/// Stable identity for a bitmap glyph in the retained dialog layer.  Dialog
/// text advances one character at a time; retaining these entities avoids a
/// command-buffer despawn/spawn storm on every character.
#[derive(Component)]
struct DialogGlyphMarker {
    key: u64,
}

#[derive(Component)]
struct PokemonPictureMarker;

#[derive(Component)]
struct TitleScreenMarker;

/// The title/full-screen sequence is one continuously updated LCD surface.
/// Keeping this entity alive across intro, menus, setup, and credits prevents
/// the renderer from presenting the clear color between command-buffer flushes
/// on macOS. The historical marker name is retained for test compatibility.
#[derive(Component)]
struct VisibleIntroSurface;

#[derive(Component)]
struct ScreenFadeOverlay;

#[derive(Component)]
struct PoisonFlashOverlay;

#[derive(Component)]
struct BattleBattlerMarker;

/// Controller-timed portrait overlay retained above the modeled battle map.
#[derive(Component)]
struct BattlePortraitMarker;

#[derive(Component)]
struct BattleTransitionMarker;

#[derive(Component)]
struct BattleHudMarker;

#[derive(Component)]
struct BattleCommandMarker;

// Original OAM sprites are independent of the background SCX/SCY registers.
#[derive(Component)]
struct BattleSourceObjectMarker;

#[derive(Component)]
struct FixedBattleCanvasMarker;

#[derive(Component)]
struct BattleWindowFrameMarker;

#[derive(Component)]
struct SceneDialogWindowFrameMarker;

/// The field text-box paper is static across typewriter updates.  It must be
/// retained with its border; retaining only the frame tiles exposes the map
/// through the dialog after the first character advances.
#[derive(Component)]
struct SceneDialogTextBoxBackgroundMarker;

#[derive(Component)]
struct MusicAudioMarker;

#[derive(Component)]
struct TransientAudioMarker;

pub fn run_bevy_shell(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
) -> Result<()> {
    #[cfg(feature = "operation-trace")]
    let _trace = crate::operation_trace::start();
    let multiplayer_config = config.multiplayer.clone();
    let renderer_policy = renderer_policy::RendererPolicy::for_runtime(&runtime);
    #[cfg(all(not(target_arch = "wasm32"), feature = "desktop-app"))]
    let requested_view = config.voxel_view_enabled;
    #[cfg(target_arch = "wasm32")]
    renderer_policy::publish_browser_policy(renderer_policy);
    #[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
    let audit_request = config.performance_audit.clone();
    #[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
    let auditing = audit_request.is_some();
    #[cfg(all(
        feature = "location-tester",
        not(target_arch = "wasm32"),
        not(feature = "performance-audit")
    ))]
    let auditing = false;
    #[cfg(feature = "voxel-view")]
    let voxel_view_enabled = renderer_policy.initial_view(config.voxel_view_enabled);
    #[cfg(feature = "voxel-view")]
    let voxel_camera = config.voxel_camera;
    let window_title = config
        .window_title
        .clone()
        .unwrap_or_else(|| "Pokemon Crystal Rust".to_string());
    #[cfg(feature = "location-tester")]
    let render_test_screenshot = config.render_test_screenshot.clone();
    #[cfg(feature = "location-tester")]
    let render_test_walk = config.render_test_walk.clone();
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    if render_test_walk.as_deref() == Some("north-shore") {
        anyhow::ensure!(
            matches!(&start, BevyShellStart::NewGameAtRuntimeTile { map_name, tile_x: 64, tile_y: 8, .. } if map_name == "MnDuluth")
                && config.quick_save_path.is_none() && config.multiplayer.is_none()
                && config.render_test_measure.is_some()
                && render_measure_validation::progressive_measurement()
                && std::env::var("CRYSTAL_RENDER_TEST_WALK_STEPS").as_deref() == Ok("1")
                && std::env::var("CRYSTAL_RENDER_TEST_WALK_INPUT").as_deref() == Ok("synthetic"),
            "north-shore requires a fresh --measure session at --map MnDuluth --x 64 --y 8"
        );
    }
    #[cfg(feature = "location-tester")]
    let partner_walk = config.render_test_party && render_test_walk.as_deref().is_some_and(|route| {
        !route.is_empty() && route.chars().all(|key| matches!(key, 'U' | 'D' | 'L' | 'R'))
    });
    #[cfg(feature = "location-tester")]
    let preview_mount = config.render_test_preview_mount.map(|(_, mount)| mount);
    #[cfg(feature = "location-tester")]
    let render_test_league = config.render_test_league;
    #[cfg(feature = "location-tester")]
    let render_test_window_size = config.render_test_window_size;
    #[cfg(feature = "location-tester")]
    let render_test_guide_overview = config.render_test_guide_overview;
    #[cfg(feature = "location-tester")]
    let render_test_second_screenshot = config.render_test_second_screenshot.clone();
    #[cfg(feature = "location-tester")]
    let render_test_live = config.render_test_live;
    #[cfg(feature = "location-tester")]
    let render_test_battle = config.render_test_battle;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_study_move = config.render_test_study_move.clone();
    #[cfg(feature = "location-tester")]
    let render_test_controller_move = config.render_test_controller_move.clone();
    #[cfg(feature = "location-tester")]
    let render_test_battle_shiny = config.render_test_battle_shiny;
    #[cfg(feature = "location-tester")]
    let render_test_unown_form = config.render_test_unown_form;
    #[cfg(feature = "location-tester")]
    let render_test_route36_encounter = config.render_test_route36_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_fishing_encounter = config.render_test_fishing_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_walking_encounter = config.render_test_walking_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_surf_encounter = config.render_test_surf_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_cave_encounter = config.render_test_cave_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_ice_encounter = config.render_test_ice_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_gym_encounter = config.render_test_gym_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_falkner_encounter = config.render_test_falkner_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_rival_encounter = config.render_test_rival_encounter;
    #[cfg(feature = "location-tester")]
    let render_test_shadow_ball = config.render_test_shadow_ball;
    #[cfg(feature = "location-tester")]
    let render_test_psychic = config.render_test_psychic;
    #[cfg(feature = "location-tester")]
    let render_test_hyper_beam = config.render_test_hyper_beam;
    #[cfg(feature = "location-tester")]
    let render_test_surf = config.render_test_surf;
    #[cfg(feature = "location-tester")]
    let render_test_size_comparison = config.render_test_size_comparison;
    #[cfg(feature = "location-tester")]
    let render_test_pidgeotto = config.render_test_pidgeotto;
    #[cfg(feature = "location-tester")]
    let render_test_enemy_gust = config.render_test_enemy_gust;
    #[cfg(feature = "location-tester")]
    let render_test_battle_starter = config.render_test_battle_starter.clone();
    #[cfg(feature = "location-tester")]
    let render_test_regional_trainer = config.render_test_regional_trainer.clone();
    #[cfg(feature = "location-tester")]
    let render_test_regional_opponent = config.render_test_regional_opponent.clone();
    #[cfg(feature = "location-tester")]
    let render_test_regional_lead_level = config.render_test_regional_lead_level;
    #[cfg(feature = "location-tester")]
    anyhow::ensure!(render_test_regional_lead_level.is_none()
        || (render_test_battle && render_test_regional_opponent.is_some()
            && render_test_battle_starter.is_some() && render_test_regional_trainer.is_none()
            && render_test_study_move.is_none()),
        "regional lead level only applies to a disposable explicit regional wild battle");
    #[cfg(feature = "location-tester")]
    anyhow::ensure!(render_test_regional_opponent.is_none()
        || (render_test_battle && render_test_battle_starter.is_some()
            && render_test_regional_trainer.is_none()),
        "explicit regional opponent requires an isolated regional wild battle");
    #[cfg(feature = "location-tester")]
    let render_test_poke_ball_failure = config.render_test_poke_ball_failure;
    #[cfg(feature = "voxel-view")]
    let battle_reduced_flashes = config.battle_reduced_flashes;
    #[cfg(feature = "location-tester")]
    anyhow::ensure!(
        !(render_test_battle
            || render_test_route36_encounter
            || render_test_fishing_encounter
            || render_test_surf_encounter
            || render_test_walking_encounter
            || render_test_cave_encounter
            || render_test_ice_encounter
            || render_test_gym_encounter
            || render_test_falkner_encounter
            || render_test_rival_encounter)
            || matches!(&start, BevyShellStart::NewGameAtRuntimeTile { .. }),
        "battle preview only supports a fresh disposable location session"
    );
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_record = config.render_test_record.clone();
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_record_field = config.render_test_record_field;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_record_on_move = config.render_test_record_on_move;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_record_on_capture = config.render_test_record_on_capture;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let render_test_measure = config.render_test_measure.clone();
    #[cfg(all(feature = "location-tester", target_os = "windows", not(target_arch = "wasm32")))]
    let async_walk_pipelines = render_pipeline_diagnostic::async_walk_policy(
        std::env::var("CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES").ok().as_deref(),
        matches!(&start, BevyShellStart::NewGameAtRuntimeTile { .. })
            && config.quick_save_path.is_none() && config.multiplayer.is_none()
            && render_test_walk.as_deref().is_some_and(|route| route == "north-shore" || (!route.is_empty() && route.chars().all(|c| matches!(c, 'R' | 'D' | 'L' | 'U'))))
            && render_pipeline_diagnostic::disposable_walk_output(
                render_test_screenshot.is_some(), render_test_record.is_some(), render_test_measure.is_some(),
                std::env::var("CRYSTAL_RENDER_TEST_WALK_INPUT").as_deref() == Ok("synthetic"),
            )
            && !render_test_live
            && !(render_test_battle || render_test_route36_encounter || render_test_fishing_encounter
                || render_test_surf_encounter || render_test_walking_encounter || render_test_cave_encounter
                || render_test_ice_encounter || render_test_gym_encounter || render_test_falkner_encounter
                || render_test_rival_encounter),
        std::env::var_os("CRYSTAL_LOADING_TRACE").is_some(),
        std::env::var("CRYSTAL_TRACE_PIPELINE_INVENTORY").as_deref() == Ok("1")
            && render_pipeline_diagnostic::inventory_trace_selected(std::env::var("CRYSTAL_LOADING_TRACE_PREFIX").ok().as_deref()),
    ).map_err(anyhow::Error::msg)?;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32"), not(target_os = "windows")))]
    let async_walk_pipelines = {
        anyhow::ensure!(std::env::var("CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES").as_deref() != Ok("1"),
            "asynchronous walking pipeline diagnostic only supports native Windows");
        false
    };
    #[cfg(any(test, feature = "location-tester"))]
    let native_rtc_source = config
        .render_test_hour
        .map(|hour| {
            NativeRtcSource::fixed(RuntimeRtcSample {
                date: config.render_test_date.unwrap_or(GameDate::new(2000, 1, 1)),
                hour,
                minute: 0,
                second: 0,
            })
        })
        .unwrap_or_else(NativeRtcSource::system_local);
    #[cfg(not(any(test, feature = "location-tester")))]
    let native_rtc_source = NativeRtcSource::system_local();
    let native_rtc_source = select_native_rtc_source(
        requires_native_server_clock(
            runtime.data().server_clock,
            startup_policy::is_minnesota(&runtime),
        ),
        native_rtc_source,
    )?;
    // Start the native pools before opening the audio device and preparing
    // the renderer. The immutable Minnesota room catalog can load in parallel.
    #[cfg(not(target_arch = "wasm32"))]
    let native_pools = native_tasks::plugin();
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    let tileset_jobs = tileset_images::preload::Queue::startup(
        voxel_view_enabled && startup_policy::is_minnesota(&runtime),
    );
    let runtime_shell = {
        #[cfg(feature = "operation-trace")]
        let _span = bevy::log::info_span!("crystal_shell_initialize").entered();
        #[cfg(feature = "voxel-view")]
        let _startup_initialize = crystal_voxel_view::loading_trace::span("startup.initialize", || serde_json::json!({}));
        initialize_bevy_runtime_shell(asset_root, runtime, start, config)?
    };
    #[cfg(feature = "location-tester")]
    let runtime_shell = if render_test_rival_encounter {
        anyhow::ensure!(
            !(render_test_battle
                || render_test_route36_encounter
                || render_test_fishing_encounter
                || render_test_surf_encounter
                || render_test_walking_encounter
                || render_test_cave_encounter
                || render_test_ice_encounter
                || render_test_gym_encounter
                || render_test_falkner_encounter),
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_rival_encounter_preview(runtime_shell)?
    } else if render_test_surf_encounter {
        anyhow::ensure!(
            !(render_test_battle
                || render_test_route36_encounter
                || render_test_fishing_encounter
                || render_test_walking_encounter
                || render_test_cave_encounter
                || render_test_ice_encounter
                || render_test_gym_encounter
                || render_test_falkner_encounter),
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_surf_encounter_preview(runtime_shell)?
    } else if render_test_falkner_encounter {
        anyhow::ensure!(
            !(render_test_battle
                || render_test_route36_encounter
                || render_test_fishing_encounter
                || render_test_surf_encounter
                || render_test_walking_encounter
                || render_test_cave_encounter
                || render_test_ice_encounter
                || render_test_gym_encounter),
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_falkner_encounter_preview(runtime_shell)?
    } else if render_test_gym_encounter {
        anyhow::ensure!(
            !(render_test_battle
                || render_test_route36_encounter
                || render_test_fishing_encounter
                || render_test_surf_encounter
                || render_test_walking_encounter
                || render_test_cave_encounter
                || render_test_ice_encounter),
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_gym_encounter_preview(runtime_shell)?
    } else if render_test_walking_encounter
        || render_test_cave_encounter
        || render_test_ice_encounter
    {
        anyhow::ensure!(
            !render_test_battle
                && !render_test_route36_encounter
                && !render_test_fishing_encounter
                && [
                    render_test_walking_encounter,
                    render_test_cave_encounter,
                    render_test_ice_encounter
                ]
                .into_iter()
                .filter(|selected| *selected)
                .count()
                    == 1,
            "field and direct battle fixtures are mutually exclusive"
        );
        let preview = if render_test_ice_encounter {
            WalkingEncounterPreviewMap::IcePathFloor
        } else if render_test_cave_encounter {
            WalkingEncounterPreviewMap::UnionCaveFloor
        } else {
            WalkingEncounterPreviewMap::Route29Grass
        };
        prepare_walking_encounter_preview(runtime_shell, preview)?
    } else if render_test_fishing_encounter {
        anyhow::ensure!(
            !render_test_battle && !render_test_route36_encounter,
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_fishing_encounter_preview(runtime_shell)?
    } else if render_test_route36_encounter {
        anyhow::ensure!(
            !render_test_battle,
            "field and direct battle fixtures are mutually exclusive"
        );
        prepare_route36_encounter_preview(runtime_shell)?
    } else if render_test_battle {
        prepare_immersive_battle_preview(
            runtime_shell,
            render_test_shadow_ball,
            render_test_psychic,
            render_test_hyper_beam,
            render_test_surf,
            render_test_size_comparison,
            render_test_pidgeotto,
            render_test_enemy_gust,
            render_test_poke_ball_failure,
            render_test_battle_starter.as_deref(),
            render_test_regional_trainer.as_deref(),
            render_test_regional_opponent.as_deref(),
            render_test_regional_lead_level,
            render_test_battle_shiny,
            render_test_unown_form,
        )?
    } else {
        runtime_shell
    };
    let multiplayer_runtime = match multiplayer_config {
        Some(BevyMultiplayerConfig::Hosted(config)) => {
            Some(MultiplayerRuntime::new(&runtime_shell, config)?)
        }
        Some(BevyMultiplayerConfig::Meshtastic(config)) => {
            #[cfg(feature = "meshtastic")]
            {
                Some(MultiplayerRuntime::new_meshtastic(&runtime_shell, config)?)
            }
            #[cfg(not(feature = "meshtastic"))]
            {
                let _ = config;
                anyhow::bail!("Meshtastic multiplayer requires --features meshtastic")
            }
        }
        None => None,
    };

    #[cfg(feature = "voxel-view")]
    let _startup_plugins = crystal_voxel_view::loading_trace::span("startup.plugins", || serde_json::json!({}));
    let mut app = App::new();
    app.insert_resource(renderer_policy);
    keyboard_bindings::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    native_navigation::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    handheld_input::install(&mut app);
    #[cfg(all(not(test), not(target_arch = "wasm32")))]
    {
        #[cfg(feature = "operation-trace")]
        let _span = bevy::log::info_span!("crystal_audio_device_open").entered();
        app.insert_non_send(NativeAudioBackend::new()?);
    }
    #[cfg(all(not(test), target_arch = "wasm32"))]
    app.insert_non_send(BrowserAudioBackend::new());
    if let Some(multiplayer_runtime) = multiplayer_runtime {
        app.insert_non_send(multiplayer_runtime);
    }
    let primary_window = low_latency_game_window(window_title);
    #[cfg(feature = "location-tester")]
    let primary_window = {
        let mut window = primary_window;
        if let Some((width, height)) = render_test_window_size {
            anyhow::ensure!(
                (320..=3840).contains(&width) && (288..=2160).contains(&height),
                "capture viewport must be 320..3840 by 288..2160 pixels"
            );
            window.resolution = WindowResolution::new(width, height);
            window.resizable = false;
            window.resize_constraints = bevy::window::WindowResizeConstraints {
                min_width: width as f32,
                max_width: width as f32,
                min_height: height as f32,
                max_height: height as f32,
            };
        }
        // Restrict the measurement override to automated location captures.
        // Ordinary play always uses the normal presentation configuration.
        if render_test_screenshot.is_some() {
            if let Some(value) = std::env::var_os("CRYSTAL_RENDER_TEST_FRAME_LATENCY") {
                let latency = value
                    .to_str()
                    .and_then(|value| value.parse::<u32>().ok())
                    .filter(|value| matches!(*value, 1 | 2))
                    .context("CRYSTAL_RENDER_TEST_FRAME_LATENCY must be 1 or 2")?;
                window.desired_maximum_frame_latency = NonZeroU32::new(latency);
                eprintln!("render-test frame latency: {latency}");
            }
        }
        window
    };
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let headless_capture = match std::env::var("CRYSTAL_RENDER_TEST_HEADLESS") {
        Ok(value) if value == "1" => true,
        Ok(value) if value == "0" => false,
        Err(std::env::VarError::NotPresent) => {
            render_test_screenshot.is_some()
                && !render_test_live
                && render_capture::requested_image_target(false)?
        }
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_HEADLESS must be 0 or 1"),
    };
    #[cfg(not(all(feature = "location-tester", not(target_arch = "wasm32"))))]
    let headless_capture = false;
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    let cpu_profile = native_profile::cpu_only();
    #[cfg(not(all(feature = "native-2d-profile", not(target_arch = "wasm32"))))]
    let cpu_profile = false;
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    anyhow::ensure!(
        !headless_capture
            || ((auditing
                || render_test_screenshot.is_some()
                || render_test_measure.is_some()
                || render_test_record.is_some())
                && !render_test_live
                && render_capture::requested_image_target(render_test_live)?),
        "headless capture requires a screenshot, recording or measurement with an image target"
    );
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    anyhow::ensure!(
        !headless_capture
            || render_test_measure.is_none()
            || std::env::var("CRYSTAL_MEASURE_3D_VALIDATION").as_deref() == Ok("on"),
        "headless measurement requires CRYSTAL_MEASURE_3D_VALIDATION=on"
    );
    let plugins = DefaultPlugins.build();
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    let plugins = if cpu_profile {
        plugins.disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
    } else {
        plugins
    };
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let plugins = if headless_capture {
        plugins.disable::<bevy::winit::WinitPlugin>()
    } else {
        plugins
    };
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let plugins = if headless_capture && bevy::log::tracing::dispatcher::has_been_set() {
        // A headless batch creates fresh Apps but keeps the process subscriber.
        plugins.disable::<bevy::log::LogPlugin>()
    } else {
        plugins
    };
    #[cfg(not(target_arch = "wasm32"))]
    let plugins = plugins.set(native_pools);
    #[cfg(any(
        all(target_os = "windows", feature = "desktop-app"),
        all(feature = "standalone", not(feature = "voxel-view"), not(target_arch = "wasm32"))
    ))]
    let plugins = {
        #[cfg(target_os = "windows")]
        use bevy::render::settings::Backends;
        use bevy::render::settings::WgpuSettings;

        // Some Windows Vulkan drivers select an adapter but report no usable
        // present modes when the window opens. Keep WGPU_BACKEND selectable.
        let settings = WgpuSettings {
            #[cfg(target_os = "windows")]
            backends: Some(Backends::from_env().unwrap_or(Backends::DX12)),
            // Small 2D surfaces don't need performance-mode GPU heap blocks.
            #[cfg(all(feature = "standalone", not(feature = "voxel-view")))]
            memory_hints: bevy::render::settings::MemoryHints::MemoryUsage,
            ..default()
        };
        plugins.set(bevy::render::RenderPlugin {
            render_creation: settings.into(),
            ..default()
        })
    };
    #[cfg(all(target_arch = "wasm32", feature = "browser-webgpu"))]
    let plugins = plugins.set(bevy::render::RenderPlugin {
        render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(
            crate::browser_backend::settings(),
        )),
        ..default()
    });
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let plugins = if render_test_screenshot.is_some() && !render_test_live {
        // One-shot capture exits from the image-save callback. Keeping its
        // render world on the main thread avoids waiting for RenderAppChannels
        // during Winit teardown. Live review and ordinary play stay pipelined.
        plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
    } else {
        plugins
    };
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    let plugins = if async_walk_pipelines {
        // Diagnostic-only: use the already selected native Windows RenderPlugin
        // policy, retaining its normal asynchronous compilation. The independent
        // trace inventory reports cold shaders; this is NOT a strict screenshot
        // or native visual acceptance mode. No save/config changes.
        eprintln!("native walking diagnostic: shipping Windows async pipeline policy; local inventory required");
        plugins
    } else if render_test_screenshot.is_some() || render_test_measure.is_some() {
        // Screenshots and timing warmups must include fully compiled pipelines.
        // Otherwise a fast warmup can accept terrain while character bodies are
        // still compiling, measuring an incomplete scene.
        plugins.set(bevy::render::RenderPlugin {
            synchronous_pipeline_compilation: true,
            ..default()
        })
    } else {
        plugins
    };
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    let plugins = if cpu_profile {
        plugins
            .disable::<bevy::render::RenderPlugin>()
            .disable::<bevy::core_pipeline::CorePipelinePlugin>()
            .disable::<bevy::sprite_render::SpriteRenderPlugin>()
            .disable::<bevy::ui_render::UiRenderPlugin>()
    } else {
        plugins
    };
    #[cfg(feature = "operation-trace")]
    let plugins = plugins.disable::<bevy::log::LogPlugin>();
    let clear_color = if cfg!(all(feature = "desktop-app", not(target_arch = "wasm32"))) {
        Color::BLACK
    } else {
        Color::srgb(0.05, 0.07, 0.06)
    };
    app.insert_resource(ClearColor(clear_color))
        .insert_resource(runtime_shell)
        // Oak fades, script emotes, and WaitSFX are Game Boy frame loops.
        // Keep driving them while the host window is unfocused; reactive
        // low-power mode can be suspended by macOS and strand those loops.
        .insert_resource(low_power_unfocused_game_winit_settings())
        .insert_resource(native_rtc_source)
        .insert_resource(RuntimeTickTimer::new(f64::from(GAME_TICK_SECONDS)))
        .insert_resource(VisibleSequenceTickClock::realtime())
        .insert_resource(BattlePresentationOriginFrame::default())
        .init_resource::<crystal_render_api::BattleLocationFrame>()
        .insert_resource(RenderedViewport::default())
        .insert_resource(RenderedTilesetArt {
            #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
            tileset_jobs,
            ..default()
        })
        .insert_resource(HudMode::Status)
        .add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(primary_window),
            ..default()
        }))
        .add_systems(Startup, setup_shell_view)
        .add_systems(
            PostUpdate,
            bell_gust::paint
                .after(bevy::camera::CameraUpdateSystems)
                .before(bevy::asset::AssetEventSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            northstar_transition::sync
                .after(bevy::camera::CameraUpdateSystems)
                .before(bevy::asset::AssetEventSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            Update,
            apply_save_management
                .before(apply_player_customization)
                .before(poll_multiplayer)
                .before(apply_keyboard_input),
        )
        .add_systems(
            Update,
            apply_player_customization
                .before(poll_multiplayer)
                .before(apply_keyboard_input),
        )
        .add_systems(Update, poll_multiplayer.before(apply_keyboard_input))
        .add_systems(
            Update,
            release_input_on_focus_loss.before(apply_keyboard_input),
        )
        .add_systems(Update, apply_keyboard_input)
        .add_systems(Update, apply_runtime_hotkeys.after(apply_keyboard_input))
        .add_systems(
            Update,
            drain_unused_runtime_ticks.after(apply_runtime_hotkeys),
        )
        .add_systems(
            Update,
            sync_visible_player_sprite
                .after(drain_unused_runtime_ticks)
                .after(render_playfield),
        )
        .add_systems(Update, sync_visible_ledge_jump.after(render_playfield))
        .add_systems(Update, northstar_gear::flight::animate.after(render_playfield))
        .add_systems(
            Update,
            (
                sync_visible_script_jump.after(render_playfield),
                sync_visible_script_tree_shake.after(render_playfield),
                sync_visible_stationary_movement_effect.after(render_playfield),
            ),
        )
        .add_systems(
            Update,
            sync_visible_object_sprites
                .after(drain_unused_runtime_ticks)
                .after(render_playfield),
        )
        .add_systems(
            Update,
            tick_visible_screen_fade
                .after(drain_unused_runtime_ticks)
                .before(render_playfield),
        )
        .add_systems(
            Update,
            sync_visible_earthquake_camera.after(drain_unused_runtime_ticks),
        )
        .add_systems(
            Update,
            drain_runtime_audio_events.after(apply_runtime_hotkeys),
        )
        .add_systems(
            Update,
            tick_visible_title_screen.after(drain_runtime_audio_events),
        )
        .add_systems(
            Update,
            sync_runtime_title_music.after(tick_visible_title_screen),
        )
        .add_systems(
            Update,
            sync_runtime_battle_music.after(sync_runtime_title_music),
        )
        .add_systems(
            Update,
            sync_runtime_current_music.after(sync_runtime_battle_music),
        )
        .add_systems(
            Update,
            queue_battle_intro_cry.after(sync_runtime_current_music),
        )
        .add_systems(Update, play_pending_audio.after(queue_battle_intro_cry))
        .add_systems(
            Update,
            publish_visible_battle_location
                .after(play_pending_audio)
                .after(tick_visible_screen_fade)
                .before(render_playfield),
        )
        .add_systems(
            Update,
            publish_visible_battle_origin
                .after(publish_visible_battle_location)
                .after(play_pending_audio)
                .after(tick_visible_screen_fade)
                .before(render_playfield),
        )
        .add_systems(
            Update,
            bell_gust::advance.after(apply_runtime_hotkeys).before(play_pending_audio).before(render_playfield),
        )
        .add_systems(
            Update,
            render_playfield
                .after(play_pending_audio)
                .in_set(crystal_render_api::WorldRenderSet::ClassicWorld),
        )
        .add_systems(
            Update,
            apply_visible_battle_screen_offset.after(render_playfield),
        )
        .add_systems(Update, northstar_battle_motion::animate.after(render_playfield))
        .add_systems(Update, menu_pokemon::walk.after(render_playfield))
        .add_systems(
            PostUpdate,
            (minnesota_field_ink::animate, canoe_motion::animate, minnesota_battle_backdrop::animate)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            outdoor_precipitation::animate
                .after(bevy::camera::CameraUpdateSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            Update,
            wading_waterline::draw
                .after(sync_visible_player_sprite)
                .after(render_playfield),
        )
        .add_systems(
            Update,
            minnesota_grass_priority::draw
                .after(sync_visible_player_sprite)
                .after(sync_visible_object_sprites)
                .after(sync_visible_script_jump)
                .after(sync_visible_stationary_movement_effect)
                .after(render_playfield),
        )
        .add_systems(
            Update,
            party_follower::draw
                .after(sync_visible_player_sprite)
                .after(sync_visible_object_sprites)
                .after(sync_visible_ledge_jump)
                .after(sync_visible_script_jump)
                .after(sync_visible_stationary_movement_effect),
        )
        .add_systems(
            Update,
            field_life::ground::draw
                .after(party_follower::draw)
                .after(wading_waterline::draw)
                .after(sync_visible_object_sprites)
                .after(sync_visible_ledge_jump)
                .after(sync_visible_script_jump)
                .after(sync_visible_script_tree_shake)
                .after(sync_visible_stationary_movement_effect),
        )
        .add_systems(Update, render_screen_fade_overlay.after(render_playfield))
        .add_systems(Update, northstar_postcard::fade.after(render_playfield))
        .add_systems(
            Update,
            sync_multiplayer_ghosts
                .after(render_playfield)
                .after(sync_visible_player_sprite),
        )
        .add_systems(Update, render_poison_flash_overlay.after(render_playfield))
        .add_systems(Update, refresh_status_text.after(render_playfield))
        .add_systems(Update, refresh_dialog_text.after(refresh_status_text))
        .add_systems(Update, refresh_battle_text.after(refresh_dialog_text))
        .add_systems(Update, refresh_shell_panels.after(refresh_battle_text));
    #[cfg(feature = "dev-tools")]
    dev_tools::install(&mut app);
    if !cpu_profile {
        source_sprite_renderer::install(&mut app);
    }
    northstar_rescue::ascent::install(&mut app);
    #[cfg(feature = "voxel-view")]
    gym_alert::install(&mut app);
    #[cfg(feature = "voxel-view")]
    northstar_rescue::signal::install(&mut app);
    // Native 2D map composites use retained GPU uploads too. Install their
    // image pipeline even when the optional voxel renderer is not compiled.
    app.add_plugins(crystal_render_api::VisualWorldRenderPlugin);
    #[cfg(feature = "voxel-view")]
    app.add_systems(
        Update,
        sync_native_healing_sprite_visibility.after(crystal_render_api::WorldRenderSet::RenderSync),
    );
    #[cfg(feature = "voxel-view")]
    app.add_systems(
        Update,
        sync_immersive_battle_layers.after(crystal_render_api::WorldRenderSet::RenderSync),
    )
    .add_systems(
        Update,
        clear_inactive_visual_battle
            .after(render_playfield)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    )
    .add_systems(
        Update,
        summit_backdrop::publish
            .after(publish_visual_world_frame)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    );
    #[cfg(feature = "voxel-view")]
    install_world_actor_publication(&mut app);
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    app.add_systems(
        Update,
        northstar_transition::park_covered_field.after(sync_immersive_battle_layers),
    );
    #[cfg(all(feature="voxel-view",not(target_arch="wasm32")))]
    app.add_systems(Update,battle_species_prewarm::run
        .before(render_playfield).in_set(crystal_render_api::WorldRenderSet::ClassicWorld));

    #[cfg(feature = "voxel-view")]
    app.add_systems(
        Update,
        publish_visual_world_entry_effect
            .after(publish_visual_world_frame)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    );
    #[cfg(feature = "voxel-view")]
    app.init_resource::<destination_preload::PublishedDestination>()
        .add_systems(
            Update,
            destination_preload::publish
                .after(publish_visual_world_frame)
                .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
        );
    #[cfg(feature = "voxel-view")]
    app.add_systems(
        PostUpdate,
        publish_social_heads
            .after(bevy::transform::TransformSystems::Propagate)
            .after(crystal_voxel_view::ActorHeadProjection),
    );
    #[cfg(feature = "voxel-view")]
    {
        projected_source_oam::install(&mut app);
        let battle_ui_layout = (
            publish_immersive_battle_canvas,
            sync_immersive_battle_ui_layout,
            sync_immersive_battle_portrait_layout,
            sync_immersive_battle_source_object_layout,
        )
            .chain()
            .in_set(crystal_render_api::BattleCanvasExtract)
            .before(bevy::camera::CameraUpdateSystems)
            .before(bevy::transform::TransformSystems::Propagate);
        #[cfg(feature = "fullscreen-scaling")]
        let battle_ui_layout = battle_ui_layout.after(sync_fullscreen_world_layout);
        app.add_systems(PostUpdate, battle_ui_layout);
    }
    #[cfg(not(feature = "voxel-view"))]
    app.add_systems(
        PostUpdate,
        publish_social_heads.after(bevy::transform::TransformSystems::Propagate),
    );
    #[cfg(target_arch = "wasm32")]
    app.add_systems(
        Update,
        apply_webmcp_input
            .before(poll_multiplayer)
            .before(apply_keyboard_input),
    )
    .add_systems(PostUpdate, finish_webmcp_request)
    .add_systems(
        PostUpdate,
        publish_browser_text_view.after(finish_webmcp_request),
    )
    .add_systems(PostUpdate, autosave_browser_progress);
    #[cfg(all(target_arch = "wasm32", feature = "voxel-view"))]
    app.add_systems(PostUpdate, trace_browser_render_memory);
    #[cfg(all(target_arch = "wasm32", feature = "voxel-view"))]
    app.add_systems(
        Update,
        apply_browser_voxel_view
            .in_set(crystal_voxel_view::VoxelCameraInput)
            .before(apply_keyboard_input)
            .before(crystal_render_api::WorldRenderSet::PresentationExtract),
    );
    #[cfg(feature = "fullscreen-scaling")]
    app.add_systems(Startup, setup_fullscreen_scene)
        .add_systems(
            PostUpdate,
            (
                sync_fullscreen_scaling.before(minnesota_battle_backdrop::animate),
                sync_fullscreen_scene_layout,
                sync_fullscreen_world_layout,
            )
                .chain()
                .before(bevy::camera::CameraUpdateSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    #[cfg(feature = "voxel-view")]
    app.insert_resource(crystal_voxel_view::VoxelViewSettings {
        enabled: voxel_view_enabled,
        allow_f3_toggle: renderer_policy.voxel_allowed && !cfg!(target_arch = "wasm32"),
        camera: renderer_policy.initial_camera(voxel_camera),
    })
    .insert_resource(if battle_reduced_flashes {
        crystal_render_api::BattleFlashMode::Reduced
    } else {
        crystal_render_api::BattleFlashMode::Full
    })
    .insert_resource(crystal_voxel_view::ReducedMotion(
        northstar_opening::prefers_reduced_motion(),
    ))
    .add_systems(
        Update,
        menu_pokemon::show_model
            .after(render_playfield)
            .after(crystal_render_api::WorldRenderSet::RenderSync)
            .before(menu_pokemon::animate),
    )
    .add_systems(Update, outings::show::stage::present
        .after(render_playfield)
        .after(crystal_render_api::WorldRenderSet::RenderSync))
    .add_systems(
        Update,
        menu_pokemon::animate
            .after(render_playfield)
            .run_if(|motion: Res<crystal_voxel_view::ReducedMotion>| !motion.0),
    )
    .add_plugins(crystal_voxel_view::VoxelViewPlugin)
    .configure_sets(
        Update,
        crystal_voxel_view::VoxelCameraInput
            .before(apply_keyboard_input)
            .before(crystal_render_api::WorldRenderSet::PresentationExtract),
    )
    .add_systems(
        Startup,
        configure_voxel_composite_camera.after(setup_shell_view),
    )
    .add_systems(
        Update,
        sync_manual_world_view_layers
            .after(crystal_render_api::WorldRenderSet::RenderSync)
            .after(minnesota_grass_priority::draw),
    );
    #[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
    if let Some(sink) = crystal_voxel_view::loading_trace::gameplay_sink() {
        crystal_core::profiling::install(sink);
    }
    #[cfg(all(feature = "voxel-view", not(test)))]
    field_ambience::install(&mut app);
    #[cfg(all(
        feature = "location-tester",
        feature = "voxel-view",
        not(target_arch = "wasm32")
    ))]
    visibility_census::register(&mut app);
    #[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
    app.add_systems(
        Update,
        trace_native_overworld_movement
            .after(crystal_render_api::WorldRenderSet::RenderSync)
            .after(sync_manual_world_view_layers),
    );
    #[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
    if std::env::var_os("CRYSTAL_RENDER_TRACE").is_some()
        && let Some(render_app) = app.get_sub_app_mut(RenderApp)
    {
        render_app
            .init_resource::<NativeRenderTraceState>()
            .add_systems(
                Render,
                trace_native_render_start.before(RenderSystems::CreateViews),
            )
            .add_systems(
                Render,
                trace_native_render_managed
                    .after(RenderSystems::CreateViews)
                    .before(RenderSystems::Queue),
            )
            .add_systems(
                Render,
                trace_native_render_queued
                    .after(RenderSystems::PhaseSort)
                    .before(RenderSystems::Prepare),
            )
            .add_systems(
                Render,
                trace_native_render_prepared
                    .after(RenderSystems::Prepare)
                    .before(RenderSystems::Render),
            )
            .add_systems(
                Render,
                trace_native_render_presented
                    .after(RenderSystems::Render)
                    .before(RenderSystems::Cleanup),
            );
    }
    #[cfg(feature = "location-tester")]
    if let Some(path) = render_test_screenshot.clone() {
        #[cfg(feature = "voxel-view")]
        if let Some((width,height))=render_test_guide_overview {
            app.insert_resource(crystal_voxel_view::GuideOverviewCapture{pixels:UVec2::new(width,height)});
        }
        render_capture::install(
            &mut app,
            path,
            render_test_second_screenshot.clone(),
            render_test_live,
            partner_walk,
        )?;
    }
    #[cfg(feature = "location-tester")]
    if let Some(route) = render_test_walk.as_deref() {
        let walk_path = render_test_screenshot.clone();
        #[cfg(not(target_arch = "wasm32"))]
        let walk_path = walk_path.or_else(|| {
            render_test_record
                .as_ref()
                .or(render_test_measure.as_ref())
                .map(|(path, _)| path.join("walk.png"))
        });
        #[cfg(not(target_arch = "wasm32"))]
        // A recording already owns bounded frame readbacks. Independent
        // per-step screenshots compete for the same GPU callback pipeline.
        let capture_steps = render_test_measure.is_none() && render_test_record.is_none();
        #[cfg(target_arch = "wasm32")]
        let capture_steps = true;
        render_walk::install(
            &mut app,
            route,
            walk_path
                .as_deref()
                .context("--walk requires a screenshot or recording path")?,
            capture_steps,
            render_test_league,
            preview_mount,
        )?;
    }
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    if let Some((directory, seconds)) = render_test_record.as_ref() {
        let explicit_move_study = render_test_study_move.is_some();
        if render_test_controller_move.is_some() {
            anyhow::ensure!(headless_capture && render_test_battle && !explicit_move_study
                && !render_test_record_on_move && !render_test_record_on_capture
                && std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_TARGET").as_deref() == Ok("image"),
                "real controller move proof requires a separate headless native image recorder");
        }
        if let Some(move_id) = render_test_study_move {
            anyhow::ensure!(render_test_battle, "move study requires an isolated battle");
            install_move_study(&mut app, move_id)?;
        }
        render_record::install(
            &mut app,
            directory,
            *seconds,
            true,
            render_test_record_on_move,
            render_test_record_on_capture,
            render_test_record_field,
            explicit_move_study,
        )?;
        if let Some(move_id) = render_test_controller_move {
            install_controller_move_proof(&mut app, move_id)?;
        }
    }
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    if let Some((directory, seconds)) = render_test_measure.as_ref() {
        render_record::install(&mut app, directory, *seconds, false, false, false, false, false)?;
    }
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    if headless_capture {
        let interval = if auditing || render_test_measure.is_some() {
            std::time::Duration::ZERO
        } else {
            std::time::Duration::from_millis(16)
        };
        app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(interval));
    }
    #[cfg(all(feature = "performance-audit", not(target_arch = "wasm32")))]
    if let Some(request) = audit_request {
        performance_audit::install(&mut app, request)?;
    } else if render_test_measure.is_some() && std::env::var_os("CRYSTAL_WALK_DIAGNOSTICS").is_some() {
        walk_diagnostics::install(&mut app);
    }
    #[cfg(all(not(target_arch = "wasm32"), feature = "desktop-app"))]
    if !headless_capture && !cpu_profile {
        desktop_settings::install(&mut app, requested_view);
    }
    #[cfg(target_os = "macos")]
    let native_window_keepalive = if headless_capture {
        None
    } else {
        Some(native_window_lifetime::retain_primary(&mut app)?)
    };
    #[cfg(feature = "location-tester")]
    let verified_pc_lcd = VerifiedPcLcdCapture::default();
    #[cfg(feature = "location-tester")]
    app.insert_resource(verified_pc_lcd.clone());
    #[cfg(not(target_arch = "wasm32"))]
    source_view_schedule::install(&mut app);
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    native_profile::install(&mut app);
    #[cfg(feature = "voxel-view")]
    drop(_startup_plugins);
    let app_exit = app.run();
    #[cfg(target_os = "macos")]
    // The runner has now returned/dropped its render world. Release the final
    // native-window owner here on main, after RenderAppChannels has shut down.
    drop(native_window_keepalive);
    anyhow::ensure!(app_exit.is_success(), "render session exited with an error");

    #[cfg(feature = "location-tester")]
    if let Some(path) = render_test_screenshot.as_deref() {
        // The native guide owns its exact map-sized image target; tiny rooms
        // are correctly smaller than a gameplay screenshot. Never relax the
        // minimum for a normal or second paired gameplay readback.
        if let Some(expected) = render_test_guide_overview {
            validate_render_test_guide_screenshot(path, expected)?;
        } else {
            validate_render_test_screenshot_with_pc_lcd(
                path,
                verified_pc_lcd.0.load(std::sync::atomic::Ordering::Relaxed),
            )?;
        }
    }
    #[cfg(feature = "location-tester")]
    if let Some(path) = render_test_second_screenshot.as_deref() {
        validate_render_test_screenshot_with_pc_lcd(
            path,
            verified_pc_lcd.0.load(std::sync::atomic::Ordering::Relaxed),
        )?;
    }

    Ok(())
}

#[cfg(all(target_arch = "wasm32", feature = "voxel-view"))]
fn trace_browser_render_memory(
    time: Res<Time<Real>>,
    mut last: Local<f64>,
    mut enabled: Local<Option<bool>>,
    meshes: Res<Assets<Mesh>>,
    draws: Query<&ViewVisibility, With<Mesh3d>>,
) {
    use wasm_bindgen::JsCast;
    let enabled = enabled.get_or_insert_with(|| {
        web_sys::window()
            .and_then(|window| window.location().search().ok())
            .and_then(|search| web_sys::UrlSearchParams::new_with_str(&search).ok())
            .and_then(|params| params.get("loading-trace"))
            .as_deref()
            == Some("on")
    });
    if !*enabled || time.elapsed_secs_f64() - *last < 5.0 {
        return;
    }
    *last = time.elapsed_secs_f64();
    let memory = wasm_bindgen::memory().unchecked_into::<js_sys::WebAssembly::Memory>();
    let bytes = memory
        .buffer()
        .unchecked_into::<js_sys::ArrayBuffer>()
        .byte_length();
    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console, js_name = info)]
        fn report_render_memory(message: &str);
    }
    report_render_memory(&format!(
        "geothite render memory: wasm_mib={} meshes={} entities={} visible={}",
        bytes / (1024 * 1024),
        meshes.len(),
        draws.iter().count(),
        draws.iter().filter(|visible| visible.get()).count()
    ));
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
#[derive(Default)]
struct NativeMovementTraceState {
    enabled: Option<bool>,
    frame: u64,
    last_at: Option<Instant>,
    last_player_position: Option<Vec3>,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
#[derive(Resource, Default)]
struct NativeRenderTraceState {
    frame: u64,
    started_at: Option<Instant>,
    managed_at: Option<Instant>,
    queued_at: Option<Instant>,
    prepared_at: Option<Instant>,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_render_start(mut trace: ResMut<NativeRenderTraceState>) {
    trace.frame = trace.frame.saturating_add(1);
    trace.started_at = Some(Instant::now());
    trace.managed_at = None;
    trace.queued_at = None;
    trace.prepared_at = None;
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_render_managed(mut trace: ResMut<NativeRenderTraceState>) {
    trace.managed_at = Some(Instant::now());
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_render_queued(mut trace: ResMut<NativeRenderTraceState>) {
    trace.queued_at = Some(Instant::now());
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_render_prepared(mut trace: ResMut<NativeRenderTraceState>) {
    trace.prepared_at = Some(Instant::now());
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_render_presented(trace: Res<NativeRenderTraceState>) {
    let (Some(started_at), Some(managed_at), Some(queued_at), Some(prepared_at)) = (
        trace.started_at,
        trace.managed_at,
        trace.queued_at,
        trace.prepared_at,
    ) else {
        return;
    };
    let presented_at = Instant::now();
    eprintln!(
        "crystal-bevy render_trace frame={} manage_us={} queue_us={} prepare_us={} render_present_us={} total_us={}",
        trace.frame,
        managed_at.duration_since(started_at).as_micros(),
        queued_at.duration_since(managed_at).as_micros(),
        prepared_at.duration_since(queued_at).as_micros(),
        presented_at.duration_since(prepared_at).as_micros(),
        presented_at.duration_since(started_at).as_micros(),
    );
}

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
fn trace_native_overworld_movement(
    runtime_shell: Res<BevyRuntimeShell>,
    tick_timer: Res<RuntimeTickTimer>,
    visual_frame: Res<crystal_render_api::VisualWorldFrame>,
    players: Query<&Transform, With<PlayerMarker>>,
    mut trace: Local<NativeMovementTraceState>,
) {
    let enabled = *trace
        .enabled
        .get_or_insert_with(|| std::env::var_os("CRYSTAL_MOVEMENT_TRACE").is_some());
    if !enabled {
        return;
    }

    let now = Instant::now();
    let host_us = trace
        .last_at
        .map_or(0, |last_at| now.duration_since(last_at).as_micros());
    trace.last_at = Some(now);
    trace.frame = trace.frame.saturating_add(1);

    let player_position = players.single().ok().map(|transform| transform.translation);
    let delta = player_position
        .zip(trace.last_player_position)
        .map_or(Vec3::ZERO, |(current, previous)| current - previous);
    trace.last_player_position = player_position;

    let snapshot = runtime_shell.shell.snapshot().ok();
    let tile = snapshot.as_ref().map(|snapshot| snapshot.overworld.tile);
    let facing = snapshot.as_ref().map(|snapshot| snapshot.overworld.facing);
    let moving = runtime_shell.player_walk_frame_ticks > 0;
    let voxel_enabled = runtime_shell.shell.snapshot().is_ok() && visual_frame.active;
    if moving || delta != Vec3::ZERO || host_us >= 25_000 {
        let position = player_position.unwrap_or(Vec3::ZERO);
        eprintln!(
            "crystal-bevy movement_trace frame={} host_us={} voxel_active={} moving={} walk_remaining={} subframe={:.4} tile={:?} facing={:?} player_x={:.3} player_y={:.3} delta_x={:.3} delta_y={:.3} terrain_revision={}",
            trace.frame,
            host_us,
            voxel_enabled,
            moving,
            runtime_shell.player_walk_frame_ticks,
            tick_timer.presentation_subframe(),
            tile,
            facing,
            position.x,
            position.y,
            delta.x,
            delta.y,
            visual_frame.terrain_revision,
        );
    }
}

#[cfg(feature = "voxel-view")]
fn configure_voxel_composite_camera(
    mut commands: Commands,
    mut cameras: Query<(Entity, &mut Camera), With<MainCameraMarker>>,
) {
    for (entity, mut camera) in &mut cameras {
        camera.order = 1;
        camera.clear_color = bevy::camera::ClearColorConfig::None;
        commands.entity(entity).insert((
            bevy::camera::visibility::RenderLayers::layer(0),
            crystal_voxel_view::WorldOverlayCamera,
        ));
    }
}

#[cfg(feature = "voxel-view")]
impl RenderedViewport {
    fn select_field_output(
        &mut self,
        enabled: bool,
        status: Option<&crystal_voxel_view::VoxelViewStatus>,
    ) {
        // Only a manual transition out of classic starts a handoff. Once
        // presented, the modeled view owns subsequent movement and streaming.
        if !enabled {
            self.classic_field_visible = true;
        } else if self.classic_field_visible && status.is_some_and(|view| {
            view.active && view.active_frames >= 2
                && !view.progressive && !view.warming_field && !view.scene_held
                && !view.models_pending && !view.profiles_pending && !view.terrain_pending
        }) {
            self.classic_field_visible = false;
        }
    }
}

#[cfg(feature = "voxel-view")]
fn sync_manual_world_view_layers(
    settings: Res<crystal_voxel_view::VoxelViewSettings>,
    rendered: Option<Res<RenderedViewport>>,
    mut last_enabled: Local<Option<bool>>,
    mut commands: Commands,
    classic_world: Query<
        Entity,
        Or<(
            With<PlayfieldTile>,
            With<PlayerMarker>,
            With<party_follower::Companion>,
            With<MultiplayerGhost>,
            With<ObjectMarker>,
            With<JumpShadowMarker>,
            With<GrassRustleMarker>,
            With<minnesota_grass_priority::ForegroundPiece>,
            With<classic_seam_actors::Projected>,
        )>,
    >,
    added_classic_world: Query<
        Entity,
        Or<(
            Added<PlayfieldTile>,
            Added<PlayerMarker>,
            Added<party_follower::Companion>,
            Added<MultiplayerGhost>,
            Added<ObjectMarker>,
            Added<JumpShadowMarker>,
            Added<GrassRustleMarker>,
            Added<minnesota_grass_priority::ForegroundPiece>,
            Added<classic_seam_actors::Projected>,
        )>,
    >,
) {
    let modeled = settings.enabled && !rendered.is_some_and(|view| view.classic_field_visible);
    let mode_changed = last_enabled.replace(modeled) != Some(modeled);
    let entities = if mode_changed {
        classic_world.iter().collect::<Vec<_>>()
    } else {
        added_classic_world.iter().collect::<Vec<_>>()
    };
    for entity in entities {
        if modeled {
            // Park only the world. UI, dialogue, battle and fades stay on layer 0.
            commands
                .entity(entity)
                .insert(bevy::camera::visibility::RenderLayers::layer(
                    crystal_voxel_view::HIDDEN_CLASSIC_WORLD_RENDER_LAYER,
                ));
        } else {
            commands
                .entity(entity)
                .remove::<bevy::camera::visibility::RenderLayers>();
        }
    }
}

#[cfg(any(test, feature = "location-tester"))]
mod preserve_preview;

#[cfg(feature = "location-tester")]
mod render_capture;

#[cfg(feature = "location-tester")]
#[derive(Resource, Clone, Default)]
struct VerifiedPcLcdCapture(std::sync::Arc<std::sync::atomic::AtomicBool>);

#[cfg(feature = "location-tester")]
fn validate_render_test_screenshot(path: &Path) -> Result<()> {
    validate_render_test_screenshot_with_pc_lcd(path, false)
}

#[cfg(feature = "location-tester")]
fn validate_render_test_screenshot_with_pc_lcd(path: &Path, verified_pc_lcd: bool) -> Result<()> {
    validate_render_test_screenshot_pixels(path, verified_pc_lcd, None)
}

#[cfg(feature = "location-tester")]
fn validate_render_test_guide_screenshot(path: &Path, expected: (u32,u32)) -> Result<()> {
    let (width,height)=expected;
    anyhow::ensure!(width>0 && height>0 && width%16==0 && height%16==0,
        "Guide capture needs an exact nonempty native core-size target");
    let sidecar=path.with_extension("guide.json");
    let bytes=std::fs::read(&sidecar)
        .with_context(|| format!("read native Guide capture receipt {}",sidecar.display()))?;
    let receipt:serde_json::Value=serde_json::from_slice(&bytes)?;
    // This is the receipt emitted by the same native readback callback, not
    // the Guide UI, an external resized image or a gameplay fallback.
    anyhow::ensure!(
        receipt["projection"]==serde_json::json!("native-orthographic-north-up")
            && receipt["origin"]==serde_json::json!([0,0])
            && receipt["pixels"]==serde_json::json!([width,height])
            && receipt["coreSize"]==serde_json::json!([width/16,height/16])
            && receipt["sourceGrid"]==serde_json::json!([width/8,height/8])
            && receipt["map"].as_str().is_some_and(|map|!map.is_empty()),
        "native Guide receipt {} does not prove the exact complete map target",sidecar.display());
    // Guide images still need the normal four-color and dynamic-range proof;
    // only the authorized exact size differs.
    validate_render_test_screenshot_pixels(path,false,Some(expected))
}

#[cfg(feature = "location-tester")]
fn validate_render_test_screenshot_pixels(path: &Path, verified_pc_lcd: bool,
    guide_size: Option<(u32,u32)>) -> Result<()> {
    let screenshot = image::open(path)
        .with_context(|| format!("read Bevy render-test screenshot {}", path.display()))?
        .into_rgba8();
    let (width, height) = screenshot.dimensions();
    if let Some((expected_width,expected_height))=guide_size {
        anyhow::ensure!((width,height)==(expected_width,expected_height),
            "native Guide screenshot {} is {width}x{height}, expected exact {expected_width}x{expected_height}",path.display());
    } else {
        anyhow::ensure!(
            width >= 640 && height >= 576,
            "Bevy render-test screenshot {} is only {width}x{height}",
            path.display()
        );
    }

    let mut colors = std::collections::BTreeSet::new();
    let mut min_luma = u32::MAX;
    let mut max_luma = 0_u32;
    for pixel in screenshot.pixels() {
        let [red, green, blue, alpha] = pixel.0;
        if alpha == 0 {
            continue;
        }
        colors.insert([red, green, blue]);
        let luma = 299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue);
        min_luma = min_luma.min(luma);
        max_luma = max_luma.max(luma);
    }
    anyhow::ensure!(
        colors.len() >= if verified_pc_lcd { 3 } else { 4 }
            && max_luma.saturating_sub(min_luma) >= 32_000,
        "Bevy render-test screenshot {} is a blank/uniform frame ({} colors, luma range {})",
        path.display(),
        colors.len(),
        max_luma.saturating_sub(min_luma) as f32 / 1000.0
    );
    println!(
        "verified visible Bevy screenshot: {} ({width}x{height}, {} colors, luma range {:.1})",
        path.display(),
        colors.len(),
        max_luma.saturating_sub(min_luma) as f32 / 1000.0
    );
    Ok(())
}

fn add_visible_shell_smoke_party(
    runtime_shell: &mut BevyRuntimeShell,
    party: &[VisibleShellSmokePokemon],
) -> Result<()> {
    let trainer = runtime_shell.shell.snapshot()?.trainer;
    for pokemon in party {
        runtime_shell.shell.add_party_pokemon(
            &pokemon.species_id,
            pokemon.level,
            pokemon.held_item_id.clone(),
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(10, 10, 10, 10),
        )?;
    }
    Ok(())
}

pub fn smoke_visible_shell_start_menu(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
    party: &[VisibleShellSmokePokemon],
    bag_items: &[VisibleShellSmokeItem],
) -> Result<VisibleShellStartMenuSmoke> {
    let smoke_player_name = config.smoke_player_name.clone();
    let mut runtime_shell = initialize_bevy_runtime_shell(asset_root, runtime, start, config)?;
    complete_visible_smoke_player_name_if_needed(&mut runtime_shell, smoke_player_name.as_deref())?;
    add_visible_shell_smoke_party(&mut runtime_shell, party)?;
    for item in bag_items {
        runtime_shell
            .shell
            .add_bag_item(&item.item_id, item.quantity)?;
    }
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    let initial = runtime_shell.shell.snapshot()?;
    press_visible_start_button(&mut runtime_shell)?;
    let start_menu_entries = visible_start_menu_entries(&runtime_shell)?;
    select_visible_start_menu_option_exact(&mut runtime_shell, StartMenuOption::Pokemon)?;
    select_visible_start_menu_option(&mut runtime_shell)?;
    let party_snapshot = runtime_shell.shell.snapshot()?;
    let party_entries = visible_party_menu_entries(&party_snapshot, &runtime_shell)?;
    close_visible_party_menu(&mut runtime_shell);
    press_visible_start_button(&mut runtime_shell)?;
    select_visible_start_menu_option_exact(&mut runtime_shell, StartMenuOption::Pack)?;
    select_visible_start_menu_option(&mut runtime_shell)?;
    let pack_snapshot = runtime_shell.shell.snapshot()?;
    let pack_entries = visible_field_pack_entries(&pack_snapshot, &runtime_shell)?;
    close_visible_field_pack_without_log(&mut runtime_shell);
    press_visible_start_button(&mut runtime_shell)?;
    select_visible_start_menu_option_exact(&mut runtime_shell, StartMenuOption::TrainerCard)?;
    select_visible_start_menu_option(&mut runtime_shell)?;
    let trainer_snapshot = runtime_shell.shell.snapshot()?;
    let trainer_entries = visible_trainer_card_entries(&trainer_snapshot, &runtime_shell);
    close_visible_trainer_card(&mut runtime_shell);
    press_visible_start_button(&mut runtime_shell)?;
    select_visible_start_menu_option_exact(&mut runtime_shell, StartMenuOption::Save)?;
    select_visible_start_menu_option(&mut runtime_shell)?;
    let save_snapshot = runtime_shell.shell.snapshot()?;
    let save_entries = visible_scene_dialog_entries(&save_snapshot, &runtime_shell)?;
    confirm_visible_save_menu(&mut runtime_shell)?;
    let save_path = runtime_shell
        .quick_save_path
        .clone()
        .context("visible shell smoke missing quick-save path")?;
    let summary = runtime_shell
        .shell
        .runtime()
        .load_save_summary(&save_path)?;
    Ok(VisibleShellStartMenuSmoke {
        initial_map: initial.overworld.map_name,
        initial_tile_x: initial.overworld.tile.x,
        initial_tile_y: initial.overworld.tile.y,
        start_menu_entries,
        party_entries,
        pack_entries,
        trainer_entries,
        save_entries,
        saved_frame: summary.saved_frame(),
        save_path,
    })
}

pub fn smoke_visible_shell_title(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    spawn_identifier: u16,
    save_path: Option<PathBuf>,
    continue_save: bool,
) -> Result<VisibleShellTitleSmoke> {
    let mut runtime_shell = initialize_bevy_runtime_shell(
        asset_root,
        runtime,
        BevyShellStart::Title {
            spawn_identifier,
            save_path: save_path.clone(),
        },
        BevyShellConfig {
            quick_save_path: save_path.clone(),
            ..Default::default()
        },
    )?;
    if runtime_shell.intro_screen.is_some() {
        skip_visible_intro_screen(&mut runtime_shell, GameButton::Start)?;
    }
    advance_visible_title_to_main_menu(&mut runtime_shell)?;
    let title = runtime_shell
        .title_menu
        .clone()
        .context("visible shell title smoke did not open title menu")?;
    if continue_save {
        let options = visible_title_menu_options(&runtime_shell, &title);
        let Some(index) = options
            .iter()
            .position(|option| option.dispatch_target == "MainMenu_Continue")
        else {
            anyhow::bail!("visible shell title Continue requested without a configured save path");
        };
        if let Some(title) = runtime_shell.title_menu.as_mut() {
            title.cursor.option_index = index;
        }
    } else {
        let options = visible_title_menu_options(&runtime_shell, &title);
        let Some(index) = options
            .iter()
            .position(|option| option.dispatch_target == "MainMenu_NewGame")
        else {
            anyhow::bail!("visible shell title New Game option missing");
        };
        if let Some(title) = runtime_shell.title_menu.as_mut() {
            title.cursor.option_index = index;
        }
    }
    let title = runtime_shell
        .title_menu
        .clone()
        .context("visible shell title menu closed before capture")?;
    let title_entries = visible_title_menu_entries(&runtime_shell, &title)?;
    let selected = runtime_shell
        .title_menu
        .as_ref()
        .map(|title| {
            selected_visible_title_menu_option(&runtime_shell, title)
                .and_then(|option| visible_title_menu_selection_id(&option).map(str::to_string))
        })
        .context("visible shell title menu closed before selection")??;
    select_visible_title_menu_option(&mut runtime_shell)?;
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    let snapshot = runtime_shell.shell.snapshot()?;
    let new_game_identity_pending = runtime_shell.pending_time_set.is_some()
        || runtime_shell.pending_oak_intro.is_some()
        || runtime_shell.pending_gender_selection.is_some()
        || runtime_shell.pending_name_choice.is_some()
        || runtime_shell.pending_name_input.is_some()
        || runtime_shell.pending_mail_input.is_some();
    if !continue_save && !new_game_identity_pending {
        if let Some(path) = save_path.as_ref() {
            runtime_shell.shell.save(path)?;
        }
    }
    let should_read_save_summary = continue_save || !new_game_identity_pending;
    let saved_frame = save_path
        .as_ref()
        .filter(|_| should_read_save_summary)
        .map(|path| {
            runtime_shell
                .shell
                .runtime()
                .load_save_summary(path)
                .map(|summary| summary.saved_frame())
        })
        .transpose()?;
    Ok(VisibleShellTitleSmoke {
        title_entries,
        selected,
        map: snapshot.overworld.map_name,
        tile_x: snapshot.overworld.tile.x,
        tile_y: snapshot.overworld.tile.y,
        state_hash: snapshot.state_checksum,
        saved_frame,
        save_path,
    })
}

pub fn smoke_visible_shell_title_name_input(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    spawn_identifier: u16,
    save_path: Option<PathBuf>,
    player_name: &str,
) -> Result<VisibleShellTitleNameInputSmoke> {
    let mut runtime_shell = initialize_bevy_runtime_shell(
        asset_root,
        runtime,
        BevyShellStart::Title {
            spawn_identifier,
            save_path: save_path.clone(),
        },
        BevyShellConfig {
            quick_save_path: save_path.clone(),
            ..Default::default()
        },
    )?;
    if runtime_shell.intro_screen.is_some() {
        skip_visible_intro_screen(&mut runtime_shell, GameButton::Start)?;
    }
    advance_visible_title_to_main_menu(&mut runtime_shell)?;
    let title = runtime_shell
        .title_menu
        .clone()
        .context("visible title name-input smoke did not open title menu")?;
    let options = visible_title_menu_options(&runtime_shell, &title);
    let Some(index) = options
        .iter()
        .position(|option| option.dispatch_target == "MainMenu_NewGame")
    else {
        anyhow::bail!("visible title New Game option missing");
    };
    if let Some(title) = runtime_shell.title_menu.as_mut() {
        title.cursor.option_index = index;
    }
    let title = runtime_shell
        .title_menu
        .clone()
        .context("visible title menu closed before capture")?;
    let title_entries = visible_title_menu_entries(&runtime_shell, &title)?;
    let selected = visible_title_menu_selection_id(&selected_visible_title_menu_option(
        &runtime_shell,
        &title,
    )?)?
    .to_string();
    select_visible_title_menu_option(&mut runtime_shell)?;
    complete_visible_smoke_gender_if_needed(&mut runtime_shell)?;
    // A normal Bevy update samples the host RTC before the clock-setting UI
    // accepts input. This direct smoke driver intentionally bypasses the App,
    // so supply the same native source rather than granting a test-only clock
    // mutation path.
    runtime_shell.latest_rtc_sample = Some(NativeRtcSource::system_local().sample());
    complete_visible_smoke_time_set_if_needed(&mut runtime_shell)?;
    complete_visible_smoke_oak_intro_if_needed(&mut runtime_shell)?;
    if runtime_shell.pending_name_choice.is_some() {
        for _ in 0..64 {
            if runtime_shell
                .pending_name_choice
                .as_ref()
                .is_none_or(|choice| {
                    choice.player_phase.is_none()
                        || choice.player_phase == Some(VisiblePlayerNameChoicePhase::Menu)
                })
            {
                break;
            }
            tick_visible_player_name_choice(&mut runtime_shell)?;
        }
        confirm_visible_name_choice(&mut runtime_shell)?;
    }
    anyhow::ensure!(
        runtime_shell.pending_name_input.is_some(),
        "visible title name-input smoke did not reach the naming screen (choice={:?}, oak={:?})",
        runtime_shell
            .pending_name_choice
            .as_ref()
            .and_then(|choice| choice.player_phase),
        runtime_shell
            .pending_oak_intro
            .as_ref()
            .map(|oak| (oak.mode, oak.scene_phase))
    );
    let snapshot = runtime_shell.shell.snapshot()?;
    let initial_name_entries = visible_scene_dialog_entries(&snapshot, &runtime_shell)?;
    for ch in player_name.chars() {
        apply_visible_name_input_smoke_char(&mut runtime_shell, ch)?;
    }
    let snapshot = runtime_shell.shell.snapshot()?;
    let typed_name_entries = visible_scene_dialog_entries(&snapshot, &runtime_shell)?;
    apply_visible_name_input_smoke_key(&mut runtime_shell, KeyCode::Enter);
    apply_visible_name_input_smoke_key(&mut runtime_shell, KeyCode::KeyZ);
    complete_visible_smoke_player_name_return_if_needed(&mut runtime_shell)?;
    complete_visible_smoke_oak_intro_if_needed(&mut runtime_shell)?;
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    let snapshot = runtime_shell.shell.snapshot()?;
    if let Some(path) = save_path.as_ref() {
        runtime_shell.shell.save(path)?;
    }
    let saved_frame = save_path
        .as_ref()
        .map(|path| {
            runtime_shell
                .shell
                .runtime()
                .load_save_summary(path)
                .map(|summary| summary.saved_frame())
        })
        .transpose()?;
    Ok(VisibleShellTitleNameInputSmoke {
        title_entries,
        initial_name_entries,
        typed_name_entries,
        selected,
        trainer_name: snapshot.trainer.player_name,
        map: snapshot.overworld.map_name,
        tile_x: snapshot.overworld.tile.x,
        tile_y: snapshot.overworld.tile.y,
        state_hash: snapshot.state_checksum,
        saved_frame,
        save_path,
    })
}

pub fn smoke_visible_shell_party(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
    party: &[VisibleShellSmokePokemon],
) -> Result<VisibleShellPartySmoke> {
    if party.len() < 2 {
        anyhow::bail!("visible shell party smoke requires at least two Pokemon");
    }
    let smoke_player_name = config.smoke_player_name.clone();
    let mut runtime_shell = initialize_bevy_runtime_shell(asset_root, runtime, start, config)?;
    complete_visible_smoke_player_name_if_needed(&mut runtime_shell, smoke_player_name.as_deref())?;
    add_visible_shell_smoke_party(&mut runtime_shell, party)?;
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    open_visible_party_menu(&mut runtime_shell)?;
    let initial_snapshot = runtime_shell.shell.snapshot()?;
    let lead_before = initial_snapshot
        .party
        .slots
        .first()
        .map(|slot| slot.pokemon.species.id.clone())
        .context("visible shell party smoke missing lead Pokemon")?;
    let initial_entries = visible_party_menu_entries(&initial_snapshot, &runtime_shell)?;

    open_visible_party_action_menu(&mut runtime_shell)?;
    let action_snapshot = runtime_shell.shell.snapshot()?;
    let action_entries = visible_party_menu_entries(&action_snapshot, &runtime_shell)?;
    execute_visible_party_action(&mut runtime_shell)?;
    let summary_snapshot = runtime_shell.shell.snapshot()?;
    let summary_entries = visible_party_menu_entries(&summary_snapshot, &runtime_shell)?;
    close_visible_party_summary(&mut runtime_shell);

    open_visible_party_action_menu(&mut runtime_shell)?;
    move_visible_party_action_cursor(&mut runtime_shell, 1)?;
    execute_visible_party_action(&mut runtime_shell)?;
    let switch_snapshot = runtime_shell.shell.snapshot()?;
    let switch_entries = visible_party_menu_entries(&switch_snapshot, &runtime_shell)?;
    confirm_visible_party_switch_target(&mut runtime_shell)?;
    let final_snapshot = runtime_shell.shell.snapshot()?;
    let lead_after = final_snapshot
        .party
        .slots
        .first()
        .map(|slot| slot.pokemon.species.id.clone())
        .context("visible shell party smoke missing final lead Pokemon")?;
    let final_entries = visible_party_menu_entries(&final_snapshot, &runtime_shell)?;
    Ok(VisibleShellPartySmoke {
        initial_entries,
        action_entries,
        summary_entries,
        switch_entries,
        final_entries,
        lead_before,
        lead_after,
        state_hash: final_snapshot.state_checksum,
    })
}

pub fn smoke_visible_shell_wild_battle(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
    battle_ref: VisibleShellBattleSmokeRef,
    party: &[VisibleShellSmokePokemon],
    bag_items: &[VisibleShellSmokeItem],
) -> Result<VisibleShellBattleSmoke> {
    if party.is_empty() {
        anyhow::bail!("visible shell battle smoke requires at least one Pokemon");
    }
    let smoke_player_name = config.smoke_player_name.clone();
    let mut runtime_shell = initialize_bevy_runtime_shell(asset_root, runtime, start, config)?;
    complete_visible_smoke_player_name_if_needed(&mut runtime_shell, smoke_player_name.as_deref())?;
    add_visible_shell_smoke_party(&mut runtime_shell, party)?;
    for item in bag_items {
        runtime_shell
            .shell
            .add_bag_item(&item.item_id, item.quantity)?;
    }
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    let start = runtime_shell.shell.start_scripted_wild_battle(
        &battle_ref.map_name,
        &battle_ref.source_script,
        battle_ref.command_index,
    )?;
    prepare_visible_battle_entry(&mut runtime_shell)?;
    sync_visible_battle_action_cursor(&mut runtime_shell);
    let action_snapshot = runtime_shell.shell.snapshot()?;
    let action_battle = action_snapshot
        .battle
        .as_ref()
        .context("visible shell battle smoke did not start a battle")?;
    let action_entries =
        visible_battle_command_menu_entries(&action_snapshot, &runtime_shell, action_battle)?;

    let mut switch_entries = Vec::new();
    if !action_battle.commands.switch_party_indices.is_empty() {
        let actions = visible_battle_action_ids(&action_snapshot, action_battle);
        if let Some(index) = actions
            .iter()
            .position(|action| *action == VisibleBattleAction::Pokemon)
        {
            runtime_shell.battle_action_cursor = Some(MenuCursor {
                surface_id: "battle:actions".to_string(),
                option_index: index,
            });
            press_visible_battle_a_button(&mut runtime_shell)?;
            let switch_snapshot = runtime_shell.shell.snapshot()?;
            if let Some(battle) = switch_snapshot.battle.as_ref() {
                switch_entries =
                    visible_battle_command_menu_entries(&switch_snapshot, &runtime_shell, battle)?;
            }
            press_visible_battle_b_button(&mut runtime_shell)?;
        }
    }

    let mut pack_entries = Vec::new();
    let mut ball_entries = Vec::new();
    let pack_snapshot = runtime_shell.shell.snapshot()?;
    if let Some(battle) = pack_snapshot.battle.as_ref() {
        let actions = visible_battle_action_ids(&pack_snapshot, battle);
        if let Some(index) = actions
            .iter()
            .position(|action| *action == VisibleBattleAction::Pack)
        {
            runtime_shell.battle_action_cursor = Some(MenuCursor {
                surface_id: "battle:actions".to_string(),
                option_index: index,
            });
            press_visible_battle_a_button(&mut runtime_shell)?;
            let item_snapshot = runtime_shell.shell.snapshot()?;
            if let Some(battle) = item_snapshot.battle.as_ref() {
                pack_entries =
                    visible_battle_command_menu_entries(&item_snapshot, &runtime_shell, battle)?;
                if !carried_ball_item_ids(&item_snapshot).is_empty() {
                    ball_entries = pack_entries.clone();
                }
            }
            press_visible_battle_b_button(&mut runtime_shell)?;
        }
    }

    select_visible_battle_action(&mut runtime_shell, VisibleBattleAction::Fight)?;
    press_visible_battle_a_button(&mut runtime_shell)?;
    let move_snapshot = runtime_shell.shell.snapshot()?;
    let move_battle = move_snapshot
        .battle
        .as_ref()
        .context("visible shell battle smoke lost battle before move selection")?;
    let move_entries =
        visible_battle_command_menu_entries(&move_snapshot, &runtime_shell, move_battle)?;
    press_visible_battle_a_button(&mut runtime_shell)?;
    finish_visible_wild_battle_with_first_move(&mut runtime_shell)?;
    let final_snapshot = runtime_shell.shell.snapshot()?;
    let after_entries = final_snapshot
        .battle
        .as_ref()
        .map(|battle| visible_battle_command_menu_entries(&final_snapshot, &runtime_shell, battle))
        .transpose()?
        .unwrap_or_default();
    Ok(VisibleShellBattleSmoke {
        wild_species: start.species,
        wild_level: start.level,
        action_entries,
        switch_entries,
        pack_entries,
        ball_entries,
        move_entries,
        after_entries,
        active_battle_after: final_snapshot.battle.is_some(),
        state_hash: final_snapshot.state_checksum,
    })
}

pub fn smoke_visible_shell_trainer_battle(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
    battle_ref: VisibleShellBattleSmokeRef,
    party: &[VisibleShellSmokePokemon],
) -> Result<VisibleShellTrainerBattleSmoke> {
    if party.is_empty() {
        anyhow::bail!("visible shell trainer battle smoke requires at least one Pokemon");
    }
    let smoke_player_name = config.smoke_player_name.clone();
    let mut runtime_shell = initialize_bevy_runtime_shell(asset_root, runtime, start, config)?;
    complete_visible_smoke_player_name_if_needed(&mut runtime_shell, smoke_player_name.as_deref())?;
    add_visible_shell_smoke_party(&mut runtime_shell, party)?;
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    runtime_shell.shell.start_scripted_trainer_battle(
        &battle_ref.map_name,
        &battle_ref.source_script,
        battle_ref.command_index,
    )?;
    prepare_visible_battle_entry(&mut runtime_shell)?;
    sync_visible_battle_action_cursor(&mut runtime_shell);
    let initial_snapshot = runtime_shell.shell.snapshot()?;
    let initial_battle = initial_snapshot
        .battle
        .as_ref()
        .context("visible shell trainer battle smoke did not start a battle")?;
    let (trainer_class, trainer_id, trainer_name) = match &initial_battle.kind {
        RuntimeBattleKind::Trainer {
            trainer_class,
            trainer_id,
            trainer_name,
            ..
        } => (
            trainer_class.clone(),
            trainer_id.clone(),
            trainer_name.clone(),
        ),
        _ => anyhow::bail!("visible shell trainer battle smoke did not start a trainer battle"),
    };
    let initial_entries =
        visible_battle_command_menu_entries(&initial_snapshot, &runtime_shell, initial_battle)?;
    let mut first_move_entries = Vec::new();
    let mut shift_prompt_entries = Vec::new();
    let mut shift_prompt_count = 0usize;
    let mut kept_current_after_shift_prompt = false;
    let switched_after_shift_prompt = false;
    let mut turns = 0usize;
    let mut interaction_steps = 0usize;
    const MAX_VISIBLE_TRAINER_BATTLE_TURNS: usize = 128;
    while turns < MAX_VISIBLE_TRAINER_BATTLE_TURNS {
        interaction_steps += 1;
        if interaction_steps > MAX_VISIBLE_TRAINER_BATTLE_TURNS * 4 {
            anyhow::bail!(
                "visible shell trainer battle smoke exceeded {} menu interactions before completing {turns} turns",
                MAX_VISIBLE_TRAINER_BATTLE_TURNS * 4
            );
        }
        let snapshot = runtime_shell.shell.snapshot()?;
        if snapshot.battle.is_none() {
            break;
        }
        if let Some(battle) = snapshot.battle.as_ref() {
            if runtime_shell.battle_shift_prompt_cursor.is_some()
                && trainer_shift_switch_pending(&snapshot, battle)
            {
                shift_prompt_count += 1;
                if shift_prompt_entries.is_empty() {
                    shift_prompt_entries =
                        visible_battle_command_menu_entries(&snapshot, &runtime_shell, battle)?;
                }
                runtime_shell.battle_shift_prompt_cursor = Some(MenuCursor {
                    surface_id: "battle:shift-prompt".to_string(),
                    option_index: 1,
                });
                press_visible_battle_a_button(&mut runtime_shell)?;
                kept_current_after_shift_prompt = true;
                continue;
            }
        }
        if snapshot
            .battle
            .as_ref()
            .is_some_and(|battle| battle.enemy_pokemon.hp == 0)
            && !visible_active_battle_player_fainted(&snapshot)
        {
            press_visible_battle_a_button(&mut runtime_shell)?;
            continue;
        }
        if visible_active_battle_player_fainted(&snapshot) {
            // Exercise the normal ASM replacement flow rather than assuming
            // a smoke lead can solo every member of a full trainer party.
            press_visible_battle_a_button(&mut runtime_shell)?;
            if runtime_shell.battle_switch_cursor.is_some() {
                let replacement_snapshot = runtime_shell.shell.snapshot()?;
                let active_party_index = replacement_snapshot
                    .battle
                    .as_ref()
                    .and_then(|battle| battle.active_player_party_index);
                let replacement_index = replacement_snapshot
                    .party
                    .slots
                    .iter()
                    .position(|slot| slot.pokemon.hp > 0 && Some(slot.index) != active_party_index)
                    .context("fainted battle smoke has no healthy replacement")?;
                runtime_shell.battle_switch_cursor = Some(MenuCursor {
                    surface_id: "battle:switch".to_string(),
                    option_index: replacement_index,
                });
                press_visible_battle_a_button(&mut runtime_shell)?;
            }
            continue;
        }
        select_visible_battle_action(&mut runtime_shell, VisibleBattleAction::Fight)?;
        press_visible_battle_a_button(&mut runtime_shell)?;
        let move_snapshot = runtime_shell.shell.snapshot()?;
        let move_battle = move_snapshot
            .battle
            .as_ref()
            .context("visible shell trainer battle ended before move selection")?;
        if first_move_entries.is_empty() {
            first_move_entries =
                visible_battle_command_menu_entries(&move_snapshot, &runtime_shell, move_battle)?;
        }
        if let Some(move_index) = move_snapshot
            .party
            .slots
            .iter()
            .find(|slot| slot.is_active_battle_pokemon)
            .and_then(|slot| {
                let healing_move = (u32::from(slot.pokemon.hp) * 3
                    < u32::from(slot.pokemon.max_hp))
                .then(|| {
                    slot.pokemon
                        .moves
                        .iter()
                        .enumerate()
                        .find(|(_, learned)| {
                            learned.current_pp > 0
                                && move_snapshot.moves.iter().any(|known| {
                                    known.move_id == learned.name
                                        && matches!(
                                            known.effect.as_str(),
                                            "HEAL" | "MOONLIGHT" | "MORNING_SUN" | "SYNTHESIS"
                                        )
                                })
                        })
                        .map(|(index, _)| index)
                })
                .flatten();
                if healing_move.is_some() {
                    return healing_move;
                }
                slot.pokemon
                    .moves
                    .iter()
                    .enumerate()
                    .filter(|(_, learned)| learned.current_pp > 0)
                    .max_by_key(|(_, learned)| {
                        move_snapshot
                            .moves
                            .iter()
                            .find(|known| known.move_id == learned.name)
                            // A repeated Future Sight setup is legal but does
                            // not exercise ordinary visible damage progress.
                            // Prefer an immediately resolving damaging move
                            // for this end-to-end shell smoke.
                            .map_or(0, |known| {
                                if known.effect == "FUTURE_SIGHT" {
                                    0
                                } else {
                                    known.power
                                }
                            })
                    })
                    .map(|(index, _)| index)
            })
        {
            runtime_shell.battle_move_cursor = Some(MenuCursor {
                surface_id: "battle:moves".to_string(),
                option_index: move_index,
            });
        }
        press_visible_battle_a_button(&mut runtime_shell)?;
        turns += 1;
        if runtime_shell.shell.snapshot()?.battle.is_none() {
            break;
        }
    }
    let final_snapshot = runtime_shell.shell.snapshot()?;
    let active_battle_after = final_snapshot.battle.is_some();
    let trainer_defeated = !active_battle_after;
    if !trainer_defeated {
        anyhow::bail!(
            "visible shell trainer battle smoke did not defeat trainer after {MAX_VISIBLE_TRAINER_BATTLE_TURNS} turns: battle={:?} active_player={:?} action_cursor={:?} move_cursor={:?} switch_cursor={:?} queued_messages={} status={:?}",
            final_snapshot.battle.as_ref().map(|battle| (
                battle.active_player_party_index,
                battle.active_enemy_party_index,
                battle.enemy_pokemon.hp,
                battle.rewarded_enemy_party_indices.clone(),
            )),
            final_snapshot
                .party
                .slots
                .iter()
                .find(|slot| slot.is_active_battle_pokemon)
                .map(|slot| (slot.pokemon.hp, slot.pokemon.moves.clone())),
            runtime_shell.battle_action_cursor,
            runtime_shell.battle_move_cursor,
            runtime_shell.battle_switch_cursor,
            runtime_shell.battle_messages.len(),
            runtime_shell.last_action_status,
        );
    }
    let final_entries = final_snapshot
        .battle
        .as_ref()
        .map(|battle| visible_battle_command_menu_entries(&final_snapshot, &runtime_shell, battle))
        .transpose()?
        .unwrap_or_default();
    Ok(VisibleShellTrainerBattleSmoke {
        trainer_class,
        trainer_id,
        trainer_name,
        initial_entries,
        first_move_entries,
        shift_prompt_entries,
        shift_prompt_count,
        kept_current_after_shift_prompt,
        switched_after_shift_prompt,
        turns,
        trainer_defeated,
        final_entries,
        active_battle_after,
        state_hash: final_snapshot.state_checksum,
    })
}

pub fn smoke_visible_shell_overworld(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
    input_frames: &[Vec<GameButton>],
    save_path: Option<&PathBuf>,
) -> Result<VisibleShellOverworldSmoke> {
    if input_frames.is_empty() {
        anyhow::bail!("visible shell overworld smoke requires at least one input frame");
    }
    let smoke_player_name = config.smoke_player_name.clone();
    let mut runtime_shell = initialize_bevy_runtime_shell(asset_root, runtime, start, config)?;
    complete_visible_smoke_player_name_if_needed(&mut runtime_shell, smoke_player_name.as_deref())?;
    settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    let start_snapshot = runtime_shell.shell.snapshot()?;
    let start_map = start_snapshot.overworld.map_name.clone();
    let start_tile_x = start_snapshot.overworld.tile.x;
    let start_tile_y = start_snapshot.overworld.tile.y;
    let start_scene = current_visible_scene_label(&runtime_shell)?;
    let mut interactions = 0usize;
    let mut coord_events = 0usize;
    let mut trainer_sight_events = 0usize;
    let mut warps = 0usize;
    let mut connections = 0usize;
    let mut wild_battles = 0usize;
    let mut last_movement = None;
    let mut frame_events = Vec::new();

    for (index, buttons) in input_frames.iter().enumerate() {
        let outcome = apply_visible_shell_smoke_frame(&mut runtime_shell, buttons)
            .with_context(|| format!("advance visible overworld input frame {}", index + 1))?;
        if outcome.interaction {
            interactions += 1;
        }
        if let Some(frame) = outcome.frame {
            if let Some(movement) = frame.movement.as_ref() {
                last_movement = Some(format!("{movement:?}"));
            }
            let movement = frame
                .movement
                .as_ref()
                .map(|movement| format!("{movement:?}"))
                .unwrap_or_else(|| "none".to_string());
            frame_events.push(format!(
                "{}:{:?}:{}@({},{}):movement={}:interaction={}:coord={}:trainer_sight={}:warp={}:connection={}:wild={}",
                index + 1,
                buttons,
                frame.snapshot.map_name,
                frame.snapshot.tile.x,
                frame.snapshot.tile.y,
                movement,
                frame.interaction.is_some(),
                frame.coord_event.is_some(),
                frame.trainer_sight.is_some(),
                frame.warp.is_some(),
                frame.connection.is_some(),
                frame.wild_battle.is_some()
            ));
            // apply_visible_shell_smoke_frame already dispatches and counts
            // the authoritative frame interaction. Dispatching it again here
            // restarted scripts at command zero (notably Cyndaquil after
            // reanchormap).
            if frame.coord_event.is_some() {
                coord_events += 1;
                execute_last_coord_event_script(&mut runtime_shell)?;
            }
            if frame.trainer_sight.is_some() {
                trainer_sight_events += 1;
                execute_last_trainer_sight_script(&mut runtime_shell)?;
            }
            if frame.warp.is_some() {
                warps += 1;
                settle_visible_overworld_frame_arrival(&mut runtime_shell)?;
            }
            if frame.connection.is_some() {
                connections += 1;
                settle_visible_overworld_frame_arrival(&mut runtime_shell)?;
            }
            if frame.wild_battle.is_some() {
                wild_battles += 1;
                prepare_visible_battle_entry(&mut runtime_shell)?;
                settle_visible_battle_after_action(&mut runtime_shell)?;
                sync_visible_battle_action_cursor(&mut runtime_shell);
                if runtime_shell.shell.snapshot()?.battle.is_some() {
                    finish_visible_overworld_random_battle(&mut runtime_shell)?;
                }
            }
        }
        settle_visible_shell_smoke_until_idle(&mut runtime_shell)?;
    }

    let final_snapshot = runtime_shell.shell.snapshot()?;
    let final_scene = current_visible_scene_label(&runtime_shell)?;
    if let Some(save_path) = save_path {
        runtime_shell.shell.save(save_path)?;
    }
    let active_music = runtime_shell.active_music.clone();
    let audio_events = runtime_shell.last_audio_events.clone();
    let pending_audio = runtime_shell.pending_audio.len();
    let final_party_species = final_snapshot
        .party
        .slots
        .iter()
        .map(|slot| slot.pokemon.species.id.clone())
        .collect();
    let final_bag_items = final_snapshot.bag.items.clone();
    Ok(VisibleShellOverworldSmoke {
        start_map,
        start_tile_x,
        start_tile_y,
        start_scene,
        final_map: final_snapshot.overworld.map_name,
        final_tile_x: final_snapshot.overworld.tile.x,
        final_tile_y: final_snapshot.overworld.tile.y,
        final_scene,
        frames: input_frames.len(),
        interactions,
        coord_events,
        trainer_sight_events,
        warps,
        connections,
        wild_battles,
        last_movement,
        active_music,
        audio_events,
        pending_audio,
        final_party_species,
        final_bag_items,
        frame_events,
        state_hash: final_snapshot.state_checksum,
    })
}

fn current_visible_scene_label(runtime_shell: &BevyRuntimeShell) -> Result<Option<String>> {
    runtime_shell
        .shell
        .current_scene_script()
        .map(|scene| scene.map(|scene| scene.scene_id))
}

struct VisibleShellSmokeFrameOutcome {
    frame: Option<crate::RuntimeOverworldFrame>,
    interaction: bool,
}

fn apply_visible_shell_smoke_frame(
    runtime_shell: &mut BevyRuntimeShell,
    buttons: &[GameButton],
) -> Result<VisibleShellSmokeFrameOutcome> {
    if outings::active(runtime_shell) {
        if let Some(&button) = buttons.first() {
            outings::press(runtime_shell, button)?;
        }
        outings::advance(runtime_shell, 1)?;
        return Ok(VisibleShellSmokeFrameOutcome { frame: None, interaction: false });
    }
    if runtime_shell.casino.is_some() {
        // A last-frame flipper tap must reach the ball before a drain can
        // turn the same button into a cash-out or another launch.
        if let Some(&button) = buttons.first() {
            casino::press(runtime_shell, button)?;
        }
        casino::advance(runtime_shell, 1)?;
        return Ok(VisibleShellSmokeFrameOutcome {
            frame: None,
            interaction: false,
        });
    }
    if let Some(game) = runtime_shell.ring_toss.as_mut() {
        // Without a Bevy clock, one controller frame is one tick, even at rest.
        game.tick(1);
        if let Some(button) = buttons
            .iter()
            .copied()
            .find(|button| !matches!(button, GameButton::Start | GameButton::Select))
        {
            ring_toss::press(runtime_shell, button)?;
        } else {
            mark_runtime_presentation_dirty(runtime_shell);
        }
        return Ok(VisibleShellSmokeFrameOutcome {
            frame: None,
            interaction: false,
        });
    }
    if runtime_shell.pending_name_input.is_some() {
        // Renderer-neutral input must drive the native naming owner too.
        // Adapt joypad buttons to its existing key handler; never maintain
        // another naming cursor, editor, or completion dispatcher here.
        let mut keys = ButtonInput::default();
        for button in buttons {
            keys.press(match button {
                GameButton::Up => KeyCode::ArrowUp,
                GameButton::Down => KeyCode::ArrowDown,
                GameButton::Left => KeyCode::ArrowLeft,
                GameButton::Right => KeyCode::ArrowRight,
                GameButton::A => KeyCode::KeyZ,
                GameButton::B => KeyCode::KeyX,
                GameButton::Start => KeyCode::Enter,
                GameButton::Select => KeyCode::ShiftRight,
            });
        }
        let before = runtime_shell.last_error.clone();
        apply_visible_name_input_keys(&keys, runtime_shell);
        if runtime_shell.last_error != before
            && let Some(error) = &runtime_shell.last_error
        {
            anyhow::bail!("name entry: {error}");
        }
        return Ok(VisibleShellSmokeFrameOutcome {
            frame: None,
            interaction: false,
        });
    }
    if player_creator::active(runtime_shell) {
        if let Some(&button) = buttons.first() {
            player_creator::press(runtime_shell, button)?;
        }
        return Ok(VisibleShellSmokeFrameOutcome {
            frame: None,
            interaction: false,
        });
    }
    let mut overworld_buttons = Vec::new();
    let mut interaction = false;
    for button in buttons.iter().copied() {
        match button {
            GameButton::Up | GameButton::Left if runtime_shell.pending_name_choice.is_some() => {
                move_visible_name_choice(runtime_shell, -1)?;
            }
            GameButton::Down | GameButton::Right if runtime_shell.pending_name_choice.is_some() => {
                move_visible_name_choice(runtime_shell, 1)?;
            }
            GameButton::Start if has_visible_shell_start_action(runtime_shell) => {
                press_visible_start_button(runtime_shell)?;
            }
            GameButton::A if has_visible_shell_a_action(runtime_shell)? => {
                if std::env::var_os("CRYSTAL_INPUT_TRACE").is_some() {
                    let snapshot = runtime_shell.shell.presentation_snapshot()?;
                    eprintln!(
                        "input_trace button=A map={} tile={:?} cursor={:?} text={:?} wait={:?} yes_no={} window={} picture={:?} audio={} non_audio={} current_interaction={:?}",
                        snapshot.overworld.map_name,
                        snapshot.overworld.tile,
                        runtime_shell.active_script_cursor,
                        snapshot.ui.text.as_ref().map(|text| text.label.as_str()),
                        snapshot
                            .ui
                            .pending_text_wait
                            .as_ref()
                            .map(|wait| wait.command.as_str()),
                        snapshot.ui.pending_yes_no.is_some(),
                        snapshot.ui.window_open,
                        snapshot.ui.active_pokemon_picture,
                        snapshot.script_events.audio_events.len(),
                        has_visible_pending_non_audio_script_events(&snapshot),
                        runtime_shell
                            .shell
                            .current_overworld_interaction_checked()?,
                    );
                }
                if runtime_shell
                    .shell
                    .last_frame()
                    .and_then(|frame| frame.interaction.as_ref())
                    .is_some()
                    || runtime_shell
                        .shell
                        .current_overworld_interaction_checked()?
                        .is_some()
                {
                    interaction = true;
                }
                press_visible_a_button(runtime_shell)?;
            }
            GameButton::B if has_visible_shell_b_action(runtime_shell) => {
                press_visible_b_button(runtime_shell)?;
            }
            GameButton::Select if has_visible_shell_select_action(runtime_shell) => {
                press_visible_select_button(runtime_shell)?;
            }
            GameButton::Up if has_visible_shell_direction_action(runtime_shell) => {
                move_visible_primary_cursor_up(runtime_shell)?;
            }
            GameButton::Down if has_visible_shell_direction_action(runtime_shell) => {
                move_visible_primary_cursor_down(runtime_shell)?;
            }
            GameButton::Left if has_visible_shell_direction_action(runtime_shell) => {
                move_visible_primary_cursor_left(runtime_shell)?;
            }
            GameButton::Right if has_visible_shell_direction_action(runtime_shell) => {
                move_visible_primary_cursor_right(runtime_shell)?;
            }
            button => overworld_buttons.push(button),
        }
        if runtime_shell.ring_toss.is_some() || runtime_shell.casino.is_some() || outings::active(&runtime_shell) {
            // The invitation consumed this chord. Wait for a fresh press.
            return Ok(VisibleShellSmokeFrameOutcome {
                frame: None,
                interaction,
            });
        }
    }
    hold_at_waterfall(runtime_shell, &mut overworld_buttons);
    let overworld_a = overworld_buttons.contains(&GameButton::A);
    // An idle overworld frame still polls the joypad, even when no moving
    // NPC is loaded. Otherwise the A that opened a dialogue remains held
    // after it closes and the next conversation has no new press edge.
    // The production scheduler also advances ordinary walkers and forced
    // tile movement here; modal owners suspend that clock.
    let idle_overworld_frame = buttons.is_empty()
        && !has_visible_shell_direction_action(runtime_shell)
        && !has_visible_shell_a_action(runtime_shell)?;
    let frame = if overworld_buttons.is_empty() && !idle_overworld_frame {
        None
    } else {
        Some(runtime_shell.shell.tick(overworld_buttons)?.clone())
    };
    if let Some(frame) = frame.as_ref() {
        capture_visible_wild_battle_origin(runtime_shell, frame);
    }
    if frame
        .as_ref()
        .and_then(|frame| frame.interaction.as_ref())
        .is_some()
    {
        // Match the real Bevy input transaction: ordinary A interactions are
        // discovered by the authoritative overworld tick, then their compiled
        // script is dispatched after that tick. The smoke driver must not
        // route them through modal UI ownership merely to make tests pass.
        interaction = true;
        execute_last_interaction_script(runtime_shell)?;
    } else if overworld_a
        && runtime_shell.visible_waterfall_animation.is_none()
        && runtime_shell.player_walk_frame_ticks == 0
        && runtime_shell.visible_ledge_jump.is_none()
        && frame.as_ref().is_some_and(|frame| {
            !overworld_frame_reaches_presentation_boundary(frame)
                && !overworld_boundary_waits_for_visible_landing(frame, 0, false)
        })
    {
        // Match graphical contextual A after its authoritative overworld tick.
        // Existing modal ownership ran above; ordinary NPC/script and other
        // higher-priority source boundaries cannot dispatch a second action.
        interaction = execute_visible_contextual_field_move(runtime_shell)?;
    }
    Ok(VisibleShellSmokeFrameOutcome { frame, interaction })
}

fn settle_visible_shell_smoke_until_idle(runtime_shell: &mut BevyRuntimeShell) -> Result<()> {
    settle_visible_shell_controller(runtime_shell, true)
}

fn settle_visible_shell_until_input(runtime_shell: &mut BevyRuntimeShell) -> Result<()> {
    settle_visible_shell_controller(runtime_shell, false)
}

fn settle_visible_shell_controller(
    runtime_shell: &mut BevyRuntimeShell,
    auto_input: bool,
) -> Result<()> {
    safari_catch_visible::restore(runtime_shell)?;
    const MAX_IDLE_SETTLE_STEPS: usize = 1024;
    let mut radio_call_completed = false;
    for _ in 0..MAX_IDLE_SETTLE_STEPS {
        if runtime_shell.ring_toss.is_some() || outings::active(runtime_shell) {
            return Ok(());
        }
        field_text_timing::settle_sound(runtime_shell);
        runtime_shell.pokegear_exit_input_blocked = false;
        if !auto_input {
            fast_forward_text_client_battle_visuals(runtime_shell);
            // This renderer-neutral controller has no audio device. Preserve
            // music selection and the audit log, but complete transient SFX
            // so authored WaitSFX fences cannot deadlock terminal gameplay.
            runtime_shell
                .pending_audio
                .retain(|command| matches!(command.kind, ModpackAudioKind::Music));
            runtime_shell.transient_audio_playing = false;
            if casino::active(runtime_shell) {
                if casino::settle_automatic_frame(runtime_shell)? {
                    continue;
                }
                return Ok(());
            }
            if runtime_shell.visible_wait_sfx_boundary {
                let presentation = runtime_shell.shell.presentation_snapshot()?;
                // Audio completion does not run the printer. Reveal its
                // current page before polling the fence, and never consume
                // a paragraph/CONT acknowledgement on the player's behalf.
                if visible_field_dialog_pages(&presentation, runtime_shell).is_some() {
                    if !visible_field_dialogue_is_fully_revealed(runtime_shell, &presentation) {
                        tick_visible_field_text_reveal(runtime_shell, false)?;
                        continue;
                    }
                    if !visible_field_dialogue_is_entirely_consumed(runtime_shell, &presentation) {
                        return Ok(());
                    }
                }
                if advance_visible_wait_sfx_boundary(runtime_shell, &presentation, false)? {
                    continue;
                }
            }
            // These source presentation clocks normally run in Bevy Update.
            // A terminal/BrowserTui has no Update or sound device; finish only
            // their automatic holds, leaving prompts and call text for A/B.
            if advance_visible_incoming_phone_sequence(runtime_shell, 1)?
                || advance_visible_pokegear_phone_call(runtime_shell, 1)?
            {
                continue;
            }
            if pokedex_input_delay_active(runtime_shell) {
                advance_visible_pokedex_search(runtime_shell, 1);
                continue;
            }
            if runtime_shell
                .pokegear_map_radio_delay
                .is_some_and(|frames| frames != 0)
            {
                advance_visible_map_radio_delay(runtime_shell, 1);
                continue;
            }
            if !radio_call_completed
                && runtime_shell.pokegear_menu_open
                && runtime_shell.pokegear_page == PokegearPage::Radio
                && runtime_shell.pokegear_radio_broadcast.is_some()
            {
                // Complete one real program/print call per input, not the
                // endlessly repeating radio show. Never invent a JS timer.
                advance_visible_radio_broadcast(runtime_shell, 1, false)?;
                radio_call_completed = !runtime_shell
                    .pokegear_radio_broadcast
                    .as_ref()
                    .is_some_and(|broadcast| broadcast.playback.call_suspended());
                if radio_call_completed {
                    runtime_shell.pokegear_radio_input_blocked = false;
                }
                continue;
            }
            if runtime_shell.pc_item_move_sequence.is_some() {
                advance_visible_pc_item_move_sequence(runtime_shell)?;
                continue;
            }
        }
        if field_notice_effects::advance(runtime_shell, 1)? {
            continue;
        }
        if overworld_step_events::advance(runtime_shell)? {
            continue;
        }
        if runtime_shell.pokegear_exit.is_some() {
            // The explicit smoke driver has no audio backend. Keep the live
            // WaitSFX boundary; emulate its completion only in this driver.
            if runtime_shell.pokegear_exit == Some(VisiblePokegearExitPhase::WaitSound) {
                runtime_shell
                    .pending_audio
                    .retain(|command| matches!(command.kind, ModpackAudioKind::Music));
                runtime_shell.transient_audio_playing = false;
            }
            advance_visible_pokegear_exit(runtime_shell, 1)?;
            continue;
        }
        if runtime_shell
            .visible_blackout_phase
            .is_some_and(|phase| phase != VisibleBlackoutPhase::AwaitText)
        {
            advance_visible_screen_fade(runtime_shell, GAME_TICK_SECONDS, false);
            if let Some(error) = runtime_shell.last_error.as_ref() {
                anyhow::bail!("advance whiteout recovery: {error}");
            }
            continue;
        }
        // The graphical and renderer-neutral hosts advance the same native
        // climb commands and visual clock before accepting another input.
        if field_waterfall::advance(runtime_shell, 1)? {
            continue;
        }
        if advance_visible_smoke_walk_warp_phase(runtime_shell)? {
            continue;
        }
        if runtime_shell.player_walk_frame_ticks > 0
            || runtime_shell.object_walk_frame_ticks > 0
            || !runtime_shell.object_walk_frame_ticks_by_id.is_empty()
        {
            advance_visible_walk_timers(runtime_shell, 1);
            continue;
        }
        // Completing a tile tween does not complete an authored applymovement
        // program. The graphical update loop also drains its remaining phases
        // and resumes the script at movement_step_end; renderer-neutral hosts
        // must cross that same boundary before accepting another joypad press.
        if advance_visible_script_movement(runtime_shell)? {
            continue;
        }
        // Smoke execution has no Bevy `Time` system, but ASM delays, emotes,
        // and earthquakes still consume frames. Advance their presentation
        // clocks exactly one frame per settle iteration so script commands
        // following `showemote`/`pause` can become reachable.
        if let Some(frames) = runtime_shell.visible_script_delay_frames.as_mut() {
            *frames = frames.saturating_sub(1);
        }
        if runtime_shell.pending_linked_friend_wait {
            break;
        }
        if let Some(frames) = runtime_shell.visible_internal_special_delay_frames.as_mut() {
            *frames = frames.saturating_sub(1);
            if *frames == 0 {
                runtime_shell.visible_internal_special_delay_frames = None;
                continue_visible_script_after_prompt(runtime_shell)?;
            }
            continue;
        }
        if runtime_shell.visible_special_text_pause_frames.is_some() {
            advance_visible_special_text_pause(runtime_shell)?;
            continue;
        }
        if let Some(prompt) = runtime_shell.pending_remember_password.as_ref() {
            if prompt.closing_frames.is_some() {
                advance_visible_remember_password_prompt(runtime_shell)?;
            } else {
                begin_closing_visible_remember_password_prompt(runtime_shell, true)?;
            }
            continue;
        }
        if runtime_shell.mailbox_confirmation_response.is_some() {
            // This wait has no input owner. Neutral hosts must cross the same
            // 15 VBlanks as the graphical PC before returning to a prompt.
            advance_visible_pc_input_vblanks(runtime_shell, 1);
            finish_visible_pc_yes_no_answer(runtime_shell)?;
            continue;
        }
        if runtime_shell.bill_pc_move_save.is_some() {
            advance_visible_bill_pc_move_save(runtime_shell, 1)?;
            continue;
        }
        if runtime_shell.pc_release_sequence.is_some() {
            advance_visible_pc_release_sequence(runtime_shell, 1)?;
            continue;
        }
        if runtime_shell.pc_transfer_sequence.is_some() {
            if runtime_shell
                .pc_transfer_sequence
                .as_ref()
                .is_some_and(|active| {
                    matches!(
                        active.phase,
                        VisiblePcTransferPhase::RefusalWaitSfx
                            | VisiblePcTransferPhase::SuccessWaitCry
                    )
                })
            {
                let pending_audio = std::mem::take(&mut runtime_shell.pending_audio);
                let transient_audio_playing = runtime_shell.transient_audio_playing;
                runtime_shell.transient_audio_playing = false;
                let advance = advance_visible_pc_transfer_sequence(runtime_shell, 1);
                runtime_shell.pending_audio = pending_audio;
                runtime_shell.transient_audio_playing = transient_audio_playing;
                advance?;
            } else {
                advance_visible_pc_transfer_sequence(runtime_shell, 1)?;
            }
            continue;
        }
        if runtime_shell.visible_heal_machine.is_some() {
            advance_visible_heal_machine(runtime_shell)?;
            continue;
        }
        // Renderer-neutral hosts have no graphical clock. Use the same train
        // sequence and script continuation as the native update, just as for
        // healing above, before returning the next authored input boundary.
        if runtime_shell.visible_magnet_train.is_some() {
            advance_visible_magnet_train(runtime_shell)?;
            continue;
        }
        if runtime_shell.visible_battle_sliding_intro.is_some() {
            advance_visible_battle_sliding_intro(runtime_shell);
            continue;
        }
        if runtime_shell.visible_battle_transition.is_some() {
            advance_visible_battle_transition(runtime_shell);
            continue;
        }
        if !runtime_shell
            .battle_hp_tween
            .as_ref()
            .is_some_and(visible_battle_hp_tween_active)
            && let Some(animation) = runtime_shell.visible_move_animations.front_mut()
            && (animation.waiting_for_hp
                || (animation.move_id == "FAINT_MON"
                    && !animation.started
                    && runtime_shell.battle_messages.front() == Some(&animation.trigger_message)))
        {
            animation.waiting_for_hp = false;
            animation.started = true;
            mark_runtime_presentation_dirty(runtime_shell);
        }
        if visible_battle_animation_owns_frame(runtime_shell) {
            advance_visible_battle_animation_frame(runtime_shell)?;
            continue;
        }
        if advance_visible_battle_reward_frame(runtime_shell)? {
            continue;
        }
        if runtime_shell
            .battle_hp_tween
            .as_ref()
            .is_some_and(visible_battle_hp_tween_active)
        {
            let tween = runtime_shell
                .battle_hp_tween
                .as_mut()
                .expect("active battle HP tween");
            let player_changed = advance_visible_hp_pixels(
                &mut tween.player_pixels,
                tween.player_target_pixels,
                &mut tween.player_frames_until_step,
            );
            if player_changed {
                advance_visible_player_hp_number(tween);
            }
            advance_visible_hp_pixels(
                &mut tween.enemy_pixels,
                tween.enemy_target_pixels,
                &mut tween.enemy_frames_until_step,
            );
            mark_runtime_presentation_dirty(runtime_shell);
            continue;
        }
        // The native update advances EXP and the level-stat input delay every
        // frame. A renderer-neutral host must run that same finite clock before
        // returning, or the retained reward surface permanently owns movement.
        if runtime_shell
            .battle_exp_tween
            .as_ref()
            .is_some_and(|tween| tween.started)
            || runtime_shell
                .battle_level_stats
                .front()
                .is_some_and(|stats| stats.active && stats.frames_before_input > 0)
        {
            advance_visible_battle_reward_frame(runtime_shell)?;
            continue;
        }
        let field_travel_delay_finished =
            if let Some(frames) = runtime_shell.pending_field_travel_delay_frames.as_mut() {
                *frames = frames.saturating_sub(1);
                *frames == 0
            } else {
                false
            };
        if field_travel_delay_finished {
            runtime_shell.pending_field_travel_delay_frames = None;
            runtime_shell.field_notice = None;
            runtime_shell.field_notice_queue.clear();
            runtime_shell.pending_field_travel_arrival = false;
            if runtime_shell.visible_field_travel_animation
                == Some(VisibleFieldTravelAnimation::TeleportFrom)
            {
                queue_visible_shell_sound_effect(runtime_shell, "SFX_WARP_TO")?;
                begin_visible_teleport_travel_animation(runtime_shell, false)?;
                mark_runtime_snapshot_dirty(runtime_shell);
                continue;
            }
            runtime_shell.field_notice_scene = None;
            settle_visible_overworld_travel(runtime_shell)?;
            mark_runtime_snapshot_dirty(runtime_shell);
            continue;
        }
        if let Some(emote) = runtime_shell.visible_overworld_emote.as_mut() {
            emote.frames_remaining = emote.frames_remaining.saturating_sub(1);
        }
        if let Some(earthquake) = runtime_shell.visible_earthquake.as_mut() {
            earthquake.advance(1);
        }
        // The real Bevy update loop reveals field text autonomously between
        // joypad presses. Smoke sessions must advance that same presentation
        // clock or every A press is discarded against an eternally unrevealed
        // item notice or script page.
        if runtime_shell.field_notice.is_some() || runtime_shell.pc_notice.is_some() {
            if tick_visible_field_text_reveal(runtime_shell, false)? {
                mark_runtime_presentation_dirty(runtime_shell);
            }
            let presentation = runtime_shell.shell.presentation_snapshot()?;
            if !visible_field_dialogue_is_fully_revealed(runtime_shell, &presentation) {
                continue;
            }
            if advance_visible_controller_item_notice(runtime_shell)? {
                continue;
            }
            if runtime_shell.visible_wait_sfx_boundary {
                // Smoke sessions have no audio backend to consume queued
                // effects. Let this control-flow fence observe completion
                // while retaining the commands for the audio audit.
                let mut retained_audio = std::mem::take(&mut runtime_shell.pending_audio);
                let retained_transient_audio = runtime_shell.transient_audio_playing;
                runtime_shell.transient_audio_playing = false;
                let presentation = runtime_shell.shell.presentation_snapshot()?;
                let advanced =
                    advance_visible_wait_sfx_boundary(runtime_shell, &presentation, false)?;
                retained_audio.append(&mut runtime_shell.pending_audio);
                runtime_shell.pending_audio = retained_audio;
                runtime_shell.transient_audio_playing = retained_transient_audio;
                if advanced {
                    continue;
                }
            }
            if field_notice_effects::start_flash_sound(runtime_shell)? {
                continue;
            }
            // Item notifications can retain an authored script cursor without
            // a core WaitButton command. Once their printer is ready, the
            // production controller must return ownership to the next A/B
            // press instead of repeatedly trying the blocked continuation.
            if !auto_input && !runtime_shell.visible_wait_sfx_boundary {
                return Ok(());
            }
        }
        // The graphical host advances the source text printer on every
        // VBlank, independently of field notices. A direct renderer has no
        // Bevy update loop, so finish revealing the current page here while
        // preserving the authored A/B acknowledgement boundary.
        {
            let presentation = runtime_shell.shell.presentation_snapshot()?;
            if visible_field_dialog_pages(&presentation, runtime_shell).is_some()
                && !visible_field_dialogue_is_fully_revealed(runtime_shell, &presentation)
            {
                tick_visible_field_text_reveal(runtime_shell, false)?;
                continue;
            }
            if runtime_shell.field_text_reveal.is_some()
                && visible_field_dialog_pages(&presentation, runtime_shell).is_none()
                && runtime_shell.visible_script_movement_scene.is_none()
            {
                // The Bevy update loop releases this presentation-only cache
                // after closetext. A direct controller has no update system,
                // so perform the same cleanup here or the stale printer owns
                // Start/A/B forever after new-game and scripted dialogue.
                runtime_shell.field_text_reveal = None;
                runtime_shell.field_text_timing = None;
                runtime_shell.rendered_field_text_identity = None;
                mark_runtime_snapshot_dirty(runtime_shell);
                continue;
            }
        }
        if runtime_shell.pending_trainer_sight.is_some() {
            advance_visible_trainer_sight_cutscene(runtime_shell)?;
            if runtime_shell.pending_trainer_sight.is_some() {
                continue;
            }
        }
        // Settling only reads presentation fields. Whole-state validation and
        // checksums remain at save, replay, and explicit integrity boundaries.
        let snapshot = runtime_shell.shell.presentation_snapshot()?;
        // A live battle or retained terminal narration owns input. RUN and
        // final turns can end core battle before their text is revealed; keep
        // advancing that printer, then await the ordinary acknowledgement.
        if snapshot.battle.is_some() || !runtime_shell.battle_messages.is_empty() {
            if let Some(message) = runtime_shell.battle_messages.front().cloned()
                && !visible_battle_message_is_complete(runtime_shell, &message)
            {
                advance_visible_battle_text_reveal(runtime_shell, &snapshot, false);
                mark_runtime_presentation_dirty(runtime_shell);
                continue;
            }
            if snapshot.battle.is_some() {
                // Narration can return directly to the action menu. Restore
                // its cursor before exposing that input boundary to clients.
                sync_visible_battle_action_cursor(runtime_shell);
            }
            return Ok(());
        }
        if runtime_shell
            .battle_level_stats
            .front()
            .is_some_and(|stats| stats.active)
        {
            return Ok(());
        }
        if finish_visible_empty_battle_reward_presentation(runtime_shell)? {
            continue;
        }
        if runtime_shell.pending_gender_selection.is_some() {
            return Ok(());
        }
        if runtime_shell.pending_time_set.is_some() {
            return Ok(());
        }
        if runtime_shell.pending_oak_intro.is_some() {
            return Ok(());
        }
        if runtime_shell.pending_name_input.is_some() || runtime_shell.pending_mail_input.is_some()
        {
            return Ok(());
        }
        if runtime_shell.pending_name_choice.is_some() {
            if auto_input && runtime_shell.pending_gift_pokemon_nickname.is_some() {
                finish_visible_gift_pokemon_nickname(runtime_shell, None)?;
                continue;
            }
            return Ok(());
        }
        if runtime_shell.pending_day_of_week.is_some() {
            if !auto_input {
                return Ok(());
            }
            // Smoke sessions choose the default weekday and then accept the
            // ASM confirmation prompt, exactly as two consecutive A presses.
            confirm_visible_day_of_week(runtime_shell)?;
            if runtime_shell.pending_day_of_week.is_some() {
                confirm_visible_day_of_week(runtime_shell)?;
            }
            continue;
        }
        if runtime_shell.pending_scene_script.is_some() {
            take_visible_pending_scene_script(runtime_shell)?;
            continue;
        }
        if has_visible_elevator_prompt(&snapshot, runtime_shell) {
            if !auto_input {
                return Ok(());
            }
            select_visible_elevator_floor(runtime_shell)?;
            continue;
        }
        // The tutor advances the map cursor when the picker opens. Its
        // successor reads the result, so wait for the actual party choice
        // and any replacement prompt before settling the next command.
        if runtime_shell.party_menu_open
            && (matches!(
                runtime_shell.pending_script_party_selection,
                Some(PendingScriptPartySelection::MoveTutor { .. })
            ) || matches!(
                runtime_shell.pc_confirmation,
                Some(VisiblePcConfirmation::MoveTutorForget { .. }
                    | VisiblePcConfirmation::MoveTutorStop { .. })
            ))
        {
            return Ok(());
        }
        if !has_visible_auto_script_action(runtime_shell, &snapshot) {
            return Ok(());
        }
        // jumptext/farjumptext publish their text label and closing button
        // wait together. Consuming the label as an automatic request also
        // acknowledges that wait, erasing even a multi-page sign/email in
        // the interaction's opening press. The graphical printer retains
        // this boundary; renderer-neutral hosts must retain it as well.
        if !auto_input && visible_pending_text_wait_closes_window(runtime_shell) {
            return Ok(());
        }
        if advance_visible_next_pending_script_request(runtime_shell, &snapshot)? {
            continue;
        }
        if snapshot.ui.pending_text_wait.is_some() {
            if !auto_input {
                return Ok(());
            }
            advance_visible_pending_text_wait(runtime_shell)?;
            continue;
        }
        if snapshot.ui.pending_yes_no.is_some() {
            if !auto_input {
                return Ok(());
            }
            accept_visible_pending_yes_no(runtime_shell)?;
            continue;
        }
        if snapshot.ui.menu.is_some()
            || snapshot.ui.window_open
            || (snapshot.ui.text_window_open && runtime_shell.active_script_cursor.is_none())
            || snapshot.ui.active_pokemon_picture.is_some()
            || snapshot.pending_shop.is_some()
        {
            if !auto_input {
                return Ok(());
            }
            close_active_runtime_surface(runtime_shell)?;
            continue;
        }
        if runtime_shell.special_boundary.is_some() {
            if !auto_input {
                return Ok(());
            }
            close_visible_special_boundary(runtime_shell)?;
            continue;
        }
        if snapshot.script_events.script_ended.is_some() {
            take_visible_script_end_state(runtime_shell)?;
            continue_visible_script_after_prompt(runtime_shell)?;
            continue;
        }
        if !snapshot.script_events.audio_events.is_empty() {
            drain_visible_audio_events(runtime_shell)?;
            continue_visible_script_after_prompt(runtime_shell)?;
            continue;
        }
        if has_visible_pending_non_audio_script_events(&snapshot) {
            drain_visible_non_audio_script_events(runtime_shell)?;
            continue_visible_script_after_prompt(runtime_shell)?;
            continue;
        }
        if visible_auto_runtime_flag(&snapshot).is_some() {
            consume_visible_runtime_flag(runtime_shell)?;
            continue;
        }
        if runtime_shell.active_script_cursor.is_some() {
            execute_visible_active_script_step(runtime_shell)?;
            continue;
        }
        if !snapshot.script_events.command_queue.is_empty() {
            execute_next_visible_queued_script_command(runtime_shell)?;
            continue;
        }
        if snapshot.script_events.next_script.is_some() {
            take_visible_next_script(runtime_shell)?;
            continue;
        }
        if snapshot.script_events.map_reentry_script.is_some() {
            take_visible_map_reentry_script(runtime_shell)?;
            continue;
        }
        if !snapshot.script_events.deferred_scripts.is_empty() {
            take_visible_deferred_script(runtime_shell)?;
            continue;
        }
        anyhow::bail!("visible shell smoke could not settle active runtime surface");
    }
    let snapshot = runtime_shell.shell.snapshot()?;
    let active_cursor_command = runtime_shell
        .active_script_cursor
        .as_ref()
        .and_then(|cursor| {
            runtime_shell
                .shell
                .runtime()
                .compiled_script_commands(&cursor.source_script)
                .ok()
                .and_then(|commands| commands.get(cursor.next_command_index).cloned())
        });
    anyhow::bail!(
        "visible shell smoke exceeded idle settle limit {MAX_IDLE_SETTLE_STEPS}: cursor={:?} cursor_command={active_cursor_command:?} special_boundary={:?} next_script={:?} command_queue={} deferred={} ended={:?} pending_text_label={:?} pending_text_wait={:?} text_window={} window={} runtime_flag={:?} non_audio_events={} field_notice={:?} wait_sfx={} item_notify_core={} item_notify_snapshot={} recent_audio={:?}",
        runtime_shell.active_script_cursor,
        runtime_shell.special_boundary,
        snapshot.script_events.next_script,
        snapshot.script_events.command_queue.len(),
        snapshot.script_events.deferred_scripts.len(),
        snapshot.script_events.script_ended,
        snapshot.script_events.pending_text_label,
        snapshot.ui.pending_text_wait,
        snapshot.ui.text_window_open,
        snapshot.ui.window_open,
        visible_auto_runtime_flag(&snapshot),
        has_visible_pending_non_audio_script_events(&snapshot),
        runtime_shell.field_notice,
        runtime_shell.visible_wait_sfx_boundary,
        runtime_shell
            .shell
            .session()
            .state()
            .script_runtime
            .item_notify_queued,
        snapshot.script_events.item_notify_queued,
        runtime_shell.last_audio_events
    )
}

fn advance_visible_smoke_walk_warp_phase(runtime_shell: &mut BevyRuntimeShell) -> Result<bool> {
    let Some(phase) = runtime_shell.visible_walk_warp_phase else {
        return Ok(false);
    };
    match phase {
        VisibleWalkWarpPhase::FadeOut => {
            reset_visible_navigation_state(runtime_shell);
            queue_visible_current_music(runtime_shell)?;
            runtime_shell.visible_walk_warp_phase = Some(VisibleWalkWarpPhase::FadeIn);
        }
        VisibleWalkWarpPhase::FadeIn => {
            runtime_shell.visible_walk_warp_phase = None;
            runtime_shell.screen_fade = None;
            let pitfall = runtime_shell
                .shell
                .last_frame()
                .and_then(|frame| frame.warp.as_ref())
                .is_some_and(|warp| {
                    matches!(
                        warp.trigger.permission,
                        crate::core::world::collision::permissions::PIT
                            | crate::core::world::collision::permissions::PIT_68
                    )
                });
            if pitfall {
                begin_visible_pitfall_landing(runtime_shell)?;
            } else {
                settle_visible_overworld_arrival(runtime_shell, "walk_warp")?;
            }
        }
        VisibleWalkWarpPhase::ScriptFadeIn => {
            runtime_shell.visible_walk_warp_phase = None;
            runtime_shell.screen_fade = None;
            settle_visible_overworld_arrival(runtime_shell, "script_warp")?;
        }
        VisibleWalkWarpPhase::MapReloadFadeIn => {
            runtime_shell.visible_walk_warp_phase = None;
            runtime_shell.screen_fade = None;
            if let Some(cursor) = runtime_shell.map_reload_return_cursor.take() {
                arm_visible_active_script_cursor(
                    runtime_shell,
                    &cursor.source_script,
                    cursor.command_index,
                );
            }
            continue_visible_script_after_prompt(runtime_shell)?;
        }
    }
    mark_runtime_snapshot_dirty(runtime_shell);
    Ok(true)
}

fn build_visible_title_menu(
    program: &RuntimePresentationProgram,
    static_title_image: Option<&str>,
    spawn_identifier: u16,
    save_path: Option<PathBuf>,
) -> Result<TitleMenu> {
    let parameters = RuntimeTitlePresentationParameters::from_program(program)?;
    let main_menu = RuntimeTitleMainMenuDefinition::from_program(program)?;
    let mut presentation_machine =
        RuntimePresentationPhaseMachine::new(program, "start_title_screen", "title_screen")?;
    presentation_machine
        .memory
        .insert("hSCX".to_string(), u16::from(parameters.entrance_start_scx));
    presentation_machine
        .memory
        .insert("wJumptableIndex".to_string(), 0);
    presentation_machine
        .memory
        .insert("wTitleScreenTimer".to_string(), 0);
    presentation_machine
        .memory
        .insert("wSuicuneFrame".to_string(), 0);
    presentation_machine
        .memory
        .insert("hClockResetTrigger".to_string(), 0);
    presentation_machine
        .memory
        .insert(parameters.timeout_fade_register.clone(), 0);
    presentation_machine.memory.insert(
        parameters.crystal_oam_target.clone(),
        u16::from(parameters.crystal_initial_y),
    );
    presentation_machine
        .values
        .insert("title_suicune_frame".to_string(), 0);
    let mut title = TitleMenu {
        northstar_opening: None,
        static_title_image: static_title_image.map(str::to_owned),
        spawn_identifier: spawn_identifier,
        save_path: save_path.clone(),
        cursor: MenuCursor {
            surface_id: "title".to_string(),
            option_index: 0,
        },
        presentation_machine,
        title_teardown: None,
        main_menu_entry_interpreter: None,
        main_menu_phase_interpreter: None,
        main_menu_waiting_for_input: false,
        main_menu,
        timeout_fade_rate: parameters.timeout_fade_rate,
        timeout_fade_register: parameters.timeout_fade_register,
        timeout_fade_audio: parameters.timeout_fade_audio,
        entrance_start_scx: parameters.entrance_start_scx,
        entrance_scroll_step: parameters.entrance_scroll_step,
        crystal_oam_target: parameters.crystal_oam_target,
        crystal_initial_y: parameters.crystal_initial_y,
        suicune_iterator_operation_index: parameters.suicune_iterator_operation_index,
        teardown_start_operation_index: parameters.teardown_start_operation_index,
        teardown_dispatch_operation_index: parameters.teardown_dispatch_operation_index,
        suicune_frames: parameters.suicune_frames,
        suicune_selector_mask: parameters.suicune_selector_mask,
        suicune_selector_shift_left: parameters.suicune_selector_shift_left,
        suicune_selector_swap_nibbles: parameters.suicune_selector_swap_nibbles,
        joypad_mask: 0,
    };
    if title.static_title_image.is_some() {
        reset_visible_title_program(&mut title);
    }
    Ok(title)
}

fn initialize_bevy_runtime_shell(
    asset_root: AssetRoot,
    runtime: CrystalRuntime,
    start: BevyShellStart,
    config: BevyShellConfig,
) -> Result<BevyRuntimeShell> {
    #[cfg(target_arch = "wasm32")]
    runtime.install_browser_runtime_files()?;
    #[cfg(any(test, feature = "location-tester"))]
    let runtime_tile_start = matches!(&start, BevyShellStart::NewGameAtRuntimeTile { .. });
    #[cfg(all(feature="location-tester",not(target_arch="wasm32")))]
    let fair_capture = runtime_tile_start && config.render_test_party && config.quick_save_path.is_none()
        && config.render_test_screenshot.is_some() && !config.render_test_live;
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    native_profile::stage("mount", true);
    #[cfg(not(target_arch = "wasm32"))]
    let asset_root = if !runtime.has_runtime_files() {
        asset_root
    } else if cfg!(feature = "standalone")
        || runtime.has_indexed_assets()
        || (cfg!(feature = "voxel-view") && startup_policy::is_minnesota(&runtime))
    {
        // The native presentation readers can also mount non-indexed Minnesota
        // packs. Avoid writing every asset to disk before opening the window.
        runtime.mount_presentation_assets()?
    } else {
        runtime.materialize_runtime_files()?
    };
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    native_profile::stage("mount", false);
    let initial_arrival_reason = match &start {
        BevyShellStart::NewGame { .. } => Some("new_game"),
        #[cfg(any(test, feature = "location-tester"))]
        BevyShellStart::NewGameAtRuntimeTile { .. } => None,
        BevyShellStart::LoadSave { .. } => None,
        BevyShellStart::Title { .. } => None,
    };
    let restore_loaded_visible_state = matches!(&start, BevyShellStart::LoadSave { .. });
    let initial_player_name_prompt = matches!(&start, BevyShellStart::NewGame { .. });
    let mut title_menu = match &start {
        BevyShellStart::Title {
            spawn_identifier,
            save_path,
        } => Some(build_visible_title_menu(
            runtime.title_presentation_program(),
            runtime
                .data()
                .runtime_title_screen
                .static_title_image
                .as_deref(),
            *spawn_identifier,
            save_path.clone(),
        )?),
        _ => None,
    };
    let reduced_motion = northstar_opening::prefers_reduced_motion();
    if northstar_opening::enabled(&runtime)
        && let Some(title) = &mut title_menu
    {
        title.northstar_opening = Some(northstar_opening::Opening::new(reduced_motion));
    }
    let skip_title_sequence = startup_policy::skips_title_sequence(&runtime);
    let source_opening = startup_policy::plays_source_movie(&runtime, reduced_motion);
    let intro_parameters = (source_opening && matches!(&start, BevyShellStart::Title { .. }))
        .then(|| {
            RuntimeIntroPresentationParameters::from_program(runtime.title_presentation_program())
        })
        .transpose()?;
    let mut intro_screen = intro_parameters
        .map(|parameters| {
            VisibleIntroScreen::from_program(parameters, runtime.title_presentation_program())
        })
        .transpose()?;
    let regional_movie = keepsakes_movie::enabled(&runtime);
    if let Some(intro) = intro_screen.as_mut() {
        if regional_movie {
            intro.keepsakes_frame = Some(0);
        } else {
            apply_visible_intro_background_binding(
                intro,
                &runtime.data().runtime_title_screen.program,
            )?;
        }
    }
    let splash_screen =
        (source_opening && !regional_movie && matches!(&start, BevyShellStart::Title { .. }))
            .then(|| VisibleSplashScreen::from_program(runtime.title_presentation_program()))
            .transpose()?;
    let intro_display_screen = intro_screen.clone();
    let intro_sprite_bundle = intro_screen
        .as_ref()
        .map(|_| load_intro_sprite_anim_bundle(runtime.data().sprite_anim_bundle.as_str()))
        .transpose()?;
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    native_profile::stage("shell", true);
    let mut shell = match start {
        BevyShellStart::NewGame { spawn_identifier } => {
            RuntimeGameShell::new_game(asset_root.clone(), runtime.clone(), spawn_identifier)?
        }
        #[cfg(any(test, feature = "location-tester"))]
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name,
            tile_x,
            tile_y,
        } => {
            let location = |name: &str, x, y| {
                RuntimeGameShell::new_game_at_runtime_tile(
                    asset_root.clone(), runtime.clone(), spawn_identifier, name, x, y,
                )
            };
            #[cfg(feature = "location-tester")]
            let capture = config.render_test_screenshot.is_some()
                && !config.render_test_live
                && config.render_test_walk.is_none()
                && config.quick_save_path.is_none()
                && config.multiplayer.is_none();
            #[cfg(not(feature = "location-tester"))]
            let capture = false;
            if capture && let Some(zone) = runtime.data().safari_zone.as_ref()
                .filter(|zone| zone.maps.contains_key(&map_name))
            {
                let gate = &zone.return_to;
                let mut preview = location(&gate.map_name, gate.tile.x, gate.tile.y)?;
                preserve_preview::enter(&mut preview, &runtime, &map_name, (tile_x, tile_y))?;
                preview
            } else {
                location(&map_name, tile_x, tile_y)?
            }
        }
        BevyShellStart::LoadSave { save_path } => {
            RuntimeGameShell::resume_from_save(asset_root.clone(), runtime.clone(), save_path)?
        }
        BevyShellStart::Title {
            spawn_identifier,
            save_path: _,
        } => RuntimeGameShell::new_game(asset_root.clone(), runtime.clone(), spawn_identifier)?,
    };
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    native_profile::stage("shell", false);
    // Restore civil time before loaded-map callbacks can inspect it. Text
    // frontends do not have a Bevy update before those callbacks run.
    if restore_loaded_visible_state && startup_policy::is_minnesota(&runtime) {
        let sample = NativeRtcSource::system_local().sample();
        shell.update_clock_from_datetime(sample.date, sample.hour, sample.minute, sample.second)?;
    }
    #[cfg(feature = "location-tester")]
    if runtime_tile_start {
        if let Some(name) = config
            .smoke_player_name
            .as_deref()
            .filter(|name| !name.is_empty())
        {
            let player_id = shell.snapshot()?.trainer.player_id;
            shell.set_trainer_identity(name, player_id)?;
        }
    }
    #[cfg(feature = "location-tester")]
    if config.render_test_party {
        anyhow::ensure!(
            runtime_tile_start,
            "render party requires a fresh location start"
        );
        let trainer = shell.snapshot()?.trainer;
        let owner_name = config
            .smoke_player_name
            .as_deref()
            .filter(|name| !name.is_empty())
            .unwrap_or("RENDER");
        let party_size =
            std::env::var("CRYSTAL_RENDER_TEST_PARTY_SIZE").map_or(Ok(1usize), |v| {
                v.parse::<usize>()
                    .context("render party size must be an integer")
            })?;
        anyhow::ensure!(
            (1..=6).contains(&party_size),
            "render party size must be between 1 and 6"
        );
        let regional = startup_policy::is_minnesota(&runtime);
        let party_species = std::env::var("CRYSTAL_RENDER_TEST_PARTY_SPECIES")
            .unwrap_or_else(|_| if regional { "BIRCHIT" } else { "TOTODILE" }.into())
            .to_ascii_uppercase();
        anyhow::ensure!(
            !regional || crystal_voxel_view::is_regional_species(&party_species),
            "Minnesota field previews require an active regional species"
        );
        for _ in 0..party_size {
            shell.add_party_pokemon(
                &party_species,
                30,
                None,
                None,
                owner_name,
                trainer.player_id,
                Dv::from_non_hp(9, 9, 9, 9),
            )?;
        }
    }
    #[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
    if runtime_tile_start && config.quick_save_path.is_none() && config.render_test_measure.is_some()
        && config.render_test_walk.as_deref() == Some("north-shore")
    {
        render_walk::north_shore::seed(&mut shell, &runtime)?;
    }
    #[cfg(feature = "location-tester")]
    if config.render_test_league {
        anyhow::ensure!(
            runtime_tile_start && !config.render_test_party,
            "League review requires its own fresh location fixture"
        );
        render_walk::league::seed(&mut shell)?;
    }
    if let Some(save_path) = title_menu
        .as_ref()
        .and_then(|title| title.save_path.as_ref())
        && let Ok(saved_state) = shell.runtime().load_save(save_path)
    {
        // GameInit's TryLoadSaveData restores wOptions before the intro. The
        // Lucky-ID routine later reads its two SRAM fields directly during
        // ResetWRAM, so retain those alongside the title's live hRandom state.
        let title_state = shell.session_mut().state_mut();
        title_state.options = saved_state.options;
        title_state.lucky_number_day = saved_state.lucky_number_day;
        title_state.lucky_id_number = saved_state.lucky_id_number;
    }
    #[cfg(feature = "location-tester")]
    if config.render_test_guide_overview.is_some() {
        anyhow::ensure!(runtime_tile_start && config.quick_save_path.is_none(), "Guide fixture must never use a real save");
        let name = shell.session().overworld().map.name.clone();
        if crystal_core::northstar::winter_water::seasonal_water_map(&name) {
            let req=shell.runtime().data().field_moves.surf.badge.clone();
            let state=shell.session_mut().state_mut();
            let badges=if req.region.eq_ignore_ascii_case("kanto") { &mut state.badges.kanto } else { &mut state.badges.johto };
            if let Some(badge)=badges.get_mut(req.index) { *badge=true; }
        }
    }
    #[cfg(any(test, feature = "location-tester"))]
    if config.render_test_date.is_some() {
        anyhow::ensure!(runtime_tile_start && config.quick_save_path.is_none() && config.render_test_hour.is_some(),"render-test date requires a fresh disposable location fixture and fixed hour");
    }
    #[cfg(any(test, feature = "location-tester"))]
    if let Some(hour) = config.render_test_hour {
        anyhow::ensure!(hour < 24, "render-test hour {hour} is outside 0..24");
        shell.update_clock_from_datetime(config.render_test_date.unwrap_or(GameDate::new(2000,1,1)), hour, 0, 0)?;
    }
    #[cfg(feature = "location-tester")]
    if let Some((tile, mount)) = config.render_test_preview_mount {
        anyhow::ensure!(
            runtime_tile_start && config.quick_save_path.is_none()
                && config.render_test_screenshot.is_some() && !config.render_test_live
                && config.multiplayer.is_none(),
            "mount preview requires a fresh location screenshot without saving"
        );
        if let Some(route) = &config.render_test_walk {
            anyhow::ensure!(
                config.voxel_view_enabled == Some(true)
                    && config.render_test_second_screenshot.is_none()
                    && (1..=2).contains(&route.len())
                    && route.bytes().all(|key| matches!(key, b'L' | b'R' | b'U' | b'D')),
                "a mounted motion screenshot needs one or two directions on a single 3D view"
            );
            // Keep the short camera sequence on the field through the turn.
            shell
                .session_mut()
                .state_mut()
                .flags
                .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)?;
        }
        mount.place(&mut shell, tile)?;
    }
    #[cfg(feature = "location-tester")]
    if let Some(flag) = config.render_test_preview_flag.as_deref() {
        anyhow::ensure!(
            runtime_tile_start && config.quick_save_path.is_none(),
            "preview flag requires a fresh disposable location session without saving"
        );
        for name in flag.split(',').map(str::trim) {
            shell.set_script_flag_for_smoke(name)?;
        }
    }
    #[cfg(feature = "location-tester")]
    if config.render_test_preview_doll.is_some() {
        anyhow::ensure!(
            runtime_tile_start
                && config.quick_save_path.is_none()
                && config.render_test_screenshot.is_some()
                && !config.render_test_live
                && shell.current_map_name() == "PlayersHouse2F",
            "doll preview requires a fresh bedroom screenshot without saving"
        );
    }
    if title_menu.is_some() || initial_player_name_prompt {
        // MainMenu clears GAME_TIMER_COUNTING_F. The bit is armed only when
        // the new-game introduction reaches FinishContinue.
        shell
            .session_mut()
            .state_mut()
            .set_game_timer_counting(false);
    }
    // The interactive Bevy shell does not need to retain a serialized
    // command/result frame for every 60 Hz joypad sample.  Keeping the
    // authoritative state/checksum while disabling that diagnostic journal
    // avoids per-frame allocation and state-frame encoding.
    shell.set_runtime_journal_enabled(false);

    let initial_snapshot = shell.snapshot()?;
    let deterministic_session_start = initial_snapshot.state_checksum;
    let deterministic_session_checkpoint = if initial_snapshot.trainer.player_name.is_empty() {
        None
    } else {
        Some(visible_deterministic_session_checkpoint(
            &shell,
            deterministic_session_start.clone(),
        )?)
    };
    let mut runtime_shell = BevyRuntimeShell {
        flygon_field_actions: std::collections::BTreeSet::new(),
        lcd_animation_frame: 0,
        ambient_tileset_animation_active: false,
        ambient_tileset_animation_schedule: Vec::new(),
        battle_lcd_animation_active: false,
        asset_root,
        minnesota_atlas: minnesota_atlas_routes::walking_stops(runtime.data()),
        runtime,
        shell,
        link_peer_look: None,
        latest_rtc_sample: None,
        #[cfg(test)]
        test_controller_rtc_sample: None,
        splash_screen,
        intro_screen,
        intro_audio_clock: Some(VisibleIntroSourceAudioClock::new()?),
        intro_completion_clock: None,
        intro_completed_input_boundaries: VecDeque::new(),
        intro_display_screen,
        intro_sprite_bundle,
        title_menu,
        new_game_pre_overworld: false,
        visible_continue_screen: None,
        credits_screen: None,
        last_error: None,
        #[cfg(feature = "location-tester")]
        render_test_error: None,
        #[cfg(feature = "location-tester")]
        render_test_guide_overview: config.render_test_guide_overview.is_some(),
        last_action_status: None,
        last_audio_events: Vec::new(),
        pending_audio: Vec::new(),
        audio_source_cache: HashMap::new(),
        pending_music_stop: false,
        pending_full_audio_reset: false,
        pending_victory_music_delay: false,
        transient_audio_playing: false,
        active_transient_kind: None,
        victory_music_after_messages: None,
        current_sfx_priority: 0,
        active_music: None,
        faded_music: None,
        music_volume: 7,
        music_fade: None,
        last_battle_cry_key: None,
        pending_battle_cries_after_messages: VecDeque::new(),
        battle_enemy_send_out_pending: false,
        battle_player_send_out_pending: false,
        battle_enemy_hp_at_player_send_out: None,
        pending_battle_scenes_after_message: VecDeque::new(),
        pending_plain_battle_map_reload: false,
        last_overworld_input: None,
        overworld_interaction_consumed_a: false,
        field_text_consumed_a: false,
        field_text_consumed_b: false,
        natural_movement: Default::default(),
        player_walk_from: None,
        party_crossing: None,
        player_canoe_shore_step: None,
        player_walk_frame_ticks: 0,
        player_walk_total_ticks: WALK_FRAME_HOLD_TICKS,
        player_walk_stride: false,
        player_walk_mirror_stride: false,
        player_walk_direction_phases: HashMap::new(),
        object_walk_frame_ticks: 0,
        object_walk_total_ticks: WALK_FRAME_HOLD_TICKS,
        object_walk_frame_ticks_by_id: BTreeMap::new(),
        object_walk_total_ticks_by_id: BTreeMap::new(),
        object_walk_stride: false,
        object_walk_from: BTreeMap::new(),
        pending_follower_walks: VecDeque::new(),
        follower_visible_tile_overrides: BTreeMap::new(),
        object_walk_phases: BTreeMap::new(),
        object_walk_direction_phases: HashMap::new(),
        trainer_walk_from: None,
        pending_overworld_step_boundary: None,
        pending_overworld_warp_scene: None,
        visible_script_movement: None,
        visible_script_movement_scene: None,
        visible_player_sprite_y_offset: 0,
        overworld_direction_repeat_ticks: 0,
        overworld_held_direction: None,
        overworld_held_directions: VecDeque::new(),
        overworld_buffered_direction: None,
        pending_overworld_direction_press: None,
        pending_overworld_a_press: false,
        pending_ui_button_presses: VecDeque::new(),
        ui_held_direction: None,
        ui_direction_repeat_ticks: 0,
        h_in_menu: 0,
        recent_overworld_inputs: VecDeque::new(),
        deterministic_session_start,
        deterministic_session_checkpoint,
        deterministic_input_frames: VecDeque::new(),
        deterministic_battle_actions: VecDeque::new(),
        pending_link_battle_action: None,
        pending_link_battle_replacement: None,
        deterministic_menu_results: VecDeque::new(),
        last_runtime_action: None,
        quick_save_path: config.quick_save_path,
        active_script_cursor: None,
        map_reload_return_cursor: None,
        pending_scene_script: None,
        deferred_script_warp_arrival_scripts: false,
        script_command_cursor: 0,
        start_menu_cursor: None,
        keybindings_open: false,
        menu_cursor: None,
        sell_cursor: None,
        shop_top_cursor: Some(MenuCursor {
            surface_id: "shop:top".to_string(),
            option_index: 0,
        }),
        shop_quantity: None,
        shop_notice: None,
        shop_welcome_seen: false,
        shop_return_to_top_after_notice: false,
        shop_close_after_notice: false,
        elevator_cursor: None,
        yes_no_cursor: None,
        pending_phone_prompt: None,
        pending_remember_password: None,
        pending_day_of_week: None,
        pending_trainer_sight: None,
        pending_trainer_intro: None,
        visible_map_name_sign: None,
        pending_delete_save: None,
        pending_clock_reset: None,
        pending_mystery_gift: None,
        pending_time_set: None,
        pending_oak_intro: None,
        pending_gender_selection: None,
        screen_fade: None,
        visible_blackout_phase: None,
        poison_blackout_recovery: false,
        pending_poison_blackout: false,
        visible_walk_warp_phase: None,
        field_text_reveal: None,
        field_text_timing: None,
        rendered_field_text_identity: None,
        dialogue_log_identity: None,
        dialogue_log_events: VecDeque::new(),
        movement_log_events: VecDeque::new(),
        input_log_events: VecDeque::new(),
        selected_player_gender: None,
        pending_name_input: None,
        pending_mail_input: None,
        pending_mail_read: None,
        pending_name_choice: None,
        pending_player_name_return: None,
        pending_standard_capture: None,
        visible_bug_contest_replacement: None,
        pending_gift_pokemon_nickname: None,
        pending_gift_pokemon_pc_notice: false,
        pending_egg_hatch_nickname: None,
        visible_field_item_notice: None,
        party_menu_open: false,
        party_return_start_menu_cursor: None,
        party_summary_open: false,
        party_summary_page: 1,
        party_cursor: 0,
        party_action_cursor: None,
        party_give_take_cursor: None,
        party_mail_take_stage: None,
        party_held_item_give_target: None,
        held_item_swap_prompt: false,
        pending_contextual_field_move: None,
        pending_script_party_selection: None,
        pending_link_trade_party_slot: None,
        pending_link_trade_confirmation: None,
        pending_link_trade_save: false,
        pending_link_room_selection: None,
        pending_linked_friend_wait: false,
        pending_link_room_session: false,
        pending_npc_trade_commit: None,
        npc_trade_reveal: None,
        pending_photo_studio_commit: None,
        kurt_apricorn_cursor: None,
        kurt_apricorn_quantity: None,
        buena_prize_cursor: None,
        visible_buena_password: None,
        visible_battle_tower_challenge_menu: None,
        visible_battle_tower_room_menu: None,
        visible_unown_puzzle: None,
        visible_unown_printer: None,
        visible_slot_machine: None,
        visible_card_flip: None,
        ring_toss: None,
        casino: None,
        outings: None,
        show: None,
        frontier: None,
        visible_heal_machine: None,
        visible_magnet_train: None,
        visible_unown_words: None,
        visible_diploma: None,
        battle_origin: VisibleBattleOriginState::default(),
        visible_battle_transition: None,
        wild_entry_hold: Default::default(),
        visible_battle_sliding_intro: None,
        visible_catch_tutorial: None,
        visible_capture_animation: None,
        visible_move_animations: VecDeque::new(),
        double_motion: double_motion::Timeline::default(),
        visible_move_audio_wait: None,
        text_battle_replays: None,
        battle_fainted_hud: [false; 2],
        battle_retained_text: Vec::new(),
        visible_send_out_animation: None,
        visible_trainer_exit_animation: None,
        visible_frontpic_animation: None,
        visible_fishing_animation: None,
        visible_egg_hatch: None,
        heal_music_active: false,
        josie_heal: None,
        party_move_reorder_open: false,
        party_move_reorder_origin: None,
        party_switch_cursor: None,
        party_hp_transfer_source: None,
        party_hp_transfer_move: None,
        pokedex_menu_open: false,
        pokedex_detail_open: false,
        pokedex_detail_page: 0,
        pokedex_scripted_entry: false,
        pokedex_cursor: 0,
        pokedex_scroll: 0,
        pokedex_controls: VisiblePokedexControls::default(),
        pokegear_menu_open: false,
        pokegear_exit: None,
        pokegear_exit_input_blocked: false,
        pokegear_standalone_map: false,
        pokegear_map_radio_delay: None,
        pokegear_return_start_menu_cursor: None,
        pokegear_cursor: 0,
        northstar_gear: northstar_gear::Gear::default(),
        pokegear_map_animation_frame: 0,
        pokegear_phone_cursor: 0,
        pokegear_phone_scroll: 0,
        pokegear_phone_menu: None,
        pokegear_phone_delete_question_retained: false,
        pokegear_phone_status: None,
        pokegear_phone_call: None,
        incoming_phone_sequence: None,
        incoming_phone_contact: None,
        pokegear_page: PokegearPage::Clock,
        pokegear_radio_station: None,
        pokegear_radio_broadcast: None,
        pokegear_radio_input_blocked: false,
        pokegear_joypad: crate::core::input::JoyTextDelay::default(),
        pokegear_joypad_prepared: false,
        pokegear_opening_buttons: 0,
        pokegear_radio_tuning_knob: initial_snapshot.progression.radio_tuning_knob,
        active_pokegear_radio: None,
        battle_tactics: keepsakes_tactics::View::List,
        keepsakes_line: None,
        keepsakes_notified: None,
        trainer_card_open: false,
        trainer_card_return_start_menu_cursor: None,
        trainer_card_page: VisibleTrainerCardPage::Info,
        journal_trip_bookmark: None,
        trainer_card_colon_visible: false,
        trainer_card_colon_ticks: 0,
        trainer_card_badge_frame: 0,
        trainer_card_badge_ticks: 0,
        options_menu_open: false,
        #[cfg(all(feature = "standalone", not(target_arch = "wasm32")))]
        desktop_settings_requested: false,
        options_cursor: 0,
        save_menu_open: false,
        save_flow: None,
        special_boundary: None,
        visible_wait_sfx_boundary: false,
        pending_wait_play_sfx: VecDeque::new(),
        wait_play_sfx_completion: None,
        special_boundary_queue: VecDeque::new(),
        visible_special_text_pause_frames: None,
        visible_internal_special_delay_frames: None,
        pending_special_cry: None,
        pending_special_sound: None,
        visible_balance_overlay: None,
        visible_mom_bank: None,
        visible_overworld_emote: None,
        visible_earthquake: None,
        visible_ledge_jump: None,
        visible_grass_rustle: None,
        visible_strength_boulder_dust: None,
        visible_script_delay_frames: None,
        poison_flash_frames_remaining: 0,
        field_pack_pocket: None,
        pack_item_switch_origin: None,
        last_field_pack_pocket: FieldPackPocket::Items,
        field_pack_cursor_positions: [0; 4],
        field_pack_scroll_positions: [0; 4],
        field_pack_action_cursor: None,
        field_pack_target_mode: None,
        tmhm_teach_prompt_cursor: None,
        pending_tmhm_text_stage: None,
        tmhm_decision_prompt_cursor: None,
        tmhm_decision: None,
        tmhm_forget_menu_open: false,
        move_learn_decision_cursor: None,
        move_learn_decision: None,
        move_learn_forget_menu_open: false,
        move_learn_result: None,
        battle_pack_target_mode: None,
        pack_toss: None,
        battle_messages: VecDeque::new(),
        after_move: VecDeque::new(),
        battle_text_reveal: None,
        battle_fanfare_messages: VecDeque::new(),
        battle_evolution_cries: VecDeque::new(),
        battle_evolution_cancellations: VecDeque::new(),
        field_evolution_cancellation: None,
        visible_evolution: None,
        battle_sounds_after_messages: VecDeque::new(),
        battle_entry_messages_remaining: 0,
        battle_trainer_result: None,
        battle_message_scene: None,
        battle_message_scenes: VecDeque::new(),
        battle_exp_tween: None,
        pending_battle_exp_tweens: VecDeque::new(),
        battle_level_stats: VecDeque::new(),
        battle_hp_tween: None,
        bag_cursor: None,
        key_item_cursor: None,
        ball_cursor: None,
        tmhm_cursor: None,
        custom_item_cursor: None,
        storage_cursor: None,
        pc_list_scroll: 0,
        pc_item_cursor: None,
        pc_item_switch_origin: None,
        pc_item_move_sequence: None,
        pc_item_scroll: 0,
        pc_item_row: 0,
        pc_item_action: None,
        pc_item_quantity: None,
        pc_joypad: crate::core::input::JoyTextDelay::default(),
        pc_joypad_vblank_prepared: false,
        pc_menu_input_wait_frames: 0,
        pc_hub_session_open: false,
        pc_hub_cursor: None,
        hall_of_fame_pc_index: None,
        player_pc_action_cursor: None,
        decoration_menu: None,
        mailbox_cursor: None,
        mailbox_scroll: 0,
        mailbox_action_cursor: None,
        mailbox_attach_index: None,
        mailbox_attach_return_index: None,
        mailbox_confirmation_response: None,
        pc_confirmation: None,
        bill_pc_session_open: false,
        bill_pc_action_cursor: None,
        bill_pc_box_cursor: None,
        bill_pc_box_action_cursor: None,
        bill_pc_move_open: false,
        bill_pc_move_party_open: false,
        bill_pc_move_loaded_box: 0,
        bill_pc_move_source: None,
        bill_pc_move_save: None,
        bill_pc_pokemon_action_cursor: None,
        bill_pc_pokemon_summary: None,
        bill_pc_deposit_open: false,
        pending_pc_release: None,
        pc_release_sequence: None,
        pc_transfer_sequence: None,
        pc_notice: None,
        bell_cue: false,
        bell_cut: None,
        field_notice: None,
        field_notice_queue: VecDeque::new(),
        pending_item_notification: None,
        field_notice_scene: None,
        pending_field_travel_arrival: false,
        pending_field_travel_delay_frames: None,
        visible_field_travel_animation: None,
        pending_field_notice_sound: None,
        pending_field_notice_cry: None,
        pending_field_battle_entry: false,
        pending_field_notice_effect_frames: None,
        visible_cut_animation: None,
        pending_whirlpool_sound_wait: false,
        visible_headbutt_animation: None,
        visible_flash_animation: None,
        visible_fly_animation: None,
        visible_waterfall_animation: None,
        pending_surf_start_from: None,
        fly_cursor: None,
        battle_action_cursor: None,
        battle_move_cursor: None,
        battle_move_swap_origin: None,
        battle_shift_prompt_cursor: None,
        battle_faint_prompt_cursor: None,
        battle_switch_cursor: None,
        battle_party_action_cursor: None,
        battle_party_summary_open: false,
        pending_battle_move_switch_slot: None,
        party_move_cursor: None,
        snapshot_revision: 0,
        cached_snapshot: None,
    };
    if initial_player_name_prompt {
        open_visible_name_choice(&mut runtime_shell)?;
    }
    if runtime_shell.pending_name_input.is_none() && runtime_shell.pending_name_choice.is_none() {
        if restore_loaded_visible_state {
            restore_visible_loaded_runtime_state(&mut runtime_shell, "load_save")?;
        } else if let Some(reason) = initial_arrival_reason {
            settle_visible_overworld_arrival(&mut runtime_shell, reason)?;
        }
    }
    #[cfg(any(test, feature = "location-tester"))]
    if runtime_tile_start {
        // Runtime-tile starts still execute the map's authoritative callback.
        // Finish its terminal EndCallback/control records before exposing the
        // first test joypad frame, just as an ordinary arrival does.
        #[cfg(feature = "location-tester")]
        let preview_flag = config.render_test_preview_flag.as_deref();
        #[cfg(not(feature = "location-tester"))]
        let preview_flag: Option<&str> = None;
        #[cfg(feature = "location-tester")]
        let preview_doll = config.render_test_preview_doll.as_deref();
        #[cfg(not(feature = "location-tester"))]
        let preview_doll: Option<&str> = None;
        // The session constructor can decide a callback branch before the
        // fixture flag is installed. Settle that initial callback, then rerun
        // the same production map-entry callback path for the disposable state.
        for refresh in 0..if preview_flag.is_some() || preview_doll.is_some() {
            2
        } else {
            1
        } {
            if refresh == 1 {
                if let Some(flag) = preview_flag {
                    for name in flag.split(',').map(str::trim) {
                        runtime_shell.shell.set_script_flag_for_smoke(name)?;
                    }
                }
                if let Some(id) = preview_doll {
                    let decoration = runtime_shell
                        .runtime
                        .data()
                        .decorations
                        .decorations
                        .iter()
                        .find(|entry| {
                            entry.id == id
                                && matches!(
                                    entry.category,
                                    DecorationCategory::BigDoll | DecorationCategory::Ornament
                                )
                        })
                        .with_context(|| format!("unknown doll preview {id}"))?
                        .clone();
                    runtime_shell
                        .shell
                        .set_script_flag_for_smoke(&decoration.event_flag)?;
                    let side = (decoration.category == DecorationCategory::Ornament)
                        .then_some(DecorationSide::Left);
                    runtime_shell
                        .shell
                        .set_up_decoration(&decoration.id, side)?;
                    // Reload through ordinary map entry so the newly visible
                    // doll receives a loaded object struct as well as a flag.
                    let spawn = runtime_shell.runtime.title_new_game_spawn_identifier()?;
                    runtime_shell
                        .shell
                        .transition_to_spawn_point(spawn, "MAPSETUP_WARP")?;
                    anyhow::ensure!(
                        runtime_shell.shell.current_map_name() == "PlayersHouse2F",
                        "doll preview requires the title spawn to be in PlayersHouse2F"
                    );
                } else {
                    runtime_shell
                        .shell
                        .apply_current_map_setup_callbacks("MAPSETUP_WARP")?;
                }
            }
            continue_visible_script_after_prompt(&mut runtime_shell)?;
            let snapshot = runtime_shell.shell.snapshot()?;
            if !snapshot.script_events.audio_events.is_empty() {
                drain_visible_audio_events(&mut runtime_shell)?;
            }
            if has_visible_pending_non_audio_script_events(&snapshot) {
                drain_visible_non_audio_script_events(&mut runtime_shell)?;
            }
            close_visible_noninteractive_runtime_surfaces_until_idle(&mut runtime_shell)?;
        }
        if preview_flag.is_some_and(|flags| {
            flags
                .split(',')
                .any(|flag| flag.trim() == "ENGINE_GOLDENROD_DEPT_STORE_SALE_IS_ON")
        }) && runtime_shell.shell.current_map_name() == "GoldenrodDeptStoreRoof"
        {
            let declared =
                &runtime_shell.runtime.data().maps["GoldenrodDeptStoreRoof"].script_block_changes;
            let state = runtime_shell.shell.session().state();
            let actual = state
                .map_block_overrides
                .get("GoldenrodDeptStoreRoof")
                .context("sale preview callback did not produce rooftop block overrides")?;
            let sale: Vec<_> = declared
                .iter()
                .filter(|c| c.source_script.starts_with(".SaleIsOn@"))
                .collect();
            anyhow::ensure!(
                !sale.is_empty(),
                "sale preview requires declared sale block changes"
            );
            for change in sale {
                let stride = crate::core::systems::script_blocks::CHANGE_BLOCK_COORD_STRIDE;
                anyhow::ensure!(
                    actual.get(&(change.x / stride, change.y / stride)) == Some(&change.block_id),
                    "sale preview callback did not apply its declared block change"
                );
            }
        }
    }
    if skip_title_sequence && runtime_shell.title_menu.is_some() {
        startup_policy::open_main_menu(&mut runtime_shell)?;
    }
    // Finish decoding before the first presentation tick. A still title
    // needs the title audio but skips the film score.
    if regional_movie && runtime_shell.intro_screen.is_some() {
        prepare_keepsakes_score(&mut runtime_shell)?;
    }
    if regional_movie && !skip_title_sequence && runtime_shell.title_menu.is_some() {
        prepare_keepsakes_title_audio(&mut runtime_shell)?;
    }
    // Initialization may execute callbacks through direct shell mutations;
    // never carry an intermediate routing snapshot into the first joypad
    // frame.
    mark_runtime_snapshot_dirty(&mut runtime_shell);
    safari_catch_visible::restore(&mut runtime_shell)?;
    #[cfg(all(feature="location-tester",not(target_arch="wasm32")))]
    if fair_capture && let Ok(frame) = std::env::var("CRYSTAL_RENDER_TEST_BAKERY") {
        runtime_shell = bakery_capture::frame(runtime_shell, &frame)?;
    }
    #[cfg(all(feature="location-tester",not(target_arch="wasm32")))]
    if fair_capture && let Ok(frame) = std::env::var("CRYSTAL_RENDER_TEST_SHOW") {
        outings::show::capture::frame(&mut runtime_shell,&frame)?;
    }
    Ok(runtime_shell)
}

include!("bevy_shell/deterministic_session.rs");
include!("bevy_shell/battle_reward_clock.rs");
include!("bevy_shell/multiplayer.rs");
include!("bevy_shell/player_customization.rs");
include!("bevy_shell/save_management.rs");
include!("bevy_shell/field_travel.rs");
include!("bevy_shell/trainer_card.rs");
include!("bevy_shell/pokedex.rs");
include!("bevy_shell/radio.rs");
include!("bevy_shell/pokegear_input.rs");
include!("bevy_shell/pc_input.rs");
include!("bevy_shell/mailbox.rs");
include!("bevy_shell/pokegear_exit.rs");
include!("bevy_shell/title_menu.rs");
include!("bevy_shell/clock_reset.rs");
include!("bevy_shell/splash_screen.rs");
include!("bevy_shell/credits.rs");
include!("bevy_shell/hall_of_fame.rs");
include!("bevy_shell/script_callbacks.rs");
include!("bevy_shell/economy.rs");
include!("bevy_shell/battle_sound.rs");
include!("bevy_shell/battle_messages.rs");
include!("bevy_shell/fair_food_surprises.rs");
include!("bevy_shell/battle_results.rs");
include!("bevy_shell/battle_origin.rs");
include!("bevy_shell/encounter_anchor.rs");
include!("bevy_shell/fishing_anchor.rs");
include!("bevy_shell/walking_anchor.rs");
include!("bevy_shell/surf_anchor.rs");
include!("bevy_shell/surf_anchor_preview.rs");
include!("bevy_shell/trainer_anchor.rs");
include!("bevy_shell/scripted_trainer_anchor.rs");
include!("bevy_shell/scripted_ground_anchor.rs");
include!("bevy_shell/battle_entry.rs");
include!("bevy_shell/move_reminder.rs");
include!("bevy_shell/battle_sliding_intro.rs");
#[cfg(feature = "voxel-view")]
#[path = "bevy_shell/battle_source_overlay.rs"]
mod projected_source_oam;
#[cfg(feature = "voxel-view")]
include!("bevy_shell/battle_3d.rs");
#[cfg(all(feature="voxel-view",not(target_arch="wasm32")))]
#[path="bevy_shell/battle_species_prewarm.rs"]
mod battle_species_prewarm;

#[cfg(feature = "voxel-view")]
include!("bevy_shell/world_entry.rs");
#[cfg(any(test, feature = "voxel-view"))]
#[path = "bevy_shell/authored_visual_sources.rs"]
mod authored_visual_sources;
#[cfg(feature = "voxel-view")]
#[path = "bevy_shell/connected_actors.rs"]
mod connected_actors;
#[path = "bevy_shell/classic_seam_actors.rs"]
mod classic_seam_actors;
#[cfg(feature = "voxel-view")]
include!("bevy_shell/surf_mount.rs");
#[cfg(feature = "voxel-view")]
include!("bevy_shell/battle_source_placement.rs");
include!("bevy_shell/menu_rendering.rs");
include!("bevy_shell/stats_screen.rs");
#[cfg(any(test, feature = "voxel-view"))]
include!("bevy_shell/render_mod.rs");
#[cfg(feature = "voxel-view")]
mod destination_preload;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
pub use destination_preload::compiled_levels::compile_levels;
#[cfg(feature = "voxel-view")]
mod summit_backdrop;
#[path = "bevy_shell/terrain_ledges.rs"]
mod terrain_ledges;
#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
mod installed_grade;
#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
pub use installed_grade::compile_grades;
mod route_geology;
/// Read-only authored ledge metadata shared by native rendering and pack
/// verification. Collision remains authoritative in the production controller.
pub fn authored_visual_jump_ledges(
    width: u16,
    blocks: &[u16],
    collision: &crystal_core::world::collision::TilesetCollision,
    origin: IVec2,
) -> anyhow::Result<std::sync::Arc<[crystal_render_api::VisualJumpLedge]>> {
    terrain_ledges::from_map(width, blocks, collision, origin)
}
include!("bevy_shell/overworld_rendering.rs");
include!("bevy_shell/start_menu.rs");
include!("bevy_shell/competitive_battle.rs");
mod building_pixels;
mod cave_pixels;
mod floor_light;
mod inland_winter_render;
#[cfg(feature = "voxel-view")]
mod marais_atlas;
mod minneapolis_falls_animation;
mod place_pixels;
mod scenery_bindings;
mod seasonal_palette;
mod tile_foreground;
mod tileset_images;
mod timber_rooms;
mod room_surfaces;
mod winona_riverbank;
mod winter_render_behavior;
include!("bevy_shell/text_battle_replay.rs");
include!("bevy_shell/bitmap_font.rs");
#[path = "bevy_shell/metatile_render_flags.rs"]
mod metatile_render_flags;
#[path = "bevy_shell/object_presentation.rs"]
mod object_presentation;

include!("bevy_shell/graphics_assets.rs");
include!("bevy_shell/field_pack.rs");
include!("bevy_shell/field_item_controller_clock.rs");
include!("bevy_shell/fishing_controller_clock.rs");
include!("bevy_shell/item_target_capabilities.rs");

#[cfg(test)]
#[path = "bevy_shell/tests.rs"]
mod tests;
use crystal_assets::{DecorationActionOutcome, DecorationCategory, DecorationSide};

#[cfg(feature = "fullscreen-scaling")]
include!("bevy_shell/fullscreen_scaling.rs");

#[cfg(any(target_arch = "wasm32", test))]
include!("bevy_shell/webmcp.rs");

#[cfg(any(target_arch = "wasm32", test))]
include!("bevy_shell/browser_preferences.rs");

include!("bevy_shell/battle_objects.rs");

include!("bevy_shell/catch_tutorial.rs");

#[cfg(all(not(target_arch = "wasm32"), feature = "desktop-app"))]
mod desktop_settings;
#[cfg(not(target_arch = "wasm32"))]
mod native_navigation;
#[cfg(target_os = "macos")]
mod native_window_lifetime;

#[cfg(not(target_arch = "wasm32"))]
#[path = "bevy_shell/handheld_input.rs"]
mod handheld_input;

#[path = "bevy_shell/safari_catch_visible.rs"]
mod safari_catch_visible;
#[path = "bevy_shell/safari_visible.rs"]
mod safari_visible;

mod card_flip_art;
mod field_dialogue_resume;
mod field_text_program;
mod field_text_timing;
#[cfg(feature = "voxel-view")]
mod mouse_movement;
mod natural_movement;
mod field_tick;
mod standard_capture_resume;

fn visible_controller_snapshot(
    runtime_shell: &mut BevyRuntimeShell,
) -> Result<RuntimeShellSnapshot> {
    let mut snapshot = runtime_shell.shell.presentation_snapshot()?;
    if let Some((label, lines)) = runtime_shell
        .ring_toss
        .as_ref()
        .map(|game| ("ring-toss", game.lines()))
        .or_else(|| casino::lines(runtime_shell))
        .or_else(|| outings::lines(runtime_shell))
    {
        snapshot.phase = RuntimeShellPhase::Text;
        snapshot.ui.menu = None;
        snapshot.ui.pending_yes_no = None;
        snapshot.ui.pending_text_wait = None;
        snapshot.ui.text = Some(RuntimeTextSnapshot {
            label: format!("visible-shell:{label}"),
            source: RuntimeTextSource::AsmText,
            asm_text: Some(lines),
            body: None,
            queued_text_events: 0,
        });
        snapshot.ui.text_window_open = true;
        snapshot.ui.window_open = true;
        return Ok(snapshot);
    }
    if let Some(battle) = &mut snapshot.battle {
        battle.trainer_portrait_visible = battle.trainer_portrait.is_some()
            && (runtime_shell.visible_battle_sliding_intro.is_some()
                || runtime_shell.battle_entry_messages_remaining >= 3
                || visible_trainer_result_frame(runtime_shell).is_some());
    }
    if runtime_shell.elevator_cursor.is_some() {
        elevator_menu::project(runtime_shell, &mut snapshot)?;
        return Ok(snapshot);
    }
    if let Some(scene) = visible_controller_fishing_scene(runtime_shell) {
        snapshot.clone_from(scene);
    }
    if runtime_shell.pending_gift_pokemon_nickname.is_some()
        && (runtime_shell.pending_name_choice.is_some()
            || runtime_shell.pending_name_input.is_some())
    {
        // The gift's nickname surface owns input above the suspended
        // source script. Its earlier confirmation is no longer visible.
        snapshot.ui.pending_yes_no = None;
        snapshot.ui.menu = None;
        snapshot.ui.text = None;
        snapshot.ui.text_window_open = false;
        snapshot.ui.window_open = false;
    }
    if let Some(pages) = visible_field_dialog_pages(&snapshot, &runtime_shell)
        && let Some(reveal) = runtime_shell.field_text_reveal.as_ref()
        && reveal.text == pages.join("\u{1e}")
        && let Some(page) = pages.get(reveal.page_index)
        && let Some(text) = snapshot.ui.text.as_mut()
    {
        // Runtime text bodies contain every authored page. Graphical Bevy
        // crops that stream through its printer; renderer-neutral clients
        // need the same current-page projection or A appears to do nothing.
        text.asm_text = Some(page.clone());
        text.body = None;
    }
    if snapshot.battle.is_none()
        && (runtime_shell.field_notice.is_some()
            || runtime_shell.pc_notice.is_some()
            || visible_pokecenter_pc_text_boundary(&runtime_shell).is_some())
        && let Some(pages) = visible_field_dialog_pages(&snapshot, &runtime_shell)
    {
        // Match the graphical notice owner rather than exposing a source
        // menu or stale writetext history underneath it to text clients.
        let page_index = runtime_shell
            .field_text_reveal
            .as_ref()
            .filter(|reveal| reveal.text == pages.join("\u{1e}"))
            .map_or(0, |reveal| {
                reveal.page_index.min(pages.len().saturating_sub(1))
            });
        if let Some(page) = pages.get(page_index) {
            snapshot.phase = RuntimeShellPhase::Text;
            snapshot.ui.menu = None;
            snapshot.ui.text = Some(RuntimeTextSnapshot {
                label: if runtime_shell.field_notice.is_some() {
                    "visible-shell:field-notice"
                } else if runtime_shell.pc_notice.is_some() {
                    "visible-shell:pc-notice"
                } else {
                    &visible_pokecenter_pc_text_boundary(&runtime_shell)
                        .unwrap()
                        .label
                }
                .to_string(),
                source: RuntimeTextSource::AsmText,
                asm_text: Some(page.clone()),
                body: None,
                queued_text_events: pages.len().saturating_sub(page_index + 1)
                    + runtime_shell.field_notice_queue.len(),
            });
            snapshot.ui.text_window_open = true;
            snapshot.ui.window_open = true;
        }
    }
    if runtime_shell.pc_hub_session_open
        && visible_field_dialog_pages(&snapshot, &runtime_shell).is_none()
    {
        // PCScript suspends the core chooser while the visible controller
        // owns Bill's menus and storage lists. Do not expose that retained
        // chooser in place of the menu that accepts keyboard/MCP input.
        // Boot text and transfer notices keep the field printer above it.
        snapshot.ui.menu = None;
        snapshot.ui.text = None;
        snapshot.ui.text_window_open = false;
    }
    if let Some(message) = runtime_shell.battle_messages.front() {
        // Battle dialogue is owned by the visible controller rather than
        // RuntimeGameShell's script text surface. Project the currently
        // revealed page so renderer-neutral clients see the same textbox
        // that the graphical battle renderer draws instead of a blank HUD
        // or the command menu hidden underneath it.
        snapshot.ui.menu = None;
        snapshot.ui.text = Some(RuntimeTextSnapshot {
            label: "visible-shell:battle-message".to_string(),
            source: RuntimeTextSource::AsmText,
            asm_text: Some(visible_battle_message_text(&runtime_shell, message)),
            body: None,
            queued_text_events: runtime_shell.battle_messages.len().saturating_sub(1),
        });
        snapshot.ui.text_window_open = true;
    }
    if let Some(stats) = runtime_shell
        .battle_level_stats
        .front()
        .filter(|stats| stats.active)
    {
        snapshot.phase = RuntimeShellPhase::Text;
        snapshot.ui.menu = None;
        snapshot.ui.text = Some(RuntimeTextSnapshot {
            label: "visible-shell:level-up-stats".into(),
            source: RuntimeTextSource::AsmText,
            asm_text: Some(stats.text()),
            body: None,
            queued_text_events: 0,
        });
        snapshot.ui.text_window_open = true;
    }
    if snapshot.pending_shop.is_some()
        && runtime_shell.field_notice.is_none()
        && runtime_shell.pc_notice.is_none()
    {
        // The mart owns its welcome, notice, quantity and menu surfaces.
        // Core retains the script's text-window bit while the mart is open;
        // expose the live production owner through the normal entries below.
        snapshot.ui.menu = None;
        snapshot.ui.text = None;
        snapshot.ui.text_window_open = false;
        snapshot.ui.window_open = false;
    }
    let tower_entries = if snapshot.battle.is_none() {
        visible_battle_tower_controller_entries(&runtime_shell)?
    } else {
        None
    };
    if tower_entries.is_some() {
        snapshot.ui.menu = None;
    }
    if tower_entries.is_some() || (snapshot.ui.menu.is_none() && !snapshot.ui.text_window_open) {
        // Runtime text records are retained as execution history after
        // closetext. They are not a visible surface and must not hide a
        // production-controller menu such as Start, Pack, or Party.
        if tower_entries.is_none() {
            snapshot.ui.text = None;
        }
        let mut entries = if let Some(entries) = tower_entries {
            entries
        } else if let Some(battle) = snapshot.battle.as_ref() {
            // The move choice and its result take priority over a staged Shift menu.
            if visible_battle_command_animation_active(runtime_shell)
                || runtime_shell.move_learn_result.is_some()
                || snapshot.pending_move_learn.is_some()
            {
                Vec::new()
            } else {
                visible_battle_command_menu_entries(&snapshot, runtime_shell, battle)?
            }
        } else {
            visible_field_command_entries(&snapshot, &runtime_shell)?
        };
        if entries.is_empty() {
            entries = visible_scene_dialog_entries(&snapshot, &runtime_shell)?;
        }
        if !entries.is_empty() {
            if entries
                .iter()
                .any(|entry| entry.trim_start().starts_with('>'))
            {
                if snapshot.battle.is_none() {
                    snapshot.phase = RuntimeShellPhase::Menu;
                }
                snapshot.ui.menu = Some(RuntimeMenuSnapshot {
                    menu_id: "visible-shell:text-frontend".to_string(),
                    source: RuntimeMenuSource::SpecialRoutine,
                    definition: None,
                    layout: RuntimeMenuLayoutSnapshot {
                        declared_coords: None,
                        data_commands: Vec::new(),
                        vertical_menus: vec![RuntimeVerticalMenuSnapshot {
                            source_script: "visible-shell:text-frontend".to_string(),
                            loadmenu_command_index: 0,
                            verticalmenu_command_index: 0,
                            header_label: "visible-shell:text-frontend".to_string(),
                            data_label: None,
                            options: entries,
                            two_dimensional: false,
                            rows: None,
                            columns: None,
                            spacing: None,
                        }],
                    },
                    window_open: true,
                    coords: None,
                    menu_2d_requested: false,
                });
            } else {
                snapshot.phase = RuntimeShellPhase::Text;
                snapshot.ui.text = Some(RuntimeTextSnapshot {
                    label: "visible-shell:text-frontend".to_string(),
                    source: RuntimeTextSource::AsmText,
                    asm_text: Some(entries.join("\n")),
                    body: None,
                    queued_text_events: 0,
                });
                snapshot.ui.text_window_open = true;
            }
        }
    }
    field_move_prompt_projection::project(runtime_shell, &mut snapshot)?;
    Ok(snapshot)
}

include!("bevy_shell/browser_text_view.rs");
