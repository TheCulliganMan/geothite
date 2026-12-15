# Returning Current field guide

## If you lose the trail

You can leave every Gear call for later. In the field, talk to the person
who sent you. Open the Journal for a reminder of your next stop.

| Where you are | Who to ask | What to do |
| --- | --- | --- |
| Rochester clinic | Ivy | Shout Iver’s name, whistle twice or let Ivy talk. All three help. When the line cuts out, look for Jo at the house south of Rail Dispatch in Minneapolis. |
| Rail Dispatch | Ellis | Listen at the cell, then turn off the cargo breaker and the cell lock downstairs. Come back up and lift the latch. Take Ellis’s sketch to the courier at Union Depot in St. Paul. |
| St. Cloud | Sera | Find her west of the station. Stand by her when Reed tries to take the lamp. She’ll warn Nell herself. |
| Bemidji | Field officer | Bring the marks from Lake Itasca. Ask for help comparing the reports if you get stuck. The officer will keep your findings while you find any missing witnesses. |
| Grand Rapids | Survey technician | Hand over Finn’s meter. Take both pump times to the engineer at Harbor Workshop across the canal in Duluth. |
| Boundary Waters | Shelter assistant | After you battle Hale, the assistant handles the boat call. Take the hatch in the lower right. If an older save left it closed, speak to the assistant. |
| Intake | Finn | Battle Reed, stop the drive beside him, close the outlet down and right, then open the bypass left of the drive. Check the last switch again to hear Finn’s directions. |

## Three roads from Brainerd

**North to Leech Lake on Route 7.** Try Reed Meadow in the morning for Riceling and Tapduck. At the fishing landing farther north, listen for Yodeloon. It turns up in the grass, on the water and on a Super Rod. Cast there at night for a chance at Reverloon.

**West to Detroit Lakes on Route 15.** Look for Flossail and Cacheek in the daytime grass around Shiner Lake. From the dock, a Good Rod can hook Mudnip. A Super Rod can find Pothollow after dark. Follow the prairie west into the trees for Shedstag.

**East to Mille Lacs on Route 18.** Check the grass near the marina for Tesslarv and Clinklaw. Farther east, Squallfin is a common sight by day. Search the same grass at night for Skimnymph and Flurrit.

## Dot’s Mille Lacs survey

Join Dot on the pier before casting. The Route 18 ranger offers a Good Rod after the Shore Watch circuit and Lake Badge. Ask at the fishing house on Route 6, Pine Country Road, for the Super Rod. You can cast from the bank without Surf.

Hook Keypout and Crappeller at Mille Lacs in either order and return to Dot for Mystic Water. Starting the fishing battle is enough, even if you let the fish go. Once the intake crew is safe and the water rises, hook Latchusk here at night for a King’s Rock.

| At Mille Lacs | When | What to use | Share of successful hooks |
| --- | --- | --- | --- |
| Keypout | Morning and day | Good Rod | 90 in 256 |
| Keypout | Night | Good Rod | 115 in 256 |
| Latchusk | Night | Super Rod | 76 in 256 |
| Crappeller | Any time | Super Rod | 52 in 256 |

The same odds apply during a swarm. You can also find Keypout and Latchusk while surfing at night, but Dot only counts bites on a rod. Mille Lacs is the only place to find a wild Crappeller. You can also raise one by training Trollure to level 40.

## Battle notes

* **Minneapolis.** Talk to the witness in the park before facing Voss. Save a Fire or Rock move for Pucklet. Its Ice Shard can land first, even against a faster partner. In Records, Keypout can disable your last move. At the relay, Sparkveil can put up Light Screen. Bring a second attack and a physical option.
* **The mine.** Look for the same tricks as you descend. The conveyor guard’s Latchquill can pair Defense Curl with Rollout. At the pumps, Canalarm can put up Light Screen. Reed’s Pupump has learned Signal Beam by the time you meet him below.
* **The North Shore and Gunflint.** The strongest partner on each Route 11 team is level 43–45. Route 12 goes to 44–46. Signe’s Zizalith and Paddarray can show you why it pays to watch the weather before you reach the shelter.
* **The shelter.** Hale’s Pupump can call rain. That helps Leechurge’s Surf, Canalarm’s Thunder and Wreckquiem’s Hydro Pump. Canalarm can call more rain. A Ground partner can face Thunder, but watch for Hydro Pump on the next switch.
* **The intake.** Reed’s Crookveil can use Quick Attack, and Silohawk knows Pursuit. Consider the cost of switching out a hurt partner. Reed still has Pupump, now at level 48 with a Gold Berry. Haze can undo turns of setup.
* **The road to Ely.** The strongest partners on Route 13 reach levels 46–48. Try the practice matches before registration. Watch for Grey Tag, another move that can strike first.

## Authoring and verification

[Encounter tables](ecology.json) change residents by habitat and time. The publisher preserves encounter rates, levels, rod thresholds, the Old Rod, and the locations of patches and fishing banks. It checks native collision from each listed entrance, skips warps, and requires both grass and a casting bank on each edited fishing map.

[Trainer parties](battles.json) use the existing trainer IDs. A party change leaves the number of opponents, trainer class, payout rate and defeat flag intact. A higher level can increase prize money. The pack builder checks move legality, active species and minimum evolution levels.

Use a completed Returning Current pack as `CRYSTAL_CURRENT_TARGET` for the ignored checks. The field checks cover every possible rod roll in each period. Separate casts at Mille Lacs and on Routes 17 and 18 check which bites Dot records, including how the count changes when the water rises.

The battle checks rebuild the parties, test scaled forms up to level 100 and exercise five bosses independently. Each boss fixture starts fresh with one of three existing starter histories. The fixture cannot measure travel time, supply use between fights or overall campaign difficulty.

```sh
cargo test --locked -p crystal-assets --lib northstar_current:: -- --include-ignored --test-threads=1
cargo test --locked -p crystal-assets --lib current_boss_trials -- --ignored --nocapture
```
