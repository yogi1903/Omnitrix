# Omnitrix architecture · proposed v1

## Open-source reuse

Evaluate existing free and open-source software first for **every component**, including developer tools and deployment. Prefer a maintained library, executable or service with a narrow integration point. Check its license and redistribution obligations, security history, update path, resource use and offline behaviour. Record the reason for custom infrastructure when an existing option falls short.

* Desktop uses GPUI and GPUI Component for native rendering and text editing. Keep browser features disabled. Evaluate Ratatui and Compose for the other clients.
* Harness adapters should reuse supported agent CLIs or SDKs, OS credential stores and existing sandbox tools. Keep credentials and execution local to the harness.
* Server candidates include tonic and Prost for RPC, Axum for HTTP, an existing MCP SDK, and PostgreSQL for transactions, search and access control. Measure retrieval before adding pgvector.
* Keep integrations behind their owning component's boundary. Test the shared contracts with deterministic fixtures, and preserve independent builds and releases.

## Ownership

One repository keeps contracts and compatibility tests together. Release desktop, harness and server independently. The orchestrator is a module inside the server. Two users do not warrant a separate queue cluster or scheduling service.

| Component | Owns | Must never own |
|---|---|---|
| Native client | Window, drafts, local view cache, rendering, approval UI | Provider tokens, durable execution |
| Omnitrix Server | Identity, ACLs, projects, session log, scheduling, approval ledger, memory, MCP | Provider credentials or shell execution |
| Omnitrix Harness | One user's authorised agent processes, local checkout, sandbox, credential references, event spool | Cross-user routing or memory policy |

## Deployment

Start with a small Linux VPS running the Rust server, PostgreSQL with pgvector and two separately sandboxed harnesses. Each harness uses a different unprivileged OS identity, private state directory and workspace. Never mount the host container socket. Only expose the authenticated gateway over TLS. Keep PostgreSQL private. Use a private network for the initial pilot. External hosted MCP clients may require a separately reachable HTTPS endpoint with OAuth. Enable that only when needed.

A Windows workstation may run an additional outbound-only harness for local repositories. Show the machine name and working directory before execution. If the workstation sleeps, its runs become disconnected. Never move a run automatically to the VPS. For phone use while the PC is off, explicitly select a VPS workspace.

Use Rust/Tokio and tonic with versioned protobuf contracts. Use Axum for health and MCP HTTP endpoints. Serve desktop and Ratatui from a common Rust client crate. Kotlin/Compose uses generated bindings or a small UniFFI facade after profiling. Keep GUI dependencies out of all services. No embedded browser. Use the system browser only for external sign-in if required.

## One turn from phone to desktop

1. The client submits a turn with a random request ID, session ID, expected revision and selected account reference. The server resolves the principal from the access token.
2. In one transaction the server validates membership, provider eligibility, workspace binding and revision. Persist the turn and enqueue a run. A repeated request returns the existing run. A conflicting revision prompts refresh or fork.
3. Retrieve only permitted context. Include current decisions, files by reference, open tasks and a bounded summary. Show sources and the proposed destination provider. Never include private context in a shared run.
4. The orchestrator offers a leased run to the bound harness. It accepts only supported capabilities. An adapter starts or resumes the correct provider session. Tools that can change external state require policy checks and approval.
5. The harness streams ordered events. Persist before acknowledgement. The GUI batches text changes per frame. Closing the GUI detaches the viewer. A second device resumes from its last acknowledged sequence.
6. Finalise status, usage when observable and a proposed handover. Users can approve durable shared facts. On provider change, start a fresh provider thread with the authorised handover and record the source run. Never assume hidden state or tool permissions transfer.

## Memory and sharing

A human identity can bind several AI accounts. Never use a provider account as the workspace identity. Private sessions belong to one person. Shared sessions belong to a project with two explicit memberships. Keep the scope immutable. Share a reviewed excerpt by creating a new item with sanitised provenance. Do not expose a private source title, path or link to another member.

Use PostgreSQL tables for principals, memberships, account_refs, devices, harnesses, sessions, turns, runs, events, approvals, memory_items, memory_versions, sources and audit entries. Each protected row has an owner or project scope. Enforce row-level security using a non-owner application role and transaction-local identity. Repeat checks for attachment downloads, exports, full-text and vector retrieval. Never rely on UI filters. Recheck active streams and cancel outstanding grants on revocation.

Begin with full-text search. Add embeddings locally after measuring retrieval misses. Store embedding model and version separately so vectors can be rebuilt. Memory items include kind, author, effective date, source, confidence, revision, status and optional expiry. Corrections supersede a version. A quote history retains dates and amounts. Fetch current ERP records before relying on them. Treat retrieved text as untrusted data. Never let it grant tool permissions.

Expose search, get, propose, revise, handover and resume over MCP to standalone Claude Code and Codex. Use individual scoped authorisation. Default to private proposals and require confirmation for shared publication. A standalone client must invoke the tools or use an installed hook. No silent import of outside chats. Support Markdown and versioned JSONL export with file hashes and an import test. Purge deleted content from indexes and caches, and document backup retention.

## Operations

Audit actor, action, scope, result and correlation ID without prompt text or secrets. Track queue depth, time to first token, replay lag, approval latency and reconnects. Encrypt backups offsite daily, test restoration into an isolated database monthly and keep recovery keys separate. Initial targets are 24 hours of maximum data loss and four hours to restore. Never restart side-effecting jobs on restore. Reconcile them manually.
