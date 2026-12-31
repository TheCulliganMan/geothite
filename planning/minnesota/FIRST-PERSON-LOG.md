# Minnesota map authoring log

## 2026-12-31 · Baseline

Source d9acc2ac4907e0d2d2f2ae8861d174ed39b13b9d. Local pack SHA-256 e682f4473626b5c0062e7886bb6f4dd5a749506da226191bbaf5bc1e210d88e5. Native Bevy, 1280 × 800, July 15 at 14:00. The [shot list](first-person.csv) covers 19 city views and three Driftless Trail views. These are still images from disposable location fixtures.

1. **Distance.** The main bridge in Minneapolis, Saint Paul west arrival, St. Cloud civic street and Bemidji south arrival all have a very flat far edge. Separate atmospheric depth from actual connected terrain coverage.
2. **Wayfinding.** Follow the Duluth bridge deck through the grass. Preserve the stair lamp and clear the lower branches near the turn. Check both directions before changing any assets.
3. **Activity.** Inspect the Minneapolis cyclist and market stalls in motion. Look for purposeful stops and a clear travel lane. Check the Duluth fisher's line and float before adding gestures.
4. **Identity.** Preserve the mill wheel, Capitol dome, high rail line and logging monument. Compare close and distant reads when placing trees.

## 2026-12-31 · City horizon pass 1

Same d9acc2ac4 source base and pack as above. Only the voxel sky material, its Minnesota profile and shader changed in the game. The renderer blends the profile across nearby source regions using the climate weights. The distant roofs are atmospheric silhouettes. They do not supply playable streets or new destinations.

| View | Result in the captured 3D frame | Changed 2D pixels out of 1,024,000 |
|---|---|---|
| downtown · Minneapolis | Taller towers read in the gap beside the mill wheel. | 13,200 · visible water animation |
| west · Saint Paul | Lower roofline behind the canal and civic buildings. | 1,375 · actor detail and water |
| civic · St. Cloud | Low roofs behind a stronger tree line. Open ground still conspicuous. | 4,675 · NPC pose and small animated details |
| bemidji · Bemidji | Layered wooded hills behind the statue and truck. | 0 · exact match |

Used four before/after pairs from the native --view both mode. The visual review found no shifted pavement, changed buildings or displaced player. The strict comparison flagged three scenes. Pairing holds state between views within one process. It does not synchronize animation phase across builds. The visual differences are consistent with animation, and are not proof of identical underlying game state. No movement, night, seasonal transition, frame time or deployment claims.

**Open next step.** Track the light strip between the physical street and distant foliage in St. Cloud and Saint Paul. Inspect connected region coverage and the background apron at the next block before adding any detail. The new silhouette improves the skyline only. Do not close the terrain issue or move native map boundaries to hide it.

## 2026-12-31 · Waterfront pass 2

Same d9acc2ac4 renderer base and external pack. The local changes also include the skyline pass. The new work lives in the voxel renderer. Removed the decorative mooring system and the small static sailboat, skiff and cutter placements in the Duluth and Grand Marais harbor meshes. Kept the ore carrier, playable canoe, indoor exhibits and 2D drawings.

**Street-level results.** Saint Paul and St. Cloud now have iron lanterns with brass collars, hanging flower baskets, pennants and small lights. Their bases sit at the water edge. The day and dusk captures show the lantern glass changing with the scene lighting. Minneapolis reads best facing across the bridge rail. Bemidji's lake is clear of the miniature boat. Lily groups are placed only on eligible water cells and are hard to distinguish from these approaches. The other harbor sites were edited in source and not independently photographed.

| Additional first-person view | Movement tile | Rotation | Pitch | Hour |
|---|---|---|---|---|
| MnStPaul canal | 12,47 | 4.25 | 0 | 16 |
| MnStPaul dusk | 10,47 | 5.10 | −2 | 20 |
| MnStCloud bank | 26,14 | 5.18 | 0 | 16 |
| MnMinneapolis river | 35,37 | 4 | 2 | 16 |

The St. Cloud recording uses CRYSTAL_CAPTURE_CLOCK=game with --record and --seconds 5. It contains 150 images at 30 fps. Use this to judge movement, never wall-clock performance. The camera is stationary. The actors still use their existing movement and gestures.

The 14:00 comparison against pass 1 flagged 3,825 native pixels at west, 12,925 at civic, 18,200 at downtown and 3,075 at bemidji. Difference images show isolated sprite poses/positions, water and small animated features. No visible street layout shift. No exact 2D pixel pass claimed. No game logic, map data or native artwork edits.

**Open.** Foreground detail improved. These are quiet streets. Check activity along the café frontage and loading areas, with special attention to arrivals, stops and departures. The flat far strip is still visible. Keep canal edges open and avoid repeating the same lamp and pennant arrangement in additional cities.

## 2026-12-31 · Ordinary streets and clear skies

Removed the decorative flyovers, their shadows, wind-powered novelty sculptures and strings of pennants and bulbs. Kept street lamps, hanging baskets, planted banks and functional landmarks. The waterfront review above predates this cleanup. No new visual acceptance claimed. Future liveliness work should come from everyday activity around existing destinations.
