//! An illustration can be shown in its original dialogue and reopened later.
//! The album derives the unlocks from ordinary story events, including old saves.
use super::{
    BevyRuntimeShell, RenderedTilesetArt, SceneDialogMarker, TILE_SIZE, field_window_center,
    keepsakes_enabled, keepsakes_illustrations,
};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, Vec2, default};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_runtime::RuntimeShellSnapshot;

pub(super) struct Memory {
    pub scene: usize,
    pub label: &'static str,
    flag: &'static str,
}

impl Memory {
    pub(super) fn caption(&self) -> [&'static str; 3] {
        if self.scene == 22 {
            return ["THE SHOW RING", "A MOMENT ON THE PODIUM", "MINNESOTA STATE FAIR"];
        }
        // Illustration IDs stay fixed even when the unlock order changes.
        const CAPTIONS: [[&str; 3]; 22] = include!(concat!(env!("OUT_DIR"), "/field_memories.rs"));
        CAPTIONS[self.scene]
    }
}

pub(super) const MEMORIES: &[Memory] = &[
    Memory {
        scene: 0,
        label: "MnWHomeIntroText",
        flag: "EVENT_MN_HOME_INTRO",
    },
    Memory {
        scene: 13,
        label: "MnWHomeGearReceivedText",
        flag: "EVENT_MN_HOME_INTRO",
    },
    Memory {
        scene: 1,
        label: "MnOverhaulTamarackIntroText",
        flag: "EVENT_MN_STARTER_RECEIVED",
    },
    Memory {
        scene: 3,
        label: "MnNSEReedCaseText",
        flag: "EVENT_MN_REED_FIRST_MET",
    },
    Memory {
        scene: 2,
        label: "MnWReadingsText",
        flag: "EVENT_MN_R01_PARCEL_RECEIVED",
    },
    Memory {
        scene: 4,
        label: "MnMPDispatchReadText",
        flag: "EVENT_MN_DISPATCH_NOTE",
    },
    Memory {
        scene: 5,
        label: "MnSPCourierSeenText",
        flag: "EVENT_MN_COURIER_DEFEATED",
    },
    Memory {
        scene: 6,
        label: "MnArcSCStandText",
        flag: "EVENT_MN_REED_WORKER_RELEASED",
    },
    Memory {
        scene: 7,
        label: "MN_BRAINERD_RANGERText",
        flag: "EVENT_MN_BRAINERD_REPORT",
    },
    Memory {
        scene: 8,
        label: "MnNDrillPowerDoneText",
        flag: "EVENT_MN_DRILL_STOPPED",
    },
    Memory {
        scene: 14,
        label: "MnArcHarborIntakeText",
        flag: "EVENT_MN_LIGHTHOUSE_SIGNAL",
    },
    Memory {
        scene: 9,
        label: "MnArcIntakeSeenText",
        flag: "EVENT_MN_SURVEY_RESTORED",
    },
    Memory {
        scene: 10,
        label: "MnArcIntakeEscapeText",
        flag: "EVENT_MN_SURVEY_RESTORED",
    },
    Memory {
        scene: 12,
        label: "MnElyRecordText",
        flag: "EVENT_MN_LEAGUE_CHAMPION",
    },
    Memory {
        scene: 11,
        label: "MnWinonaChampionSupperText",
        flag: "EVENT_MN_WINONA_CHAMPION_SUPPER",
    },
];

const FAIR_PHOTOS: &[Memory] = &[
    Memory {
        scene: 15,
        label: "MnFairPrizeGotText",
        flag: "EVENT_MN_FAIR_PRIZE_CLAIMED",
    },
    Memory {
        scene: 16,
        label: "MnFairFolkPerformerText",
        flag: "EVENT_MN_FAIR_FIDDLE",
    },
    Memory {
        scene: 17,
        label: "MnGrandSkyText",
        flag: "EVENT_MN_FAIR_ENCORE",
    },
];

const AFTERGLOW: &[Memory] = &[
    Memory {
        scene: 18,
        label: "MnGlowRoastText",
        flag: "EVENT_MN_FAIR_ROAST",
    },
    Memory {
        scene: 19,
        label: "MnGlowHerdText",
        flag: "EVENT_MN_FAIR_HERD",
    },
    Memory {
        scene: 20,
        label: "MnGlowSkyText",
        flag: "EVENT_MN_FAIR_SKY",
    },
    Memory {
        scene: 21,
        label: "MnGlowPhotoText",
        flag: "EVENT_MN_FAIR_FAMILY",
    },
];

// The prize flag predates the photographs. Show returning fairgoers their
// print on upgrade without changing the album in the previous edition.
fn collection(s: &RuntimeShellSnapshot) -> impl Iterator<Item = &'static Memory> {
    let fair = super::northstar_journal::has_grandstand(&s.boot.modpack_id);
    let games = super::afterglow::enabled(&s.boot.modpack_id);
    MEMORIES
        .iter()
        .chain(if fair { FAIR_PHOTOS } else { &[] })
        .chain(if games { AFTERGLOW } else { &[] })
}

pub(super) fn total(s: &RuntimeShellSnapshot) -> usize {
    collection(s).count() + usize::from(s.progression.fair_print.is_some())
}

pub(super) fn unlocked(s: &RuntimeShellSnapshot) -> Vec<&'static Memory> {
    static SHOW: Memory = Memory { scene: 22, flag: "", label: "" };
    collection(s)
        .filter(|m| s.progression.active_event_flags.contains(m.flag))
        .chain(s.progression.fair_print.as_ref().map(|_| &SHOW))
        .collect()
}

pub(super) fn visible_scene(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Option<usize> {
    if !snapshot.ui.text_window_open
        || shell.field_notice.is_some()
        || shell.pc_notice.is_some()
        || shell.pokegear_menu_open
        || snapshot.battle.is_some()
        || !keepsakes_enabled(snapshot)
    {
        return None;
    }
    let label = snapshot.ui.text.as_ref()?.label.as_str();
    // Kettlurk ends its swim on the right, behind the keepsake panel on
    // wide screens. Give the live exit and Ivy's encouragement the first
    // three pages. Cut to the lake when the current catches Kettlurk.
    if label == "MnArcIntakeEscapeText"
        && shell
            .field_text_reveal
            .as_ref()
            .is_none_or(|page| page.page_index < 3)
    {
        return None;
    }
    if label == "MnGrandBowText" {
        return Some(16);
    }
    collection(snapshot)
        .find(|m| m.label == label)
        .map(|m| m.scene)
}

// Only a single sprite is respawned on the dialog fast path. The immutable
// images are cached per scene and follow the dialogue's normal teardown.
pub(super) fn spawn(
    commands: &mut Commands,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    scene: usize,
) {
    let handle = art.keepsakes_pictures.entry(scene).or_insert_with(|| {
        let mut image = Image::new(
            Extent3d {
                width: 160,
                height: 96,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            keepsakes_illustrations::render(scene),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        images.add(image)
    });
    let (x, y) = field_window_center(0., 0., 20., 12.);
    commands.spawn((
        Sprite {
            image: handle.clone(),
            custom_size: Some(Vec2::new(20. * TILE_SIZE, 12. * TILE_SIZE)),
            ..default()
        },
        Transform::from_xyz(x, y, 3.9),
        SceneDialogMarker,
        super::northstar_cast::Illustration::Memory(scene),
    ));
}
