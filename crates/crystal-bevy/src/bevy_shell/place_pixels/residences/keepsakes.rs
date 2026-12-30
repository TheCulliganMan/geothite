//! Small objects from the households' own stories. Each shelf is 32 × 16
//! native pixels. Empty space in the Winona magnet strip exposes the fridge.

const KEYS: &[u8] = b"#othwsbglraykmpd";
pub(super) const INKS: [[u8; 3]; 16] = [
    [46, 31, 52], [107, 54, 54], [172, 89, 49], [232, 159, 88],
    [255, 245, 201], [148, 217, 220], [43, 72, 110], [33, 94, 78],
    [114, 172, 75], [199, 51, 50], [245, 115, 53], [255, 211, 91],
    [142, 124, 138], [54, 146, 151], [245, 142, 131], [93, 59, 101],
];

#[derive(Clone, Copy)]
pub(super) enum Scene {
    Art, Bottles, Canoe, Clay, Clock, Family, Fish, Garden, Hearth, Lake,
    SawtoothEast, SawtoothWest,
    Letters, Magnets, Maps, Mending, Net, Prairie, Press, Quilt, Rails,
    Tea, Wheel,
}

struct Panel([[u8; 32]; 16]);

impl Panel {
    fn stamp(&mut self, x: usize, y: usize, lines: &[&str]) {
        for (row, line) in self.0[y..].iter_mut().zip(lines) {
            for (pixel, mark) in row[x..].iter_mut().zip(line.bytes()) {
                if let Some(i) = KEYS.iter().position(|&v| v == mark) {
                    *pixel = i as u8;
                }
            }
        }
    }

    fn ledge(&mut self) {
        for y in 0..16 {
            for x in 0..32 {
                let grain = (x + y / 7) % 8;
                self.0[y][x] = match y {
                    0 | 15 => 0,
                    1 | 12 => 3,
                    2 | 14 => 1,
                    11 => 2,
                    13 if x == 3 || x == 28 => 11,
                    13 => 2,
                    _ => match grain {
                        0 => 1,
                        1 => 3,
                        _ => 2,
                    },
                };
            }
        }
    }
}

const POT: &[&str] = &[
    "..gg....", ".glg..gg", ".gllgglg", "...glgg.", "gg..g...", ".glgg...",
    "..ggg...", ".#wwww#.", ".#rssr#.", "..#rr#..", "..####..",
];
const CUP: &[&str] = &["..w...", ".h....", "..w...", "####..", "#ws###", "#mm#.#", "#####."];
const BOOKS: &[&str] = &[
    ".###..", ".#m###", "##m#r#", "#swsr#", "#bm#r#", "#bm#w#", "#swsr#", "######",
];

impl Scene {
    pub(super) fn draw(self) -> [[u8; 32]; 16] {
        let mut p = Panel([[255; 32]; 16]);
        if !matches!(self, Self::Magnets) {
            p.ledge();
        }
        match self {
            Self::Magnets => {
                p.stamp(3, 4, &[
                    ".rr..wwwww", ".ry..wrrrw", ".....wwwww", ".www.wbbww",
                    ".wmw.wwwww", ".wgw......", ".www......",
                ]);
            }
            Self::Lake => {
                p.stamp(0, 0, &[
                    "################################",
                    "#hhhhhhhhhhhhhhhhhhhhhhhhhhhhhh#",
                    "#owwwwwwwwwwwwwwwwwwwwwwwwwwwwo#",
                    "#owsssssssssssssssssssssssssswo#",
                    "#owssswwwssssssssyyyysssssssswo#",
                    "#owsswwwwwwwssssyywwyyssssssswo#",
                    "#owssssssssssaaaywwwwyaaaassswo#",
                    "#owbbhhaaaaaaaaaaywwyaaaaahbbwo#",
                    "#owbbbbbmmmmmmmmmmwwmmmmmbbbbwo#",
                    "#owbbbbbbbbbmmmmmywymmbbbbbbbwo#",
                    "#owmmssmmmmmmssmwyywmmmssmmmmwo#",
                    "#owbbmmmssssmmmmmywmmmmmmsbbbwo#",
                    "#owwwwwwwwwwwwwwwwwwwwwwwwwwwo#",
                    "#oooooooooooooooooooooooooooooo#",
                    "#hhhhhhhhhhhhhhhhhhhhhhhhhhhhhh#",
                    "################################",
                ]);
                p.stamp(23, 3, &["..r..", ".###.", "..w..", "..r..", ".www.", ".rrr.", "#####"]);
                p.stamp(15, 2, &["oh"; 11]);
            }
            Self::SawtoothWest | Self::SawtoothEast => {
                // A single view over four casements. Keep the sails and the
                // roof of the distant light clear of the window frames.
                let panorama = [
                    "################################################################",
                    "hhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh",
                    "#hsssssssssssssohssssssssssssssohssssssssssssssohss#sssssssssso#",
                    "#hpgpppppppwwwwohwpbbbppppwwwwpohppppppwwwpppppohprrrpppppppgpo#",
                    "#hpgpppgbbpppppohbbbbbbbbppppppohppbbbwwwwwbbbbohwwywwwpgpppgpo#",
                    "#hhghhbgbbbbbbbohgbbbbbbwbbhhhhohbbbbbbbbbbbbbbohbbwhhhhghhhgho#",
                    "#hggggbgbbbggggohgggggbbwbbggggohgbbbbbbbbbgggbohbbwbbhhghhgggo#",
                    "#h###g###ggggggohggggggwwgrggggohggggggggggggggohgwwwgb###b###o#",
                    "#h#######ddddddohdddddwwwdrddddohddddddddddddd#oh#############o#",
                    "#h#######mmmmmmohmmmmwwwwsrrmmmohmmmmmyyyyymmmmohmmdddd#######o#",
                    "#h########mmmmmohssm#########mmohsssmmyyyyymmmmohssssm########o#",
                    "#hbbbbbbssssbbbohbbbbbhhhhhhsbbohbbbbbyyyyyyssbohbbbbbbbbbbssso#",
                    "gggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggg",
                    "hhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh",
                    "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo",
                    "################################################################",
                ];
                let start = if matches!(self, Self::SawtoothEast) { 32 } else { 0 };
                for (y, line) in panorama.iter().enumerate() {
                    p.stamp(0, y, &[&line[start..start + 32]]);
                }
            }
            Self::Art => {
                p.stamp(2, 1, &[
                    ".......oo.......", ".##############.", ".#wwwwwwwwwwww#.",
                    ".#wssswwwssyyw#.", ".#wsswwsssaaaw#.", ".#whaaaaaaahhw#.",
                    ".#wbbbmmmbbbbw#.", ".#wmsmmssmsmmw#.", ".#wwwwwwwwwwww#.",
                    "################", "..oo........oo..",
                ]);
                p.stamp(20, 2, &[
                    ".r..b...g.", ".a..s..ll.", "..h.t..h..", "..h.t.h...", "...hth....",
                    ".#######..", ".#wmmmb#..", "..#ssb#...", "..#mmb#...", "..#####...",
                ]);
            }
            Self::Clay => {
                // The potter keeps keys in the first, uneven shore-stone bowl.
                p.stamp(2, 2, &[
                    "....#####.........###.....", "....#smb#.........#y#.....",
                    ".....#m#.........##y#.....", "....#wsb#........#y#......",
                    "..##wsmmb##.....#y#y......", ".#wssmmmmb#.#####yy#######",
                    ".#bbwwwwwb#..#smmmmmmssb#.", ".#mmmmmmmb#...#bbwwwwbb#..",
                    "..#bmmmmb#.....#bmmmmb#...", "...######.......######....",
                ]);
            }
            Self::Wheel => {
                p.stamp(3, 2, &[
                    "....######........#..#.", "....#ahht#........#..#.",
                    ".....#at#.......#.h..h.", "....#yhat#......#th..h.",
                    "...#yahhat#.....ht.hh#.", "...#arrort#....#######.",
                    "....#hhat#.....#wwskk#.", ".....#at#......#bbmmm#.",
                    ".############..#bbbbb#.", "#wwkkkkkkbbb#..#######.",
                ]);
            }
            Self::Hearth => {
                p.stamp(0, 0, &[
                    "################################", "ohhhotoohhhotoohhhotoohhhotoohho",
                    "ttttottttttotttttttotttttttottt", "ooooooooooo##########ooooooooooo",
                    "tttotttt###kkkkkkkkkk###tttotttt", "hhhottt##kk##########kk##ttohhht",
                    "oooott##kk##rrrrarrr##kk##tooooo", "tttto#kk##rrrraaarrrar##kk#ttttt",
                    "hhhho#k##rraaaaaayaraar##k#hhhht", "oooootk#rayayyyayyaaaar#ktoooooo",
                    "tttto#k#rayyywwyyyyyyaa#k#ttttto", "hhhho#k#rwwwwyywwwywyaa#k#thhhho",
                    "ooooo#k##################k#ooooo", "oo############################oo",
                    "o#kkkkkkkkkkkkkkkkkkkkkkkkkkkk#o", "################################",
                ]);
            }
            Self::Garden => {
                p.stamp(1, 1, POT);
                p.stamp(10, 1, &[
                    "..r....r....", ".ryr..ryr.g.", "..r..g.r.gl.", "g.g.gl.gglg.",
                    "lgg.glgggg..", ".ggggglg.g..", "..g.g.gg.g..", "############",
                    "#yhhhaaahht#", ".#rryrryrr#.", ".##########.",
                ]);
                p.stamp(23, 1, POT);
            }
            Self::Bottles => {
                for (x, color) in [(2, "my"), (9, "ra"), (16, "my"), (23, "ra")] {
                    p.stamp(x, 1, &[
                        ".####.", ".#yy#.", "..##..", "..##..", ".#ho#.", "#ytoo#",
                        "#wwww#", "#wrrw#", "#wwww#", "#htoo#", "######",
                    ]);
                    p.stamp(x + 2, 8, &[color]);
                }
            }
            Self::Tea => {
                p.stamp(2, 5, CUP);
                p.stamp(9, 2, &[
                    ".....####.....", "....#....#....", "....#.yy.#....",
                    "....######....", "##.#wwssmb###.", "#s#wssssmb#.#.",
                    ".#wssmmmmm#.#.", "..#mmmmmbb##..", "...#bbbbbb#...",
                    "....######....",
                ]);
                p.stamp(24, 5, CUP);
            }
            Self::Canoe => {
                p.stamp(1, 2, &[
                    "......##......................", "....##yh###################...",
                    "...#yhhhhhhhhhhhhhhhhhhhhht#..", "....##tt###################...",
                    "#......#..............#......#", "#r##...#..............#...##r#",
                    ".#arr####################rra#.", "..#yyyyyyyyyyyyyyyyyyyyyyyy#..",
                    "...#rrraaaaaaaaaaaaaaaarrr#...", "....######################....",
                ]);
            }
            Self::Net => {
                p.stamp(1, 2, &[
                    "..##......##......##......##..", ".#yy#....#yy#....#yy#....#yy#.",
                    ".#rr#oooo#rr#oooo#rr#oooo#rr#.", "..##.h..h.##.h..h.##.h..h.##..",
                    "..w.h.wh.w.h.w.hh.w.h.wh.w.h..", "...w...w..w...w..w...w..w.w...",
                    "....w.w.ww.w.w.ww.w.w.ww.w....", ".....w...w..w.ww..w..w..w.....",
                    ".........w...w..w...w.........", "..........www....www..........",
                ]);
            }
            Self::Fish => {
                p.stamp(1, 2, &[
                    ".............####.............", "..........###gllg##...........",
                    ".##....###mgggggggg####.......", ".#m##.#sllglglglglgllmm##.....",
                    "..#mm#mslglglglglgmmlw#wm#....", "...#mbmsmmmmmmmmmmmslw##ss##..",
                    "..#mb#bmyyyyyysssssmyysmmmm#..", ".#b##.#bsswwwwwwwwwwwwww###...",
                    ".##....#########bbb#####......", "................###...........",
                ]);
            }
            Self::Mending => {
                p.stamp(1, 2, &[
                    "..#....#.......w......w....", "..w....w........h....h.....",
                    ".####.####.......h..h......", ".#ww#.#ww#......##hh##.....",
                    ".#rr#.#mb#.....#prahrr#....", ".#rw#.#ms#....#prraprrr#...",
                    ".#rr##bmb#....#rpaarraa#...", ".#rrr#bmm#....#rrpprraa#...",
                    "..###..###.....#aarrpp#..rr", "................######.rr..",
                ]);
            }
            Self::Quilt => {
                for x in [2, 11, 20] {
                    p.stamp(x, 1, &[
                        "##########", "#rmwwmmwr#", "#mrywwyrm#", "#wyrwwryw#", "#wwrbbrww#",
                        "#wwrbbrww#", "#wyrwwryw#", "#mrywwyrm#", "#rmwwmmwr#", "##########",
                        ".h.h.h.h..",
                    ]);
                }
            }
            Self::Rails => {
                p.stamp(1, 2, &[
                    "....................###...###.", "....................#r#...#r#.",
                    ".#############.######r#####r#.", ".#yyyyyyyyyyy#.#bwwb#rrrrrrr#.",
                    ".#bsbbsbbsbbs#.#bssb#tyyyytt#.", ".#rrrrrrrrrrr#.#bbbb#rrrrrrr#.",
                    ".##oo#####oo#####oo####oo##o#.", "...##.....##.....##....##.##..",
                    "##############################", ".t..t..t..t..t..t..t..t..t..t.",
                ]);
            }
            Self::Family => {
                p.stamp(1, 1, &[
                    "###################", "#yhhhyhhhhhhhyhhhy#", "#twwwsswwwwssswwwt#",
                    "#tsoooossssssbbbst#", "#tsohhossrrrsbhhbt#", "#tsowwosshhhsbwwbt#",
                    "#tssrrrsshwhssmmst#", "#tprrrrraaaammmmmt#", "#trrrrrraaaaammmmt#",
                    "#yhhhyhhhhhhhyhhhy#", "###################",
                ]);
                p.stamp(22, 1, POT);
            }
            Self::Clock => {
                p.stamp(2, 4, BOOKS);
                p.stamp(10, 1, &[
                    "....#####....", "..##hyyhh##..", ".#hyww#wwhh#.", ".#ywww#wwwh#.",
                    ".#w#ww##w#w#.", ".#wwwwww#ww#.", ".#twww#wwwt#.", "..#htwwwth#..",
                    "..##ttttt##..", ".#yyyyyyyyt#.", "#############",
                ]);
                p.stamp(24, 4, BOOKS);
            }
            Self::Maps | Self::Letters => {
                p.stamp(1, 1, &[
                    "##############", "#ywwwwwwwwwwy#", "#wgggwwwwmmww#", "#wlgggwwmmwgw#",
                    "#wggwwmmwwggw#", "#wwwwmmwwrggw#", "#wwwmmwwrrrww#", "#wwmmwwwwrwww#",
                    "#ywwwwwwwwwwy#", "##############",
                ]);
                if matches!(self, Self::Maps) {
                    p.stamp(17, 3, &[
                        "##########..", "#wwssgwwy#..", "#wggmswww#..", "#wgmmw####..",
                        "#wwm##sww###", "#wm#wwsgggw#", "##wwgmswwrw#", "..###mww####", ".....###....",
                    ]);
                } else {
                    p.stamp(17, 4, &[
                        "#############", "#owwwwwwwwro#", "#wotwwwwwtow#",
                        "#wwotwwwtoww#", "#wwworroowww#", "#wwwwrrwwwww#", "#wwwwwwwwwww#", "#############",
                    ]);
                }
            }
            Self::Prairie => {
                for x in [2, 12, 22] {
                    p.stamp(x, 1, &[
                        ".y..y..y", "yy.yy.yy", ".hy.hyhy", "y.hyhyh.", ".y.hhy..",
                        "..yhh.y.", "...hh...", "..rrrr..", "..h.h...", ".h..hh..", ".h.h.h..",
                    ]);
                }
            }
            Self::Press => {
                p.stamp(2, 4, BOOKS);
                p.stamp(10, 2, &[
                    "......###......", "....##tht##....", ".#############.", "..ot..#h#..to..",
                    "..ot..#h#..to..", "..ot.#####.to..", "..o#########o..", "..owwwwwwwwwo..",
                    "..ossssssssso..", ".#############.",
                ]);
                p.stamp(25, 4, BOOKS);
            }
        }
        p.0
    }
}
