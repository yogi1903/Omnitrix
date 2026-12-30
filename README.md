# Omnitrix

A native workspace for two people using their own AI subscriptions. Start with the Windows GUI. The terminal and Android apps will speak the same client protocol.

- [Architecture and boundaries](docs/architecture.md)
- [Hindsight and the open-source component shortlist](docs/components.md)
- [GUI-first implementation plan](docs/plan.md)
- [Harness contract](services/harness/README.md)
- [Server and orchestrator contract](services/server/README.md)

## Run on Windows 11 x64

Install stable Rust for MSVC, Visual Studio 2022 C++ Build Tools (x64/x86) and the Windows 11 SDK 10.0.26100.0. GPUI compiles its DirectX shaders with the SDK's `fxc.exe` in release builds. For another SDK location, set `GPUI_FXC_PATH` to the full path to that executable. See [GPUI on Windows](https://gpui.rs/docs/platforms/windows/).

    cargo test --locked -p omni-session
    cargo run --locked --release -p omni-desktop

The native desktop uses GPUI 0.2.2 and [GPUI Component](https://docs.rs/gpui-component/0.5.1/gpui_component/input/) for editing. Its WebView feature is disabled. The simulator runs in memory. It replies to three example prompts and counts words for other messages. No live model, authentication, actual sharing or backend is connected. Closing the app discards every transcript and draft.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Search chat titles and commands, including samples and clear |
| ↑ / ↓, Enter, Esc | Navigate, choose or dismiss a command |
| Ctrl+N | Start a private chat |
| Alt+1 through Alt+9 | Switch to a chat by position |
| Enter / Shift+Enter | Send / insert a line break |

To check isolation, type a draft in Private notes and run the handover example. Switch to Shared project. The composer and history should be empty. Run the same example for the shared response, then switch back and check the draft and private reply. Clear chat removes only the active transcript. Below 900 logical pixels, use Ctrl+K to reach chats when the rail is hidden.

## License

[Zero-Clause BSD (0BSD)](LICENSE). Dependencies retain their respective licenses.
