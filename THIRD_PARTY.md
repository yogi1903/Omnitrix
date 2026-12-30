# Open-source credits

## Copied and adapted work

[Hermes Agent](https://github.com/NousResearch/hermes-agent/tree/69d903e9bd534542b8c8a72cc5171d0a6d881835) · Copyright (c) 2025 Nous Research · [MIT licence and third-party credentials notice](third_party/hermes/LICENSE)

Thanks to Ben Barclay (benbarclay), Hermes Agent and the upstream contributors. The [file inventory](third_party/hermes/README.md) identifies the authors of each skill and links the Python logic adapted for Rust. The original licence and [credits](third_party/hermes/NOTICE.txt) are embedded in the desktop. Retain both when redistributing that work. No upstream login credentials or registered client IDs are included.

## Locally installed runtimes and models

The [Windows setup script](scripts/setup-local.ps1) fetches upstream packages into the ignored build directory. Keep each upstream licence with any redistributed runtime or weights.

| Component | Role and source | Licence |
| --- | --- | --- |
| Hermes Agent by Nous Research and contributors | [Pinned Python agent and tool registry](https://github.com/NousResearch/hermes-agent/tree/69d903e9bd534542b8c8a72cc5171d0a6d881835) | [MIT and credentials notice](third_party/hermes/LICENSE) |
| Qwen Team and Unsloth | [Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B) with [Unsloth UD-IQ2_XS quantisation](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/tree/e1bd2361e113c6445bcacb4f1f9c8b99e46a2dda/UD-IQ2_XS) | Apache-2.0 |
| llama.cpp by Georgi Gerganov and contributors | [Local inference server b13810](https://github.com/ggml-org/llama.cpp/releases/tag/b13810) | [MIT](https://github.com/ggml-org/llama.cpp/blob/b13810/LICENSE) |
| NVIDIA | CUDA runtime from the llama.cpp Windows release | [NVIDIA CUDA terms](https://docs.nvidia.com/cuda/eula/index.html), proprietary |
| Hindsight OSS and contributors | [hindsight-api-slim 1.4.1](https://pypi.org/project/hindsight-api-slim/1.4.1/) for private memory | MIT |
| Hindsight local dependencies | [pg0](https://pypi.org/project/pg0-embedded/), [PostgreSQL](https://www.postgresql.org/), [pgvector](https://github.com/pgvector/pgvector), [ONNX Runtime](https://onnxruntime.ai/), [multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small), [FlashRank](https://github.com/PrithivirajDamodaran/FlashRank) with MS MARCO TinyBERT | See linked projects and model cards |

## Direct Rust dependencies

| Project | Used for | Declared licence |
| --- | --- | --- |
| [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) by Zed Industries | Native rendering | Apache-2.0 |
| [GPUI Component](https://github.com/longbridge/gpui-component) by Longbridge | Native editor and input handling | Apache-2.0 |
| [Agent Client Protocol Rust SDK](https://github.com/agentclientprotocol/rust-sdk) | Protocol and stdio client | Apache-2.0 |
| [async-io](https://github.com/smol-rs/async-io), [async-process](https://github.com/smol-rs/async-process), [futures-lite](https://github.com/smol-rs/futures-lite) | Harness process, timers and futures | Apache-2.0 OR MIT |
| [tempfile](https://github.com/Stebalien/tempfile) | Temporary probe profile | MIT OR Apache-2.0 |
| [Serde](https://github.com/serde-rs/serde), [Serde JSON](https://github.com/serde-rs/json), [async-channel](https://github.com/smol-rs/async-channel) | Persistent conversations and desktop transport | MIT OR Apache-2.0 |

The [desktop lockfile](Cargo.lock) and [harness lockfile](services/harness/Cargo.lock) record exact dependency versions. Before distributing binaries, collect the applicable licence texts and notices for the full dependency tree of each target. This page inventories direct dependencies and vendored material.

## Adding open-source components

For each copied file or adaptation, record its source URL, revision, original author, licence, changes and destination. Preserve upstream copyright and licence notices. Include applicable notices in the independently distributed component that uses the work. Apply this to desktop, harness, orchestrator, server, memory integrations, assets and documentation.
