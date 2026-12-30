# Omnitrix

A native workspace for two people using their own AI subscriptions. Start with the Windows GUI. The terminal and Android apps will speak the same client protocol.

- [Architecture and boundaries](docs/architecture.md)
- [Hindsight and the open-source component shortlist](docs/components.md)
- [GUI-first implementation plan](docs/plan.md)
- [Harness contract](services/harness/README.md)
- [Server and orchestrator contract](services/server/README.md)
- [Open-source credits and licences](THIRD_PARTY.md)

## Run on Windows 11 x64

Install stable Rust for MSVC, Visual Studio 2022 C++ Build Tools (x64/x86) and the Windows 11 SDK 10.0.26100.0. GPUI compiles its DirectX shaders with the SDK's `fxc.exe` in release builds. For another SDK location, set `GPUI_FXC_PATH` to the full path to that executable. See [GPUI on Windows](https://gpui.rs/docs/platforms/windows/).

    cargo test --locked -p omni-session
    cargo run --locked --release -p omni-desktop

The native desktop uses GPUI 0.2.2 and [GPUI Component](https://docs.rs/gpui-component/0.5.1/gpui_component/input/) for editing. Its WebView feature is disabled. The simulator runs in memory. It replies to three example prompts and counts words for other messages. No live model, authentication, actual sharing or backend is connected. Closing the app discards every transcript and draft.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Search chat titles and commands, including samples and clear |
| Ctrl+J | Browse seven Hermes skills and open one for editing |
| Ctrl+H | Review a handover after sending a message |
| Ctrl+Enter / Esc | Apply the review to an unsent draft / discard the review |
| ↑ / ↓, Enter, Esc | Navigate, choose or dismiss a command |
| Ctrl+N | Start a private chat |
| Alt+1 through Alt+9 | Switch to a chat by position |
| Enter / Shift+Enter | Send / insert a line break |

To check isolation, type a draft in Private notes and run the handover example. Switch to Shared project. The composer and history should be empty. Run the same example for the shared response, then switch back and check the draft and private reply. Clear chat removes only the active transcript. Below 900 logical pixels, use Ctrl+K to reach chats when the rail is hidden.

## Hermes Agent

Choose a skill to review its Markdown instructions. Applying it inserts text at the cursor in the current draft. The simulator cannot access mail, run tools or schedule monitoring. A handover takes the first and most recent exchanges from the current transcript, skips unsent drafts, and opens a new chat with the same scope after review. Excerpts are limited to 4,096 Unicode characters in total. Check for sensitive information yourself. The line filter only recognises common patterns.

The [standalone ACP probe](services/harness/README.md) can check a separately installed Hermes Agent. The desktop needs neither Hermes nor Python. Hindsight remains the planned memory service. No background capture is enabled.

## Licence and attribution

Original Omnitrix work uses [Zero-Clause BSD (0BSD)](LICENSE). The [Hermes skills and adapted compaction logic](third_party/hermes/README.md) retain the [MIT licence and notice](third_party/hermes/LICENSE). Thanks to Nous Research, Ben Barclay (benbarclay), and the Hermes Agent contributors. Open **Ctrl+K → Hermes credits, licence and notices** to read the credits offline. Dependencies retain their respective licences.
