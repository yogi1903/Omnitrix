# Omnitrix Harness

## Live single-user worker

The desktop starts [worker.py](worker.py) over private stdin and stdout. The worker uses the pinned upstream Hermes Python agent directly. This gives the single-user client a streaming callback and an explicit registry of four base tools and six additional tools in a project chat. The Rust ACP compatibility probe below remains separately buildable. Neither the worker nor the probe imports GPUI. See [Windows setup](../../README.md) and [credits](../../THIRD_PARTY.md).

One JSON line represents one event. The desktop sends a turn with a monotonically increasing run ID, prompt and recent history. The worker returns status and delta events, then done or error. Each approval event names the operation and supplies a fresh random ticket for the exact arguments held by the worker. A decision must match both the active run and the pending ticket. Denial, timeout and cancellation prevent dispatch. Stop requests do not roll back completed effects. No approval survives a restart.

[local_runtime.py](local_runtime.py) launches a loopback-only llama.cpp process with an ephemeral bearer key. Hindsight starts on the first approved memory action and uses a separate process and database instance. The bank is fixed in the worker. A remote server should own that policy before adding other users. Use /ask to approve retrieval before the question goes to Hermes. The source list shows the retrieval set, which may include irrelevant facts. /memories accepts a text filter or --retired and returns up to 12 facts. Use /correct, /forget and /restore with a fact UUID. Retirement changes its state to invalidated and retains history. These maintenance commands are unavailable to the model.

## Project tools

Ctrl+O creates a separate chat for a local folder. The desktop saves its path with the transcript and sends it on each turn. Ctrl+K → Disconnect project folder removes access for subsequent turns. Previous messages and quoted content remain in history. The worker checks the exact exposed tool set before inference. The model cannot pass an alternative root to a tool.

- **/ls [folder]** and **/read path** accept relative paths. The policy rejects dot-prefixed components, traversal, common credential and build paths, device names, reparse points, alternate streams and hard-linked files. Text must be UTF-8, at most 128 KiB. Results are capped at 24,000 characters. Use local folders on a trusted drive. Filename rules cannot identify every secret, and ignored or untracked files can be included.
- **/write path** followed by a newline and complete text previews the change locally before requesting approval. The worker reads the original to prepare the preview. Only the user sees the patch at this step. It rechecks the selected folder and existing file contents on approval. It writes up to 24,000 UTF-8 bytes into an existing directory. Create refuses overwrite. Replace uses a temporary file in the same directory. Avoid concurrent edits. The check and replacement are separate operations.
- **/run command** starts Bashkit in a short-lived process with a virtual /work filesystem. Each call can inspect all eligible text in a snapshot of up to 1,000 files and 8 MiB. Snapshots stop after 3,000 entries or skip deep directories. A partial snapshot may omit relevant files. No host filesystem mount, native shell, compiler, network access or write-back. The interpreter gets five seconds. Windows job limits restrict terminal and diff workers to one process and 512 MiB each. These controls provide an application sandbox for trusted projects. They do not isolate hostile repositories like a VM.
- **/diff [file]** shows working text against the index. Supply an explicit untracked path to see a new file. **/diff --cached [file]** shows staged changes against HEAD. Dulwich reads a local .git directory without invoking Git hooks or filters. Binary data, excluded paths, mode-only changes, CRLF-only changes, submodules, linked worktrees and alternate stores are outside this preview. Use Git itself before committing.
- **/mcp** lists the bundled read-only workspace server. Try `/mcp workspace read_file {"path":"README.md"}` or `/mcp workspace changes {"staged":true}`. Discovery and invocation each launch a fresh stdio session. No remote transports, persistent connections or authentication flows are configured.

### Optional trusted MCP programs

Configure aliases in **%LOCALAPPDATA%\Omnitrix\mcp_servers.json**. For example, substitute a known local server in this file.

```json
{"reference":{"command":"C:\\Tools\\reference-server.exe","args":["--stdio"]}}
```

Use **/mcp reference** to inspect tools, then **/mcp reference tool_name {}** with the advertised arguments. Approving either launches the configured executable under your Windows account. It can access host files and the network. Review the path, arguments and tool input. A Windows job cleans up child processes on worker exit but cannot reverse external actions. The bundled workspace server needs no configuration.

Run the offline tests after setup from this directory.

    ../../target/workspace-env/Scripts/python.exe -m unittest -v test_worker test_project

## Optional Hermes ACP probe

Build and run this standalone Rust workspace from the repository root with a trusted local [Hermes Agent](https://github.com/NousResearch/hermes-agent) installation that includes the ACP extra.

    cargo test --locked --manifest-path services/harness/Cargo.toml
    cargo run --locked --manifest-path services/harness/Cargo.toml -- probe-hermes "C:\path\to\.venv\Scripts\hermes-acp.exe"

The [ACP Rust SDK](https://github.com/agentclientprotocol/rust-sdk) negotiates ACP v1 over stdio. The probe sends only an initialization request and prints the reported version, session loading, image and embedded context capabilities. It creates no chat, supplies no tool handlers and sends no prompt. It uses an empty temporary working directory and profile, clears inherited environment variables, restores a small OS allowlist, and limits the handshake to 45 seconds. The program still runs with the caller's OS permissions. Only run an executable you trust. The reported agent name is a compatibility check and cannot authenticate an executable.

Tested on Windows against [revision 69d903e](../../third_party/hermes/README.md) with ACP SDK 5.10.0. The unstamped source checkout advertised version `0.0.0` and all three capabilities. Session loading and model inference have not been exercised. The optional Python runtime is separate from both Rust build graphs.

## Planned run protocol

Run one process per OS user and trust boundary. Pair with a single-use code, obtain a revocable device identity and open an outbound authenticated stream. Advertise protocol range, adapter versions, account aliases, allowed workspace IDs and capabilities. Retain credentials exclusively in the provider's supported local store. Bind each run to an approved workspace root and deny symlink escapes.

Adapter surface: probe, start, resume, send, cancel, decide and observe. Prefer supported structured interfaces. Validate each provider's permitted subscription path with a live, read-only test before enabling it. Disable unsupported options. Never scrape browser cookies, pool identities, rotate accounts on quota errors or fall back to a paid API silently.

Persist run ID, lease epoch, local sequence, provider thread reference and pending events in restricted SQLite. Deduplicate commands before starting a process. On connection loss spool up to a configured limit, then pause or safely interrupt. Block new side effects until reconnected. Replay unacknowledged events on reconnect. If execution outcome is uncertain report needs_review. Do not replay the operation.

Test with a scripted subprocess that emits split UTF-8, duplicate events, stderr, a tool request, cancellation and abrupt exit. The harness must also pass against a fake server with no GUI installed.
