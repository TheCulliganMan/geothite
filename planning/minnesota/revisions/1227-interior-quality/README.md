# Northstar: purpose-built public interiors (2026-12-26)

This is a runtime-only revision over the pinned Mille Lacs Basin pack from
release 2026122602 (`abec69a9deac23331cd0921b223d655589869274`). The older
rooms repeatedly used the same orange timber drawing for public buildings of
very different purposes. The reviewed program is a real physical expansion,
not an alternate image layered over an unchanged playable floor.

The 37 selectively redesigned rooms in plans.json span five cities. Public libraries have reading
wings and stacks; cafes and kitchens have appliance suites and seating;
port clubs have ship models, equipment and regatta exhibits; workshops have
benches; classrooms and labs have instruments; hostels have a private bunk
or lounge area. The original timber remains where it belongs, but native copy-addresses continue the existing cornice, floor grain, wall trim and material palette; technical work zones selectively use ceramic or workshop floors. New signage refers to fictional
world programs (including Keelwing); no outside organization logos were used.
The new 16px art is authored in native RGB555 / 2-bit quadrants, alongside
selected existing original Northstar project furniture.

Every old map ID, warp slot, object identifier, original occupied address and
walkable tile survives. Only safe east or south exterior-wall quadrants open to the new
wing. The width and height, block payload, runtime metadata, and event catalog update
atomically; collision and tile sheet definitions are not changed globally.
Each room has at least one readable display; 22 spacious rooms gain one
non-battle visitor at a location checked not to block passage or any display.

`generate.py` is reproducible source for art and geometry, not a broad runtime
rule. Its input is the exact live-runtime geometry export; the result checks
all new floor cells connect and every display has a floor approach. The guide
uses the same native renderer and changed map extents. Different pack
geometry is deliberately left alone instead of guessing an exit.

To regenerate against the inspected base runtime, use `interior_geometry`
(the diagnostic example must run on the **unmodified base** data; after this
patch it will export the new geometry). Set `MN_BADGE_TRAILS_PACK` to the
verified hosted pack. Run from repository root:

```
cargo run -p crystal-runtime --example interior_geometry
uv run --with pillow python planning/minnesota/revisions/1227-interior-quality/generate.py target/interior-geometry.json <base-native-guide-world-directory>
```

The focused native review uses the same standalone 2D features as release:

```
cargo test --locked --offline -p crystal-bevy --no-default-features --features standalone,fullscreen-scaling --lib review_quality_interiors -- --ignored --nocapture
```

Set `RUST_MIN_STACK=67108864`, `MN_BADGE_TRAILS_PACK` and
`NORTHSTAR_ROOM_QUALITY_DIR`; optionally specify comma-separated Guide slugs in
`NORTHSTAR_ROOM_QUALITY_VIEWS`. The test confirms actual runtime geometry for
all 37 rooms, traversable old and new floor, reachable reads, and complete
native glyph projections, then captures actual Guide day/night renders with
actor layers at 16px native scale. Review those images at native scale before
release. No user save or network service is required by this review.
