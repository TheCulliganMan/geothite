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
    Recording::new("8f95886d", 70_882, 1_063_229),
    [
        "Three in a Row",
        "Slots · Starlight Casino",
        "The third reel comes down late in a disco duel. The same three notes change from minor to major when the symbols match.",
    ],
);

/// Soft Seventeen • Blackjack · Starlight Casino.
pub static BLACKJACK: Game = Game::new(
    "MUSIC_MN_BLACKJACK",
    include_str!("blackjack.score"),
    7,
    [2, 1, 2],
    Recording::new("94b2d251", 62_022, 1_054_369),
    [
        "Soft Seventeen",
        "Blackjack · Starlight Casino",
        "Two jump-blues horns spar over a walking bass. At seventeen the bass stands on G while the horns play for the last card.",
    ],
);

/// Thirteen Pockets • Roulette · Starlight Casino.
pub static ROULETTE: Game = Game::new(
    "MUSIC_MN_ROULETTE",
    include_str!("roulette.score"),
    5,
    [1, 2, 3],
    Recording::new("4f471c0d", 59_068, 886_024),
    [
        "Thirteen Pockets",
        "Roulette · Starlight Casino",
        "A surf guitar chases the ball past thirteen pockets in four bars. Listen for the low guitar steering the next turn.",
    ],
);

/// Come Up Seven • Lucky Dice · Starlight Casino.
pub static LUCKY_DICE: Game = Game::new(
    "MUSIC_MN_LUCKY_DICE",
    include_str!("lucky_dice.score"),
    5,
    [2, 1, 3],
    Recording::new("af11a6b5", 59_068, 1_004_161),
    [
        "Come Up Seven",
        "Lucky Dice · Starlight Casino",
        "A Minneapolis funk band bets on seven. Six notes ride the backbeat and the seventh rings out. Listen for the bass to take the bet.",
    ],
);

/// Both Sides Up • Card Flip · Aurora Casino.
pub static CARD_FLIP: Game = Game::new(
    "MUSIC_MN_CARD_FLIP",
    include_str!("card_flip.score"),
    5,
    [1, 2, 3],
    Recording::new("084484c1", 59_068, 1_004_161),
    [
        "Both Sides Up",
        "Card Flip · Aurora Casino",
        "One ska horn jumps up a fourth and the other drops a fourth. Listen for them to swap hands before they play the chorus together.",
    ],
);

/// Jacks or Better • Draw Poker · Aurora Casino.
pub static DRAW_POKER: Game = Game::new(
    "MUSIC_MN_DRAW_POKER",
    include_str!("draw_poker.score"),
    5,
    [2, 1, 2],
    Recording::new("1bc9817d", 59_068, 1_004_161),
    [
        "Jacks or Better",
        "Draw Poker · Aurora Casino",
        "Keep two, draw three. A metal guitar sticks to the low E while the other plays the five-card riff. Hear the guitars trade places on the second deal.",
    ],
);

/// Nine at Midnight • Baccarat · Aurora Casino.
pub static BACCARAT: Game = Game::new(
    "MUSIC_MN_BACCARAT",
    include_str!("baccarat.score"),
    6,
    [1, 2, 3],
    Recording::new("af68de51", 70_882, 1_204_993),
    [
        "Nine at Midnight",
        "Baccarat · Aurora Casino",
        "The mambo horns deal six notes and answer with three. The bass gives away the next chord a beat before the brass gets there.",
    ],
);

/// Higher or Lower • High Low · Aurora Casino.
pub static HIGH_LOW: Game = Game::new(
    "MUSIC_MN_HIGH_LOW",
    include_str!("high_low.score"),
    5,
    [1, 2, 2],
    Recording::new("8bfaf1a5", 59_068, 1_004_161),
    [
        "Higher or Lower",
        "High Low · Aurora Casino",
        "Every hand starts on F sharp, then the top card rises from A to B to C sharp. The bass climbs as the melody falls over a drum and bass break.",
    ],
);

/// Hold That Note • Loobit Lock · Midway Arcade.
pub static LOOBIT_LOCK: Game = Game::new(
    "MUSIC_MN_LOOBIT_LOCK",
    include_str!("loobit_lock.score"),
    5,
    [1, 2, 2],
    Recording::new("21c95981", 59_068, 886_024),
    [
        "Hold That Note",
        "Loobit Lock · Midway Arcade",
        "The two players fight over a held G sharp above the drum and bass break. Each try climbs higher until the bass finds the combination.",
    ],
);

/// Chain Reaction • Party Rush · Midway Arcade.
pub static PARTY_RUSH: Game = Game::new(
    "MUSIC_MN_PARTY_RUSH",
    include_str!("party_rush.score"),
    6,
    [2, 1, 3],
    Recording::new("4ae49881", 70_882, 1_204_993),
    [
        "Chain Reaction",
        "Party Rush · Midway Arcade",
        "Catch the upbeat between the Eurodance kicks. A chain passes between players and the bass drops a half step at a time as the board fills.",
    ],
);

/// Bank Shot • North Star Pinball · Midway Arcade.
pub static PINBALL: Game = Game::new(
    "MUSIC_MN_PINBALL",
    include_str!("pinball.score"),
    5,
    [2, 1, 3],
    Recording::new("127df241", 59_068, 886_024),
    [
        "Bank Shot",
        "North Star Pinball · Midway Arcade",
        "Follow the pop-punk riff down the ramp. When multiball starts, the second guitar takes that riff under a new tune.",
    ],
);

/// Three Bells • Lake Superior Pachinko · Midway Arcade.
pub static PACHINKO: Game = Game::new(
    "MUSIC_MN_PACHINKO",
    include_str!("pachinko.score"),
    6,
    [2, 1, 2],
    Recording::new("f7c07a79", 70_882, 1_204_993),
    [
        "Three Bells",
        "Lake Superior Pachinko · Midway Arcade",
        "Three uneven bells mark the ricochet over a hip-hop beat. As Lake Superior rises, the horns tighten around G before a bright D major jackpot.",
    ],
);

/// Nine Ears of Gold • Corn Roast · Fair Passport.
pub static CORN_ROAST: Game = Game::new(
    "MUSIC_MN_CORN_ROAST",
    include_str!("corn_roast.score"),
    6,
    [2, 1, 3],
    Recording::new("8a8d8549", 70_882, 1_204_993),
    [
        "Nine Ears of Gold",
        "Corn Roast · Fair Passport",
        "A Latin rock riff jumps above A, ducks below and comes back to the middle. Its five notes flip the cross on the grill.",
    ],
);

/// Fence Dash • Hay Slide · Fair Passport.
pub static HAY_SLIDE: Game = Game::new(
    "MUSIC_MN_HAY_SLIDE",
    include_str!("hay_slide.score"),
    5,
    [1, 2, 3],
    Recording::new("4aec6cd9", 118_137, 1_004_161),
    [
        "Fence Dash",
        "Hay Slide · Fair Passport",
        "A power metal guitar drops a fourth and springs back a step at every fence. On the gold run, listen for the bass taking all four turns.",
    ],
);

/// Top of the Midway • Giant Wheel · Fair Passport.
pub static GIANT_WHEEL: Game = Game::new(
    "MUSIC_MN_GIANT_WHEEL",
    include_str!("giant_wheel.score"),
    6,
    [2, 1, 2],
    Recording::new("c3c06b49", 70_882, 1_134_111),
    [
        "Top of the Midway",
        "Giant Wheel · Fair Passport",
        "The synth climbs into a high E and tips over the rim. Listen for three camera flashes on B, C sharp and D sharp as the wheel turns.",
    ],
);

/// Two for Two • Ring Toss · State Fair.
pub static RING_TOSS: Game = Game::new(
    "MUSIC_MN_RING_TOSS",
    include_str!("ring_toss.score"),
    5,
    [2, 2, 3],
    Recording::new("227c30b9", 59_068, 1_063_229),
    [
        "Two for Two",
        "Ring Toss · State Fair",
        "A horn throws the first ring in five notes. When the wind changes, the other horn throws the same five pitches in reverse over a marching drumline.",
    ],
);

/// A Pat of Butter • Midway Quiz · State Fair.
pub static FAIR_QUIZ: Game = Game::new(
    "MUSIC_MN_FAIR_QUIZ",
    include_str!("fair_quiz.score"),
    6,
    [1, 2, 2],
    Recording::new("bb301ff5", 141_764, 1_134_111),
    [
        "A Pat of Butter",
        "Midway Quiz · State Fair",
        "The host jumps from E to A sharp and nudges up to B. The jazz-rock bass finds the answer in the question.",
    ],
);

/// With the Grain • Barn Brushing · State Fair.
pub static BARN_BRUSH: Game = Game::new(
    "MUSIC_MN_BARN_BRUSH",
    include_str!("barn_brush.score"),
    5,
    [2, 1, 3],
    Recording::new("39d18c49", 59_068, 945_093),
    [
        "With the Grain",
        "Barn Brushing · State Fair",
        "The punk guitars brush down from Oatlet’s neck in two long strokes. Halfway through, the bass goes against the grain.",
    ],
);

/// Steady Hands • Dairy Tray · State Fair.
pub static DAIRY_TRAY: Game = Game::new(
    "MUSIC_MN_DAIRY_TRAY",
    include_str!("dairy_tray.score"),
    6,
    [1, 2, 3],
    Recording::new("7a109925", 141_764, 1_204_993),
    [
        "Steady Hands",
        "Dairy Tray · State Fair",
        "The guitar curls down past A and back up. As the butter melts the bass sinks in half steps, then catches the curl on the cold tray.",
    ],
);

/// One More Breath • The Last Note · Grandstand.
pub static GRANDSTAND: Game = Game::new(
    "MUSIC_MN_GRANDSTAND",
    include_str!("grandstand.score"),
    5,
    [2, 1, 3],
    Recording::new("5d93865d", 59_068, 1_004_161),
    [
        "One More Breath",
        "The Last Note · Grandstand",
        "The fiddler races up to a high D and the choir answers over an arena rock beat. The girl holds the last D a beat longer than her partner.",
    ],
);

/// Hand in the Air • 4-H Quiz Pavilion · St. Paul.
pub static PAVILION: Game = Game::new(
    "MUSIC_MN_PAVILION",
    include_str!("pavilion.score"),
    5,
    [2, 1, 2],
    Recording::new("c7695525", 59_068, 945_093),
    [
        "Hand in the Air",
        "4-H Quiz Pavilion · St. Paul",
        "Yes, no, yes. The first three answers rise, fall and rise again. Listen for the whole pavilion to switch from minor back to major on one note.",
    ],
);

/// Three Little Taps • Camp Kitchen · Outings.
pub static CAMP_KITCHEN: Game = Game::new(
    "MUSIC_MN_CAMP_KITCHEN",
    include_str!("camp_kitchen.score"),
    6,
    [1, 2, 3],
    Recording::new("31c50c01", 35_441, 886_024),
    [
        "Three Little Taps",
        "Camp Kitchen · Outings",
        "Three brass hits chase a moving target in a funk groove. The second cook starts half a beat late and still beats the timer.",
    ],
);

/// Bring It Back • Fetch · Partners.
pub static FETCH: Game = Game::new(
    "MUSIC_MN_FETCH",
    include_str!("fetch.score"),
    5,
    [2, 1, 3],
    Recording::new("5eb0657d", 29_534, 738_354),
    [
        "Bring It Back",
        "Fetch · Partners",
        "A stadium rock riff takes off just after the kick. The catcher throws it back under a long high note.",
    ],
);

/// Under the Chin • Pet · Partners.
pub static PETTING: Game = Game::new(
    "MUSIC_MN_PETTING",
    include_str!("petting.score"),
    6,
    [2, 1, 2],
    Recording::new("a00c946d", 35_441, 886_024),
    [
        "Under the Chin",
        "Pet · Partners",
        "Two players trade three-note calls like a rhythm battle. Hear the bass sneak a blue note into the last round.",
    ],
);

/// Hold That Light • Camera · Outings.
pub static VIEWFINDER: Game = Game::new(
    "MUSIC_MN_VIEWFINDER",
    include_str!("viewfinder.score"),
    6,
    [1, 2, 3],
    Recording::new("60469ee9", 35_441, 886_024),
    [
        "Hold That Light",
        "Camera · Outings",
        "The camera catches a gold spark on a long high B. Five bass notes trace the star and the shutter clicks twice.",
    ],
);

/// Watch the Float • Fishing · Outings.
pub static FISHING: Game = Game::new(
    "MUSIC_MN_FISHING",
    include_str!("fishing.score"),
    5,
    [2, 2, 3],
    Recording::new("df161371", 59_068, 767_888),
    [
        "Watch the Float",
        "Fishing · Outings",
        "A surf guitar dips from G to F sharp at the first tug. Two guitars strike together an octave apart when the catch comes in.",
    ],
);

/// Through the Ice • Ice Fishing · Outings.
pub static ICE_FISHING: Game = Game::new(
    "MUSIC_MN_ICE_FISHING",
    include_str!("ice_fishing.score"),
    5,
    [1, 2, 3],
    Recording::new("eb2d4105", 59_068, 767_888),
    [
        "Through the Ice",
        "Ice Fishing · Outings",
        "A high C sharp cracks up a half step. A heavy metal bass keeps the reel moving, then takes that icy figure below the surface.",
    ],
);

/// Follow My Lead • Town Festival · Stage.
pub static TOWN_STAGE: Game = Game::new(
    "MUSIC_MN_TOWN_STAGE",
    include_str!("town_stage.score"),
    6,
    [1, 2, 3],
    Recording::new("b49bbd61", 70_882, 1_204_993),
    [
        "Follow My Lead",
        "Town Festival · Stage",
        "A go-go band shows two steps and the crowd echoes them on beat three. Listen for the crowd to take over and lead the dance.",
    ],
);

/// Turning the Mill • Mill Model · Minneapolis Foundry Museum.
pub static MILL_MODEL: Game = Game::new(
    "MUSIC_MN_MILL_MODEL",
    include_str!("mill_model.score"),
    6,
    [2, 1, 3],
    Recording::new("88b82449", 70_882, 921_465),
    [
        "Turning the Mill",
        "Mill Model · Minneapolis Foundry Museum",
        "An industrial breakbeat powers the water wheel. One gear catches two ticks early, then the belt and wheel lock together.",
    ],
);

/// Tracing the River • Flood Charts · St. Paul Civic Museum.
pub static FLOOD_CHART: Game = Game::new(
    "MUSIC_MN_FLOOD_CHART",
    include_str!("flood_chart.score"),
    5,
    [2, 1, 3],
    Recording::new("6c4630d5", 59_068, 767_888),
    [
        "Tracing the River",
        "Flood Charts · St. Paul Civic Museum",
        "The brass races downstream on today’s map. Low horns climb the old channel until both routes meet on the same note.",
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
