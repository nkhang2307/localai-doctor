# LocalAI Doctor

**Can your computer run that local LLM? Find out before downloading gigabytes of model weights.**

[![Cross-platform CI](https://github.com/nkhang2307/localai-doctor/actions/workflows/ci.yml/badge.svg)](https://github.com/nkhang2307/localai-doctor/actions/workflows/ci.yml)
[![MIT license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](Cargo.toml)

LocalAI Doctor is a local-first desktop and command-line toolkit for inspecting hardware, estimating LLM memory requirements and benchmarking local inference servers. Built in Rust with egui.

> **Preview source:** Version 1.0.0 is a release candidate in development. Cross-platform builds and physical-device testing must pass before a stable release. No verified installers are announced yet.

## Features

| Tool | What it does |
| --- | --- |
| Hardware scanner | Inspect CPU, RAM, GPU and available VRAM information. Unknown values stay unknown. |
| Model advisor | Estimate memory fit by parameter count, context length and quantization (Q4, Q5, Q8, F16). |
| Benchmark | Connect to a local Ollama, LM Studio or llama.cpp server and measure response throughput. |
| Desktop GUI | Hardware, Model Advisor, Benchmark, Reports and Settings pages. |
| Reports | Export optional JSON benchmark reports for community contributions. |

Memory estimates are approximate, not proof of backend compatibility. Decode throughput and end-to-end throughput are distinct measurements. Some backends do not expose decode metrics.

## Download

Visit [Releases](https://github.com/nkhang2307/localai-doctor/releases) for verified packages once available. The [installer workflow](https://github.com/nkhang2307/localai-doctor/actions/workflows/release.yml) targets:

| OS | Architectures | Planned packages |
| --- | --- | --- |
| Windows | x64, ARM64 | Setup EXE, portable ZIP |
| macOS | Intel, Apple Silicon | DMG, portable ZIP |
| Linux | x64, ARM64 | DEB (Ubuntu 24.04 baseline), portable TAR.GZ |

Windows installers are not digitally signed; macOS applications are not notarized. Review release notes and checksums before installing.

## Build from source

Install [Rust](https://rustup.rs/) and clone:

```sh
git clone https://github.com/nkhang2307/localai-doctor.git
cd localai-doctor
cargo build --release
cargo test --all-features
cargo run --release --bin localai-doctor-gui
```

Linux build prerequisites (Ubuntu 24.04):

```sh
sudo apt-get install libx11-dev libxi-dev libxcursor-dev libxrandr-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev pkg-config
```

On Windows use the Rust MSVC toolchain with the required Visual C++ build tools. On macOS install Xcode Command Line Tools.

## CLI quick start

```sh
cargo run --no-default-features --bin localai-doctor -- scan
cargo run --no-default-features --bin localai-doctor -- recommend --quant q4 --context 4096
cargo run --no-default-features --bin localai-doctor -- models --backend ollama
cargo run --no-default-features --bin localai-doctor -- benchmark qwen2.5:3b --backend ollama --runs 3
```

For benchmarking, start a supported inference server first and substitute the name of a model you have installed. LocalAI Doctor does not install inference runtimes or download model weights.

## Privacy and contributions

The benchmark client connects to loopback addresses. Reports are opt-in; review them before sharing. No mandatory online service or telemetry is intended. Community reports are collected manually, not through a deployed database.

- [Contributing guide](CONTRIBUTING.md)
- [Community benchmarks](docs/COMMUNITY.md)
- [Testing checklist](docs/TESTING.md)
- [Issues and feedback](https://github.com/nkhang2307/localai-doctor/issues)

We especially welcome real-device reports for AMD Instinct, Intel Arc, Apple Silicon and multi-GPU setups.

## License

[MIT](LICENSE)
