//! Small, recording-specific pickup adjustments for Minnesota playback.
//! The audio programs, canonical PCM and score clocks stay untouched.

/// Return stereo frame offsets with an exclusive end for the game and Explorer.
/// Only move both markers together, and only on a known full-length recording.
/// Custom mixes, trimmed versions and already adjusted loops keep their bounds.
pub fn playback_loop(
    id: &str,
    checksum: &str,
    frames: usize,
    start: Option<usize>,
    end: Option<usize>,
) -> (Option<usize>, Option<usize>) {
    let original = (start, end);
    let (Some(first), Some(last)) = original else {
        return original;
    };
    if last != frames {
        return original;
    }

    // Measured in the rendered stereo mix at 22,050 Hz. Rejoin the pickup
    // where amplitude and slope align more closely, leaving the downbeat in place.
    let pickup = match (id, checksum, first, last) {
        // Battles
        ("MUSIC_MN_NORTH_STAR", "51d1c69d", 94_509, 1_984_694) => 31,
        ("MUSIC_MN_RYAN_BATTLE", "4aba8671", 118_137, 2_835_277) => 6,
        ("MUSIC_MN_ADENA_BATTLE", "2ec1787d", 118_137, 2_835_277) => 3,
        ("MUSIC_MN_FRIEND_BATTLE", "ab6f3a79", 70_882, 2_339_104) => 2,
        ("MUSIC_MN_FOUR_FRONTS", "e17b3a39", 88_602, 2_037_856) => 5,
        ("MUSIC_MN_DARE_YOU_TWICE", "1ebbf2ad", 94_509, 1_984_694) => 114,
        ("MUSIC_MN_BLACK_ICE", "0a07f959", 53_161, 1_754_328) => 15,
        ("MUSIC_MN_SPARK_PLUG", "17f94c79", 118_137, 2_008_321) => 160,
        ("MUSIC_MN_TALL_GRASS", "dbd01101", 59_068, 1_712_980) => 124,
        ("MUSIC_MN_OWL_HOUR", "610920c9", 59_068, 1_712_980) => 13,
        ("MUSIC_MN_CAVE_BATTLE", "b62e9e8d", 59_068, 1_712_980) => 10,
        ("MUSIC_MN_FISHING_BATTLE", "fc777e51", 70_882, 1_772_048) => 8,
        ("MUSIC_MN_CANOE_BATTLE", "6d8aa359", 70_882, 1_772_048) => 34,
        ("MUSIC_MN_TREE_BATTLE", "3693f1b5", 59_068, 1_712_980) => 29,
        ("MUSIC_MN_WHITECAPS", "73d79c09", 106_323, 2_870_718) => 83,
        ("MUSIC_MN_SWITCHBACK", "d3efece1", 94_509, 2_740_768) => 23,
        ("MUSIC_MN_JACKRABBIT", "e0da0d61", 118_137, 3_425_960) => 49,
        // Routes
        ("MUSIC_MN_ROUTE_08", "01631589", 103_369, 1_757_281) => 87,
        ("MUSIC_MN_ROUTE_10", "f1e72201", 35_441, 1_169_552) => 7,
        ("MUSIC_MN_ROUTE_13", "d496da11", 94_509, 1_606_657) => 36,
        ("MUSIC_MN_ROUTE_14", "be6a2e8d", 97_463, 1_656_865) => 73,
        ("MUSIC_MN_ROUTE_16", "b76b1e55", 53_161, 1_329_036) => 12,
        ("MUSIC_MN_ROUTE_17", "bee7afd5", 59_068, 1_949_253) => 233,
        ("MUSIC_MN_ROUTE_18", "6bc76169", 44_301, 1_107_530) => 29,
        ("MUSIC_MN_ROUTE_20", "54795b65", 47_255, 1_370_384) => 70,
        // Towns
        ("MUSIC_MN_GRAND_MARAIS", "951967c1", 79_742, 1_129_681) => 22,
        ("MUSIC_MN_WINDOWS_AT_DAWN", "a6a17441", 48_731, 1_608_134) => 130,
        ("MUSIC_MN_RIVER_LIGHTS", "3a662b51", 48_731, 1_608_134) => 76,
        ("MUSIC_MN_CATHEDRAL_HILL", "63944469", 62_022, 1_302_456) => 35,
        ("MUSIC_MN_FIVE_SKIPS", "5ed2d479", 44_301, 1_461_940) => 53,
        ("MUSIC_MN_AFTER_HOURS", "60ba18ed", 59_068, 1_476_707) => 37,
        // Story, interiors and landmarks
        ("MUSIC_MN_FRIEND", "2849569d", 82_696, 1_571_216) => 5,
        ("MUSIC_MN_REED", "404e078d", 41_348, 372_130) => 96,
        ("MUSIC_MN_FIRST_PAGE", "b80c2cea", 44_301, 753_121) => 96,
        ("MUSIC_MN_LOOSE_ROCK", "c369a6b5", 35_441, 318_969) => 20,
        ("MUSIC_MN_FIELD_NOTES", "4d2b5df1", 39_871, 996_777) => 48,
        ("MUSIC_MN_ONE_MORE_STEP", "b36b2c01", 39_871, 1_953_683) => 174,
        ("MUSIC_MN_BLUE_SPARKS", "3173eaa9", 29_534, 1_329_036) => 63,
        ("MUSIC_MN_FIRST_MILE", "1f736dbd", 44_301, 1_107_530) => 135,
        ("MUSIC_MN_LIFT_BRIDGE", "d00263dd", 39_871, 996_777) => 82,
        ("MUSIC_MN_THIRD_SHIFT", "fa099355", 26_581, 1_089_810) => 20,
        ("MUSIC_MN_BUTTERCUP", "b0fcaf6d", 35_441, 886_024) => 37,
        // Activities and casino tables
        ("MUSIC_MN_BLACKJACK", "ddc6d489", 106_323, 1_169_552) => 21,
        ("MUSIC_MN_SLOTS", "3df682b5", 70_882, 1_204_993) => 112,
        ("MUSIC_MN_FISHING", "85b7cbe1", 62_022, 1_178_412) => 33,
        ("MUSIC_MN_FAIR_QUIZ", "befad5f9", 66_452, 1_182_842) => 46,
        ("MUSIC_MN_CAMP_KITCHEN", "9bf90e21", 59_068, 1_004_161) => 24,
        ("MUSIC_MN_ROULETTE", "9331c6c1", 124_043, 1_240_434) => 43,
        ("MUSIC_MN_PARTY_RUSH", "c6096619", 59_068, 1_134_111) => 57,
        ("MUSIC_MN_ICE_FISHING", "370df081", 118_137, 1_063_229) => 27,
        ("MUSIC_MN_PINBALL", "33465071", 70_882, 1_204_993) => 63,
        ("MUSIC_MN_MILL_MODEL", "d8d07f79", 66_452, 1_147_401) => 8,
        ("MUSIC_MN_TOWN_STAGE", "d9086201", 62_022, 1_042_555) => 46,
        ("MUSIC_MN_PAVILION", "e09fac55", 70_882, 1_346_757) => 48,
        ("MUSIC_MN_HIGH_LOW", "f283b81d", 59_068, 1_004_161) => 100,
        ("MUSIC_MN_PACHINKO", "44176eb5", 106_323, 1_169_552) => 15,
        ("MUSIC_MN_FETCH", "cac08355", 62_022, 1_054_369) => 110,
        ("MUSIC_MN_BARN_BRUSH", "fc900949", 70_882, 1_204_993) => 5,
        ("MUSIC_MN_LUCKY_DICE", "2de52409", 47_255, 1_039_602) => 115,
        ("MUSIC_MN_CARD_FLIP", "03794a21", 53_161, 903_745) => 7,
        ("MUSIC_MN_HAY_SLIDE", "04a95a91", 70_882, 1_204_993) => 98,
        _ => return original,
    };
    (Some(first - pickup), Some(last - pickup))
}
