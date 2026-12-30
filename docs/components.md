# Open-source components for Omnitrix

The single-user desktop uses the [local Hermes worker](../services/harness/README.md), Unsloth Qwen4 through llama.cpp and Hindsight OSS. Other backend components remain candidates for multi-user deployment. The [HAPI and ACP with DBOS comparison](backend-comparison.md) records the earlier measurements and trade-offs.

The [Strands and Hermes comparison](strands-vs-hermes.md) includes local Qwen4 measurements and approval tests. The [project tools](../services/harness/README.md#project-tools) use Bashkit, Dulwich and the official MCP SDK independently of the agent loop.

## Shortlist for a two-person pilot

| Responsibility | First candidate | What remains in Omnitrix |
| --- | --- | --- |
| Agent conversations | [ACP Rust SDK](https://github.com/agentclientprotocol/rust-sdk), [codex-acp](https://github.com/agentclientprotocol/codex-acp) and [claude-agent-acp](https://github.com/agentclientprotocol/claude-agent-acp) | Pair the host, isolate each user, bind the workspace, enforce decisions and spool events locally. |
| Durable orchestration | [DBOS Transact for Rust](https://github.com/dbos-inc/dbos-transact-rust) embedded in the server | Decide which account and machine may run each turn. Validate each approval and reconcile uncertain actions. |
| Server | [Axum](https://github.com/tokio-rs/axum), [tonic](https://github.com/grpc/grpc-rust), [SQLx](https://github.com/transact-rs/sqlx) and [PostgreSQL](https://www.postgresql.org/) | Expose the versioned RPCs, enforce membership and maintain a replayable session log. SQLx also supports the harness's local SQLite spool. |
| Sign-in | Existing OpenID Connect provider or [Pocket ID](https://github.com/pocket-id/pocket-id) for self-hosted passkeys | Map people to projects and separately enrolled devices. Agent logins remain with the agent. |
| Memory and MCP | [Hindsight](https://github.com/hindsightai/hindsight) behind the server, [RMCP](https://github.com/modelcontextprotocol/rust-sdk) for the scoped tool surface | Decide what can be published, retain approval history and filter recall by authorised scope. |

## Agent integration

The standalone ACP probe remains available. The desktop embeds [seven credited skills and adapted excerpt logic](../third_party/hermes/README.md) and starts a separate Python worker for live turns. A private profile isolates the pilot from other Hermes installations. Memory access is explicit and scoped to one bank. Route future shared memory writes through the server's Hindsight policy.

ACP connects an agent to its local client. The Omnitrix harness acts as that client. Keep the outbound harness-to-server protocol separate so a desktop disconnect cannot terminate the agent. Probe the installed adapter for permission, cancellation, resume and usage support. If a required permission check is unavailable, disable that operation.

Start with Codex. The current codex-acp adapter translates to the [Codex App Server](https://developers.openai.com/blog/codex-as-a-platform). Compare a direct connection if ACP loses a required event. Do not maintain both paths without a demonstrated gap.

The Claude adapter uses the Claude Agent SDK. Its open-source license does not confer access to Claude or cover Claude Code itself. [Anthropic's guidance](https://code.claude.com/docs/en/legal-and-compliance) distinguishes end users signing into unmodified Claude Code from third-party applications routing requests with subscription credentials. Test the permitted integration and billing path separately. Leave an unsupported route disabled. No paid API fallback.

## Orchestration and recovery

The [Rust DBOS SDK](https://docs.rs/dbos/latest/dbos/) runs against PostgreSQL and supports durable waits. Its reviewed 0.7 release is pre-1.0. Start with the upstream crash-recovery example and pin the tested version in the server prototype. Use opaque IDs in checkpoints. Keep sensitive payloads in the access-controlled application tables.

1. Commit the turn, run and outbox record together. Start the workflow with the run ID as its stable identity.
2. Dispatch only to the selected harness. Persist a local command receipt before starting the child. Fence stale leases and deduplicate commands across reconnects.
3. Persist approval decisions once in the server ledger. Wake the workflow and revalidate the actor, scope, action digest, lease and expiry before execution.
4. If the harness loses contact after an external action, reconcile the result. Mark unresolved outcomes `needs_review`. A recovered workflow cannot guarantee that a command is safe to repeat.

If DBOS adds too much operational complexity for one dispatch and one approval, test [PGMQ](https://pgmq.github.io/pgmq/) instead. It reuses PostgreSQL for queue delivery and can redeliver when visibility expires. Omnitrix would own the workflow state transitions. Avoid running both.

## Alternatives worth comparing

- [HAPI](https://github.com/tiann/hapi) is the closest ready-made hub and runner. [Remote permissions and session resume](https://hapi.run/docs/guide/agents) make it a useful baseline. Its [namespace model](https://hapi.run/docs/guide/namespace) uses a common base token and separates users' machines and sessions. Test private isolation and selective sharing before adopting it. Review its AGPL-3.0 terms before adapting or distributing code.
- [OpenAI Symphony](https://github.com/openai/symphony) is a reference for assigning tracked issues to isolated agent workspaces. Revisit it for unattended issue processing.
- [Loco](https://loco.rs/) offers a Rust server scaffold with authentication, background jobs and SeaORM. Compare it if generated account and administrative endpoints become a larger part of the server. Avoid introducing a second ORM or job system alongside the selected stack.

## First test after the GUI milestones

Use two fake harnesses and a simulated approval. Disconnect the desktop, restart the server during the wait, reconnect from another client and submit the same approval twice. Verify one recorded decision, one execution on the original machine and one ordered transcript. Repeat with a lost completion acknowledgement and with revoked membership. No live agent credentials are needed.
