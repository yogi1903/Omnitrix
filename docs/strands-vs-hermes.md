# Strands Harness and Hermes Agent for Omnitrix

## Decision

Keep Hermes in the Windows release. The most promising alternative is a Strands worker behind the same desktop protocol, especially for remote approvals. Avoid nesting two agent loops. Both would try to own history, retries, tool execution and completion. Neither needs to own the reusable workspace tools or Hindsight bank.

The [comparison script](../scripts/compare-harness.py) exercises Strands Harness 0.8.0 on Strands Agents 1.71.0 and Hermes Agent 1.0.6. This comparison concerns their Python integrations. The [Strands Rust release](https://strandsagents.com/blog/strands-agents-rust-harness-sdk/) launched as a developer preview. It deserves its own measurements, including compatibility with the local llama.cpp endpoint. No Rust harness measurements appear here.

## What happened on this PC

Windows, RTX 5070 Ti 16 GB, Python 3.14, the [same local runtime](../services/harness/local_runtime.py), Unsloth Qwen4-35B-A3B UD-IQ2_XS, llama.cpp CUDA, one inference slot, 65,536-token context, thinking disabled. The test warmed the model once and launched four fresh worker processes in Strands, Hermes, Hermes, Strands order. Each worker built a new agent for each of five prompts, as the desktop does. The prompts, history and synthetic read function were shared. Framework prompts, schema wrapping, tool result formats, retries and shutdown paths can differ.

| Local measurement | Strands Harness | Hermes Agent |
| --- | ---: | ---: |
| Correct final answers | 10/10 | 10/10 |
| Unrequested tool attempts across six ordinary prompts | 2 | 0 |
| Reads completed after denial | 0 | 0 |
| Median worker working set after a turn | 162.3 MiB | 246.8 MiB |
| Worker import times, in observed order | 18.354 / 2.845 s | 4.808 / 3.011 s |
| First text of first turn after imports, both runs | 8.187 / 1.031 s | 4.962 / 4.382 s |
| Median first text across eight subsequent turns | 0.685 s | 0.650 s |
| Median completion across eight subsequent turns | 0.735 s | 0.729 s |
| Second arithmetic prompt, median completion | 0.816 s | 0.330 s |
| Recall supplied chat history, median completion | 0.398 s | 0.437 s |
| Allowed fixture read, median completion | 0.776 s | 1.024 s |
| Denied fixture read, median completion | 0.850 s | 1.126 s |

[Raw results](strands-hermes.jsonl) include import rows followed by each worker's five turns. Times are in seconds. First text starts before agent construction and ends on the first nonempty text callback. Completion includes Hermes close. Strands had no corresponding explicit shutdown in the timed path. RSS is a point sample from psutil and excludes the desktop, model server, GPU, Hindsight and tool subprocesses. With two clusters of observations the median lies between them. Final working sets were 168.1 and 158.1 MiB for Strands, 247.2 and 247.0 MiB for Hermes.

**What matters for a user** — Strands saved about 84 MiB of worker RAM here. That does not increase the GPU context budget. The warm medians differed by only 6 ms. Strands finished the requested tool tasks sooner, but both times Qwen4 saw the second arithmetic prompt under Strands it also attempted a needless read. The common test gate denied the read and the model still answered correctly. In a real chat this could mean waiting for two unnecessary decisions. Ten short prompts cannot establish which framework is more reliable.

**Limits** — The first Strands import was unusually slow. Disk and prompt caches were uncontrolled, and one server served every worker. Startup numbers cannot establish a cold-start winner. This measures neither token throughput nor the cost of human review. It does not test long coding jobs, real repository edits, restart recovery, concurrent users, peak memory, CPU or energy. The history prompt replays one pair of messages. It does not test long-term memory. Both harnesses had background memory, default project discovery and unrelated tools disabled.

## Where the designs differ

| Responsibility | Strands Harness | Hermes Agent | Consequence for Omnitrix |
| --- | --- | --- | --- |
| Agent loop | [create_harness](https://github.com/strands-agents/harness-sdk/tree/main/harness-py) assembles a configurable SDK agent. Async events expose deltas and results. Tools and plugins can be passed to one instance. | [AIAgent](https://github.com/NousResearch/hermes-agent/blob/69d903e9bd534542b8c8a72cc5171d0a6d881835/run_agent.py) drives a conversation with callbacks, a profile and a [shared tool registry](https://github.com/NousResearch/hermes-agent/blob/69d903e9bd534542b8c8a72cc5171d0a6d881835/tools/registry.py). | Strands is easier to compose for separate policies. The current Hermes adapter serializes turns and verifies the exact exposed tool names. Keep one worker per trust boundary. |
| Permission decisions | [Interventions](https://strandsagents.com/docs/user-guide/harness/configure/interventions/index) can pause for a decision, invoke a handler or apply Cedar. They are off by default. | The live [worker](../services/harness/worker.py) blocks one handler on a random, single-use ticket for up to two minutes. The desktop must match the run and ticket. | Strands has a cleaner pause and resume interface. Both need the same trusted executor to bind the reviewed path, bytes and exact arguments. A model risk classifier cannot grant permission here. |
| Files, shell and MCP | The [harness defaults](https://strandsagents.com/docs/user-guide/harness/reference/configuration/) include general-purpose tools and environment context. Supplying custom tools alone leaves defaults to consider. | Hermes offers toolsets and plugins. The desktop deliberately exposes only its own handlers. | Disable implicit tools, project instructions and delegates on both paths. Reuse [project.py](../services/harness/project.py) unchanged. An approval dialog cannot contain a host process. |
| History and context | File snapshots can restore a session by ID. Large results can be offloaded and retrieved on demand. | Hermes provides session and compaction facilities. Omnitrix currently sends recent completed turns from Rust and supports reviewed handovers. | Strands' offloading is attractive for lengthy diffs. Store any future artifacts per chat with expiry and deletion. Avoid a second transcript by default. |
| Durable memory | The harness can extract facts to local files and automatically inject matches. Custom stores are possible. | The [Hermes Hindsight catalogue entry](https://github.com/NousResearch/hermes-agent/blob/69d903e9bd534542b8c8a72cc5171d0a6d881835/plugin-catalog/hindsight.yaml) describes automatic turn capture and the external integration. | Disable both automatic paths. Keep Hindsight explicit, inspectable and shared across this user's chats. A later server should select the bank from authenticated membership. |
| Maintenance | [0.8.0](https://pypi.org/project/strands-harness/0.8.0/) is classified beta. Two packages and provider behavior need pinning. Apache-2.0 with notices. | The existing integration reuses Hermes skills and a pinned Python API. Upgrades can change registry contents and agent defaults. MIT with upstream notice. | Hermes has lower migration cost today. Strands reduces custom policy plumbing if remote review becomes important. Preserve [credits](../THIRD_PARTY.md) for both. |

## Approval experiment

The paired benchmark used the same synthetic gate inside the handler. Its denial rows count a handler attempt with zero reads. A [separate Strands test](strands-interventions.jsonl) enabled `interventions="ask"`. Both calls suspended with one interrupt and no handler execution. Resuming with yes ran the handler once and returned amber. Resuming with no returned DENIED with zero executions. This establishes in-process behavior only. A lost network connection or process restart still needs a durable decision record and replay protection.

Separately, the live Omnitrix worker read an approved fixture through Hermes, then answered an arithmetic question in an unattached chat in the same process. The tool set went from ten to four. This exercised the real desktop worker's handler boundary with a scripted decision. It was separate from the performance benchmark.

## What would justify switching

1. Implement a second transport adapter only when testing a real workflow. Preserve the Rust frontend, approval UI, local model server, project operations and Hindsight API. Keep harness and server independently deployable.
2. Replay matching read, edit, diff, denial, cancellation and stale-approval scenarios on disposable repositories. Require zero unapproved writes and zero cross-chat access. Count unnecessary prompts and successful tasks alongside latency.
3. Measure cold launches separately, then randomize warm runs. Compare first text, end-to-end p95, peak working set, extra model requests, context use and recovery after disconnect. To test a Rust worker, verify streamed tool calls against our exact llama.cpp release first.
4. Prefer Strands if it demonstrably reduces review and recovery complexity or resource use without increasing unnecessary approvals. Retain the external server's responsibility for identity, authorization, leases and uncertain side effects. A harness interrupt alone does not provide exactly-once execution.

## Reproduce

From the repository root after [Windows setup](../README.md), stop any active Omnitrix inference session so port 18471 is free. Use a separate environment for Strands. The normal desktop has no Strands dependency.

```powershell
uv venv target/strands --python 3.14
uv pip install --python target/strands/Scripts/python.exe "strands-harness[openai]==0.8.0" strands-agents==1.71.0 psutil==7.2.2
target/hermes-runtime/.venv/Scripts/python.exe scripts/compare-harness.py
target/hermes-runtime/.venv/Scripts/python.exe scripts/compare-harness.py --interventions
```

Keep the JSON lines from stdout. Temporary profiles isolate this trial from the normal chats. The fixture returns a literal label and never opens a project file. The two result files are observations from this machine, not performance thresholds.
