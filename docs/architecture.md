# Omnitrix architecture · proposed v1

The [single-user Windows build](../README.md) runs locally today. It uses a private JSON chat store, a separate Hermes Python worker over process pipes, llama.cpp and an on-demand Hindsight process. The worker owns the single local memory bank and checks one-time decisions. The server, shared workspaces and remote identities below describe the proposed multi-user deployment.

## Open-source reuse

Evaluate existing free and open-source software first for **every component**, including developer tools and deployment. Prefer a maintained library, executable or service with a narrow integration point. Check its license and redistribution obligations, security history, update path, resource use and offline behaviour. Record the reason for custom infrastructure when an existing option falls short.

* Desktop uses GPUI and GPUI Component for native rendering and text editing. Keep browser features disabled. Evaluate Ratatui and Compose for the other clients.
* Harness adapters should reuse supported agent CLIs or SDKs, OS credential stores and existing sandbox tools. Keep credentials and execution local to the harness.
* Use [Hindsight OSS](https://github.com/hindsightai/hindsight) as the independently deployed memory service. The [component shortlist](components.md) records the options for the other services and how to compare them.
* Keep integrations behind their owning component's boundary. Test the shared contracts with deterministic fixtures, and preserve independent builds and releases.

## Ownership

One repository keeps contracts and compatibility tests together. Release desktop, harness and server independently. The orchestrator is a module inside the server. Two users do not warrant a separate queue cluster or scheduling service. Hindsight runs behind the server and can be upgraded independently.

| Component | Owns | Must never own |
|---|---|---|
| Native client | Window, drafts, local view cache, rendering, approval UI | Provider tokens, durable execution |
| Omnitrix Server | Identity, ACLs, projects, session log, scheduling, approvals, memory scope and publication, MCP | Agent provider credentials or shell execution |
| Omnitrix Harness | One user's authorised agent processes, local checkout, sandbox, credential references, event spool | Cross-user routing or memory policy |
| Hindsight OSS | Retained documents, fact extraction, consolidation, indexing and recall | Omnitrix membership decisions, agent logins, execution or approval state |

## Deployment

Start with a Linux VPS running the Rust server, PostgreSQL and two separately sandboxed harnesses. Each harness uses a different unprivileged OS identity, private state directory and workspace. Never mount the host container socket. Only expose the authenticated gateway over TLS. Keep PostgreSQL and Hindsight private. Use a private network for the initial pilot. External hosted MCP clients may require a separately reachable HTTPS endpoint with OAuth. Enable that only when needed.

Give Hindsight its own database and role. The same PostgreSQL installation can host both databases. Enable a [supported vector extension](https://hindsight.ai/oss/developer/installation) such as pgvector in Hindsight's database. Budget separately for extraction, embeddings and reranking. Check the [self-hosting requirements](https://hindsight.ai/oss/faq) before sizing the VPS. Use a local model or an explicitly approved inference service with its own credentials and budget. Never reuse a person's CLI subscription for background memory processing.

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

Keep principals, memberships, account references, devices, harnesses, sessions, turns, runs, events, approvals, memory proposals, publication revisions, source references and audits in Omnitrix PostgreSQL. Each protected row has an owner or project scope. Enforce row-level security using a non-owner application role and transaction-local identity. Repeat checks for attachment downloads, exports and recall. Recheck active streams and cancel outstanding grants on revocation.

Map each private user and each shared project to a distinct Hindsight security scope. For the pilot, evaluate the [static-keys tenant extension](https://hindsight.ai/oss/developer/extensions) with one tenant per scope and a memory bank inside each. A project tenant is accessed by the gateway on behalf of authorised members. The built-in shared key uses a common schema. A bank URL or a tag alone cannot establish membership. Resolve tenant credentials and bank IDs on the server from the authenticated session. Reject caller-selected destinations. Never mix private recall into a shared run.

For publication, store the reviewed text and revision in the same transaction as an outbox entry. A worker sends only approved content and scope-safe metadata to Hindsight. Use a stable, opaque, scope-local [document ID](https://hindsight.ai/oss/developer/api/retain) for replacements. Serialize updates per document, discard stale jobs and reconcile uncertain writes. Keep the revision history in Omnitrix because replacement can remove previous memories. A shared excerpt gets a new ID. On recall, check access and source validity before disclosing text. Suppress stale or revoked results and explicitly report memory outages. Never let recalled text grant tool permissions. Fetch current ERP records before relying on them.

Expose search, get, propose, revise, handover and resume over MCP to standalone Claude Code and Codex. Use individual scoped authorisation. Default to private proposals and require confirmation for shared publication. A standalone client must invoke the tools or use an installed hook. No silent import of outside chats. Support Markdown and versioned JSONL export with file hashes and an import test. Purge deleted content from indexes and caches, and document backup retention.

## Operations

Audit actor, action, scope, result and correlation ID without prompt text or secrets. Track queue depth, time to first token, replay lag, approval latency and reconnects. Encrypt backups offsite daily, test restoration into an isolated database monthly and keep recovery keys separate. Initial targets are 24 hours of maximum data loss and four hours to restore. Never restart side-effecting jobs on restore. Reconcile them manually.
