# Omnitrix

A native Windows workspace for a single user. The GPUI desktop connects to Hermes Agent, local Unsloth Qwen4 inference and a private Hindsight memory bank. Multi-user deployment remains a design goal.

- [Architecture and boundaries](docs/architecture.md)
- [Hindsight and the open-source component shortlist](docs/components.md)
- [Strands Harness vs Hermes on local Qwen4](docs/strands-vs-hermes.md)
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

## Personal assistant

Press **Ctrl+I** to open your private dashboard. It shows unread reminders, upcoming schedules, open tasks and saved skills. Press Esc to return. Use **Ctrl+K** to find commands and **Ctrl+J** for Hermes and personal skills. Personal actions use a private chat without a project. A project cannot grant automatic access to these tools.

Try these examples one at a time. The desktop shows the request for review before it runs.

    /todo Review the release notes
    /remind in 20m | Check the build
    /schedule weekdays 09:00 | Give me a different five-minute writing exercise
    /skill-save short-brief | Summarize {{input}} in three bullet points
    /use short-brief Your text here
    /agenda 7
    /browse https://example.com/

Keep Omnitrix open for on-time reminders. A missed schedule runs once when you return. Scheduled Hermes prompts have no tools, previous chat context or memory access. Website workflows use a separate headless browser. All desktop screens are native. Calendar files and unsent email drafts stay local. See the [assistant guide](docs/personal-assistant.md) for browser steps, schedules, privacy and file locations.

## Coding with Hermes

For offline builds, install WSL2 on Windows x64 and run the following once after local setup. It imports a dedicated **Omnitrix-Build** Alpine guest into **%LOCALAPPDATA%\OmnitrixBuild**, installs the build tools, disables drive automount and Windows interop for this guest, then restarts only this guest. If this is your first WSL distribution it may become your default. Repeat setup only when no build is running.

    pwsh -File scripts/setup-build.ps1

Press **Ctrl+O** and choose a narrow project folder. Try “Find the broken test, fix the implementation, then run the tests and report the result.” Watch the tool timeline. Use **Ctrl+K** to find permission modes and undo. The default is review for every action. For a trusted project, **/mode trusted** enables automatic edits and isolated builds after a separate confirmation. This can change real files. Start with a clean working tree or a backup.

[Workspace guide and recovery limits](services/harness/README.md#coding-turns) · [FOSS credits](THIRD_PARTY.md#coding-workspace)

## Using Omnitrix

Type a message and press Enter. A single local worker streams one reply at a time. The first turn loads the model. The worker releases the model and memory services after five idle minutes. Use **Stop** or **Ctrl+.** to interrupt generation. A previously approved action can finish even after cancellation. During a run the chat remains selected. Select **Copy** beside a message to reuse it.

| Command or key | Action |
| --- | --- |
| Ctrl+O | Choose a project in a new chat. Use Ctrl+K to disconnect it |
| /ls or /read README.md | Review a listing or a small UTF-8 file |
| /write hello.txt | Use Shift+Enter and add the full new text. Review the patch before saving |
| /mode read-only, /mode ask, /mode trusted or /mode review | Change permissions for this project chat |
| /symbols or /symbols Parser | Look up source definitions |
| /search parse_config | Find literal matches with locations |
| /lines src/main.rs#20-60 | Read a numbered range |
| /check demo.py | Run syntax diagnostics and Python lint |
| /edit [{"path":"demo.py","content":"print(42)"}] | Review a batch of up to 12 file replacements |
| /undo | Preview restoring the last edit turn in this project |
| /build cargo test | Run offline Linux commands on a fresh snapshot |
| /run ls -la | Run Bashkit on a disposable text copy of the folder |
| /diff or /diff --cached | Compare working files to index or index to HEAD |
| /mcp | Discover the bundled read-only MCP server |
| /ask What units do I prefer? | Approve recall and ask Qwen4 with the retrieved facts attached as sources |
| /memories or /memories --retired | Browse recent facts with IDs, including retired facts on request |
| /correct ID replacement text | Review a correction to one fact |
| /forget ID or /restore ID | Retire or reactivate a fact. Retirement retains its history |
| /remember I prefer metric units | Review and approve a private Hindsight write |
| /recall measurement preferences | Review a memory search and see matching facts in chat |
| /note Follow up on the proposal | Append a line to the local notes file after approval |
| /time | Try a read-only tool approval |
| Ctrl+Y / Esc | Allow this request once / deny it |
| Ctrl+K | Find commands, chats, memory actions and credits |
| Ctrl+J | Browse seven bundled Hermes skills and your saved prompts |
| Ctrl+H | Review a handover into a new chat |
| Ctrl+Enter / Esc | Apply or discard the review |
| Ctrl+N / Alt+1–9 | Create or switch chats |
| Enter / Shift+Enter | Send / insert a line break |

Hermes can request base tools plus the tools for the active chat. Review requests expire after two minutes. Memory maintenance is available only through explicit commands. Responses stream as text and render as native Markdown when complete. No WebView is required.

**Select a narrow, trusted project folder.** Use /build for offline Linux tests and /run for lightweight Bashkit commands. Both discard changes. Only workspace edits persist to the selected project. Only approve external MCP executables you trust with your Windows account. See [workspace limits and MCP configuration](services/harness/README.md#project-tools).

## Local data and limits

Submitted exchanges and titles are saved as plain JSON under **%LOCALAPPDATA%\Omnitrix\chats**. Drafts stay in memory. Interrupted exchanges are marked on disk and never replayed. Only recent completed context is sent to the local model. Ordinary chats use a private Hindsight bank. Each selected project gets a separate bank shared by chats for that folder. Checkpoints retain up to 30 edit turns per project under **%LOCALAPPDATA%\Omnitrix\checkpoints** and may include sensitive source text. There is no automatic capture. Recalled information becomes part of that chat. Clearing a chat removes its local transcript and title, and leaves Hindsight, notes, runtime logs and the Hermes profile intact. Review handovers for sensitive details before copying or sending them.

The same app folder holds **assistant.sqlite3**, **Calendars**, **Drafts**, **notes.txt**, the dedicated Hermes profile and local service logs. Hindsight uses a separate pg0 PostgreSQL instance called **omnitrix**. Do not share this Windows account with another user. Service ports 18471 and 18472 are loopback only. No provider login or cloud fallback is configured. The optional [Rust ACP probe](services/harness/README.md) is independent of the live Python worker.

## Licence and attribution

Original Omnitrix work uses [Zero-Clause BSD (0BSD)](LICENSE). The [Hermes skills and adapted compaction logic](third_party/hermes/README.md) retain the [MIT licence and notice](third_party/hermes/LICENSE). Thanks to Nous Research, Ben Barclay (benbarclay), and the Hermes Agent contributors. Open **Ctrl+K → Open-source credits, licences and notices** to read the credits offline. Dependencies retain their respective licences.
