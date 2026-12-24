# Two stops west of Brainerd

From Brainerd, head west on Route 15 to fish at Detroit Lakes. Route 16
continues west to Moorhead. A blue Apricorn from the co-op makes a Lure Ball
for the return trip. Sol's Thawbonnet can learn Ice Beam at the lake.

Both stops use existing buildings, objects and walking lanes. The new
activities are optional. The Glacier Line, the Itasca report and every
badge requirement are unchanged.

## Moorhead

The seedling swap and the gardener's tomatoes suggested a press run like a
[Fargo–Moorhead community garden](https://www.growingtogetherfm.org/join-a-garden).
The westbound Route 16 signs point to it south of the Mart.
From the west end of Route 16, walk left from (0,24) into Moorhead at
(31,12). At (21,16), face right and read the co-op sign beside the planter.
Choose one color for a free sample. Choose MORE for the other four colors.
The gardener walking just south of the table sells all seven Apricorns
for 200 each. The regular Mart still stocks its own goods.

| Apricorn | Ball | Apricorn | Ball |
| --- | --- | --- | --- |
| Green | Friend | Black | Heavy |
| Blue | Lure | White | Fast |
| Red | Level | Pink | Love |
| | | Yellow | Moon |

The press checks the chosen fruit and gives the Ball before taking the
fruit. A full Ball pocket or a canceled choice leaves the sample and
ingredients available. The first successful press sets
`EVENT_MN_RED_RIVER_SAMPLE` for **all** colors. Sol still trades Thawbonnet
for Stembolt at (7,4) in the Center. Western Route 16 has level 32 Stembolt
in the grass at all hours. The cabin lesson lets BLOOM learn Ice Beam
before level 38. The Prairie Run helper and the clinic volunteer still give
their separate rewards.

## Detroit Lakes

From Route 15, step west from (0,24) to (47,18). Go south to City Beach.
Stand on the west end of the pier at (17,28), face left and cast any rod.
The [public fishing pier on Little Detroit Lake](https://cityofdetroitlakes.com/?DE=493620F3-0FC2-4D9A-9CB4-1FB6A9B0ABFC&SEC=3C684C59-1912-42B2-8658-C22091C4E8EA)
inspired the shore activity. A canoe works too.

| Rod | Local addition | Base level |
| --- | --- | --- |
| Old | Jiglet | 10 |
| Good | Trollure | 24 |
| Super | Crappeller | 40 |

A fishing battle or a fish landed during an outing anywhere in town sets
`EVENT_MN_DETROIT_BITE`. Releasing the fish counts. Casting without a bite,
wild swimming encounters and fishing in another town give no credit.
Talk to the angler at (21,29) to collect three Lure Balls. If the pocket
is full the angler holds the prize. Only a successful handoff sets
`EVENT_MN_DETROIT_TACKLE`.

East of the pier, enter the canoe cabin at (33,27). The host at (3,3)
offers free Ice Beam lessons to compatible partners after the first bite
or the ranger's Route 19 survey. An existing survey completion counts.
The host remembers the ranger's corrected arrow. Decline the offer for a
tip about BLOOM, Sol's Thawbonnet. The three new rod species cannot learn
Ice Beam. Any compatible partner qualifies without a trade. The lesson can
be repeated and never spends the angler's reward. The apprentice's postcard
response remains available. Kitty still trades Boomruff for Flossail in
the Center at (1,5).

## Guide references

The [Guide index](https://geothite.ryanculligan.com/guide/v1/index.json)
for the Shores client at `4dbaecc3` identifies the map source as `4cc9000a`.
Desktop 2026122305 retained the 2026122304 hosted pack, SHA-256
`c8b25ff92c9a7951c4d7f81deeb2d0a310dc2b997781b17bd09cd5646080dac0`.
The links describe the starting rooms. The new services are installed by
[western_towns](../../../crates/crystal-assets/src/western_towns.rs) when
the runtime opens that pack. An earlier Guide cannot show new scripts.

| Room | Entry script | What changes |
| --- | --- | --- |
| [MnMoorhead](https://geothite.ryanculligan.com/guide/v1/rooms/MnMoorhead.json) | `MN_MOORHEAD_COMMUNITY_STARTS` | Sample or paid recipe, confirmation, pocket check |
| MnMoorhead | `MN_MOORHEAD_GARDENER` | Both Prairie Run greetings open the co-op stock |
| [MnDetroitLakes](https://geothite.ryanculligan.com/guide/v1/rooms/MnDetroitLakes.json) | `MN_DETROIT_DOCK_ANGLER` | Water-level hint, first bite, full pocket or return |
| [MnDetroitLakesCanoeCabin](https://geothite.ryanculligan.com/guide/v1/rooms/MnDetroitLakesCanoeCabin.json) | `MN_DETROIT_CANOE_HOST` | Fishing or survey credit opens the native move tutor |

[Route 15](https://geothite.ryanculligan.com/guide/v1/rooms/MnR15C00R00.json)
sign `MN_R15_SIGN_01` at (3,21) advertises Ice Beam.
[West Route 16](https://geothite.ryanculligan.com/guide/v1/rooms/MnR16C00R00.json)
sign `MN_R16_SIGN_MOORHEAD` at (4,22) names both stops.
[East Route 16](https://geothite.ryanculligan.com/guide/v1/rooms/MnR16C01R00.json)
sign `MN_R16_SIGN_SEED` at (78,22) on the combined route map still explains
the Prairie Run. The [clinic offers](trades.json) are unchanged.

Fishing tables lie outside the Guide's encounter list. The private pier
group is in [detroit.rs](../../../crates/crystal-assets/src/western_towns/detroit.rs).
The fishing engine credits the battle on the same transaction as the roll.
The isolated controller fixtures take `CRYSTAL_WEST_PACK`. Set
`CRYSTAL_WEST_FRAMES` for field images and `POKEGEAR_PC_RENDER_DIR` for the
fullscreen party picker. Neither fixture uses an existing player save.

- `moorhead_press::west_moorhead_press_from_route_16_preserves_fruit_and_charges_after_continue`
  buys a green Apricorn, tests cancellation and a full pocket, collects the
  sample, exits, reloads and pays for the next Ball.
- `detroit_pier::west_detroit_pier_bite_tackle_and_ranger_return` fishes from
  the pier using an Old Rod, checks the payout across a save, declines and
  cancels the offer, then teaches a level 32 Thawbonnet with four moves.
  A separate arrival through the Route 19 gate uses existing survey credit
  and a free move slot. Both visits leave through the cabin door.
