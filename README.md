<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/logo-dark.svg">
    <img src="docs/pictures/logo.svg" alt="PC Orchestra" width="520">
  </picture>
</p>

<p align="center"><b>Your PC has been busy all day. Now you can hear it play.</b></p>

<p align="center"><a href="https://github.com/JlordS32/pc-orchestra/releases"><b>Download for Windows, Linux or Mac</b></a></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-45D6B0" alt="MIT licence"></a>
  <img src="https://img.shields.io/badge/built_with-Rust-FF6B5E" alt="Built with Rust">
  <img src="https://img.shields.io/badge/runs_on-Windows_%7C_Linux_%7C_macOS-5B8DFF" alt="Windows, Linux and macOS">
  <a href="https://github.com/JlordS32/pc-orchestra/releases"><img src="https://img.shields.io/badge/version-1.0.0-FFCB47" alt="Version 1.0.0"></a>
  <a href="https://github.com/JlordS32/pc-orchestra/actions/workflows/build.yml"><img src="https://github.com/JlordS32/pc-orchestra/actions/workflows/build.yml/badge.svg" alt="Build status"></a>
</p>

<p align="center">
  <img src="docs/pictures/band.webp" alt="PC Orchestra, a musical system monitor, with its animated band playing through all four styles" width="900">
</p>

PC Orchestra is a free, open source system monitor you can hear. It turns your processor, memory, disk and internet use into live music, played by an animated band. Leave it open while you work: a download brings in a new player, a heavy job speeds up the drums, and a quiet PC dozes.

| Who plays | What moves them |
| --- | --- |
| Drums | How busy the processor is, which also sets the tempo |
| Bass | How much the disk reads and writes |
| Singer | How full the memory is |
| Up to six more: keys, harp, bells, flute, marimba, violin, trumpet | One app each, by how much it uses the internet |

## Four stages

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/pictures/daydream.png" alt="Daydream style: a sunny meadow"><br><b>Daydream</b></td>
    <td width="50%" align="center"><img src="docs/pictures/night-drive.png" alt="Night Drive style: a neon city at sunset"><br><b>Night Drive</b></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/pictures/lullaby.png" alt="Lullaby style: a sleeping moon and stars"><br><b>Lullaby</b></td>
    <td width="50%" align="center"><img src="docs/pictures/grand-finale.png" alt="Grand Finale style: a concert hall with a gold organ"><br><b>Grand Finale</b></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/pictures/hover-card.png" alt="The card shown when you point at a player"><br>Point at a player to see its last minute</td>
    <td width="50%" align="center"><img src="docs/pictures/help.png" alt="The help panel"><br>Press F1 for help</td>
  </tr>
</table>

Pictures use made-up activity.

## Download

Get it from the [releases page](https://github.com/JlordS32/pc-orchestra/releases).

| System | File |
| --- | --- |
| Windows | `pc-orchestra-windows.zip` |
| Linux | `pc-orchestra-linux.tar.gz` |
| Mac with Apple silicon | `pc-orchestra-mac-apple-silicon.zip` |
| Mac with Intel | `pc-orchestra-mac-intel.zip` |

The apps are not signed, so your system may warn you the first time.

- **Windows:** on "Windows protected your PC", choose More info, then Run anyway.
- **Mac:** open System Settings, Privacy & Security, and choose Open Anyway.
- **Linux:** run `./pc-orchestra`, or `./install.sh` to put it in your menu. It needs ALSA, X11 and OpenGL, which nearly every desktop has, and Ubuntu 22.04 or something as new.

## Controls

| Do this | To |
| --- | --- |
| Space | Hush or play |
| Up, Down | Change the volume |
| Left, Right | Change the style |
| R | Record to your Music folder |
| F11 or F | Full screen |
| F1 or H | Help |
| Esc | Close help or leave full screen |
| Click a player | Mute or unmute it |
| Right-click an app | Change its instrument |

The same buttons appear at the bottom when you move the mouse.

## Privacy

- Everything stays on your PC. The app makes no network connections.
- It needs no administrator rights.
- It reads how busy the processor, disk, memory and network are, and which apps are using the network. It does not read what they send.
- The settings file remembers the names of apps you mute or give an instrument.
- Each app's share comes from the system's own counters. On some Windows versions those are not available, and the share is estimated instead.

## Build it yourself

Install [Rust](https://rustup.rs). On Linux also install the ALSA headers (`libasound2-dev` on Ubuntu).

    cargo test --release
    cargo run --release

More in [docs](docs/README.md).

## Star history

<a href="https://star-history.com/#JlordS32/pc-orchestra&Date">
  <img src="https://api.star-history.com/svg?repos=JlordS32/pc-orchestra&type=Date" alt="Star history chart" width="600">
</a>

## Licence

The code is [MIT](LICENSE). Other packages are listed in [third-party-licenses.txt](assets/third-party-licenses.txt). The font is Fredoka under the [SIL Open Font License](assets/FONT-LICENSE.txt).
