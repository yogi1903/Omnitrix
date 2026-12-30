# Omnitrix Harness

## Live single-user worker

The desktop starts [worker.py](worker.py) over private stdin and stdout. The worker uses the pinned upstream Hermes Python agent directly. This gives the single-user client a streaming callback and an explicit registry of four base tools and up to twelve additional project tools. The Rust ACP compatibility probe below remains separately buildable. Neither the worker nor the probe imports GPUI. See [Windows setup](../../README.md) and [credits](../../THIRD_PARTY.md).

One JSON line represents one event. The desktop sends a turn with a monotonically increasing run ID, prompt and recent history. The worker returns status and delta events, then done or error. Each approval event names the operation and supplies a fresh random ticket for the exact arguments held by the worker. A decision must match both the active run and the pending ticket. Denial, timeout and cancellation prevent dispatch. Stop requests do not roll back completed effects. No approval survives a restart.

[local_runtime.py](local_runtime.py) launches a loopback-only llama.cpp process with an ephemeral bearer key. Hindsight starts on the first approved memory action and uses a separate process and database instance. The worker selects the private bank for ordinary chats and a separate bank per project, derived from the normalized absolute path and directory identity. Moving or replacing a folder creates a different scope. Existing personal memories stay in the original bank. A remote server should own that policy before adding other users. Use /ask to approve retrieval before the question goes to Hermes. The source list shows the retrieval set, which may include irrelevant facts. /memories accepts a text filter or --retired and returns up to 12 facts. Use /correct, /forget and /restore with a fact UUID. Retirement changes its state to invalidated and retains history. These maintenance commands are unavailable to the model.

## Personal assistant

See [personal workflows](../../docs/personal-assistant.md). In private chats the worker registers the organizer and integrations alongside the base tools. Personal commands use the approval gate even after changing project permissions. A private chat uses no project root. Skill management and permission changes remain user commands. The worker checks the exact set of tools before every conversation, including the empty set for scheduled prompts.

The desktop sends a **watch** command when connecting. If an assistant database exists, the worker starts at desktop launch. Otherwise it starts on the first request. A timer thread sends **dashboard** snapshots on change. It wakes for due work, after turns, or at most every 30 seconds with schedules active. There is no polling when the schedule is empty. SQLite claims due occurrences and advances their schedules in the same transaction. Prompt jobs use the same serialized model queue as chat turns. Interruptions are recorded on restart without rerunning an uncertain prompt.

Integration calls run through the separate workspace Python environment over private pipes and a Windows job. Browser and parser dependencies are loaded on demand. Run the Python tests from this folder after setup. Set both environment flags to include guest builds and a real browser using synthetic HTML.

    $env:OMNI_TEST_BUILD = "1"
    $env:OMNI_TEST_BROWSER = "1"
    ../../target/workspace-env/Scripts/python.exe -m unittest test_worker test_project test_coding test_assistant

## Coding turns

Use **Ctrl+O** and select a local project. In natural language ask Hermes to find a failing test, change the relevant source and verify it. The tool timeline shows requests, decisions, progress and exit status. A project turn allows up to 16 agent iterations and has a 720-second agent budget. Stop interrupts generation and asks the worker to cancel the active operation. Inspect effects already completed before retrying.

### Permissions

The default is **/mode review**. Pick a mode from Ctrl+K or enter its command. A change to automatic access requires a separate approval. Grants are in memory, bound to a folder identity and held by the originating chat. A worker restart invalidates them. Disconnecting the folder clears the active grant. Returning to review takes effect immediately.

| Mode | Project reads and code analysis | Isolated builds and Bashkit | File edits | MCP, notes and memory |
| --- | --- | --- | --- | --- |
| review | Ask | Ask | Ask | Ask |
| read-only | Automatic | Ask | Blocked | MCP and mutations blocked, recall asks |
| ask | Automatic | Ask | Ask | Ask |
| trusted | Automatic | Automatic | Automatic | Ask |

Undo always asks and is blocked in read-only mode. Trusted mode can save real source changes including scripts that you may later run. Only enable it on a narrow, trusted project. Changes to the running harness and its primary Python environments still request review. Permission changes and undo are desktop commands, unavailable as model tools.

### Editing and recovery

Use **/edit** followed by a JSON array of up to 12 complete text files in existing directories. In review mode you see the combined diff before any of them change.

    /edit [{"path":"one.py","content":"n = 1\n"},{"path":"two.py","content":"from one import n\n"}]

[Checkpoints](checkpoints.py) store the original text and final text of each file in local SQLite. Repeated writes in a single turn share one checkpoint. The latest 30 edit turns are retained for each folder across chats and restarts. Checkpoints are plain local data under **%LOCALAPPDATA%\Omnitrix\checkpoints**. Clearing a chat leaves them intact. They can contain secrets.

**/undo** previews a reverse patch for the latest project edit turn. It restores edited files and removes files created by that turn only if their contents still match. It does not change Git history, the staging area, unrelated files, memory, notes or external effects. A later change to a touched file blocks recovery. Back up and reconcile those changes manually before retrying. The worker attempts a compensating rollback on batch failure, records pending work before writing, and refuses further edits on an interrupted checkpoint until recovery. Files are replaced individually. Concurrent editors, process crashes and disk failure can still require manual recovery. Keep a separate backup.

### Real builds

After [guest setup](../../scripts/setup-build.ps1), use **/build** followed by one Bash command. The Linux environment is independent of the Windows model runtime. Examples include `/build python3 -m unittest`, `/build cargo test --offline`, `/build npm test`, `/build pwsh -NoProfile -File tests.ps1` and `/build rg -n TODO`.

The [launcher](build.py) uses a fixed WSL2 distribution and unprivileged account. Bubblewrap creates fresh namespaces with read-only guest tool directories, private temporary filesystems and no Windows project mount. The [guest bootstrap](build_guest.py) restricts sockets to local Unix sockets and limits process count, file size, CPU and virtual address space. It materializes only the same bounded text snapshot as /run. Input travels over stdin. The shell gets no host environment. Commands run with pipefail. The guest deadline is 120 seconds, /work is limited to 2 GiB and captured output to 512 KiB. The timeline shows a rolling preview. Only the clipped result is returned. Guest files disappear after execution.

This is an offline Linux toolchain. It cannot test Windows GUI binaries or download missing crates and npm packages. Projects that need dependencies omitted by the snapshot can fail. Build scripts, test code and dependencies must still be trusted. Do not rely on this setup to contain hostile native code. No fallback to host execution is provided.

### Navigation and context

- **/search text** performs literal case-insensitive search. **/symbols name** and **/symbols** use Tree-sitter to locate definitions. Try `/symbols in:src *` or **/search in:src parse** to narrow a large project to one subtree. These scans use the same snapshot bounds and display up to 120 results.
- **/lines file#10-50** reads a numbered range of up to 200 lines. **/check file** reports syntax issues for Rust, Python, JavaScript, TypeScript, TSX and JSON. Python also gets isolated Ruff diagnostics on stdin. Use the build command for compiler and type errors.
- The desktop sends up to 12 completed exchanges within a 32,000-byte history budget. It preserves both ends of oversized messages, marks omissions, skips permission commands and excludes activity records. Review a handover with Ctrl+H for longer work. Model context does not confer permission to run tools.

## Project tools

Ctrl+O creates a separate chat for a local folder. The desktop saves its path with the transcript and sends it on each turn. Ctrl+K → Disconnect project folder removes access for subsequent turns. Previous messages and quoted content remain in history. The worker checks the exact exposed tool set before inference. The model cannot pass an alternative root to a tool.

- **/ls [folder]** and **/read path** accept relative paths. The policy rejects dot-prefixed components, traversal, common credential and build paths, device names, reparse points, alternate streams and hard-linked files. Text must be UTF-8, at most 128 KiB. Results are capped at 24,000 characters. Use local folders on a trusted drive. Filename rules cannot identify every secret, and ignored or untracked files can be included.
- **/write path** followed by a newline and complete text previews the change locally when review is required. The worker reads the original to prepare the preview. Only the user sees the patch at this step. It rechecks the selected folder and existing file contents on approval. It writes up to 24,000 UTF-8 bytes into an existing directory. Create refuses overwrite. Replace uses a temporary file in the same directory. Avoid concurrent edits. The check and replacement are separate operations.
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

    ../../target/workspace-env/Scripts/python.exe -m unittest -v test_worker test_project test_coding test_assistant

Set `$env:OMNI_TEST_BUILD="1"` before running the tests to include the real WSL2 toolchain fixture. CI skips that fixture.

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
