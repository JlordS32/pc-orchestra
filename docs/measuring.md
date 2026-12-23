# Measuring

`src/meter/` reads the PC five times a second. What it reads is not stored or sent, and the app makes no network connections of its own. The settings file does keep the names of apps you mute or give an instrument.

| What | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Processor | `GetSystemTimes` | `/proc/stat` | `sysinfo` |
| Memory | `GlobalMemoryStatusEx` | `/proc/meminfo` | `sysinfo` |
| Disk, reads and writes | The `\PhysicalDisk(_Total)\Disk Bytes/sec` counter | `/proc/diskstats` | `sysinfo`, once a second |
| All internet use | `GetIfTable2` | `/sys/class/net` | `sysinfo`, adapters called `en...` |
| Each app's part | Windows' own count for each process, or an estimate | `tcp_info` of each connection | `/usr/bin/nettop` |

Only real network cards are counted, so a VPN or virtual machine isn't counted twice. Cards that share one hardware address are counted once, because cloud machines list the same card twice. If a card disappears and comes back, its old total isn't mistaken for new traffic.

## Each app on Windows

Windows 11 keeps a count of network bytes for each process, among its energy figures. The app reads it with `NtQueryInformationProcess` and class 76 (`network_bytes_of` in `system.rs`). Microsoft doesn't document this class, so a future update could change it.

Some versions, such as Windows Server, always answer zero. Until the app has seen one count above zero, it uses an estimate:

1. `processes_online` in `connections.rs` lists the processes with an open internet connection.
2. `processes` in `system.rs` asks how many "other" operations each process has made. Sending and receiving count there.
3. `share_traffic` in `activity.rs` splits the exact total in the same proportion.

The total stays right, but the split can be off when an app talks to other devices a lot while it is online.

The name is the description inside the program file, such as "Google Chrome", or the file name when there is none. Windows' own services are shown together as "Windows".

The app's font has Latin letters only. A name with other letters is replaced by the file name, or by "App" when that can't be drawn either (`readable` in `mod.rs`). Two struct layouts (`ProcessRow` and the energy figures) are only right for 64-bit Windows.

## Each app on Linux

`sockets.rs` asks the kernel for every open TCP connection and its byte counts. `linux.rs` finds the process that owns each one in `/proc`. Two things can't be matched to an app without administrator rights: programs of other users, and traffic that isn't TCP, such as some video calls and browsers using QUIC.

## Each app on macOS

`nettop` comes with macOS and prints a line for each process every second. It holds its output back when it writes to a pipe, so `macos.rs` gives it a small terminal of its own to write to. When the app ends, even in a crash, that terminal hangs up and `nettop` stops with it. Programs that belong to the system are shown together as "System". macOS loads web pages for Safari in a helper of its own, which is shown as "Safari", although a few other apps use the same helper.

## What nobody claims

When more than 40% of the traffic can't be matched to an app, the rest is shown as "Windows" or "System" (`traffic.rs`). Speeds are averaged over 2.4 seconds, so a new app can take a moment to reach its full loudness.

## How this was checked

`.github/listen.sh` runs on GitHub's machines after each push. It downloads a file at a fixed 6 MB/s and prints what the meter saw. `curl` shows up by name at about that speed on Windows Server, Windows 11, Ubuntu and macOS.
