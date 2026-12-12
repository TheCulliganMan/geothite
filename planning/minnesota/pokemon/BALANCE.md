# Northwoods roster balance

## Lakelight signatures

Each [signature](lakelight-moves.json) belongs to one active Minnesota
Pokémon and uses its stronger attacking stat. Each move has 100 base
accuracy. Paw Trail skips the accuracy check even through evasion boosts.
Pokémon that have already passed the listed level can use the Move Reminder.
Existing party moves and spent PP stay intact.

| Pokémon | Level | Move | Type | Class | Power | PP | Battle effect |
| --- | ---: | --- | --- | --- | ---: | ---: | --- |
| Choirbog | 33 | Bog Chord | Poison | Special | 75 | 15 | 30% chance to lower the foe’s Special Attack |
| Mothosaic | 34 | Tile Veil | Psychic | Special | 70 | 15 | 20% chance to lower the foe’s accuracy |
| Kensigard | 34 | Rune Stomp | Ground | Physical | 75 | 15 | 50% chance to lower the foe’s Speed |
| Greytag | 36 | Grey Tag | Fighting | Physical | 55 | 15 | Increased priority |
| Rivetqueen | 38 | Hive Rivet | Steel | Physical | 75 | 15 | 30% chance to raise Rivetqueen’s Defense |
| Waywolf | 38 | Paw Trail | Fairy | Physical | 75 | 15 | Ignores accuracy and evasion |
| Goalossus | 43 | Bank Shot | Ice | Physical | 85 | 10 | 20% chance to lower the foe’s Defense |
| Reverloon | 43 | Loon Echo | Ghost | Special | 80 | 15 | 30% chance to confuse |
| Thundraze | 45 | Herd Roll | Electric | Physical | 110 | 10 | Thundraze takes recoil damage |
| Pyropine | 46 | Sap Flare | Fire | Special | 90 | 10 | 20% chance to burn |
| Polarisma | 46 | Pole Star | Electric | Special | 85 | 10 | 30% chance to paralyze |
| Verdigrim | 47 | Patina Fang | Poison | Physical | 85 | 10 | 40% chance to poison |

The first League team’s Mothosaic trades Psychic for Tile Veil. Champion
Casey’s Choirbog trades Sludge Bomb for Bog Chord. In the Puzzle Gyms edition,
the Master teams also use Herd Roll, Pole Star, Bank Shot, Hive Rivet and
Sap Flare. Each replaces an attack of the same type. Party levels, held
items, species and rewards stay the same.

## Northstar Battles

The campaign has **225 active species in 99 families**. At level 36,
Cyprielle learns Slipper Waltz, Borealynx learns Rimebrand and Voyagear
learns Paddle Sweep. Installing the latter two [starter signatures](starter-signature-moves.json)
and the seven original attacks in the [move supplement](northstar-moves.json)
brings the Keepsakes catalog from 270 to 279 moves.

The supplement adds 28 lessons for the seven attacks, adds 14 lessons for
existing moves and brings two attacks forward. Each of these 44 lessons
belongs to a different active species. Evolution levels, base stats and
machine lists stay unchanged.

| Attack | Type and category | Power | PP | Learners and levels | Effect |
| --- | --- | ---: | ---: | --- | --- |
| Gale Arc | Flying, special | 70 | 15 | Dakotaskip 32, Inverveil 34, Parafloss 38, Gloamowl 38, Noctector 38, Whitewhirl 39, Shawlter 43 | 20% chance to lower Speed |
| Reed Lash | Grass, physical | 75 | 15 | Stembolt 32, Muffiend 36, Shedstag 36, Marshrack 41 | 20% chance to lower Defense |
| Wraith Hook | Ghost, physical | 70 | 15 | Crowscare 29, Wreckquiem 32, Doublehex 36 | 20% chance to lower Attack |
| Floe Ram | Ice, physical | 75 | 15 | Skimnymph 27, Plowzer 36, Rimeguard 45 | 20% chance to flinch |
| Ore Glint | Steel, special | 70 | 15 | Cartick 26, Mesablast 38, Musketunge 46 | 10% chance to lower Special Defense |
| Wake Split | Water, physical | 65 | 20 | Mudnip 25, Crosspout 26, Trollure 27, Rakehorn 28 | 20% chance to lower Speed |
| Ridge Coil | Dragon, physical | 75 | 15 | Lasserp 34, Rimefoil 37, Barbelisk 39, Pelletank 40 | Single hit |

Skimnymph earns Floe Ram a level before it evolves. Rimefoil can then use
its stronger Attack stat for both Ice and Dragon without waiting for Outrage.
Crappeller learns Tip-Up Strike at 46, restoring access to a move whose
only previous learner was retired. Pupump earns Poison Jab at 54 so it can
carry the move into Mosquitan's level-55 evolution.

Taconib's Metal Claw moves from 13 to 9 and Dynarill's Dragonbreath from
39 to 28. Trailpup gains Mud-Slap at 7. Chorip and Kettlurk gain Bubblebeam
at 25 and 32 respectively. Rondive gains Signal Beam at 25. Trapnack and
Verdigrim gain Iron Head at 33 and 42. Torrout, Squeakurd and Popummel gain
Vital Throw at 32, 33 and 38. Greytag gains Double Kick at 35.

The supplement records 18 campaign type differences from the standalone
Pokédex, including the champion's Poison/Fairy Choirbog. The softshell turtles
follow the [Fire/Water revision](REVISION-TASKS.md). Hissip learns Water Gun at
11, Crosspout learns Wake Split at 26 and Contrakett learns Waterfall at 42.

Use `audit_pokemon_balance PACK planning/minnesota/pokemon --check-active`
on the revised Northstar pack. This mode compares the active species with
their authored campaign profiles and allows the pack to retain inactive
records. The separate `--check-pack` publication check still requires an exact
roster match. Both use the production battle engine. The campaign check also
exercises each new attack at its earned level and requires a dependable
attack for each type of every final or standalone species by level 45 or
evolution, whichever comes later. The move's attacking stat must be at least
75% of the stronger one. Reminder-only moves and machines do not qualify.

On the Keepsakes parent, 79 of 99 final or standalone species met that
standard for every type. In Battles all 99 meet it, covering 193 species
and type combinations. Trailpup's new Mud-Slap also brings the number of
ordinary first stages that earn a primary-type attack by level 10 from
93 to 94 out of 94. The active roster passes checks across 22,500 default
move sets, 662 isolated battles and 126 evolution boundaries.

## Historical publication results

Current authoring restores **LINE087 Jotlet → Memofold → Recallisk** without replacing another family: **223 active species / 101 families**, all three pure Psychic. Approved base-stat totals are **285 / 390 / 500**, with level **24 / 44** evolutions; Recallisk is **90 / 50 / 80 / 45 / 110 / 125**. The source remains 313 species. Reflect and Light Screen are earned level-up moves, with only actual Crystal TM/HM tokens in the machine list.

The final `content-packs/northwoods-sticky-v1.crystalpack` contains **474 species / 270 moves** and passes `--check-pack` with **zero findings**, **22,300 default move sets**, **631 real damage/PP battles** and **122 evolution boundaries**. All six native views and candidate 13 full web integration are verified; all three native production tests pass and release 13 is published, with 2,038 exact public-byte plus six status checks passing. [The restoration runbook](../../../docs/northwoods-sticky-notes.md) records the exact pipeline and preservation checks. The prepack in-memory check also passed and remains retained. Frozen release12 and Fairy-v2 counts below remain historical proof for 220 species.

The frozen published [Fairy pass](../../../docs/northwoods-fairy.md) covers all **220 active
species in 100 families** against authored gym aces at **12, 16, 21, 25, 30, 35,
40 and 45**, followed by the **48–53** League. All 313 authored base-stat spreads
are preserved. Thirteen regional and thirteen returning species gain Fairy;
returning species retain their native moves and gain authored Fairy progression.
The final `northwoods-fairy-v2.crystalpack` has 471 species and 270 moves with exhaustive
per-move categories. Its audit passes with **zero progression findings** across
22,000 default move sets, 623 real damage/PP battles and 120 evolution boundaries.

[The decision record](fairy-balance.json) contains every retype and counter change.
Fairy threatens nine of eleven Dragons, eighteen of twenty-three Dark types and
twenty of twenty-two Fighting types. Poison super-effective targets rise from 25 to 31;
Steel rises from 27 to 37. Fairy itself has practical Poison/Steel answers, including physical
Poison Jab and earlier earned STAB. Existing strong Bugs keep their stat budgets.

The [policy](balance-policy.json) preserves different power bands and evolution
commitments. Ordinary final forms range from **445 to 550** total base stats.
Starters share **318 / 405 / 530**, evolve at **16 / 36**, and use Medium Slow
growth. Legendary and mythical totals remain **580–600**. Mosquitan retains its
**300 / 420 / 600** line, Slow growth, and **30 / 55** evolution levels.
Existing stat spreads were retained after review, including the stronger Bugs.

## Bugs keep their strength

Early evolution remains an advantage. Regalarch keeps **490** total stats and
its level-18 evolution; Dakotaskip keeps **475** and level 22. Their improvements
continue through the campaign instead of ending after the opening routes.

| Family role | Dependable Bug move access | Later payoff |
| --- | --- | --- |
| Regalarch / Dakotaskip, fast special attackers | Signal Beam at 24 | Existing X-Scissor at 44; speed and support utility |
| Hatchrush / Mothosaic, special attackers | Signal Beam at 24 | Water or Psychic coverage and Baton Pass |
| Rivetqueen / Skeeterex / Trapnack, physical attackers | X-Scissor at 28 | Rivetqueen also gets accurate Iron Head at 40 |
| Windhopper / Panoplite / Barricant, physical attackers | X-Scissor at 28 | Electric, Rock or Poison coverage |
| Wrigglet / Pupump / Mosquitan, rare late investment | Signal Beam at 28 / 30; inherited thereafter | X-Scissor at evolution, Megahorn, and Bog Siphon |

## Move and evolution changes

Most ordinary late learnsets were brought into the campaign's level range.
Dependable attacks now arrive before the League; high-power finishers and
special signatures can still reward later training. The lynx starter's authored
curve stays intact. Inheritance checks follow the earliest evolution path and
exclude missed level-one reminder moves.

Pouchid gets special Mega Drain at level9 and Birchit gets physical Aqua Jet at
level9. Both can use their stronger attacking stat before the level-12 first gym,
matching Kindlit's useful early Ember. An explicit starter check protects this
under the permanent split.

Physical Steel specialists get Iron Head instead of relying entirely on
Iron Tail's accuracy. The hockey and frost-fighter lines gain Ice Punch.
Type-changing evolutions get usable attacks for their new types, and physical,
special and mixed attackers retain appropriate options. Support moves remain;
several were rescheduled so the four default moves do not become all status,
conditional damage or unreliable finishers.

Trollure, Castoroar and Liftruss also get physical Waterfall on time, so their
Water attacks can use their higher Attack stat under the permanent split.

Four modest evolution payoffs arrive sooner: Castorock evolves at **32**,
Tamarunt at **30**, and both fossil lines at **34**. The stronger late-evolving
lines retain their longer commitments. Canonical profiles, the editable move and
family mirrors, and the [readable Pokédex](POKEDEX.md) are synchronized.

## Repeatable verification

The final rebuilt pack was verified against current authoring:

```sh
target/agent-northwoods-moves/fairy-ui/debug/audit_pokemon_balance \
  content-packs/northwoods-sticky-v1.crystalpack \
  planning/minnesota/pokemon --check-pack
```

`--check-pack` also rejects published stats, types, growth, TMs, level moves or
evolutions that differ from current authoring. `--check` uses the pack only as a
mechanics reference and tests current profiles in memory, which is useful while
art is being revised. Neither mode publishes a pack or changes source data.

The audit checks every species' role budget, evolution window, early primary
attack, both types' attack access by level 30 or evolution, and a dependable
attack suited to its stronger offensive stat by level 45 or evolution.
Night Shade and Magnitude can fill early type access; they do not satisfy the
stronger-stat attack floor. TMs and reminder-only moves do not satisfy these
natural learnset requirements.

The earlier 219-species production-engine checkpoint covered **21,900 default move sets** across levels 1–100,
**620 battles** requiring real PP expenditure and damage, and all **119 level
evolution boundaries**, including rejection one level early. These checks
establish usable roster data. An earned campaign playthrough is still needed
once regional encounter placement is implemented, to assess availability,
experience pacing, team composition and boss difficulty together.

Local content packs and verification scratch output remain ignored. No returning
species, move power values, maps, encounter tables or audio programs were edited.

## Verified local result

The [balanced local pack](../../../content-packs/northwoods-balanced-v1.crystalpack)
contains **471 maps, 470 species and 264 moves**. All **377 audio programs** match
their PCM hashes, frame counts and loop ranges. Published roster checks pass,
including exact current level moves and all evolution data. A stale-pack control
correctly rejected an earlier Waterfall learnset.

The full authored catalog regression, extension preservation regression, 15
focused catalog/sprite regressions, two split regressions and two audit-tool
regressions pass. These include preserving the original 251 species and their
learnsets, plus original audio and runtime files.

Changed Rust files pass formatting. Workspace `cargo fmt --all -- --check` still
fails on existing formatting beginning in `crates/offset-allocator/src/lib.rs:408`.
Required all-target Clippy stops on the existing `bad_bit_mask` error in
`crates/crystal-core/src/multiplayer/mod.rs:1332`. A diagnostic run allowing that
lint also encounters existing `never_loop` errors in the asset library. With
those two existing lint classes allowed for diagnosis, the audit binary has no
new Clippy warnings. No workspace lint exemptions were added.
