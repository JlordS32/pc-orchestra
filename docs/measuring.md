# Measuring

`src/meter/` reads the PC five times a second. Nothing is stored or sent.

| What | Where it comes from | How exact |
| --- | --- | --- |
| Processor | `GetSystemTimes`, busy time against total time | Exact |
| Disk | The `\PhysicalDisk(_Total)\Disk Bytes/sec` counter, reads and writes together | Exact |
| Total internet use | `GetIfTable2`, bytes in and out of every hardware network adapter that is up | Exact |
| Each app's part of it | An estimate, see below | Estimate |

## How each app's internet use is estimated

Windows only gives exact numbers for each app to programs running as administrator. A music toy should not ask for that, so the app works it out:

1. `processes_online` in `connections.rs` lists the processes with an open internet connection. Connections inside the PC are left out.
2. `processes` in `system.rs` asks Windows how many "other" bytes each process has moved. Windows counts network sends and receives there.
3. `share_traffic` in `activity.rs` splits the exact total between those processes in the same proportion.

The total is always right. The split can be off when an app does a lot of other device work while it is online, or when a local network copy is running. Reading and writing files is counted elsewhere, so it does not disturb the split.

Processes of one app are added together by name. The name is the description inside the program file, such as "Google Chrome", or the file name when there is none. Windows services are shown together as "Windows".

The layout of the process list (`ProcessRow`) is checked when the code is compiled, and it is only right for 64-bit Windows.

## On other systems

There is no meter for Linux or macOS yet. There, `src/rehearsal.rs` plays a made-up minute instead, so the look and sound can be worked on anywhere.
