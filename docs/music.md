# Music

## From numbers to loudness

`activity.rs` turns every reading into a loudness from 0 to 1.

- Internet use runs from 2 KB/s (silent) to 20 MB/s (full).
- Disk use runs from 50 KB/s to 500 MB/s.
- Both use a logarithmic scale, because 100 KB/s to 1 MB/s should sound like as big a step as 1 to 10 MB/s.
- The processor uses a gentle curve, so the difference between 5% and 20% can be heard.

`band.rs` then smooths the loudness. It rises in about a quarter of a second and falls in about one second, so spikes are heard at once and don't cut off suddenly.

## The song

Everything is in C major. `score.rs` loops eight bars of chords: Am, F, C, G, Am, F, Dm, Em. Every part only plays notes from the current chord, so any mix of apps fits together. A test checks that no note is ever out of key.

A bar has 16 steps. On each step every player decides whether to play, using its loudness at that moment.

- **Drums** start as a lone kick at the start of the bar. Snare, hats, extra kicks, fills and a crash join as the processor gets busier.
- **Tempo** drifts between 84 and 124 beats a minute with the processor.
- **Bass** plays two long notes a bar when the disk is calm, and fast octaves when it is very busy.
- **Apps** each have a rhythm and tune made from their name, so Chrome always plays like Chrome. Louder means more of that rhythm is filled in.

## The seats

There are six seats for apps (`seats.rs`). An app sits down when it uses more than about 3 KB/s and leaves after 12 quiet seconds. When all seats are taken, a clearly louder app takes the quietest one. The name picks the instrument, and if someone else has it, the next free one is used.

## The instruments

`instruments.rs` makes every sound from maths. There are no recordings. `synth.rs` mixes up to 64 voices, turns everything else down for a moment on each kick so the beat stays clear, adds the room echo from `reverb.rs` and rounds off peaks so it can't distort harshly.
