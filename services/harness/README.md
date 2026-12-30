# Omnitrix Harness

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
