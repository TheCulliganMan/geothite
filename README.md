# Geothite

A Rust implementation of Pokémon Crystal with browser and desktop clients,
multiplayer, and classic and 3D graphics. Game logic, rendering, audio, and
networking are implemented in this repository.

**[Play North Star](https://geothite.ryanculligan.com/#play)** starts in classic
2D on first use. In a dual-view release, open the arrow beside **Play** to
choose **Play in 3D** or **Play in 2D**. The browser remembers your choice.
The browser game, Northwoods Pokédex, Sound Explorer and
[desktop downloads](#play-from-a-download) share one homepage. Choose
**Continue** to resume a compatible local save or **New Game** to begin.
Switching tools keeps the game open. Use `/#play/multiplayer` for online
play. The direct 3D links are `/#play/3d` and `/#play/multiplayer/3d`.

Use **2D** and **3D** above the game, **Settings → 3D view**, or **F3**.
The browser downloads the extra renderer, workers and artwork only when
you choose 3D. From the title screen, a first switch loads it immediately.
During play, return to the map and choose **Save & switch** to resume there.
You can then switch in place for the rest of the session. If WebGPU startup
fails, choose **Try 3D with WebGL** or **Open in 2D** to use the same save.

**[North Star outings](planning/minnesota/outings.md)** expand the Minnesota
journey. Once you have a partner, open **Start → Outings** to camp with your
team, photograph a wild visitor or check the forecast before an ice fishing
derby. Visit two nurseries, furnish a cabin, collect festival stamps across
19 towns and take on six Battle Frontier courses after the Hall of Fame.
On the Outings grid, **Start** opens the Daybook with shortcuts to each
activity. Press **Select** there to see your cabin trophies and the next
goal for each one.

The [Windows, macOS and Linux downloads](#play-from-a-download) run offline.
For development, see [local setup](docs/game-content.md#northstar-website).
For a code edit, start with [building one component](#building-one-component).

**Minnesota 3D** uses the pack's regional artwork for creature
models in the field, on the water and in battles. Party and Pokédex portraits
turn in place. On desktop, press F3 for classic graphics. Set
`GEOTHITE_REDUCED_MOTION=1` to reduce optional movement. The browser reads
the device's reduced motion setting.

For First Light, use the [native 3D build and location check](docs/game-content.md#first-light-location-check)
with the standard Minnesota pack. The location check renders a single view
without opening a player save.

The [Minnesota gameplay update](docs/game-content.md#minnesota-gameplay-update)
builds locally from Beacon v7. Open the Journal for live opening levels,
optional puzzle hints and a record of the Dispatch investigation. Press
Select on a marked page to open directions. In battle, press Start on the
move list for field conditions, or highlight a reserve to check its matchup.

In the [Route 1 practice edition](docs/game-content.md#route-1-practice),
15 trainers between Winona and Rochester bring one or two partners at
levels 2–4. Walk up to a trainer for a battle, or pass on either side.
Nelson Farm heals the whole team for free.

**Lena's field test** starts on Route 1. Your childhood friend picks the
starter with an advantage over yours. Meet her at Nelson Farm, beat any two
of Brook, Lena and Pat, then climb the steps west of the farm. In the browser
game, beating Lena on the bluff earns a paw stamp on photo 02. That's your
Rochester Gym voucher. Entry is automatic. Deliver the envelope to Ivy at
the clinic before challenging Varel. Open **Start → Journal → Lena** to
find her next stop or browse the photos. Her team grows with yours through the League and a
rematch back home. See [the Friend edition](docs/game-content.md#josies-field-test).

**Northstar Sounds** has a [listening guide and offline pack instructions](docs/minnesota-score.md).
In [Nightfall](docs/minnesota-score.md#rebuilding-nightfall), open
`/#sounds/MUSIC_MN_MOTHLIGHT_LODGE` to hear **No One at the Piano**,
the slow dance in the dining room north of Grand Marais.
In [First Light](docs/minnesota-score.md#rebuilding-first-light), listen for
Lena’s whistle in **Six Frames Left** and its return in **Hold Still!**.
Grand Marais has **Canvas Sails**. The Elite Four share **Four Fronts**.
The opening film, title, character editor and Professor Tamarack each have
their own track. Find Reed under **Second Guess** and **Dare You Twice**.
Open `/#sounds/routes` to hear all 20 routes in order. Choose **Score**
to follow the melody, harmony, bass and percussion separately.
Open `/#sounds/games` for **MN · Minigames & Casino**. The collection starts
with all twelve games on the three Minneapolis floors. Search for a game by
name or choose **Play category** to continue through the fair and outings.

**Create a player** in Minnesota by choosing **New Game**. Use Up and Down
to move through Body, Face, Wear and Gear. Use Left and Right to change a
detail. Switching bases previews each Minnesota lead until you customize a
detail. After that, changing bases preserves your edits. Both have all 18
settings. **Select** mixes the look, **B** resets it and **A** accepts it.
Name your player next, before Professor Tamarack welcomes you.

Press **Start** (Enter) in the editor to see your 12-character design code,
try on eight coordinated outfits or undo your last appearance change. Select
**Enter Code** and use the arrows and **A** (X) to type a code. **B** (Z)
erases a symbol. A valid code previews the design without changing your name,
base or progress. Press **A** again in the editor to accept.

To change an existing character, open **Start → Trainer Card** and press
**Select** (Backspace). **A** applies the new look and **B** discards the
draft. Use the normal Save command to keep changes. Versions 24–26 keep their
original art until edited. Version 27 preserves the original six choices and
uses defaults for the new details. Version 28 saves need an updated client.
Keep a backup before saving if you still use an older build.

**[Northstar Beacon](docs/game-content.md#northstar-beacon)** builds locally
from Returning Current. In Beacon v7, check the two reports in Bemidji,
listen for Finn in the mine and read his meter with the Grand Rapids tech.
Choose **Next Partner** and **Send** when several Pokémon can help. The crew
remembers each helper by name. Your battle order stays the same.

Open **Start → Journal → Side Trips** and press **A** for an index.
Pick a poster design for the Minneapolis band, trace a boat name in St. Paul
or help launch a canoe in Duluth. Your first vote in the St. Paul Gym
changes Brannic's opening partner. Check both buoys in Brainerd's Gym
for an optional prize. [Field choices and controls](planning/minnesota/PROGRESSION.md#beacon-field-choices)

Watch Ivy and Finn pull Iver up the intake stairs.
NPCs explain where to go and what to do, even with sound off. Check the
Journal when you return to the League. For an evolution you've seen but
can't find in the wild, check AREA in the Pokédex for the species to raise
and its level. At Team ICE headquarters, match the letters on transfer pads
and inspect six pieces of evidence to learn what Voss ordered his guards
to do. Explore the Twin Cities workshops, take Whirlpool to two
hidden carvings and bring Flash into Granite Den. At the State Fair, open
your Journal for a passport, aim into the wind at the
[ring toss booth](planning/minnesota/PROGRESSION.md#state-fair) or conduct
The Last Note at the Grandstand. Every cue is printed. Follow the new
boardwalk through Grand Rapids or the ski tracks in International Falls
on [eight revised maps](planning/minnesota/revisions/beacon-v01/streets). The
[road guide](planning/minnesota/revisions/beacon-v01/balance.md) covers
the new teams and how partners earn EXP on the roads and in the two lairs.

**[Northstar Cast](planning/minnesota/npcs/northstar-v02/README.md)** adds
51 full-color portraits and 306 walking and standing poses to the Gyms
edition. Look for Fern's monarch cape at the League and Professor Tamarack's
field notebook in the opening. [Build or open the local edition](docs/game-content.md#northstar-cast)
with a current client.

**[Northstar Halls](planning/minnesota/GYMS.md)** gives each Minnesota gym
a home. Race at Rochester’s Heartbeat Track, restore power to the mill in
Minneapolis, or ride the lifts between St. Paul’s archive and workshop.
Read the three wall marks in each gym and follow **Start → Journal → Gym
Circuit** for course hints, 18 trainer wins and eight Champion rematches.
[Build and check the local packs](planning/minnesota/gyms/README.md#build-and-inspect-the-halls).

**[Boundary Intake](docs/game-content.md#boundary-intake)** rebuilds the pump
room in the Gyms edition. Follow the painted lines between the numbered
motor, sump wheel and bypass. Either side of each panel works from below.

**[Northstar Trainers](planning/minnesota/npcs/northstar-v01/README.md)**
updates Minnesota's eight Gym Leaders, the Elite Four, Champion Casey,
Professor Tamarack and the regional trainers. The local edition pairs
each portrait with matching field sprites, including the Minneapolis
cyclists. Build it from the two Keepsakes packs.

**[Lakelight signatures](docs/game-content.md#lakelight-signatures)** gives
12 Minnesota Pokémon their own attacks, battle animations and sounds.
Goalossus banks an ice puck off the ground. Reverloon answers its own call
across the lake. See the [learners and levels](planning/minnesota/pokemon/BALANCE.md#lakelight-signatures)
for the signature moves.

**[Northstar Battles](docs/northstar-battles.md)** updates the front and
back portraits of all 225 active Minnesota Pokémon, fills in the last 43
party icons and gives all 279 moves their own animation scripts. Borealynx
and Voyagear now learn their signatures at level 36. Build this local
edition from the two Keepsakes packs using the linked instructions.

**[Northstar Afterglow](docs/game-content.md#northstar-afterglow)** opens
the Star Garden behind the Grandstand and Lemonade Lookout beyond Food Row.
Walk under the East Gate marquee and follow the gold arrows through
the Minnesota State Fair. Open **Start → Journal** at
the fair. Press Up for the pocket map or Down for the games. Left and
Right switch between Open and Gold courses. Preview how many ears will
turn gold in **Corn Roast**, follow Oatlet’s stopping points in **Hay Slide**
and line up three photos in **Giant Wheel**. Win all three and lead the
show, then look for the red balloon.
The [local build](docs/game-content.md#local-build) uses both Grandstand
archives and the desktop client with its external artwork.

**[Northstar Grandstand](docs/game-content.md#northstar-grandstand)** brings
*The Last Note* to the Minnesota State Fair. From Minneapolis, take Route 4
east to St. Paul and walk north through **Gate 5** on Snelling Avenue.
Open **Start → Journal**
for your Fair Passport. In the northwest Grandstand, look for the fiddler
and the Iron Range choir. Listen for two heel taps.

**[Northstar Keepsakes](docs/game-content.md#northstar-keepsakes)** continues
Echoes with The Blue Slip, a new story about two workers under one number.
Its opening follows the starters along the Winona riverbank and Kettlurk
beneath the water. Open Pokégear to call home or revisit your photos.
In Fight, press Right to
inspect moves. Build from the two local Echoes editions using the linked
instructions.

**[Northstar Echoes](docs/game-content.md#northstar-echoes)** adds an illustrated
Start menu journal, a five-station mail quest, and a family sketchbook that
remembers your first partner. Look for a new roof in Winona and listen for
two taps on the water. Build locally from the Fieldwork editions.

The Northstar journey revision rewrites the Minnesota story, updates all eight
Gyms, and repairs the Winona supply handoff and the Drill Core rescue. Build it
from the November 24 cave release. [Northstar journey build and verification](docs/game-content.md#northstar-journey-revision)

Fieldwork adds first-route practice, quicker railway trips, and gym rewards
that open after the relevant wins. [Fieldwork build and verification](docs/game-content.md#northstar-fieldwork)

The earlier [Pokémon Northstar opening](planning/minnesota/title/README.md) plays the
original Geothite opening movie inside the game, followed by the animated
Northstar title, Tamarack's Jiglet welcome and a revised first morning.
Existing packs retain their current startup until rebuilt.

The [Minnesota campaign polish review](docs/game-content.md#minnesota-campaign-polish-review)
includes local build and play commands for the dialogue, roster, and early
fishing update on top of the Glacier Line pack.

[Northstar Mothlight](planning/minnesota/revisions/scenery-v01/README.md)
adds scenery across the 358 Minnesota maps in Keepsakes. All twenty routes
have new terrain, from flower meadows along the Driftless bluffs to snowy
glades on Gunflint Trail. At the lodge, look for the stone hearth, round
tables set for dinner and a loft with quilted beds in 3D. Switch to classic
art with F3 to see the original tile work.

[Mothlight Lodge](planning/minnesota/landmarks/mothlight-lodge/README.md) is a custom
North Shore lodge with a painted moth-wing dining hall, a stone hearth,
quilted guest loft, free team care, a missing-cake discovery and a daily battle
café. The cook offers Mothosaic and Muffiend battles for Berry Juice. See the
landmark runbook for the tested local pack and launch commands. It has not been deployed.

Wade through Brainerd’s swimming beach, challenge trainers on the sandbars, and follow the lake readings from Brainerd to Itasca. [Lakeside design and comparisons](planning/minnesota/revisions/lakeside-v01/README.md)

Walk the timber bridge toward Detroit Lakes, or take a canoe underneath to a
quiet fishing spot. Search the old shell beds at Former Shores and visit the
family photo gallery at the Ely Hall of Fame. [Minnesota maps and artwork](planning/minnesota/revisions/crossings-v01/README.md)

On Gunflint Trail you can cross the ice or break the boulder below the cliff and
walk the ridge to the loon lookout. The survey crew on Route 10 gives you TM08.
In the Iron Range mine, follow the rails to Haulage and the red discharge pipe
to the Pump Gallery. [Minnesota wayfinding maps and design notes](planning/minnesota/revisions/wayfinding-v01/README.md)

The [regional design release](docs/deployment.md#minnesota-regional-design-release-2026-11-18),
`regional-design-20261118`, gives all 125 numbered-road trainers individual
sightlines, opens two routes around the Border Pines ice, and marks the State
Fair avenue from the southeast plaza to the grandstand. The
[regional design review](planning/minnesota/reviews/regional-design-20261118/README.md)
covers the new cave rewards, native artwork and remaining design priorities.

The [story release](docs/deployment.md#minnesota-story-flow-release-2026-11-17)
lets you follow Ivy's distress call as soon as the harbor
receives the pump readings. Mina offers her date after Reed steps aside, Finn
remembers the rescue, and ordinary trainers have new things to say when you
come back after a battle.

The [floorplan release](docs/deployment.md#minnesota-floorplans-release-2026-11-17) rebuilt all eight Gyms. The 18 supporting Gym trainers
challenge you on sight, and each leader waits for you to speak. In Brainerd,
wade straight north through the lake to Sivren. Lorla and Bravel watch from
the sandy banks. In St. Paul, take a lift to the archive or the workshop before
returning to the central court.

The [regional exploration update](docs/game-content.md#minnesota-regional-floorplans-and-exploration)
gives all twenty numbered roads hidden-item landmarks, revises the Voyageurs
ice courses and Iron Range mine, and adds progress-aware directions at twenty
locations. The Pokégear now distinguishes all nineteen towns and twenty routes.
The graphical browser, browser TUI and native terminal releases for Apple
Silicon and Linux x86-64 use the same published Minnesota content.

The [Tamarack and Team ICE sprite revision](planning/minnesota/npcs/tamarack-ice/README.md)
uses normal Crystal overworld proportions, woman Tamarack and eight additional
trainer types, with private native art and local encounter checks.

The [city cyclist revision](planning/minnesota/npcs/city-cyclists-v01/README.md)
gives all 18 Minneapolis riders their own helmeted NPC bicycle sprites, separate
from the player characters, while preserving their patrols and battles.

At the [Minneapolis Game Corner](planning/minnesota/game-corner.md), collect
a free Coin Case and 20 starter coins from the attendant. Follow the gold
stars to **Starlight Casino** for Slots, Blackjack, Roulette and Lucky Dice.
The teal diamonds lead to **Aurora Casino** for Card Flip, Draw Poker,
Baccarat and High Low. The violet runners at the last two rows lead to
**Midway Arcade** for Loobit Lock and Party Rush slots, North Star Pinball
and Lake Superior Pachinko. Press **Select** on the floor to cycle through
the three floors. All twelve games share the same six item and TM prizes.

In [North Star Pinball](planning/minnesota/game-corner.md#north-star-pinball),
one coin buys three balls. Before the first launch, press **Up/Down** to
choose Lake, Foundry or Garden. Catch and evolve the table’s Pokémon to
earn a free bonus ball in Rapids or Forge. **Select** opens the stamp book
and shows your all-time best on each table. Cash out at 50 points per coin,
up to 200 coins. Use the normal Save command to keep stamps and scores.

Open the [Prize Club](planning/minnesota/game-corner.md#prize-club) with
**Start** on Starlight or Aurora. On Midway press **Start** then **Right**.
Claim the progressive jackpot, weekly pinball winnings and medal awards.
Six named Minnesota partners can join your team at the Prize Booth.

For [interactive fishing](docs/game-content.md#minnesota-fishing-outings),
face water with a rod in the Pack and open **Start → Outings → Fishing**.
Pick a lure, place your cast near a moving shadow and wait for **Hook Now**.
Land a Pokémon to enter your rod’s weekly derby, then choose to battle
or release it. Sheltered inland water offers ice fishing in winter.
**Select** opens the catch log and **Start** opens the derby booth.

The [Cedar Shelter revision](planning/minnesota/caves/r13-cedar-basin-v01/README.md)
fits the care stair and opens a sheltered fishing bank while preserving Harper's
healing and the native Max Ether. Its runbook records the selected local pack,
Rust publication, four gameplay cases and whole-cave native 2D review.

The [Rock Cut shelf drop](planning/minnesota/caves/r05-shelf-drop-v01/README.md)
adds a short one-way descent beside the upper Repel shelf, with the original
stairs as the uphill return. Both hillside mouths, healing and native Repel
behavior are verified in the selected local successor.

The [Driftless fossil gallery](planning/minnesota/caves/driftless-fossil-gallery-v01/README.md)
adds an optional lower cave with fitted stairs, a native Flash exploration clue
and a once-only sample cache. Its runbook includes both connected levels,
actual dark/lit gameplay captures and verified local publication commands.

The [Glacier Line passenger service](planning/minnesota/transit/glacier-current-v01/README.md)
connects the five existing station halls with free return trips after the
St. Paul courier victory. All twenty directed rides, remembered foot visits,
public approaches, ticket guards and Continue are verified locally.

The [Leech Lake pine island](planning/minnesota/towns/leech-lake-island-v01/README.md)
adds a Surf landing, required pine habitat, optional naturalist battle, Mystic
Water, a dry one-way return and a separate native Whirlpool cache. Five controller
cases and a 360-call production stdio trip verify the local revision; its runbook
includes the complete town render and exact connection/story contracts.

The [river, lake and cave habitats](planning/minnesota/pokemon/acquisition-v01/water-caves-v01/README.md)
add19 Surf tables, ten cave floors and a signed Moorhead launch, while retaining
Leech Lake's island habitat, the fossil lab and train service. The live
[Pokédex](https://geothite.ryanculligan.com/pokedex/) follows these verified local
locations with times, base levels and search; nine acquisition routes remain
pending. The runbook records the Rust build, actual captures and remaining work.

The [Leech Lake mainland revision](planning/minnesota/towns/leech-lake-mainland-v01/README.md)
frames the cabins and public lane with pines and adds a grassy cabin link that
saves 20 steps, an optional fly-tier battle and a Super Repel clearing. Eight
controller cases and 1,202 production stdio calls verify the combined local town.

The [Iron Range fitted crosscut](planning/minnesota/caves/iron-crosscut-v01/README.md)
replaces repeated rock rectangles with a narrower ore passage, the original
Ether bench and a useful one-way return lip. Both original encounters and real
mine/haulage ladders remain intact. Four gameplay cases,1,420 production calls
and whole-room/native visual checks verify the selected local revision.

The [Gunflint spring grotto](planning/minnesota/caves/gunflint-grotto-v01/README.md)
replaces the boxy shelter with a hooked spring, two bank paths and fitted stairs.
Otta's rest and the original Max Ether remain accessible on foot; an optional
Surf-only pillar holds a native Revive discovery. Five gameplay cases and a
663-call production replay verify the selected local successor.

In [Headwaters](docs/game-content.md#northstar-headwaters), your choice in
Winona determines which starter family you can find during the main journey.
After entering the Hall of Fame at Ely, visit the Winona field-station aide
with an open party slot to adopt either remaining partner. Return for the
other whenever you're ready. Restoring either fossil still lets the lab
assistant provide the second specimen free in the same room.

The [Minnesota canoe](planning/minnesota/canoe/README.md) adds a reusable key
item, a St. Paul canoe-shop handoff after the Capitol Badge, and native Chris/Kris
paddling sprites. Carry it and walk into open water to launch. Step onto land to
portage. Surf remains available. For the local pack, build and launch using the
canoe runbook.

The [North Shore smokehouse and pie shop](planning/minnesota/landmarks/north-shore-shops-v01/README.md)
add enterable native 2D roadside cafes and 92 reachable grass tiles for future
spawn placement. Their Rust publisher preserves the current route encounters.

The [Duluth harbor revision](planning/minnesota/revisions/duluth-harbor-platforms-v01/README.md)
clears the inner seawall and isolated buoy, retains the outer buoys, and adds
two floating fishing platforms with native fishermen and Surf boarding faces.
Its runbook identifies the local pack, Rust publisher and verification commands.

The [shoreline and fence follow-up](planning/minnesota/revisions/shore-rocks-open-routes-v01/README.md)
adds native shoreline rocks, opens the requested route fences, and removes buoy
rows already backed by trees. Exposed water boundaries and both fishing decks
remain usable; the current local selection is recorded in `world.json`.
The [final interior buoy cleanup](planning/minnesota/revisions/duluth-interior-buoy-clearance-v01/README.md)
clears the last internal corner, leaving buoys only at exposed map boundaries.

The new [Voyageurs Ice Cavern](planning/minnesota/ice-caves/README.md) adds a
Minnesota two-floor ice dungeon off R20, using native sliding puzzles, persistent
rewards and paired return ladders. Its local pack is
`content-packs/minnesota-voyageurs-ice-v02.crystalpack`; the runbook records the
executed Rust build and current verification results.

The [Minnesota TM/HM distribution](planning/minnesota/playable/tmhm.md) stocks
all 50 TMs and seven reusable HMs at Minneapolis Department Store 5F and adds
20 hidden route/cave TMs. Its Rust publisher uses the supplied Minnesota cries pack
and writes `content-packs/minnesota-all-tmhm.crystalpack`.

The default content builds enable [All Pokémon, solo](modpacks/all-pokemon/README.md):
all 251 Pokémon have renewable wild encounters, and Celadon Department Store 4F
sells a Link Cable for solo trade evolutions alongside all six evolution stones.

The source exporter also includes Battle Tower's dynamically selected trainer
dialogue. See the verified [source-text repair runbook](docs/game-content.md#targeted-source-text-repair-on-2026-10-17)
for refreshing a prepared external workspace and preserving the default mods.

The [additive native field-script repair runbook](docs/game-content.md#additive-native-field-script-repair-on-2026-10-26)
covers importing pinned field-animation source while preserving an existing
modded pack and its audio.

The [original Minnesota Pokédex](planning/minnesota/pokemon/README.md) contains 225 active original species with individual GBC palettes and native front/back sprites. The [quadrupedal lynx starter revision](planning/minnesota/pokemon/sprites/mn-f125/DESIGN.md) adds Kindlit → Rimepelt → Borealynx while retaining the furnace family as ordinary Iron Range Pokémon. The [Rust species-pack publisher](modpacks/minnesota-pokemon/README.md) compiles full entries, learnsets, stats and complete evolution families against a supplied local base. The [roster balance review](planning/minnesota/pokemon/BALANCE.md) covers all 223 active species against the campaign level curve, preserves strong Bugs, and requires the modern physical/special split. Generated packs stay ignored; regional encounter placement remains separate authoring. The [Fairy ruleset](docs/northwoods-fairy.md) introduces thirteen regional Fairies, earned attacks and practical Poison/Steel counterplay while preserving its frozen 220-species baseline. The [sticky-note restoration](docs/northwoods-sticky-notes.md) restores Jotlet → Memofold → Recallisk, with a verified 474-species/270-move pack, native evolution/battle checks and the published 223-species Pokédex (`20261027-sticky-13`).

All **225 active Northwoods Pokémon** now have individually authored six-pose
16×16 overworld sprites with their own normal/shiny palettes. The
[verified complete overlay](planning/minnesota/pokemon/overworld/20261027-v1/README.md)
builds `content-packs/northwoods-overworld-v1.crystalpack` and supplies the field
and battle PKMN menus. The [live Pokédex](https://geothite.ryanculligan.com/pokedex/)
includes all 225 animated walkers and cries in release `20261029-verdigrim-25`.

The [Northwoods animation overlay](docs/northwoods-move-animations.md) gives all
nineteen added moves native Gen II attack programs and exports their battle
previews through the production renderer.

The [Minnesota cry performances](planning/minnesota/pokemon/CRIES.md) cover
225 active Pokémon in 102 lines, with explicit replacement scores for all evolved
forms. Revision 8 develops all six active legendaries, both mythicals and the
three-stage pseudo-legendary line after the full-roster revision 7. Rare adult
calls now run 2.71–3.48 seconds, with independently authored openings, climaxes
and resolutions. The [current listening gallery](http://127.0.0.1:8937/crafted-v8/listen/)
starts with these comparisons and includes every species, evolution sequences,
Crystal legendary references and revision-7 previous versions. Generated WAVs
and the separate `minnesota-cries-v8.crystalpack` candidate stay ignored or
outside tracked source. The runbook distinguishes playback checks from listening
judgment. All 224 revision-8 cries are now live in the
[Pokédex](https://geothite.ryanculligan.com/pokedex/), preserving release 19’s
profiles, sprites and starter signature moves.

The [State Fair Chaos tab](https://geothite.ryanculligan.com/pokedex/state-fair.html)
plays a 58-second normal-speed native showcase with five crowd close-ups, scene buttons and a
full-resolution fairgrounds map. Release `20261027-state-fair-realtime-22` preserves the
latest 224 cries and all existing species and battle-animation content.

Current [Minnesota tile art](planning/minnesota/tiles/campfire-animation-v1/README.md)
focuses on a transparent 32×32 campfire with a gray stone ring and flickering warm flames.
Rust imports its native per-glyph palettes and preserves the original map art.
The earlier six-prop batch remains rejected history.

The [Minnesota map review pack](planning/minnesota/playable/region-review.md)
composes all twenty authored routes, Grand Marais and the Boundary Waters
preserve/cabin. The [Boundary Waters basecamp milestone](planning/minnesota/playable/boundary-basecamp.md)
adds a real town, Survey Shelter and three guarded walking links to Gunflint,
League Approach and Voyageurs. The connected 471-map pack passes native file
read-back,377 audio checks,20 asset/core tests and all nine production-controller
cases, including earned local chief victory, receiver restoration and South
departure with Continue. Review party, badges and upstream signal are explicit
fixture setup; the full regional journey and Safari capture expeditions remain
open. All original renders, conversions and rejected passes are retained.

The [Minnesota city population overlay](planning/minnesota/playable/city-life.md)
adds local residents, bounded walking NPCs and one native Pokémon trade per
installed town. Its Rust publisher preserves the compact-city, Ely/League and
State Fair pack lineages; exact inputs, trades and verification are in the runbook.

The [Minnesota interior-life pass](planning/minnesota/interior-life/README.md)
authors room purposes, local conversations, residents and optional neighborhood
stories for the northern-winter pack's 187 non-gym interiors. Its Rust publisher
rejects missing coverage and preserves existing quests and services. The runbook
tracks verification and the registered rooms still absent from that pack branch.
The [physical room pass](planning/minnesota/interior-life/LAYOUTS.md) adds
24 distinct room compositions and 25 native furniture interactions over that
story pack, including the hostel dormitory, workshop floors and public halls.
The [St. Paul facade and river repair](planning/minnesota/towns/st-paul-repair/README.md)
replaces mixed house/clinic assemblies with complete native buildings and
rebuilds the waterfront banks, quay and working basin while retaining its rooms.
The [Duluth club pass](planning/minnesota/interior-life/CLUBS.md) adds working
sail/letter rooms, a timber kitchen, lodge spaces and 16 readable local details.
The [preserved interior composition](planning/minnesota/interior-life/RAIL-STOP-CORRECTION.md)
uses `content-packs/minnesota-interiors-no-red-wing-v01.crystalpack`
(719 maps, 217 non-gym interiors). Red Wing's station has been withdrawn by
user direction and removed from the active sources and rail-stop plan.
The two native timetables now list the five approved stops. This retains the
St. Paul facade/waterfront repair, Staples' supplies, Split Rock's clinic/PC,
fishing homes, shore gate and Winona depot lineage.
In builds with 3D enabled, press F3 on desktop to switch to classic
pixel art. Both views share the same game state and save.
The 719-map interior branch is now **preserved history, not an approved new
publication parent**: it retains the obsolete coast/Gunflint geometry. Current
interior publishers refuse it. See [the compact rebase](planning/minnesota/interior-life/COMPACT-REBASE.md) for the protected room work, geometry conflicts
and pending physical entrance integration. No new stale-geometry pack was published.
 Canonical coast/Cedar and Ely
back-trail composition, full five-stop service, the Staples ledger repair and
regional room-quality review remain open. Counts do not complete that scope.
The historical
[city renderer notes](planning/minnesota/interior-life/CITY-COAST-FOLLOW-UP.md)
record the facade, snowy-tree, bridge/depot and rocky waterfront corrections.

The [smaller, tighter major cities](planning/minnesota/playable/major-cities.md)
publish whole64×48 Minneapolis, St Paul and Duluth in a660-map review pack,
with117 new rooms, native shops and local activities. Canonical planning files,
whole-town/player-camera reviews and a measured2.11-second warm street-render
loop are available in the runbook. Local controller evidence and final visual
acceptance remain separate from source and pixel checks.

The [Northstar story review](planning/minnesota/playable/minneapolis.md) now
combines Minneapolis's ICE battle, separate captive release/dispatch reading
and canonical Avrin gym with the northern story and Ryan's waterfall cabin.
The 515-map `content-packs/minnesota-northstar-city-story.crystalpack` retains
the revised mine/hollows, expanded Northwoods and guarded Grand Rapids/Duluth
links. Twenty targeted chapter/travel/cabin cases, actual MCP and all 377 audio
checks pass on the combined pack.

The [Rochester successor](planning/minnesota/playable/rochester.md) connects
Winona through R01 to the original-readings delivery and Lode-stamped shipment
clue. The 526-map `content-packs/minnesota-northstar-rochester.crystalpack`
passes an earned New Game delivery/return, both starter-checkpoint lanes,
separate native Gym1 battles/reward, actual stdio and all 377 audio checks.
One complete earned Cyndaquil-to-Care-Badge run and its stdio Continue now pass;
balance/retry coverage and the remaining earned regional journey stay open.
Start with `target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-rochester.crystalpack`.

The [prairie story successor](planning/minnesota/playable/prairie-story.md)
connects Rochester through R02 to Mankato. Care permits departure; return is
free. A paper notebook beside the garden exposes copied readings after both
pages are acknowledged, without becoming a gym prerequisite. Two preservation
cases, three local controller cases, actual stdio round-trip and all 377 audio
checks pass. The local setup supplies Care and an empty party; a continuous
earned trip remains unproven. Run
`target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-prairie-story.crystalpack`.

The [River Valley successor](planning/minnesota/playable/river-cities.md) connects
Mankato through R03 to Minneapolis, with a native second-badge departure gate and
free inbound return. A continuous local test earns Torven's badge, walks the
valley, earns Avrin's badge and returns to Mankato. Its first badge, initial
placement and strong party are fixtures; an earned starter journey remains open.
The second continuous fixture follows the road into the ICE rescue/dispatch
chapter and returns without badge3. Five controller cases, two preservation
cases, actual stdio round trips and all377 audio checks pass on the v2
`content-packs/minnesota-northstar-river-story.crystalpack`; six native forest
caps close the partial candidate's stray south-bank exits.
The runbook records the exact Rust build, preservation and native-view checks.

The [courier story successor](planning/minnesota/playable/courier-story.md)
connects Minneapolis through R04 to St Paul. Current opens the road; the actual
ICE dispatch copy separately permits the courier fight. Victory and reading
the DEEP BORE manifest are saved independently. Five local controller cases,
two preservation cases, actual stdio and all377 audio checks pass. Prior badges,
dispatch and review party remain explicit setup; the full earned journey is
unfinished. Run
`target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-courier-story.crystalpack`.

The [lake-country successor](planning/minnesota/playable/lake-country-story.md)
connects Minneapolis/R05/St Cloud/R06/Brainerd. Current and Capitol open R05;
Wind opens R06, with free inbound return and no courier requirement. A continuous
local course earns Wind and Lake, reads the ranger's conflicting report and
receives Surf once. Five controller cases, two preservation cases, actual stdio,
four matched native cameras and all377 audio checks pass. Initial prior badges
and review party are setup; Brainerd's later branches and the full earned
campaign remain unfinished. Run
`target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-lake-country.crystalpack`.

The [Leech Lake shore successor](planning/minnesota/playable/leech-shore.md)
adds the actual shore settlement, two usable cabins, free care and local
testimony. Lake-only R07/R08 connections now reach Bemidji. A continuous local
course earns Pine after a played loss, native clinic recovery and Fire-move
retry, then walks home. Six controller/two preservation cases, three actual
stdio replays, matched native views and all377 audio checks pass. Prior badges,
partner and RNG are fixtures; this parent precedes the Itasca successor below.
The full earned campaign remains unfinished. Run
`target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-leech-shore.crystalpack`.

The latest [short coast and compact Gunflint revision](planning/minnesota/revisions/superior-gunflint-quality-v01/VERIFICATION.md)
publishes `content-packs/minnesota-superior-compact-v03.crystalpack` with689maps.
It removes twenty metatiles of the straight Grand Marais approach, retains a
short warm coastal bend into town's west side, shortens Gunflint to32×32 and
retires the long inland Neck. Thirteen production controller cases, native
source parity, all377 audio checks and byte-identical replay pass. The runbook
includes the actual connected render, headless player views and exact replay
inputs. Earlier designs, packs and rejected renders remain history.

The earlier [Superior coast and inland winter correction](planning/minnesota/revisions/north-shore-ely-geography-v01/VERIFICATION.md)
publishes the 694-map `content-packs/minnesota-superior-inland-winter-v01.crystalpack`
from the supplied native-art parent through three guarded Rust stages. North
Shore enters Grand Marais from the west over shared Superior water; both stay
warm, and the separate north exit leads inland to winter. The runbook records
exact pack hashes, replay commands, the actual connected render, passing local
controller checks and canonical Rust source parity. It supersedes the older
coastal geography; earned statewide progression remains separate.

The historical [544-map North Shore successor](planning/minnesota/playable/north-shore-story.md)
connects Grand Marais through the actual Ilex–Azalea gatehouse and the two-lane
Gunflint walking seam. Both town departures check eight badges and the Duluth
signal; inbound care is free. The optional local lamp repair grants no starter
or regional signal and cannot block either road. Six local controller cases,
two preservation cases, three actual stdio replays, the existing full-bag keeper
regression and all377 audio checks pass. Both clinics now register real blackout
recovery, proved through played losses and Continue. The complete earned course
from Brainerd through Harbor to Boundary Waters and back also passes, with no
downstream flags or reserve partner inserted. The client builds. Run `target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-north-shore-story.crystalpack`.

The [554-map Ely/League successor](planning/minnesota/playable/ely-league.md)
adds a complete final rest camp, the authentic Ilex Forest gatehouse lobby,
independent eight-badge/survey registration, five native battles, Hall of Fame
recording/credits, Ely postgame Continue and rematch entry. Five controller cases,
source/native views, preservation and all377 audio checks pass. Prior access,
Mew100 and carried medicine are explicit review fixtures; the fresh Winona
campaign and Kettlurk's visible set piece remain open.
Run `target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-ely-league.crystalpack --save .local/ely-campaign.crystalsave`.

The same story pack now has a [fresh Winona-to-ICE controller course](planning/minnesota/playable/minneapolis.md#new-game-through-two-badges-and-ice--2026-10-27):
earned starter/capture, delivery, Care, Prairie, native evolution/TM teaching,
ICE victory, separate captive release and dispatch reading, and return home.
Native blackout/Continue and actual stdio are checked; the later full earned
campaign remains open. The runtime also fixes native damaging stat effects such
as Mud-Slap when optional pack annotations are absent, preserving pack identity.

That earned party now also wins Current, follows the ICE dispatch to the
[St. Paul courier and separate DEEP BORE record](planning/minnesota/playable/courier-story.md#earned-courier-capitol-and-minneapolis-return--2026-10-27),
earns Capitol and returns to Minneapolis with four badges. Native controller
and actual stdio record checks pass. These saves belong to the Ely story parent;
the selected-gym/species successor's own compatible course is recorded below.

The [Kettlurk relay candidate](planning/minnesota/playable/northstar-relay.md)
combines those selected gyms and the existing regional species catalog with a
native remote-feed picture and a visible console shutdown. The separate chief
battle and acknowledged receiver action remain required. Local controller,
preservation and all 377 audio checks pass. A fresh New Game and actual saved
continuations now earn four badges, ICE rescue/evidence, the courier's separate
manifest and the Minneapolis return on this new identity. Both evidence scenes
also pass actual stdio replay. Wind onward and the complete earned campaign
remain open.

The [local sleep-recovery successor](planning/minnesota/playable/northstar-relay.md#published-local-sleep-recovery-successor--2026-10-27)
adds the existing purchasable Awakening at St Cloud before Saven. Its Rust
publication/readback, full preservation, all 377 audio checks and affected-crate
Clippy pass. Its fresh party earns two badges before four ICE losses. At the
user's request, an explicit level-75 story review now continues from that real
checkpoint and passes five badges, both evidence chapters and Brainerd arrival.
Lake, the separate ranger report/Surf, Pine and the independent Itasca report
also pass. The full Itasca/Iron Range road stdio replay passes after correcting
compact status for native escape notices. The continued party now clears the
mine, separate custody/depot handovers, Harbor, the coast, chief and native
relay shutdown. After raising the review minimum to 100 for the last three
League matches, Hall of Fame and postgame Continue also pass. Earlier saves
retain their original pack; these reviews do not establish unboosted balance.

The [comprehensive campaign review](planning/minnesota/revisions/comprehensive-game-v01/README.md)
now has an unselected 743-map V22 candidate with early starter/fossil access,
the expanded Gunflint grotto and accepted Iron Range fitted crosscut.
Independent complete-parent preservation, byte-identical Rust reproduction,
build/all-target Assets Clippy,225-species policy, all602 audio PCM/frame/loop
checks and local WebSocket protocol pass. Native/controller rebuilds and
production-client acceptance remain pending; an initial fresh controller build
failed before tests in newly added Ely code, which is corrected in current
source. V20's19 component cases and inspected production views retain their
original binding. Full earned campaign, legal acquisition, wider visual review
and final selection remain open.

The earned V16 New Game/Continue now has all eight badges, all six Reed wins,
mine shutdown, chief victory and acknowledged restoration. Its unchanged
restoration save has13 caught species and all three Verdigrim controls plus
containment complete, with capture still false. The retained Pump loss and
native recovery are preserved. The run beat two Elite members, then lost to the third; its actual blackout
save is retained. Earned Hall of Fame remains unproved. Its native recovery earned more trainer income and beat the first three Elite members, then lost to the fourth. All losses and earned progression are retained. This older-pack journey does not establish V22 acceptance.
The future campaign driver visits all seven HM sources and three rod houses,
then returns by native Fly for Master Ball and caught-Dex claims after Hall of
Fame. Local Fly/reward-return passes on V18; nineteen V20 component cases pass with declared local prerequisites. Full acquisition and final selection remain unproved.

The [comprehensive dialogue overhaul](docs/dialogue-overhaul.md) rewrites the
required story from Winona through the Boundary Waters and Hall of Fame:
481 conversations across 56 maps and 1,170 authored pages, including refusals,
reminders, returns and surrounding NPC directions. The unselected v27 candidate
retains the accepted town, shore and cave repairs through the Minneapolis citywide-cycling revision,
binds the accepted female Tamarack and adult Reed art, and uses a gray fence
for the holding area. Crews accept evidence before the final badges, while
travel safeguards remain. Replies follow actual investigation and shutdown
progress; the full earned-ending and listening gates remain open.
It stages the opening and courier encounter, preserves authored pages and
native text timing, and gives each handoff a clear speaker, reason and next
destination. Its 2D runbook records candidate publication and acceptance
separately from the historical text-only revision. The
[storyboard audit](planning/minnesota/playable/dialogue-storyboard-audit.md)
records the active duplicate-professor scene and contradictory directions found
by reviewing the full pack. Its ignored gallery renders every installed page.

The [dialogue quality revision](planning/minnesota/playable/northstar-relay.md#dialogue-quality-revision--2026-10-27)
is published as the ignored
`content-packs/minnesota-northstar-dialogue.crystalpack`. Its opening, rescue,
copy trail and finale use the revised [Northstar dialogue](planning/minnesota/STORY.md#dialogue-revision--2026-10-27):
ELLIS and JO give the rescue a personal aftermath, the villains have distinct
unrepentant voices, and the harbor crew prepares for the shutdown. The runbook
records the new identity and verification scope; earlier saves retain their
original pack identity.

The [character-driven story revision](planning/minnesota/playable/northstar-character-story.md)
adds Reed's ICE recruitment and drill obstruction, two playable maze chapters,
motivated crew quests, and Tamarack's optional Gillpup egg. The ignored
`content-packs/minnesota-northstar-character-story-v5.crystalpack` uses only
active Minnesota species in its regional story. ICE mixes parasites and road
slush with Cindore/Cartick coverage and Wrigglet-line boss aces. The runbook
records the executed Rust publication commands, native and stdio checks,
paired scene renders, and the separate limits of battle and geometry fixtures.

The [cross-floor ICE headquarters](planning/minnesota/playable/ice-headquarters.md)
has six dungeon floors, eight paired transfer routes, six persistent card doors,
isolated offices and optional recovery/supply/captive rooms. The subsequent
[Iron Range workings](planning/minnesota/playable/iron-workings.md) adds three
interleaved mine levels, eight ladder pairs, two independent pressure controls,
and physical crosscuts before the existing working drill. The combined ignored
`content-packs/minnesota-northstar-complex-story-v6.crystalpack` runtime-verifies
with 566 maps. Native story courses, Minnesota-only binding, preservation and
clean-stdio valve replay are documented in the runbooks. Prior packs/saves stay
unchanged.

The [recurring rival revision](planning/minnesota/playable/rival-arc.md) adds
Rochester, St Paul and Boundary battles for six Reed battles in total, an acted
St Cloud intervention, changed return conversations and a physical Kettlurk
release. Its ignored candidate is
`content-packs/minnesota-northstar-story-arc-v8.crystalpack` (567 maps), retained
only as historical story evidence. Its outdoor lineage predates the compact
canonical coast; new story publication from that parent is now rejected.
Native acceptance and the ordinary-party full campaign review are in progress;
the runbook separates completed checks from remaining work.

The [earned northern finale](planning/minnesota/playable/northstar-finale.md)
now continues that actual arrival save through the chief battle, separate
receiver decline/accept/acknowledgment and the full reopened R13 road. The chief
win alone does not open the League gate. Two actual stdio replays also pass.
Ely and its League remain unbuilt in this frozen pack; no full campaign is claimed.

The earlier [Itasca story successor](planning/minnesota/playable/itasca-story.md) adds the
actual Ilex Forest–Azalea gatehouse, the headwaters marker and the separately
acknowledged Bemidji comparison. Lake permits an early R14 visit; Pine plus the
completed report opens R09. Five controller/two preservation cases, three stdio
replays and all 377 audio checks pass on the 543-map pack. Prior badges/partner
remain fixtures; the full earned campaign and remaining links are unfinished.
Run `target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-itasca-story.crystalpack`.

A [continuous Pine-to-harbor course](planning/minnesota/playable/northstar-iron-course.md)
now earns the report, mine victory/recovery, depot handover, Harbor and the full
drainage reveal in one local session. Played blackout preserves earned custody;
four actual stdio replays pass. Six prior badges/Mew45 remain setup. That frozen
parent has no Grand Marais regional links; the successor above adds them.
The Ely/League successor above is separate; the full earned campaign remains unfinished.

The separate [fourth-gym approach](planning/minnesota/playable/gym-four-approach.md) opens
Minneapolis's east road through R04 to St Paul. A Current Badge
checkpoint preserves free inbound return. One local level45/two-prior-badge
course earns the rescue, third and fourth badges through their trainers and
puzzles, uses native clinic care, and walks home. Asset, controller, actual
stdio facade/return, matched native views and all377 audio checks pass.
This remains explicit local setup; courier, later links and the full earned
regional journey remain unfinished.

The [Winona opening successor](planning/minnesota/playable/winona.md) adds real
New Game, the guardian scene, three starter choices with native naming, and
the original survey readings/five-ball handover. The 521-map
`content-packs/minnesota-northstar-winona.crystalpack` passes three earned local
opening journeys, a separate full-pocket retry case, actual stdio MCP and all 377
audio checks. R01/Rochester, remaining regional links, St. Paul courier, League
finish and Kettlurk's encounter remain unfinished. Start locally with
`target/northstar-story/wasm-dev/geothite play content-packs/minnesota-northstar-winona.crystalpack`.

The cabin's actual door, Ryan dialogue, sign, both exits and Continue pass
production input and MCP; original content/art and all 377 audio programs are
preserved. The [cabin runbook](planning/minnesota/playable/ryans-house.md) records
exact sources and proof. This local fixture starts beside the falls with an
explicit review partner and no badges; walk up to enter the house:

```sh
target/northstar-story/wasm-dev/geothite play \
  content-packs/minnesota-northstar-city-story.crystalpack \
  --load .local/minneapolis-integrated-north-saves/ms10-ryans-house-porch-54327-1793073003729602000.crystalsave
```

The [current Iron Range and North Shore revision](planning/minnesota/playable/geography-revisions.md)
adds rock ribs, ore aprons, two rivers, new bridges and real native cascades to
the471-map review pack. Thirteen targeted controller cases, both actual journey
MCP sessions, exact unrelated-content preservation and all 377 audio checks pass.
The [State Fairgrounds](planning/minnesota/playable/state-fairgrounds.md) now spans
one48×36 map. The latest local maze candidate has255 outdoor characters,
including35 trainers,10 Pokémon exhibits with judges,32 shops and large native
counter pavilions. Distributed groups include slower walkers, brisk runners,
turning spectators and standing visitors, all with dialogue. Its32 shops sell16 fair foods, including sweet corn, cookie pails,
cheese curds, hotdish, pronto pups and beer. Beer restores100 HP and causes four
turns of confusion. The grass revision adds
14 native tall-grass patches with all29 active food/carnival species, including
every evolution at all times. Its engine supports255 NPC records on expanded
maps. The [fair runbook](planning/minnesota/playable/state-fairgrounds.md) records
current gameplay, preservation and native visual verification. The candidate
pack stays separate from later regional integration lineages. All source/native
render generations are retained for reuse.

On the [Fair Patrols editions](planning/minnesota/revisions/fair-patrols-v01/README.md),
six trainers patrol the midway and can challenge you from eight clear squares away.
The crowd and booths break their line of sight. Baker Ada’s
Doughlin carries a blueberry slice it can eat during battle.

The [current fair building repair](planning/minnesota/playable/state-fairgrounds.md#contiguous-building-repair-2026-10-29)
joins the grandstand, livestock barn and dairy hall facades in the selected local
730-map pack. Its Rust publisher changes15 solid cells while preserving all
entrances and walking collision. Six actual2D captures, room returns,
Save/Continue, exact content preservation and all377 audio checks pass.

The [preceding terrain quality pass](planning/minnesota/playable/terrain-quality-revisions.md)
adds a hand-authored limestone cleft in River Bluffs and a connected pine
peninsula in Northern Lakes. That preserved471-map review pack retains all other
content, passes five focused route-controller cases and retains every render
and its complete authoring inputs for reuse. The twenty-route quality goal
remains in progress.

## Features

- Classic 2D, optional 3D and separate terminal clients.
- Keyboard, touch, and gamepad controls with responsive browser layouts.
- Shared-world multiplayer, player chat, battle invitations, and trading.
- Browser saves tied to a persistent player identity.
- A shared server clock for the hosted game's day and night cycle.
- A Docker build that packages the server and browser client together.

This is an actively developed project. See the [fidelity audit](FIDELITY_AUDIT.md)
for implementation status and remaining differences from the original game.

## Setup

### Local terminal clients

The [text-client guide](docs/tui.md) covers native builds, the browser
preview and independent terminal saves. North Star's production site
offers desktop installers in **Downloads**. The `/tui` and `/tui/`
bookmarks redirect to `/#play/2d`.

### Native desktop app

#### Play from a download

On the Northstar homepage, open **Downloads**. Releases marked **2D & 3D**
include both views in one installer for each platform. New installations
start in 2D. Press **F3** or the top gamepad face button to switch during
play, or select **Graphics** in **Desktop Settings**. The game remembers
your choice and uses the same save in both views.
Desktop play is single-player. The web player retains multiplayer and chat.
The desktop app starts offline. On a normal launch, it checks for signed
releases in the background. It checks again after six hours and retries
failed checks after five minutes. Downloading never restarts a running game.
Saves stay in the user's data folder. An older browser profile and its saves
remain separate.

Press **F2** or choose **Options → Desktop Settings**. On a Mac, use either
**Settings** menu or **Command + ,**. Select
**Automatic Updates**. It defaults to On. **Enter** toggles it.
One row below, **Check for Updates** works even with automatic checks off.
The panel shows the running version, download progress and check time.
The title card shows download and verification progress. Choose **Restart to update**
or **Later**. Use **Tab** or controller **Select** to focus the card, then
**Enter** or **A** to confirm. During play, **Save and restart to update**
in Desktop Settings waits for a successful overworld save. Turning off automatic
checks leaves completed downloads available on the next launch.

In 2D, overworld framing defaults to **Classic** (160×144).
Choose **Expanded** to show more of the map as the window grows. The setting
persists across launches. Battles and full-screen menus retain their original framing.

In **Manage Saves**, use **Save Now** in the overworld after dialogue ends.
**Back Up Last Save** copies the saved progress into a dated file. Use
**Open Saves Folder** to find it under `Backups`. To return to a backup,
open **Manage Saves** at the title screen, use **Next Backup** to check the
trainer, ID and date, then choose **Restore Backup** and confirm. Northstar
keeps a copy of the previous save before replacing it. Choose **Continue**
to load the restored game. **Reset Desktop Settings** leaves saves alone.

**Moving from the previous Mac browser launcher**

Before replacing the launcher, choose **Save games → Download** in the old
game. Keep the original backup. Copy it to
`~/Library/Application Support/Geothite/saves/Northstar-Import.crystalsave`
(create the folders if needed). Launch the native game and choose **Continue**.
Only the matching Curtain browser export can be imported. An existing native
slot or recovery backup takes priority. If an export fails validation, move
the import file out of the folder before relaunching.

* **Windows** — run the EXE installer and choose Northstar from Start.
* **Mac** — install the PKG and open Northstar from Applications on an
  Apple Silicon Mac. The app is ad hoc signed without Apple notarization.
* **Linux** — run `sh Northstar-Linux-x86_64.run` in the download folder and
  launch Northstar from Games.

**Steam Deck**

1. In Desktop Mode, download the Linux installer. Open Konsole in the
   download folder and run `sh Northstar-Linux-x86_64.run`. It installs for
   your account without sudo.
2. In Steam, choose **Add a Non-Steam Game** and select **Northstar**.
   If needed, browse to `~/.local/share/northstar/Northstar`. Keep that
   shortcut, leave launch options empty and leave forced compatibility off.
3. In Gaming Mode, choose a **Gamepad** layout. Click the right stick
   (**R3**) for Desktop Settings. Move with the D-pad, press **A** to select
   and **B** to go back. **Fullscreen** is on by default for launches with
   `SteamDeck=1`. Your saved choice takes priority.
4. Leave **Automatic Updates** on to receive the same releases as Mac.
   Once the download is ready, save, quit and open the same Steam shortcut.
   Waking from sleep resumes the running version. To retry after connecting
   to Wi-Fi, use **R3 → Check for Updates**.

The Steam shortcut always points at the installed game. Northstar checks
the signed files again on launch and falls back to a working copy if needed.
Saves and backups live under `~/.local/share/geothite/saves` and downloads
under `~/.local/share/geothite/northstar-updates`. A custom `XDG_DATA_HOME`
replaces `~/.local/share` throughout. Reinstalling preserves these folders.

#### Separate portable builds

Use the arrow keys to choose a trait and change its value. Press X to
proceed to naming, Z for the reset prompt and Enter for more tools.

For portable builds, including the separate macOS DMG, use these paths.

| System | First launch | Save directory |
| --- | --- | --- |
| Windows | Use **Extract All** on the ZIP, then double-click **Geothite.exe** inside the extracted folder. | `%LOCALAPPDATA%\Geothite\saves` |
| macOS | Open the DMG, drag **Geothite.app** to **Applications**, then eject the DMG. | `~/Library/Application Support/Geothite/saves` |
| Linux | Extract the tarball, enter the Geothite directory and run `./Geothite`. Run `sh ./install-menu.sh` there for an optional application-menu shortcut. | `$XDG_DATA_HOME/geothite/saves` or `~/.local/share/geothite/saves` |

For builds supplied with individual `.sha256` files, run `shasum -a 256 -c` on the
checksum file on macOS or `sha256sum -c` on Linux from the download directory.
For example, in Windows PowerShell use the name of your ZIP in this check.

```powershell
$zip = 'Geothite-0.1.0-windows-x64.zip'
$expected = ((Get-Content -LiteralPath "$zip.sha256" -Raw) -split '\s+')[0]
if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) { throw 'Download does not match the checksum.' }
```

If Windows reports a missing `VCRUNTIME140.dll`, install the
[Microsoft Visual C++ v14 Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
for the architecture on the ZIP. Linux builds need compatible graphics drivers
and system libraries. See the included `README.txt` for platform details.

To update a portable build, save from the Start menu, close the game and back up the save
directory. Keep the old download until **Continue** works in the new one.
Changing game packs can select a separate save slot. On Linux, run the menu
helper again if the new game folder has a different path.

#### Publish Northstar for Apple Silicon

Use `just publish-mac` on the Mac to publish GitHub main on Pop. To prepare
the same commit ahead of time, use `just release-mac`. The publish command
verifies and reuses the package. Run `just rehearse-mac` to time an isolated
Pop candidate without switching production. See the [release guide](docs/native-releases.md).

#### Build Northstar on your server

Use [the native release guide](docs/native-releases.md) to configure the
Linux Docker host. Run `just release-setup` once. Then `just release-mac-offline`
produces an Apple Silicon DMG and PKG, `just release-linux` produces the Steam
Deck installer, and `just release` builds both from the same local commit.
No push or hosted runner is involved. `just release-dmg` packages the
current signed Mac download without compiling. Products land in
`target/native-release/`. Signing and staging are separate from building.

#### Build and distribute

With the local content pack prepared, the same commands select your current OS:

```sh
just desktop             # Build, validate and install
just desktop-run         # Open the installed app immediately
just desktop-package     # Build a distributable in .local/desktop-dist/
just desktop-repack      # Package the last build without compiling
just desktop-test        # Exercise packaging and recovery with temporary fixtures
```

On macOS, `just desktop` installs **Geothite.app** in `~/Applications` with a
crystal icon, the production title/new-game/Continue flow, the supplied native
pack and 2.5D artwork. `just desktop-package` creates an architecture-specific
DMG with an Applications shortcut and SHA-256 checksum. The app runs independently
of this checkout; F3 switches between 2D and 3D. Saves live in
`~/Library/Application Support/Geothite/saves`, so replacing the app preserves them.
The desktop app plays music and sound effects by default. Normal web play enables
sound on the first click, touch or keypress, subject to browser autoplay rules;
the sound button remembers deliberate mute choices. Native developer clients,
browser location previews (`?preview=...`), embedded training views and
`?development=1` sessions always stay muted.

The 3D view uses simpler meshes for distant pines while keeping nearby trees at
full detail. See the [rendering performance notes](docs/johto-3d-performance.md#pine-distance-lod)
for measurements and the full-detail comparison control.

On Mac, **Settings** appears in the window title bar and the Mac menu bar.
It controls master volume, mute, 2D/3D view, camera reset and fullscreen.
In native Northstar, drag horizontally, move the right stick sideways, or
hold Q/E to rotate around the trainer. The camera keeps its downward angle
and tightens the view when needed to stay inside the loaded terrain.
Settings follow keyboard/controller changes and persist in
`~/Library/Application Support/Geothite/settings.json`. Camera reset and
Reset Settings are available in the same menu.

On Windows, installation goes to `%USERPROFILE%\Games\Geothite` and creates a
Desktop shortcut. Linux installation goes to `~/.local/opt/geothite` with an
application-menu entry. Build separately on each target OS and architecture.
Only distribute the finished archive and its matching SHA-256 file. Windows
and Linux reopen the archive, compare the extracted files to the staged
game and run `--check-installation` with temporary user data. macOS verifies
the signed app and the final disk image. These checks do not open a game window.

Install Rust 1.99 (selected by `rust-toolchain.toml`), `just`, and Git LFS.
macOS also needs Xcode command line tools and Python 3.9+; Windows needs the Visual
Studio C++ tools/Windows SDK; Linux needs the libraries in
[the native runbook](docs/cold-start-3d.md). On a fresh checkout, run
`git lfs pull` and `just desktop-content` once. Preparing source content and a cold
Bevy build can take substantially longer than two minutes. Desktop commands use
fully optimized release builds by default and share a persistent build cache.
`desktop-repack`, `desktop-install` and `desktop-run` skip compilation.

On Windows, `tools/build-desktop.ps1` accepts `-ValidatorDirectory` with
`-SkipBuild` or `-Action Check` when the matching `verify_crystalpack.exe`,
`bundle_open_models.exe` and `bundle_open_people.exe` were built separately.
Set `CARGO_TARGET_DIR` to the client build cache. For example, with the local
Northwind pack and a release client, run this from the repository root.

```powershell
.\tools\build-desktop.ps1 -Action Package -SkipBuild -Pack content-packs/minnesota-northwind-v02.crystalpack -ValidatorDirectory "$env:CARGO_TARGET_DIR\debug"
```

Use `-DistributionDirectory` for a separate Windows output location when
packaging several editions with the same client version. For an isolated
installation test, pass `-InstallDirectory` and `-NoShortcut` together.

Earlier Apple Silicon checks using the `wasm-dev` development profile produced
a DMG in **2m 13s** and installed it in **52s** with a warm cache. The initial
build took substantially longer. That installed app was opened through Launch
Services and reached the interactive New Game flow.
`just desktop-run` captures its launch log in `~/Library/Logs/Geothite/game.log`.

`just desktop-install` installs the last build without compiling, and
`just desktop-check` validates the last build's content/art without opening a
window. Pass a different local pack as a recipe argument, for example
`just desktop-package content-packs/all-pokemon.crystalpack`.
Use `GEOTHITE_DESKTOP_PROFILE=wasm-dev` for shorter development builds with
lighter game-code optimization. Keep the same profile when building and installing.
Close the installed app before updating it. All build products, copied packs,
and distributables remain ignored; they are never source deliverables to commit.

Mac packages use ad-hoc signing for local use by default. For public distribution,
configure `GEOTHITE_SIGN_IDENTITY` with a Developer ID Application certificate
and `GEOTHITE_NOTARY_PROFILE` with an existing `notarytool` keychain profile, then
run `just desktop-release`. This signs with hardened runtime, submits the DMG to
Apple, and staples/validates the notarization ticket. It requires your Apple
Developer credentials; the local package is not notarized. See
[Apple's distribution guide](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution).

### Build local game content

[Game content setup](docs/game-content.md) covers the required tools,
pinned source inputs, validation and play commands for local builds.

```sh
git clone https://github.com/TheCulliganMan/geothite.git
cd geothite
```

With Git LFS and Rust installed, initialize from Windows using WSL Ubuntu-24.04:

```powershell
.\tools\build-crystalpack.ps1
```

With `just` installed, the same entry point selects the platform initializer:

```sh
just crystalpack
```

On macOS, source assembly also requires Homebrew Bison, pkgconf, and libpng.
RGBDS is built from its pinned source commit in the external workspace. The
direct Bash entry point works on macOS and Linux x86_64:

```sh
bash tools/build-crystalpack.sh
```

The script assembles the pinned pret source outside the checkout, exports game
content with Rust, verifies audio and gameplay, and publishes ignored native,
browser, and TUI packs under `content-packs/`. Concurrent agents share these
packs through the [build queue](docs/agent-builds.md).
Publication also checks an earned Lance victory through the Hall of Fame,
credits, title return and the production Continue transaction to New Bark.

### Deploy North Star

The production Docker build requires the [web edition's archive pair](docs/deployment.md#requirements)
in `content-packs/` and an external `NORTHSTAR_CONTENT` directory containing
the website media, guide, Sound Explorer, signed desktop updates and
current installers only. Never archive superseded releases. The generic packs above are for local use. Follow the
[deployment guide](docs/deployment.md) to prepare the inputs, retain the
server secret and data volume, and verify a candidate before promotion.

## Playing

For the prepared browser copy in this checkout, run `just serve` and open
[localhost:3003](http://localhost:3003/?multiplayer=off). Use `just serve 3004`
to select another port; Ctrl-C stops the server. This quick command reuses the
ignored `.local/desktop-3d-runtime` server and browser bundle without rebuilding.
See [local browser serving](docs/game-content.md#serve-a-prepared-browser-copy)
for input requirements and rebuilding from source.

`just play-3d` launches the prepared Bevy desktop client directly in the
bedroom with 3D enabled. For the same entry in the browser, open
[the 3D bedroom](http://localhost:3003/?preview=bedroom&multiplayer=off).
The prepared browser build selects an available WebGPU adapter and falls back
to WebGL when one is unavailable. `just trace-3d` records the native loading
waterfall in `.local/loading-trace.json`; browser tracing uses
`&loading-trace=on`. See [loading diagnostics](docs/cold-start-3d.md#loading-waterfall-diagnostics).
For native 3D stalls, the [frame profiler](docs/frame-profiling.md) records
render intervals, field and battle work, queue delays and slow-frame summaries.


| Action | Keyboard |
| --- | --- |
| Move | Arrow keys or WASD |
| Confirm / interact (A) | `X` |
| Back / cancel (B), hold to run | `Z` |
| Game menu (Start) | `Enter` |
| Select | `Backspace` |
| Open chat | `Space` |
| Send message | `Enter` |
| Close chat | `Esc` |

Rebind Chat, Start, and Select in **Personalization → Keyboard bindings**.
Use a different key for each action. Previously saved choices take precedence.
Choose **Use defaults** and **Save key bindings** to restore the layout above.
Nearby Say messages appear briefly above the speaking trainer in 2D and 2.5D.
Whispers and global channels stay in the chat panel.
Phones show a D-pad, A/B, Start and Select below the game. Hold or slide on the
D-pad to move; Start opens the game menu and skips the opening movie. Rotate the
phone for controls beside the game. Standard gamepads are also supported.
Click or press a key in the game to enable browser audio. Press `?` while the
game has focus to see the controls. On a touchscreen, open **Settings →
Display & controls** to change the button size, move the D-pad to the right,
or turn off on-screen controls when using a keyboard or gamepad. Choose
**Done** to remember the layout in this browser.

In **3D**, drag to rotate the field camera and scroll or pinch to zoom. The 3D view
also animates battle models and menu portraits. Dialogue, commands, health
bars and other interface elements stay anchored to the screen. **Settings →
Reset 3D camera** restores the initial angle and zoom.

Local play requires no online identity. Choose **Multiplayer** to resume,
transfer a previous identity or create one. Keep the latest recovery code
private. It restores access to your player ID. Back up progress separately.
Save in the game menu or open
**Settings → Save games** to save and download a backup. Wide screens also
have a save icon in the top bar. Saves stay in this browser. Clearing browser
storage removes the local identity and saves.

Multiplayer ratings, the user directory, leaderboard totals, privacy choices
and session verifiers persist in a private volume. Active connections, chat history, and in-progress
matches are temporary; players reconnect after a server restart. See
[persistence and cleanup](docs/deployment.md#persistence-and-cleanup).

### Multiplayer

In the browser, press **Space** or tap the chat bubble to open Community.
Choose **Link Club** to find someone to battle or trade with on any map.
Trainers must be in the same world with compatible game packs.

- Pick **Battle**, **Trade**, or **Time Capsule** to list yourself for five
  minutes. Your listing shows your name and chosen activity. Keep exploring
  with chat closed, or choose **Withdraw** to stop taking remote invitations.
- Select **Invite** next to a listed trainer. They have up to 30 seconds to
  accept. You can cancel while you wait. Starting a match clears both listings.
- For a nearby trainer, face them and press A or select their name in **Nearby**.
  These invitations still require both trainers to stay close.

Chat supports nearby Say, map-wide General, Trade, Looking for Group,
private whispers, and custom channels. Type `/help` for available commands.

Use **Privacy & blocking** in online settings to hide your directory entry,
mute a player or block contact. Nearby players can still see your avatar.
Whispers pass through the game server. Use **Social** to search for trainers,
including offline users who allow discovery. Choose an online
trainer and **Whisper**, or select a name in Link Club to message them directly.
The recipient stays selected until you change it, even after closing chat.
Select **×** next to their name to return to your public draft. A badge counts
unread whispers without displaying them over the game.

Leaderboards rank PvP wins and completed battles, PvE wins and completed battles,
completed player trades, and highest combined level of the six non-egg party
members. Ties share a rank. PvP results and trades require confirmation from both
participants; cancelled sessions do not count. PvE follows the game's encounter
results (including captures as wins), excludes tutorials and link battles, and
persists in normal saves. Save restores cannot reduce or double-count a trainer's
recorded totals. Tracking and the user directory begin as players use this update;
historical battles and trades were not stored.

### Desktop play

Build the native client with the 3D overworld renderer enabled:

```sh
git lfs install --local
git lfs pull
cargo build --release --locked -p crystal-bevy --features voxel-view
```

The executable is `target/release/crystal-bevy` (`crystal-bevy.exe` on Windows).
Press `F3` during play to switch between 2D and 3D. Game content is compiled
with the Rust `pack_core` command in [Game content setup](docs/game-content.md).

The 3D renderer includes material-specific highlights, sky reflections, filtered
detail textures and camera-fitted shadows. Native hardware defaults to the high
quality preset with SMAA Ultra, supported SSAO and HDR; browsers use balanced
quality. Character paintings use filtered mipmaps, and authored 3D textures
use anisotropic filtering for clearer oblique views and less texture shimmer.
See [render quality settings](docs/render-quality.md) for presets and fallbacks.

In 3D, the Pokémon that used Surf carries the trainer even if you reorder
your party. The trainer's seated pose fits the Pokémon's body width and
moves with its back as it turns and swims. The Pokémon keeps its Pokédex
dimensions from the pack.

In 3D, stop on a chair, bench, or stool, or face an empty seat directly ahead.
After a short pause, the trainer sits automatically. Moving away makes them stand.
Human NPCs placed on recognized seats use the same seated pose. The shared animation
blends the hips, legs, hands, and body position smoothly, including interrupted transitions.
This animation preserves the game’s movement and collision rules.

For native play, install the Rust toolchain specified in `rust-toolchain.toml`
and your platform's Bevy build dependencies. Launch with the generated pack:

```sh
cargo run --release --locked -p crystal-bevy --features voxel-view -- \
  --pack content-packs/core-modular.crystalpack \
  --save-path content-packs/player.crystalsave
```

Add `--load-save content-packs/player.crystalsave` to load that save.
3D uses natural movement by default for every input device: walk diagonally,
stop between tiles, and use partial left-stick tilt for slower movement.
Arrow keys, WASD, the D-pad, and the left stick follow the camera, including
while it rotates. Combine two directions for diagonals
at the same walking speed. Collision, encounters, doors, and
scripts still use the shared production controller. 2D and the text client
retain their normal tile controls. See [natural movement](modpacks/natural-movement/README.md)
for the optional pack builder and opt-out setting.

The native graphical client uses arrows to move, `X` for A, `Z` for B,
`Enter` for Start and `Backspace` or Right Shift for Select.
Hold B (`Z`) with a direction to run at twice walking speed.
[Running shoes](modpacks/running-shoes/README.md) are enabled by default.

The [competitive battle mod](modpacks/competitive-battles/README.md) adds a
physical/special category for each move, a move inspection board, and a
trainer AI that plans attacks, recovery, and switches through the Rust battle
engine. Six trainer-class profiles share the same search strength, with distinct
styles for pressure, setup, disruption, endurance, switching, and balanced play.
The pack initializer and hosted pack preparation enable it by default.
Its builder can also create a separate ignored pack from existing local content.

Standard packs also enable [Wild Challenge](modpacks/wild-challenge/README.md):
wild Pokémon scale with your team, receive legal complementary movesets, and
use the competitive planner. Native, browser, and terminal/MCP builds share
these defaults. Existing external content can be refreshed with the Rust
`pack_default_battles` builder documented in the content guide. These rules
change pack identity; use a new save for a newly upgraded pack.

The refreshed local browser game is available at
<http://localhost:3006/?multiplayer=off>. Its prepared runtime can be restarted
with `just serve 3006 .local/default-battles-runtime`.

Native Bevy enables gamepads and responsive window sizing by default, starting
with an initial window up to 1280×800, fitted to the display’s DPI and size. Steam Deck and other handhelds can use their standard gamepad or
Steam Input's gamepad output; keyboard mappings remain available alongside it.

| Native controller action | Standard / Xbox button |
| --- | --- |
| Move | D-pad or left stick |
| Confirm / interact | A (south) |
| Cancel / run while moving | B (east) |
| Game menu / Select | Start / Back |
| Toggle borderless fullscreen | X (west), or keyboard `F11` |
| Toggle optional 2.5D view | Y (north) |
| Steer 3D camera | Right stick or drag with either mouse button |
| Cycle close orbit / wide orbit outside native Northstar | Select / Back, or keyboard Backspace or Right Shift |
| Rotate 3D camera continuously | Hold LB / RB, or keyboard `Q` / `E` |
| Zoom outside native Northstar | LT / RT |

Native Northstar uses horizontal rotation only. In other views, drag to rotate and tilt with either mouse button on desktop or the
left button in the browser. Two-finger trackpad scrolling rotates horizontally
and zooms vertically. Gamepad Select / Back alternates between close orbit
(150%) and wide orbit (75%). Touch dragging rotates horizontally and zooms
vertically. Pinch with two fingers to zoom.

In the 3D overworld, forward follows where the camera looks and left/right
strafe across the view with keyboard, D-pad, or stick. Menus and 2D retain
the original Select action.

Sticks use a deadzone; menus and tile movement keep stable cardinal selection. Disconnecting a controller
releases its inputs; a docked controller can take over from an idle built-in pad.
After focus loss or a native overlay, release the controls before resuming.
Linux source builds also need the development package for `libudev` (for example,
`libudev-dev` on Debian/Ubuntu), used by the native gamepad backend.

Wide screens dock field dialogue and panels in a right-hand column. Portrait
screens place dialogue at the bottom center. Both 2D and 2.5D views use this
responsive layout, with smaller insets to keep panels on small screens.

### Browser agent play

In browsers that implement the current WebMCP `document.modelContext` API,
the game registers tools to observe the current presentation, read player and
party status, inspect visible surroundings and input flow, press original Game
Boy buttons, and initiate the existing multiplayer interactions. Open **How to
play → Agent tools** to see whether registration succeeded.

The WebMCP surface follows the same information boundary as a human player. It
returns on-screen text and menus, inspectable trainer/party state, and relative
positions of people visible in the viewport. It does not expose walkthroughs,
objectives, event or engine flags, hidden objects, absolute world coordinates,
map dimensions, collision data, or pathfinding. Every game action still goes
through the normal input system, and a human keypress cancels agent input.

## Development

### Building one component

Agents working together on `main` use [file claims and a shared build
queue](docs/agent-builds.md). Run `just agents` to see file ownership and
`just builds` to see queued jobs and completed products. Editing needs no
build. When you need an executable, `just build game` (also `just compile
game`) selects the local graphical client. `just code core` requests only
a library type check. The commands require Python 3.9+, Git and `just`.

| Component | What gets selected |
| --- | --- |
| `core`, `net`, `audio`, `runtime` | One Rust library and its dependencies |
| `assets` | Runtime pack reader with authoring disabled |
| `authoring` | Pack authoring library without linking the export tools |
| `voxel` | 3D renderer library |
| `game` (default), `2d` | Local graphical executable with 3D enabled or classic 2D only |
| `server`, `tui` | Native server or terminal executable |
| `renderer` | Native pack-backed location renderer for `just render MAP X Y` |
| `pack` | Verified shared pack export, available through `build` only |

Library checks stop at the library boundary. Choose the consuming executable
after changing a public API. A check skips linking, so go directly to
`just compile` if you need a binary on every iteration. With Cargo alone use
`cargo game-check`, `cargo game`, `cargo game-check-2d` or `cargo game-2d`.
Add `--timings` to a normal Cargo build to see where it spends time.

For browser work, `just web-build renderer` compiles only the 2D WebGL client
using `wasm-dev`. Choose `voxel` for both 3D backends, CPU workers and
artwork, `audio` for the Rust synth or `browser` for the full set.
`just web-refresh target/dialogue-overhaul-2d-web renderer` regenerates the
selected bindings in an existing, unversioned local preview. Reload the page
after it finishes. The queue selects the shared WASM cache.
See [browser packaging](docs/deployment.md#package-a-browser-component)
for release archives and reuse of CI output.

### Cargo profiles and caches

The game uses Bevy 0.20 and Rust 1.99.0, pinned in `rust-toolchain.toml`.
Shared dependency versions and local crate paths live in the workspace
`Cargo.toml`. At the root, plain `cargo build`, `check` and `test` now select
`crystal-bevy`. Use `-p` to select a different member or `--workspace` when
you explicitly need every member. The local graphical default still includes 3D.

Cargo defaults to two jobs. Development builds use incremental compilation,
level 1 optimization and source locations for game crates. The large asset
catalog uses level 0. Third-party dependencies keep level 2 optimization
and omit debug records. This reduces linker input and limits debugger detail
inside dependencies. A profile change incurs a first rebuild. Tests reuse the
engine settings and compile game code at level 0. Release settings are unchanged.
The queue serializes heavy builds, keeps the two-job limit and selects
caches by purpose. Keep the same configuration across agents. Use the default test
profile for regressions and `wasm-dev` for playable browser iteration.
Radio oracle replay cases are opt-in with `--ignored` and
`CRYSTAL_RADIO_ORACLE_ROOT` pointing to the external source/capture workspace.
Normal builds and self-contained radio tests require no oracle captures.

Production clients depend on `crystal-assets` without its `pack-authoring`
feature, so they compile the pack loader, validation, runtime rules and server
wrappers without the regional map, art and story builders. Build the intended
package (`-p geothite`, `-p crystal-bevy` or `-p crystal-web-server`) to retain
that boundary. Direct `-p crystal-assets` builder commands keep authoring enabled
by default; workspace-wide builds and `test-fixtures` enable it too through
Cargo feature unification. See the [content build feature guide](docs/game-content.md#runtime-and-authoring-builds).

For optional independent PC and Mailbox LCD comparisons, see the
[menu reference capture guide](docs/menu-oracle.md). Its emulator environment
and generated references remain external to the repository and game bundle.

Run the graphical client with the optional Bevy development tools and a local pack:

```sh
cargo bevy-dev -- \
  --pack content-packs/realtime-clock.browser.crystalpack
```

`F8` shows or hides FPS diagnostics, `F9` toggles the frame-time graph within
that overlay on native builds, and `F10` toggles UI layout outlines.
The browser supports the FPS counter; its WebGL2 renderer cannot display the graph.
Bevy's 3D render-buffer overlay
uses `F1` to cycle modes and `F2` to cycle opacity. Overlays start hidden.
The feature also enables Bevy's development assertions. Compiled game packs
require a restart after rebuilding. These tools are
opt-in for the graphical client and work with both renderer modes. Normal
desktop, browser, and terminal builds do not enable them. Use `cargo game-check`
for the graphical client alone, `cargo bevy-check` for all its targets, or
`cargo bevy-test` for library tests. These include the 3D renderer.
Use `cargo bevy-tools-check` to also check the development tools and location
capture examples.
Existing `F3` view,
`F6` capture, and `F11` fullscreen controls remain available.

Native state and schedule diagrams are included in `dev-tools`. Enable file
export explicitly when launching the actual graphical client:

```sh
CRYSTAL_BEVY_DIAGRAMS=target/bevy-diagrams cargo bevy-dev -- \
  --pack content-packs/realtime-clock.browser.crystalpack
```

Open `target/bevy-diagrams/main-index.md` or `render-index.md` for schedule
diagrams with Mermaid previews. Each schedule also has Graphviz ordering and
component/resource-access DOT files; the JSON contains query filters,
set run conditions, conflicts, and dependencies inserted by schedule build
passes. Solid arrows represent
ordering, dashed arrows represent set membership; access graphs label reads,
writes, and conflicts. The currently executing collector schedules (`Main`
and `ExtractSchedule`) are excluded. Render diagrams refresh as Bevy builds
additional schedules, including per-view schedules; `F7` refreshes the main
schedule export. No Graphviz installation is required for Mermaid previews.

`observed-state-flow.md` and `.mmd` record the controller's visible phases and
menus as you play. They show only transitions observed during that session,
not every possible game transition. The controller remains authoritative;
these tools read its presentation cache and never dispatch input. File export
is native-only and disabled unless `CRYSTAL_BEVY_DIAGRAMS` is set. All output
under `target/` is ignored and should be removed after use.

The workspace is organized around focused Rust crates:

| Path | Responsibility |
| --- | --- |
| `crates/crystal-core` | Game state, timing, battles, and world rules. |
| `crates/crystal-assets` | Compiled game data and content packs. |
| `crates/crystal-audio` | Native Rust synthesis, source linking, and audio auditing. |
| `crates/crystal-net` | Multiplayer protocol and transport. |
| `crates/crystal-bevy` | Desktop and WASM game client. |
| `crates/crystal-render-api` | Shared presentation snapshots. |
| `crates/crystal-tui` | Native text snapshots and terminal UI. |
| `crates/crystal-voxel-view` | 3D terrain, actors, cameras, and battles. |
| `crates/crystal-web-server` | HTTP hosting and multiplayer relay. |
| `web-client` | Browser page, controls, thin WASM audio worker, and chat UI. |

Check the server and run the browser session tests (the latter require Node.js):

```sh
cargo check --locked -p crystal-web-server
npm ci
npm run test:browser
```

The production Dockerfile builds the server and WASM client from the same
revision. Keep protocol changes coordinated across both. Generated game packs
should be regenerated using the canonical exporter, not edited manually.
Audio programs come from your separately supplied pack; the Rust exporter
is in this repository. See [Native Crystal audio](audio/README.md) for export and regression checks.
No TypeScript or JavaScript build tool is required to synthesize or export audio.

## Contributing

Bug reports should include the revision, platform or browser, reproduction
steps, and any relevant logs. For gameplay differences, describe the expected
Pokémon Crystal behavior and what happened instead.

Keep changes focused and add regression coverage for behavior fixes. Include
screenshots for visual changes and the checks you ran in pull requests.

## Further reading

- [Meshtastic battle/trade profile](modpacks/meshtastic/README.md)
- [Flygon modpack](modpacks/flygon/README.md)
- [Native Rust text renderer and TUI](modpacks/text-tui/README.md)
- [Minnesota caves: Crystal reference layouts and native verification](planning/minnesota/caves/johto-quality-v01/REVIEW.md)
- [Grand Marais town prototype and fast 2D review loop](planning/minnesota/playable/README.md)
- [Hand-authored North Shore route, native overlay and review evidence](planning/minnesota/routes/MN_R11.md)
- [Hand-authored Gunflint Trail, native overlay and production 2D review](planning/minnesota/routes/MN_R12.md)
- [Hand-authored League Approach, eighteen native chunks and Cedar Shelter](planning/minnesota/routes/MN_R13.md)
- [Hand-authored Headwaters Trail, nine native chunks and wooden-rail crossing](planning/minnesota/routes/MN_R14.md)
- [Compact Minnesota River Valley: two timber bridges, optional terrace and cave pocket](planning/minnesota/routes/MN_R03.md)
- [Twin Cities park crossing: protected bridge, battle-or-grass lane and picnic spur](planning/minnesota/routes/MN_R04.md)
- [Compact Prairie Farm Road: westward nursery ledge, drainage bridge and two farm rooms](planning/minnesota/routes/MN_R02.md)
- [Compact Driftless Trail: native uphill ramp, one-way bluff descent and two rooms](planning/minnesota/routes/MN_R01.md)
- [Compact Central Lakes review: one map, one-way ledge, gated dock and lake cabin](planning/minnesota/routes/MN_R15.md)
- [Wild Challenge: player-relative levels and competitive wild movesets](modpacks/wild-challenge/README.md)
- [Trainer rematches with level and moveset scaling](modpacks/trainer-rematches/README.md)
- [Northwoods Pokédex: cries and walking sprites](https://geothite.ryanculligan.com/pokedex/) · [Northstar staging and verification](docs/pokedex-web.md#stage-with-northstar)
- [Deployment and maintenance](docs/deployment.md)
- [Game fidelity audit](FIDELITY_AUDIT.md)
- [Renderer inspection](RENDER_AT_LOCATION.md)
- [Repeatable CPU/GPU gameplay audit](tools/PERFORMANCE_AUDIT.md)
- [Operation profiling](tools/OPERATION_PROFILING.md)

## Alternative frontends

The renderer-independent `crystal-runtime` crate owns game sessions, commands,
snapshots, saves and audio cue resolution. `crystal-audio::pcm` decodes the same
packed sounds for custom audio devices. See [the frontend assessment and integration
guide](docs/FRONTEND_ARCHITECTURE.md) for the headless example and remaining UI
controller work.

### Minnesota harvests and frozen lakes

The [berry and apricorn runbook](planning/minnesota/fruit-groves/README.md)
records the renewable fruit-tree overlay, including twenty berry stops across
the two twenty-trainer Mississippi routes and harvests throughout Minnesota. The
[frozen-water overlay](planning/minnesota/regions/ice/FROZEN-WATER.md) carries
those onto the current compact geography with slippery inland lakes and
solid Crystal Ice Path rock rims. North Shore remains unfrozen.

### Minnesota fishing guru route houses

The [fishing-guru runbook](planning/minnesota/playable/fishing-rods.md) records
the executed Rust build of the ignored 716-map route-house pack, its
Old/Good/Super Rod progression and fishermen's post-battle directions. All rod
controller regressions passed. The [HM runbook](planning/minnesota/playable/hm-progression.md)
records seven badge-paced handoffs and 18 visit-unlocked Fly hubs. The former
`minnesota-field-progression-v03.crystalpack` lineage is withdrawn: it retains
obsolete northern geometry. New publication must use the canonical compact
coast/Gunflint lineage; the old pack is historical, not a current build parent.


### Reviewed Minnesota map continuation — 2026-11-01

The [reviewed map rebuild](planning/minnesota/revisions/reviewed-maps-v01/README.md)
provides one executed Rust command for all eighteen winter, cliff/boulder, native
grass-Cut, Ely, Inner Basin, optional Safari, Rochester, Grand Rapids, Mankato and Brainerd stages. It starts from the frozen coastal parent
and reproduces the verified continuation byte for byte. Its source index binds
the final layouts of 30 affected native maps, preserving the other regional
content and early dry-bank fishing. The optional expedition now has verified
native trainer-back battles, current stairs and free story travel. The combined
pack is selected for local map review through `world.json`; the
[regional review](planning/minnesota/revisions/reviewed-maps-v01/REGIONAL-REVIEW.md)
records the additional city/train/fair/river checks and remaining story and
visual-quality work. This selection does not deploy a browser release or
migrate existing saves. The
[Rochester review](planning/minnesota/towns/rochester-care-green-v01/README.md)
adds shorter inhabited streets, complete native façades, nine current controller
cases and an earned first badge. Its whole town and five actual player views
were inspected; two fresh stdio sessions pass with empty stderr.
The [Grand Rapids review](planning/minnesota/towns/grand-rapids-depot-quay-v01/README.md)
then brings care/depot onto the street and the shop onto the quay, clearing both
street and pier lanes. Twelve current controller cases, two stdio sessions
(269 calls, empty stderr), five native views and the updated 108-map atlas pass.
Its v05 continuation remains available. The subsequent
[Mankato terrace/pond garden](planning/minnesota/towns/mankato-terrace-pond-v01/README.md)
was selected locally as `minnesota-reviewed-maps-v06.crystalpack`: care/Gym share
the upper court, with the shop and two open dry fishing banks beside the pond.
Six native cases,403 stdio calls with empty stderr, five saved player views and
five complete source-frame matches pass. All742 other maps remain exact. Early
Old Rod gift/casting/Run/Continue and guru-repeat checks pass on v06, preserving
ten Winona and six first-route dry banks without badges or field moves.
The subsequent [Brainerd lake-street review](planning/minnesota/towns/brainerd-lakeside-loop-v01/README.md)
was selected as `minnesota-reviewed-maps-v07.crystalpack`. Its original supply
cabin joins the lake street; both main-road lanes work and the pier uses its
proper right cap. Four native cases, 845 stdio calls with empty stderr, eight
exact source-frame matches and four actual saved views pass. All other maps,
existing content and early dry-bank fishing remain exact.
The subsequent [R16 prairie seed bank](planning/minnesota/routes/r16-seed-bank-v01/README.md)
was selected locally as `minnesota-reviewed-maps-v08.crystalpack`. A short native
hop beside the existing grower/flowers has two yellow-grass uphill returns.
Three controller cases,186clean stdio calls and six exact native source-frame
matches pass. Both bridges, the original hayfield drop, all other maps and early
zero-badge fishing remain exact. The nineteen-stage Rust build reproduces it.
The subsequent [Prairie Farm Road garden](planning/minnesota/routes/r02-working-farmyard-v01/README.md)
is selected locally as `minnesota-reviewed-maps-v09.crystalpack`. Golden crop
beds, working stakes and a grower's once-only Berry give the farmhouse shoulder
a useful stop. Five native cases,496clean stdio calls, six exact native frames
and three played views pass, including both lanes of both real town seams.
Early fishing and every other map remain exact; the twenty-stage Rust build
reproduces both v09 and its v08 parent.

### Selected Minnesota outdoor review — 2026-10-28

For missing runtime commands after Minneapolis cyclist battles, the
[Minnesota script repair](planning/minnesota/trainers/README.md#missing-battle-return-commands)
provides the verified Rust build/repair commands and the ignored
`content-packs/minnesota-scripts-repaired-r15-v01.crystalpack` successor. It restores
all 18 battle-return handlers while preserving the parent content and audio.

The verified game build is
`content-packs/minnesota-progression-rewards-v04.crystalpack` (705 maps), recorded
as `progression_rewards_revision` in `planning/minnesota/world.json`. Its parent
is the [accepted R11 terrain](planning/minnesota/revisions/route-grass-v01/current-r11-v01/README.md).
Follow `active_local_review_revision` for later terrain successors.

The Minneapolis tool workshop gives a rebuilt bicycle, with native PACK
registration and SELECT riding. Tamarack awards one Master Ball after Boundary
Waters restoration. The Winona aide awards Great Balls, Itemfinder, Exp. Share,
Lucky Egg and Rare Candies for caught Minnesota species milestones. Grand Marais
can recover a failed Machine Part delivery without giving another starter.

Five native reward cases, the earned opening, three byte-clean production stdio
replays and all 377 audio checks pass on this exact identity. All terrain,
actors, warps, teams and encounters are preserved; 701 parent map modules are
exact. The [full story](planning/minnesota/revisions/current-story-v01/README.md),
complex lairs, six rival battles, 24 added grunts and written League remain.

```sh
./target/northstar-story/wasm-dev/geothite play content-packs/minnesota-progression-rewards-v04.crystalpack
```

Use this newly built client for the regional caught-count query. See the
[verified reward build/run receipt](planning/minnesota/revisions/comprehensive-game-v01/README.md)
and [full completion requirements](planning/minnesota/revisions/comprehensive-game-v01/requirements.json).
The comprehensive-game goal remains active: final-pack HM/fishing replays,
legal acquisition verification for all225 species and full campaign acceptance
still need work.
Packs, reached saves and renders remain ignored.

## Minnesota Town Map and Fly

The [native atlas runbook](planning/minnesota/town-map/README.md) records the
one-screen 160×144 Minnesota Town Map, hand-composed from the original Johto
tiles and palettes and shared with Fly. It includes the verified ignored flight
pack, exact build/test commands, production UI renders and a controller flight
to Grand Marais. Existing artwork and audio remain unchanged.

The River Bluffs North [wooded-terrace revision](planning/minnesota/routes/r05-wooded-terraces-v01/README.md)
was selected locally as `content-packs/minnesota-reviewed-maps-v10.crystalpack`
and is preserved by v11.
Winding two-tile trails and pine/grass pockets replace bare terrace shoulders;
continuous native cliff faces replace boulder rims and interior rocks sit back
from the edges. All five stairs, both cave mouths and early fishing pass. Eight
native courses, 929 terrace stdio calls plus the cave course, ten exact native
frames and three played views verify the local revision. All other maps and
existing programs, regional fauna, fishing, art/audio and attributes stay exact.
The twenty-one-stage source build reproduces v09 as well. Broader map quality
and earned regional progression remain open.

The [Pine Country fork revision](planning/minnesota/routes/r06-pine-fork-v01/README.md) built
`content-packs/minnesota-reviewed-maps-v11.crystalpack`, the parent of the current
local spawn revision. Its native dry downhill
hop, closed pine flanks and six-grass uphill choices give the lake road a distinct
return trip. The original northern hop, Cut-gated Ether/stair, cabins, Super Rod
guru, bridge and pier remain intact; the lookout rim is continuous. Seven native
courses, 938 actual stdio calls, ten exact complete native frames and four played
views pass. All 742 other maps and existing programs, fauna/fishing, rooms,
attributes and art/audio stay exact. The twenty-two-stage source build reproduces
v10 as well. Broader map quality and earned regional progression remain open.

The [Minnesota encounter revision](planning/minnesota/pokemon/acquisition-v01/region-ecology-v01/README.md)
rebuilds walking, Surf, fishing, Headbutt, and Safari encounters across the
region, including the full 225-species active roster.

## Minnesota native sprite review

The [November 3 artwork checkpoint](planning/minnesota/pokemon/NATIVE-ART-20261103.md)
contains the verified local pack-build commands, exact selected-art checks and
normal/shiny battle fixtures for 52 revised species. This local artwork candidate
does not change the selected world pack or public deployment.
