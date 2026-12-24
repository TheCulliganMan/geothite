# Northstar 2D cast

## Binding new encounters

Use an existing class and its regional portrait. Field names below are the
installed event keys in Shores. The game follows the trainer request to the
regional portrait and checks the original sheet before drawing the field art.
The Guide uses that same result. Map slots and coordinates are not identities.

| Class | Regional portrait and field design | Event sprite | Example template |
| --- | --- | --- | --- |
| FISHER | mn_portrait_fisher | SPRITE_FISHER | MN_GYM_6_TRAINER_2 |
| SWIMMERF | mn_portrait_swimmer_f | SPRITE_COOLTRAINER_F | MN_GYM_6_TRAINER_1 |
| BUG_CATCHER | mn_portrait_bug_catcher | SPRITE_BUG_CATCHER | MN_R06_T01 |

For runtime additions, inherit the validated portrait from the template
using `TrainerPortraitOverrides::inherit` before constructing the runtime.
Avoid deriving a trainer's portrait from a shared event sheet. For example,
Ryan is also a Fisher and has his own artwork. The existing swim class is
SWIMMERF. Packs with dedicated regional walking banks may use
`SPRITE_MN_PORTRAIT_FISHER` and `SPRITE_MN_PORTRAIT_SWIMMER_F` directly.
The indexed Cast sheets are recognized by their decoded palette and pixels.

## Trainer art ledger

Shores 2026122305 contains 413 regional trainer records in 46 classes after
runtime additions. The rows below group classes that share a source or
correction. Ordinary role keys use the prefix `mn_portrait_`. The retained
portraits are Northstar originals. Field work uses the 16×16 drawings in
[the cast renderer](../../../../crates/crystal-render-api/src/northstar_cast).

| Class | Baseline | Current selection |
| --- | --- | --- |
| BUG_CATCHER | 9 stock, 8 old straw hats | `bug_catcher` with a new net, cap, vest and bag in battle and on foot |
| BIRD_KEEPER | 9 stock, other fronts original | `bird_keeper` with a barred cage and a glove |
| CAMPER | 9 stock plus regional hikers and cyclists | `camper` with a bedroll or `mn_city_cyclist_m` |
| CHAMPION | Stock rematch | `champion` and the `mn_casey` field sprite for both parties |
| COOLTRAINERF | 4 stock | `cooltrainer_f` with a headband and ball |
| COOLTRAINERM | Ambiguous hand | `cooltrainer_m` with a ball in the raised hand |
| FIREBREATHER | 1 stock | `firebreather` with flame and topknot |
| FISHER | 5 stock, weak eyes on the original | `fisher` with a fly on the hat, vest and tackle, or `mn_cabin_ryan` |
| HIKER | 8 stock | `hiker` with staff and high pack |
| LASS | 1 stock | `lass` with puffs and a bow |
| PICNICKER | 4 stock plus regional hikers and cyclists | `picnicker` with pin cap or `mn_city_cyclist_f` |
| SAILOR | 2 stock | `sailor` with beard and neckcloth |
| SWIMMERF | Original with weak eyes and gear | `swimmer_f` with striped cap, goggles and beach ball |
| GRUNTM | Original with shared uniform aliases | `ice_agent`, `ice_operative`, `ice_enforcer`, `lode`. Station staff keep their three duty uniforms |
| EXECUTIVEM, OFFICER | Original with weak field identifiers | `executive_m` with insignia, `officer` with lantern |
| BOARDER, SKIER, BLACKBELT_T | Original, indistinct equipment | `boarder`, `skier`, `blackbelt_t` with board, pole and belt |
| POKEFANF, POKEFANM, POKEMANIAC | Original, repeated poses | `pokefan_f`, `pokefan_m`, `pokemaniac` with purse, paired balls and long coat |
| SCHOOLBOY, TEACHER, SCIENTIST, SUPER_NERD | Original, weak school and work details | `schoolboy`, `teacher`, `scientist`, `super_nerd` with case, book, lab coat and handheld |
| BEAUTY, GENTLEMAN, GUITARIST, YOUNGSTER | Original, shared face or costume | `beauty`, `gentleman`, `guitarist`, `youngster` with mirror, top hat, split quiff and blue cap |
| JUGGLER | Approved original | `juggler` with Cole's blue and gold fair jacket |
| MN_LEADER_AVRIN, MN_LEADER_BRANNIC, MN_LEADER_NOREK, MN_LEADER_ORLIS, MN_LEADER_SAVEN, MN_LEADER_SIVREN, MN_LEADER_TORVEN, MN_LEADER_VAREL | Approved originals, detached cane on Brannic's profile | Lowercase class key, with the cane attached to Brannic's sleeve |
| MN_ELITE_FERN, MN_ELITE_FLINT, MN_ELITE_HALDEN, MN_ELITE_VEIL | Approved originals | Lowercase class key |
| MN_RIVAL_REED, MN_TIMEKEEPER, MN_TRAIL_PHOTOGRAPHER | Approved originals | Lowercase class key across each story appearance |

### Routes and residents

The 48 numbered road additions and four Rose Walk visitors inherit the
actual template binding when installed. The rematch uses Casey's binding.
A class mismatch or an explicit binding on the target prevents inheritance.
These changes affect presentation only.

The direct stock field source was `SPRITE_BUG_CATCHER` on nine trainers
and eleven residents. The resident scripts have their own outfits.

| Civilian script | Field key |
| --- | --- |
| MN_NEIGHBOR_BEMIDJI_SAPLING, MN_NEIGHBOR_MANKATO_LEAF | mn_local_garden_kid |
| MN_NEIGHBOR_BW_FERN, MN_NEIGHBOR_MANKATO_FLUFF | mn_local_camper |
| MN_DL_LAKEWALK | mn_local_photo_kid |
| MN_DL_SHELLS, MN_NEIGHBOR_MARAIS_GREEN | mn_local_beachcomber |
| MN_MK_NEWSIE | mn_local_typesetter |
| MN_RC_BALL_KID | mn_local_gift_kid |
| MN_TRADE_STPAUL_DUCK | mn_local_runner |
| MN_W_BERRY_KID | mn_local_juice_kid |

The remaining field keys come from three sources. The [identity lookup](../../../../crates/crystal-bevy/src/bevy_shell/northstar_models.rs)
preserves authored actors and recognizes the shared event banks.
[Neighbors](../../../../crates/crystal-bevy/src/bevy_shell/northstar_field/neighbors.rs)
assigns the household and trade outfits, including Adena and Ryan.
[Posts](../../../../crates/crystal-bevy/src/bevy_shell/northstar_field/posts.rs)
assigns wardens and rangers. Tamarack uses her original native color sheet.
Outside Minnesota the engine still uses the pack's original class and field art.

### Native review

Use the [focused Guide export](../../../../docs/guide-actors.md#focused-sprite-review)
to obtain the current trainer and actor ledger. This includes inactive and
scheduled actors. Object slots identify a sample in a particular pack only.
Use map and script when comparing releases that have different populations.
Read the applied design and its actual pixels as well as the event sprite.
For example, one early Bug Catcher has the `SPRITE_YOUNGSTER` event key.
