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

## GitHub's machines

- `build.yml` runs after every push. It tests and builds on Windows Server, Windows 11 on ARM, Ubuntu and macOS, then prints what the meter saw during a download, see [Measuring](measuring.md).
- `release.yml` builds and packs the downloads for all systems. Started by hand, it only keeps the packages as build results. Started by a version tag, it also publishes a release.

## Release a version

1. Raise `version` in `Cargo.toml`, run `cargo build`, and update `docs/changelog.md` and `docs/release-notes.md`.
2. If a package changed, run `python3 .github/licenses.py` to refresh `assets/third-party-licenses.txt`.
3. Push `main` and wait for the build to pass.
4. Push a tag with the same number, such as `v1.0.1`. The release is refused if the numbers differ.
