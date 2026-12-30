# Omnitrix Server · orchestrator module included

Run one stateless service process with PostgreSQL as durable storage. Use a DB outbox and claim jobs with row locks. Limit concurrent work per user and account. A disconnected harness cannot acquire a lease. Reject stale lease epochs and do not reassign uncertain runs.

## Proposed v1 protocol

| Direction | RPC | Important fields |
|---|---|---|
| Client to server | SubmitTurn | session, request_id, expected_revision, account_ref, workspace, text |
| Client to server | Watch | session, after_seq |
| Client to server | Decide | approval_id, action_digest, decision, request_id |
| Client to server | Cancel | run_id, request_id |
| Harness to server | Connect | device, capabilities, versions, last_ack |
| Server to harness | Dispatch | run_id, epoch, deadline, workspace, account_ref, context |
| Harness to server | Emit | run_id, epoch, local_seq, kind, payload |
| Server to harness | Ack | run_id, epoch, committed_local_seq |

Unique constraints cover (principal, request_id), (run, epoch, local_seq) and (session, seq). Reject the same request ID with changed content. Allocate session sequence within the append transaction. Unknown optional event fields may be ignored. Unknown control messages fail closed. Support the previous minor client release and reject incompatible majors during pairing.

Run states progress from queued to leased to running, with optional waiting_for_approval. Terminal outcomes are completed, failed, cancelled or needs_review. Race cancellation against completion with a conditional update. Bind approvals to the actor, run, epoch, action digest, workspace and expiry. Consume once. If the proposed arguments change, request a new approval. A project reader cannot approve another user's execution. Test with fake clients and a fake harness.
