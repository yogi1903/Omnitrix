# Windows desktop verification · 30 December 2026

## Environment

Windows 11 Pro x64, 16 logical processors, 32 GB RAM, GeForce RTX 5070 Ti. The build used stable Rust 1.101.0 for MSVC, Visual Studio 2022 Build Tools 17.14.47 and the Windows 11 SDK 10.0.26100.0.

## Checks performed

- Built and opened the original GPUI shell, then built and ran the interactive desktop in release mode. The title, scope, connection status, simulator and focused editor rendered in a native window.
- Ran both handover examples. Alt+2 opened a clean shared session after a private turn. Ctrl+K, Down and Enter returned to the original private history. Search filtering and Escape worked.
- Entered a two-line draft with Shift+Enter. Ctrl+N opened a blank private chat. Alt+1 restored the draft, and Enter sent it once with both lines intact. Relaunching discarded the simulated state.
- Resized from 1120 × 740 to 460 × 440 logical pixels. The rail collapsed, text wrapped and commands remained accessible. A four-line draft originally overlapped an example. Reduced example height and spacing in short windows, then verified all three examples remained visible with five editor rows.
- Ran the following commands locally. The two simulator tests cover scope isolation, clearing, blank input and mixed English/Telugu text. Desktop interaction checks were manual.

```powershell
cargo fmt --all --check
cargo test --locked --release --workspace
cargo clippy --locked --release --workspace --no-deps -- -D warnings
cargo build --locked --release -p omni-desktop
```

Cargo reports a future Rust compatibility warning for `proc-macro-error2 2.0.1`, pulled in through GPUI's `stacksafe` dependency. Recheck it during the next GPUI upgrade.

## Performance observations

One fresh session sat idle for five seconds, then ran without input for 60 seconds. The process used 593.75 ms of CPU time, or 0.062% of the 16 logical processors combined (0.99% of one logical processor). At the end of that interval Windows reported 18.95 MiB private working set and 67.02 MiB total working set. The release executable was 18.92 MiB. This single observation is preliminary.

Two launches immediately after linking took about 1.6 seconds for PowerShell to detect a window handle. One repeat launch took 590 ms from starting the launch command to detecting the titled window. These include shell overhead and do not measure time to first usable frame. The 500 ms goal remains open.

## Remaining work

Repeat on integrated graphics and Remote Desktop, test the DPI matrix, Narrator, IME composition, clipboard and undo, and run the full G2 benchmark. The simulator responds synchronously. Streaming, cancellation, reconnect, approvals, provider handover and durable execution remain future work. The harness and server are still independent design contracts.
