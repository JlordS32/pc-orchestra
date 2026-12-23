# Building and testing

You need [Rust](https://rustup.rs). On Linux, also install the ALSA headers (`libasound2-dev` on Ubuntu).

    cargo test --release
    cargo run --release

The Windows tests also check that the app can find itself in the process list and notice a busy processor.

## See the raw numbers

    cargo run --release --example numbers -- 10

This prints what the meter reads, once a second for ten seconds.

## Films and pictures

Both use the made-up minute in `src/rehearsal.rs`, so they never show what is running on your PC. Films need `ffmpeg`.

    cargo run --release --example film -- band.mp4 0 60
    cargo run --release --example film -- band.png 0 38

The two numbers are the seconds to start and stop at. A name ending in `.png` saves only the last moment.

The film tool also takes a style number from 0 to 3, then `bar`, `help`, `card <seat or drums>`, `say "a message"` and `size 800x1200` to try another window shape.
