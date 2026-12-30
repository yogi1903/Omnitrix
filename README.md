# Omnitrix

A native workspace for two people using their own AI subscriptions. Start with the Windows GUI. The terminal and Android apps will speak the same client protocol.

- [Architecture and boundaries](docs/architecture.md)
- [GUI-first implementation plan](docs/plan.md)
- [Harness contract](services/harness/README.md)
- [Server and orchestrator contract](services/server/README.md)

## First experiment

Install stable Rust for MSVC, Visual Studio C++ Build Tools and the Windows SDK. See [GPUI on Windows](https://gpui.rs/docs/platforms/windows/). This spike targets the published GPUI 0.2.2 API. Check in Cargo.lock after the first verified build.

    cargo test -p omni-session
    cargo run --release -p omni-desktop

Run the sample in Private notes. Switch to Shared project and confirm the transcript is empty. Run the second sample and switch back. Use Clear this conversation to reset just the active session. Restarting clears both. These are local fixtures, with no authentication or actual sharing. No live model, free-text editor or network service is implemented yet.

## License

[Zero-Clause BSD (0BSD)](LICENSE). Dependencies retain their respective licenses.
