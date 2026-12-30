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

## Workspace and evaluation tools

These projects are installed separately. No source from the Python packages is vendored. Keep their licence files and applicable notices with any redistributed copies.

| Component | Use | Licence |
| --- | --- | --- |
| [Bashkit 0.26.0](https://github.com/everruns/bashkit) by Everruns and contributors | In-memory shell interpreter | MIT |
| [Dulwich 1.2.22](https://github.com/jelmer/dulwich) by Jelmer Vernooĳ and contributors | Git object, ref and index reader | Apache-2.0 OR GPL-2.0-or-later, Apache-2.0 chosen here |
| [Model Context Protocol Python SDK 1.30.0](https://github.com/modelcontextprotocol/python-sdk) | stdio client and built-in FastMCP server | MIT |
| [pywin32 312](https://github.com/mhammond/pywin32) by Mark Hammond and contributors | Windows job limits and child cleanup | PSF, see upstream package licence files |
| [Strands Harness 0.8.0 and Strands Agents 1.71.0](https://github.com/strands-agents/harness-sdk) | Optional comparison only | Apache-2.0. Both packages carry the notice “Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.” |
| [psutil 7.2.2](https://github.com/giampaolo/psutil) by Giampaolo Rodola and contributors | Worker memory samples in the optional comparison | BSD-3-Clause |

## Coding workspace

The workspace uses installed dependencies through their public APIs or executable interfaces. The [guest setup](scripts/setup-build.ps1) downloads upstream binaries separately from Omnitrix. These are the direct projects and versions tested. Alpine updates can change package revisions. Preserve the original licences, notices and any applicable source obligations when shipping a guest image.

| Component and contributors | Use | Licence |
| --- | --- | --- |
| [Alpine Linux 3.23.8](https://alpinelinux.org/) and [BusyBox](https://busybox.net/) | Dedicated WSL2 root filesystem and timeout | Per-package licences, BusyBox GPL-2.0-only |
| [Bubblewrap 0.12.0](https://github.com/containers/bubblewrap) and [libseccomp 2.6.2](https://github.com/seccomp/libseccomp) | Linux namespaces, mounts, syscall filtering | LGPL-2.1-or-later |
| [GNU Bash 5.3](https://www.gnu.org/software/bash/) and [Alpine build-base](https://pkgs.alpinelinux.org/package/v3.23/main/x86_64/build-base) | Guest shell and native toolchain | Bash GPL-3.0-or-later, build-base metapackage MIT, component licences apply |
| [Rust](https://github.com/rust-lang/rust) and [Cargo](https://github.com/rust-lang/cargo) 1.91.1 | Guest build and test | Apache-2.0 OR MIT, Cargo also includes Unlicense material |
| [Python 3.12](https://www.python.org/) and [SQLite](https://sqlite.org/) | Guest interpreter and Windows checkpoint storage | PSF-2.0 and public domain respectively |
| [Node.js 24](https://github.com/nodejs/node) and [npm 11](https://github.com/npm/cli) | JavaScript tests | MIT and Artistic-2.0 respectively, with bundled dependency notices |
| [PowerShell 7.7.1](https://github.com/PowerShell/PowerShell/releases/tag/v7.7.1) by Microsoft and contributors | Linux PowerShell in the guest | MIT, see upstream third-party notices |
| [ripgrep 15.1.0](https://github.com/BurntSushi/ripgrep) by Andrew Gallant and contributors | Guest code search via rg | MIT OR Unlicense |
| [py-tree-sitter 0.27.0](https://github.com/tree-sitter/py-tree-sitter) by Max Brunsfeld, GitHub and contributors | Syntax trees, definition locations, parse diagnostics | MIT |
| Tree-sitter community grammars for [Rust](https://github.com/tree-sitter/tree-sitter-rust), [Python](https://github.com/tree-sitter/tree-sitter-python), [JavaScript](https://github.com/tree-sitter/tree-sitter-javascript), [TypeScript and TSX](https://github.com/tree-sitter/tree-sitter-typescript), [JSON](https://github.com/tree-sitter/tree-sitter-json) | [Pinned grammar packages](services/harness/requirements-workspace.txt) | MIT |
| [Ruff 0.17.8](https://github.com/astral-sh/ruff) by Astral and contributors | Python lint on stdin with isolated configuration | MIT |

Windows and WSL2 are host prerequisites under their respective Microsoft terms. No Linux distribution, toolchain binaries or packages are checked into this repository.

## Personal assistant

The assistant integrates these projects as installed libraries and executables. The desktop, local scheduler, approval bridge, inbox and workflows are original Omnitrix code. The seven bundled Hermes skills retain their [upstream notices](third_party/hermes/README.md). Personal templates are supplied locally by the user.

| Project | Role | Licence |
| --- | --- | --- |
| [croniter 6.2.4](https://github.com/pallets-eco/croniter) by Matsumoto Taichi and contributors | Recurrence calculation, shared with the pinned Hermes runtime | MIT |
| [Playwright for Python 1.66.1](https://github.com/microsoft/playwright-python) by Microsoft and contributors | Isolated headless browser workflows | Apache-2.0 |
| [Chromium](https://www.chromium.org/) by the Chromium Authors | Chrome Headless Shell installed by Playwright for automation | Chromium BSD-style licence and component terms in LICENSE.headless_shell |
| [FFmpeg](https://ffmpeg.org/) | Companion package installed by Playwright. Omnitrix does not record browsing sessions. | See the installed build's COPYING.LGPLv2.1 and applicable notices |
| [Universal Feed Parser 6.0.14](https://github.com/kurtmckee/feedparser) by Kurt McKee and contributors | RSS and Atom parsing | BSD-2-Clause |
| [icalendar 7.3.3](https://github.com/PyCalendar/icalendar) by the Plone Foundation and contributors | Calendar import and export | BSD-2-Clause |
| [recurring-ical-events 3.10.3](https://github.com/PyCalendar/recurring-ical-events) by Nicco Kunzmann and contributors | Expand recurring events for the agenda | LGPL-3.0-or-later |

The [setup script](scripts/setup-local.ps1) keeps the unmodified Playwright browser and companion tools under target/assistant-browser. Preserve their complete upstream notices, including bundled dependencies. The Python integrations use the packages from [requirements-workspace.txt](services/harness/requirements-workspace.txt). When redistributing, retain applicable licence files and allow replacement of the LGPL library. This repository does not ship the installed wheels or browser binaries.

## Direct Rust dependencies

| Project | Used for | Declared licence |
| --- | --- | --- |
| [markdown-rs 1.0.0](https://github.com/wooorm/markdown-rs) by Titus Wormer and contributors | Inspect Markdown before native rendering | MIT |
| [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) and [windows-sys](https://github.com/microsoft/windows-rs) | Flash the Windows taskbar on new local inbox deliveries | MIT OR Apache-2.0 |
| [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) by Zed Industries | Native rendering | Apache-2.0 |
| [GPUI Component](https://github.com/longbridge/gpui-component) by Longbridge | Native editor, Markdown display and syntax highlighting | Apache-2.0 |
| [Agent Client Protocol Rust SDK](https://github.com/agentclientprotocol/rust-sdk) | Protocol and stdio client | Apache-2.0 |
| [async-io](https://github.com/smol-rs/async-io), [async-process](https://github.com/smol-rs/async-process), [futures-lite](https://github.com/smol-rs/futures-lite) | Harness process, timers and futures | Apache-2.0 OR MIT |
| [tempfile](https://github.com/Stebalien/tempfile) | Temporary probe profile | MIT OR Apache-2.0 |
| [Serde](https://github.com/serde-rs/serde), [Serde JSON](https://github.com/serde-rs/json), [async-channel](https://github.com/smol-rs/async-channel) | Persistent conversations and desktop transport | MIT OR Apache-2.0 |

The [desktop lockfile](Cargo.lock) and [harness lockfile](services/harness/Cargo.lock) record exact dependency versions. Before distributing binaries, collect the applicable licence texts and notices for the full dependency tree of each target. This page inventories direct dependencies and vendored material.

## Adding open-source components

For each copied file or adaptation, record its source URL, revision, original author, licence, changes and destination. Preserve upstream copyright and licence notices. Include applicable notices in the independently distributed component that uses the work. Apply this to desktop, harness, orchestrator, server, memory integrations, assets and documentation.
