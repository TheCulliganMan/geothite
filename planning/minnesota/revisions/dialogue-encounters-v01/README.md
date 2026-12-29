# Minnesota encounters

This local dialogue edition combines the new first meetings, battle exchanges,
errands and field clues in [dialogue.json](dialogue.json) with the return
conversations in [story.json](../../story.json). Both layers start from the
same Minnesota dialogue v1 archives. The original dialogue and visits builders
remain available. No change to the selected world or public release is needed.

## Editing a scene

The outer key is the map and the inner key is an existing text label. Each
array is a page of one or two ASCII lines, up to 18 characters per line.
The compiler preserves the original final command, including battle prompts.
Keep the question on the final page before a yes/no choice. For trainers,
`Seen` is the challenge, `Won` follows a player win and `Lost` follows a player
loss. Read all three with the trainer’s later response.

First lines paired with a milestone reply live in `return_scenes` and take
precedence. Keep these together with their `return_conversations` branch.
For example, the clinic decision determines whether Crookit offers a paw at
the relay. At the station, Crookveil remembers the same hand.

The graphical client's [call book](../../story.json) under `field_calls` is compiled into
the client. Rebuild the client for the phone changes. Its greeting has four
rows, each reply has five and the two prompts each occupy one row.

## Build

From the repository root, choose fresh ignored output names for both files.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --encounters \
  content-packs/minnesota-dialogue-v01.crystalpack \
  content-packs/minnesota-dialogue-v01.hosted.crystalpack \
  content-packs/minnesota-encounters-v01.crystalpack \
  content-packs/minnesota-encounters-v01.hosted.crystalpack
```

The builder checks both input identities and the inherited compatibility policy.
It compares the hosted overlay to an independent application to the hosted
parent, then reads back both outputs. The encounters edition has its own
manifest and inherits the two dialogue v1 parents.

## Focused checks

```sh
cargo test --locked -p crystal-assets --lib encounter_dialogue_fits_native_pages
CRYSTAL_ENCOUNTERS_PARENT="$PWD/content-packs/minnesota-dialogue-v01.crystalpack" \
  cargo test --locked -p crystal-assets --lib \
  encounter_dialogue_preserves_choices_and_game_data -- --ignored
```

The second check applies only the new text layer. It verifies all 102 original
choice prompts, restores the original text and compares the entire result to
the parent. The separate milestone tests cover the added conditional scripts.
