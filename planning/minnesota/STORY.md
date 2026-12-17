# The Northstar Survey

Yesterday Dr Tamarack had to paddle out to a nest on the river. Today she can
walk to it. She gives a new trainer in Winona a sealed reading and a question
for Ivy in Rochester. What time did her river drop?

In [Roll Call](revisions/roll-call-v01/README.md), the answer is dawn. Ivy
heard a man on the mine phone say “Count us again” before the line went dead.
By the time the trainer reaches St. Paul, two men have the same number on the
rescue list. When one of them answers, who will know the other is missing?

The search for the missing dispatcher leads to Team ICE and to Team Lode's
plan to drain the Boundary Waters for copper and nickel. Lode has trapped
Kettlurk to power the pumps. The trainer helps the crews stop the operation
while earning eight badges on the journey to the Ely League.

This is the story profile. [Progression](PROGRESSION.md) describes the route and
quest gates; [gym profiles](GYMS.md) describe the eight courses. Build commands,
pack identities and recorded checks belong in the
[current story composition record](revisions/current-story-v01/README.md).
That record covers a particular publication. It does not certify later source
edits or an uninterrupted, ordinary-party campaign.

## Who knows what

The [Voucher edition](../../docs/game-content.md#rochester-gym-voucher)
applies `voucher_dialogue` in [story.json](story.json) to the Trails maps.
The Gym sign, guide and radio know the public Route 1 test. Josie knows
the meeting places. When the player turns up early, the Journal supplies
the next stop. Varel recognizes the paw on the back of the second print
because she made the stamp from Crookit's first muddy footprint.

At Rail Dispatch, Reed reads Jo's name on the form. At Union Depot, the
courier can compare the sketch with the pump. Mina has the date of the
flood. The ranger in Brainerd has the date the lake fell. The player brings
those accounts together.

The choice of names or numbers for the roll call and the decision to air
the rescue tape are separate. The cousin draws the version the player
describes. On the numbers path the book says 12A and 12B. On the private
tape path Hale hears the regular evening broadcast. When the tape airs,
Finn calls Reed and Ivy calls Iver.

## Beacon

When Reed asks which law Ellis broke, Voss admits there wasn't one.
Hale wants the copper. Voss wants the people on the lakeshore gone.
The guards put that threat into practice. They send Jo to wait for a
train, strip the inside handles from the vans and save the addresses
from complaints before shredding them.

Six objects in Team ICE headquarters let the player check those stories.
A phone in Cargo shows eighteen missed calls from Mom. A tag on the bars
gives the reason for holding Tess. She asked where Ellis was. Listen to
her again to hear how she learns the other prisoners' names. After the
rescue, the guard who pulled the phone cord reveals who got those names to Jo.
Examining the evidence is optional. The Journal keeps each discovery. After
the rescue, bring any of them to Jo in Minneapolis. She responds to each
new detail once. With all six, she gets the families calling one another.

At Rail Dispatch, the Lake Itasca bank and the intake rope, the player can
choose a healthy Pokémon to help without reordering the party. When several
can help, NEXT PARTNER cycles through them and SEND confirms. In the mine, Finn knocks
twice while the pump ticks steadily. Answer his knocks, ask a partner or
call down the shaft yourself. Each response describes what happened. A wrong
guess identifies the pump and lets the player try again. The rescue still
works with an exhausted team. The officer remembers the reading and the
crew can thank both helpers at the intake. In the Hall of Fame, the
recorder reads every earned note in order. Ellis writes from home,
Bemidji explains the two waterlines, Finn signs with two dots for his
two taps and Iver draws a boot. Each rescue remembers the helper's name at
the time, even after it evolves or leaves the party. An older save with only
the rescue flag still gets the note without guessing which Pokémon helped.

Have the person giving a task explain where to go and what to do there.
Name the menu choice or button when it matters. Sera tells you to listen
for two knocks and knock twice back. The clerk can repeat that instruction.
Keep essential clues in the text even when a sound plays. At Leech
Lake, for example, the island repeats both the bird's call and its cough.
The player can work out the answer without hearing the cry.

In Bemidji, players compare the date and the shape of the ink blot before
the officer explains the forgery. The Mankato notebook and ASK OFFICER
remain available. The Grand Rapids technician can help read Finn's meter.
Players can also read the sun positions themselves. A missed reading
leads to a clue and another look.

In [story.json](story.json), `beacon_dialogue` covers conversations,
choices and signs. `beacon_ice_evidence` supplies the six inspections
in Team ICE headquarters. `polish_world_dialogue` supplies Jo's responses,
the Cut instructions and the alternative gym tests. `beacon_places` covers the new room displays
and returning wildlife. `beacon_trails` covers field skills and rewards.
`beacon_fair` covers the stamp challenges and
ring toss. `grandstand_dialogue` supplies The Last Note, including the
printed taps, the balloon cue and the crowd's response to the ending.
See the [paired build](../../docs/game-content.md#northstar-beacon).

## Returning Current

In Rochester, Ivy has Ellis and the mine crew on the line. Shout Iver's name,
whistle twice or let Ivy take over. All three get him out. His response on
the intake steps remembers what you did. After the line goes dead, Ivy sends
you to Jo's house just south of Rail Dispatch in Minneapolis.

At Union Depot, Mina sends the corrected roll call to the mine. In St. Cloud,
stand beside Sera when Reed blocks her way. She walks to the station window
and warns Nell about the jammed lift. You both hear Nell agree to use the
ladder. Later, the two taps she listens for lead you to Finn.

Finn gives you his meter before he goes back for the crew. The Grand Rapids
technician reads the pump times and tells you Ivy has gone north. In Duluth
the engineer matches both times to the falling lake. Ivy comes through on
the workshop radio from the intake. She and the miners need a boat.

Gale runs the Grand Marais field station. She has a spare part for the
lighthouse keeper if you choose to help the skipper through the fog.
At the Boundary Waters shelter, the assistant gets the radio as soon as
you beat Hale. The skipper explains why the boat can't land. The assistant
opens the lower-right hatch to the crew. At the intake, Finn repeats the
next step if you check a control you already used.

The Pokégear is optional throughout. It previews the caller and topic.
Press B to leave a call for later. The people involved give directions
in person, including on a return visit.

The current sections of [story.json](story.json) supply the authored pages
for these conversations. The [build guide](../../docs/game-content.md#northstar-returning-current)
covers the paired archives. The following release records refer to their
individual parents and outputs.

## Lifeline

Ivy hands you the phone in Rochester. A miner has been left behind because
someone else answered to his number. Use the loudspeaker to call his name,
relay his whistle to the crew, or let Ivy take the call. If the crew gets
the wrong message, they reply and you can try again.

Ellis remembers how you helped when you free him at Rail Dispatch.
At the intake, the miner can tell you what's caught his foot or signal
when to pull the rope. Ivy reminds you what the whistles mean. If she
handled the phone, or you delivered the chart in an earlier edition,
you can hear him directly. Mina still decides how to count the crew with
you in St. Paul.

The `lifeline` section of [story.json](story.json) contains the pages
and menu labels. Build both editions from Curtain using fresh output paths.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --lifeline content-packs/minnesota-curtain-v01.crystalpack \
  content-packs/minnesota-curtain-v01.hosted.crystalpack \
  content-packs/minnesota-lifeline-v01.crystalpack \
  content-packs/minnesota-lifeline-v01.hosted.crystalpack
CRYSTAL_LIFELINE_PACK=content-packs/minnesota-lifeline-v01.crystalpack \
  cargo test --locked -p crystal-runtime --test lifeline -- --ignored --test-threads=1
```

## Voices

Give each request to someone who can explain the problem. Name the person
to meet, where to find them and what to do. A player who talks to the person
first should understand the exchange. Put optional history on signs and in
books. If an action matters, say so before the player leaves.

* In Winona the porter offers an Ice Heal on the first conversation. The
  mason remembers the icy steps. The mail log gives another account of the
  fall. The five red boxes tell Elsie's stories before they ask a question.
* Ellis hands over his sketch during the rescue. If he already went home
  without giving it to the player, talk to him at Jo's in Minneapolis.
  Take it to the courier beside Mina in St. Paul.
* Either person at Lake Itasca can supply the readings. The original gauge
  works too. Bring them to the field officer in Bemidji.
* In Moorhead, beating Lyle, June and Finch on Route 16 earns the Nugget.
  Talk to the helper between the Center and Mart to collect it. The clinic
  volunteer gives out a Full Heal. The flood marker is local history.

The `voices` section in [story.json](story.json) applies to the verified
Field Notes pair. It contains the revised speeches, vendor greetings,
postcard stories and trainer display names. Script changes live in
[northstar_voices.rs](../../crates/crystal-assets/src/northstar_voices.rs)
and its regional modules. Use fresh ignored output names.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --voices content-packs/minnesota-field-notes-v01.crystalpack \
  content-packs/minnesota-field-notes-v01.hosted.crystalpack \
  content-packs/minnesota-voices-v01.crystalpack \
  content-packs/minnesota-voices-v01.hosted.crystalpack
```

Use a client with the Voices save policy. To check a pair, set
`CRYSTAL_VOICES_PARENT` to Field Notes and `CRYSTAL_VOICES_PACK` to Voices
in the same edition. For the isolated controller tests set
`CRYSTAL_INTERIOR_PACK` and `CRYSTAL_ECHOES_PACK` to Voices.

```sh
cargo test --locked -p crystal-assets --lib -- --include-ignored --test-threads=1 northstar_voices::
cargo test --locked -p crystal-bevy --lib --features desktop-app,location-tester -- \
  --ignored --test-threads=1 voices_porter voices_winona_station voices_moorhead \
  last_post_every_box_accepts last_post_final_box_holds
```

## Field Notes

Mom heard the call from the station. The falling river has left nests on dry
ground. Tamarack stays to look after the chicks and asks the trainer to take
her chart west on Route 1. Ivy can compare it with the clinic's readings in
Rochester. If both rivers fell at dawn, other towns need to check their nests.
Keep that question in the journal through Reed's interruption. Josie's field
test has its own page. It becomes the lead assignment after the delivery if
the trainer still needs to finish it.

For each request, introduce the person who needs help, show the problem,
then give the player an action and a destination. On a return visit, use what
the player has already done. A reminder should recover the reason for a job.
A completed job should change what someone says or does.

The Field Notes builder starts from the matching [First Light pair](../../docs/minnesota-score.md#rebuilding-first-light).
It applies the [Encounters conversations](revisions/dialogue-encounters-v01/dialogue.json),
then `return_scenes` and `return_conversations` in [story.json](story.json).
The lighthouse request precedes the item receipt. The last layer,
`field_notes_dialogue`, supplies the revised handoffs and reminders. The
[phone conversations](revisions/keepsakes-v01/calls.json), journal and
Tamarack's portrait ship with the client. Rebuild it alongside the packs.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --field-notes content-packs/minnesota-first-light-v01.crystalpack \
  content-packs/minnesota-first-light-v01.hosted.crystalpack \
  content-packs/minnesota-field-notes-v01.crystalpack \
  content-packs/minnesota-field-notes-v01.hosted.crystalpack
```

Use unused, ignored output paths. The builder checks both parents and reads
both outputs back. Select the standard output with the desktop client's
`--pack` option. When the new slot is empty, the client can copy a compatible
checkpoint from First Light or an earlier supported edition. The original
slot stays intact.

For a focused check, set `RUST_MIN_STACK=67108864` and point
`CRYSTAL_WINONA_TEST_PACK` and `CRYSTAL_KEEPSAKES_PACK` at the new archive.
These fixtures start directly at the interaction under test.

```sh
cargo test --locked -p crystal-bevy --lib --features desktop-app,location-tester -- \
  --include-ignored --test-threads=1 field_notes_keeps_the_reason \
  ivys_delivery_and_josies tamarack_welcome_station_and_field_match_the_color_cast \
  keepsakes_all_call_branches_and_album_entries_fit keepsakes_real_home_dialogue_owns_art_only_while_open
```

For save checks, set `CRYSTAL_FIELD_NOTES_PACK` to that same archive,
`CRYSTAL_FIELD_NOTES_PARENT` to First Light and `CRYSTAL_ICE_OUT_PARENT`
to Mothlight Wilds. Use matching editions for all three. Run
`cargo test --locked -p crystal-runtime --test harbor_saves -- --ignored --test-threads=1 field_notes_`.
Both fixtures create temporary slots and compare the original bytes after
copying the open assignment.

## Sources and writing conventions

Read the sources in the order used by the Rust composition:

- [story.json](story.json) supplies the base quest and badge contracts. Its
  `dialogue_overhaul.texts` section holds the earlier dialogue. The story-flow
  release applies `story_flow_revision.dialogue` last.
- [story-events-v2.json](story-events-v2.json) supplies the acted opening,
  optional egg and character requests. [story-arc-v3.json](story-arc-v3.json)
  adds Reed's recurring scenes and the witnessed intake release.
- [story-pokemon.json](story-pokemon.json) binds regional appearances to
  [the roster](pokemon/roster.json), excluding
  [retired families](pokemon/roster-curation.json). Legacy species in base
  records are import inputs, not approved Minnesota teams.
- [world.json](world.json) supplies regional connections and revision pointers.
  The story builder in
  [northstar_current_story.rs](../../crates/crystal-assets/src/northstar_current_story.rs)
  applies the chapter overlays, regional binding, League dialogue and final
  dialogue revision. A Markdown profile cannot override those contracts.

Use ordinary, direct speech. Give each person a reason to speak, a concrete
request and a response to what the player did. Keep directions short enough to
remember. Minnesota identity comes from the river towns, prairie, lake country,
working communities and people helping one another. Avoid forced accents,
catchphrases, invented local customs and biographies unsupported by the source.

Use **St. Paul**, **St. Cloud**, **Dr Tamarack** and **Pokémon** in prose. Preserve
native uppercase text and exact map, trainer, species and event identifiers when
quoting data. Use the supplied character names without respelling them. Halden
is the fourth League trainer; unrelated trainers must not become Reed.

Write a planned scene as a plan, an implemented scene as source behavior, and a
test result as a recorded result tied to its pack. Do not turn a screenshot,
structural audit, boosted party or chapter fixture into a claim of a completed
campaign. Keep historical commands and saves attached to their original version.

### Dialogue edition

The dialogue edition uses the two existing Keepsakes archives. The
[page selection](../../crates/crystal-assets/src/northstar_dialogue_pages.rs)
applies later versions of a conversation in order, including the
[Echoes scenes](revisions/echoes-v01/story.json) and
[Keepsakes choices](revisions/keepsakes-v01/story.json). When changing a
station conversation, keep the answer to its [Last Post card](revisions/echoes-v01/last-post.json)
readable in the hall. The graphical client compiles the [phone calls](revisions/keepsakes-v01/calls.json)
separately, so rebuild the client to pick up phone edits.

From the repository root, use fresh ignored output names. The builder checks
both parents, compares the hosted result with an independent application of
the dialogue and reads both files back.

```sh
cargo build --locked -p crystal-assets --bin pack_northstar_dialogue_revision
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-dialogue-v01.crystalpack \
  content-packs/minnesota-dialogue-v01.hosted.crystalpack
```

### Return conversations

Dialogue v2 continues from the two dialogue v1 archives. Mom remembers the
partner who went up the hill with you. Reed remembers who kept his pay slip.
When you replay the rescue tape, Iver still asks whether you made it out.
Ellis can tell you what else he heard in the room.

In [story.json](story.json), `return_scenes` revises existing passages.
`return_conversations` names a map, a talk script and the original text label.
The [builder](../../crates/crystal-assets/src/northstar_dialogue_visits.rs)
checks each speaker's `visits` in order just before that line. Put a specific
choice such as airing the tape above the broader event of deciding its fate.
If no condition applies, the speaker gives the original reply. Both answers
to an optional question return to the same scene exit. These exchanges read
existing milestones and leave the original healing, gifts and battles in place.

Use the same builder with fresh output paths.

```sh
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" --visits \
  content-packs/minnesota-dialogue-v01.crystalpack \
  content-packs/minnesota-dialogue-v01.hosted.crystalpack \
  content-packs/minnesota-dialogue-v02.crystalpack \
  content-packs/minnesota-dialogue-v02.hosted.crystalpack
```

## People and their roles

| Character | What the source establishes | Role in the journey |
| --- | --- | --- |
| Mom | Packs lunch, asks to meet the new partner and welcomes the player home | Gives departure and return a personal reason; home offers rest |
| Dr Tamarack | Studies river Pokémon, works with Ivy and tends the egg Reed brings in | Entrusts the original readings to the player; offers the optional Loobit egg |
| Ivy | Keeps the original readings safe and looks for the missing crew | Sends the player to Jo, later joins the intake crew and helps confirm their safety |
| Ellis | Survey dispatcher whose equipment was diverted; imprisoned after asking questions | Needs a physical rescue, returns home and directs the player toward Mina |
| Jo | Ellis's partner in Minneapolis | Explains where Ellis was taken and responds to his return |
| Mina | Handles Union Depot records and stops the next Lode shipment | Challenges the intimidation and asks the player to follow the equipment north |
| Nell | Waits above the mine while Finn is still below | Asks the player to stop the test; reacts when Finn gets out |
| Finn | Works with the endangered crew and recovers Ellis's meter | Leaves after shutdown, then offers the meter for repair and log recovery |
| Sera | Refuses a forced transfer at St. Cloud | The player can intervene and see her leave custody |
| Reed | Wants a strong team, paid work and authority over other people | Repeatedly chooses ICE and Lode despite seeing whom they harm |

These are fictional game characters. Do not add a hometown, family connection,
occupation or personal history merely to fill out a profile. Keep art direction
in the [cast records](npcs/cast/README.md); appearance does not establish a new
story role.

## Reed's choices

Reed's six battles occur in Winona, Rochester, the ICE relay, St. Paul, the mine
and the Boundary intake. His appearances between battles explain his movement
through the region:

1. In Winona he dismisses the delivery errand and asks whether the egg he found
   could be sold. Tamarack takes care of it.
2. In Rochester he names the ICE job in Minneapolis. He wants the recognition
   and backing he thinks the player received too easily.
3. At the Minneapolis interview he sees Ellis imprisoned, hears why and accepts
   the job anyway. In the relay he guards the holding controls.
4. After losing, he takes Lode's shipment work in St. Paul. At St. Cloud he uses
   the counterfeit badge to threaten Sera until the player intervenes.
5. At the mine he hears Finn's warning and still protects the running drill,
   hoping for promotion.
6. At the intake he admits to giving the all-clear while Finn was still on the ladder. He defends the order and guards the local drive.
   Losing the battle removes his obstruction; it does not stop the machine.

Reed remains resentful after the operation fails. His optional station return
is an aftermath scene, not a redemption or a League appointment.

### Reed dialogue edition

The [Reed script](revisions/reed-v01/dialogue.json) applies to the two Gyms
archives. It follows Crookit from the clinic bench to the platform in St. Cloud.
Reed gives his partner the minute he denies Finn. The roll call, the recording
and the station visits keep their existing choice flags. Reed still guards
the drive until the player defeats him. The player must shut it down separately.

Build from the repository root with fresh output names. The publisher checks
both parents and reads both new archives back. Use a client built from this
revision for the Gyms checkpoint import.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_reed -- \
  content-packs/minnesota-gyms-v01.crystalpack \
  content-packs/minnesota-gyms-v01.hosted.crystalpack \
  content-packs/minnesota-reed-v01.crystalpack \
  content-packs/minnesota-reed-v01.hosted.crystalpack
cargo run --locked --release -p crystal-bevy --features desktop-app \
  --bin crystal-bevy -- --pack content-packs/minnesota-reed-v01.crystalpack
```

The fixture checks below use temporary checkpoints. Run each against the
matching standard or hosted pair.

```sh
cargo test --locked -p crystal-assets --lib reed_pages_fit
for ext in "" ".hosted"
do
  export CRYSTAL_REED_PARENT="$PWD/content-packs/minnesota-gyms-v01$ext.crystalpack"
  export CRYSTAL_REED_PACK="$PWD/content-packs/minnesota-reed-v01$ext.crystalpack"
  cargo test --locked -p crystal-assets --lib reed_archive_changes -- --ignored
  cargo test --locked -p crystal-runtime --lib northstar_reed_preserves -- --ignored
done
```

## Team Lode and Team ICE

Lode exposes [Verdigrim](pokemon/sprites/mn-f145/DESIGN.md) during excavation.
In the Battles and Roll Call editions the joint splits and green water pours
out. Finn directs the player to stop the drill drive, shut the sump outlet
and open the clean bypass. The [encounter](pokemon/verdigrim-story.json) is
optional. The crew can get out without the player catching Verdigrim.

Lode's leaders want the ore beneath the lakes. They divert survey equipment,
falsify readings, continue dangerous tests and pay ICE to keep people away.
The courier demands the original records and their copies. The foreman sees
the meter spike and orders the next test. The chief admits ordering the false
surveys and paying ICE. Their decisions establish responsibility without a
comic villain speech or an invented excuse.

Team ICE uses counterfeit police authority to seize equipment, imprison people
and force transfers. Reed sees this before joining. The teams' wrongdoing is
specific to these fictional organizations; ordinary workers and Minnesota towns
are not collectively responsible. The people who help expose Lode include the
workers whose safety it disregards.

## Chapter sequence

| Chapter | What changes | Player action that matters |
| --- | --- | --- |
| Winona and Rochester | A first delivery becomes concern for a missing person | Choose Pouchid, Kindlit or Birchit; deliver the sealed originals to Ivy; meet Reed |
| Minneapolis | Jo's missing partner is found in ICE custody | Navigate the headquarters, win the guarded battles, disable holding power and separately open Ellis's cell |
| St. Paul and St. Cloud | Diverted equipment and forced transfers connect ICE to Lode | Confront the shipment guards, acknowledge Mina's request and intervene for Sera |
| Brainerd, Itasca and Bemidji | Independent records expose copied surveys | Obtain the reference and complete the officer's comparison; the Mankato notebook is supporting evidence |
| Iron Range and Grand Rapids | The supposed surveys are pump tests conducted over the crew's objections | Work the mine controls, defeat the guards, stop the drive, speak to Finn and hand the recovered meter to the depot technician |
| Duluth and the North Shore | The pump design reveals Kettlurk's intended use and the threat to the lakes | Earn Harbor, show the depot log to the harbor crew and follow their directions through Grand Marais |
| Boundary Waters | A warning becomes a coordinated rescue | Defeat Hale, follow the assistant's directions through the hatch, defeat Reed, stop the drive and watch Kettlurk and the crew move clear |
| Ely and return visits | The crews can assess the damage; the gym journey ends in the League | Complete the League and Hall of Fame; revisit allies who react to the outcome |

The optional egg, Mankato notebook, Fair, fishing, cabin visits and
Safari expedition provide reasons to explore. They cannot replace required
rescues or make paid admission a condition of finishing the story.

## Ending and persistence

The chief battle and radio link grant access to the intake. They do not restore
the survey. The intake has its own Reed battle and drive control. Kettlurk
enters the water, Ivy and Finn move clear, and the final acknowledged crew
sequence completes restoration. A catch, Pokédex entry or Safari permit is
never required. The optional Devil's Kettle encounter remains a separate branch.

Stopping the pumps prevents the planned drainage. It does not instantly repair
every habitat or erase the harm. The return dialogue lets the crews assess the
damage and the player go home.

Use persisted `EVENT_MN_*` events and production battle results. Refusal, a
loss, a full party or a full bag must leave the relevant action retryable.
Once-only rewards commit after successful delivery; completed scenes do not
repeat their rewards. Continue must restore opened doors, controls and moved
actors. Keep keyboard and MCP on `VisibleShellController`.

Kettlurk, its returning current and the drainage machinery are game fiction.
Itasca provides independent comparison records; it is not a pipe connecting
Minnesota's separate drainage basins. Do not present the story as an explanation
of real Devil's Kettle hydrology or attribute its crimes to a real company.

## Evidence and remaining work

The native 2D browser story is [published on Geothite](https://geothite.ryanculligan.com/?view=2d).
The [2026-10-29 release record](../../docs/deployment.md#northstar-native-2d-story-release-2026-10-29)
identifies the v05 pack, final server image, public online opening checks and
remaining validation. This publication preserves the regional world selector;
it does not establish a completed ordinary-party campaign.

The [current composition record](revisions/current-story-v01/README.md) reports
an earned New Game opening, local rival and grunt cases, rescue and release
checks, stdio replays and audio preservation for its named pack. The
[interior composition](interior-life/current-story-v01/README.md) records a
separate child and its own checks. These records retain their stated fixtures,
identities and limits; this prose cleanup does not rerun or extend them.

A full uninterrupted Winona-to-Hall-of-Fame run with an ordinary party and
complete difficulty acceptance remain unclaimed. Changed dialogue also needs
checks against the resulting pack; old page counts and screenshots cannot
certify newly authored pages. Earlier chapter packs and boosted playthroughs
remain historical evidence only.
