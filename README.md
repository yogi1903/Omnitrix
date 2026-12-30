# Omnitrix

A native Windows workspace for a single user. The GPUI desktop connects to Hermes Agent, local Unsloth Qwen4 inference and a private Hindsight memory bank. Multi-user deployment remains a design goal.

- [Architecture and boundaries](docs/architecture.md)
- [Hindsight and the open-source component shortlist](docs/components.md)
- [GUI-first implementation plan](docs/plan.md)
- [Harness contract](services/harness/README.md)
- [Server and orchestrator contract](services/server/README.md)
- [Open-source credits and licences](THIRD_PARTY.md)

## Run on Windows 11 x64

Install stable Rust for MSVC, Visual Studio 2022 C++ Build Tools (x64/x86) and the Windows 11 SDK 10.0.26100.0. GPUI compiles its DirectX shaders with the SDK's `fxc.exe` in release builds. For another SDK location, set `GPUI_FXC_PATH` to the full path to that executable. See [GPUI on Windows](https://gpui.rs/docs/platforms/windows/).

For a new checkout, install Git, PowerShell 7 and [uv](https://docs.astral.sh/uv/). This configuration targets an NVIDIA RTX 5070 Ti with 16 GB VRAM, a compatible CUDA driver and 32 GB system RAM. Reserve at least 45 GB of free space. The two model files total 24.52 GB on disk. CUDA is a proprietary runtime. See [component credits](THIRD_PARTY.md).

    pwsh -File scripts/setup-local.ps1
    .\target\release\omni-desktop.exe

Setup keeps runtimes and weights in **target**. Cargo clean removes those files. Rerun setup after cleaning or moving the checkout. The executable uses the checkout path recorded during compilation. The app starts services on demand and the first memory request downloads embedding and reranking models. The desktop uses GPUI and GPUI Component with WebView disabled.

## Using Omnitrix

Type a message and press Enter. A single local worker streams one reply at a time. The first turn loads the model. The worker releases the model and memory services after five idle minutes. Use **Stop** or **Ctrl+.** to interrupt generation. A previously approved action can finish even after cancellation. During a run the chat remains selected. Select **Copy** beside a message to reuse it.

| Command or key | Action |
| --- | --- |
| /remember I prefer metric units | Review and approve a private Hindsight write |
| /recall measurement preferences | Review a memory search and see matching facts in chat |
| /note Follow up on the proposal | Append a line to the local notes file after approval |
| /time | Try a read-only tool approval |
| Ctrl+Y / Esc | Allow this request once / deny it |
| Ctrl+K | Find commands, chats, memory actions and credits |
| Ctrl+J | Browse seven Hermes skills as editable instructions |
| Ctrl+H | Review a handover into a new chat |
| Ctrl+Enter / Esc | Apply or discard the review |
| Ctrl+N / Alt+1–9 | Create or switch chats |
| Enter / Shift+Enter | Send / insert a line break |

The same four tools are available to Hermes in natural language. Each request displays its arguments and expires after two minutes. The assistant has no general terminal, arbitrary file editing, web or mail tool. Skills that describe those tools can be used as instructions only.

## Local data and limits

Submitted exchanges and titles are saved as plain JSON under **%LOCALAPPDATA%\Omnitrix\chats**. Drafts stay in memory. Interrupted exchanges are marked on disk and never replayed. Only recent completed context is sent to the local model. The app uses one private Hindsight bank across conversations. There is no automatic capture. Recalled information becomes part of that chat. Clearing a chat removes its local transcript and title, and leaves Hindsight, notes, runtime logs and the Hermes profile intact. Review handovers for sensitive details before copying or sending them.

The same app folder holds **notes.txt**, the dedicated Hermes profile and local service logs. Hindsight uses a separate pg0 PostgreSQL instance called **omnitrix**. Do not share this Windows account with another user. Service ports 18471 and 18472 are loopback only. No provider login or cloud fallback is configured. The optional [Rust ACP probe](services/harness/README.md) is independent of the live Python worker.

## Licence and attribution

Original Omnitrix work uses [Zero-Clause BSD (0BSD)](LICENSE). The [Hermes skills and adapted compaction logic](third_party/hermes/README.md) retain the [MIT licence and notice](third_party/hermes/LICENSE). Thanks to Nous Research, Ben Barclay (benbarclay), and the Hermes Agent contributors. Open **Ctrl+K → Hermes credits, licence and notices** to read the credits offline. Dependencies retain their respective licences.
