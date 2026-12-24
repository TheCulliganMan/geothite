//! Three levels of the old mail works. Every lift has a matching letter
//! at both ends and an adjacent safe arrival. Only the hatch in B3 leads
//! to the broadcast rooms. The barred east vault has no public stair.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::art::pixels::Sheet;
use super::{EXCHANGE, EXCHANGE_ID, LINE_ID, SORTING, SORTING_ID, UNION, VAULT, VAULT_ID};
use crate::GameDataSet;
use crate::minnesota_talk::street_homes::{resident, warp};

pub(super) mod fittings;
mod machines;

// The scripts restore block 1 under raised shutters. ~ , + are cast shadows,
// h n are recessed services and - l r i are painted loading lanes.
const LEGEND: &[u8] = b"#.X|!V_123UABCDRHSTKPQ*:=abcdefwxyz~,+M-lrihn";
const FLOORS: [(&str, &str, &[&str], &str); 3] = [
    (
        SORTING,
        "mn_depot_sorting",
        &[
            "#VV*VVVVMVVVV*VV#",
            "|1l--He+~S:A~~HH!",
            "|iRR,~e,.f:i.n~~!",
            "|,~R--e,.~:H,.HB!",
            "|H,RR,f,HH:RR,ri!",
            "|+.S+---H+======#",
            "|,abdhf,~.~R---H!",
            "|,~~R,ehHH,~.Rhh!",
            "|,H,h.eh~e,=X===!",
            "|rD.abcd,e,:,~C~!",
            "|,i.R----f,:nHi.!",
            "|RH---.U.~R:acbd!",
            "#_______________#",
        ],
        "RGB 30,23,14, 16,12,11, 12,9,9, 5,4,7",
    ),
    (
        EXCHANGE,
        "mn_depot_exchange",
        &[
            "#VV*VVVVMVVVV*VV#",
            "|Al---T2~~:+~bC~!",
            "|ibhThTi..:,T+i.!",
            "|,n.T,---b:,ba,T!",
            "|baab,Thn~:,nn.T!",
            "|+S--.bab,:,aawx!",
            "|,ThThT+~.:,~Pyz!",
            "|,ThThhab,==,~==!",
            "|,baab,~T,:+-iST!",
            "|,~~T+T---X---~T!",
            "|ab-~.Thab:,.baa!",
            "|Ul-b----~:,.~~T!",
            "#_______________#",
        ],
        "RGB 27,24,15, 10,16,17, 7,12,14, 3,6,9",
    ),
    (
        VAULT,
        "mn_depot_vault",
        &[
            "#VV*VVVVMVVVV*VV#",
            "|Dl-aKa3bb:aBl-K!",
            "|iK,~~a,wx:ai.n~!",
            "|,KKahaXyz:+.KK,!",
            "|,~~b--i-S:b,aS,!",
            "|bb,bhKhKK:+.a+K!",
            "|---a----~:K,~.K!",
            "|,aKbKahb,:KKa,a!",
            "|,~~a---b,X----a!",
            "|bb,~.KKb,:Khbbb!",
            "|+K,a----K:+.Q+K!",
            "|,n.aK,Ul-:a,~.K!",
            "#_______________#",
        ],
        "RGB 27,22,18, 14,12,17, 11,9,14, 5,4,9",
    ),
];

pub(super) fn floor(map: &str) -> (String, u16, Vec<u8>, u8) {
    let (_, name, rows, _) = FLOORS
        .iter()
        .find(|entry| entry.0 == map)
        .expect("mail floor");
    let blocks = rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|c| LEGEND.iter().position(|v| *v == c).expect("mail tile") as u8)
        .collect();
    (name.to_string(), rows[0].len() as u16, blocks, 0)
}

pub(super) fn links(pairs: &[(u16, u16, u16, &str, u16)]) -> Vec<Value> {
    pairs
        .iter()
        .flat_map(|&(x, y, arrival, map, to)| [warp(x, y, map, to), warp(x, arrival, map, to)])
        .collect()
}

impl GameDataSet {
    pub(super) fn mail_rooms(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        for (map, name, rows, palette) in FLOORS {
            let mut sheet = Sheet::new();
            ensure!(
                rows.iter().all(|row| row.len() == 17),
                "uneven floor {name}"
            );
            for &key in LEGEND {
                let block = if rows.iter().any(|row| row.as_bytes().contains(&key)) || key == b'.' {
                    fittings::draw(map, key)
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
                "RGB 27,27,25, 15,17,19, 8,10,14, 3,4,7",
                "RGB 31,30,23, 31,21,6, 22,10,3, 7,4,4",
                "RGB 31,29,26, 30,10,10, 17,3,7, 5,2,7",
                "RGB 24,31,31, 5,25,29, 3,13,17, 1,4,9",
                "RGB 30,31,23, 10,29,16, 2,14,12, 2,5,8",
                "RGB 31,25,16, 22,13,8, 13,7,6, 5,3,5",
                "RGB 29,25,30, 18,15,23, 10,8,15, 4,3,8",
            ];
            files.insert(
                format!("gfx/tilesets/{name}.pal"),
                colors.join("\n").into_bytes(),
            );
        }
        self.radio_room(
            SORTING,
            SORTING_ID,
            ("MN_RADIO_SORTER", "SPRITE_CLERK", (15, 20)),
            links(&[
                (15, 23, 22, UNION, 7),
                (3, 3, 4, EXCHANGE_ID, 2),
                (23, 3, 4, EXCHANGE_ID, 4),
                (31, 7, 8, VAULT_ID, 6),
                (29, 19, 20, EXCHANGE_ID, 8),
                (5, 19, 20, VAULT_ID, 8),
            ]),
            &[
                (6, 11, "MnRadioDirectory"),
                (7, 11, "MnRadioDirectory"),
                (18, 3, "MnRadioPost"),
                (19, 3, "MnRadioPost"),
                (24, 16, "MnRadioPassDoor"),
                (25, 16, "MnRadioPassDoor"),
            ],
            &[("MAPCALLBACK_TILES", "MnRadioSortingDoors")],
        )?;
        self.radio_room(
            EXCHANGE,
            EXCHANGE_ID,
            ("MN_RADIO_ROOK", "SPRITE_ROCKET", (27, 14)),
            links(&[
                (3, 23, 22, SORTING_ID, 4),
                (3, 3, 4, SORTING_ID, 6),
                (15, 3, 4, VAULT_ID, 2),
                (29, 3, 4, SORTING_ID, 10),
            ]),
            &[
                (4, 11, "MnRadioTube"),
                (5, 11, "MnRadioTube"),
                (26, 13, "MnRadioBreaker"),
                (27, 13, "MnRadioBreaker"),
                (28, 17, "MnRadioAid"),
                (29, 17, "MnRadioAid"),
                (20, 18, "MnRadioCut"),
                (20, 19, "MnRadioCut"),
            ],
            &[
                ("MAPCALLBACK_TILES", "MnRadioExchangeDoors"),
                ("MAPCALLBACK_OBJECTS", "MnRadioExchangeCrew"),
            ],
        )?;
        let (actor, obj) = resident("MN_RADIO_MEDIC", "SPRITE_NURSE", (25, 21), "DOWN");
        self.npcs
            .get_mut(EXCHANGE)
            .and_then(Value::as_array_mut)
            .context("B2 cast")?
            .push(serde_json::to_value(actor)?);
        self.map_scripts
            .get_mut("MnDepotExchange_MapEvents")
            .and_then(Value::as_array_mut)
            .context("B2 events")?
            .push(obj);
        self.radio_room(
            VAULT,
            VAULT_ID,
            ("MN_RADIO_PAX", "SPRITE_ROCKET", (25, 17)),
            links(&[
                (15, 23, 22, EXCHANGE_ID, 6),
                (15, 3, 4, LINE_ID, 2),
                (25, 3, 4, SORTING_ID, 8),
                (3, 3, 4, SORTING_ID, 12),
            ]),
            &[
                (14, 7, "MnRadioPowerFirst"),
                (15, 7, "MnRadioPowerFirst"),
                (18, 9, "MnRadioGrid"),
                (19, 9, "MnRadioGrid"),
                (28, 9, "MnRadioFiles"),
                (29, 9, "MnRadioFiles"),
                (20, 16, "MnRadioVaultGate"),
                (20, 17, "MnRadioVaultGate"),
                (26, 21, "MnRadioRoster"),
                (27, 21, "MnRadioRoster"),
            ],
            &[
                ("MAPCALLBACK_TILES", "MnRadioVaultDoors"),
                ("MAPCALLBACK_OBJECTS", "MnRadioVaultCrew"),
            ],
        )?;
        Ok(())
    }
}
