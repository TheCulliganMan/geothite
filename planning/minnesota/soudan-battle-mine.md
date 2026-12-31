# Soudan Battle Mine

The cage only goes deeper during a shift. Register three partners, win seven
singles and finish in the Montana stope. Clear another shift to extend the
same streak. After a loss, the next crew starts at the surface.

## Getting there

Pin **Soudan Battle Mine** on the Pokégear map. Follow the sign west
through the pines in Ely. In the mine yard, follow
the paving to the building under the twin wheels. Anyone can visit the
Dry House. After entering the Hall of Fame, return solo and talk to the
engineer straight ahead. The clerk on the right accepts BP from all six
[Frontier venues](battle-frontier.md). The same challenge is available
from **Start → Outings → Frontier → Soudan Battle Mine**.

| At the desk | Controls |
| --- | --- |
| Rules | **Start** shows your Shift Book. **A** enters or resumes. **Select** on an active course offers retirement with confirmation. |
| Registration | Use the arrows and **A** to choose three in order. **A** again removes a pick, **Select** clears all picks and **Start** locks the team. |
| No. 8 shaft | Read the levels from top to bottom. The lit stop is your next match. The board shows the opponent and the primary type of their lead. Arrows pick a partner, **A** puts it first, **Select** inspects your team and **Start** fights. |
| After a match | **Select** reviews the opposing three, including items and moves. **A** descends after a win or returns to registration after the shift. |
| Taking a break | **B** on the shaft or result returns to the Frontier map. Back out to the field and save normally. Resume from either entrance. |

Both teams fight **3 vs. 3, level 50, Set style**. Choose different species.
No two may hold the same item. Empty hands are fine. Eggs, mail carriers
and restricted legendary partners stay out. HP, PP, status and equipment
reset for each match. The field party, Pack, trainer flags, money, EXP and
battle style are preserved. You can change the lead between fights. The
three registration cards and their equipment stay locked until the shift ends.

### The Pickaxe

The Shift Book lists the complete prize before entry. Only the seventh win
pays. The first clear normally earns **38 BP**. A new shift after a loss
with a Pickaxe already in the case earns **30 BP** on completion.

| Consecutive wins | Last match | Award |
| --- | --- | --- |
| 7 | A visiting shift boss | Pickaxe |
| 21 | Flint with Noctector, Bankmaw and Fortigard | Silver Pickaxe and 12 extra BP |
| 49 | Flint with Cyprielle, Borealynx and Taconarch | Gold Pickaxe and 24 extra BP |

A shift pays 18 BP plus 3 per previous full set in the current streak, capped
at six sets. Add 20 for the first Pickaxe or 12 for a repeat clear, plus
60 if this completes the six-medal case. Silver and gold upgrade the same
medal. Loss or retirement ends the current streak and leaves all banked BP,
medals and personal bests intact. Keep playing after gold for longer streaks.

## Building a shift

The seven-match structure, recovery, trainer battles and equipment rules
come from the [Crystal facility](https://bulbapedia.bulbagarden.net/wiki/Battle_Tower_%28Generation_II%29)
and [its singles rules](https://www.serebii.net/crystal/battletower.shtml).
The carried streak, seven-win payouts and two milestone challenges draw
on [Sinnoh's tower](https://bulbapedia.bulbagarden.net/wiki/Battle_Tower_%28Generation_IV%29)
and [Smogon's breakdown of the format](https://www.smogon.com/ingame/bt/dp_bt_intro).
Minnesota normalizes partners in both directions, permits lead changes
and gives the player one scouting clue before a match.

1. The trainer ID and number of prior entries seed the shift. Draw one level
   in each of 1–4, 5–8, 9–13, 14–17, 18–21 and 22–26. Finish on 27.
   Deal six distinct station names, then Montana. The intermediate work
   stations and their schedule are fictional.
2. Invite six distinct solo road trainers. A shift boss normally takes the
   last stop. Flint replaces the scheduled host on exactly wins 21 and 49.
   Reserve his trio before generating any other opponents.
3. Draw 21 different active regional final forms. Favor a station's types for
   the opener, a sturdy switch into uncovered weaknesses for the second and
   speed and a complementary attacking stat for the closer. Neither the
   player's team nor real time affects the selection.
4. Use the pack's type chart, move categories, level lessons and machines.
   Pick reliable attacks, coverage and tactics that suit the trainer.
   The last three stations and longer streaks favor stronger, better-covered
   trios. Both sides stay at level 50.
5. Prepare all seven fights before accepting the cards. A save holds the
   registration, seed, standings and completed rounds. Resuming deals the
   same set under the same catalog and skips finished stops. Old Pickaxes
   and wins count. Ineligible old cards can be replaced without rerolling
   the draw. A carried streak can put Flint partway through a shift.

The [draw](../../crates/crystal-bevy/src/bevy_shell/northstar_frontier/mine.rs),
[match handoff](../../crates/crystal-bevy/src/bevy_shell/northstar_frontier/exhibition.rs)
and [saved standings](../../crates/crystal-core/src/northstar/frontier.rs)
are shared between the Dry House and Outings.

## Place and scale

Soudan sits near Tower on the south shore of Lake Vermilion, west of Ely
on the Vermilion Range. The game compresses that distance into a western
spur with its own marker one tile west of Ely. It retains Ely's underlying
caught-location number. The ore yard
commemorates mining from 1884 to 1962. Its tile shows the reddish streak
of hematite. See the Minnesota Historical Society's [mine history](https://www.mnhs.org/mnopedia/search/index/place/soudan-mine-tower)
and [park history](https://www.mnhs.org/mnopedia/search/index/place/lake-vermilion-soudan-underground-mine-state-park),
the [DNR range description](https://files.dnr.state.mn.us/lands_minerals/mpes_projects/reports/reports255_1_265_266.pdf#page=156)
and the [University of Minnesota mineral guide](https://commonminerals.esci.umn.edu/minerals-g-m/hematite).

The paired sheave wheels, hanging clothes and lamp racks come from the
[DNR surface guide](https://files.dnr.state.mn.us/destinations/state_parks/audio_tours/soudan/ch-brochure.pdf).
No. 8 had opposing east and west cages. A shaft station led to the train
and a drift to the place where miners removed the ore. The game uses
the [DNR virtual tour](https://www.dnr.state.mn.us/state-parks/virtual-tours/lake-vermilion/dialup.html)
for the industrial details and the [DNR mine description](https://www.dnr.state.mn.us/state-parks/tours/lake-vermilion-soudan.html)
for the **2,341-foot trip down the shaft to Level 27** and the rail approach
to the Montana stope. The shaft display spaces the seven stops for readability.

## Map and interaction sources

The starting reference was the [Guide index](https://geothite.ryanculligan.com/guide/v1/index.json)
and [MnEly room](https://geothite.ryanculligan.com/guide/v1/rooms/MnEly.json)
at release 2026122801, source `3e84e4b15608e720420aec7a1177a1fee4c26222`,
pack SHA-256 `dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04`.
That static Ely room has north and east connections, the clinic door at
(11,21) and trees on the west edge. The following paths describe the new
[map overlay](../../crates/crystal-assets/src/soudan.rs),
[room plan](towns/soudan-dry-house.json) and [scene text](story.json).
They are source-derived directions. The published reference predates the
spur and these are not controller observations.

| Map | Approach and interaction | Script |
| --- | --- | --- |
| MnEly | At (5,18) read north at (5,17). Walk west along y=18 or 19 past x=0. | MnElySoudanSign |
| MnSoudan | Enter at x=39. Walk west to x=17. Turn north at (17,18), pass the guide at (15,17) and enter (17,15). | MnSoudanGuide, MnSoudanEntry at (21,17), warp 1 to room warp 3 |
| MnSoudanDryHouse | From (8,10) walk north to (8,6). Face the engineer at (8,5) and press **A**. | MnSoudanDryHouseTalk0 |
| MnSoudanDryHouse | From (10,6) face the clerk at (11,6) and press **A**. | MnSoudanDryHouseTalk1 |
| MnSoudanDryHouse | Walk south through (8,11) or (9,11). Return at (17,16) and take the paved path east to Ely. | Room warps 1 and 2 to yard warp 2 |

The [interaction handler](../../crates/crystal-bevy/src/bevy_shell/northstar_frontier.rs)
opens the desks only for a solo player with a Hall of Fame record. Other
visitors hear the native dialogue. The six exhibits and the waiting
challenger work before and after induction.
