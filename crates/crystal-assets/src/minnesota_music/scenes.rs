//! Event cues for the Minnesota campaign. Scene clocks are measured in video frames.
use anyhow::{Result, ensure};
use crystal_audio::synth::{self, SynthContext};

use crate::{
    CompiledGamePack, MinnesotaTune, ModpackAudioManifest, minnesota_audio, minnesota_music,
};

/// First Page • Create a player.
pub const FIRST_PAGE: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_FIRST_PAGE",
    score: include_str!("first_page.score"),
    frames_per_tick: 10,
    lead_duty: 1,
    answer_duty: 2,
    wave: 0,
};

/// Then It Winked • Professor Tamarack.
pub const PROFESSOR: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_PROFESSOR",
    score: include_str!("professor.score"),
    frames_per_tick: 9,
    lead_duty: 2,
    answer_duty: 1,
    wave: 0,
};

/// Second Guess • Reed’s entrance.
pub const REED: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_REED",
    score: include_str!("reed.score"),
    frames_per_tick: 7,
    lead_duty: 1,
    answer_duty: 2,
    wave: 0,
};

/// Eyes Up • Trainer approach.
pub const EYES_UP: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_EYES_UP",
    score: include_str!("eyes_up.score"),
    frames_per_tick: 6,
    lead_duty: 1,
    answer_duty: 2,
    wave: 0,
};

/// Across the Tracks • Trainer challenge.
pub const CHALLENGE: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_CHALLENGE",
    score: include_str!("challenge.score"),
    frames_per_tick: 6,
    lead_duty: 2,
    answer_duty: 1,
    wave: 2,
};

/// Tight Line! • Approach for fishers, sailors and swimmers.
pub const TIGHT_LINE: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_TIGHT_LINE",
    score: include_str!("tight_line.score"),
    frames_per_tick: 6,
    lead_duty: 1,
    answer_duty: 2,
    wave: 2,
};

/// Whitecaps • Battle for fishers, sailors and swimmers.
pub const WHITECAPS: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_WHITECAPS",
    score: include_str!("whitecaps.score"),
    frames_per_tick: 6,
    lead_duty: 2,
    answer_duty: 1,
    wave: 2,
};

/// On Your Mark! • Approach for campers, bird keepers and bug catchers.
pub const ON_YOUR_MARK: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_ON_YOUR_MARK",
    score: include_str!("on_your_mark.score"),
    frames_per_tick: 7,
    lead_duty: 1,
    answer_duty: 2,
    wave: 0,
};

/// Jackrabbit • Battle for campers, bird keepers and bug catchers.
pub const JACKRABBIT: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_JACKRABBIT",
    score: include_str!("jackrabbit.score"),
    frames_per_tick: 4,
    lead_duty: 1,
    answer_duty: 2,
    wave: 2,
};

/// Loose Rock! • Approach for hikers, boarders, skiers and black belts.
pub const LOOSE_ROCK: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_LOOSE_ROCK",
    score: include_str!("loose_rock.score"),
    frames_per_tick: 6,
    lead_duty: 2,
    answer_duty: 1,
    wave: 3,
};

/// Switchback • Battle for hikers, boarders, skiers and black belts.
pub const SWITCHBACK: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_SWITCHBACK",
    score: include_str!("switchback.score"),
    frames_per_tick: 5,
    lead_duty: 2,
    answer_duty: 1,
    wave: 3,
};

/// Overture's trainer scores in listening order.
pub const TRAINER_THEMES: [MinnesotaTune; 6] = [
    TIGHT_LINE,
    WHITECAPS,
    ON_YOUR_MARK,
    JACKRABBIT,
    LOOSE_ROCK,
    SWITCHBACK,
];

/// No Ground Given • Gym Leader battles and rematches.
pub const NO_GROUND_GIVEN: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_NO_GROUND_GIVEN",
    score: include_str!("no_ground_given.score"),
    frames_per_tick: 6,
    lead_duty: 2,
    answer_duty: 1,
    wave: 2,
};

/// The River Runs Both Ways • Legendary battle.
pub const LEGENDARY: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_LEGENDARY",
    score: include_str!("legendary.score"),
    frames_per_tick: 6,
    lead_duty: 2,
    answer_duty: 2,
    wave: 3,
};

/// Long Way Home • End credits.
pub const LONG_WAY_HOME: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_LONG_WAY_HOME",
    score: include_str!("long_way_home.score"),
    frames_per_tick: 11,
    lead_duty: 2,
    answer_duty: 1,
    wave: 0,
};

/// Right as Rain • Pokémon Center healing.
pub const HEAL: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_HEAL",
    score: include_str!("heal.score"),
    frames_per_tick: 9,
    lead_duty: 2,
    answer_duty: 1,
    wave: 0,
};

/// Josie's six photographs and her field test.
pub const FRIEND: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_FRIEND",
    score: include_str!("friend.score"),
    frames_per_tick: 8,
    lead_duty: 1,
    answer_duty: 2,
    wave: 0,
};

/// Josie's optional battles, including all three starter choices.
pub const FRIEND_BATTLE: MinnesotaTune = MinnesotaTune {
    map: "",
    id: "MUSIC_MN_FRIEND_BATTLE",
    score: include_str!("friend_battle.score"),
    frames_per_tick: 5,
    lead_duty: 1,
    answer_duty: 2,
    wave: 2,
};

/// The town and the approach along the shore. The lighthouse keeps Harbor Lights.
pub const GRAND_MARAIS: MinnesotaTune = MinnesotaTune {
    map: "MnGrandMarais",
    id: "MUSIC_MN_GRAND_MARAIS",
    score: include_str!("grand_marais.score"),
    frames_per_tick: 9,
    lead_duty: 2,
    answer_duty: 1,
    wave: 0,
};

/// The dining hall on Cedar Approach. Upstairs, the loft keeps its own music.
pub const MOTHLIGHT_LODGE: MinnesotaTune = MinnesotaTune {
    map: "MnMothlightLodge",
    id: "MUSIC_MN_MOTHLIGHT_LODGE",
    score: include_str!("mothlight_lodge.score"),
    frames_per_tick: 15,
    lead_duty: 2,
    answer_duty: 1,
    wave: 0,
};

/// Themes that continue until the scene releases them.
pub const LOOPS: [MinnesotaTune; 7] = [
    FIRST_PAGE,
    PROFESSOR,
    REED,
    EYES_UP,
    CHALLENGE,
    LEGENDARY,
    LONG_WAY_HOME,
];

/// Fixed-length music. The movie player appends ten quiet frames before the title.
pub const FINITE: [(MinnesotaTune, usize); 2] = [(MinnesotaTune::ICE_OUT, 2230), (HEAL, 135)];

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for tune in LOOPS {
        minnesota_music::install_program(pack, &tune)?;
    }
    for (tune, frames) in FINITE {
        let program = tune.program()?;
        let rendered = synth::render(&program, SynthContext::cartridge()?)?;
        ensure!(
            rendered.channel_frames.len() == 4
                && rendered.channel_frames.values().all(|&n| n == frames)
                && rendered.loop_samples.is_empty(),
            "incorrect scene duration for {}",
            tune.id
        );
        minnesota_audio::install(pack, tune.id, &program, &rendered.downsample(), None)?;
    }
    pack.audio_manifest =
        ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
    Ok(())
}
