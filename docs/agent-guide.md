# Reviewing Northstar with the Guide

Start with [discovery](https://geothite.ryanculligan.com/llms.txt) and the
[v1 index](https://geothite.ryanculligan.com/guide/v1/index.json). Both belong
to the [same Guide](https://geothite.ryanculligan.com/#maps). Static GETs need
no login, player state, canvas scraping or MCP server. They contain spoilers.
The browser keeps the normal team and late-game controls.

For layout questions, open the [World overview](https://geothite.ryanculligan.com/#maps)
or [frame Ely and the North Shore](https://geothite.ryanculligan.com/#maps?map=atlas&region=north-shore).
The index points to `capture.atlas`. Its panel coordinates and sizes count
walking tiles. A joined seam aligns two map edges at their real crossing.
Compare individual sections on staggered routes and follow door links into
interiors. The [All maps grid](https://geothite.ryanculligan.com/#maps?map=all)
groups maps by size. Its gallery rectangles describe image pixels only.

## Read a small slice

Use one origin throughout. In a release preview substitute the staging origin.
Reject a changed `release` object or API version between reads. A guide link
opens a browser view. A URL beginning `/guide/v1/` retrieves JSON. The linked
`schema` is JSON Schema 2020-12 with field notes and examples. Each JSON
response is at most 64 KiB. Fetch the listed pages once, or follow the first
page's `next` until null. IDs survive changes to pagination.

```sh
base=https://geothite.ryanculligan.com
curl -fsS "$base/llms.txt"
curl -fsS "$base/guide/v1/index.json" | jq '{release, scope, chapters, coverage}'
curl -fsS "$base/guide/v1/maps/route-1.json" | jq '{practice, walking, renders}'
curl -fsS "$base/guide/v1/trainers/MN_R02_T03.json" | jq '.record | {local,sight,teams,field,room,guide}'
```

The following Python query finds a reward, its speaker and the checks around
it. The quest index groups actual item and flag uses. A key can span pages.
Use the same range selection with `search`, `term` and `rooms` for a lowercase
unaccented word or compact alias. Intersect room IDs for multiple words.

```python
import json
from urllib.request import urlopen

base = "https://geothite.ryanculligan.com"
def read(path):
    assert path.startswith("/guide/v1/")
    with urlopen(base + path, timeout=15) as response:
        return json.load(response)

root = read("/guide/v1/index.json")
def get(path):
    result = read(path)
    assert result["api"] == 1 and result["release"] == root["release"]
    return result

def rows(pages, key=None):
    for page in pages:
        if key is None or page["first"] <= key <= page["last"]:
            yield from get(page["url"])["items"]

key = "item-CANOE"
for use in rows(get(root["quests"])["pages"], key):
    if use["key"] != key or use["action"] != "reward":
        continue
    room = get("/guide/v1/rooms/" + use["room"] + ".json")
    parts = room["parts"]
    event = next(e for e in rows(parts["events"]) if e["label"] == use["script"])
    for actor in rows(parts["npcs"]):
        if actor["id"] in event["context"]:
            print(actor["name"], actor["x"], actor["y"], base + actor["guide"])
    for step in event["steps"]:
        print(step["at"], step["kind"], step.get("flag"), step.get("target"), step.get("text"))
for door in rows(get("/guide/v1/rooms/MnStPaul.json")["parts"]["exits"]):
    if door.get("toMap") == "fairgrounds":
        print(door["id"], door["x"], door["y"], door["toX"], door["toY"], door["access"])
```

Use this JS query in Node with top-level await. It compares two approaches
to Amy and prints the next review candidates in chapter order.

```js
const base = 'https://geothite.ryanculligan.com'
let identity
async function get(url) {
  const res = await fetch(base + url)
  if (!res.ok) throw Error(url)
  const data = await res.json()
  identity ??= JSON.stringify(data.release)
  if (data.api !== 1 || JSON.stringify(data.release) !== identity) throw Error('Mixed releases')
  return data
}
const start = await get('/guide/v1/index.json')
const route = await get(start.routes.find(r => r.number === 2).url)
for (const page of route.walking.paths) {
  for (const pair of (await get(page.url)).items) {
    if (pair.from === 'rochester' && pair.to === 'mankato') {
      console.log(pair.shortest, pair.individual.MN_R02_T03)
    }
  }
}
console.table((await get(start.review)).progression.filter(p => p.deltaMax >= 5))
```

## How to read the evidence

1. Follow `chapters` for badge phases, revisits and optional areas. Choose a
   `location`, then follow its `rooms`. One image can join several rooms.
   `nearby` gives outdoor context. For every door and seam use the room's
   `entries` and `exits`. A resolved destination establishes geography.
   Access depends on flags, callbacks and movement. A dynamic edge has
   `toRoom: null`. Its declared fallback is unsafe for routing.
2. Follow `parts.npcs`, `triggers` and `events`. The event list starts at
   actors and triggers in authored order, follows branches and callbacks,
   then retains unlinked scripts. Use `context` to join all possible speakers
   and `at` for the script step. `dialogue` includes full indexed lines,
   callers and unused labels. On a crossing, `shortest.encounters` gives
   actual tile order for that model. No single order covers all story choices.
   Compare guard reads, effects, failure branches and repeat visits. The nearest
   indexed predicate is inferred. An unknown result stays unknown. Native
   Journal, radio and keepsake screens sit outside the map script index.
3. Use `grid.rows[y]` at offset `4*x` in local tiles. The first two hex digits
   index the decimal collision legend. The next two form a mask with 16 for
   standing, and 1, 2, 4, 8 for ordinary outgoing steps north, east, south,
   west. Add `origin` for view coordinates. East and south increase from zero.
   Native renders use 16 pixels per tile. Check `capture` for layers, time and
   weather policy. Overlay `renders.day.actors.url` on `renders.day.url`
   at identical dimensions. Night uses its own layer. Each NPC's
   `appearance` records the visible pose or a reason for exclusion.
   [Sprite and trainer motion data](guide-actors.md) explains the atlas
   coordinates, hidden actor previews and battle timing. Compare at 100%
   with pins off, then locate the post and inspect a player-scale frame if
   making a claim about sprite occlusion.
4. The shortest walks group all lanes from one neighbor to another. Expand
   `turns` along straight lines. `bypass` excludes every initial sight tile,
   `"shortest"` reuses the shortest walk and `individual[id]` avoids that
   particular trainer. A null path means no witness in this model. It fixes
   all object footprints and omits movement, story changes, ledge jumps,
   traversal abilities and travel through third maps. Check reverse direction,
   side entrances and triggered scenes. A sightline alone proves no story gate.
5. For a first-visit comparison open `review.json` and follow `crossings`.
   Choose the direction and entrance before reading the map's walking pages.
   `minimum` minimizes distinct trainer defeat flags, then movement inputs.
   It uses visible object footprints, single-ready party eligibility and
   `grid.jumps` from the native ledge check. An occupied landing blocks a
   jump. The tile jumped over never starts a battle. For eligible doubles
   compare `withPartner`. A witness names one possible set of fights.
   `unavoidableSight` lists the trainers whose sight areas cannot individually
   be avoided in that scenario. The minimum may exceed that list's length.
   A null witness is unresolved. An entrance assumes the player reached it.
   Do not sum alternative crossings, returns, optional destinations or field
   rematches into a required battle count. The two practice wins can occur
   during the Route 1 crossing and should not be counted twice.
6. `level` covers first field teams and the chapter's gym or League objective.
   `inventory` includes conditional actors. Check `firstVisit.excluded`,
   trainer visibility evidence and `league` for the actual script and phase.
   League progression assumes an active run at the indicated room index.
   `review.repeatedRooms` groups candidates by shared non-service NPC text,
   roles and coordinates, and by a matching floor plan. The layout score
   compares directed movement masks with the same dimensions and door
   locations. Standard clinic staff are excluded from the speaker comparison.
7. Read `teams[].authored` separately from the runtime `members` with level 1
   and 100 Kindlit probes. Separate first teams, starter variants, leader
   rematches and `field` invitation tiers. Encounter tables describe slots,
   zones and swarms. They exclude fishing, random rolls and private state.

## Example critique from the staged Guide

These observations use map source `d6336929919ec75421249b57d9a3619acc55d868`
and Headwaters `2026122007`, hosted SHA-256
`600859633945d5a621d46ada30f6f5d1e75d579b1c8defb020d0b838ba0882d0`.
Recheck the linked IDs when the release changes.

**High priority for a design review — practice choice on Route 1.**
[Lena on the bluff](https://geothite.ryanculligan.com/#maps?map=route-1&guide=audit&audit=MnR01C00R00%3Ascript%3AMN_FRIEND_BLUFF)
checks wins at steps 3, 5 and 7. With the bluff victory unset, four of eight
combinations reach `MnJosieFarmReady`. Any two of Brook, Josie and Pat work.
`MnRochesterGymLeader` checks `EVENT_MN_JOSIE_BLUFF_WON` at step 5.
The 67-step Winona–Rochester walk meets the photo trigger at step 3, Brook
at 25 and Josie at 38. Neither individual bypass was found in this snapshot.
A player following the road may miss the choice the dialogue promises.
Inspect the bluff approaches before changing requirements. Point out Pat
before the first sightline. At 100% [Josie's red kite](https://geothite.ryanculligan.com/#maps?map=route-1&guide=audit&audit=MnR01C00R00%3Atext%3AMN_R01_T02AfterVisit0Text)
is difficult to identify around (27,25). Place a visible kite by the fork
or name the landmark the player can already see.

**Confirmed stale test — Amy on Route 2.**
[Her card](https://geothite.ryanculligan.com/#maps?map=route-2&guide=trainers&trainer=MN_R02_T03)
and loaded `MnR02C00R00:object:3` agree on (43,24) facing down. The previous
fixture aimed at (47,37). At (43,25) the runtime sight check identifies Amy.
With `EVENT_MN_R02_TRAINER_03` set in an isolated fixture and the second
gym flag unset, facing up and pressing A showed [the return line](https://geothite.ryanculligan.com/#maps?map=route-2&guide=audit&audit=MnR02C00R00%3Atext%3AMN_R02_T03ReturnText)
from `MN_R02_T03After` step 3. Both pages matched the index. The native
player frame shows tall yellow crops directly east of the pair, a good cue
for TAPDUCK hiding in corn. Keep that line. Resolve the test by actor ID.
The 76-step Rochester–Mankato walk crosses Amy at step 28. The 80-step
alternative passes south on row 28 and still crosses `MN_R02_T02`.

**Medium priority — repetitive directions on Route 4.**
The first three numbered `Seen` labels in `MnR04C00R00` all reference the
bridge. [Lin](https://geothite.ryanculligan.com/#maps?map=route-4&guide=trainers&trainer=MN_R04_T03)
sees the 55-step eastbound walk at (14,19). A 58-step bypass starts **one
lane north**, turns up at (2,18) and follows row 17 to (25,17). At 100%
the flower beds and fenced spoon sculpture give the other speakers distinct
material. Keep the race, give one photographer a sculpture detail and have
a west-side NPC hint at the north lane before the decision.

**Low priority — gatehouse legibility on Route 19.**
[Detroit Gate](https://geothite.ryanculligan.com/#maps?map=room-mnr19detroitgate)
appears in the empty-room queue. The 84-step Lake Itasca approach ends at
(25,56). Six warps in `MnR19DetroitGate` serve two destinations and no
NPC speaks. Twin blue doorways make an efficient connector. Check destination
signs before adding a resident or treating it as unused.

### Other questions worth asking

- **How do I reach Devil’s Kettle?** Walk north from Grand Marais to Cedar
  Approach, then west through the [Shore Gate](https://geothite.ryanculligan.com/#maps?map=room-mngrandmaraisshoregate).
  Climb either lane of the [stone steps](https://geothite.ryanculligan.com/#maps?map=marais-cedar-approach&x=12.5&y=6.5&z=2)
  to (12,4) or (13,4). Both reach (30,32) at [Devil’s Kettle](https://geothite.ryanculligan.com/#maps?map=devils-kettle&x=30.5&y=32.5&z=2).
  Return west across (28,32) or (28,33) to (12,5) on Cedar Approach. The
  two trail scripts appear as `walk` exits. The trail is open even before
  the encounter becomes available. Continue west for Route 12 or east
  through the gate to head back to town.

- **How do I reach Lake Itasca?** From [Route 14](https://geothite.ryanculligan.com/#maps?map=route-14&x=4.5&y=42.5&z=2),
  walk west at (4,42) or (4,43) into the [Itasca Gatehouse](https://geothite.ryanculligan.com/#maps?map=room-mnitascagatehouse).
  Both rows cross the room. Enter at x9 on row 4 or 5 and leave at x0 to
  reach [Lake Itasca](https://geothite.ryanculligan.com/#maps?map=lake-itasca) at
  (42,24) or (42,25). Continue west across the footbridge for Route 19.
  To return, walk east at (43,24) or (43,25), cross the gatehouse from x0
  to x9 and arrive at (5,42) or (5,43) on Route 14. The room's floor
  anchors at x1 and x8 are indexed destinations for scripts. Use the
  player landings in `parts.exits` and follow each map's `walking.paths`.

- **Where is the canoe?** St. Paul door 66 at (11,63) lands at (3,10).
  The [owner](https://geothite.ryanculligan.com/#maps?map=room-mnstpaulanglerhouse&guide=audit&audit=MnStPaulAnglerHouse%3Ascript%3AMnCanoeShopOwner)
  stands at (5,3). Steps 1–2 check possession, 3–4 check `ENGINE_FOGBADGE`,
  8 grants one canoe, 9 handles failure and 10 explains launching. The
  indexed reward uses inventory for repeat dialogue. No separate reward
  flag is evident. Compare the previous room's instructions with this door.
- **Where is the Fair?** From [Route 5](https://geothite.ryanculligan.com/#maps?map=route-5)
  walk south to Minneapolis and take Route 4 east to St. Paul. Walk north on
  Snelling to [Gate 5](https://geothite.ryanculligan.com/#maps?map=st-paul&x=28.5&y=1.5&z=2).
  Doors 80 and 82 at (28,1) and (29,1) reach (92,69) and (93,69) in the
  [Fairgrounds](https://geothite.ryanculligan.com/#maps?map=fairgrounds&x=92.5&y=69.5&z=2).
  Walk south from either landing to (92,70) or (93,70) to return to
  (28,2) or (29,2) in St. Paul. Check the story flags for current admission.
- **Where does the Minneapolis elevator stop?** Check `dynamicExits` before
  giving directions to a specific floor.
- **Who speaks too early?** Search a name, intersect with the earliest
  chapter, then trace the caller's incoming branches to the introduction
  flag. Require a reachable branch before reporting a spoiler. Follow each
  reward backwards to the last NPC who names its destination.
- **Which rooms feel interchangeable?** Compare `review.repeatedLines`
  (whitespace normalized, at least 30 characters) with `repeatedRoles`
  (sprite, movement and kind). Exclude standard services. Group `watch` by
  chapter and inspect the purpose of each empty room. For a dead end inspect
  `walking.deadEnds`, the actual masks, exits, triggers and return direction.
- **Is the progression weak or too steep?** Compare consecutive chapter
  bands, path encounter order, team size, type variety and double battles.
  The Route 3–4 peak rises from 12 to 19. Check badge timing, optional fights
  and scaling before calling that an unavoidable spike. Repeated low peaks
  with the same teams merit the same scrutiny.

Copy `review.template` per finding. Rank confirmed blocks above misleading
directions, then repetition or polish. Record the release, map, room, NPC,
trainer, script, step, coordinates, branch state, links and an alternative
explanation. Give a concrete change and a check that could disprove it.

## Release integration

Use the [native export](overworld-explorer.md) for the release commit and
hosted pack. The private `NORTHSTAR_MAP_DIR/review-input.json` binds the
geometry and party catalog to the manifest, world audit and trainer hashes.
Production staging writes the public JSON and discovery file. Release
verification rederives the authorized paths and bytes from those inputs.
Retain the private directory for both steps. Publish only the staged site.

During a coordinated deployment set `NORTHSTAR_AGENT_SITE` to the staged
web root, `NORTHSTAR_MAP_DIR` to the private export and `NORTHSTAR_MAP_SOURCE`
to the release commit. Run `node --test tools/agent-guide.test.mjs` for
source parity and walk checks. The standard browser release check follows
the Guide and cross-checks Brook's revealed team. The isolated native
`talk_receipts::revised_talk_in_current_pack` fixture uses `CRYSTAL_INTERIOR_PACK`.
The existing `continue_keeps_road_progress_at_the_new_post` regression
covers stale Route 1 posts with both victory states. Keep these fixtures
separate from player saves.

## World atlas

Open `/#maps?map=atlas` or choose **World** in the Guide. Read the
`capture.atlas` URL from `/guide/v1/index.json`. Its release matches the
other Guide shards. North is up and coordinates count walking tiles.
The two preview sheets use two pixels per tile. The local map PNGs use
the native scale in the manifest. Sheet slots are pixel rectangles
`[left, top, width, height]` and panel positions are in atlas tiles.

A joined seam preserves the runtime crossing displacement. To inspect
an individual lane, use the source room grid and its section offset.
For an east crossing add one tile to source x, then subtract the target
tile and destination section offset. The same rule uses the direction
vector for other crossings. A region number identifies maps that could
be drawn together. Separate regions are insets. Distance across gaps
has no gameplay meaning. The links list distinguishes authored exits,
water routes, doors, intermediate gates and resolved boundary crossings.
Consult the room and grid shards for unknown exits and individual warps.

The progression filter compares reviewed branches with the badge
itinerary, resolved connections and League script checks. An optional
branch is outside that itinerary. It may contain required steps for a
side quest. A Champion check records a script that tests the flag, which
can simply change a line of dialogue. Action checks apply to the named
script only. Inspect its branches before asserting a route is blocked.
New or ambiguous areas stay in review until classified.

The existing native Guide data exporter samples the original terrain
when writing its review input. Stage that export together with the map
images. Never reuse the previous release's sheets or review input.
