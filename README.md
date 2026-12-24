# Quixy

[![CI](https://github.com/laflut3/Quixy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/laflut3/Quixy/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Quixy is a Rust monolithic kernel project. The root `src/` contains the bare-metal kernel. The `host/` directory contains the small host-side program used by existing Cargo tests and the container image.

## Run locally

Install stable Rust, then run this command from the repository root.

```sh
cargo run
```

## Build the bare-metal kernel

Install the Rust target, then build the `no_std` kernel binary.

```sh
rustup target add x86_64-unknown-none
cargo build-kernel
```

The kernel ELF is written to `target/x86_64-unknown-none/debug/quixy-kernel-baremetal`.
This target is a build scaffold only; booting it requires the later Limine and QEMU setup.

## Project links

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Issues](https://github.com/laflut3/Quixy/issues)
