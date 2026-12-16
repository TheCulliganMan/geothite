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
        Ok(self.recording.source(midi.to_owned()))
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
            Some(recording.loop_start),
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
    [1, 2, 3],
    Recording::new("9f36a9d1", 35_441, 1_169_552),
    [
        "Three in a Row",
        "Slots · Starlight Casino",
        "Three reel stops jump into a disco chorus. The octave bass takes all three hits before the jackpot fanfare.",
    ],
);

/// Soft Seventeen • Blackjack · Starlight Casino.
pub static BLACKJACK: Game = Game::new(
    "MUSIC_MN_BLACKJACK",
    include_str!("blackjack.score"),
    7,
    [2, 1, 2],
    Recording::new("b4492d9d", 31_011, 1_147_401),
    [
        "Soft Seventeen",
        "Blackjack · Starlight Casino",
        "Two short horn blasts deal the cards. A walking bass drives three rounds of jump blues, right up to the drum break.",
    ],
);

/// Thirteen Pockets • Roulette · Starlight Casino.
pub static ROULETTE: Game = Game::new(
    "MUSIC_MN_ROULETTE",
    include_str!("roulette.score"),
    5,
    [1, 2, 3],
    Recording::new("eedfa415", 29_534, 974_627),
    [
        "Thirteen Pockets",
        "Roulette · Starlight Casino",
        "Seven pick strokes, then six. A surf guitar runs around all thirteen pockets before the low guitar takes the next spin.",
    ],
);

/// Come Up Seven • Lucky Dice · Starlight Casino.
pub static LUCKY_DICE: Game = Game::new(
    "MUSIC_MN_LUCKY_DICE",
    include_str!("lucky_dice.score"),
    6,
    [2, 0, 3],
    Recording::new("e7342121", 35_441, 1_169_552),
    [
        "Come Up Seven",
        "Lucky Dice · Starlight Casino",
        "Listen for the two dice in this Minneapolis funk riff. Four bounces and three make seven, with a guitar scratch in the gaps.",
    ],
);

/// Both Sides Up • Card Flip · Aurora Casino.
pub static CARD_FLIP: Game = Game::new(
    "MUSIC_MN_CARD_FLIP",
    include_str!("card_flip.score"),
    6,
    [2, 1, 3],
    Recording::new("1d7ac715", 70_882, 1_346_757),
    [
        "Both Sides Up",
        "Card Flip · Aurora Casino",
        "Ska guitar chops between beats. The horns turn a three-note hand upside down and the walking bass flips it back.",
    ],
);

/// Jacks or Better • Draw Poker · Aurora Casino.
pub static DRAW_POKER: Game = Game::new(
    "MUSIC_MN_DRAW_POKER",
    include_str!("draw_poker.score"),
    6,
    [1, 2, 2],
    Recording::new("60660b15", 35_441, 1_311_316),
    [
        "Jacks or Better",
        "Draw Poker · Aurora Casino",
        "A country rock guitar deals four short notes and kicks the fifth up an octave. Listen for two pairs over the train beat.",
    ],
);

/// Nine at Midnight • Baccarat · Aurora Casino.
pub static BACCARAT: Game = Game::new(
    "MUSIC_MN_BACCARAT",
    include_str!("baccarat.score"),
    5,
    [2, 1, 3],
    Recording::new("2b853e45", 59_068, 1_122_297),
    [
        "Nine at Midnight",
        "Baccarat · Aurora Casino",
        "A salsa trumpet counts to nine over the clave. The first hand gets three notes and the second gets six. The piano deals next.",
    ],
);

/// Higher or Lower • High Low · Aurora Casino.
pub static HIGH_LOW: Game = Game::new(
    "MUSIC_MN_HIGH_LOW",
    include_str!("high_low.score"),
    5,
    [1, 0, 2],
    Recording::new("af308a7d", 29_534, 1_092_763),
    [
        "Higher or Lower",
        "High Low · Aurora Casino",
        "Electro breakbeats chase the cards up an octave. The lights on the lakeshore climb and their reflections answer from the top down.",
    ],
);

/// Hold That Note • Loobit Lock · Midway Arcade.
pub static LOOBIT_LOCK: Game = Game::new(
    "MUSIC_MN_LOOBIT_LOCK",
    include_str!("loobit_lock.score"),
    5,
    [1, 2, 3],
    Recording::new("7aea6add", 29_534, 974_627),
    [
        "Hold That Note",
        "Loobit Lock · Midway Arcade",
        "Two taps on E lock the reels. A drum and bass break races underneath until the bass takes the double knock.",
    ],
);

/// Chain Reaction • Party Rush · Midway Arcade.
pub static PARTY_RUSH: Game = Game::new(
    "MUSIC_MN_PARTY_RUSH",
    include_str!("party_rush.score"),
    6,
    [2, 1, 3],
    Recording::new("b03e7b9d", 70_882, 1_204_993),
    [
        "Chain Reaction",
        "Party Rush · Midway Arcade",
        "A three-note Eurodance hook lights one row, then the next. The bass jumps into the gaps between kicks.",
    ],
);

/// Bank Shot • North Star Pinball · Midway Arcade.
pub static PINBALL: Game = Game::new(
    "MUSIC_MN_PINBALL",
    include_str!("pinball.score"),
    5,
    [2, 2, 3],
    Recording::new("8a82ce8d", 29_534, 1_210_900),
    [
        "Bank Shot",
        "North Star Pinball · Midway Arcade",
        "Two guitar hits launch the ball up an octave. A pop-punk chorus rings over the flippers before a trapdoor drops the ball into D minor.",
    ],
);

/// Three Bells • Lake Superior Pachinko · Midway Arcade.
pub static PACHINKO: Game = Game::new(
    "MUSIC_MN_PACHINKO",
    include_str!("pachinko.score"),
    6,
    [0, 1, 2],
    Recording::new("07587109", 70_882, 1_204_993),
    [
        "Three Bells",
        "Lake Superior Pachinko · Midway Arcade",
        "Three bells tumble down the pegs over a fast hip-hop breakbeat. The low brass fires them back up.",
    ],
);

/// Nine Ears of Gold • Corn Roast · Fair Passport.
pub static CORN_ROAST: Game = Game::new(
    "MUSIC_MN_CORN_ROAST",
    include_str!("corn_roast.score"),
    7,
    [1, 2, 2],
    Recording::new("a07c7b51", 41_348, 1_199_086),
    [
        "Nine Ears of Gold",
        "Corn Roast · Fair Passport",
        "The pans pop three times for each row of corn. The bass flips the calypso rhythm back to the high pan.",
    ],
);

/// Hoofprints in Straw • Hay Slide · Fair Passport.
pub static HAY_SLIDE: Game = Game::new(
    "MUSIC_MN_HAY_SLIDE",
    include_str!("hay_slide.score"),
    6,
    [2, 1, 3],
    Recording::new("a087d159", 35_441, 1_027_788),
    [
        "Hoofprints in Straw",
        "Hay Slide · Fair Passport",
        "Two fiddles trade a hoedown lick across the barn. Two heel taps turn Oatlet at the fence.",
    ],
);

/// Top of the Midway • Giant Wheel · Fair Passport.
pub static GIANT_WHEEL: Game = Game::new(
    "MUSIC_MN_GIANT_WHEEL",
    include_str!("giant_wheel.score"),
    7,
    [2, 1, 2],
    Recording::new("4a506001", 41_348, 1_199_086),
    [
        "Top of the Midway",
        "Giant Wheel · Fair Passport",
        "A calliope climbs over a pop backbeat. Three flashes light up the view before the chorus comes around again.",
    ],
);

/// Two for Two • Ring Toss · State Fair.
pub static RING_TOSS: Game = Game::new(
    "MUSIC_MN_RING_TOSS",
    include_str!("ring_toss.score"),
    5,
    [1, 2, 3],
    Recording::new("6e405021", 29_534, 856_490),
    [
        "Two for Two",
        "Ring Toss · State Fair",
        "A pep band sends two rings flying. The drumline marches through the gap and the brass land together.",
    ],
);

/// A Pat of Butter • Midway Quiz · State Fair.
pub static FAIR_QUIZ: Game = Game::new(
    "MUSIC_MN_FAIR_QUIZ",
    include_str!("fair_quiz.score"),
    6,
    [2, 0, 2],
    Recording::new("17103ec1", 35_441, 744_261),
    [
        "A Pat of Butter",
        "Midway Quiz · State Fair",
        "Two buzzers and a bell start the Midway game show. The brass section plays three guesses before the big reveal.",
    ],
);

/// With the Grain • Barn Brushing · State Fair.
pub static BARN_BRUSH: Game = Game::new(
    "MUSIC_MN_BARN_BRUSH",
    include_str!("barn_brush.score"),
    6,
    [1, 2, 3],
    Recording::new("e5d19035", 35_441, 815_142),
    [
        "With the Grain",
        "Barn Brushing · State Fair",
        "Bluegrass pickers trade brush strokes. Hear the open E ring in each banjo roll before the fiddle takes the long line.",
    ],
);

/// Steady Hands • Dairy Tray · State Fair.
pub static DAIRY_TRAY: Game = Game::new(
    "MUSIC_MN_DAIRY_TRAY",
    include_str!("dairy_tray.score"),
    7,
    [1, 2, 2],
    Recording::new("60cda6b1", 41_348, 950_999),
    [
        "Steady Hands",
        "Dairy Tray · State Fair",
        "The ragtime pianist tips a high D a half step either way. A bouncing left hand catches the tray.",
    ],
);

/// One More Breath • The Last Note · Grandstand.
pub static GRANDSTAND: Game = Game::new(
    "MUSIC_MN_GRANDSTAND",
    include_str!("grandstand.score"),
    7,
    [2, 1, 3],
    Recording::new("0c5e2189", 82_696, 1_736_607),
    [
        "One More Breath",
        "The Last Note · Grandstand",
        "Two taps cue a stadium rock stomp. The fiddle and choir trade the chorus, then the girl holds her high D one beat longer than her duet partner.",
    ],
);

/// Hand in the Air • 4-H Quiz Pavilion · St. Paul.
pub static PAVILION: Game = Game::new(
    "MUSIC_MN_PAVILION",
    include_str!("pavilion.score"),
    6,
    [1, 2, 3],
    Recording::new("b788ef3d", 35_441, 886_024),
    [
        "Hand in the Air",
        "4-H Quiz Pavilion · St. Paul",
        "Two shouts and a leap start a bubblegum pop chorus. After four answers and a round of claps, even the bass puts its hand up.",
    ],
);

/// Three Little Taps • Camp Kitchen · Outings.
pub static CAMP_KITCHEN: Game = Game::new(
    "MUSIC_MN_CAMP_KITCHEN",
    include_str!("camp_kitchen.score"),
    8,
    [1, 2, 2],
    Recording::new("9db46db5", 35_441, 886_024),
    [
        "Three Little Taps",
        "Camp Kitchen · Outings",
        "Stir, season, serve. Three taps on the pot set up a waltz with a hopping bass.",
    ],
);

/// Bring It Back • Fetch · Partners.
pub static FETCH: Game = Game::new(
    "MUSIC_MN_FETCH",
    include_str!("fetch.score"),
    5,
    [2, 1, 3],
    Recording::new("a605d355", 29_534, 738_354),
    [
        "Bring It Back",
        "Fetch · Partners",
        "One whistle tosses the tune up a sixth. The other catches it and throws it back.",
    ],
);

/// Under the Chin • Pet · Partners.
pub static PETTING: Game = Game::new(
    "MUSIC_MN_PETTING",
    include_str!("petting.score"),
    11,
    [2, 2, 2],
    Recording::new("a29bb1bd", 48_731, 1_218_283),
    [
        "Under the Chin",
        "Pet · Partners",
        "The two hands alternate every three notes. Listen for the moment they start to move together.",
    ],
);

/// Hold That Light • Camera · Outings.
pub static VIEWFINDER: Game = Game::new(
    "MUSIC_MN_VIEWFINDER",
    include_str!("viewfinder.score"),
    8,
    [1, 2, 2],
    Recording::new("3fec6425", 47_255, 1_181_366),
    [
        "Hold That Light",
        "Camera · Outings",
        "Two quiet clicks open the frame. A high D stays still while the chords change underneath.",
    ],
);

/// Watch the Float • Fishing · Outings.
pub static FISHING: Game = Game::new(
    "MUSIC_MN_FISHING",
    include_str!("fishing.score"),
    7,
    [2, 1, 3],
    Recording::new("8b15a19d", 82_696, 1_075_043),
    [
        "Watch the Float",
        "Fishing · Outings",
        "A short tug on the line grows into a long upward arc. Hear the bass change direction under the held note.",
    ],
);

/// Through the Ice • Ice Fishing · Outings.
pub static ICE_FISHING: Game = Game::new(
    "MUSIC_MN_ICE_FISHING",
    include_str!("ice_fishing.score"),
    9,
    [1, 2, 2],
    Recording::new("19be8949", 79_742, 1_036_648),
    [
        "Through the Ice",
        "Ice Fishing · Outings",
        "Two bright plucks hang over a deep bass. A lower voice answers through the ice.",
    ],
);

/// Follow My Lead • Town Festival · Stage.
pub static TOWN_STAGE: Game = Game::new(
    "MUSIC_MN_TOWN_STAGE",
    include_str!("town_stage.score"),
    7,
    [2, 1, 2],
    Recording::new("33e43fcd", 82_696, 1_075_043),
    [
        "Follow My Lead",
        "Town Festival · Stage",
        "Listen for four steps up, then the same four backwards. Halfway through the audience takes over the tune.",
    ],
);

/// Turning the Mill • Mill Model · Minneapolis Foundry Museum.
pub static MILL_MODEL: Game = Game::new(
    "MUSIC_MN_MILL_MODEL",
    include_str!("mill_model.score"),
    7,
    [2, 1, 3],
    Recording::new("80fdd629", 41_348, 1_033_695),
    [
        "Turning the Mill",
        "Mill Model · Minneapolis Foundry Museum",
        "The wheel keeps turning in the lower strings. A five-note figure catches on a different beat each time.",
    ],
);

/// Tracing the River • Flood Charts · St. Paul Civic Museum.
pub static FLOOD_CHART: Game = Game::new(
    "MUSIC_MN_FLOOD_CHART",
    include_str!("flood_chart.score"),
    9,
    [1, 2, 2],
    Recording::new("d4a120ed", 39_871, 996_777),
    [
        "Tracing the River",
        "Flood Charts · St. Paul Civic Museum",
        "A quiet descending line returns one note higher on the new chart. The bass follows the old riverbed.",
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
            assert_eq!(song.loop_range, Some((expected.loop_start, expected.frames)), "{id}");
            assert_eq!(song.samples.len(), expected.frames * 2, "{id}");
        }
        Ok(())
    }
}
