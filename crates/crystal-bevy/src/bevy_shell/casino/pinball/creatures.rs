//! Two poses for each of the three evolution lines on the pinball table.

use crate::bevy_shell::northstar_lcd::{Ink, Screen};

pub(super) const NAMES: [&str; 6] = [
    "LOOBIT", "YODELOON", "CINDORE", "PELLETOR", "POUCHID", "SLIPPERINA",
];

// A pair of scanlines per row keeps the two poses registered on the same
// 22×18 light. Dots and the unpainted ends of the rows show the glass below.
type Portrait = [[&'static str; 2]; 18];

// The air sac balloons as Loobit flicks up its barred wing.
const LOOBIT: Portrait = [
    ["",                         "........####"],
    ["........####",             ".......#accbd#"],
    [".......#accbd#",           "......#cw##dbd#"],
    ["......#cw##dbd#",          "..####da#w#ad#"],
    ["..####da#w#ad#",           ".#acbbda###ad#....##"],
    [".#acbbda###ad#",           "..###dd#waa#d#...#ca#"],
    ["..#####waaabd#",           "....#waaaacc###.#abd#"],
    [".....#waaaacb####",        "...#awwwaaaccbd#abbd#"],
    ["....#awwwacc#bcbd#",       "..#awwwaaaaacb#wccd#"],
    ["...#awwaaacc#addcd#",      "..#awwaaaacccb#acbd#"],
    ["...#aaaccccb#bacbd#",      "..#aaaaaaccccb#dbd#"],
    ["...#accccccb#dwaabd#",     "..#caaccccccb#abd#"],
    ["...#bcccccbca#dbcaad#",    "...#cccccccbbaca#"],
    ["....#bbbbbcaaa######",     "....#bbbbbcaaacb#"],
    [".....###ccaaacb#",         ".....###bcccb###"],
    [".......##b###d#",          ".....#cd#####bd#"],
    ["......#cb#..#bc#",         "....#bb#.....#bc#"],
    [".....####..######",        ".....##.......##"],
];

// A rising call, with a second trail of ghost fire behind the wing.
const YODELOON: Portrait = [
    [".......#####",             ".###..#####"],
    [".....##cbdbd#",            "..#ac#bcdbd#"],
    [".####da#w##dd#",           "...#ba#w##dd#"],
    ["#acbbbd###add#",           ".##..#a###dd#.....ac"],
    [".######aac#bd#....ac",     "..#cc##ac#bd#....cb.a"],
    ["........#c#wd#...cb.a",    "...####cc#wd#...cb..c"],
    ["........#b#ad#...b..c",    "......#ac#ad#..#db#.v"],
    [".......#ac#d###...bv",     ".....#aw#d##..#acb#.p"],
    ["......#awc##bcb##..pv",    "....#aww#db###acbd#..v"],
    [".....#awwa#daabbd#.bp",    "...#awwc#bacaa#abd#.c"],
    [".....#bccb#bdacabd#c",     "...#bcbb#dcbbwabd#..b"],
    [".....#waaw#vbdawbd#v",     "...#waaw#vbcaabd#..pv"],
    ["......#vvbc#vpbawbd#b",    "....#vvbcc#vvpb#..bc"],
    [".......#bawac#vpcbd#c",    ".....#baawac###..c"],
    ["........##bccb###vd#",     "......##bccb#"],
    [".........#d###d#.##",      "......#d###d#"],
    [".......##b#..#b#",         "....##b#...#b##"],
    ["......####..#####",        "...####.....####"],
];

// Cindore's molten seam opens when it throws both fists up.
const CINDORE: Portrait = [
    ["............##",           "..........##"],
    ["...........#g#",           ".....o...#yg#..g"],
    ["..........#go#....o",      "........#ygo#"],
    ["........##yoor#",          "..g....#ygoor#....o"],
    [".......#wh#grr##",         "......##h#gor##"],
    [".....##ihff#r#ih#",        ".###.#wihf#r#ih#.###"],
    ["....#whfffih#hff#",        "#wih#ihffihf#hff#ihh#"],
    ["....#hffhff##ffef#",       "#hff#hffhff##fef#ffh#"],
    ["....##w####ww#eff#",       "#ffe##w####ww#ef#eff#"],
    ["...#r#ww##ww##hff#",       ".##r##ww##ww##hfo###"],
    ["..##oo######og#fe##",      "...#go######ogyof#"],
    [".#ih#ogorrggor##ihh#",     "....#yggorggyg#hf#"],
    ["#whff#rgoyor#ih#ffh#",     "....#royyyyo#iihf#"],
    ["#hffe#ff#r#ihff#eff#",     "....#hff#o#ihfff#"],
    [".####ihff#fffe######",     ".....#hff#fffe##"],
    ["....#hhe#####ihh#",        "....#ihh#####ihh#"],
    ["...#ihff#...#ffhf#",       "...#ihff#...#ffhf#"],
    ["...######...######",       "...######...######"],
];

// Pelletor's round furnace flares white as its gauntlets come forward.
const PELLETOR: Portrait = [
    [".........#####",           "....o....#####...o"],
    [".......##wggqz#",          ".......##wyyqz#"],
    [".....##iqgoqzz###",        "..g..##iqyggzz###..g"],
    ["....#wqz######wiq#",       "....#wqz######wiq#"],
    ["...#wqz#wiqqqz#qzz#",      "...#wqz#wiqqqz#qzz#"],
    ["...#qze#qqqzzz#e#iq#",     ".###qze#qqqzzz#e#iq#"],
    ["...#ze##w###ww##qzz#",     "#wiqze##w###ww##qzz##"],
    ["..###qz#w##ww#z#zee#",     "#qqz#qz#w##ww#z#zewiq#"],
    [".#wqz#z#####z#iq#z##",     "#zzeg#z#####z#iq#zqqz#"],
    ["#wqzz#g#gyyg#qzz#wiq#",    "#e#yg#gywyyg#qzzgy#ze#"],
    ["#ze##g#grrrog#ze#gqz#",    ".#wq#ygrrrrog#ze#gqi#"],
    [".#wqz##oogggo###go#e#",    "#wqz#yooyyyyo###y#qzz#"],
    ["#wqzz##rgyygr#iwqzz#",     "#qzz#ygywwwyg#iwqzze#"],
    ["#qze##z#oggo#z#qzze#",     ".####zz#gyyg#z#qz###"],
    [".###.#ze####ze####",       ".....#ze####ze##"],
    ["....#iqz#..#wiqz#",        "....#iqz#..#wiqz#"],
    ["...#wqzze#.#qqzze#",       "...#wqzze#.#qqzze#"],
    ["...#######.#######",       "...#######.#######"],
];

// The two sides of the bud unfurl to show the slipper blossom's smile.
const POUCHID: Portrait = [
    ["",                         ".........#####"],
    [".........#####",           ".......##wwwww#"],
    [".......##wwwww#",          ".....##wwyyggww#"],
    [".....##wwyyggww#",         "....#wwygwwwwgw#"],
    ["....#wwygwwwwgw#",         "....#ww###kwllw#"],
    ["....#ww###kwllw##",        "....###nkj##wlw#..##"],
    ["....###nkj##wlw#j#",       "......#gggyg##l#.#kj#"],
    [".....#gggygg##l#kj#",      "..##.#gyyyyygg#.#wkj#"],
    ["....#jgy#yy#gg#ukj#",      ".#ku#yy##yy##yg#ukjn#"],
    ["...#k#gy#yy#gg#wkjn#",     ".#wk#yyyyyyyyyg#kjjn#"],
    ["..#uk#gyyyyyg#wkjjn#",     ".#jk#ytg####gty#jnn#"],
    ["..#kj#ygt##tgwkjjn#",      "..#jn#gy#tt#yg#jnn#"],
    ["..#jjn#gyygg#kjnnn#",      "...#jn#gyyygg#jnn#"],
    ["...#jnn#ggg#jjnnn#",       "....#nn#gggg#nn##"],
    ["....##nn#gg#n####",        ".....###oggo###"],
    [".....###o##no##",          "....#yg#####gy#"],
    ["....#yg#...#gyg#",         "...#gg#.....#og#"],
    ["...####.....####",         "....##.......##"],
];

// Slipperina lifts the white petals and balances on one orchid slipper.
const SLIPPERINA: Portrait = [
    [".........####",            ".........####"],
    [".......##lmwm#",           ".......##lmwm#"],
    [".....##mlwlllm#",          ".....##mlwlllm#....##"],
    ["....#mmmmmmmllp#",         "##..#mmmmmmmllp#..#wl#"],
    ["....#ppp###mmllp#",        "#wl##ppp###mmllp##wlm#"],
    [".....#v#mlwm#mmpp#",       "#mlw#v#mlwm#mmpp#wlm#"],
    ["......##ml#m#n###",        ".#mlw##ml#m#n###wm#"],
    ["....##sc#mm#ns##",         "..#mlsc#mm#ns##mm#"],
    ["..##lm#ns#pnscs##",        "...###ns#pnscs###"],
    [".#wlm#.#nssnn##mlw#",      "......#nssnn#....##"],
    ["#wlm#..#sn###..#mlw#",     ".......#sn##...##lm#"],
    ["#lm#...#sn#.....#mlw#",    ".......#ns####n#llm#"],
    ["#mp#....#snn###..#ml#",    "........#nssn##wmmv#"],
    [".##.....#s##n#m#..##",     "........#s####pppv#"],
    ["......##sn#.#nlm#",        ".......#sn#..####"],
    [".....#wl##m##wmm#",        "......#wl#m#"],
    [".....#lmmmp#.#pp#",        "......#lmmmp#"],
    ["......####...###",         ".......####"],
];

fn color(mark: u8) -> Option<Ink> {
    Some(match mark {
        b'#' => [16, 12, 37],
        b'w' => [255, 255, 246],
        b'a' => [186, 246, 255],
        b'c' => [89, 193, 255],
        b'b' => [53, 109, 195],
        b'd' => [34, 48, 100],
        b'v' => [96, 56, 185],
        b'p' => [164, 85, 214],
        b'm' => [220, 143, 255],
        b'l' => [255, 216, 255],
        b't' => [255, 118, 114],
        b'g' => [255, 182, 38],
        b'y' => [255, 235, 107],
        b'o' => [255, 111, 23],
        b'r' => [226, 46, 49],
        b'i' => [255, 204, 185],
        b'h' => [171, 146, 192],
        b'f' => [90, 72, 111],
        b'e' => [63, 33, 63],
        b'q' => [208, 119, 84],
        b'z' => [135, 63, 62],
        b'n' => [12, 83, 72],
        b'j' => [30, 161, 79],
        b'k' => [128, 225, 75],
        b'u' => [203, 255, 139],
        b's' => [34, 187, 159],
        _ => return None,
    })
}

pub(in crate::bevy_shell::casino) fn paint(lcd: &mut Screen, species: usize, cx: usize, cy: usize, pose: bool) {
    const CAST: [&Portrait; 6] = [&LOOBIT, &YODELOON, &CINDORE, &PELLETOR, &POUCHID, &SLIPPERINA];
    let Some(portrait) = CAST.get(species) else {
        return;
    };
    for (row, pair) in portrait.iter().enumerate() {
        let Some(y) = (cy + row).checked_sub(9).filter(|&y| y < 144) else {
            continue;
        };
        for (col, mark) in pair[usize::from(pose)].bytes().take(22).enumerate() {
            if let Some(ink) = color(mark)
                && let Some(x) = (cx + col).checked_sub(11).filter(|&x| x < 160)
            {
                lcd.rect(x, y, 1, 1, ink);
            }
        }
    }
}
