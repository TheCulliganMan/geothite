//! Twelve by eleven metatiles. The last opening is two steps wide at
//! (12,19). The arrival is two steps north, facing into the clearing.

pub(super) type Clearing = [&'static [u8; 12]; 11];

// A blue-clay shelf on the east bank, with a wet track in the mud.
pub(super) const SPRING: Clearing = [
    b"pppppppppppp",
    b"pppppptppppp",
    b"pppA--B.pppp",
    b"pp.<~~>t.ppp",
    b"pp.<~~>.+ppp",
    b"pptC==D...pp",
    b"ppp..f...#pp",
    b"pppt..+..ppp",
    b"ppppp..tpppp",
    b"pppppp:ppppp",
    b"pppppppppppp",
];

// The bench behind the abandoned cut. The approach curls east of the
// boulders, then back toward the stand of old red pine.
pub(super) const CAMP: Clearing = [
    b"pppppppppppp",
    b"pppptppppppp",
    b"ppp..m.tpppp",
    b"pp....+..ppp",
    b"ppto...#tppp",
    b"ppp..+.#..pp",
    b"pppt#t..+ppp",
    b"ppppp...pppp",
    b"pppppt..tppp",
    b"pppppp:ppppp",
    b"pppppppppppp",
];

// Low alder around a narrow tongue of sphagnum between two pools.
pub(super) const FEN: Clearing = [
    b"pppppppppppp",
    b"ppptpppppppp",
    b"ppt..+tt.ppp",
    b"pp.AB..+..pp",
    b"pp.<>..A-Bpp",
    b"pp.<>..C=Dpp",
    b"pptCD..+..pp",
    b"pppt..+..tpp",
    b"pppp..:tpppp",
    b"pppppp:ppppp",
    b"pppppppppppp",
];

// The head of the inlet narrows under the willows. The fish can be
// approached from the sand at (12,12) without launching a second time.
pub(super) const INLET: Clearing = [
    b"pppppppppppp",
    b"ppptpp..pppp",
    b"ppp.A-B.tppp",
    b"pp.A{~}-Bppp",
    b"ppt<~~~~>tpp",
    b"pp.C====D.pp",
    b"pp.+..:...pp",
    b"pppt.++..tpp",
    b"ppppp..tpppp",
    b"pppppp:ppppp",
    b"pppppppppppp",
];

pub(super) fn blocks(clearing: &Clearing) -> Vec<u8> {
    clearing
        .iter()
        .flat_map(|row| row.iter())
        .map(|&cell| match cell {
            b'p' => 0x05,
            b't' => 0x61,
            b'.' => 0x02,
            b':' => 0x01,
            b'+' => 0x04,
            b'#' => 0x0a,
            b'A' => 0x54,
            b'B' => 0x55,
            b'C' => 0x89,
            b'D' => 0x88,
            b'-' => 0x76,
            b'=' => 0x87,
            b'<' => 0x58,
            b'>' => 0x59,
            b'~' => 0x35,
            b'{' => 0x79,
            b'}' => 0x7a,
            b'f' => 0x81,
            b'o' => 0x82,
            b'm' => 0x83,
            _ => unreachable!("unrecognized woodland metatile"),
        })
        .collect()
}
