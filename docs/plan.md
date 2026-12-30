# Implementation plan · GUI first

The [single-user MVP](../README.md) has replaced the initial simulator with a local Hermes worker. It uses Unsloth Qwen4 on CUDA, atomic local chat files, four individually approved tools and a private Hindsight bank. Unit tests run without model credentials or GPU hardware. The milestones below retain the original multi-user roadmap.

See the [Windows desktop verification record](windows-check.md) for the first local release, measured results and remaining checks.

## G0 · Windows shell (initial source spike)

Build on Windows 11 x64 with stable MSVC Rust. Verify the pinned GPUI dependency, commit the resolved lockfile and add a Windows build job. Exercise the two fixture sessions described in the README. Check focus, resize, text clarity at 100%, 150% and 200% scaling, integrated GPU and remote desktop. Record failures before expanding the shell. Evaluate Slint only if GPUI cannot meet accessibility, packaging or performance requirements.

## G1 · Interactive desktop

1. Add a compact left rail with project switcher, new chat, recent sessions and search. Centre the transcript at a comfortable reading width. Keep the account alias, execution host, privacy scope and connectivity visible in the header. Collapse the rail below 900 logical pixels.
2. Add a multiline composer with IME, selection, clipboard, undo, draft retention per session, Enter to send and Shift+Enter for newline. Ctrl+K opens commands, Ctrl+N creates a private chat and Escape dismisses overlays. A separate Stop action cancels execution. Closing a window must leave a run alive.
3. Introduce a transport trait and deterministic replay fixtures for text, code, tool progress, approval, cancellation, quota exhaustion and disconnect. Model UI state as events applied to a session. Keep in-progress Markdown plain until complete blocks stabilize. Virtualise long lists. Preserve scroll anchor while reading history.
4. Add an optional context drawer with memory sources, pending proposals and handover preview. Switching accounts shows exactly what will leave the current provider. Display unknown usage as unknown. Never infer remaining tokens.
5. Add light, dark and high-contrast themes. Check Narrator, keyboard-only operation, visible focus, reduced motion, long paths and mixed English/Telugu input. Avoid colour-only state indicators.

Exit test: start a simulated turn, interrupt, reconnect, approve once and fork to a new provider. Confirm no duplicated text, lost draft or private snippet in a shared preview. Capture a Windows demo and accessibility results before connecting live agents.

## G2 · Performance gate

On a recorded reference laptop run 30 cold launches, measure process start to first usable frame, private working set after 60 seconds idle and CPU over five idle minutes. Replay 10,000 messages at 100 deltas per second. Report median and p95 input-to-frame, dropped frames, GPU memory and binary size. Initial goals are under 500 ms startup, 100 MB idle client memory, 0.5% idle CPU and 16 ms interaction latency. Test 120 Hz separately with an 8.3 ms frame budget. These are targets. Separate agent processes from UI metrics.

## S1 · Server and harness contract

Freeze protobuf v1 fixtures. Build the server with migrations, two test identities, revocable device pairing and a fake runner. Build the harness against a fake server. Replace the desktop simulator with the same protocol client behind a feature flag. Kill each process during streaming and verify ordered recovery. Replay a duplicate submission and ensure one process starts. Cut connectivity during an external action and ensure it cannot execute twice.

## S2 · Subscription pilot

Test Claude Code and Codex separately with each owner's authorised login in an isolated checkout. Verify sign-in, supported structured streaming, permission prompts, cancellation, resume, expired login and quota reporting. Record billing evidence and supported versions. Stop on unexpected charges or unavailable approval controls. Add Google only after the same checks. Keep unsupported adapters disabled. Demonstrate a reviewed Claude-to-Codex handover without forwarding credentials.

## M1 · Two-user memory

Use Hindsight OSS behind the server's memory interface. Test the interface with a fake before deploying Hindsight. Measure RAM, inference cost and recall latency separately from the desktop. Connect standalone Claude Code and Codex to the scoped Omnitrix MCP endpoint. Publish a reviewed project decision with user A and recall it as B. Seed a unique private phrase and assert it never appears in B's search results, snippets, counts, history, exports or revoked-session streams.

Test unauthorised tenant and bank selection, revocation during recall, duplicate and out-of-order updates, deletion of derived facts and a Hindsight outage. Verify ordinary chat still works when memory is unavailable. Correct a decision and verify the latest recall and historical Omnitrix revisions separately. Restore an export into an empty instance and compare counts and hashes.

## C1 · Other clients and release

Build Ratatui against the same event fixtures. Verify attach, detach, cancel, approval and provider switching with keyboard only. Add native Android with Kotlin/Compose, biometric unlock, resumable streams and notifications without message bodies. Start a run on Windows, approve on Android and review in the TUI. Sign release artifacts, stage migrations on a restored copy, test rollback with the previous client and revoke a lost device before the two-user pilot.
