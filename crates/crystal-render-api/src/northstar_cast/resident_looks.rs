//! Neighborhood field drawings. A two-handed load replaces the ordinary
//! arm swing, leaving the feet free to take either step under it.

use super::outfits::Stride;
use super::{Canvas, Design, Facing};

pub(super) fn draw(canvas: &mut Canvas, design: &Design, facing: Facing, stride: Stride) {
    match design.semantic_source() {
        "mn_cabin_ryan" => cabin_ryan(canvas, facing, stride),
        "mn_cabin_adena" => cabin_adena(canvas, facing),
        "mn_local_dispatcher" => dispatcher(canvas, facing),
        "mn_local_photo_kid" | "mn_local_beachcomber" | "mn_local_gift_kid" => {
            keepsake(canvas, design, facing)
        }
        "mn_local_juice_kid" => berry_juice(canvas, facing),
        "mn_local_balloon_kid" => balloon(canvas, facing),
        "mn_local_trail_elder" => walking_stick(canvas, facing),
        "mn_local_mason" => stone_hammer(canvas, facing),
        "mn_local_photographer" => photographer(canvas, facing),
        "mn_local_net_mender" | "mn_local_net_elder" => net_mender(canvas, facing),
        "mn_local_quilter" => quilter(canvas, facing),
        "mn_local_sketcher" | "mn_local_draftsman" => sketcher(canvas, facing),
        "mn_local_drummer" => drummer(canvas, facing, stride),
        "mn_local_rider" | "mn_local_cyclist" => bike_helmet(canvas, facing),
        "mn_local_night_nurse" => tea_break(canvas, facing),
        "mn_local_repairer" => repairer(canvas, facing),
        "mn_local_spelunker" => cave_guide(canvas, facing),
        "mn_local_canoeist" => canoeist(canvas, facing),
        "mn_local_birder" | "mn_local_nature_kid" | "mn_local_bird_elder" => {
            binoculars(canvas, design, facing)
        }
        "mn_local_gardener" | "mn_local_grower" | "mn_local_garden_elder"
        | "mn_local_farmer" | "mn_local_garden_kid" => nursery(canvas, design, facing),
        "mn_local_cook" | "mn_local_baker" => kitchen(canvas, design, facing),
        "mn_local_spectator" => pennant(canvas, facing),
        "mn_local_keeper" => lantern(canvas, facing),
        "mn_local_stitcher" => embroidery(canvas, facing),
        "mn_local_printer" | "mn_local_typesetter" | "mn_local_press_operator" => {
            print_shop(canvas, design, facing)
        }
        "mn_local_runner" => sprint(canvas, facing, stride),
        _ => {}
    }
}

fn cabin_adena(canvas: &mut Canvas, facing: Facing) {
    // Adena's side part, long chestnut locks and cranberry sweater. Keep
    // the eyes on the same two scanlines as the shared blink frames.
    let head = match facing {
        Facing::Front => [
            "......####......",
            "....##ihhh##....",
            "...#ijhhihhh#...",
            "..#iihhhhHhhH#..",
            "..#ihhHhhHihH#..",
            "..#ihHssHssHH#..",
            "..#hhffssffhH#..",
            "..#hSw#ll#wSh#..",
            "..#hbe#ww#ebh#..",
            "..#iH#SbbS#hH#..",
        ],
        Facing::Profile => [
            "......####......",
            "....##ihhh##....",
            "...#ijhhiihh#...",
            "..#iihhhhhhHH#..",
            "..#ihHhhihihH#..",
            "..#hssHhiihhh#..",
            "...#ffshhhihH#..",
            "..#ll#wShhhhH#..",
            "...#w#ebhihhH#..",
            "....#sssHhhH#...",
        ],
        Facing::Back => [
            "......####......",
            "....##ihhh##....",
            "...#ijhihhhh#...",
            "..#iihhhhhhhH#..",
            "..#ihihhhihhH#..",
            "..#ihhhHhhihH#..",
            "..#hhHhhhhHhh#..",
            "..#ihHhhihHhH#..",
            "..#hHhHhhHhhH#..",
            "..#HhhHhhHhH#...",
        ],
    };
    canvas.0[..10].fill([b'.'; 16]);
    canvas.layer(0, 0, &head);
    match facing {
        Facing::Front => {
            canvas.layer(3, 10, &["#HvattaCH#", ".vccvvccC", ".CzzzzzzC"]);
        }
        Facing::Profile => canvas.layer(5, 10, &["vcc#HhH#", "cavcC", "zzccC"]),
        Facing::Back => canvas.layer(4, 10, &["H#hHH#HC", "vccaccCC", "CzzzzzzC"]),
    }
}

fn dispatcher(canvas: &mut Canvas, facing: Facing) {
    // The same dispatcher appears before and after the rescue. Put the
    // headband over the cap and run the microphone below the cheek.
    match facing {
        Facing::Front | Facing::Back => {
            canvas.layer(1, 1, &["....nnnnnn", "..nq......qn", ".n..........n"]);
            canvas.layer(0, 4, &["..n", ".#qn", "#qZn", "#nz#", ".##"]);
            canvas.layer(12, 4, &[".n", "nq#", "nZq#", "#zn#", ".##"]);
            if facing == Facing::Front {
                canvas.layer(8, 8, &["...nn", ".#qn"]);
            }
            canvas.layer(10, 9, &["..n", ".nn", "#zm#", "#np#", ".##"]);
        }
        Facing::Profile => {
            canvas.layer(8, 1, &[".nq", ".nq", ".nq", ".nq", "#nn#", "#qZn#", "#nzT#", ".##"]);
            canvas.layer(4, 8, &["....n", "#qnn"]);
            canvas.layer(9, 9, &["..n", ".nn", "#zm#", "#np#", ".##"]);
        }
    }
}

fn cabin_ryan(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    // Ryan greets visitors facing left. The two scarf ends and the star
    // on the turned-up brim should both read before he turns to battle.
    canvas.0[..5].fill([b'.'; 16]);
    let hat = match facing {
        Facing::Front => [
            "......#yZT#.....",
            "....##vccc##....",
            "...#vvcgcccC#...",
            "..#yZZgwgzzzT#..",
            "..#TTzzgzzTTT#..",
        ],
        Facing::Profile => [
            ".......#yZT#....",
            "....###vccc##...",
            "...#vgvccccCC#..",
            "..#ygwgZzzzzT#..",
            ".#TzzgzzzzTTT#..",
        ],
        Facing::Back => [
            ".....#yZT#......",
            "....##vvcc##....",
            "...#vvcccccC#...",
            "..#yZZzzzzzzT#..",
            "..#TTzzzzzTTT#..",
        ],
    };
    canvas.layer(0, 0, &hat);
    match facing {
        Facing::Front => {
            canvas.layer(4, 5, &["ihH..Hih", ".ff..ff.", ".w#ll#w.", ".e#ww#e."]);
            canvas.layer(11, 6, &["...##", "..#Zz", ".#zT#", "#zzZT", ".#TT#"]);
            canvas.layer(4, 10, &["vTZZzzTc", "cagCgcac", "RRRgaRRR"]);
            if stride == Stride::Idle {
                canvas.layer(9, 10, &[".TcC#", ".alsc#", "RRaa#", "..##"]);
            }
        }
        Facing::Profile => {
            canvas.layer(4, 5, &["hH..H", ".ff", ".#wl", "w#es"]);
            canvas.layer(10, 6, &["...###", "..#yZT", ".#zzT#", "#zTzz#", ".#TZT#"]);
            canvas.layer(4, 10, &["#ZzzzT", "#agcvC", "#gRRRc"]);
            if stride == Stride::Idle {
                canvas.layer(6, 10, &["..Tvc#", ".#avcc#", "#lsacC#", ".####"]);
            }
        }
        Facing::Back => {
            canvas.layer(0, 6, &["##", "zZ#", "#Tz#", "TzzZ#", "#TT#"]);
            canvas.layer(4, 10, &["cTzzzzTc", "vccCCccC", "RRRaARRR"]);
        }
    }
}

// The forearms wrap around the object. Erase the swinging sleeves and
// the outer glove contours without moving the chin or either planted heel.
fn carry(canvas: &mut Canvas, facing: Facing, rows: &[&str; 4]) {
    canvas.0[10..13].fill([b'.'; 16]);
    let (left, right) = if facing == Facing::Profile { (3, 14) } else { (4, 12) };
    canvas.0[13][..left].fill(b'.');
    canvas.0[13][right..].fill(b'.');
    canvas.layer(0, 10, rows);
}

fn keepsake(canvas: &mut Canvas, design: &Design, facing: Facing) {
    // The short frame drops the head one row over the shoulders. Let
    // the two hands meet below the chin, on rows eleven and twelve.
    let (front, side, back) = match design.semantic_source() {
        "mn_local_photo_kid" => {
            // Round glass, silver flash and a yellow safety strap.
            canvas.layer(5, 2, &[".ijjh", "iihHH"]);
            (
                ["#ls#wmgss#", "#cs#mm#sC#", "...####"],
                ["#wm#nvcC#", "#mm#lccC#", ".#######"],
                "atzzaA",
            )
        }
        "mn_local_beachcomber" => {
            let x = if facing == Facing::Back { 10 } else { 3 };
            canvas.layer(x, 2, &[".w", "wmw", ".m"]);
            (
                ["#vc#wm#cC#", "#lsmqqmsC#", ".#######"],
                ["#wm#zvcC#", "#qmslccC#", ".#######"],
                "zzzzzz",
            )
        }
        _ => {
            // Red ribbon tied around a cream box, with matching hair tie.
            let x = if facing == Facing::Back { 3 } else { 9 };
            canvas.layer(x, 2, &[".a..a", ".taat", ".A..A"]);
            (
                ["#vcataacC#", "#lszzaZsC#", ".#######"],
                ["#taA#vcC#", "#zazlscC#", ".#######"],
                "aaZZaa",
            )
        }
    };
    match facing {
        Facing::Front => canvas.layer(3, 11, &front),
        Facing::Profile => canvas.layer(2, 11, &side),
        Facing::Back => canvas.layer(5, 11, &[back, "vccCcC"]),
    }
}

fn berry_juice(canvas: &mut Canvas, facing: Facing) {
    // A bent straw and a blueberry-colored cup, held clear of the shoes.
    let x = if facing == Facing::Front { 10 } else { 0 };
    let straw = if facing == Facing::Front { [".ww", "..w"] } else { ["..ww", "..w"] };
    canvas.layer(x, 7, &straw);
    canvas.layer(x, 9, &["#zzz#", "#tvA#"]);
    canvas.layer(x, 11, &["#sva#", "#sAa#", ".###"]);
    if facing == Facing::Profile {
        canvas.layer(3, 11, &["slvcC", "#ccC#"]);
    }
}

fn walking_stick(canvas: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Back { 11 } else { 1 };
    canvas.layer(x, 8, &[".##", "#ge#", "#e#", "#ls#", "#e#", "#e#", ".#"]);
    match facing {
        Facing::Front => canvas.layer(4, 11, &["vc..t", "C#..A"]),
        Facing::Back => canvas.layer(5, 11, &["taaaac", "ccCCcc"]),
        Facing::Profile => canvas.layer(4, 11, &["vcC#", "cC#"]),
    }
}

fn balloon(canvas: &mut Canvas, facing: Facing) {
    // The red balloon is how Dad spots his child in the crowd.
    let x = if facing == Facing::Front { 10 } else { 0 };
    canvas.layer(
        x,
        0,
        &[
            "..###", ".#ppp#", "#pwppa", "#wpppa", "#pppaA", ".#paA#", "..#A#", "..ap",
        ],
    );
    canvas.layer(x + 2, 8, &["z", "z"]);
    canvas.layer(x, 11, &[".#ls#", ".#s#", "..#"]);
    if facing == Facing::Profile {
        canvas.layer(3, 11, &["svccC", "#ccC#"]);
    }
}

fn stone_hammer(canvas: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Front { 11 } else { 0 };
    canvas.layer(x, 8, &["#qqq#", "#nnn#", ".#e#", "#lsS#", ".#e#", ".##"]);
    if facing == Facing::Profile {
        canvas.layer(3, 11, &["svccC", "#ccC#"]);
    } else {
        canvas.layer(5, 11, &["zgaagz", "AAggAA"]);
    }
}

fn photographer(canvas: &mut Canvas, facing: Facing) {
    // Chrome viewfinder above a projecting lens. In profile the barrel
    // extends past the fingertips of the hand supporting the camera.
    match facing {
        Facing::Front => carry(
            canvas,
            facing,
            &[
                "...#va#qq#tc#...",
                "..#clnwmnqgsC#..",
                "..#CsnnmqnnsC#..",
                "...##########...",
            ],
        ),
        Facing::Profile => carry(
            canvas,
            facing,
            &[
                "...#q#atvCc#....",
                ".#mqnn#vcCC#....",
                ".#nqnslsccC#....",
                "..#########.....",
            ],
        ),
        Facing::Back => canvas.layer(4, 10, &[".taaaA", "cCccCta", "cccCC#ag#", ".....#AA#"]),
    }
}

fn net_mender(canvas: &mut Canvas, facing: Facing) {
    // The gold corks hang in a shallow arc over the folds of wet mesh.
    // The net has no handle or hoop like a bug catcher's.
    match facing {
        Facing::Front => carry(
            canvas,
            facing,
            &[
                "..#vcZcccczc#...",
                ".#lsgTegeTgsC#..",
                ".#ZnzZnzZnsC#...",
                "..##########....",
            ],
        ),
        Facing::Profile => carry(
            canvas,
            facing,
            &[
                "..#g#z#vccC#....",
                ".#zneglscCC#....",
                ".#nzZnsCccC#....",
                "..#TnT####......",
            ],
        ),
        Facing::Back => canvas.layer(4, 10, &["vZcccczc", "cczcczcc", "cCzaazCc"]),
    }
}

fn quilter(canvas: &mut Canvas, facing: Facing) {
    // Winona's GILLPUP square sits between two cream patches. Carry the
    // roll tucked under the elbow so its blue end peeks out from behind.
    match facing {
        Facing::Front => {
            canvas.layer(9, 1, &["..#a#", ".atA#", "..#A"]);
            carry(
                canvas,
                facing,
                &[
                    "...#vZZzzcc#....",
                    "..#lszzttzzsC#..",
                    "..#cszzAAzzsC#..",
                    "...##########...",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(4, 1, &[".#a#", "#atA", ".#A"]);
            carry(
                canvas,
                facing,
                &[
                    "...#zz#vcC#.....",
                    "..#atA#ccCC#....",
                    "..#aza#lsCC#....",
                    "..#AAA####......",
                ],
            );
        }
        Facing::Back => {
            canvas.layer(3, 1, &["#a#", "#Ata", ".A#"]);
            canvas.layer(5, 10, &["vZcczc", "czzzzC", "zzaazz"]);
            canvas.layer(11, 11, &[".#a#", "#azA#", "#aaA#", ".###"]);
        }
    }
}

fn sketcher(canvas: &mut Canvas, facing: Facing) {
    // Pencil behind the ear, spiral pad open on a drawing of the river.
    match facing {
        Facing::Front => {
            canvas.layer(10, 2, &["....#a", "...#tA", "..#a#", ".#g#", ".e"]);
            carry(
                canvas,
                facing,
                &[
                    "...#s#nqnqns#...",
                    "...#lwwwqwss#...",
                    "...#swmnqwsS#...",
                    "....#######.....",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(9, 3, &["....#a", "...#tA", "..#a#", ".#g#", ".e"]);
            carry(
                canvas,
                facing,
                &[
                    "..#qw#czls#.....",
                    "..#ww#vlsS#.....",
                    "...#wlsSSC#.....",
                    "....######......",
                ],
            );
        }
        Facing::Back => {
            canvas.layer(0, 2, &["a#", "At#", ".#a#", "..#g#", "...e"]);
            canvas.layer(5, 10, &["ZzcczZ", "czaazc", "cCaaCc"]);
        }
    }
}

fn drummer(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    // In Rochester he drums on a lunch box. Raise the tapping hand off
    // the tin lid on a step while the other arm supports the box.
    let step = stride != Stride::Idle;
    match facing {
        Facing::Front => carry(
            canvas,
            facing,
            &[
                if step { "..#ls#zzzzc#...." } else { "...#vczzzzc#...." },
                if step { "..#cCqqwwqqsC#.." } else { "..#clsswwqqsC#.." },
                "..#C#aaqqaAsC#..",
                "...##AAAAAA##...",
            ],
        ),
        Facing::Profile => carry(
            canvas,
            facing,
            &[
                if step { "..#ls#zvcC#....." } else { "...#cczvcC#....." },
                if step { ".#wqqq#ccC#....." } else { ".#wqsl#ccC#....." },
                ".#aqAAlscC#.....",
                "..########......",
            ],
        ),
        Facing::Back => canvas.layer(5, 10, &["vzzzzc", "ccwwcc", "aaawaa"]),
    }
}

fn bike_helmet(canvas: &mut Canvas, facing: Facing) {
    // Parked bikes. Draw the vents and short visor on the helmet alone.
    canvas.0[..5].fill([b'.'; 16]);
    let shell = match facing {
        Facing::Front => [
            ".....######.....",
            "...##vtaaav##...",
            "..#wncztazcnc#..",
            ".#vncctaatccnC#.",
            ".#CCCCCCCCCCCC#.",
        ],
        Facing::Profile => [
            ".....######.....",
            "...##zvccca##...",
            "..#twcnncctaa#..",
            ".#acnncctaaCC#..",
            "#ttaaCCC##hhH#..",
        ],
        Facing::Back => [
            ".....######.....",
            "...##vaaacc##...",
            "..#vcnntanncC#..",
            "..#taCCCCCaAA#..",
            "...##nqppqn##...",
        ],
    };
    canvas.layer(0, 0, &shell);
    match facing {
        Facing::Front => {
            canvas.layer(3, 6, &["n........n", "n........n", ".n......n"]);
            canvas.layer(5, 10, &["ZzacCz", "cttzzC", "zaaaaz"]);
        }
        Facing::Profile => canvas.layer(7, 5, &["...n", "..n", ".n", "n", "n"]),
        Facing::Back => canvas.layer(5, 10, &["vttaaC", "cZzzzc", "taAAAa"]),
    }
}

fn tea_break(canvas: &mut Canvas, facing: Facing) {
    // A clip, V-neck scrubs and a cream tea mug after the night shift.
    match facing {
        Facing::Front => {
            canvas.layer(3, 3, &["taA", ".ta"]);
            carry(
                canvas,
                facing,
                &[
                    "...#vzsszwq#....",
                    "..#cl#wee#pc#...",
                    "..#Csl#wz#sC#...",
                    "...######.##....",
                ],
            );
        }
        Facing::Profile => {
            canvas.layer(4, 3, &["taA", ".ta"]);
            carry(
                canvas,
                facing,
                &[
                    "...#evzvcC#.....",
                    "..#wz#vcCC#.....",
                    "..#zZslccC#.....",
                    "...#######......",
                ],
            );
        }
        Facing::Back => {
            canvas.layer(10, 3, &["Aat", "at"]);
            canvas.layer(5, 10, &["czZZzc", "vccCcC", "Cccccc"]);
        }
    }
}

fn repairer(canvas: &mut Canvas, facing: Facing) {
    // Open wrench jaw, offset from the face. The thumb wraps the shaft
    // just above a bright end cap.
    let x = if facing == Facing::Front { 11 } else { 0 };
    canvas.layer(
        x,
        6,
        &[".#..#", "#w##q", "#qwqn", ".#qn#", ".#w#", "#lsS#", ".#qn#", ".###"],
    );
    if facing == Facing::Profile {
        canvas.layer(3, 11, &["svccC", "#ccC#"]);
    }
}

fn canoeist(canvas: &mut Canvas, facing: Facing) {
    // A bent-shaft paddle in the near hand, beside an orange flotation vest.
    let x = if facing == Facing::Front { 11 } else { 0 };
    let blade = if facing == Facing::Front {
        ["..##", ".#gg#", ".#ge#", ".#ze#", ".#ze#", "..#e#", ".#e#"]
    } else {
        [".##", "#gg#", "#ge#", "#ze#", "#ze#", "#e#", ".#e#"]
    };
    canvas.layer(x, 3, &blade);
    canvas.layer(x, 10, &[".#g#", "#lsS#", ".#e#", ".#e#", ".###"]);
    match facing {
        Facing::Front => canvas.layer(4, 10, &["vcnZZncc", "ccnzzncC", "nnnggnnn"]),
        Facing::Back => canvas.layer(4, 10, &["vcrrrrcc", "cCvvvvCc", "nnnnnnnn"]),
        Facing::Profile => canvas.layer(3, 10, &[".vcc", "svcC#", "#nnn"]),
    }
}

fn binoculars(canvas: &mut Canvas, design: &Design, facing: Facing) {
    // Twin blue objectives, with the neck cord disappearing behind the
    // collar. Children keep the short shoulders and their day pack.
    let kid = design.small_frame();
    match facing {
        Facing::Front if kid => canvas.layer(5, 11, &["n#nn#n", "sm##ms", ".#..#"]),
        Facing::Front => carry(
            canvas,
            facing,
            &[
                "...#lannnnas#...",
                "...#snnqqnns#...",
                "...#swm##mws#...",
                "....###..###....",
            ],
        ),
        Facing::Profile if kid => canvas.layer(2, 11, &[".###", "#mnls#", ".###"]),
        Facing::Profile => canvas.layer(2, 10, &[".an#", "#mnn#", "#qns#", ".###"]),
        Facing::Back if !kid => canvas.layer(4, 10, &[".tAAAAa", "zZ....Tz"]),
        Facing::Back => {}
    }
}

fn nursery(canvas: &mut Canvas, design: &Design, facing: Facing) {
    // Pin the flower to the same side of the straw brim on every turn.
    if design.semantic_source() == "mn_local_gardener" {
        let x = if facing == Facing::Back { 10 } else { 2 };
        canvas.layer(x, 1, &[".ta", "tgaA", ".aAc", ".vcC"]);
    }
    // A start in a terracotta pot held to one side of the chest.
    match facing {
        Facing::Front => {
            canvas.layer(0, 7, &["...#z", "#z#zc", "#vzc#", ".#c#"]);
            canvas.layer(0, 11, &["#egee#", "#lsSe#", ".#ee#", "..##"]);
        }
        Facing::Profile => {
            canvas.layer(0, 8, &["#z#", "#vC#z", ".#zcC", "#egee#", "#elsS#", ".###"]);
        }
        Facing::Back => canvas.layer(11, 9, &["..#z#", ".zvC#", "#ece#", "#seS#", ".###"]),
    }
}

fn kitchen(canvas: &mut Canvas, design: &Design, facing: Facing) {
    // The cook wears a pleated toque. Leave the baker's high bun above
    // her dotted kerchief. Their idle drawings lift a bowl or loaf here.
    if design.semantic_source() == "mn_local_cook" {
        canvas.0[..5].fill([b'.'; 16]);
        canvas.layer(
            0,
            0,
            &[
                "....##.###.##...",
                "..##ww#www#wq#..",
                ".#wwwwwwwwwwqq#.",
                ".#qwwqwwwwqwwq#.",
                "..#ttaaaaaaAA#..",
            ],
        );
        canvas.0[5][14..].fill(b'.');
        canvas.0[6][14..].fill(b'.');
    } else {
        canvas.layer(2, 3, &["#ztwazwazwz#", ".TTzzzzzzT"]);
    }
    match facing {
        Facing::Front => canvas.layer(5, 10, &["ztwwaz", "wzzzzw", "wzZZzw"]),
        Facing::Profile => canvas.layer(4, 10, &["#zz", "#ZZ", "#Tz"]),
        Facing::Back => canvas.layer(5, 10, &["zwwwwz", "wwzzww", "zzttzz", ".a..A"]),
    }
}

fn pennant(canvas: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Front { 11 } else { 0 };
    let flag = if facing == Facing::Front {
        [".###", ".#gg#", "#awA#", ".#gA#", ".#a#"]
    } else {
        [".##", "#gg#", "#Awa#", "#Ag#", ".#a#"]
    };
    canvas.layer(x, 1, &flag);
    canvas.layer(x, 6, &[".#z#", ".#z#", ".#z#", ".#z#", ".#z#", "#lsS#", ".##"]);
    if facing == Facing::Profile {
        canvas.layer(3, 11, &["slvcC#", "#ccCC#"]);
    }
}

fn lantern(canvas: &mut Canvas, facing: Facing) {
    let x = if facing == Facing::Back { 10 } else { 0 };
    canvas.layer(x, 9, &["..##", ".#ls#", ".#nn#", "#nwwg#", "#ngga#", ".#nn#"]);
    if facing == Facing::Profile {
        canvas.layer(4, 10, &["svcc#", "#ccCC#", ".#CC#"]);
    }
}

fn embroidery(canvas: &mut Canvas, facing: Facing) {
    match facing {
        Facing::Front => carry(
            canvas,
            facing,
            &[
                "...#v#ggee#c#...",
                "..#csgzatzesC#..",
                "..#CsgaaazesC#..",
                "...###eeee###...",
            ],
        ),
        Facing::Profile => carry(
            canvas,
            facing,
            &[
                "...#e#tvcC#.....",
                "..#gz#vccC#.....",
                "..#glsccCC#.....",
                "...#######......",
            ],
        ),
        Facing::Back => canvas.layer(5, 10, &["ZzaazZ", "cctacC", "taaAat", ".a..A"]),
    }
}

fn print_shop(canvas: &mut Canvas, design: &Design, facing: Facing) {
    // Ink-stained apron with a stack of proofs tucked under one arm.
    let x = if facing == Facing::Back { 9 } else { 2 };
    let y = 10 + usize::from(design.small_frame());
    canvas.layer(x, y, &[".#Zz#", "#wnw#", "#qws#", ".###"]);
    if facing == Facing::Profile {
        canvas.layer(5, 12, &["slcC#"]);
    }
}

fn sprint(canvas: &mut Canvas, facing: Facing, stride: Stride) {
    // Crook the forward elbow above the shorts. The headband knot
    // trails the runner even on the first standing frame.
    if facing == Facing::Profile {
        canvas.layer(12, 4, &["#ta#", ".#a#", "..#"]);
        canvas.layer(1, 11, &[".#ls#vC", "..#ccC#", "...###"]);
    } else {
        let right = (stride == Stride::Second) != (facing == Facing::Back);
        let (x, rows) = if right {
            (9, ["#sl#", "#Cvc#", ".###"])
        } else {
            (2, [".#ls#", "#vcC#", ".###"])
        };
        canvas.layer(x, 11, &rows);
    }
}

fn cave_guide(canvas: &mut Canvas, facing: Facing) {
    // Sunlit brim, reflector band, and a coil of rope on the rear harness.
    match facing {
        Facing::Front => {
            canvas.layer(2, 3, &["mmnn....nnmm", "gggg....gggg"]);
            canvas.layer(4, 10, &["aZcccczA", "caTccTac", "CaaqqaaC"]);
        }
        Facing::Profile => {
            canvas.layer(5, 3, &["nnmmnnmm", "gggggggg"]);
            canvas.layer(10, 9, &[".###", "#gze#", "#zec#", "#geA#", ".###"]);
        }
        Facing::Back => {
            canvas.layer(2, 3, &["mmnnnnnnnnmm", "gggggggggggg"]);
            canvas.layer(4, 10, &["a#zgge#A", "#gz#Aze#", "#geAaeg#", ".#geee#"]);
        }
    }
}
