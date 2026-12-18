# Composing for four voices

Write the moment a player should remember. A rival interrupts, a sleepy
town wakes up, a ferry pulls away. Pick one musical gesture that could
do that job on its own. A late entrance can sound cheeky. A repeated note
can sound stubborn. The same repeated note can sound uneasy if the bass
keeps moving under it.

## Start with a phrase you can sing

1. Tap two bars on the desk. Give the listener a way to recognize the
   phrase from its rhythm alone. Try a short pickup, a note that holds
   across a strong beat, or a second half that comes in early.
2. Sing the rhythm on three or four pitches. Pick one distinctive move and
   give it room. After a big leap, try a step back. After a scale, try a
   repeated note. Play the phrase once and sing it back from memory.
3. Write a reply. Keep the first few attacks and change the landing.
   An open ending asks for another phrase. A landing on the home note
   makes a good answer. Save the most settled answer for a place that
   ought to feel complete.
4. Put a bass under both phrases. Try holding the root, descending by
   step, then moving against the melody. Listen for the version that
   makes the important note mean the most.

For example, hold G above C and E. Lower E to E flat while G stays put.
The harmony turns from major to minor without moving the tune. Now keep
the E flat and move the bass from C to A flat. That same G becomes the
major seventh of an A flat chord. Let G fall to F as the bass goes to
D, then bring the bass to G and the melody home to C. A single held
note can carry most of the story.

## Give each part a job

| Part | Start here | When the tune holds a note |
| --- | --- | --- |
| First pulse | Sing the phrase in a clear register. | Hold through the beat or leave a measured rest. |
| Second pulse | Mark the harmony with a few well-placed attacks. | Finish the phrase, imitate the pickup, or lead into the next chord. |
| Wave | Establish the root and the direction of the bass. | Walk to the next root, anticipate it, or take the tune. |
| Noise | Make the beat easy to find. | Mark the turn with a short fill, then recover the familiar beat. |

Trade these jobs. A second melody works best when its accents answer the
first. If the two parts fight for attention, sing each one separately.
Keep the better line exposed. Try shortening the other part, moving it
an octave, or letting it wait until the first line breathes. A short
unison after independent parts can sound bigger than adding another note.

Keep low notes well apart. A close minor second near the bottom can bury
the bass. Put the dissonance higher, let it resolve, and keep the bottom
clear enough to hear the chord change. Use thirds or sixths to make a
phrase sing, and an octave or fifth for a harder attack. Switch textures
at a phrase boundary so the change has a reason.

## Control the sense of speed

Tap the beat under the melody. A track with fast notes over a slow
backbeat can feel like slow motion. Move the snare or shorten the bass
pattern first. For more urgency, try a bass pickup just before a chord
change. For more space, keep that pulse going and lengthen the tune.
When one player runs, give the others a simpler rhythm.

Use a timestamp to work out why a phrase feels rushed. Start with the tune
and drums. Bring the bass back, then the second pulse. Listen for the instant
the tune gets hard to follow. Two parts playing the same quick subdivision
can hide each other's attacks, especially when one keeps dipping into the
other's register.

Follow that idea through the whole score. Where does it come back in a new
key or move to another instrument? Listen from the pickup through the loop
and try to sing the main line across each handoff. Give the new voice a
clear entrance by ending the old phrase a beat early. If the tune still
feels rushed with the other parts out, try a slower beat.

In **Whitecaps**, the descent in bar 17 sits above a steady G–D bass.
Compare it with the same phrase in A minor at bar 65. In **Switchback**,
the bass takes the B–C–B turn in bar 29. The high guitar waits a beat to
answer. In **Jackrabbit**, a half-beat wait before a leap gives
the refrain its bounce each time it returns.

In the Minnesota scores, one row is a bar. The length of the noise staff
sets its number of grid steps. A 16-step bar can carry four beats of four
steps. A 12-step bar can carry four beats of three. In that second bar,
play six evenly spaced notes against the four beats, then bring everyone
back to the downbeat. The accents move while the bar stays the same length.

For a town, put the quickest movement in the reply and let the bass walk.
For a battle, let the bass and drums announce the threat immediately.
For a scene with dialogue, leave room after each question so the next
line of text can arrive at an unpredictable time.

### Leave room for a walk

Crystal's [Route 1](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/audio/music/route1.asm)
uses just three voices. The bass leaves a rest between low and high notes,
so the beat stays easy to hear without a drum. On
[Route 29](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/audio/music/route29.asm),
one drum sound repeats a short pattern while the other voices change
phrases. Try singing the tune over just those footsteps.

Crystal's [audio engine](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/audio/engine.asm#L2111-L2148)
averages `tempo × note length / 256` frames per step. With four steps per
beat, Route 1's 184 and 12 give about 104 BPM. In Minnesota,
`frames_per_tick` gives the step length directly. Compare the nine-frame
walk in [Up Past the Orchard](../crates/crystal-assets/src/minnesota_music/kite_string.score)
with the eight-frame train rhythm in [Rust Red Rails](../crates/crystal-assets/src/minnesota_music/road09.score).
Let one part handle the quick notes and give the others a longer stride.

## Write a minigame like a playful battle

Score the round. The barn tells you what a brush stroke might sound
like. The race to finish tells you how it should feel. Take the immediate
bass and drum attack from [Spark Plug](../crates/crystal-assets/src/minnesota_music/spark_plug.score)
and give the player a tune they can answer before the round ends.

### Put the game in the first phrase

1. Tap the action. In [With the Grain](../crates/crystal-assets/src/minnesota_music/barn_brush.score),
   two quick B notes are the brush strokes. Keep those taps and change
   the landing from E to D to C sharp. The player can predict when the
   next stroke will come and still be surprised by where it lands.
2. Give the action a reply. In [Come Up Seven](../crates/crystal-assets/src/minnesota_music/lucky_dice.score),
   two shakes lead into the throw. The tune flicks around A, drops to F
   and leaps to a high D. Hold that D long enough to hear the bass moving
   underneath. Later, let the bass make the throw.
3. Save a payoff for the replay. In [One More Breath](../crates/crystal-assets/src/minnesota_music/grandstand.score),
   both singers first hold for three beats. The next time, the choir
   stops after three and the girl holds for four. The bass keeps dancing
   through that extra beat.

### Give neighboring games different beats

Try clapping the two openings without pitches. In
[Both Sides Up](../crates/crystal-assets/src/minnesota_music/card_flip.score),
divide each beat into three and tap the last subdivision. That little
flick turns the card. In [Higher or Lower](../crates/crystal-assets/src/minnesota_music/high_low.score),
stamp all four beats evenly and sing a rising line over them. Keep
stamping as the other voice takes the line back down.

### Listen for the hook at two distances

Play the opening for five seconds, stop and sing it back. If all you
remember is the rush of notes, pick one leap to keep, put a breath
before it and hold the landing. Leave the drums running.

Then listen across the loop. If the high notes start to grate, try the
phrase in a lower key. We moved [Hold That Light](../crates/crystal-assets/src/minnesota_music/viewfinder.score)
down four semitones from B to G and kept the bright raised fourth.
If the snare hides the start of the tune, try a lighter hit before
changing the tempo.

## Make a longer piece earn its return

Sketch the form before filling in every bar. Here is one possible plan.

| Section | Musical event |
| --- | --- |
| Pickup | Give the first interval or rhythm away once. Aim at the loop downbeat. |
| First statement | Play the call and its reply twice. Change the second ending. |
| Contrast | Keep the rhythm, change the chords, and write a longer line in a new register. |
| Development | Give the call to the bass. Put the previous reply above it. |
| Return | Restore the recognizable opening, now with the new counterline. |
| Turnaround | Leave a question that the first bar of the loop answers. |

Try removing a section. If the rest still tells the same story, give that
section a new purpose or cut it. Repeating an idea helps people remember
it. Changing a single detail makes it possible to hear what changed.
Keep a first entrance special by putting it before `@loop`. Play the last
two bars straight into the first two **after** the marker. Check where the
bass resolves, which hand has the pickup, and whether the drums imply an
extra beat. A clean sample boundary alone cannot fix a misplaced accent.

## What to listen for

Bar numbers below count music rows from one, including the pickup. The
[written scores](../crates/crystal-assets/src/minnesota_music/) and the
individual parts in Sound Explorer make the handoffs easy to follow.

| Score | Listen for | Try it in a new tune |
| --- | --- | --- |
| [Polaris Unbound](../crates/crystal-assets/src/minnesota_music/north_star.score) | The first pulse in bar 5 becomes the second pulse in bar 9. A high line opens over it. | Move the original tune intact and write a slower phrase above it. |
| [Four Fronts](../crates/crystal-assets/src/minnesota_music/four_fronts.score) | The pickup works in both 12 and 16 steps. The bass takes it around bar 21. | Keep the accents of the call while changing the length of the reply. |
| [No Ground Given](../crates/crystal-assets/src/minnesota_music/no_ground_given.score) | Bar 5 reaches D, brushes E flat and falls back. The call later moves through horn harmony, a low riff and a bass answer. | Decide which interval must survive every variation. |
| [Dare You Twice](../crates/crystal-assets/src/minnesota_music/dare_you_twice.score) | Bars 21 and 29 use the same rhythm and top D. B natural becomes B flat. | Change one chord tone and keep the timing identical. |
| [Black Ice](../crates/crystal-assets/src/minnesota_music/black_ice.score) | In bar 19 one part runs through twelve notes while the others make three attacks each. | Give the fastest figure to one player at a time. |

The original Crystal battles in the local pack offer another lesson in
contrast. The Johto trainer opening races through chromatic figures before
the higher voice settles on repeated longer notes. Kanto's trainer theme
sets repeated high attacks against a moving lower line. The rival cue pairs
a falling run with a much broader answer. The champion builds pressure
with repeated attacks, octave changes and long held tones. Borrow the
idea of contrasting parts and write a fresh rhythm and contour.

In the new trainer scores, listen for the seventh after the late entrance
in [Jackrabbit](../crates/crystal-assets/src/minnesota_music/jackrabbit.score),
the held ninth over triplets in [Whitecaps](../crates/crystal-assets/src/minnesota_music/whitecaps.score),
and the semitone turn moving to the bass in
[Switchback](../crates/crystal-assets/src/minnesota_music/switchback.score).
All three can sustain a fast battle. Each has a different answer to the
question “What would I sing after hearing the opening once?”
