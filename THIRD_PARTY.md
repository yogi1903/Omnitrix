# Open-source credits

## Copied and adapted work

[Hermes Agent](https://github.com/NousResearch/hermes-agent/tree/69d903e9bd534542b8c8a72cc5171d0a6d881835) · Copyright (c) 2025 Nous Research · [MIT licence and third-party credentials notice](third_party/hermes/LICENSE)

Thanks to Ben Barclay (benbarclay), Hermes Agent and the upstream contributors. The [file inventory](third_party/hermes/README.md) identifies the authors of each skill and links the Python logic adapted for Rust. The original licence and [credits](third_party/hermes/NOTICE.txt) are embedded in the desktop. Retain both when redistributing that work. No upstream login credentials or registered client IDs are included.

## Direct Rust dependencies

| Project | Used for | Declared licence |
| --- | --- | --- |
| [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) by Zed Industries | Native rendering | Apache-2.0 |
| [GPUI Component](https://github.com/longbridge/gpui-component) by Longbridge | Native editor and input handling | Apache-2.0 |
| [Agent Client Protocol Rust SDK](https://github.com/agentclientprotocol/rust-sdk) | Protocol and stdio client | Apache-2.0 |
| [async-io](https://github.com/smol-rs/async-io), [async-process](https://github.com/smol-rs/async-process), [futures-lite](https://github.com/smol-rs/futures-lite) | Harness process, timers and futures | Apache-2.0 OR MIT |
| [tempfile](https://github.com/Stebalien/tempfile) | Temporary probe profile | MIT OR Apache-2.0 |

The [desktop lockfile](Cargo.lock) and [harness lockfile](services/harness/Cargo.lock) record exact dependency versions. Before distributing binaries, collect the applicable licence texts and notices for the full dependency tree of each target. This page inventories direct dependencies and vendored material.

## Adding open-source components

For each copied file or adaptation, record its source URL, revision, original author, licence, changes and destination. Preserve upstream copyright and licence notices. Include applicable notices in the independently distributed component that uses the work. Apply this to desktop, harness, orchestrator, server, memory integrations, assets and documentation.
