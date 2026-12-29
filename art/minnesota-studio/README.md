# Minnesota in Blender

[Browse the gallery](Gallery.html) · [Watch the animations](Motion.html) · [All 225 on one poster](Roster.png) · [Open the featured group](Minnesota.blend)

All 225 active Pokémon in the [regional Pokédex](../../planning/minnesota/pokemon/pokedex-order.json) have an animated, editable model. The tables list all 99 families in regional order. Select a name to open the Blender file. The gallery lets you switch between family portraits, sprite comparisons and four camera angles.

The gallery and films show the Blender originals. The native game applies
[a final sculpting pass](../../docs/art/animated-models.md#how-the-3d-renderer-presents-minnesota-pokémon)
to these figures and frames the two portrait views independently. The
individual Blender files retain the original poses and animation keys.

## Watching the animation

The videos use Git LFS. If your checkout contains only pointers, run `git lfs pull --include="art/minnesota-studio/**/*.mp4"` from the repository root.

[All 225 in motion](All225.mp4) shows nine species at a time in regional order. Each panel runs for six seconds. [The opening panel](All225.png) shows the three starter families. Jump to 1:06 for Zizalith or 2:24 for Mosquitan through Vergloom.

Open [Motion.html](Motion.html) in a browser with the `motion` folder beside it. Use **Front** and **Back** to switch between the native sprites during playback. The player links to the model, four views, full comparison and silent MP4. Use the species menu to jump to a character or pick another member of its family beside the player. Loop an individual move, change speed, or advance to the next species automatically.

The six-second animation runs at 24 frames per second. The individual Blender files use the same frame numbers as the viewer. The markers name each species’ movement and signature action.

| Frames | Action |
| --- | --- |
| 1–48 | Idle and expression |
| 49–80 | Travel |
| 81–124 | Windup, signature move and follow-through |
| 125–144 | Hit reaction and recovery |

Try [Voyagear’s Paddle Sweep](Motion.html#Voyagear), [Skeeterex’s Midnight Veil](Motion.html#Skeeterex) or [Scraplow’s Switchpoint](Motion.html#Scraplow). The controls below the film let you step through the grip, the cape folds and the angle of the plow.

[Turntable](Turntable.mp4) circles nine models between their front and back sprites. The camera rises over the plows so you can see the blade profiles from above. Use the [illustrated index](Turntable.png) to compare the angles or pick a starting point below.

[Zizalith](Turntable.mp4#t=0) · [Voyagear](Turntable.mp4#t=6) · [Scraplow](Turntable.mp4#t=12) · [Plowzer](Turntable.mp4#t=18) · [Driptip](Turntable.mp4#t=24) · [Sinknook](Turntable.mp4#t=30) · [Karstalker](Turntable.mp4#t=36) · [Mosquitan](Turntable.mp4#t=42) · [Skeeterex](Turntable.mp4#t=48)

## Seven scenes

[Watch the 42-second film](Scenes.mp4) or open an individual shot. The 1080p videos are silent.

| In the film | Scene | Characters | Still | Blender |
| --- | --- | --- | --- | --- |
| 0:00 | [Head of the falls](Headwaters.mp4) | Borealynx, Cyprielle and Voyagear | [Falls](Headwaters.png) | [Headwaters.blend](Headwaters.blend) |
| 0:06 | [Marsh at sunrise](Stillwater.mp4) | Wrigglet, Pupump and Mosquitan | [Water](Stillwater.png) | [Stillwater.blend](Stillwater.blend) |
| 0:12 | [Wild rice at sunset](WildRice.mp4) | Zizalith | [Shallows](WildRice.png) | [WildRice.blend](WildRice.blend) |
| 0:18 | [Below the limestone](Cavern.mp4) | Driptip, Sinknook and Karstalker | [Cave](Cavern.png) | [Cavern.blend](Cavern.blend) |
| 0:24 | [Breaking trail](Snowbreak.mp4) | Scraplow and Plowzer | [Snow](Snowbreak.png) | [Snowbreak.blend](Snowbreak.blend) |
| 0:30 | [Faceoff on the lake](Faceoff.mp4) | Pucklet, Skatuff and Goalossus | [Ice](Faceoff.png) | [Faceoff.blend](Faceoff.blend) |
| 0:36 | [Midnight over the rooftops](Nocturne.mp4) | Midgebit and Skeeterex | [Moonlight](Nocturne.png) | [Nocturne.blend](Nocturne.blend) |

Each 3,072 × 1,728 render uses the same character models as the family portraits. Each scene includes a moving perspective camera, lighting and a six-second performance. Return to frame 1 for the still composition. In **Headwaters**, watch the movement pass from Borealynx at frame 86 to Cyprielle at 99 and Voyagear at 111. To adjust an individual entrance, open the Nonlinear Animation editor and select the **Stage timing** track.

## From sprites to models

- [Zizalith](Zizalith.png) pairs the transparent [56 × 56 front](southern-rivers/Zizalith-front.png) and [48 × 48 back](southern-rivers/Zizalith-back.png) sprites with the solid wild rice hull. [Watch its leaves lift](Motion.html#Zizalith) as it braces on the root feet.
- [Zizalith’s nine 16 × 16 poses](Zizalith-steps.png) cover rest and both footfalls. The [walk cycle](Zizalith-walk.mp4) plays the four directions beside the Blender model. The [normal](southern-rivers/Zizalith-walk.png) and [shiny](southern-rivers/Zizalith-walk-shiny.png) sheets use three rows per pose in front, back and left order. The right view mirrors the left.
- [Voyagear’s grip and teeth](Voyagear.png) shows the forearm, fingers around the paddle and paired incisors. [Cave eyes](Cavern-eyes.png) shows the eye placement under the limestone shelves.
- [Scraplow’s cowcatcher](Scraplow.png) shows the narrow V and steel point from three angles. The [snowplow study](Plows.png) pairs the models with their front sprites and cropped back portraits. Select **06 · Overhead** to see the blades from above. For **05 · Battle back**, choose the camera in [Scraplow](winter/Scraplow.blend) or the **Battle back** scene in [Plowzer](winter/Plowzer.blend). That scene lifts the head above the snow shoulders using the same meshes as the charging pose.
- [Skeeterex’s cape](Skeeterex.png) compares the earlier wings with the high collar, garnet clasp and scalloped lining. The [Blender model](first-routes/Skeeterex.blend) keeps these pieces together in **03 · Opera cape**.
- [Original battle view](Comparison.png) compares Verdigrim, Barbelisk and Musketunge with their sprites and crops from the [December 27 review](../../planning/minnesota/pokemon/review-3d-20261227/README.md). The battle and studio cameras, lighting and scale differ.
- [Two passes](Second-pass.png) shows six sculpts before and after the second pass. [Cel shading](Cel-shading.png) compares the lighting styles on the same poses.
- [Hockey eyes](Hockey-eyes.png) shows the change from round openings to angled slits on Pucklet, Skatuff and Goalossus. [Battle expressions](Expressions.png) compares the lids and pupils on five other species.
- [Four angles](Angles.png) shows how the forms read from the front, at the portrait angle, in profile and from behind.

### Reading the comparisons

The sheets pair the normal 56 × 56 front and 48 × 48 back sprites with full-body renders. The thumbnails show the pair at the sprite’s native resolution. Back sprites often show only the head and shoulders. The MN numbers identify source species. The three-digit numbers follow the regional Pokédex.

The comparisons use battle tiles and colors from the local Headwaters v01 pack with the matching [portrait ink layers](../../planning/minnesota/pokemon/PORTRAIT-SHADING.md) and the [December 27 drawings](../../planning/minnesota/pokemon/native-craft-20261227/) for four revised families. The finished models and images open independently of the pack.

- [Mosquitan](pseudo/218-Wrigglet-comparison.png) and the two earlier stages use their separate battle palettes. [Four views](pseudo/218-Wrigglet-views.png) show the adult’s hooked forelimbs, four planted legs and veined wings.
- [Driptip](first-routes/028-Driptip-comparison.png) shows one eye under the limestone shelf in each battle view. [The head-on view](first-routes/028-Driptip-views.png) shows both side-set eyes.
- [Splitbeam](north-shore/201-Wickit-comparison.png) carries the four-pointed crest from its sprite above the rotating lens from the [Fresnel redesign](../../planning/minnesota/pokemon/sprites/mn-f031/fresnel-redesign-20261103-r9/front-back.imagegen.png).

## Using the models

Open a volume in Blender 4.5 LTS and choose a family from the scene selector. Press **F12** to render the painted surfaces, stepped lighting and outlines. The volumes and seven location scenes link to the individual files by relative path. Keep the folders beside them. Group sizes are illustrative.

Each species file opens independently. Press **Space** in the viewport to play the animation. Select a control or a mesh to edit its keyed motion in the Dope Sheet. The **Motion** camera leaves room for the action. In family volumes the wider camera is named **Action**. Frame 1 is the standing portrait. To change views, select **Portrait**, **Reverse**, **Profile** or **Face** in the Outliner, hover over the 3D Viewport and press **Ctrl + Numpad 0**. To use the animated character in another scene, append the collection named after the species.

For studio light, open an individual model and select a painted mesh. In the Shader Editor, select **Cel paint** and press **Tab**. Set the **1 Cel / 0 Studio** value to **0** to switch the species’ painted materials. Disable **Compositing** under **Output Properties → Post Processing** to hide the outlines. To restore the cel render, set the value to **1** and turn compositing back on.

[Featured group](Featured.png) · [Starter trio](Starters.png) · [First partner comparison](1-first-partners.png) · [Guardians](Guardians.png) · [Pike](Pike.png) · [Sturgeon](Sturgeon.png) · [Borealynx close-up](Borealynx.png)

## Volumes

| Regional numbers | Blender file | Families |
| --- | --- | --- |
| 001–009 | [Minnesota.blend](Minnesota.blend) | First partners |
| 010–043 | [Driftless.blend](Driftless.blend) | First routes |
| 044–078 | [Prairie.blend](Prairie.blend) | Fossils and prairie |
| 079–109 | [Rivers.blend](Rivers.blend) | River valley |
| 110–140 | [Towns.blend](Towns.blend) | Towns |
| 141–175 | [Lakes.blend](Lakes.blend) | Lakes and pine country |
| 176–204 | [North.blend](North.blend) | Northwoods, Iron Range and North Shore |
| 205–225 | [Winter.blend](Winter.blend) | Winter and legends |

## First partners

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 001–003 | [Pouchid](Pouchid.blend) · [Slipperina](Slipperina.blend) · [Cyprielle](Cyprielle.blend) | [Render](Orchids.png) | [Comparison](2-ladys-slipper.png) | [Views](001-Pouchid-views.png) |
| 004–006 | [Kindlit](Kindlit.blend) · [Rimepelt](Rimepelt.blend) · [Borealynx](Borealynx.blend) | [Render](Lynx.png) | [Comparison](4-lynx.png) | [Views](004-Kindlit-views.png) |
| 007–009 | [Birchit](Birchit.blend) · [Portabeau](Portabeau.blend) · [Voyagear](Voyagear.blend) | [Render](Voyageurs.png) | [Comparison](3-voyageurs.png) | [Views](007-Birchit-views.png) |

## First routes

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 010–012 | [Nibbin](first-routes/Nibbin.blend) · [Cacheek](first-routes/Cacheek.blend) · [Furrowbank](first-routes/Furrowbank.blend) | [Render](first-routes/010-Nibbin-family.png) | [Comparison](first-routes/010-Nibbin-comparison.png) | [Views](first-routes/010-Nibbin-views.png) |
| 013–015 | [Podlet](first-routes/Podlet.blend) · [Flossail](first-routes/Flossail.blend) · [Parafloss](first-routes/Parafloss.blend) | [Render](first-routes/013-Podlet-family.png) | [Comparison](first-routes/013-Podlet-comparison.png) | [Views](first-routes/013-Podlet-views.png) |
| 016–018 | [Pinit](first-routes/Pinit.blend) · [Pitchwick](first-routes/Pitchwick.blend) · [Pyropine](first-routes/Pyropine.blend) | [Render](first-routes/016-Pinit-family.png) | [Comparison](first-routes/016-Pinit-comparison.png) | [Views](first-routes/016-Pinit-views.png) |
| 019–020 | [Tesslarv](first-routes/Tesslarv.blend) · [Mothosaic](first-routes/Mothosaic.blend) | [Render](first-routes/019-Tesslarv-family.png) | [Comparison](first-routes/019-Tesslarv-comparison.png) | [Views](first-routes/019-Tesslarv-views.png) |
| 021–023 | [Rustlebee](first-routes/Rustlebee.blend) · [Patchebee](first-routes/Patchebee.blend) · [Rivetqueen](first-routes/Rivetqueen.blend) | [Render](first-routes/021-Rustlebee-family.png) | [Comparison](first-routes/021-Rustlebee-comparison.png) | [Views](first-routes/021-Rustlebee-views.png) |
| 024–025 | [Dewdant](first-routes/Dewdant.blend) · [Barricant](first-routes/Barricant.blend) | [Render](first-routes/024-Dewdant-family.png) | [Comparison](first-routes/024-Dewdant-comparison.png) | [Views](first-routes/024-Dewdant-views.png) |
| 026–027 | [Midgebit](first-routes/Midgebit.blend) · [Skeeterex](first-routes/Skeeterex.blend) | [Render](first-routes/026-Midgebit-family.png) | [Comparison](first-routes/026-Midgebit-comparison.png) | [Views](first-routes/026-Midgebit-views.png) |
| 028–030 | [Driptip](first-routes/Driptip.blend) · [Sinknook](first-routes/Sinknook.blend) · [Karstalker](first-routes/Karstalker.blend) | [Render](first-routes/028-Driptip-family.png) | [Comparison](first-routes/028-Driptip-comparison.png) | [Views](first-routes/028-Driptip-views.png) |
| 031–032 | [Hushiss](first-routes/Hushiss.blend) · [Castanake](first-routes/Castanake.blend) | [Render](first-routes/031-Hushiss-family.png) | [Comparison](first-routes/031-Hushiss-comparison.png) | [Views](first-routes/031-Hushiss-views.png) |
| 033–035 | [Hushbat](first-routes/Hushbat.blend) · [Deepulse](first-routes/Deepulse.blend) · [Noctector](first-routes/Noctector.blend) | [Render](first-routes/033-Hushbat-family.png) | [Comparison](first-routes/033-Hushbat-comparison.png) | [Views](first-routes/033-Hushbat-views.png) |
| 036 | [Tactunnel](first-routes/Tactunnel.blend) | [Render](first-routes/036-Tactunnel-family.png) | [Comparison](first-routes/036-Tactunnel-comparison.png) | [Views](first-routes/036-Tactunnel-views.png) |
| 037–038 | [Clinklaw](first-routes/Clinklaw.blend) · [Trapnack](first-routes/Trapnack.blend) | [Render](first-routes/037-Clinklaw-family.png) | [Comparison](first-routes/037-Clinklaw-comparison.png) | [Views](first-routes/037-Clinklaw-views.png) |
| 039–040 | [Chorip](first-routes/Chorip.blend) · [Choirbog](first-routes/Choirbog.blend) | [Render](first-routes/039-Chorip-family.png) | [Comparison](first-routes/039-Chorip-comparison.png) | [Views](first-routes/039-Chorip-views.png) |
| 041–043 | [Snugslug](first-routes/Snugslug.blend) · [Mantlsnail](first-routes/Mantlsnail.blend) · [Cloisterra](first-routes/Cloisterra.blend) | [Render](first-routes/041-Snugslug-family.png) | [Comparison](first-routes/041-Snugslug-comparison.png) | [Views](first-routes/041-Snugslug-views.png) |

## Fossils and prairie

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 044–045 | [Trilume](fossils/Trilume.blend) · [Panoplite](fossils/Panoplite.blend) | [Render](fossils/044-Trilume-family.png) | [Comparison](fossils/044-Trilume-comparison.png) | [Views](fossils/044-Trilume-views.png) |
| 046–047 | [Siphlet](fossils/Siphlet.blend) · [Obelurk](fossils/Obelurk.blend) | [Render](fossils/046-Siphlet-family.png) | [Comparison](fossils/046-Siphlet-comparison.png) | [Views](fossils/046-Siphlet-views.png) |
| 048–050 | [Tussnip](prairie/Tussnip.blend) · [Silksod](prairie/Silksod.blend) · [Dakotaskip](prairie/Dakotaskip.blend) | [Render](prairie/048-Tussnip-family.png) | [Comparison](prairie/048-Tussnip-comparison.png) | [Views](prairie/048-Tussnip-views.png) |
| 051–052 | [Crispip](prairie/Crispip.blend) · [Cidermaw](prairie/Cidermaw.blend) | [Render](prairie/051-Crispip-family.png) | [Comparison](prairie/051-Crispip-comparison.png) | [Views](prairie/051-Crispip-views.png) |
| 053–055 | [Pipboom](prairie/Pipboom.blend) · [Boomruff](prairie/Boomruff.blend) · [Prairondo](prairie/Prairondo.blend) | [Render](prairie/053-Pipboom-family.png) | [Comparison](prairie/053-Pipboom-comparison.png) | [Views](prairie/053-Pipboom-views.png) |
| 056–058 | [Bluestip](prairie/Bluestip.blend) · [Stembolt](prairie/Stembolt.blend) · [Prairion](prairie/Prairion.blend) | [Render](prairie/056-Bluestip-family.png) | [Comparison](prairie/056-Bluestip-comparison.png) | [Views](prairie/056-Bluestip-views.png) |
| 059–060 | [Clickit](prairie/Clickit.blend) · [Windhopper](prairie/Windhopper.blend) | [Render](prairie/059-Clickit-family.png) | [Comparison](prairie/059-Clickit-comparison.png) | [Views](prairie/059-Clickit-views.png) |
| 061–062 | [Vanechick](prairie/Vanechick.blend) · [Silohawk](prairie/Silohawk.blend) | [Render](prairie/061-Vanechick-family.png) | [Comparison](prairie/061-Vanechick-comparison.png) | [Views](prairie/061-Vanechick-views.png) |
| 063–065 | [Sodcalf](prairie/Sodcalf.blend) · [Rumblehide](prairie/Rumblehide.blend) · [Thundraze](prairie/Thundraze.blend) | [Render](prairie/063-Sodcalf-family.png) | [Comparison](prairie/063-Sodcalf-comparison.png) | [Views](prairie/063-Sodcalf-views.png) |
| 066–068 | [Zapsap](prairie/Zapsap.blend) · [Tapacitor](prairie/Tapacitor.blend) · [Beetynamo](prairie/Beetynamo.blend) | [Render](prairie/066-Zapsap-family.png) | [Comparison](prairie/066-Zapsap-comparison.png) | [Views](prairie/066-Zapsap-views.png) |
| 069–071 | [Oatlet](prairie/Oatlet.blend) · [Millimp](prairie/Millimp.blend) · [Flourgeist](prairie/Flourgeist.blend) | [Render](prairie/069-Oatlet-family.png) | [Comparison](prairie/069-Oatlet-comparison.png) | [Views](prairie/069-Oatlet-views.png) |
| 072–074 | [Knotlet](prairie/Knotlet.blend) · [Lasserp](prairie/Lasserp.blend) · [Knotitan](prairie/Knotitan.blend) | [Render](prairie/072-Knotlet-family.png) | [Comparison](prairie/072-Knotlet-comparison.png) | [Views](prairie/072-Knotlet-views.png) |
| 075 | [Pendulop](prairie/Pendulop.blend) | [Render](prairie/075-Pendulop-family.png) | [Comparison](prairie/075-Pendulop-comparison.png) | [Views](prairie/075-Pendulop-views.png) |
| 076–078 | [Settkit](prairie/Settkit.blend) · [Braclaw](prairie/Braclaw.blend) · [Riftmaul](prairie/Riftmaul.blend) | [Render](prairie/076-Settkit-family.png) | [Comparison](prairie/076-Settkit-comparison.png) | [Views](prairie/076-Settkit-views.png) |

## River valley

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 079–081 | [Tapduck](southern-rivers/Tapduck.blend) · [Dartduck](southern-rivers/Dartduck.blend) · [Greytag](southern-rivers/Greytag.blend) | [Render](southern-rivers/079-Tapduck-family.png) | [Comparison](southern-rivers/079-Tapduck-comparison.png) | [Views](southern-rivers/079-Tapduck-views.png) |
| 082–083 | [Mayquip](southern-rivers/Mayquip.blend) · [Hatchrush](southern-rivers/Hatchrush.blend) | [Render](southern-rivers/082-Mayquip-family.png) | [Comparison](southern-rivers/082-Mayquip-comparison.png) | [Views](southern-rivers/082-Mayquip-views.png) |
| 084–085 | [Mudnip](southern-rivers/Mudnip.blend) · [Bankmaw](southern-rivers/Bankmaw.blend) | [Render](southern-rivers/084-Mudnip-family.png) | [Comparison](southern-rivers/084-Mudnip-comparison.png) | [Views](southern-rivers/084-Mudnip-views.png) |
| 086–088 | [Hissip](southern-rivers/Hissip.blend) · [Crosspout](southern-rivers/Crosspout.blend) · [Contrakett](southern-rivers/Contrakett.blend) | [Render](southern-rivers/086-Hissip-family.png) | [Comparison](southern-rivers/086-Hissip-comparison.png) | [Views](southern-rivers/086-Hissip-views.png) |
| 089–090 | [Velvawn](southern-rivers/Velvawn.blend) · [Shedstag](southern-rivers/Shedstag.blend) | [Render](southern-rivers/089-Velvawn-family.png) | [Comparison](southern-rivers/089-Velvawn-comparison.png) | [Views](southern-rivers/089-Velvawn-views.png) |
| 091–092 | [Burrbud](southern-rivers/Burrbud.blend) · [Burroot](southern-rivers/Burroot.blend) | [Render](southern-rivers/091-Burrbud-family.png) | [Comparison](southern-rivers/091-Burrbud-comparison.png) | [Views](southern-rivers/091-Burrbud-views.png) |
| 093–094 | [Burrowbill](southern-rivers/Burrowbill.blend) · [Bankwing](southern-rivers/Bankwing.blend) | [Render](southern-rivers/093-Burrowbill-family.png) | [Comparison](southern-rivers/093-Burrowbill-comparison.png) | [Views](southern-rivers/093-Burrowbill-views.png) |
| 095–096 | [Bristub](southern-rivers/Bristub.blend) · [Latchquill](southern-rivers/Latchquill.blend) | [Render](southern-rivers/095-Bristub-family.png) | [Comparison](southern-rivers/095-Bristub-comparison.png) | [Views](southern-rivers/095-Bristub-views.png) |
| 097 | [Pothollow](southern-rivers/Pothollow.blend) | [Render](southern-rivers/097-Pothollow-family.png) | [Comparison](southern-rivers/097-Pothollow-comparison.png) | [Views](southern-rivers/097-Pothollow-views.png) |
| 098–100 | [Riceling](southern-rivers/Riceling.blend) · [Reedraft](southern-rivers/Reedraft.blend) · [Zizalith](southern-rivers/Zizalith.blend) | [Render](southern-rivers/098-Riceling-family.png) | [Comparison](southern-rivers/098-Riceling-comparison.png) | [Views](southern-rivers/098-Riceling-views.png) |
| 101–102 | [Rillbow](southern-rivers/Rillbow.blend) · [Torrout](southern-rivers/Torrout.blend) | [Render](southern-rivers/101-Rillbow-family.png) | [Comparison](southern-rivers/101-Rillbow-comparison.png) | [Views](southern-rivers/101-Rillbow-views.png) |
| 103–104 | [Pinglet](southern-rivers/Pinglet.blend) · [Paddarray](southern-rivers/Paddarray.blend) | [Render](southern-rivers/103-Pinglet-family.png) | [Comparison](southern-rivers/103-Pinglet-comparison.png) | [Views](southern-rivers/103-Pinglet-views.png) |
| 105–106 | [Scutlet](Scutlet.blend) · [Barbelisk](Barbelisk.blend) | [Render](southern-rivers/105-Scutlet-family.png) | [Comparison](6-lake-sturgeon.png) | [Views](southern-rivers/105-Scutlet-views.png) |
| 107 | [Rondive](southern-rivers/Rondive.blend) | [Render](southern-rivers/107-Rondive-family.png) | [Comparison](southern-rivers/107-Rondive-comparison.png) | [Views](southern-rivers/107-Rondive-views.png) |
| 108–109 | [Castorock](southern-rivers/Castorock.blend) · [Castoroar](southern-rivers/Castoroar.blend) | [Render](southern-rivers/108-Castorock-family.png) | [Comparison](southern-rivers/108-Castorock-comparison.png) | [Views](southern-rivers/108-Castorock-views.png) |

## Towns

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 110–112 | [Jotlet](towns/Jotlet.blend) · [Memofold](towns/Memofold.blend) · [Recallisk](towns/Recallisk.blend) | [Render](towns/110-Jotlet-family.png) | [Comparison](towns/110-Jotlet-comparison.png) | [Views](towns/110-Jotlet-views.png) |
| 113–115 | [Riffbit](towns/Riffbit.blend) · [Dynarill](towns/Dynarill.blend) · [Cascavolt](towns/Cascavolt.blend) | [Render](towns/113-Riffbit-family.png) | [Comparison](towns/113-Riffbit-comparison.png) | [Views](towns/113-Riffbit-views.png) |
| 116–118 | [Pipulse](towns/Pipulse.blend) · [Cadenset](towns/Cadenset.blend) · [Valorythm](towns/Valorythm.blend) | [Render](towns/116-Pipulse-family.png) | [Comparison](towns/116-Pipulse-comparison.png) | [Views](towns/116-Pipulse-views.png) |
| 119–120 | [Flapip](towns/Flapip.blend) · [Stackajack](towns/Stackajack.blend) | [Render](towns/119-Flapip-family.png) | [Comparison](towns/119-Flapip-comparison.png) | [Views](towns/119-Flapip-views.png) |
| 121–122 | [Berryboo](towns/Berryboo.blend) · [Muffiend](towns/Muffiend.blend) | [Render](towns/121-Berryboo-family.png) | [Comparison](towns/121-Berryboo-comparison.png) | [Views](towns/121-Berryboo-views.png) |
| 123–124 | [Totlit](towns/Totlit.blend) · [Casserogre](towns/Casserogre.blend) | [Render](towns/123-Totlit-family.png) | [Comparison](towns/123-Totlit-comparison.png) | [Views](towns/123-Totlit-views.png) |
| 125–126 | [Curdlet](towns/Curdlet.blend) · [Squeakurd](towns/Squeakurd.blend) | [Render](towns/125-Curdlet-family.png) | [Comparison](towns/125-Curdlet-comparison.png) | [Views](towns/125-Curdlet-views.png) |
| 127–129 | [Doughlin](towns/Doughlin.blend) · [Crumcone](towns/Crumcone.blend) · [Pailbaron](towns/Pailbaron.blend) | [Render](towns/127-Doughlin-family.png) | [Comparison](towns/127-Doughlin-comparison.png) | [Views](towns/127-Doughlin-views.png) |
| 130–132 | [Pipcorn](towns/Pipcorn.blend) · [Pufflare](towns/Pufflare.blend) · [Popummel](towns/Popummel.blend) | [Render](towns/130-Pipcorn-family.png) | [Comparison](towns/130-Pipcorn-comparison.png) | [Views](towns/130-Pipcorn-views.png) |
| 133–134 | [Chislet](towns/Chislet.blend) · [Buttermuse](towns/Buttermuse.blend) | [Render](towns/133-Chislet-family.png) | [Comparison](towns/133-Chislet-comparison.png) | [Views](towns/133-Chislet-views.png) |
| 135–136 | [Cinderfin](towns/Cinderfin.blend) · [Brinebraze](towns/Brinebraze.blend) | [Render](towns/135-Cinderfin-family.png) | [Comparison](towns/135-Cinderfin-comparison.png) | [Views](towns/135-Cinderfin-views.png) |
| 137–139 | [Pucklet](towns/Pucklet.blend) · [Skatuff](towns/Skatuff.blend) · [Goalossus](towns/Goalossus.blend) | [Render](towns/137-Pucklet-family.png) | [Comparison](towns/137-Pucklet-comparison.png) | [Views](towns/137-Pucklet-views.png) |
| 140 | [Lutebrisk](towns/Lutebrisk.blend) | [Render](towns/140-Lutebrisk-family.png) | [Comparison](towns/140-Lutebrisk-comparison.png) | [Views](towns/140-Lutebrisk-views.png) |

## Lakes and pine country

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 141–143 | [Agatot](lakes/Agatot.blend) · [Bandrake](lakes/Bandrake.blend) · [Fortigard](lakes/Fortigard.blend) | [Render](lakes/141-Agatot-family.png) | [Comparison](lakes/141-Agatot-comparison.png) | [Views](lakes/141-Agatot-views.png) |
| 144–146 | [Mitwist](lakes/Mitwist.blend) · [Mispair](lakes/Mispair.blend) · [Shawlter](lakes/Shawlter.blend) | [Render](lakes/144-Mitwist-family.png) | [Comparison](lakes/144-Mitwist-comparison.png) | [Views](lakes/144-Mitwist-views.png) |
| 147–148 | [Crookit](lakes/Crookit.blend) · [Crookveil](lakes/Crookveil.blend) | [Render](lakes/147-Crookit-family.png) | [Comparison](lakes/147-Crookit-comparison.png) | [Views](lakes/147-Crookit-views.png) |
| 149–151 | [Owletch](lakes/Owletch.blend) · [Hollowl](lakes/Hollowl.blend) · [Gloamowl](lakes/Gloamowl.blend) | [Render](lakes/149-Owletch-family.png) | [Comparison](lakes/149-Owletch-comparison.png) | [Views](lakes/149-Owletch-views.png) |
| 152–153 | [Leechimp](lakes/Leechimp.blend) · [Leechurge](lakes/Leechurge.blend) | [Render](lakes/152-Leechimp-family.png) | [Comparison](lakes/152-Leechimp-comparison.png) | [Views](lakes/152-Leechimp-views.png) |
| 154–156 | [Jiglet](lakes/Jiglet.blend) · [Trollure](lakes/Trollure.blend) · [Crappeller](lakes/Crappeller.blend) | [Render](lakes/154-Jiglet-family.png) | [Comparison](lakes/154-Jiglet-comparison.png) | [Views](lakes/154-Jiglet-views.png) |
| 157–159 | [Pikeling](Pikeling.blend) · [Pikeman](Pikeman.blend) · [Musketunge](Musketunge.blend) | [Render](lakes/157-Pikeling-family.png) | [Comparison](5-northern-pike.png) | [Views](lakes/157-Pikeling-views.png) |
| 160–161 | [Tugget](lakes/Tugget.blend) · [Lakernaut](lakes/Lakernaut.blend) | [Render](lakes/160-Tugget-family.png) | [Comparison](lakes/160-Tugget-comparison.png) | [Views](lakes/160-Tugget-views.png) |
| 162–163 | [Keypout](lakes/Keypout.blend) · [Latchusk](lakes/Latchusk.blend) | [Render](lakes/162-Keypout-family.png) | [Comparison](lakes/162-Keypout-comparison.png) | [Views](lakes/162-Keypout-views.png) |
| 164–166 | [Loobit](lakes/Loobit.blend) · [Yodeloon](lakes/Yodeloon.blend) · [Reverloon](lakes/Reverloon.blend) | [Render](lakes/164-Loobit-family.png) | [Comparison](lakes/164-Loobit-comparison.png) | [Views](lakes/164-Loobit-views.png) |
| 167–168 | [Hatchit](lakes/Hatchit.blend) · [Doublehex](lakes/Doublehex.blend) | [Render](lakes/167-Hatchit-family.png) | [Comparison](lakes/167-Hatchit-comparison.png) | [Views](lakes/167-Hatchit-views.png) |
| 169–171 | [Pasquib](lakes/Pasquib.blend) · [Thawbonnet](lakes/Thawbonnet.blend) · [Vernacape](lakes/Vernacape.blend) | [Render](lakes/169-Pasquib-family.png) | [Comparison](lakes/169-Pasquib-comparison.png) | [Views](lakes/169-Pasquib-views.png) |
| 172 | [Bitterry](lakes/Bitterry.blend) | [Render](lakes/172-Bitterry-family.png) | [Comparison](lakes/172-Bitterry-comparison.png) | [Views](lakes/172-Bitterry-views.png) |
| 173–175 | [Trailpup](lakes/Trailpup.blend) · [Pathfang](lakes/Pathfang.blend) · [Waywolf](lakes/Waywolf.blend) | [Render](lakes/173-Trailpup-family.png) | [Comparison](lakes/173-Trailpup-comparison.png) | [Views](lakes/173-Trailpup-views.png) |

## Northwoods, Iron Range and North Shore

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 176–177 | [Rekink](western-loops/Rekink.blend) · [Revertail](western-loops/Revertail.blend) | [Render](western-loops/176-Rekink-family.png) | [Comparison](western-loops/176-Rekink-comparison.png) | [Views](western-loops/176-Rekink-views.png) |
| 178 | [Kensigard](western-loops/Kensigard.blend) | [Render](western-loops/178-Kensigard-family.png) | [Comparison](western-loops/178-Kensigard-comparison.png) | [Views](western-loops/178-Kensigard-views.png) |
| 179–181 | [Emberm](northwoods/Emberm.blend) · [Smoulden](northwoods/Smoulden.blend) · [Cinderfen](northwoods/Cinderfen.blend) | [Render](northwoods/179-Emberm-family.png) | [Comparison](northwoods/179-Emberm-comparison.png) | [Views](northwoods/179-Emberm-views.png) |
| 182–184 | [Wadebud](northwoods/Wadebud.blend) · [Rakehorn](northwoods/Rakehorn.blend) · [Marshrack](northwoods/Marshrack.blend) | [Render](northwoods/182-Wadebud-family.png) | [Comparison](northwoods/182-Wadebud-comparison.png) | [Views](northwoods/182-Wadebud-views.png) |
| 185–187 | [Cindore](iron-range/Cindore.blend) · [Pelletor](iron-range/Pelletor.blend) · [Mesablast](iron-range/Mesablast.blend) | [Render](iron-range/185-Cindore-family.png) | [Comparison](iron-range/185-Cindore-comparison.png) | [Views](iron-range/185-Cindore-views.png) |
| 188–189 | [Cartick](iron-range/Cartick.blend) · [Haulgeist](iron-range/Haulgeist.blend) | [Render](iron-range/188-Cartick-family.png) | [Comparison](iron-range/188-Cartick-comparison.png) | [Views](iron-range/188-Cartick-views.png) |
| 190 | [Canalarm](iron-range/Canalarm.blend) | [Render](iron-range/190-Canalarm-family.png) | [Comparison](iron-range/190-Canalarm-comparison.png) | [Views](iron-range/190-Canalarm-views.png) |
| 191–193 | [Taconib](iron-range/Taconib.blend) · [Pelletank](iron-range/Pelletank.blend) · [Taconarch](iron-range/Taconarch.blend) | [Render](iron-range/191-Taconib-family.png) | [Comparison](iron-range/191-Taconib-comparison.png) | [Views](iron-range/191-Taconib-views.png) |
| 194–195 | [Cubluff](iron-range/Cubluff.blend) · [Talursa](iron-range/Talursa.blend) | [Render](iron-range/194-Cubluff-family.png) | [Comparison](iron-range/194-Cubluff-comparison.png) | [Views](iron-range/194-Cubluff-views.png) |
| 196–197 | [Loomlet](north-shore/Loomlet.blend) · [Inverveil](north-shore/Inverveil.blend) | [Render](north-shore/196-Loomlet-family.png) | [Comparison](north-shore/196-Loomlet-comparison.png) | [Views](north-shore/196-Loomlet-views.png) |
| 198–200 | [Snowpip](north-shore/Snowpip.blend) · [Squallfin](north-shore/Squallfin.blend) · [Whitewhirl](north-shore/Whitewhirl.blend) | [Render](north-shore/198-Snowpip-family.png) | [Comparison](north-shore/198-Snowpip-comparison.png) | [Views](north-shore/198-Snowpip-views.png) |
| 201–202 | [Wickit](north-shore/Wickit.blend) · [Splitbeam](north-shore/Splitbeam.blend) | [Render](north-shore/201-Wickit-family.png) | [Comparison](north-shore/201-Wickit-comparison.png) | [Views](north-shore/201-Wickit-views.png) |
| 203 | [Wreckquiem](north-shore/Wreckquiem.blend) | [Render](north-shore/203-Wreckquiem-family.png) | [Comparison](north-shore/203-Wreckquiem-comparison.png) | [Views](north-shore/203-Wreckquiem-views.png) |
| 204 | [Crowscare](north-shore/Crowscare.blend) | [Render](north-shore/204-Crowscare-family.png) | [Comparison](north-shore/204-Crowscare-comparison.png) | [Views](north-shore/204-Crowscare-views.png) |

## Winter and legends

| Regional numbers | Individual models | Family portrait | Front and back | Four angles |
| --- | --- | --- | --- | --- |
| 205–207 | [Driftpeg](winter/Driftpeg.blend) · [Fencicle](winter/Fencicle.blend) · [Rimeguard](winter/Rimeguard.blend) | [Render](winter/205-Driftpeg-family.png) | [Comparison](winter/205-Driftpeg-comparison.png) | [Views](winter/205-Driftpeg-views.png) |
| 208–210 | [Sparkveil](winter/Sparkveil.blend) · [Aurorill](winter/Aurorill.blend) · [Polarisma](winter/Polarisma.blend) | [Render](winter/208-Sparkveil-family.png) | [Comparison](winter/208-Sparkveil-comparison.png) | [Views](winter/208-Sparkveil-views.png) |
| 211–212 | [Flurrit](winter/Flurrit.blend) · [Hareskift](winter/Hareskift.blend) | [Render](winter/211-Flurrit-family.png) | [Comparison](winter/211-Flurrit-comparison.png) | [Views](winter/211-Flurrit-views.png) |
| 213–214 | [Skimnymph](winter/Skimnymph.blend) · [Rimefoil](winter/Rimefoil.blend) | [Render](winter/213-Skimnymph-family.png) | [Comparison](winter/213-Skimnymph-comparison.png) | [Views](winter/213-Skimnymph-views.png) |
| 215–216 | [Scraplow](winter/Scraplow.blend) · [Plowzer](winter/Plowzer.blend) | [Render](winter/215-Scraplow-family.png) | [Comparison](winter/215-Scraplow-comparison.png) | [Views](winter/215-Scraplow-views.png) |
| 217 | [Sludgeski](winter/Sludgeski.blend) | [Render](winter/217-Sludgeski-family.png) | [Comparison](winter/217-Sludgeski-comparison.png) | [Views](winter/217-Sludgeski-views.png) |
| 218–220 | [Wrigglet](pseudo/Wrigglet.blend) · [Pupump](pseudo/Pupump.blend) · [Mosquitan](pseudo/Mosquitan.blend) | [Render](pseudo/218-Wrigglet-family.png) | [Comparison](pseudo/218-Wrigglet-comparison.png) | [Views](pseudo/218-Wrigglet-views.png) |
| 221 | [Babehemoth](legendary/Babehemoth.blend) | [Render](legendary/221-Babehemoth-family.png) | [Comparison](legendary/221-Babehemoth-comparison.png) | [Views](legendary/221-Babehemoth-views.png) |
| 222 | [Kettlurk](Kettlurk.blend) | [Render](legendary/222-Kettlurk-family.png) | [Comparison](7-the-guardians.png) | [Views](legendary/222-Kettlurk-views.png) |
| 223 | [Verdigrim](Verdigrim.blend) | [Render](legendary/223-Verdigrim-family.png) | [Comparison](7-the-guardians.png) | [Views](legendary/223-Verdigrim-views.png) |
| 224 | [Bunjant](legendary/Bunjant.blend) | [Render](legendary/224-Bunjant-family.png) | [Comparison](legendary/224-Bunjant-comparison.png) | [Views](legendary/224-Bunjant-views.png) |
| 225 | [Vergloom](legendary/Vergloom.blend) | [Render](legendary/225-Vergloom-family.png) | [Comparison](legendary/225-Vergloom-comparison.png) | [Views](legendary/225-Vergloom-views.png) |

