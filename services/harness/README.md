# Omnitrix Harness · planned independent executable

Run one process per OS user and trust boundary. Pair with a single-use code, obtain a revocable device identity and open an outbound authenticated stream. Advertise protocol range, adapter versions, account aliases, allowed workspace IDs and capabilities. Retain credentials exclusively in the provider's supported local store. Bind each run to an approved workspace root and deny symlink escapes.

Adapter surface: probe, start, resume, send, cancel, decide and observe. Prefer supported structured interfaces. Validate each provider's permitted subscription path with a live, read-only test before enabling it. Disable unsupported options. Never scrape browser cookies, pool identities, rotate accounts on quota errors or fall back to a paid API silently.

Persist run ID, lease epoch, local sequence, provider thread reference and pending events in restricted SQLite. Deduplicate commands before starting a process. On connection loss spool up to a configured limit, then pause or safely interrupt. Block new side effects until reconnected. Replay unacknowledged events on reconnect. If execution outcome is uncertain report needs_review. Do not replay the operation.

Test with a scripted subprocess that emits split UTF-8, duplicate events, stderr, a tool request, cancellation and abrupt exit. The harness must also pass against a fake server with no GUI installed.
