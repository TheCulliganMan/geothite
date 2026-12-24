//! Josie's itinerary shared by the pack compiler, journal and save migration.

/// Campaign marker for editions containing the photography trip.
pub const MANIFEST: &str = "northstar-friend-v1";

/// The Returning Current campaign, including the evidence board and lake trips.
pub const CURRENT: &str = "northstar-current-v1";

/// Beacon adds partner-assisted rescues, field discoveries and regional training.
pub const BEACON_V1: &str = "northstar-beacon-v1";

/// The second Beacon edition introduced The Last Note and the Fair Passport.
pub const BEACON_V2: &str = "northstar-beacon-v2";

/// The third Beacon edition revised Minnesota streets.
pub const BEACON_V3: &str = "northstar-beacon-v3";

/// The fourth Beacon edition revised Team ICE headquarters.
pub const BEACON_V4: &str = "northstar-beacon-v4";

/// The fifth Beacon edition revised regional encounters and local directions.
pub const BEACON_V5: &str = "northstar-beacon-v5";

/// The sixth edition updated the three trainer battle themes.
pub const BEACON_V6: &str = "northstar-beacon-v6";

/// Beacon's seventh edition adds field choices and neighborhood activities.
pub const BEACON: &str = "northstar-beacon-v7";

/// Campaign marker for the battle, field and investigation revision of Beacon.
pub const POLISH: &str = "northstar-polish-v1";

/// Campaign marker for the first thirty Lake Country lessons.
pub const LAKECOUNTRY_V1: &str = "lakecountry-moves-v1";

/// Campaign marker for the sixty Lake Country lessons.
pub const LAKECOUNTRY: &str = "lakecountry-moves-v2";

/// Campaign marker for the revised Minnesota trails and their discoveries.
pub const TRAILS: &str = "northstar-trails-v1";

/// Editions where the stamped bluff photograph serves as the Gym voucher.
pub const VOUCHER: &str = "northstar-voucher-v1";

/// Headwaters reserves the unchosen starters for the return from Ely.
pub const HEADWATERS: &str = "northstar-headwaters-v1";

/// Coastal maps and the matching inherited Headwaters save policy.
pub const SHORES: &str = "northstar-shores-v1";

/// Published Shores archive and content identities, standard then hosted.
pub const SHORES_PAIR: [(&str, &str); 2] = [
    (
        "5c58497628cb82855a57bfa0b4003b95b102e864a32cb6d7290b8b129f0e95cd",
        "e8ff000c6027871d300343752d7016b10a98a0fce1e0a01079364e1c6562d8dd",
    ),
    (
        "c8b25ff92c9a7951c4d7f81deeb2d0a310dc2b997781b17bd09cd5646080dac0",
        "e2615e4cb2c9645031129f28627afe0b1ea2a4d501b29f696797e854e5af7f6a",
    ),
];

/// Published Headwaters archive and content identities, standard then hosted.
pub const HEADWATERS_PAIR: [(&str, &str); 2] = [
    (
        "0551402e233a6e4ceeb2851395b7ee40c3a519395c99f7c6c1cf197e6d4b92b0",
        "ce36c693da0686c07df002f2ef9443b2c61504b91248603fd6e89911f4550571",
    ),
    (
        "600859633945d5a621d46ada30f6f5d1e75d579b1c8defb020d0b838ba0882d0",
        "af9706d942b7d7c281abf8b14fdb8d34862c7cdc00f8f79821badd96faf36489",
    ),
];

/// Voucher archive and content hashes, standard followed by hosted.
pub const VOUCHER_PAIR: [(&str, &str); 2] = [
    (
        "c127222b0e30badb2f234368c68481c5f1673345da8f3192e84a01e93021090a",
        "87cb2e2337a092aa2b6b2032623186bd78dfe325899e62ffb8d0e38b273b6d89",
    ),
    (
        "9b81d02037fa1867df4ab200096c8aca4542a375621f533cb849857a1d21c0ed",
        "4070888f5940fdd77cdf3cc7d0f1d6a20ca7d4ed558e81e109645fa75a892b9e",
    ),
];

/// Trails archive and content hashes, standard followed by hosted.
pub const TRAILS_PAIR: [(&str, &str); 2] = [
    (
        "f610184222fe6a60a61600b30515e7f3c27ea344f0c6126715db1c9e0e1d24b4",
        "b0b65071b1dc2b0a1d412f32b681ac0b6f92fe537bf55f28a63a5d48261c52b5",
    ),
    (
        "e7d93b100677ee0c3b2884f8267871cea319476fe138908e4acc2d69bd14fc74",
        "6353becd50c3e6469e8ca656da99bfa744f768bb71ff30f0232a02c07126a986",
    ),
];

/// Second Lake Country archive and content hashes, standard followed by hosted.
pub const LAKECOUNTRY_V2_PAIR: [(&str, &str); 2] = [
    (
        "eebb8f35f5a56b86e2bb1d9cf2430908bb7b97b1711f2f7830b02845fbc32714",
        "419e0e0475a77f70b2919f8a91c033b63528da6885ae5cc9768cf5e86e03dff5",
    ),
    (
        "85e706aee9206cf8fc1d59d9ed12925ec125139d111aa3fa30be4be940d7e39d",
        "a12852c42e58b22ae0c68c4f329aab90e7c3befc4719503234e2f02b7fa627cc",
    ),
];

/// First Lake Country archive and content hashes, standard followed by hosted.
pub const LAKECOUNTRY_V1_PAIR: [(&str, &str); 2] = [
    (
        "80d99d09929c5b352c84fc5bedbd1ce5b8500da5485081096f47f49f75b1b725",
        "fde2c2e6f990bc67ed524972e14f698d781365ff5615e199207b43932b33cfde",
    ),
    (
        "c449c3b565593abcad5f107b3620646eb6ba72541504c9e779e003d2560e5d8a",
        "9b8f883eda5c44126960871f8dbb2ca60baa67d9a1856ac7fabf3f049df5bb23",
    ),
];

/// Polish archive and content hashes, standard followed by hosted.
pub const POLISH_PAIR: [(&str, &str); 2] = [
    (
        "2aed5b550978cf0c2a2657e17e54557795cf832ea3d5e67e60b8c279b7658465",
        "2b4590c72f41115483ce15439a15999965400103b745c678c70262bc7f0bff1e",
    ),
    (
        "76b35964f65275a9cb4635070f863c54e4f6ea55cf4d47e6a7457f7cc316b82c",
        "6a5c4fd95eef8b01004bd3e35263f9f6a8bccc79a4ceec60ae3d85c62af48f97",
    ),
];

/// Seventh Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V7_PAIR: [(&str, &str); 2] = [
    (
        "f4ca4a9041e978ac862ddfae33a5976aae3ed82f2d496758c878607b1d1f237b",
        "e06d129d8289c87e5903f82de4409821b07267be8f021655e423febf6c56512e",
    ),
    (
        "dc1906bcdeda57fa2afcb2187e0bdfcc7a19104196aa71841c23b9c634eacdae",
        "6857c022d3d9b27b48a11f7a6f6ec13708de5dd0ef323710bbb886b781af8ea6",
    ),
];

/// Sixth Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V6_PAIR: [(&str, &str); 2] = [
    (
        "a5f6263cf5441e7fd6f9cbbbc2a630e18d11887aa37f9a2d92f836c23fa3e12d",
        "31e8beb8427edc897cb7f99f447e7cfbd0bef10830f55aa0624118e44e426633",
    ),
    (
        "14704f11ea9ecaeacbb3233b9d3c65885c2e63a390a0d9577bcfc8d68c56c1ad",
        "6ec7a0f6b74a8cee322ed51fa8423e5dba7aaf73fc8af7914ea7ee70f0c43598",
    ),
];

/// Fifth Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V5_PAIR: [(&str, &str); 2] = [
    (
        "117485a8995c7c3e6cc99626392d7b9fb53001d281928389fd62c5bbf521211a",
        "0bd4ba500f1e26ceb9308ec6e24ce822bf074f15464e021aec7cc0607027a1cd",
    ),
    (
        "4e8b255ecba0c0950e540b81d90f81f28216a98ea49285bbbb18e362011d354f",
        "84e2aa326d5cf706cbe2b0cbef106f7880bdfaf0c3d63fb49d56b37866408f92",
    ),
];

/// Fourth Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V4_PAIR: [(&str, &str); 2] = [
    (
        "d95f7d7a6b29e7f68cadcccaf03d1a647bb5729c3a4e13387e557133eb56ea82",
        "e67b0c8cd3c434c079c4bd2edd4d4fd8dcb85798b1551d828fc1499fee2e24c6",
    ),
    (
        "92d6b3aab93a0702898397bd8ffa85b953051e5af4d5f8f1579ff747146f855f",
        "25383253cd2bd3e715b0ace4ae6ebacf24196489dca7460a5e6bdb1a08033892",
    ),
];

/// Third Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V3_PAIR: [(&str, &str); 2] = [
    (
        "45f7c52059d4fd22a9d3efe546f88575224f8656127bdd32e565f494eeaa7df9",
        "cf35350a03f0089a0efc969d884040591018fa92800fec0f6f2f6dce7d882351",
    ),
    (
        "1c0775a86d6d000bb2e5c418b3f155c73809902ec707a651b92c296a6df1ec62",
        "69f2095d612a1d66ef2fc4aaf26c563b46c7f7045c2fd7eb26b68ba8f022c3dc",
    ),
];

/// Second Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V2_PAIR: [(&str, &str); 2] = [
    (
        "f61d7f2146639769c1ba054be3b30d792a65de154cefd733a6b0456421f87147",
        "9a4e150241099b23d0115098196bf91faa0d3af1cfc26eac975cbad733b25081",
    ),
    (
        "78e37633580ebf4860f6c112d82331529d66f97dd5b949411753bd29d0476dee",
        "7ecc5d212c49500efc132916c04a736b70c0ca7a9beb6545bef1501c77077138",
    ),
];

/// First Beacon edition archive and content hashes, standard followed by hosted.
pub const BEACON_V1_PAIR: [(&str, &str); 2] = [
    (
        "70e0e6c3319819ecac4d731e93372977a35ab99c19193785f41314813833b583",
        "7bfe66302918518bc13e591d1e5456c4a96b46b12a7852aa053a91e368e16042",
    ),
    (
        "2ce6410520781986c318feb35178ad384425b04ace9f9433e69530948193d903",
        "770f374205b4674bdf3f6715671380269d1a508c9d18ad297c29ae8dbbb513ad",
    ),
];

/// Returning Current archive and content hashes, standard followed by hosted.
pub const CURRENT_PAIR: [(&str, &str); 2] = [
    (
        "dcce7871942ee1957712ee4926adb588140585306d64c42d2d2b71ade26b9238",
        "bb80d281a634fabc10c5a2b7c9609b9955a64f3611b1435633b11b1390e248ba",
    ),
    (
        "01b7acb4d9a571ed0831af1289ba3911e7e155bf6efbbd53b0a3313a5b7ff199",
        "ae1b17ece892cbe79202ced0611d93636d08c5a787a03988d8fa3a9fd7d28dd6",
    ),
];

/// Daybreak v01 archive and content hashes, standard followed by hosted.
pub const DAYBREAK: [(&str, &str); 2] = [
    (
        "985a403e8eb1d9b39dd7a6dcad6101525f07d7bfe01a5c60a9aeb2e00127d85b",
        "d7b53edafe05a1ec198825daa575776a22988f4f2017ade948d2f4c94aeca5e9",
    ),
    (
        "37c09869f59642c1df8e843396453a18ba91c13d2479bc0f2d3f7700de4d1215",
        "977eeb67e03fbc7291346551dd79fa4cd1af2195e19e4faf22341582dccf7d46",
    ),
];

/// Cadence v01 archive and content hashes, standard followed by hosted.
pub const CADENCE: [(&str, &str); 2] = [
    (
        "318d45364af8205b0cbc179bf04f41228d8f491da97df3aa1ee91dd545ecea7a",
        "c856e5d03d0ecb7c5408e875f4e71804e887a6885d0df5e5ecc34b0c9215ef95",
    ),
    (
        "2f1ee1277981303376091290d52caf0a362026cfca8f223cf80b52bdfdb77cd0",
        "0d1ff8014cad95443ad3fe43935a89e6352e0b45160631b82f5dea3d54847d5d",
    ),
];

/// Finale v01 archive and content hashes, standard followed by hosted.
pub const FINALE: [(&str, &str); 2] = [
    (
        "dc534fb51331203a9a39a7fc2aad07c884256b9c70dafce9bab6d5e26eeaf545",
        "182dd7c6020b9b2716cd0c9965e074a7fa290652d4414257635dda5e8f90d9bc",
    ),
    (
        "38c01d7566562789ee8f0b8e55973e1517002b88e33707984d655c98a79a45d7",
        "fbc43e9dc193bf40cd43e29cf59446b4ec6ac19a5bdcdceacd35c6fe72856bdd",
    ),
];

/// Crescendo v01 archive and content hashes, standard followed by hosted.
pub const CRESCENDO: [(&str, &str); 2] = [
    (
        "e4b8f63d4747e06092fe4ad1374e46ffd8a3f676ab427aa09f7366050d81d1cb",
        "faa9e36ce8a462a42ad9cc8ed6da2dccb2b0597a569859704777a1468c4bcceb",
    ),
    (
        "a7ffb3a304392f56bf112da22481db21865cd92983cb740791bcea88e44d3bd8",
        "430618db901fbf9e908559a455e3b205568b840ffd7814fbe7741603419db9dd",
    ),
];

/// Encore v03 archive and content hashes, standard followed by hosted.
pub const ENCORE: [(&str, &str); 2] = [
    (
        "c23cf206616fb22f5539f38959ddd5a617dda6d53f4c6bec5fc550a0aaab959b",
        "eba7ef68619fc8339b9d593e13a5ee1a14d1187b5d085a3ae300269235976bef",
    ),
    (
        "4ba622c3cb5e701ddce0de15b0ea850ada58a5caf5ed57d53bbcdaa15683ccd8",
        "b8bc881c8c160c0d80cc75625d3f97ca1f48153b8f9fe3df7a09583a4b029113",
    ),
];

/// Overture v01 archive and content hashes, standard followed by hosted.
pub const OVERTURE: [(&str, &str); 2] = [
    (
        "431d3b258c8a524d00de9e941abf40fea1c35ba8c98eb808c3b9dd046a7bc17f",
        "4eaa179632fe21f74fd6242af4bb84f3d14bd0f0d52f27fdd4ee4ce9343e1e78",
    ),
    (
        "47c79468fb9d3be09b1c35b988976c63620d21324bbd2e81436fec2666e96499",
        "39c757bf587d5c67b39248ba73bb4c8b274732b1b65a99db332854d55611a2e1",
    ),
];

/// Halls v01 archive and content hashes, standard followed by hosted.
pub const HALLS: [(&str, &str); 2] = [
    (
        "0f576f1f0bff91942240ebf432e8777ded04a25237c2a07751a43deeede10b93",
        "201d148a9997709c89a30fac07b2aeddbf9b4ce2d86f19e001e064ed799684c3",
    ),
    (
        "e52dd06de834243c6fac7d0573103ce233618032977029c9d49f25fc44e654c3",
        "5913b17482978ebc7c40dc8a9603f7be98b20131513907511011f069631fe727",
    ),
];

/// Lifeline v01 archive and content hashes, standard followed by hosted.
pub const LIFELINE: [(&str, &str); 2] = [
    (
        "b49642fd92d9a44b55cc98d69fc857298c7cf2cd0eeaa3e7fd0dd91a21d79c9c",
        "29d6697f24f15d8cdf8daac27808272e194a885dab947739b4270f08baf2fc0d",
    ),
    (
        "4842e5648fea2ad5ce22cbbad9847669444ca04287d4d764a954fd6efe917ae4",
        "64b0a084883f1dba2ac8b781ed66cf11af1e57298d410b9ef895c800f7442ad3",
    ),
];

/// Curtain v01 archive and content hashes, standard followed by hosted.
pub const CURTAIN: [(&str, &str); 2] = [
    (
        "87003f433de086ce71522ebdb508448fa4bd885e13d19ee169c93f4cf2a93239",
        "7825e6d68b6db9a5c1693d8d8d0fb8f856fc016229c7f1881097250e7afd87c7",
    ),
    (
        "c6a9bb67bc7f02e323fc434ab553bb4defc7e93887d6005f1a05b903af321608",
        "d33af33605d50b51331b12ead5c9f42eb6a722f5246692648f3ac7cdb141913d",
    ),
];

/// Nightfall v01 archive and content hashes, standard followed by hosted.
pub const NIGHTFALL: [(&str, &str); 2] = [
    (
        "60f9831a866443bf809933aedc98a10acd8c17b0362100bfefb22d9ce2ed5864",
        "37301459c4864ec77ecb9ff71a450d2e9877e31fc888b0d797527391a903c5c4",
    ),
    (
        "aba542846ff5d8ca9a63101e95ae804f36f642ac2c4088f454d25a203e81a4ed",
        "ffb611652be5ecb0a9ab254e276f051f1732ef9caa28dd2c13447ba7799ed4cf",
    ),
];

/// Voices v01 archive and content hashes, standard followed by hosted.
pub const VOICES: [(&str, &str); 2] = [
    (
        "c01bbd69e450e80a56437692c50e2fb89eb085499ea72112b247614adcefd11e",
        "237fe91a2aa09b35399b80051e35e1ca1325a0da66de36bbdbfdd5ee64419d91",
    ),
    (
        "bfd00899f458f0afc1eff601cdf2247ccdbb2277413507c6346fd9d753c28a3d",
        "f04111da6e78815101f3583b9a8095e4cb8f5502633017b46c3a235ce2e212d7",
    ),
];

/// Field Notes archive and content hashes, standard followed by hosted.
pub const FIELD_NOTES: [(&str, &str); 2] = [
    (
        "89a923f0fcbf2c6a9c9f6afdd3dd6a148608f135be811dc3390ea2b321d58329",
        "0bf91cc692711872f1571a869fae4e071dd22d2d9e0309e677e179568626aedc",
    ),
    (
        "8dcb51616eb7ff04a804d6f041a2e6c530f3e893134c2f21e2ba1de460f17591",
        "595ad74a12cb00118298fcb1ba1180cb18e04f2d9a8a2d1cab22fcae21f80df0",
    ),
];

/// Route 1 practice edition, standard and hosted archive/content identities.
pub const ROUTE_ONE: [(&str, &str); 2] = [
    (
        "388d72402c96a69a4754e65e32df5f9e9a8790f016c819db968f4caacf490fed",
        "07365cb1dae5a69f4afc4da92f54361bcc0f1bf641dc5654551b86349e7b659a",
    ),
    (
        "6a163f989852d60c00aa4f27d45648a76cd016408ce64e40786ab74976d16a82",
        "5a2063f3783db9999297f8c6e5a50d76e271b2cdfa0711e4d5909d92c813e7ad",
    ),
];

/// First Light archive and content hashes, standard followed by hosted.
pub const FIRST_LIGHT: [(&str, &str); 2] = [
    (
        "84e9f18b99e6ac786f452a76ae3a3df369b59c116f3f9ac4adef932074257d45",
        "1d2b5332609bd43e924ebd7fb444ae1e2830d3b3f53ba9b83e0c73116a51457e",
    ),
    (
        "875b643bdc0a82d516c6fa91c843565cbb92c01ec3e70ffb63a9a57387a5a71f",
        "c474d6a5af98decbd759bda3a317dbb31eb1332da4eac19431eee220e3cf4c5c",
    ),
];

/// Ice-Out archive and content hashes, standard followed by hosted.
pub const ICE_OUT: [(&str, &str); 2] = [
    (
        "e60646aa7f93e86238edd5b5509d219418bd24992b107c88ce2fcf3707719eb9",
        "f16ae29edc8e40051cda12c2a5c79c0ae7cbe38bdec2661a53cc6d58153460bf",
    ),
    (
        "f772a979ebbda7ae1af000496c2e8babd3fd048a61fe356ea4dde8a1cbcaece7",
        "4bbd8c3cee982980e867e540567dbf7bf6a05c7b903cfd5bfd9ee5b5f2e5d26b",
    ),
];

/// Friend archive and content hashes, standard followed by hosted.
pub const FRIEND: [(&str, &str); 2] = [
    (
        "6fdd6f6c84b8f311c43b49b01c648363319174016a39d14c441b0f0e7fef1dd5",
        "5532d157b50a622eb6a1311cf476e9e83d81fc06a926792a56d5b5387d4eaa75",
    ),
    (
        "f613e8b5bf55b296465d6e1f264cc2863c7756f12d586af3a93b3994a7ff1cf3",
        "e326d6ac60d287f0e20f71499442171c22a259d74101fbd69826c11b4c8499f2",
    ),
];

/// Friend with all Lakelight lessons, standard followed by hosted.
pub const FRIEND_V02: [(&str, &str); 2] = [
    (
        "b05114be0d16e54a44b1f8176972a320334a2864e76a16ed48535e3e9c42ec86",
        "0abdaa2458d29c1b2c0879413c365302cd53c24730f4495008942f33036040a8",
    ),
    (
        "209d5e36f9192e81777bd819021499a29cf8f9234ab938881404fa1b2faf4654",
        "77036fa5215c1e8f1eac19ac19952b1880cb00c89e379353a4fd93213f104acf",
    ),
];

/// Live Harbor Lakelight archive and content hashes, standard followed by hosted.
pub const LAKELIGHT: [(&str, &str); 2] = [
    (
        "75a5c55a4c1ce7d6d784802aaf111bfc2f8e7fbd549afe4b8542cb0deb11f296",
        "4ef2917324728a21a764ffd4679d5a862075f8b45328ae868a9485e2eb822e44",
    ),
    (
        "c2b942d2ba47af998a7a26d97a7cdd644057e7470293b172f05e1ea28e5fd37d",
        "f61cdb320741883f9dc019c7f6642a01dfc78b472a0debf781024f3cbd4e66bb",
    ),
];

/// Original Route 1 trainer wins. Any two qualify, including earlier victories.
pub const PRACTICE: [&str; 3] = [
    "EVENT_MN_R01_TRAINER_01",
    "EVENT_MN_R01_TRAINER_02",
    "EVENT_MN_R01_TRAINER_03",
];

/// The first two stops are conversations. The last six are team battles.
pub struct Stop {
    /// Stable label shared by every starter variant.
    pub name: &'static str,
    /// NPC object and interaction script on the native map.
    pub actor: &'static str,
    /// Completion event, set only after the conversation or victory.
    pub done: &'static str,
    /// Additional campaign milestone required to accept this match.
    pub milestone: Option<&'static str>,
}

/// Visit order. Only the bluff match is required for a badge.
pub const STOPS: [Stop; 8] = [
    Stop {
        name: "Trail",
        actor: "MN_FRIEND_TRAIL",
        done: "EVENT_MN_JOSIE_MET",
        milestone: None,
    },
    Stop {
        name: "Nelson",
        actor: "MN_FRIEND_NELSON",
        done: "EVENT_MN_JOSIE_FARM_VISIT",
        milestone: None,
    },
    Stop {
        name: "Farm",
        actor: "MN_FRIEND_BLUFF",
        done: "EVENT_MN_JOSIE_BLUFF_WON",
        milestone: None,
    },
    Stop {
        name: "Prairie",
        actor: "MN_FRIEND_PRAIRIE",
        done: "EVENT_MN_JOSIE_PRAIRIE_WON",
        milestone: Some("EVENT_MN_GYM_1_DEFEATED"),
    },
    Stop {
        name: "Lake",
        actor: "MN_FRIEND_LAKE",
        done: "EVENT_MN_JOSIE_LAKE_WON",
        milestone: Some("EVENT_MN_GYM_4_DEFEATED"),
    },
    Stop {
        name: "Harbor",
        actor: "MN_FRIEND_HARBOR",
        done: "EVENT_MN_JOSIE_HARBOR_WON",
        milestone: Some("EVENT_MN_GYM_7_DEFEATED"),
    },
    Stop {
        name: "League",
        actor: "MN_FRIEND_LEAGUE",
        done: "EVENT_MN_JOSIE_LEAGUE_WON",
        milestone: Some("EVENT_MN_GYM_8_DEFEATED"),
    },
    Stop {
        name: "Home",
        actor: "MN_FRIEND_WINONA",
        done: "EVENT_MN_JOSIE_HOME_WON",
        milestone: Some("EVENT_MN_LEAGUE_CHAMPION"),
    },
];

/// Returns the current stop, keeping the last one available for rematches.
pub fn current_stop(has: impl Fn(&str) -> bool) -> usize {
    STOPS
        .iter()
        .position(|s| !has(s.done))
        .unwrap_or(STOPS.len() - 1)
}
