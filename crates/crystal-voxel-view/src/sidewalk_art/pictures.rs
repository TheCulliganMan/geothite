//! One glazed chip per letter. Dots let the existing stone, sand or brick
//! show through, including between the different parts of a picture.

use bevy::color::Color;

use crate::SurfaceMeshData;

fn glaze(letter: u8) -> Option<[f32; 3]> {
    let rgb: u32 = match letter {
        b'K' => 0x203354,
        b'B' => 0x2668aa,
        b'A' => 0x29bdcc,
        b'L' => 0x9ee9d4,
        b'H' => 0x16695b,
        b'G' => 0x7db744,
        b'R' => 0xeb493e,
        b'D' => 0xa52542,
        b'O' => 0xf78a32,
        b'Y' => 0xffcf4b,
        b'W' => 0xfff2ce,
        b'V' => 0x7d459b,
        b'P' => 0xf8829d,
        b'T' => 0x903f32,
        _ => return None,
    };
    let [_, r, g, b] = rgb.to_be_bytes();
    let c = Color::srgb_u8(r, g, b).to_linear();
    Some([c.red, c.green, c.blue])
}

pub(super) fn mesh(picture: &str) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let rows = picture.trim().lines();
    let width = rows.clone().map(str::len).max().unwrap_or_default() as f32;
    let height = rows.clone().count() as f32;
    let pitch = 3.68 / width.max(height);
    for (y, row) in rows.enumerate() {
        for (x, letter) in row.bytes().enumerate() {
            let Some([r, g, b]) = glaze(letter) else {
                continue;
            };
            let west = (x as f32 - width * 0.5 + 0.025) * pitch;
            let north = (y as f32 - height * 0.5 + 0.025) * pitch;
            let east = west + pitch * 0.95;
            let south = north + pitch * 0.95;
            let i = mesh.positions.len() as u32;
            mesh.positions.extend([
                [west, 0., north],
                [west, 0., south],
                [east, 0., south],
                [east, 0., north],
            ]);
            mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            mesh.normals.extend([[0., 1., 0.]; 4]);
            mesh.uvs.extend([[0.; 2]; 4]);
            // Vary the firing slightly and catch the light on the cut edge.
            let tone = 0.91 + ((13 * x + 7 * y + x * y) % 11) as f32 * 0.012;
            mesh.colors.extend([1.08, 0.97, 0.82, 0.96].map(|s| {
                let t = s * tone;
                [r * t, g * t, b * t, 1.]
            }));
        }
    }
    mesh
}

pub(super) const RIVERBOAT: &str = "
.............WWW
..........WWW
.....KK..KK
.....RR..RR....R
.....KK..KK...RR
...KKKKKKKKKK..K
...WBBWWBBWWWW.K
.KKKKKKKKKKKKKKKK
..WWKWWKWWKWWKWW
KKKKKKKKKKKKKKKKKKK
.DRRRRRRRRRRRRRRD
..DDDDDDDDDDDDDD
AA...LLAAA....LLAA
..BBBB....BBBB
";

pub(super) const MONARCH: &str = "
.KKKK.........KKKK
KWROOKK.K.K.KKORRWK
KROYYORK.K.KROYORRK
KWOKYYORKKKROYYKOWK
.KORKOYRKDKRYOKROK
..KWRKRKKDKKRKRWK
...KKRROKKKORRKK
....KKKKKDKKKKK
..KKRRORKKKRORRKK
..KWROOK.K.KOORWK
..KORKOK.K.KOKROK
...KWKOK...KOKWK
....KKK.....KKK
";

pub(super) const CONEFLOWER: &str = "
.......TTT
......TOYOT
.....TOOOOOT
...VPPDDDDDPPV
..VPPVPPVPPVPPV
.VPVVPVVHVVPVVPV
.VV.VP.VH..PV.VV
.V..V..VH..VV..V
.......HH
..HGGG.H...GHH
...HGGGH.GGGH
....HHGHGGHH
......HHH
.......H
";

pub(super) const WHEAT: &str = "
........T
....Y..TYT..Y
..TYT..TYT..TYT
..TYO...T...OYT
..TOT.TYTYT.TOT
..T..TOYTYOT..T
.TYTT.OTTTO.TTYT
.OYOTO.TTT.OTOYO
..OTYOT.T.TOYTO
...TOTO.T.OTOT
.GH..TT.T.TT..HG
..GGH.TTTTT.HGG
...HHGGTTTGGHH
.....DRRRRRD
......OYOYO
.....TOYTYOT
";

pub(super) const ARCHES: &str = "
...K...........K
..KOK.........KOK
...K...........K
..KTK.T.T.T.T.KTK
.KKKKKKKKKKKKKKKKK
TROOOYOOOYOOOYOOORT
TTTKKKKTTTTKKKKTTTT
TTK....KTTK....KTTT
TK......KK......KTT
TK......KK......KTT
.ALA..AA..ALA..AA
..BBBA..BBB..BBAA
AAA....LLAAA....BBB
";

pub(super) const MUSIC: &str = "
..............P
............VVV
..A......VVVDDV
.ALA..VVVDDDDDV
..A...VDDDDVVVV
......VDVVV..KV
......VK.....KV
......VK..VVVKV..Y
......VK.VPPVVV.YWY
...KKKVK.VVVVV...Y
..KAAKKK..VVV
..KBBKK
...KKK
";

pub(super) const BIKE: &str = "
.............KKKK
....KKKK.....R
......R......D
......RRRRRRRR
.....R.R...R.D
..KKRKK.R.R.KKRKK
.K..R..K.R.K..R..K
K..R....R.K....R..K
K..DDDDDY.K....D..K
K.......K.K.......K
.K.....K...K.....K
..KKKKK.....KKKKK
...AAA.......AAA
";

pub(super) const MARKET: &str = "
.........KKK..GG
..GH....K...KGH
...H.T.K..TK.K
..DRRRK.GHHGG.KOOO
.DRWRRK.GGGLG.KOYYO
.DRRRRKGGGGGGGKOOYO
..DDDDKHHHHHHHKTTT
TTTTTTTTTTTTTTTTTTT
.TYOOYOOYOOYOOYOOT
.TTTTTTTTTTTTTTTTT
..TOYTOYTOYTOYTOY
..TYTOYTOYTOYTOYT
...TTTTTTTTTTTTT
";

pub(super) const COFFEE: &str = "
.......W...W
......WW..WW
.......W...W
....KKKKKKKKK
..KKTTTTTOOTTKK
..KWKKKKKKKKKWKKK
..KWWWAWWWAWWKK.WK
..KWAARAARAAWK..WK
...KWWARAWAWWKKWK
...KAWAWAWAABKKK
....KAAAAABBK
..AAAKKKKKKKAAA
.BLLLLLLLLLLLLLB
..BBBBBBBBBBBBB
";

pub(super) const BOOK: &str = "
...KKK.......KKK
..KWWWKK...KKWWWK
.DKWWWWWKKKWWYYYKD
RDKWTTTWWKWWWWWWKDR
RDKWWWWWWKWWTTTWKDR
RDKWTTTWWKWWWWWWKDR
RDKWWWWWWKWWTTTWKDR
RDKWTTTWWKWWWWWWKDR
RDKWWWWWWKWWWWWWKDR
RDKKKKWWWKWWWKKKKDR
RDDDDDKKWKWKKDYYDDR
.RRRRRDDKKKDDRYRRR
.............YY
";

pub(super) const STERNWHEEL: &str = "
......KKKKKK
....KKRRYYRRKK
...KRRKKYYKKRRK
..KRYR..YY..RYRK
..KR.YR.YY.RY.RK
.KRK..YRKKRY..KRK
.KYYYYYKWWKYYYYYK
.KYYYYYKWWKYYYYYK
.KRK..YRKKRY..KRK
..KR.YR.YY.RY.RK
.LKRARA.YY.ARARKL
..BAALLAA..ALLAAB
AA..BBB.AAAA.BBB.AA
...LAA..BB..AAL
";

pub(super) const CORN: &str = "
........OO
.......OYYO
......OYWYYO
.....OYYYYOYO
.....OYWYYOYO
.....OYOOOYYO
..H..OYYWYYYO..H
..HG.OYOYYOYO.GH
..HGGGOYYOYOGGGH
...HGGGYWYYGGGH
...HHGGGYYGGGHH
....HHGGGGGGHH
.....HHGGGGHH
.......HHHH
........HH
";

pub(super) const ROSETTE: &str = "
......BBB
...BBAAAAABB
..BAABBBBBAAB
..BABYYYYYBAB
.BABYWYYWYYBAB
.BABYYYWYYYBAB
.BABYYWWYYYBAB
..BABYYYYYBAB
..BAABBBBBAAB
...BBAAAAABB
...RRDBBBRDR
..DRRD...DRRD
..RRRD...DRRR
.R..R.....R..R
.D...........D
";

pub(super) const BOBBER: &str = "
..........KK
........KK
........RR
........DD
......KKKKKK...A
.....KRPORRRK.A
.A..KRPORRRRDK
..A.KRRRRRRDDK...A
....KWWWWWWWWK
...AKWWWWWWLLKA
.AAB.KWLLLLLK.BAA
.B.LAAKKKKKKAA..B
..BA..LLLLLL..AB
....BBBAAABBBB
";

pub(super) const PARASOL: &str = "
.......Y
.....KKKKK
...KRWWRRRWKK
..KRRWWRRRRWWK
.KRRWWRRORRWWWK
KRRRWWRRRRRWWWRK
.DD.LL.DDD.LLL.D
........K
........K
........T...RR
...YY...T..RWWR
..OYYYYYTOOWRRWY
.YYYOOOOOOORWWRO
AAA.....LLAA...AA
";

pub(super) const TOQUE: &str = "
.......WY
......WYYY
......YOYO
.....KRRRRK
....KRRDRRRK
...KRRWRRWRRK
..KRWWRRRRWWRK
..KRRYRWWRYRRK
.KRRWRRYYRRWRDK
.KRRRRRWWRRRDDK
KBBBBBBBBBBBBBBK
KALALALALALALABK
KABABABABABABABK
.KKKKKKKKKKKKKK
";

pub(super) const DRAGONFLY: &str = "
..AA...........AA
.ALLAA..K.K..AALLA
.AWLLLAKKKKKALLLWA
..BAALLKAYAKLLAAB
....BBAAKKKAABB
.AAALLBBKYKBBLLAAA
ALWWLLBAKVKABLLWWLA
.AALABB.KYK.BBALAA
..BBB...KVK...BBB
........BYB
........KVK
........BYB
........KVK
.........V
";

pub(super) const LILY: &str = "
........P
...V...PWP...V
...PP..PWP..PP
.V.PWPPWWWPPWP.V
.PP.WWWYYWWWW.PP
..PPPWYYYYYWPPP
...VPPWWYWWPPV
....VVPPPPPVV
.HHGGGHHHHHGGGHH
HGGGLGGHHHGGGGGGH
AHHHHHHHA..GHHHHA
..AA....AA..AAB
.....BBBBBBB
";

pub(super) const LOON: &str = "
............KKKK
...........KKKRKK
...........KKKKKKKKK
...........KHHHK
...........KWWWK
......KKKKKKHHHK
.KKKKKWKWKWKKWWK
..KKKWKWKWKKWWWK
...KKKKKKKWWWWK
.AA.WWWWWWWWW.AA
...BAAAALLAAAAB
LLA...BBB...BAALLA
.....AAALLAA
";

pub(super) const LOG_DRIVE: &str = "
...H....H.....H
..HGH..HGH...HGH
.HHGHH.HHH..HHGHH
..HGH.HHGHH..HGH
.HHGHH..T...HHGHH
...T.....TTTTTTT
......TTTOYKKYOT
..TTTTORYTOTTYOT
.TOYYOTTTTOYYOT
TOYTOYTRRTTTTTT
TOYTOYTOTTRRYOT
.TOYYOTTTTRRRRT
..TTTT.WAAAABBAA
.LLAAABB..LLA
...BBB...AA..BB
";

pub(super) const MITTENS: &str = "
...RRR........RRR
..RPPPR......RPPPR
.DRRRRRD....DRRRRRD
.DRWYWRD....DRWYWRD
.DRRYRRD....DRRYRRD
.DRWYWRDR..RDRWYWRD
.DRRRRRDR..RDRRRRRD
.DRRRRRRD..DRRRRRRD
..DRRRRD....DRRRRD
..BWBWB......BWBWB
..AAAAA......AAAAA
....K..........K
.....KK......KK
.......KKKKKK
";

pub(super) const PORTAGE: &str = "
.....H......H
....HGH....HGH
...HHGHH..HHGHH
....HGH....HGH
...HHHHH..HHHHH
.....T.Y....T
R.......Y.........R
DR.......Y.......RD
.DRRRRRRRRYRRRRRRD
..DDDDDDDDDYYDDDD
.AA.......YOYO..AA
...BBBAALL.YOYAB
.......BBBA.Y
";

pub(super) const WOLF: &str = "
..K...........K
..KAK.......KAK
..KLAKKKKKKKALK
..KLBBAAABBBLLK
..KBBAAALAAABBK
.KBBBAAALAAABBBK
KLLKKBAALAABKKLLK
.KWWYKBBLBBKYWWK
KKWWWLBBLBBLWWWKK
.KWWWWALLLAWWWWK
..KKWWWLLLWWWKK
....KWWKKKWWK
.....KWWKWWK
......KKKKK
";

pub(super) const FREIGHTER: &str = "
..........W..WW
....K.......WWW
....K.........KK
..KKKKK.......RR
..WKWKW.......KK
..WWWWW.....WWWWW
..KKKKKOOOOOWKWKW.K
KKKKKKKKKKKKKKKKKKK
.KWWKKKKKKKKKKKWWK
..RRRRRRRRRRRRRRR
...DDDDDDDDDDDDD
LA....LLAA....ALLAA
..BBBB...BBBBBB
.....AAA....AA
";

pub(super) const LIGHTHOUSE: &str = "
........K
.......KRK
......KRRRK
.....KKKKKKK
..YY..KYWYK..YY
YY....KYYYK....YY
.....KKKKKKK
......KWRRK
......KRRWK
......KRWWK
.....KWWWKRK
.....KWRRRRK
.....KRRRWWK
....KRWWKKWWK
..KKKKKKKKKKKKK
AA..LLAAA...LLAAA
..BBB....BBB
";

pub(super) const PINES: &str = "
.........H
........HGH..YYY
.......HGGH.YWWYY
...H..HHGGHHYYYYY
..HGH..HGGHH.YYY
..HGH.HHGLGHH..H
.HHGHH.HHGGH..HGH
..HGH.HHGGGHHHHGHH
.HHGHHHHGGGHH.HGH
HHGGHH.HHHHH.HHGHH
...T....TTT....T
..KTKKKKTTTKKKKTK
.KBBBKKKKKKKBBBBBK
...AAABB....BLLA
";

pub(super) const GULL: &str = "
KKK............KKK
.KWWKK......KKWWK
..KWWWKK..KKWWWK
...KWWWWKKWWWWK
....KLWWWWWWLK
.....KLWWWWLK
......KWWWKYO
.....KLWWK
....KLLWK
...KK.KK
.......LLAAA...AA
..AALAA....BAAA
.B...BBBBBB...BB
";
