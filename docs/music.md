# Music

## From numbers to loudness

`activity.rs` turns every reading into a loudness from 0 to 1.

- Internet use runs from 2 KB/s (silent) to 20 MB/s (full).
- Disk use runs from 50 KB/s to 500 MB/s.
- Both use a logarithmic scale, because 100 KB/s to 1 MB/s should sound like as big a step as 1 to 10 MB/s.
- The processor uses a gentle curve, so the difference between 5% and 20% can be heard.

`band.rs` then smooths the loudness. It rises in about a quarter of a second and falls in about one second, so spikes are heard at once and don't cut off suddenly.

Memory is used as it is: half full is half loud.

## The song

`styles.rs` holds four styles. Each has its own chords, drum pattern, swing and speed.

| Style | Beats a minute, calm to busy | Drums |
| --- | --- | --- |
| Daydream | 84 to 124 | Relaxed, with a light swing |
| Night Drive | 100 to 128 | A kick on every beat |
| Lullaby | 66 to 92 | Soft, almost no snare |
| Grand Finale | 92 to 140 | Rolling toms and a march |

Each song has two sections of eight bars. They take turns, and every two rounds the key can move, by three notes up or two down. The apps' tunes also change from round to round. The chords and keys come back to where they began after 64 bars, the tunes after 192.

Every part only plays notes from the current chord, so any mix of apps fits together. A test checks that no note is ever out of key.

A bar has 16 steps. On each step `score.rs` decides who plays, using each player's loudness at that moment.

- **Drums** start as a soft heartbeat. Snare, hats, extra kicks, fills and a crash join as the processor gets busier.
- **Tempo** follows the processor slowly.
- **Bass** plays two long notes a bar when the disk is calm, and fast octaves when it is very busy.
- **The singer** holds the chord. More memory in use means louder, with a third voice from 45%.
- **Apps** each have a rhythm and tune made from their name, so Chrome always plays like Chrome. Louder means more of that rhythm is filled in. Every app plays at least one note in every bar.

## The seats

There are six seats for apps (`seats.rs`). An app sits down when it uses more than about 3 KB/s and leaves after 12 quiet seconds. When all seats are taken, a clearly louder app takes the quietest one. The name picks the instrument, and if someone else has it, the next free one is used. A right click picks another instrument for that app, and the app remembers it.

An app that joins, or changes instrument, plays four quick rising notes first. An app that was on stage in the last minute comes back without them.

## The instruments

`instruments.rs` makes every sound from maths. There are no recordings. `synth.rs` mixes up to 64 voices, turns everything else down for a moment on each kick so the beat stays clear, adds the room echo from `reverb.rs` and rounds off peaks so it can't distort harshly. To save processor time, pitch, filter and loudness are worked out every 16 samples and drawn as straight lines in between.

## Recording

`recorder.rs` writes a WAV file to the Music folder on a thread of its own, so a slow disk can't make the music stutter. The recording ignores the volume slider, but hushing the band hushes the recording too. Without speakers the band keeps playing silently, and recording still works. A recording stops by itself after three hours.
