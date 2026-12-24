//! The old underground mail railway cuts across B5. The post train
//! blocks the only north crossing. The east end of B7 can only be
//! reached by following the sorting loop to its last car, lift E.
mod art;
mod platform;
use super::art::pixels::Sheet;
use super::mail::links;
use super::scripts::{Scripts, put, say, unless, when};
use super::{
    FEED, LINE_ID, PARCEL, RINGS, RINGS_ID, TOKEN, TOWER_ID, TRAIN, UPLINK, UPLINK_ID, YARD,
    YARD_ID,
};
use crate::GameDataSet;
use crate::trainer_rematches::command as op;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
const LEGEND: &[u8] = b"#.V_|!6UEeSHRPQZ~lm7oX=8abcfgjit[]-qvwhprsANWI^,:+BDFKLMu012345<>@()Yy{}";
const FLOORS: [(&str, &str, &[&str], &str); 3] = [
    (
        YARD,
        "mn_depot_yard",
        &[
            "#^VVVV^VVVV^VVVV^VVVV^V#",
            "|+:::ab+::::::ab+::>7+:!",
            "|,KK,cf,LKD,D,cf,KK,@..!",
            "|,::.KK,::B,F,::.t+.ab,!",
            "|,KD,::.D,F,tKKK,D,.cf,!",
            "|,:FLKK,B,:.D+::.BK,::.!",
            "|,.:::t,FKD,F,LKKF+.Rt,!",
            "|gji[[M[[[M[[[M[[[[gji,!",
            "|~~~~~~lummmo~~~~~~~~~~!",
            "|]6<]]S+M]]]R]]M+t]]]P]!",
            "|,:.t,:.B,R,t,.B,D,D,@.!",
            "|,KKDKK,B,t,KD,F,B,FKK,!",
            "|,::B+:.B,D,:B,:.B,::t,!",
            "|,D,F,tKF,FK,FKK,FLK,R,!",
            "|,F--------------------!",
            "|,tKK,KKK,.U.R,KKLKKLK,!",
            "#______________________#",
        ],
        "RGB 31,26,17, 18,14,12, 13,9,9, 7,5,7",
    ),
    (
        RINGS,
        "mn_depot_rings",
        &[
            "#^VVVV^VVVV^VVVV^VVVV^V#",
            "|+:--------1+------>E+:!",
            "|,q4()h4hqhqhhh2hhhq@..!",
            "|,v+:::::v+::::::::2,1,!",
            "|,v,qhh1,v,q{}h0hq,v,v,!",
            "|,5,w+::.2,w+::::w,:.5,!",
            "|,v,v,q0hq,v,qh1,qhHhq,!",
            "|,1,v,v+::.v-2+Q,::::v,!",
            "|,:.2,v,1hhq,v,1hhhq,2,!",
            "|,1,w,w,::::.0,::::w,5,!",
            "|,v,v,q1,hhHhqh0hq,v,v,!",
            "|,v,v-------:::::2,v,v,!",
            "|,v,qhh0h{}Hhhh1,v,v,v,!",
            "|,5-----:---S--:-1,:.5,!",
            "|,q4hhh2hhh4hhh()qh4hq,!",
            "|,U<:::::::X+:::::::::.!",
            "#______________________#",
        ],
        "RGB 30,28,20, 16,16,13, 11,11,10, 6,6,8",
    ),
    (
        UPLINK,
        "mn_depot_uplink",
        &[
            "#^VVVV^VVVV^VVVV^VVVV^V#",
            "|+::3+:::>8+::r+:::3+::!",
            "|,r,F,3,D,@.r,s,KD,F,D,!",
            "|,sI:.p,3KKIs,pI:B,:Ip,!",
            "|,NWrKF,B+:Iy,NW,NWKKp,!",
            "|,:Is+:.r,KKy,pI.B+:Ip,!",
            "|KKIB,NWs,:IA,pK,r,DIp,!",
            "|+:IB,::B,rIy,pI.s,pIp,!",
            "|,NWFKr,B,sIY,pK,F,pNW,!",
            "|,pI::s,B,pIy,pI.:.rI:.!",
            "|,FIr,NWF,pIr,pNWK,sI3K!",
            "|,:Is,:::.pIs,pI::.pI::!",
            "|,KKBNWKKKpIY,rIKNWFKK,!",
            "|,:IB+::::pIy,sI::S+I:.!",
            "|,ZIF,NWK,FIA,pIr,KNW,.!",
            "|,U<:.F+:.:.y,F,s,:>e..!",
            "#______________________#",
        ],
        "RGB 29,27,20, 12,14,16, 8,9,12, 4,5,9",
    ),
];
pub(super) fn floor(map: &str) -> (String, u16, Vec<u8>, u8) {
    let (_, name, rows, _) = FLOORS
        .iter()
        .find(|entry| entry.0 == map)
        .expect("rail floor");
    let blocks = rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|c| LEGEND.iter().position(|v| *v == c).expect("rail tile") as u8)
        .collect();
    (name.to_string(), 24, blocks, 0)
}

impl GameDataSet {
    pub(super) fn rail_rooms(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        for (map, name, rows, palette) in FLOORS {
            let mut sheet = Sheet::new();
            ensure!(
                rows.iter().all(|row| row.len() == 24),
                "uneven floor {name}"
            );
            for &key in LEGEND {
                let block = if rows.iter().any(|row| row.as_bytes().contains(&key))
                    || (map == YARD && key == b'=')
                {
                    art::draw(key)
                } else {
                    super::art::pixels::Block::solid(1, 3)
                };
                sheet
                    .append(&block)
                    .with_context(|| format!("{map} fitting {}", char::from(key)))?;
            }
            sheet.publish(self, files, name)?;
            let colors = [
                palette,
                "RGB 27,27,25, 14,16,17, 7,9,12, 2,3,6",
                "RGB 31,30,23, 31,21,6, 22,10,3, 7,4,4",
                "RGB 31,29,26, 30,10,10, 17,3,7, 5,2,7",
                "RGB 24,31,31, 5,25,29, 3,13,17, 1,4,9",
                "RGB 30,31,23, 10,29,16, 2,14,12, 2,5,8",
                "RGB 31,26,19, 23,13,9, 14,6,8, 5,3,8",
                "RGB 30,24,31, 20,13,26, 11,7,17, 4,3,9",
            ];
            files.insert(
                format!("gfx/tilesets/{name}.pal"),
                colors.join("\n").into_bytes(),
            );
        }
        self.radio_room(
            YARD,
            YARD_ID,
            ("MN_RADIO_PORTER", "SPRITE_SAILOR", (19, 21)),
            links(&[
                (23, 31, 30, LINE_ID, 6),
                (5, 19, 20, RINGS_ID, 2),
                (41, 3, 4, UPLINK_ID, 2),
            ]),
            &[
                (12, 19, "MnRadioRoute"),
                (13, 19, "MnRadioRoute"),
                (42, 19, "MnRadioShunt"),
                (43, 19, "MnRadioShunt"),
                (22, 17, "MnRadioTrain"),
                (23, 17, "MnRadioTrain"),
            ],
            &[("MAPCALLBACK_TILES", "MnRadioYardTracks")],
        )?;
        self.radio_room(
            RINGS,
            RINGS_ID,
            ("MN_RADIO_BAGGER", "SPRITE_SCIENTIST", (6, 17)),
            links(&[(5, 31, 30, YARD_ID, 4), (41, 3, 4, UPLINK_ID, 4)]),
            &[
                (30, 15, "MnRadioParcel"),
                (31, 15, "MnRadioParcel"),
                (30, 14, "MnRadioParcel"),
                (31, 14, "MnRadioParcel"),
                (24, 26, "MnRadioRings"),
                (25, 26, "MnRadioRings"),
            ],
            &[("MAPCALLBACK_TILES", "MnRadioLoopGate")],
        )?;
        self.radio_room(
            UPLINK,
            UPLINK_ID,
            ("MN_RADIO_MOSS", "SPRITE_ROCKET", (37, 11)),
            links(&[
                (5, 31, 30, YARD_ID, 6),
                (41, 31, 30, RINGS_ID, 4),
                (21, 3, 4, TOWER_ID, 2),
            ]),
            &[(36, 27, "MnRadioUplink"), (37, 27, "MnRadioUplink")],
            &[("MAPCALLBACK_OBJECTS", "MnRadioDriver")],
        )?;
        Ok(())
    }
}

pub(super) fn scripts(s: &mut Scripts) {
    for name in [
        "Rings", "Uplink", "Bridge", "EmptyBox", "FullBox", "NoToken",
    ] {
        let id = format!("MnRadio{name}");
        put(s, &id, [op("jumptext", &[&format!("{id}Text")])]);
    }
    put(
        s,
        "MnRadioRoute",
        [
            op("checkevent", &[TRAIN]),
            op("iftrue", &["MnRadioBridge"]),
            op("checkevent", &[TOKEN]),
            op("iftrue", &["MnRadioTrain"]),
            op("jumptext", &["MnRadioRouteText"]),
        ],
    );
    put(
        s,
        "MN_RADIO_PORTER",
        [op("faceplayer", &[]), op("sjump", &["MnRadioRoute"])],
    );
    put(
        s,
        "MN_RADIO_BAGGER",
        [op("jumptextfaceplayer", &["MnRadioRingsText"])],
    );
    let mut train = Vec::new();
    train.extend(when(TRAIN, "MnRadioBridge"));
    train.extend(unless(TOKEN, "MnRadioNoToken"));
    train.push(op("jumptext", &["MnRadioBoothText"]));
    put(s, "MnRadioTrain", train);
    let mut crossing = Vec::new();
    // Replace the six blocked car sections with rails and a single bridge.
    for x in [14, 16, 18, 20, 22, 24] {
        let tile = if x == 22 { b'=' } else { b'~' };
        let id = LEGEND.iter().position(|&v| v == tile).expect("yard track");
        crossing.push(op("changeblock", &[&x.to_string(), "16", &id.to_string()]));
    }
    crossing.push(op("end", &[]));
    put(s, "MnRadioBridgeOpen", crossing);
    put(
        s,
        "MnRadioYardTracks",
        [
            op("checkevent", &[TRAIN]),
            op("iffalse", &["MnRadioDone"]),
            op("scall", &["MnRadioBridgeOpen"]),
            op("endcallback", &[]),
        ],
    );
    put(
        s,
        "MnRadioLoopGate",
        [
            op("checkevent", &[TOKEN]),
            op("iffalse", &["MnRadioDone"]),
            op("changeblock", &["22", "30", "1"]),
            op("endcallback", &[]),
        ],
    );
    put(
        s,
        "MnRadioDriver",
        [
            op("checkevent", &[TOKEN]),
            op("iffalse", &["MnRadioDone"]),
            op("disappear", &["MN_RADIO_MOSS"]),
            op("endcallback", &[]),
        ],
    );
    let mut driver = vec![op("faceplayer", &[])];
    driver.extend(when(TOKEN, "MnRadioEnd"));
    driver.extend(unless(FEED, "MnRadioFeedFirst"));
    driver.extend(say("MnRadioMOSSSeenText"));
    driver.extend([
        op(
            "winlosstext",
            &["MnRadioMOSSWonText", "MnRadioMOSSLostText"],
        ),
        op("loadtrainer", &["GRUNTM", "MN_RADIO_MOSS"]),
        op("startbattle", &[]),
        op("reloadmapafterbattle", &[]),
        op("setevent", &[TOKEN]),
        op("disappear", &["MN_RADIO_MOSS"]),
        op("jumptext", &["MnRadioMOSSAfterText"]),
    ]);
    put(s, "MN_RADIO_MOSS", driver);
    let mut shunt = Vec::new();
    shunt.extend(when(TRAIN, "MnRadioBridge"));
    shunt.extend(unless(TOKEN, "MnRadioNoToken"));
    shunt.extend([
        op("opentext", &[]),
        op("writetext", &["MnRadioShuntText"]),
        op("yesorno", &[]),
        op("iffalse", &["MnRadioStay"]),
        op("closetext", &[]),
        op("setevent", &[TRAIN]),
        op("scall", &["MnRadioBridgeOpen"]),
        op("refreshmap", &[]),
        op("jumptext", &["MnRadioYardClearText"]),
    ]);
    put(s, "MnRadioShunt", shunt);
    put(
        s,
        "MnRadioParcel",
        [
            op("checkevent", &[PARCEL]),
            op("iftrue", &["MnRadioEmptyBox"]),
            op("opentext", &[]),
            op("writetext", &["MnRadioParcelText"]),
            op("waitbutton", &[]),
            op("verbosegiveitem", &["HYPER_POTION", "1"]),
            op("iffalse", &["MnRadioBagFull"]),
            op("setevent", &[PARCEL]),
            op("closetext", &[]),
            op("end", &[]),
        ],
    );
    put(
        s,
        "MnRadioBagFull",
        [op("closetext", &[]), op("sjump", &["MnRadioFullBox"])],
    );
}
