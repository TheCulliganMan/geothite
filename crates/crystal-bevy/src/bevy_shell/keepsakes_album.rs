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
    pub title: &'static str,
    pub caption: &'static str,
    flag: &'static str,
}

pub(super) const MEMORIES: &[Memory] = &[
    Memory {
        scene: 0,
        label: "MnWHomeIntroText",
        title: "BEFORE I LEFT",
        caption: "Mom called me down with news from the river.",
        flag: "EVENT_MN_HOME_INTRO",
    },
    Memory {
        scene: 13,
        label: "MnWHomeGearReceivedText",
        title: "THE LONG CORD",
        caption: "Long enough to reach the stove. Just.",
        flag: "EVENT_MN_HOME_INTRO",
    },
    Memory {
        scene: 1,
        label: "MnOverhaulTamarackIntroText",
        title: "FIRST IMPRESSIONS",
        caption: "Three sets of eyes. I held my breath.",
        flag: "EVENT_MN_STARTER_RECEIVED",
    },
    Memory {
        scene: 3,
        label: "MnNSEReedCaseText",
        title: "FRAGILE",
        caption: "He carried it all that way without a crack.",
        flag: "EVENT_MN_REED_FIRST_MET",
    },
    Memory {
        scene: 2,
        label: "MnWReadingsText",
        title: "HIGH AND DRY",
        caption: "A walk to a nest that used to take a boat.",
        flag: "EVENT_MN_R01_PARCEL_RECEIVED",
    },
    Memory {
        scene: 4,
        label: "MnMPDispatchReadText",
        title: "CARBON COPY",
        caption: "I traced the broken ring until the paper tore.",
        flag: "EVENT_MN_DISPATCH_NOTE",
    },
    Memory {
        scene: 5,
        label: "MnSPCourierSeenText",
        title: "LAST FREIGHT",
        caption: "The train was ready. The pump stayed put.",
        flag: "EVENT_MN_COURIER_DEFEATED",
    },
    Memory {
        scene: 6,
        label: "MnArcSCStandText",
        title: "ONE LIGHT",
        caption: "On the platform I could pick out her lamp.",
        flag: "EVENT_MN_REED_WORKER_RELEASED",
    },
    Memory {
        scene: 7,
        label: "MN_BRAINERD_RANGERText",
        title: "LOW TIDE",
        caption: "A good boat. We could use a little more lake.",
        flag: "EVENT_MN_BRAINERD_REPORT",
    },
    Memory {
        scene: 8,
        label: "MnNDrillPowerDoneText",
        title: "AFTER THE NOISE",
        caption: "First I heard the water. Then I heard Finn.",
        flag: "EVENT_MN_DRILL_STOPPED",
    },
    Memory {
        scene: 14,
        label: "MnArcHarborIntakeText",
        title: "THE HARBOR LIGHT",
        caption: "We could see the beam through our wet sleeves.",
        flag: "EVENT_MN_LIGHTHOUSE_SIGNAL",
    },
    Memory {
        scene: 9,
        label: "MnArcIntakeSeenText",
        title: "UNDER THE GRATE",
        caption: "In the dark, two knocks rang up the ladder.",
        flag: "EVENT_MN_SURVEY_RESTORED",
    },
    Memory {
        scene: 10,
        label: "MnArcIntakeEscapeText",
        title: "OPEN WATER",
        caption: "For once we let the meter run out of paper.",
        flag: "EVENT_MN_SURVEY_RESTORED",
    },
    Memory {
        scene: 12,
        label: "MnElyRecordText",
        title: "IN THE BOOK",
        caption: "I went back to look. All our names are there.",
        flag: "EVENT_MN_LEAGUE_CHAMPION",
    },
    Memory {
        scene: 11,
        label: "MnWinonaChampionSupperText",
        title: "ROOM FOR ONE MORE",
        caption: "The good bowls. Even for the one under the table.",
        flag: "EVENT_MN_WINONA_CHAMPION_SUPPER",
    },
];

const FAIR_PHOTOS: &[Memory] = &[
    Memory {
        scene: 15,
        label: "MnFairPrizeGotText",
        title: "THE MIDWAY",
        caption: "Three stamps and a thumb full of ink.",
        flag: "EVENT_MN_FAIR_PRIZE_CLAIMED",
    },
    Memory {
        scene: 16,
        label: "MnFairFolkPerformerText",
        title: "TWO TAPS",
        caption: "She counted us in with two taps of her bow.",
        flag: "EVENT_MN_FAIR_FIDDLE",
    },
    Memory {
        scene: 17,
        label: "MnGrandSkyText",
        title: "THE LAST NOTE",
        caption: "The east gate sang it all the way back.",
        flag: "EVENT_MN_FAIR_ENCORE",
    },
];

const AFTERGLOW: &[Memory] = &[
    Memory {
        scene: 18,
        label: "MnGlowRoastText",
        title: "BUTTER THIEF",
        caption: "The paw prints ran all the way to the benches.",
        flag: "EVENT_MN_FAIR_ROAST",
    },
    Memory {
        scene: 19,
        label: "MnGlowHerdText",
        title: "TIED FOR FIRST",
        caption: "Two winners. One very wet knot.",
        flag: "EVENT_MN_FAIR_HERD",
    },
    Memory {
        scene: 20,
        label: "MnGlowSkyText",
        title: "ABOVE THE FAIR",
        caption: "The whole city fit in the curve of the wheel.",
        flag: "EVENT_MN_FAIR_SKY",
    },
    Memory {
        scene: 21,
        label: "MnGlowPhotoText",
        title: "TEN SECONDS",
        caption: "The only picture with all of us in it.",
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
    collection(s).count()
}

pub(super) fn unlocked(s: &RuntimeShellSnapshot) -> Vec<&'static Memory> {
    collection(s)
        .filter(|m| s.progression.active_event_flags.contains(m.flag))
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
    // three pages. Cut to the lake illustration on the wide turn.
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
