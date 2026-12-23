# Code map

| File | Job |
| --- | --- |
| `src/main.rs` | Opens the window, runs the loop, reopens the sound when the speakers change |
| `src/meter/` | Reads the PC, see [Measuring](measuring.md) |
| `src/activity.rs` | One reading, the loudness scales and the split between apps |
| `src/band.rs` | Keeps time, asks each player for notes, reports what was played |
| `src/seats.rs` | Which app sits where with which instrument |
| `src/score.rs` | The song: what each player plays on each step |
| `src/instruments.rs`, `src/synth.rs`, `src/reverb.rs` | The sound, see [Music](music.md) |
| `src/speaker.rs` | Sends the sound to the default output |
| `src/stage.rs` | The players, lights, name tags, floating notes and hover card |
| `src/sets.rs` | The four sets behind the band, the risers and the empty seats |
| `src/theme.rs` | The colours that change with the style |
| `src/controls.rs` | The control bar, keys, mouse and help panel |
| `src/musicians.rs` | Draws each player and instrument |
| `src/paint.rs` | Shared colours, drawing helpers and how the stage, bar, messages and panels fit the window |
| `src/rehearsal.rs` | A made-up minute of activity for films, pictures and other systems |

## Who talks to whom

The `Band` is shared between three threads behind one lock.

- The meter thread stores a new `Activity` in it five times a second.
- The sound thread asks it for samples. This is where the music is decided, so notes are always exactly on time.
- The window thread takes a `Snapshot` once a frame and draws from that. It holds the lock only for the copy.
