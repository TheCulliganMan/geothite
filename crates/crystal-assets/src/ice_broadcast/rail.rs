//! The old underground mail railway cuts across B5. The post train
//! blocks the only north crossing. The east end of B7 can only be
//! reached by following the sorting loop to its last car, lift E.
mod art;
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
const LEGEND: &[u8] = b"#.V_|!6UEeSHRPQZ~lm7oX=8abcfgjit[]-qvwhprsANWI";
const FLOORS: [(&str, &str, &[&str], &str); 3] = [
    (
        YARD,
        "mn_depot_yard",
        &[
            "#VVVVVVVVVVVVVVVVVVVVVV#",
            "|....ab.......ab....7..!",
            "|.RR.cf.gji.R.cf.RR....!",
            "|....RR...R.R....t..ab.!",
            "|.RR....R.R.tRRR.R..cf.!",
            "|..gjiR.R...R....RR....!",
            "|.....t.RRR.R.gjiR..Rt.!",
            "|gji[[R[[[R[[[R[[[[gji.!",
            "|~~~~~~lmmmmo~~~~~~~~~~!",
            "|]6]]]S.R]]]R]]R.t]]]P]!",
            "|...t...R.R.t..R.R.R...!",
            "|.gjiRR.R.t.RR.R.R.RRR.!",
            "|...R...R.R..R...R...t.!",
            "|.R.R.tRR.RR.RRR.RRR.R.!",
            "|.R--------------------!",
            "|.tRR.RRR..U.R.gjiRgji.!",
            "#______________________#",
        ],
        "RGB 28,29,26, 20,21,18, 14,14,13, 6,6,7",
    ),
    (
        RINGS,
        "mn_depot_rings",
        &[
            "#VVVVVVVVVVVVVVVVVVVVVV#",
            "|..--------v.-------E..!",
            "|.qHhhhHhqhqhhhHhhhq...!",
            "|.v......v.........v.v.!",
            "|.v.qhhH.v.qhhhHhq.v.v.!",
            "|.w.w....w.w.....w...w.!",
            "|.v.v.qHhq.v.qhH.qhHhq.!",
            "|.v.v.v....v-v.Q.....v.!",
            "|...v.v.hhhq.v.Hhhhq.v.!",
            "|.v.w.w......w.....w.w.!",
            "|.v.v.qH.hhHhqhHhq.v.v.!",
            "|.v.v-------.....v.v.v.!",
            "|.v.qhhHhhhHhhhH.v.v.v.!",
            "|.w---------S----w...w.!",
            "|.qHhhhHhhhHhhhHhqhHhq.!",
            "|.U........X...........!",
            "#______________________#",
        ],
        "RGB 31,29,21, 23,21,13, 15,14,9, 5,5,6",
    ),
    (
        UPLINK,
        "mn_depot_uplink",
        &[
            "#VVVVVVVVVVVVVVVVVVVVVV#",
            "|...Z.....8...r....Z...!",
            "|.r.Z.Z.Z...r.s.ZZ.Z.Z.!",
            "|.sI..p.ZZZIs.pI.Z..Ip.!",
            "|.NWrZZ.Z..Ip.NW.NWZZp.!",
            "|..Is...r.ZZp.pI.Z..Ip.!",
            "|ZZIZ.NWs..IA.pZ.r.ZIp.!",
            "|..IZ...Z.rIp.pI.s.pIp.!",
            "|.NWZZr.Z.sIp.pZ.Z.pNW.!",
            "|.pI..s.Z.pIp.pI...rI..!",
            "|.ZIr.NWZ.pIr.pNWZ.sIZZ!",
            "|..Is.....pIs.pI...pI..!",
            "|.ZZZNWZZZpIp.rIZNWZZZ.!",
            "|..IZ.....pIp.sI..S.I..!",
            "|.ZIZ.NWZ.ZIA.pIr.ZNW..!",
            "|.U...Z.....p.Z.s...e..!",
            "#______________________#",
        ],
        "RGB 24,30,31, 14,20,25, 7,12,18, 2,4,8",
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
                "RGB 29,30,31, 16,21,24, 8,11,15, 2,4,8",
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
