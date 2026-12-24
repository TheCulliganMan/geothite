//! Carry the cave release's checkpoints into the Northstar journey update.

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, lakelight, northstar_friend};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::systems::field_moves::CANOE_ACTIVE_MEMORY;
use crystal_core::world::movement::MovementMode;
use serde::Deserialize;

use super::{Compatibility, CompatibleSaveSource, cave_audit_save_migration};

const MARKER: &str = "+northstar-journey-v1";
const HOSTED_SUFFIX: &str = "+realtime-clock+player-customization";
const PARENT_ARCHIVES: [&str; 2] = [
    "5ddba99d75368ed4b2cfe970dfd73d1b18e4d58a419115965c142dfd7c846576",
    "014e413569ffb87b7a9a9b2c52051c2adb422bdf19c14d814e98b3ba05c02ef4",
];
const PARENT_CONTENT: [&str; 2] = [
    "0a9574093857797f220a91472c3a4f9360ca0c4ad903bcc57399cb04498f4ce9",
    "48187684e38ba6a6d1aa4b76c64208dc2f5202b6b3863087f39ddde82dbc2d09",
];
const JOURNEY_ARCHIVES: [&str; 2] = [
    "e001cf23e5c0dd965d0f4402db5fb85ea4e9287e14f1d8ae1a13ff904383d208",
    "a9b412c53535df70efdc202c1364da5d473a185f25974397fb6969891e39fbb5",
];
const JOURNEY_CONTENT: [&str; 2] = [
    "ece1160fb7a1c206314651ad854bbd3d73d07ef4de93c61778bd7ed244880735",
    "b8d59fe389c497d9de1b72739eddb96a6cb96cec686ccb1776b90298c33094b2",
];

const FIELDWORK_ARCHIVES: [&str; 2] = [
    "77345f29e3a9293c4c8671e219023229c849393d3c4b93ea314876888e5179ac",
    "839aaa963822c3ebd173991a2540af783014b35a3be6c0c1302b7d58024e4f8d",
];
const FIELDWORK_CONTENT: [&str; 2] = [
    "e51608298ab831e2341dffc0a927f038acacb1d4ae8e668edc7ef4fb5ee10d26",
    "00ee87aede5f0e4545ce9a55f9e3b347a12333104e275b105f2913a28ffcd6be",
];

const ECHOES_ARCHIVES: [&str; 2] = [
    "9c9c9937d903401ee02aab1ae9bea497569d6a1460ae244ca0d84bd60fe4baa2",
    "8ab5c02b4e3ffcad244ac3d92f4ad5431f7a7939b5567543b568cff6b56ab070",
];
const DIALOGUE_ARCHIVES: [&str; 2] = [
    "5607414b11b5760a89d94e2ae12e7c0321774c546a71ba97dcb39ca81190fcf5",
    "3076349306393034bafdc39bf1637f04afe7abf4a1952e29576684172b178686",
];
const VISITS: &str = "+northstar-dialogue-v2";
const RIVERFRONT: &str = "+northstar-winona-riverfront-v1";
const HARBOR: &str = "+northstar-harbor-v1";
const ICE_OUT: &str = "+northstar-ice-out-v1";
const ROUTE_ONE: &str = "+northstar-route-one-v1";
const EARLY_ROUTES: &str = "+northstar-early-routes-v1";
const FRIEND: &str = "+northstar-friend-v1";
const FIRST_LIGHT: &str = "+northstar-first-light-v1";
const FIELD_NOTES: &str = "+northstar-field-notes-v1";
const VOICES: &str = "+northstar-voices-v1";
const CURTAIN: &str = "+northstar-curtain-v1";
const LIFELINE: &str = "+northstar-lifeline-v1";
const HALLS: &str = "+northstar-halls-v1";
const OVERTURE: &str = "+northstar-overture-v1";
const ENCORE: &str = "+northstar-encore-v1";
const CRESCENDO: &str = "+northstar-crescendo-v1";
const FINALE: &str = "+northstar-finale-v1";
const CADENCE: &str = "+northstar-cadence-v1";
const DAYBREAK: &str = "+northstar-daybreak-v1";
const CURRENT: &str = "+northstar-current-v1";
const BEACON_V1: &str = "+northstar-beacon-v1";
const BEACON_V2: &str = "+northstar-beacon-v2";
const BEACON_V3: &str = "+northstar-beacon-v3";
const BEACON_V4: &str = "+northstar-beacon-v4";
const BEACON_V5: &str = "+northstar-beacon-v5";
const BEACON_V6: &str = "+northstar-beacon-v6";
const POLISH: &str = "+northstar-polish-v1";
const LAKECOUNTRY_V1: &str = "+lakecountry-moves-v1";
const LAKECOUNTRY: &str = "+lakecountry-moves-v2";
const TRAILS: &str = "+northstar-trails-v1";
const VOUCHER: &str = "+northstar-voucher-v1";
const MILLE_LACS_BASIN: &str = "+northstar-mille-lacs-basin-v1";
const SHORES: &str = "+northstar-shores-v1";
const HEADWATERS: &str = "+northstar-headwaters-v1";
const BEACON_V7: &str = "+northstar-beacon-v7";
const NIGHTFALL: &str = "+northstar-nightfall-v1";
const LAKELIGHT: &str = "+northstar-lakelight-v1";
// Wilds and the earlier Mothlight edition share a manifest but differ on disk.
const WILDS_ARCHIVES: [&str; 2] = [
    "6f139f064f0190fd22806968cb7da3416ba95a27aac9718e998f6c95b202cabb",
    "09236466a7e9920c689b4d120f98560ecfe5e5089db3e00330311c27e429e20c",
];
const WILDS_CONTENT: [&str; 2] = [
    "2ae10109b934dde995501bce66548e1f3ea9ebebbf19532af2e9701b1c1946de",
    "a4ddb25252ca98d6e191204d442dc7e7dbe824530cfce6b126db58d9edf438f3",
];
const MOTHLIGHT_ARCHIVES: [&str; 2] = [
    "0d6d73738608c14be00264806594e2d64e7cf3c837d2f4e07cf30b7fbf213c10",
    "1455897ca1ad05515c34b41a04b7d5359433c2e58415ac3bdbc2d559bc95e86a",
];
const ENCOUNTERS: &str = "+northstar-encounters-v1";
const KEEPSAKES_ARCHIVES: [&str; 2] = [
    "f4b3bbc3b451154a7361fe32f3829b6025ae9d91541385c8fdbce4b34041c583",
    "7b236778d5c0a09d944e176475e6fbc6f5cd32564275bc52c091cb1edf903e72",
];
const GRANDSTAND: &str = "+northstar-grandstand-v1";
const GRANDSTAND_ARCHIVES: [&str; 2] = [
    "f4359a43c6caa38def7234dff377e7600daeee562c059e3e7e9e0fe4a1020106",
    "ff8113feb40636895e8f65aac8e971ae2e24223578be065fd02992cf8c17df54",
];

pub(super) const DRILL_ROOM: &str = "MnIronDrillCore";
pub(super) const BATTLES: &str = "+northstar-battles-v1";
const BATTLES_ARCHIVES: [&str; 2] = [
    "a50767eeb18431883f2dbd2fea20c764df57578c115c3021c107d7ba7f228029",
    "792546e9d19cca983bd7f99ccde6bfebd0810301905823f7cf51cd6466bd7a3f",
];
const GYMS: &str = "+northstar-gyms-v1";
const MASTERS_ARCHIVES: [&str; 2] = [
    "d0918fad221dc84e837240db4854694da3397544e7865585f8bfd7ed9b4a8820",
    "0ef61fc884fc9227d775fc989f87fc17fe10591a9bb35f7394239eee0b2e3e7a",
];
const PUZZLE_GYMS: &str = "+northstar-puzzle-gyms-v1";
const TREASURES: &str = "+northstar-treasures-v1";
const ROLL_CALL: &str = "+northstar-roll-call-v1";
const GYMS_ARCHIVES: [&str; 2] = [
    "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
    "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema_version: u8,
    sources: [CompatibleSaveSource; 2],
    inherited: serde_json::Value,
}

pub(super) fn parse(bytes: &[u8], target: &str) -> Result<Compatibility> {
    let release: Release = serde_json::from_slice(bytes)?;
    let target_base = target.strip_suffix(HOSTED_SUFFIX).unwrap_or(target);
    let (marker, parent_marker, archives, content) = match release.schema_version {
        13 => (
            MARKER,
            "+northstar-cave-audit-v5",
            PARENT_ARCHIVES,
            PARENT_CONTENT,
        ),
        14 => (
            "+northstar-fieldwork-v1",
            MARKER,
            JOURNEY_ARCHIVES,
            JOURNEY_CONTENT,
        ),
        15 => (
            "+northstar-echoes-v1",
            "+northstar-fieldwork-v1",
            FIELDWORK_ARCHIVES,
            FIELDWORK_CONTENT,
        ),
        16 => (
            "+northstar-keepsakes-v1",
            "+northstar-echoes-v1",
            ECHOES_ARCHIVES,
            [
                "6d235dbd23751e53d9c5a13ab735c6f81ec8c468562deef252720c16a3054124",
                "1bad749a3e18cb57c225998e168fe8276da199d3009e306a96fc468d50ec490d",
            ],
        ),
        17 => (
            if target_base.ends_with(BATTLES) {
                BATTLES
            } else if target_base.ends_with("+northstar-mothlight-v1") {
                "+northstar-mothlight-v1"
            } else if target_base.ends_with("+northstar-trainers-v1") {
                "+northstar-trainers-v1"
            } else if target_base.ends_with("+northstar-dialogue-v1") {
                "+northstar-dialogue-v1"
            } else {
                GRANDSTAND
            },
            "+northstar-keepsakes-v1",
            KEEPSAKES_ARCHIVES,
            [
                "c692079fe22b516afe71424914b11eaf518ccb6ed6107d2902d64cf7dd494640",
                "9fd25d570876ab444f53ec3f7f891309cb6e87fc211dec1cd66711b249c77c2c",
            ],
        ),
        18 if target_base.ends_with(ROUTE_ONE) => (
            ROUTE_ONE,
            "+northstar-mothlight-v1",
            WILDS_ARCHIVES,
            WILDS_CONTENT,
        ),
        18 if is_wilds_audio_release(target_base) => (
            if target_base.ends_with(ICE_OUT) {
                ICE_OUT
            } else {
                HARBOR
            },
            "+northstar-mothlight-v1",
            WILDS_ARCHIVES,
            WILDS_CONTENT,
        ),
        18 if target_base.ends_with(RIVERFRONT) => (
            RIVERFRONT,
            "+northstar-mothlight-v1",
            MOTHLIGHT_ARCHIVES,
            [
                "c7be7ae099f30f22432e18fb8936ee2afa0be79f5187432eaaeef4029622846e",
                "ccd441d5cd13f4f9bcc2d15551cd1359fbabcd773143f81fa1d3ec571e6bc6d7",
            ],
        ),
        18 if target_base.ends_with(VISITS) || target_base.ends_with(ENCOUNTERS) => (
            if target_base.ends_with(ENCOUNTERS) {
                ENCOUNTERS
            } else {
                VISITS
            },
            "+northstar-dialogue-v1",
            DIALOGUE_ARCHIVES,
            [
                "e4d892529e2f87ffd24c44f75b0d9198731db278ae42b8286fb65da5373e51c0",
                "6a0df51a9360e8c78ad8a217ab0abd8d67799475bc41f92d1d0b0bec621c5a47",
            ],
        ),
        18 if target_base.ends_with("+northstar-afterglow-v1") => (
            "+northstar-afterglow-v1",
            GRANDSTAND,
            GRANDSTAND_ARCHIVES,
            [
                "f0a5337b5f5e8b35c8e1976768c5425f8a6b6dda317c6f36f0bc9f63adeeceb9",
                "c281958bba88d22212069d43ca1584e0df0e28d1c0d74133a3004942ddd7075f",
            ],
        ),
        18 => (
            if target_base.ends_with(ROLL_CALL) {
                ROLL_CALL
            } else {
                GYMS
            },
            BATTLES,
            BATTLES_ARCHIVES,
            [
                "f3eb661281f187fffb26d587a71235029fe47e0d9cc18bbbbd851c9a3733408b",
                "dc4155ac03c6a2cb02fedef2e5de900d1a201e0c823dcda05113b5c5dab3e025",
            ],
        ),
        19 if target_base.ends_with(EARLY_ROUTES) => (
            EARLY_ROUTES,
            ROUTE_ONE,
            northstar_friend::ROUTE_ONE.map(|p| p.0),
            northstar_friend::ROUTE_ONE.map(|p| p.1),
        ),
        19 if target_base.ends_with(FRIEND) => (
            FRIEND,
            ICE_OUT,
            northstar_friend::ICE_OUT.map(|pair| pair.0),
            northstar_friend::ICE_OUT.map(|pair| pair.1),
        ),
        19 if target_base.ends_with(LAKELIGHT) => (
            LAKELIGHT,
            HARBOR,
            lakelight::HARBOR.map(|pair| pair.0),
            lakelight::HARBOR.map(|pair| pair.1),
        ),
        19 => (
            if target_base.ends_with(TREASURES) {
                TREASURES
            } else if target_base.ends_with("+northstar-boundary-v1") {
                "+northstar-boundary-v1"
            } else if target_base.ends_with("+northstar-reed-v1") {
                "+northstar-reed-v1"
            } else if target_base.ends_with("+northstar-intake-v1") {
                "+northstar-intake-v1"
            } else if target_base.ends_with("+northstar-ely-lodge-v1") {
                "+northstar-ely-lodge-v1"
            } else if target_base.ends_with("+northstar-masters-v1") {
                "+northstar-masters-v1"
            } else {
                "+northstar-cast-v1"
            },
            GYMS,
            GYMS_ARCHIVES,
            [
                "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
                "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
            ],
        ),
        20 if target_base.ends_with(FIRST_LIGHT) => {
            let pair = if release.sources[0].modpack_hash == northstar_friend::FRIEND_V02[0].0 {
                northstar_friend::FRIEND_V02
            } else {
                northstar_friend::FRIEND
            };
            (FIRST_LIGHT, FRIEND, pair.map(|p| p.0), pair.map(|p| p.1))
        }
        20 if target_base.ends_with(PUZZLE_GYMS) => (
            PUZZLE_GYMS,
            "+northstar-masters-v1",
            MASTERS_ARCHIVES,
            [
                "8d0d8c82ae9c650929ba8c2600964efa83719c38d26215a67bc332f53395f848",
                "03c7709a4f7a195b83eb828da566a2b319aa7b4c6a40edf4a46834dec1385368",
            ],
        ),
        41 => (
            MILLE_LACS_BASIN,
            SHORES,
            [
                "5c58497628cb82855a57bfa0b4003b95b102e864a32cb6d7290b8b129f0e95cd",
                "c8b25ff92c9a7951c4d7f81deeb2d0a310dc2b997781b17bd09cd5646080dac0",
            ],
            [
                "e8ff000c6027871d300343752d7016b10a98a0fce1e0a01079364e1c6562d8dd",
                "e2615e4cb2c9645031129f28627afe0b1ea2a4d501b29f696797e854e5af7f6a",
            ],
        ),
        40 => (
            SHORES,
            HEADWATERS,
            northstar_friend::HEADWATERS_PAIR.map(|p| p.0),
            northstar_friend::HEADWATERS_PAIR.map(|p| p.1),
        ),
        39 => (
            HEADWATERS,
            VOUCHER,
            northstar_friend::VOUCHER_PAIR.map(|p| p.0),
            northstar_friend::VOUCHER_PAIR.map(|p| p.1),
        ),
        38 => (
            VOUCHER,
            TRAILS,
            northstar_friend::TRAILS_PAIR.map(|p| p.0),
            northstar_friend::TRAILS_PAIR.map(|p| p.1),
        ),
        37 => (
            TRAILS,
            LAKECOUNTRY,
            northstar_friend::LAKECOUNTRY_V2_PAIR.map(|p| p.0),
            northstar_friend::LAKECOUNTRY_V2_PAIR.map(|p| p.1),
        ),
        36 => (
            if target_base.ends_with(LAKECOUNTRY_V1) {
                LAKECOUNTRY_V1
            } else {
                LAKECOUNTRY
            },
            POLISH,
            northstar_friend::POLISH_PAIR.map(|p| p.0),
            northstar_friend::POLISH_PAIR.map(|p| p.1),
        ),
        35 => (
            POLISH,
            BEACON_V7,
            northstar_friend::BEACON_V7_PAIR.map(|p| p.0),
            northstar_friend::BEACON_V7_PAIR.map(|p| p.1),
        ),
        34 => {
            let (_, marker) = split_beacon(target_base).context("unknown Beacon release")?;
            (
                marker,
                CURRENT,
                northstar_friend::CURRENT_PAIR.map(|p| p.0),
                northstar_friend::CURRENT_PAIR.map(|p| p.1),
            )
        }
        33 if target_base.ends_with(CURRENT) => (
            CURRENT,
            DAYBREAK,
            northstar_friend::DAYBREAK.map(|p| p.0),
            northstar_friend::DAYBREAK.map(|p| p.1),
        ),
        32 if target_base.ends_with(DAYBREAK) => (
            DAYBREAK,
            CADENCE,
            northstar_friend::CADENCE.map(|p| p.0),
            northstar_friend::CADENCE.map(|p| p.1),
        ),
        31 if target_base.ends_with(CADENCE) => (
            CADENCE,
            FINALE,
            northstar_friend::FINALE.map(|p| p.0),
            northstar_friend::FINALE.map(|p| p.1),
        ),
        30 if target_base.ends_with(FINALE) => (
            FINALE,
            CRESCENDO,
            northstar_friend::CRESCENDO.map(|p| p.0),
            northstar_friend::CRESCENDO.map(|p| p.1),
        ),
        29 if target_base.ends_with(CRESCENDO) => (
            CRESCENDO,
            ENCORE,
            northstar_friend::ENCORE.map(|p| p.0),
            northstar_friend::ENCORE.map(|p| p.1),
        ),
        28 if target_base.ends_with(ENCORE) => (
            ENCORE,
            OVERTURE,
            northstar_friend::OVERTURE.map(|p| p.0),
            northstar_friend::OVERTURE.map(|p| p.1),
        ),
        27 if target_base.ends_with(OVERTURE) => (
            OVERTURE,
            HALLS,
            northstar_friend::HALLS.map(|p| p.0),
            northstar_friend::HALLS.map(|p| p.1),
        ),
        26 if target_base.ends_with(HALLS) => (
            HALLS,
            LIFELINE,
            northstar_friend::LIFELINE.map(|p| p.0),
            northstar_friend::LIFELINE.map(|p| p.1),
        ),
        25 if target_base.ends_with(LIFELINE) || target_base.ends_with(HALLS) => (
            if target_base.ends_with(HALLS) {
                HALLS
            } else {
                LIFELINE
            },
            CURTAIN,
            northstar_friend::CURTAIN.map(|p| p.0),
            northstar_friend::CURTAIN.map(|p| p.1),
        ),
        24 if target_base.ends_with(CURTAIN) => (
            CURTAIN,
            NIGHTFALL,
            northstar_friend::NIGHTFALL.map(|p| p.0),
            northstar_friend::NIGHTFALL.map(|p| p.1),
        ),
        23 if target_base.ends_with(NIGHTFALL) => (
            NIGHTFALL,
            VOICES,
            northstar_friend::VOICES.map(|p| p.0),
            northstar_friend::VOICES.map(|p| p.1),
        ),
        22 if target_base.ends_with(VOICES) => (
            VOICES,
            FIELD_NOTES,
            northstar_friend::FIELD_NOTES.map(|p| p.0),
            northstar_friend::FIELD_NOTES.map(|p| p.1),
        ),
        21 if target_base.ends_with(FIELD_NOTES) => (
            FIELD_NOTES,
            FIRST_LIGHT,
            northstar_friend::FIRST_LIGHT.map(|p| p.0),
            northstar_friend::FIRST_LIGHT.map(|p| p.1),
        ),
        21 if target_base.ends_with(LAKELIGHT) => (
            LAKELIGHT,
            PUZZLE_GYMS,
            lakelight::PUZZLE_GYMS.map(|pair| pair.0),
            lakelight::PUZZLE_GYMS.map(|pair| pair.1),
        ),
        _ => anyhow::bail!("unsupported Northstar journey save policy"),
    };
    let parent = target_base
        .strip_suffix(marker)
        .context("invalid journey target")?;
    let [raw, hosted] = &release.sources;
    ensure!(
        parent.ends_with(parent_marker)
            && raw.modpack_id == parent
            && hosted.modpack_id.strip_prefix(parent) == Some(HOSTED_SUFFIX)
            && release.sources.iter().enumerate().all(|(index, source)| {
                source.modpack_hash == archives[index] && source.content_hash == content[index]
            }),
        "unexpected Northstar journey save parent"
    );
    let inherited_target = if target_base == target {
        &raw.modpack_id
    } else {
        &hosted.modpack_id
    };
    ensure!(
        release.inherited["schema_version"] == release.schema_version - 1,
        "unexpected inherited save policy"
    );
    let inherited = serde_json::to_vec(&release.inherited)?;
    let mut policy = if release.schema_version >= 14 {
        parse(&inherited, inherited_target)?
    } else {
        cave_audit_save_migration::parse(&inherited, inherited_target)?
    };
    policy.unchanged_checkpoint_parents.extend(
        release
            .sources
            .iter()
            .map(|source| source.modpack_id.clone()),
    );
    let mut sources = release.sources;
    // Prefer the matching edition when both save slots exist.
    if matches!(
        marker,
        HARBOR
            | ICE_OUT
            | ROUTE_ONE
            | EARLY_ROUTES
            | FRIEND
            | FIRST_LIGHT
            | FIELD_NOTES
            | VOICES
            | NIGHTFALL
            | CURTAIN
            | LIFELINE
            | HALLS
            | OVERTURE
            | ENCORE
            | CRESCENDO
            | FINALE
            | CADENCE
            | DAYBREAK
            | CURRENT
            | BEACON_V1
            | BEACON_V2
            | BEACON_V3
            | BEACON_V4
            | BEACON_V5
            | BEACON_V6
            | BEACON_V7
            | POLISH
            | LAKECOUNTRY_V1
            | LAKECOUNTRY
            | TRAILS
            | VOUCHER
            | HEADWATERS
            | SHORES
            | MILLE_LACS_BASIN
            | LAKELIGHT
    ) && target_base != target
    {
        sources.reverse();
    }
    policy.sources.splice(0..0, sources);
    Ok(policy)
}

fn is_wilds_audio_release(target_base: &str) -> bool {
    target_base.ends_with(HARBOR) || target_base.ends_with(ICE_OUT)
}

// Only checked, idle checkpoints reach here. A later release with the same
// layouts must preserve the player's exact position and the room's live gates.
pub(super) fn reenter_changed_gyms(
    metadata: &Compatibility,
    target: &str,
    source: &str,
    state: &mut GameState,
) -> Result<()> {
    let added = |marker: &str| {
        let name = marker.trim_start_matches('+');
        target.split('+').any(|part| part == name) && !source.split('+').any(|part| part == name)
    };
    let halls = added(HALLS);
    if !halls && !added(PUZZLE_GYMS) {
        return Ok(());
    }
    let policy = metadata
        .gym_reentry
        .as_ref()
        .context("missing Gym arrivals")?;
    // Brainerd's old pools supported Surf and the canoe. Its new entrance
    // is dry, so dismount without touching the player's inventory.
    if halls
        && let OverworldMemory::Active { map_name, mode, .. } = &mut state.overworld
        && map_name == "MnBrainerdGym"
        && *mode == MovementMode::Surf
    {
        *mode = MovementMode::Normal;
        state.script_runtime.memory.remove(CANOE_ACTIVE_MEMORY);
    }
    policy.apply(state, None)
}

fn split_beacon(base: &str) -> Option<(&str, &'static str)> {
    for marker in [
        BEACON_V7, BEACON_V6, BEACON_V5, BEACON_V4, BEACON_V3, BEACON_V2, BEACON_V1,
    ] {
        if let Some(parent) = base.strip_suffix(marker) {
            return Some((parent, marker));
        }
    }
    None
}

fn lakecountry_base(base: &str) -> &str {
    let base = base.strip_suffix(MILLE_LACS_BASIN).unwrap_or(base);
    let base = base.strip_suffix(SHORES).unwrap_or(base);
    let base = base.strip_suffix(HEADWATERS).unwrap_or(base);
    let base = base.strip_suffix(VOUCHER).unwrap_or(base);
    base.strip_suffix(TRAILS).unwrap_or(base)
}

fn beacon_base(base: &str) -> &str {
    let base = lakecountry_base(base);
    let polish = base
        .strip_suffix(LAKECOUNTRY)
        .or_else(|| base.strip_suffix(LAKECOUNTRY_V1))
        .unwrap_or(base);
    polish.strip_suffix(POLISH).unwrap_or(polish)
}

// Both Lake Country editions build directly on Polish. Insert v1 just
// ahead of Polish, behind all more recent pairs.
pub(super) fn include_lakecountry_saves(policy: &mut Compatibility, target: &str) {
    let base = target.strip_suffix(HOSTED_SUFFIX).unwrap_or(target);
    let lake = lakecountry_base(base);
    if let Some(polish) = lake.strip_suffix(LAKECOUNTRY) {
        include_pair(
            policy,
            &format!("{polish}{LAKECOUNTRY_V1}"),
            northstar_friend::LAKECOUNTRY_V1_PAIR,
            base != target,
            2 * base[lake.len()..].matches('+').count(),
        );
    }
}

fn include_pair(
    policy: &mut Compatibility,
    base: &str,
    pair: [(&str, &str); 2],
    prefer_hosted: bool,
    position: usize,
) {
    let mut sources = [0, 1].map(|index| {
        let (archive, content) = pair[index];
        let edition = if index == 0 { "" } else { HOSTED_SUFFIX };
        CompatibleSaveSource {
            modpack_id: format!("{base}{edition}"),
            modpack_hash: archive.into(),
            content_hash: content.into(),
        }
    });
    if prefer_hosted {
        sources.reverse();
    }
    policy
        .unchanged_checkpoint_parents
        .extend(sources.iter().map(|source| source.modpack_id.clone()));
    policy.sources.splice(position..position, sources);
}

// All Beacon releases share Returning Current as their direct parent.
// Prepend only older releases so the most recent matching slot wins.
pub(super) fn include_beacon_saves(policy: &mut Compatibility, target: &str) {
    let base = target.strip_suffix(HOSTED_SUFFIX).unwrap_or(target);
    // Keep both editions of each direct ancestor ahead of older Beacon slots.
    let beacon = beacon_base(base);
    let insert = 2 * base[beacon.len()..].matches('+').count();
    let Some((current, marker)) = split_beacon(beacon) else {
        return;
    };
    for (version, pair) in [
        (BEACON_V1, northstar_friend::BEACON_V1_PAIR),
        (BEACON_V2, northstar_friend::BEACON_V2_PAIR),
        (BEACON_V3, northstar_friend::BEACON_V3_PAIR),
        (BEACON_V4, northstar_friend::BEACON_V4_PAIR),
        (BEACON_V5, northstar_friend::BEACON_V5_PAIR),
        (BEACON_V6, northstar_friend::BEACON_V6_PAIR),
    ] {
        if version == marker {
            break;
        }
        include_pair(
            policy,
            &format!("{current}{version}"),
            pair,
            base != target,
            insert,
        );
    }
}

// Ice Out and Harbor share Wilds as their immediate parent. Friend and its
// score update also accept Harbor Lakelight when the live lessons are present.
pub(super) fn include_lakelight_saves(
    policy: &mut Compatibility,
    target: &str,
    data: &GameDataSet,
) {
    let base = target.strip_suffix(HOSTED_SUFFIX).unwrap_or(target);
    let beacon = beacon_base(base);
    let current = split_beacon(beacon).map_or(beacon, |(parent, _)| parent);
    let daybreak = current.strip_suffix(CURRENT).unwrap_or(current);
    let cadence = daybreak.strip_suffix(DAYBREAK).unwrap_or(daybreak);
    let finale = cadence.strip_suffix(CADENCE).unwrap_or(cadence);
    let crescendo = finale.strip_suffix(FINALE).unwrap_or(finale);
    let encore = crescendo.strip_suffix(CRESCENDO).unwrap_or(crescendo);
    let overture = encore.strip_suffix(ENCORE).unwrap_or(encore);
    let halls = overture.strip_suffix(OVERTURE).unwrap_or(overture);
    let prior = halls.strip_suffix(HALLS).unwrap_or(halls);
    let curtain = prior.strip_suffix(LIFELINE).unwrap_or(prior);
    let nightfall = curtain.strip_suffix(CURTAIN).unwrap_or(curtain);
    let voices = nightfall.strip_suffix(NIGHTFALL).unwrap_or(nightfall);
    let notes = voices.strip_suffix(VOICES).unwrap_or(voices);
    let score = notes.strip_suffix(FIELD_NOTES).unwrap_or(notes);
    let friend = score.strip_suffix(FIRST_LIGHT).unwrap_or(score);
    let Some(wilds) = friend
        .strip_suffix(FRIEND)
        .and_then(|parent| parent.strip_suffix(ICE_OUT))
    else {
        return;
    };
    if !lakelight::LAKELIGHT_MOVES
        .iter()
        .enumerate()
        .all(|(index, name)| {
            data.moves
                .get(*name)
                .is_some_and(|m| usize::from(m.source_index) == 280 + index)
        })
    {
        return;
    }
    // Prefer the two editions of each closer ancestor over sibling Lakelight saves.
    let position = 2 * base[friend.len()..].matches('+').count();
    include_pair(
        policy,
        &format!("{wilds}{HARBOR}{LAKELIGHT}"),
        northstar_friend::LAKELIGHT,
        base != target,
        position,
    );
}

pub(super) fn is_audio_only_parent(target: &str, source: &CompatibleSaveSource) -> bool {
    let mut target_base = target.strip_suffix(HOSTED_SUFFIX).unwrap_or(target);
    let identity = (source.modpack_hash.as_str(), source.content_hash.as_str());
    // Beacon v6 revises only the trainer score. Older siblings changed maps
    // or scripts and must still pass the checkpoint migration.
    if target_base.ends_with(BEACON_V6) {
        return northstar_friend::BEACON_V5_PAIR.contains(&identity);
    }
    // Walk consecutive score updates back to the last gameplay change.
    for (marker, parents) in [
        (DAYBREAK, &northstar_friend::CADENCE),
        (CADENCE, &northstar_friend::FINALE),
        (FINALE, &northstar_friend::CRESCENDO),
        (CRESCENDO, &northstar_friend::ENCORE),
        (ENCORE, &northstar_friend::OVERTURE),
        (OVERTURE, &northstar_friend::HALLS),
        (CURTAIN, &northstar_friend::NIGHTFALL),
        (NIGHTFALL, &northstar_friend::VOICES),
    ] {
        if let Some(parent) = target_base.strip_suffix(marker) {
            if parents.contains(&identity) {
                return true;
            }
            target_base = parent;
        }
    }
    if target_base.ends_with(FIRST_LIGHT) {
        return northstar_friend::FRIEND.contains(&identity)
            || northstar_friend::FRIEND_V02.contains(&identity);
    }
    is_wilds_audio_release(target_base)
        && WILDS_ARCHIVES
            .into_iter()
            .zip(WILDS_CONTENT)
            .any(|(archive, content)| {
                source.modpack_hash == archive && source.content_hash == content
            })
}

pub(super) fn is_treasure_release(target: &str) -> bool {
    target
        .strip_suffix(HOSTED_SUFFIX)
        .unwrap_or(target)
        .ends_with(TREASURES)
}

pub(super) fn is_direct_parent(source: &CompatibleSaveSource) -> bool {
    PARENT_ARCHIVES.contains(&source.modpack_hash.as_str())
}

pub(super) fn already_has_drill_repair(source: &CompatibleSaveSource) -> bool {
    lakelight::HARBOR
        .iter()
        .chain(&lakelight::PUZZLE_GYMS)
        .chain(&northstar_friend::ICE_OUT)
        .chain(&northstar_friend::LAKELIGHT)
        .chain(&northstar_friend::FRIEND_V02)
        .chain(&northstar_friend::FIRST_LIGHT)
        .chain(&northstar_friend::FIELD_NOTES)
        .chain(&northstar_friend::VOICES)
        .chain(&northstar_friend::NIGHTFALL)
        .chain(&northstar_friend::CURTAIN)
        .chain(&northstar_friend::LIFELINE)
        .chain(&northstar_friend::HALLS)
        .chain(&northstar_friend::OVERTURE)
        .chain(&northstar_friend::ENCORE)
        .chain(&northstar_friend::CRESCENDO)
        .chain(&northstar_friend::FINALE)
        .chain(&northstar_friend::CADENCE)
        .chain(&northstar_friend::DAYBREAK)
        .chain(&northstar_friend::CURRENT_PAIR)
        .chain(&northstar_friend::BEACON_V1_PAIR)
        .chain(&northstar_friend::BEACON_V2_PAIR)
        .chain(&northstar_friend::BEACON_V3_PAIR)
        .chain(&northstar_friend::BEACON_V4_PAIR)
        .chain(&northstar_friend::BEACON_V5_PAIR)
        .chain(&northstar_friend::BEACON_V6_PAIR)
        .chain(&northstar_friend::BEACON_V7_PAIR)
        .chain(&northstar_friend::POLISH_PAIR)
        .chain(&northstar_friend::LAKECOUNTRY_V1_PAIR)
        .chain(&northstar_friend::LAKECOUNTRY_V2_PAIR)
        .chain(&northstar_friend::TRAILS_PAIR)
        .chain(&northstar_friend::VOUCHER_PAIR)
        .chain(&northstar_friend::HEADWATERS_PAIR)
        .chain(&northstar_friend::ROUTE_ONE)
        .any(|(hash, _)| source.modpack_hash == *hash)
        || WILDS_ARCHIVES.contains(&source.modpack_hash.as_str())
        || JOURNEY_ARCHIVES.contains(&source.modpack_hash.as_str())
        || FIELDWORK_ARCHIVES.contains(&source.modpack_hash.as_str())
        || ECHOES_ARCHIVES.contains(&source.modpack_hash.as_str())
        || KEEPSAKES_ARCHIVES.contains(&source.modpack_hash.as_str())
        || MOTHLIGHT_ARCHIVES.contains(&source.modpack_hash.as_str())
        || DIALOGUE_ARCHIVES.contains(&source.modpack_hash.as_str())
        || GRANDSTAND_ARCHIVES.contains(&source.modpack_hash.as_str())
        || BATTLES_ARCHIVES.contains(&source.modpack_hash.as_str())
        || GYMS_ARCHIVES.contains(&source.modpack_hash.as_str())
        || MASTERS_ARCHIVES.contains(&source.modpack_hash.as_str())
}

#[cfg(test)]
mod tests {
    use crystal_assets::northstar_friend;

    use super::{
        BEACON_V4, BEACON_V5, BEACON_V6, CADENCE, CRESCENDO, CURRENT, CompatibleSaveSource,
        DAYBREAK, ENCORE, FINALE, HALLS, HOSTED_SUFFIX, OVERTURE,
    };

    #[test]
    fn beacon_v6_only_preserves_script_state_for_exact_v5_archives() {
        for suffix in ["", HOSTED_SUFFIX] {
            let target = format!("{CURRENT}{BEACON_V6}{suffix}");
            for (marker, pairs) in [
                (BEACON_V4, northstar_friend::BEACON_V4_PAIR),
                (BEACON_V5, northstar_friend::BEACON_V5_PAIR),
            ] {
                for (archive, content) in pairs {
                    let mut source = CompatibleSaveSource {
                        modpack_id: format!("{CURRENT}{marker}{suffix}"),
                        modpack_hash: archive.into(),
                        content_hash: content.into(),
                    };
                    assert_eq!(
                        super::is_audio_only_parent(&target, &source),
                        marker == BEACON_V5
                    );
                    source.content_hash.clear();
                    assert!(!super::is_audio_only_parent(&target, &source));
                }
            }
        }
    }

    #[test]
    fn daybreak_accepts_only_exact_audio_ancestors_since_halls() {
        let target = format!("{HALLS}{OVERTURE}{ENCORE}{CRESCENDO}{FINALE}{CADENCE}{DAYBREAK}");
        for suffix in ["", HOSTED_SUFFIX] {
            let id = format!("{target}{suffix}");
            for (release, pairs, accepted) in [
                (CADENCE, northstar_friend::CADENCE, true),
                (FINALE, northstar_friend::FINALE, true),
                (CRESCENDO, northstar_friend::CRESCENDO, true),
                (ENCORE, northstar_friend::ENCORE, true),
                (OVERTURE, northstar_friend::OVERTURE, true),
                (HALLS, northstar_friend::HALLS, true),
                (super::LIFELINE, northstar_friend::LIFELINE, false),
            ] {
                for (archive, content) in pairs {
                    let mut source = CompatibleSaveSource {
                        modpack_id: release.into(),
                        modpack_hash: archive.into(),
                        content_hash: content.into(),
                    };
                    assert_eq!(
                        super::is_audio_only_parent(&id, &source),
                        accepted,
                        "{release}"
                    );
                    source.content_hash.clear();
                    assert!(!super::is_audio_only_parent(&id, &source));
                }
            }
        }
    }
}
