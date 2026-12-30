# HAPI or ACP with DBOS for Omnitrix?

For the planned two-person workspace, **prototype ACP v1 inside each user's harness and DBOS inside the server**. Use one PostgreSQL deployment with separate roles and databases for the application and Hindsight. Keep the native client independent of both choices. The benchmark ran separately from the desktop.

**HAPI wins** if users only share reviewed knowledge through Hindsight while each keeps their own sessions and controls their own machine. Its [native client contract](https://hapi.run/docs/api/client-contract/) lets GPUI consume REST and server-sent events without a browser. Keep the upstream hub and runners unmodified in that scenario. For strong separation, consider independent hubs with distinct credentials.

## Why the scope matters

Suppose one person lets a partner read a project conversation. The partner should see that conversation and approved project memories while the owner's private notes, machine controls and execution approvals stay private. After revocation, new events and memory reads must stop.

- [HAPI namespaces](https://hapi.run/docs/guide/namespace) separate sessions and machines using a common base token plus a namespace. They do not express the project membership and approval roles above. HAPI's [Codex shared sessions](https://hapi.run/docs/guide/codex-shared-sessions) connect different interfaces to one execution. [Peer sessions](https://hapi.run/docs/guide/peer-sessions) operate within a namespace. Neither documents a per-project grant between separate people.
- [ACP](https://github.com/agentclientprotocol/rust-sdk) is an agent protocol. [DBOS](https://docs.rs/dbos/0.7.0/dbos/) provides durable workflows. Omnitrix must still implement the user and device model, project permissions, ordered log, reconnects and local command receipts. These can enforce the same policy on agent actions and Hindsight access.
- HAPI already has [adapters and remote controls](https://hapi.run/docs/guide/agents), including ACP for several agents. It uses dedicated integrations for Claude Code and Codex. A Rust implementation should verify each adapter's behavior and billing path before relying on parity.
- HAPI's [SSE resume contract](https://hapi.run/docs/api/client-contract/sse) handles reconnects and tells clients to refresh state after a replay gap or hub restart. [DBOS recovery](https://docs.dbos.dev/rust/tutorials/workflow-tutorial) resumes workflow steps. Omnitrix still needs client resynchronization and a durable event log. These are different recovery problems.

## Local measurements, 30 December 2026

On Windows 11 x64, used the [HAPI 0.37.5](https://github.com/tiann/hapi/releases/tag/v0.37.5) Windows release with SQLite and relay disabled. Built a minimal Rust release executable with Axum 0.8.9, ACP SDK 5.10.0 and DBOS 0.7.0. Used an isolated PostgreSQL 17.12 cluster with 32 MiB shared buffers and a 30-connection limit. All requests used loopback. No provider login, real repository, model inference, Hindsight or GPUI process was part of the measurements.

| Operation | Samples | Median | p95 |
| --- | ---: | ---: | ---: |
| HAPI HTTP health | 100 | 0.433 ms | 0.570 ms |
| Minimal Axum HTTP health with DBOS running | 100 | 0.103 ms | 0.129 ms |
| HAPI authenticated empty session list, namespace A | 100 | 0.567 ms | 0.731 ms |
| HAPI authenticated empty session list, namespace B | 100 | 0.544 ms | 0.687 ms |
| ACP v1 stdio prompt to a warm local mock agent | 200 | 0.148 ms | 0.198 ms |
| DBOS workflow with two steps, ready event and immediate approval | 50 | 5.014 ms | 9.895 ms |

Only the health probes cover similar operations, and the response payloads differ. The 0.33 ms median gap offers little reason to select either system. The remaining rows characterize individual components. These times cannot be added or used to predict model latency, throughput or frame times. Each HTTP route used ten warmups and sequential requests over a reused HTTP client. The ACP fixture received 256 characters and immediately ended the turn after ten warmups. DBOS used five warmups.

### Idle resources

After five seconds of settling, the hub, pilot and database were sampled concurrently for 60 seconds. CPU is total process time consumed over that minute. Memory is a single Windows private working set reading at the end, excluding shared pages.

| Process group | Private working set | CPU time |
| --- | ---: | ---: |
| HAPI hub and embedded SQLite | 43.81 MiB | 78 ms |
| Minimal Rust server running DBOS, ACP inactive | 1.98 MiB | 94 ms |
| PostgreSQL, 12 processes | 35.35 MiB | 94 ms |
| Rust plus dedicated PostgreSQL | 37.33 MiB | 188 ms |

The HAPI binary was 178.4 MiB and the Rust probe was 16.0 MiB, excluding PostgreSQL. HAPI ships an application with far more functionality. The Rust idle endpoint has no users, ACLs, agent supervisor, session API, approval ledger or live streams. Neither idle measurement included runners or active agent processes. The figures do not establish a production memory winner. PostgreSQL can also serve Hindsight using a separate database and role, so the incremental cost on a shared host needs measurement.

### Recovery experiment

The pilot checkpointed a synthetic dispatch and published a ready event. The test process exited abruptly while awaiting approval. A new process recovered that workflow using the same version and database. Sending two positive messages produced one marker before the wait and one after it. This tests a crash at the wait boundary only. An external effect could still complete before the database records it. Keep command receipts, reconcile ambiguous outcomes and never use a repeated message as proof of authorization. HAPI received normal authenticated session list requests in two test namespaces. No equivalent in-flight HAPI approval crash or cross-user access test was performed.

## Maintenance and decision gate

HAPI minimizes code ownership while its model fits. Pin compatible hub, CLI and agent versions, handle SSE gaps and review [AGPL-3.0-only terms](https://hapi.run/docs/guide/faq) before a fork. Maintaining a private authorization fork would sacrifice much of that benefit.

The Rust option fits the existing toolchain but requires more implementation and ongoing testing. The [ACP SDK](https://github.com/agentclientprotocol/rust-sdk) is Apache-2.0 and [DBOS Rust](https://github.com/dbos-inc/dbos-transact-rust) is MIT. DBOS Rust 0.7 is pre-1.0. Pin versions, use stable ACP v1 features, keep workflows versioned, and test upgrades against outstanding approvals. Audit each agent and adapter separately.

Before committing to production, replay the same scripted agent on the target Linux VPS with two isolated runners, two active clients and the same Hindsight workload. Compare process-tree memory, CPU, time to first visible text, reconnect gaps and duplicate effects. Revoke a project reader mid-stream and verify they cannot observe later updates or approve an action. Retain the simpler HAPI design if project-level execution sharing is dropped.
