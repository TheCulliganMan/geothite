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
    7,
    [1, 2, 3],
    Recording::new("0fcad389", 41_348, 1_364_477),
    [
        "Three in a Row",
        "Slots · Starlight Casino",
        "Count three clipped notes as the reels stop. The bass steals the pattern and a bell answers on the third stop.",
    ],
);

/// Soft Seventeen • Blackjack · Starlight Casino.
pub static BLACKJACK: Game = Game::new(
    "MUSIC_MN_BLACKJACK",
    include_str!("blackjack.score"),
    11,
    [2, 1, 2],
    Recording::new("00e60c5d", 48_731, 1_608_134),
    [
        "Soft Seventeen",
        "Blackjack · Starlight Casino",
        "The lead comes in on the last third of a beat. Listen for the bass walking into E flat before the lower voice takes the tune.",
    ],
);

/// Thirteen Pockets • Roulette · Starlight Casino.
pub static ROULETTE: Game = Game::new(
    "MUSIC_MN_ROULETTE",
    include_str!("roulette.score"),
    6,
    [1, 2, 2],
    Recording::new("4a757411", 26_581, 1_089_810),
    [
        "Thirteen Pockets",
        "Roulette · Starlight Casino",
        "Thirteen notes go by in the first four bars of the waltz, one for each pocket on the wheel.",
    ],
);

/// Come Up Seven • Lucky Dice · Starlight Casino.
pub static LUCKY_DICE: Game = Game::new(
    "MUSIC_MN_LUCKY_DICE",
    include_str!("lucky_dice.score"),
    6,
    [2, 1, 3],
    Recording::new("849dfafd", 35_441, 1_169_552),
    [
        "Come Up Seven",
        "Lucky Dice · Starlight Casino",
        "Seven notes spill across two bars. The last one hangs in the air while the bass decides whether to roll again.",
    ],
);

/// Both Sides Up • Card Flip · Aurora Casino.
pub static CARD_FLIP: Game = Game::new(
    "MUSIC_MN_CARD_FLIP",
    include_str!("card_flip.score"),
    6,
    [1, 2, 2],
    Recording::new("2d21c505", 70_882, 1_204_993),
    [
        "Both Sides Up",
        "Card Flip · Aurora Casino",
        "A falling three-note figure turns upside down. Listen for the lower voice flipping it back.",
    ],
);

/// Jacks or Better • Draw Poker · Aurora Casino.
pub static DRAW_POKER: Game = Game::new(
    "MUSIC_MN_DRAW_POKER",
    include_str!("draw_poker.score"),
    9,
    [2, 1, 3],
    Recording::new("e8673371", 39_871, 1_475_230),
    [
        "Jacks or Better",
        "Draw Poker · Aurora Casino",
        "A long–short shuffle carries the guitar over alternating bass notes. The fiddle answers on the offbeat.",
    ],
);

/// Nine at Midnight • Baccarat · Aurora Casino.
pub static BACCARAT: Game = Game::new(
    "MUSIC_MN_BACCARAT",
    include_str!("baccarat.score"),
    7,
    [2, 1, 2],
    Recording::new("3e5f8711", 38_764, 1_279_198),
    [
        "Nine at Midnight",
        "Baccarat · Aurora Casino",
        "Count five beats under the half-step turn. The bass keeps walking as the tune moves into major.",
    ],
);

/// Higher or Lower • High Low · Aurora Casino.
pub static HIGH_LOW: Game = Game::new(
    "MUSIC_MN_HIGH_LOW",
    include_str!("high_low.score"),
    8,
    [1, 2, 3],
    Recording::new("ad473801", 59_068, 1_240_434),
    [
        "Higher or Lower",
        "High Low · Aurora Casino",
        "The high and low notes trade places in groups of three and two. Then the bass makes the leap.",
    ],
);

/// Hold That Note • Loobit Lock · Midway Arcade.
pub static LOOBIT_LOCK: Game = Game::new(
    "MUSIC_MN_LOOBIT_LOCK",
    include_str!("loobit_lock.score"),
    7,
    [1, 2, 3],
    Recording::new("50606035", 62_022, 1_054_369),
    [
        "Hold That Note",
        "Loobit Lock · Midway Arcade",
        "Two clipped Gs stay put while the bass slips down a half step at a time. The bass gets the pair on the next spin.",
    ],
);

/// Chain Reaction • Party Rush · Midway Arcade.
pub static PARTY_RUSH: Game = Game::new(
    "MUSIC_MN_PARTY_RUSH",
    include_str!("party_rush.score"),
    6,
    [2, 1, 3],
    Recording::new("565e23b1", 35_441, 1_169_552),
    [
        "Chain Reaction",
        "Party Rush · Midway Arcade",
        "Three notes tumble down the chord. The next row catches the rhythm and sends it back up.",
    ],
);

/// Bank Shot • North Star Pinball · Midway Arcade.
pub static PINBALL: Game = Game::new(
    "MUSIC_MN_PINBALL",
    include_str!("pinball.score"),
    5,
    [2, 1, 2],
    Recording::new("7175307d", 29_534, 974_627),
    [
        "Bank Shot",
        "North Star Pinball · Midway Arcade",
        "A low pickup springs into a high octave. The two flippers trade the shot over a steady backbeat.",
    ],
);

/// Three Bells • Lake Superior Pachinko · Midway Arcade.
pub static PACHINKO: Game = Game::new(
    "MUSIC_MN_PACHINKO",
    include_str!("pachinko.score"),
    8,
    [1, 2, 2],
    Recording::new("6bef7d9d", 44_301, 1_461_940),
    [
        "Three Bells",
        "Lake Superior Pachinko · Midway Arcade",
        "Count five beats to the bar. Three falling notes ring out over Lake Superior, then the two-beat echo gets there first.",
    ],
);

/// Nine Ears of Gold • Corn Roast · Fair Passport.
pub static CORN_ROAST: Game = Game::new(
    "MUSIC_MN_CORN_ROAST",
    include_str!("corn_roast.score"),
    8,
    [1, 2, 2],
    Recording::new("557314a5", 35_441, 886_024),
    [
        "Nine Ears of Gold",
        "Corn Roast · Fair Passport",
        "Five notes climb up the cob and four tumble down. The bass gets a turn at all nine.",
    ],
);

/// Hoofprints in Straw • Hay Slide · Fair Passport.
pub static HAY_SLIDE: Game = Game::new(
    "MUSIC_MN_HAY_SLIDE",
    include_str!("hay_slide.score"),
    7,
    [2, 1, 3],
    Recording::new("3e5169c9", 41_348, 1_033_695),
    [
        "Hoofprints in Straw",
        "Hay Slide · Fair Passport",
        "A long fiddle note carries Oatlet across the barn. Two short plucks mark the fence.",
    ],
);

/// Sunset in Three • Giant Wheel · Fair Passport.
pub static GIANT_WHEEL: Game = Game::new(
    "MUSIC_MN_GIANT_WHEEL",
    include_str!("giant_wheel.score"),
    12,
    [2, 1, 2],
    Recording::new("72b348ad", 53_161, 1_541_682),
    [
        "Sunset in Three",
        "Giant Wheel · Fair Passport",
        "Three climbs reach a little higher each time. The wheel brings the first tune back in a lower voice.",
    ],
);

/// Two for Two • Ring Toss · State Fair.
pub static RING_TOSS: Game = Game::new(
    "MUSIC_MN_RING_TOSS",
    include_str!("ring_toss.score"),
    6,
    [1, 2, 3],
    Recording::new("d1bf5105", 35_441, 886_024),
    [
        "Two for Two",
        "Ring Toss · State Fair",
        "The second throw starts on the other side of the beat. Listen for the two rings landing together at the end.",
    ],
);

/// A Pat of Butter • Midway Quiz · State Fair.
pub static FAIR_QUIZ: Game = Game::new(
    "MUSIC_MN_FAIR_QUIZ",
    include_str!("fair_quiz.score"),
    9,
    [1, 2, 2],
    Recording::new("da217b91", 39_871, 677_809),
    [
        "A Pat of Butter",
        "Midway Quiz · State Fair",
        "A little upward question keeps getting a different answer from the lower pipe.",
    ],
);

/// With the Grain • Barn Brushing · State Fair.
pub static BARN_BRUSH: Game = Game::new(
    "MUSIC_MN_BARN_BRUSH",
    include_str!("barn_brush.score"),
    11,
    [2, 1, 2],
    Recording::new("6d485f01", 48_731, 828_433),
    [
        "With the Grain",
        "Barn Brushing · State Fair",
        "A pair of soft brush strokes rocks under a tune that falls a third at a time.",
    ],
);

/// Steady Hands • Dairy Tray · State Fair.
pub static DAIRY_TRAY: Game = Game::new(
    "MUSIC_MN_DAIRY_TRAY",
    include_str!("dairy_tray.score"),
    9,
    [1, 2, 3],
    Recording::new("e5b4d6e5", 53_161, 903_745),
    [
        "Steady Hands",
        "Dairy Tray · State Fair",
        "A high D stays level while the bass walks down underneath it.",
    ],
);

/// One More Breath • The Last Note · Grandstand.
pub static GRANDSTAND: Game = Game::new(
    "MUSIC_MN_GRANDSTAND",
    include_str!("grandstand.score"),
    8,
    [2, 1, 2],
    Recording::new("85ee79f5", 47_255, 1_559_403),
    [
        "One More Breath",
        "The Last Note · Grandstand",
        "Two quiet heel taps bring in the fiddle. The choir answers with the same line in longer notes.",
    ],
);

/// Hand in the Air • 4-H Quiz Pavilion · St. Paul.
pub static PAVILION: Game = Game::new(
    "MUSIC_MN_PAVILION",
    include_str!("pavilion.score"),
    7,
    [1, 2, 3],
    Recording::new("b7a57085", 41_348, 1_033_695),
    [
        "Hand in the Air",
        "4-H Quiz Pavilion · St. Paul",
        "Three questions land on three different notes. Listen for the bass getting the last answer right.",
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
