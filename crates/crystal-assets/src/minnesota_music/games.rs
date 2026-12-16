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
    Recording::new("df34b5f1", 41_348, 1_364_477),
    [
        "Three in a Row",
        "Slots · Starlight Casino",
        "Three notes climb with the reels over a disco beat. The bass takes a spin before the bell joins in harmony.",
    ],
);

/// Soft Seventeen • Blackjack · Starlight Casino.
pub static BLACKJACK: Game = Game::new(
    "MUSIC_MN_BLACKJACK",
    include_str!("blackjack.score"),
    9,
    [2, 1, 2],
    Recording::new("54d7b151", 39_871, 1_475_230),
    [
        "Soft Seventeen",
        "Blackjack · Starlight Casino",
        "Two horns trade a rising phrase over three rounds of jump blues. The bass keeps walking as the horns join up.",
    ],
);

/// Thirteen Pockets • Roulette · Starlight Casino.
pub static ROULETTE: Game = Game::new(
    "MUSIC_MN_ROULETTE",
    include_str!("roulette.score"),
    6,
    [1, 2, 3],
    Recording::new("c753e1b9", 35_441, 1_169_552),
    [
        "Thirteen Pockets",
        "Roulette · Starlight Casino",
        "A surf guitar circles all thirteen pockets in four bars. A second guitar spins the same line through D minor.",
    ],
);

/// Come Up Seven • Lucky Dice · Starlight Casino.
pub static LUCKY_DICE: Game = Game::new(
    "MUSIC_MN_LUCKY_DICE",
    include_str!("lucky_dice.score"),
    7,
    [2, 1, 3],
    Recording::new("f130ef01", 82_696, 1_736_607),
    [
        "Come Up Seven",
        "Lucky Dice · Starlight Casino",
        "The dice roll on four notes and land on three. Listen for the bass playing all seven under a Minneapolis funk groove.",
    ],
);

/// Both Sides Up • Card Flip · Aurora Casino.
pub static CARD_FLIP: Game = Game::new(
    "MUSIC_MN_CARD_FLIP",
    include_str!("card_flip.score"),
    6,
    [1, 2, 2],
    Recording::new("7a5ad2ed", 70_882, 1_346_757),
    [
        "Both Sides Up",
        "Card Flip · Aurora Casino",
        "One horn turns four notes face up, then plays them backwards. Two guitar upstrokes keep the ska beat light.",
    ],
);

/// Jacks or Better • Draw Poker · Aurora Casino.
pub static DRAW_POKER: Game = Game::new(
    "MUSIC_MN_DRAW_POKER",
    include_str!("draw_poker.score"),
    6,
    [1, 2, 3],
    Recording::new("993530bd", 35_441, 1_311_316),
    [
        "Jacks or Better",
        "Draw Poker · Aurora Casino",
        "A blues rock guitar deals five cards. The fifth lands an octave higher as the bass pushes ahead of the snare.",
    ],
);

/// Nine at Midnight • Baccarat · Aurora Casino.
pub static BACCARAT: Game = Game::new(
    "MUSIC_MN_BACCARAT",
    include_str!("baccarat.score"),
    6,
    [2, 1, 3],
    Recording::new("d0408bc1", 70_882, 1_346_757),
    [
        "Nine at Midnight",
        "Baccarat · Aurora Casino",
        "Three groups of three notes make nine over a salsa clave. The second hand goes to the piano.",
    ],
);

/// Higher or Lower • High Low · Aurora Casino.
pub static HIGH_LOW: Game = Game::new(
    "MUSIC_MN_HIGH_LOW",
    include_str!("high_low.score"),
    6,
    [2, 1, 3],
    Recording::new("9f43a881", 70_882, 1_488_521),
    [
        "Higher or Lower",
        "High Low · Aurora Casino",
        "A rising line and its reflection meet at A over an electro beat. Listen for the turn from D minor to D major.",
    ],
);

/// Hold That Note • Loobit Lock · Midway Arcade.
pub static LOOBIT_LOCK: Game = Game::new(
    "MUSIC_MN_LOOBIT_LOCK",
    include_str!("loobit_lock.score"),
    6,
    [1, 2, 2],
    Recording::new("32d04f2d", 35_441, 1_169_552),
    [
        "Hold That Note",
        "Loobit Lock · Midway Arcade",
        "The long A locks the first reel in place. Listen for the bass catching the tune beneath the drum and bass break.",
    ],
);

/// Chain Reaction • Party Rush · Midway Arcade.
pub static PARTY_RUSH: Game = Game::new(
    "MUSIC_MN_PARTY_RUSH",
    include_str!("party_rush.score"),
    7,
    [2, 1, 3],
    Recording::new("4332f62d", 82_696, 1_405_825),
    [
        "Chain Reaction",
        "Party Rush · Midway Arcade",
        "Three lights come on in a row. The last one stays lit as the Eurodance bass steps in between kicks.",
    ],
);

/// Bank Shot • North Star Pinball · Midway Arcade.
pub static PINBALL: Game = Game::new(
    "MUSIC_MN_PINBALL",
    include_str!("pinball.score"),
    6,
    [2, 1, 3],
    Recording::new("9250fae1", 35_441, 1_453_080),
    [
        "Bank Shot",
        "North Star Pinball · Midway Arcade",
        "A pop-punk guitar sends the ball up the ramp. The flippers trade the verse before a trapdoor turns D major into D minor.",
    ],
);

/// Three Bells • Lake Superior Pachinko · Midway Arcade.
pub static PACHINKO: Game = Game::new(
    "MUSIC_MN_PACHINKO",
    include_str!("pachinko.score"),
    7,
    [2, 1, 2],
    Recording::new("057d212d", 82_696, 1_405_825),
    [
        "Three Bells",
        "Lake Superior Pachinko · Midway Arcade",
        "Three bells fall over a hip-hop breakbeat at Lake Superior. The bass catches each bell and the last peg sends them back up.",
    ],
);

/// Nine Ears of Gold • Corn Roast · Fair Passport.
pub static CORN_ROAST: Game = Game::new(
    "MUSIC_MN_CORN_ROAST",
    include_str!("corn_roast.score"),
    6,
    [1, 2, 2],
    Recording::new("c13eaa55", 35_441, 1_027_788),
    [
        "Nine Ears of Gold",
        "Corn Roast · Fair Passport",
        "The pans pop three times for each row of corn. The bass flips the calypso rhythm back to the high pan.",
    ],
);

/// Fence Dash • Hay Slide · Fair Passport.
pub static HAY_SLIDE: Game = Game::new(
    "MUSIC_MN_HAY_SLIDE",
    include_str!("hay_slide.score"),
    6,
    [1, 2, 3],
    Recording::new("0cc41211", 35_441, 1_027_788),
    [
        "Fence Dash",
        "Hay Slide · Fair Passport",
        "Three quick turns launch an arcade chase. A low racing riff takes the corners under a long high answer.",
    ],
);

/// Top of the Midway • Giant Wheel · Fair Passport.
pub static GIANT_WHEEL: Game = Game::new(
    "MUSIC_MN_GIANT_WHEEL",
    include_str!("giant_wheel.score"),
    6,
    [2, 1, 2],
    Recording::new("a8914db5", 35_441, 1_027_788),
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
    6,
    [1, 2, 3],
    Recording::new("8fa57125", 35_441, 1_027_788),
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
    [2, 1, 2],
    Recording::new("51fe5ffd", 35_441, 744_261),
    [
        "A Pat of Butter",
        "Midway Quiz · State Fair",
        "Game show brass asks three questions, then climbs a step on every right answer.",
    ],
);

/// With the Grain • Barn Brushing · State Fair.
pub static BARN_BRUSH: Game = Game::new(
    "MUSIC_MN_BARN_BRUSH",
    include_str!("barn_brush.score"),
    6,
    [2, 1, 2],
    Recording::new("d18625b5", 70_882, 1_204_993),
    [
        "With the Grain",
        "Barn Brushing · State Fair",
        "The arena rock riff leaps up a fifth and drops a third. The bass and second guitar race the crowd to the finish.",
    ],
);

/// Steady Hands • Dairy Tray · State Fair.
pub static DAIRY_TRAY: Game = Game::new(
    "MUSIC_MN_DAIRY_TRAY",
    include_str!("dairy_tray.score"),
    6,
    [1, 2, 3],
    Recording::new("5bca6125", 70_882, 1_204_993),
    [
        "Steady Hands",
        "Dairy Tray · State Fair",
        "Jump with the funk bass just before beat three. The top note balances on C as the bass bounces down three ledges.",
    ],
);

/// One More Breath • The Last Note · Grandstand.
pub static GRANDSTAND: Game = Game::new(
    "MUSIC_MN_GRANDSTAND",
    include_str!("grandstand.score"),
    6,
    [2, 1, 3],
    Recording::new("3d9218c1", 70_882, 1_488_521),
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
    Recording::new("c835ac51", 35_441, 886_024),
    [
        "Hand in the Air",
        "4-H Quiz Pavilion · St. Paul",
        "The crowd raises a hand with each leap in the bubblegum pop chorus. After four answers even the bass puts its hand up.",
    ],
);

/// Three Little Taps • Camp Kitchen · Outings.
pub static CAMP_KITCHEN: Game = Game::new(
    "MUSIC_MN_CAMP_KITCHEN",
    include_str!("camp_kitchen.score"),
    6,
    [1, 2, 3],
    Recording::new("82af2e7d", 35_441, 1_169_552),
    [
        "Three Little Taps",
        "Camp Kitchen · Outings",
        "Three taps on the pot start a funk cook-off. The bass counts in the next order as the two cooks trade the tune.",
    ],
);

/// Bring It Back • Fetch · Partners.
pub static FETCH: Game = Game::new(
    "MUSIC_MN_FETCH",
    include_str!("fetch.score"),
    6,
    [2, 1, 3],
    Recording::new("537dd1f1", 35_441, 886_024),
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
    7,
    [2, 1, 2],
    Recording::new("06a496bd", 41_348, 1_364_477),
    [
        "Under the Chin",
        "Pet · Partners",
        "A bubblegum pop duet for two hands. A little skip passes to the bass before both hands play together.",
    ],
);

/// Hold That Light • Camera · Outings.
pub static VIEWFINDER: Game = Game::new(
    "MUSIC_MN_VIEWFINDER",
    include_str!("viewfinder.score"),
    6,
    [1, 2, 2],
    Recording::new("a60a355d", 35_441, 1_169_552),
    [
        "Hold That Light",
        "Camera · Outings",
        "Two shutter clicks launch a synth-pop chase. The camera freezes on D as the bass races through three different backgrounds.",
    ],
);

/// Watch the Float • Fishing · Outings.
pub static FISHING: Game = Game::new(
    "MUSIC_MN_FISHING",
    include_str!("fishing.score"),
    6,
    [2, 1, 3],
    Recording::new("9e3705f1", 70_882, 921_465),
    [
        "Watch the Float",
        "Fishing · Outings",
        "A quick tug sends the float up an octave. The bass climbs against the diving melody, then the low voice takes the line.",
    ],
);

/// Through the Ice • Ice Fishing · Outings.
pub static ICE_FISHING: Game = Game::new(
    "MUSIC_MN_ICE_FISHING",
    include_str!("ice_fishing.score"),
    6,
    [1, 2, 2],
    Recording::new("d7e22365", 70_882, 921_465),
    [
        "Through the Ice",
        "Ice Fishing · Outings",
        "Two taps send the flag up. The bass pushes ahead of the beat as the lower voice catches the hook.",
    ],
);

/// Follow My Lead • Town Festival · Stage.
pub static TOWN_STAGE: Game = Game::new(
    "MUSIC_MN_TOWN_STAGE",
    include_str!("town_stage.score"),
    7,
    [2, 1, 3],
    Recording::new("1136ff6d", 82_696, 1_405_825),
    [
        "Follow My Lead",
        "Town Festival · Stage",
        "The band shows the first two steps. The crowd answers over a four-on-the-floor dance beat, then takes the lead.",
    ],
);

/// Turning the Mill • Mill Model · Minneapolis Foundry Museum.
pub static MILL_MODEL: Game = Game::new(
    "MUSIC_MN_MILL_MODEL",
    include_str!("mill_model.score"),
    6,
    [2, 1, 3],
    Recording::new("5cf71249", 35_441, 886_024),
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
    6,
    [2, 1, 2],
    Recording::new("26207b4d", 35_441, 886_024),
    [
        "Tracing the River",
        "Flood Charts · St. Paul Civic Museum",
        "Four notes race down the chart against a climbing bass. The second river channel runs one step higher.",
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
