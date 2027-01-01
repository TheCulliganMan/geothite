//! Music for the playable Minnesota tables, booths and field activities.
//! Each score supplies its own pickup and loop. Both playback and the four
//! Sound Explorer parts use the same program, even with a pre-existing pack.

use std::sync::OnceLock;

use anyhow::Result;
use crystal_audio::AudioProgramSource;

use super::{Recording, encoded_score};
use crate::MinnesotaTune;

/// One activity in the Minigames & Casino collection.
pub struct Game {
    /// The four staves and playback clock used by the player and the score viewer.
    pub tune: MinnesotaTune,
    /// The name of the composition.
    pub title: &'static str,
    /// The activity and its location.
    pub place: &'static str,
    /// A musical detail to listen for.
    pub note: &'static str,
    recording: Recording,
    midi: OnceLock<Result<String>>,
}

impl Game {
    const fn new(
        id: &'static str,
        score: &'static str,
        frames_per_tick: u8,
        [lead_duty, answer_duty, wave]: [u8; 3],
        recording: Recording,
        [title, place, note]: [&'static str; 3],
    ) -> Self {
        Self {
            tune: MinnesotaTune {
                map: "",
                id,
                score,
                frames_per_tick,
                lead_duty,
                answer_duty,
                wave,
            },
            title,
            place,
            note,
            recording,
            midi: OnceLock::new(),
        }
    }

    /// Compile on first use and let the regular audio worker render the loop.
    ///
    /// # Errors
    /// Returns the score compilation or MIDI encoding error.
    pub fn source(&self) -> Result<AudioProgramSource> {
        let midi = encoded_score(&self.tune, &self.midi)?;
        Ok(super::playback_source(
            self.tune.id,
            self.recording.source(midi.to_owned()),
        ))
    }
}

/// Look up a game cue when the installed pack does not supply its own program.
pub fn find(id: &str) -> Option<&'static Game> {
    ALL.iter().copied().find(|game| game.tune.id == id)
}

#[cfg(feature = "pack-authoring")]
pub(super) fn additional_recordings(
    assets: &[crate::ModpackAudioAsset],
) -> Result<Vec<crate::ModpackAudioAsset>> {
    let mut additions = Vec::new();
    for game in ALL {
        let id = game.tune.id;
        if assets.iter().any(|asset| asset.id == id) {
            continue;
        }
        let recording = game.recording;
        additions.push(crate::minnesota_audio::midi_asset(
            id,
            &game.tune.program()?,
            recording.hash.to_owned(),
            recording.frames,
            recording.loop_start,
        )?);
    }
    Ok(additions)
}

/// Album order follows the two casino floors, arcade, fair and outings.
pub static ALL: &[&Game] = &[
    &SLOTS,
    &BLACKJACK,
    &ROULETTE,
    &LUCKY_DICE,
    &CARD_FLIP,
    &DRAW_POKER,
    &BACCARAT,
    &HIGH_LOW,
    &LOOBIT_LOCK,
    &PARTY_RUSH,
    &PINBALL,
    &PACHINKO,
    &CORN_ROAST,
    &HAY_SLIDE,
    &GIANT_WHEEL,
    &RING_TOSS,
    &FAIR_QUIZ,
    &BARN_BRUSH,
    &DAIRY_TRAY,
    &GRANDSTAND,
    &SHOW_RING,
    &PAVILION,
    &CAMP_KITCHEN,
    &FETCH,
    &PETTING,
    &VIEWFINDER,
    &FISHING,
    &ICE_FISHING,
    &TOWN_STAGE,
    &MILL_MODEL,
    &FLOOD_CHART,
];

/// Three in a Row • Slots · Starlight Casino.
pub static SLOTS: Game = Game::new(
    "MUSIC_MN_SLOTS",
    include_str!("slots.score"),
    6,
    [2, 1, 2],
    Recording::new("3df682b5", 70_882, 1_204_993),
    [
        "Three in a Row",
        "Slots · Starlight Casino",
        "Two taps spring up a sixth on a jazz funk beat. When the reels match, the bass plays that whole phrase two octaves down.",
    ],
);

/// Soft Seventeen • Blackjack · Starlight Casino.
pub static BLACKJACK: Game = Game::new(
    "MUSIC_MN_BLACKJACK",
    include_str!("blackjack.score"),
    6,
    [1, 2, 3],
    Recording::new("ddc6d489", 106_323, 1_169_552),
    [
        "Soft Seventeen",
        "Blackjack · Starlight Casino",
        "The dealer plays the same hand in swing time while the bass slips down a half step at a time. At seventeen it sticks on D.",
    ],
);

/// Thirteen Pockets • Roulette · Starlight Casino.
pub static ROULETTE: Game = Game::new(
    "MUSIC_MN_ROULETTE",
    include_str!("roulette.score"),
    7,
    [2, 1, 3],
    Recording::new("9331c6c1", 124_043, 1_240_434),
    [
        "Thirteen Pockets",
        "Roulette · Starlight Casino",
        "Seven notes on the first spin and six on the second. Spanish guitars play thirteen notes while four claps pull against three.",
    ],
);

/// Come Up Seven • Lucky Dice · Starlight Casino.
pub static LUCKY_DICE: Game = Game::new(
    "MUSIC_MN_LUCKY_DICE",
    include_str!("lucky_dice.score"),
    4,
    [2, 1, 3],
    Recording::new("2de52409", 47_255, 1_039_602),
    [
        "Come Up Seven",
        "Lucky Dice · Starlight Casino",
        "Two taps shake the cup. A brass riff vaults up to high D, drops an octave and finally lands in the bass.",
    ],
);

/// Both Sides Up • Card Flip · Aurora Casino.
pub static CARD_FLIP: Game = Game::new(
    "MUSIC_MN_CARD_FLIP",
    include_str!("card_flip.score"),
    6,
    [1, 2, 3],
    Recording::new("03794a21", 53_161, 903_745),
    [
        "Both Sides Up",
        "Card Flip · Aurora Casino",
        "A high sixth snaps the first card over. The shuffle slips into B minor and the next flip comes a triplet early.",
    ],
);

/// Jacks or Better • Draw Poker · Aurora Casino.
pub static DRAW_POKER: Game = Game::new(
    "MUSIC_MN_DRAW_POKER",
    include_str!("draw_poker.score"),
    6,
    [2, 1, 2],
    Recording::new("c19db2f5", 70_882, 1_204_993),
    [
        "Jacks or Better",
        "Draw Poker · Aurora Casino",
        "Two clipped Gs make a pair of jacks. Listen for the second guitar to answer in the gaps before the bass gets the pair.",
    ],
);

/// Nine at Midnight • Baccarat · Aurora Casino.
pub static BACCARAT: Game = Game::new(
    "MUSIC_MN_BACCARAT",
    include_str!("baccarat.score"),
    5,
    [1, 2, 3],
    Recording::new("c68a73c9", 59_068, 1_004_161),
    [
        "Nine at Midnight",
        "Baccarat · Aurora Casino",
        "Count four notes in the first hand and five in the reply. The samba bass leans into the next chord before the horns turn the same nine notes from minor to major.",
    ],
);

/// Higher or Lower • High Low · Aurora Casino.
pub static HIGH_LOW: Game = Game::new(
    "MUSIC_MN_HIGH_LOW",
    include_str!("high_low.score"),
    5,
    [2, 1, 2],
    Recording::new("f283b81d", 59_068, 1_004_161),
    [
        "Higher or Lower",
        "High Low · Aurora Casino",
        "The bass answers each kick on the offbeat. Follow the lead up four steps, then listen for the other player to bring the cards back down.",
    ],
);

/// Hold That Note • Loobit Lock · Midway Arcade.
pub static LOOBIT_LOCK: Game = Game::new(
    "MUSIC_MN_LOOBIT_LOCK",
    include_str!("loobit_lock.score"),
    6,
    [1, 2, 2],
    Recording::new("29a75755", 68_667, 1_335_682),
    [
        "Hold That Note",
        "Loobit Lock · Midway Arcade",
        "Two taps turn the dial. Hold B through the techno beat, then listen for the bass to try the same combination. The last turn puts the missing tick back.",
    ],
);

/// Chain Reaction • Party Rush · Midway Arcade.
pub static PARTY_RUSH: Game = Game::new(
    "MUSIC_MN_PARTY_RUSH",
    include_str!("party_rush.score"),
    5,
    [2, 2, 3],
    Recording::new("c6096619", 59_068, 1_134_111),
    [
        "Chain Reaction",
        "Party Rush · Midway Arcade",
        "The rave hook starts just behind the kick. Each player passes four lights down the board until the bass joins in and the whole row lands on beat one.",
    ],
);

/// Bank Shot • North Star Pinball · Midway Arcade.
pub static PINBALL: Game = Game::new(
    "MUSIC_MN_PINBALL",
    include_str!("pinball.score"),
    6,
    [2, 1, 3],
    Recording::new("33465071", 70_882, 1_204_993),
    [
        "Bank Shot",
        "North Star Pinball · Midway Arcade",
        "A power pop guitar drops a fifth and bounces up a step on Lake. Foundry puts that shot in the bass, then Garden sends the ball back up.",
    ],
);

/// Three Bells • Lake Superior Pachinko · Midway Arcade.
pub static PACHINKO: Game = Game::new(
    "MUSIC_MN_PACHINKO",
    include_str!("pachinko.score"),
    6,
    [1, 2, 2],
    Recording::new("44176eb5", 106_323, 1_169_552),
    [
        "Three Bells",
        "Lake Superior Pachinko · Midway Arcade",
        "Three plucked bells fall onto festival drums. A five-note Japanese scale changes one pitch when the nine-coin gate lights up.",
    ],
);

/// Nine Ears of Gold • Corn Roast · Fair Passport.
pub static CORN_ROAST: Game = Game::new(
    "MUSIC_MN_CORN_ROAST",
    include_str!("corn_roast.score"),
    6,
    [1, 2, 3],
    Recording::new("55a8fa3d", 70_882, 1_204_993),
    [
        "Nine Ears of Gold",
        "Corn Roast · Fair Passport",
        "Three notes climb over the soca beat. The pans split the call on the last row, where a B natural shines through the minor key.",
    ],
);

/// Fence Dash • Hay Slide · Fair Passport.
pub static HAY_SLIDE: Game = Game::new(
    "MUSIC_MN_HAY_SLIDE",
    include_str!("hay_slide.score"),
    6,
    [2, 1, 3],
    Recording::new("04a95a91", 70_882, 1_204_993),
    [
        "Fence Dash",
        "Hay Slide · Fair Passport",
        "Two short pushes launch a ringing octave. The skate punk band swings around the bend, then the bass makes the jump in D major.",
    ],
);

/// Top of the Midway • Giant Wheel · Fair Passport.
pub static GIANT_WHEEL: Game = Game::new(
    "MUSIC_MN_GIANT_WHEEL",
    include_str!("giant_wheel.score"),
    6,
    [2, 1, 2],
    Recording::new("a4fafe51", 70_882, 1_204_993),
    [
        "Top of the Midway",
        "Giant Wheel · Fair Passport",
        "Three shutter clicks start a city pop chase. Listen for the lower synth to keep climbing while the top voice stays on C.",
    ],
);

/// Two for Two • Ring Toss · State Fair.
pub static RING_TOSS: Game = Game::new(
    "MUSIC_MN_RING_TOSS",
    include_str!("ring_toss.score"),
    7,
    [2, 2, 3],
    Recording::new("ac82ea31", 62_022, 1_302_456),
    [
        "Two for Two",
        "Ring Toss · State Fair",
        "Two brass players trade places over a New Orleans second line. The wind lifts their toss a minor third before the band brings it home.",
    ],
);

/// A Pat of Butter • Midway Quiz · State Fair.
pub static FAIR_QUIZ: Game = Game::new(
    "MUSIC_MN_FAIR_QUIZ",
    include_str!("fair_quiz.score"),
    6,
    [1, 2, 2],
    Recording::new("befad5f9", 66_452, 1_182_842),
    [
        "A Pat of Butter",
        "Midway Quiz · State Fair",
        "Two taps and a rising question take five beats. The breakbeat fits them into four and the bass asks for another turn in five.",
    ],
);

/// With the Grain • Barn Brushing · State Fair.
pub static BARN_BRUSH: Game = Game::new(
    "MUSIC_MN_BARN_BRUSH",
    include_str!("barn_brush.score"),
    6,
    [2, 1, 3],
    Recording::new("fc900949", 70_882, 1_204_993),
    [
        "With the Grain",
        "Barn Brushing · State Fair",
        "Two quick strokes on B land on E, D and C sharp. Each landing rings a little longer before the drummer gets the brush.",
    ],
);

/// Steady Hands • Dairy Tray · State Fair.
pub static DAIRY_TRAY: Game = Game::new(
    "MUSIC_MN_DAIRY_TRAY",
    include_str!("dairy_tray.score"),
    7,
    [1, 2, 2],
    Recording::new("a835b0a5", 62_022, 1_302_456),
    [
        "Steady Hands",
        "Dairy Tray · State Fair",
        "Two quick piano taps balance on a barrelhouse shuffle. The tray leans further each time as the pianist stretches the second tap.",
    ],
);

/// One More Breath • The Last Note · Grandstand.
pub static GRANDSTAND: Game = Game::new(
    "MUSIC_MN_GRANDSTAND",
    include_str!("grandstand.score"),
    6,
    [2, 1, 2],
    Recording::new("c9b202f9", 70_882, 1_311_316),
    [
        "One More Breath",
        "The Last Note · Grandstand",
        "Two taps on an open D start the reel. The choir echoes the fiddle, then the girl holds her last note a whole beat longer.",
    ],
);

/// Purple Ribbon Reel • Best in Show · State Fair.
pub static SHOW_RING: Game = Game::new(
    "MUSIC_MN_SHOW_RING",
    include_str!("show_ring.score"),
    8,
    [1, 2, 2],
    Recording::new("9858be49", 47_255, 425_292),
    [
        "Purple Ribbon Reel",
        "Best in Show · State Fair",
        "A two-step for the ring. Listen for the lower horn taking the lead on the far turn.",
    ],
);

/// Hand in the Air • Sprout Guild Quiz Pavilion · St. Paul.
pub static PAVILION: Game = Game::new(
    "MUSIC_MN_PAVILION",
    include_str!("pavilion.score"),
    6,
    [2, 2, 3],
    Recording::new("e09fac55", 70_882, 1_346_757),
    [
        "Hand in the Air",
        "Sprout Guild Quiz Pavilion · St. Paul",
        "Two high C sharps leave a beat for hands to go up. When the Eurobeat chorus hits A major the crowd fills that gap.",
    ],
);

/// Three Little Taps • Camp Kitchen · Outings.
pub static CAMP_KITCHEN: Game = Game::new(
    "MUSIC_MN_CAMP_KITCHEN",
    include_str!("camp_kitchen.score"),
    5,
    [2, 1, 2],
    Recording::new("9bf90e21", 59_068, 1_004_161),
    [
        "Three Little Taps",
        "Camp Kitchen · Outings",
        "Three taps call the cooks to the stove. Listen for the timba bass to jump into the next chord before the melody gets there.",
    ],
);

/// Bring It Back • Fetch · Partners.
pub static FETCH: Game = Game::new(
    "MUSIC_MN_FETCH",
    include_str!("fetch.score"),
    7,
    [1, 2, 3],
    Recording::new("cac08355", 62_022, 1_054_369),
    [
        "Bring It Back",
        "Fetch · Partners",
        "A whistle sets off the gallop. The octave leap comes a tick late every time, even when the chase takes a wrong turn into D minor.",
    ],
);

/// Under the Chin • Pet · Partners.
pub static PETTING: Game = Game::new(
    "MUSIC_MN_PETTING",
    include_str!("petting.score"),
    6,
    [2, 1, 1],
    Recording::new("efe7ca21", 70_882, 1_027_788),
    [
        "Under the Chin",
        "Pet · Partners",
        "A blue third brightens into major. Your partner copies the boogie lick, then both hands clap while the bass tries it.",
    ],
);

/// Hold That Light • Camera · Outings.
pub static VIEWFINDER: Game = Game::new(
    "MUSIC_MN_VIEWFINDER",
    include_str!("viewfinder.score"),
    6,
    [1, 2, 2],
    Recording::new("6aa6eead", 70_882, 1_204_993),
    [
        "Hold That Light",
        "Camera · Outings",
        "Five notes trace the star. The first shutter click leaves a gap for the second one, and the same five points turn up in the bass.",
    ],
);

/// Watch the Float • Fishing · Outings.
pub static FISHING: Game = Game::new(
    "MUSIC_MN_FISHING",
    include_str!("fishing.score"),
    7,
    [2, 2, 3],
    Recording::new("85b7cbe1", 62_022, 1_178_412),
    [
        "Watch the Float",
        "Fishing · Outings",
        "The swing band leans on an E flat just before the bobber goes down. Catch the low horn doing it under the high one when the fish leaps.",
    ],
);

/// Through the Ice • Ice Fishing · Outings.
pub static ICE_FISHING: Game = Game::new(
    "MUSIC_MN_ICE_FISHING",
    include_str!("ice_fishing.score"),
    5,
    [2, 2, 3],
    Recording::new("370df081", 118_137, 1_063_229),
    [
        "Through the Ice",
        "Ice Fishing · Outings",
        "The metal riff keeps snagging on A. Beneath the ice the tune opens into E major before the drill bites again.",
    ],
);

/// Follow My Lead • Town Festival · Stage.
pub static TOWN_STAGE: Game = Game::new(
    "MUSIC_MN_TOWN_STAGE",
    include_str!("town_stage.score"),
    7,
    [1, 2, 3],
    Recording::new("d9086201", 62_022, 1_042_555),
    [
        "Follow My Lead",
        "Town Festival · Stage",
        "One dancer gets two beats and the other gets two back. The crowd claps straight through the middle and brings the swing back for the last jump.",
    ],
);

/// Turning the Mill • Mill Model · Minneapolis Foundry Museum.
pub static MILL_MODEL: Game = Game::new(
    "MUSIC_MN_MILL_MODEL",
    include_str!("mill_model.score"),
    6,
    [1, 2, 2],
    Recording::new("d8d07f79", 66_452, 1_147_401),
    [
        "Turning the Mill",
        "Mill Model · Minneapolis Foundry Museum",
        "Four heavy steps and a click on the fifth tooth. When the belt catches, the band plays in four until the bass winds the handle again.",
    ],
);

/// Tracing the River • Flood Charts · St. Paul Civic Museum.
pub static FLOOD_CHART: Game = Game::new(
    "MUSIC_MN_FLOOD_CHART",
    include_str!("flood_chart.score"),
    6,
    [2, 1, 3],
    Recording::new("e5def8d5", 70_882, 1_311_316),
    [
        "Tracing the River",
        "Flood Charts · St. Paul Civic Museum",
        "Two skipping stones send a horn up to D. At flood stage the horns play four beats against three in the bass. One last skip lands on D sharp and turns the river to B major.",
    ],
);

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use anyhow::Result;
    use crystal_audio::pcm;

    #[test]
    fn games_have_distinct_looping_recordings() -> Result<()> {
        let mut ids = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        for game in super::ALL {
            let id = game.tune.id;
            let expected = game.recording;
            assert!(ids.insert(id) && hashes.insert(expected.hash), "{id}");
            let song = pcm::decode_program_source(game.source()?)?;
            let start = expected.loop_start.expect("all game tracks loop");
            let (begin, end) = song.loop_range.expect("game music loops");
            assert_eq!(end - begin, expected.frames - start, "{id}");
            assert!(expected.frames - end <= 256, "{id}");
            assert_eq!(song.samples.len(), expected.frames * 2, "{id}");
        }
        Ok(())
    }
}
