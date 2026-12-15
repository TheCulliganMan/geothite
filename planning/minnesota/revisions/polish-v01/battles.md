# Battles and fishing

## Route 1 and the Twin Cities

Brook introduces Nibbin. On the bluff, Pat's level 4 Tesslarv can use String
Shot to slow your partner. Its Rock type resists Normal attacks. Switching
clears a Speed drop. Beating any two of the three practice trainers still
counts toward Josie's assignment.

In Rochester, Tavel leads with Curdlet and follows with Bristub. Both can
raise Defense with Defense Curl. A special attack like Ember gets around
that boost. Varel still leads with Nibbin and finishes with Crookit.

The 18 Minneapolis riders have pairs at levels 16–22. Each partner earns
its usual share of EXP up to the opponent's level. Each level above that
halves the award, up to four times. Bonuses apply afterward. A fresh catch
can keep earning its full share while the lead's gains slow down.

As a reward check, start two Slipperina at the level 18 threshold. Give
one every knockout and keep the other healthy in reserve. Taking all 18
teams in trainer ID order without bonuses brings the lead to 22 and the
reserve to 21. This calculation excludes other battles. Avrin's ace is 22.

At Union Depot, Reed leads with Wrigglet. Rain Dance strengthens Water Gun
and weakens Fire moves. Watch for Giga Drain if you bring a Water type.
Vanechick can force a switch with Roar. Reed saves Crookit for last.

## Mississippi

The usual common swimmer still occupies 60% of each Surf table. The local
30% slot follows the clock. A separate 10% slot stays the same all day.

| Reach | Morning | Day | Night | 10% at any hour |
| --- | --- | --- | --- | --- |
| Winona mouth and lower woods | Mudnip | Rondive | Mayquip | Hatchrush |
| Confluence | Pikeling | Jiglet | Tugget | Trollure |
| Upstream woods | Hissip | Keypout | Leechimp | Leechurge |

Talk to each bank fisher after winning for a local tip. The Old Rod keeps
its familiar catches. The upgraded rods have these local slots.

| Reach | Good Rod | Super Rod | Super Rod by day | Super Rod at night |
| --- | --- | --- | --- | --- |
| Winona mouth and lower woods | Mudnip | Hatchrush | Rakehorn | Yodeloon |
| Confluence | Jiglet | Pikeman | Crappeller | Trollure |
| Upstream woods | Keypout | Torrout | Crosspout | Latchusk |

## Defending the title

After the Hall of Fame, the registrar announces the higher level range
before you sign in. The [five new teams](battles.json) bring 22 different
species, each with a held item. First challengers keep the original teams.

| Opponent | Levels | Watch for |
| --- | --- | --- |
| Fern | 56–58 | Hatchrush can pass Agility to a slower teammate. |
| Flint | 57–59 | Fortigard can set Sandstorm and Reflect before Talursa starts Rollout. |
| Veil | 58–60 | Gloamowl knows Hypnosis and Dream Eater. Reverloon pairs Sing with Nightmare. |
| Halden | 59–61 | Cascavolt can set rain for Thunder and the team's Water attacks. |
| Casey | 60–63 | Polarisma can set Light Screen. Pyropine can use SolarBeam without charging in sunshine. The only Musketunge in the rematch faces you here. |

With `CRYSTAL_POLISH_TARGET` set to the new pack, run
`cargo test --locked -p crystal-assets --lib --features pack-authoring northstar_polish::battles:: -- --include-ignored`
to check the teams, rewards, fishing rolls and rematch choices in isolation.
