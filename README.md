# aws-gen-ai-examples

<p align="center">
  <img src="assets/hero.svg" alt="aws-gen-ai-examples — Course 1 companion: hello → hello-bedrock → bedrock-analytics → fibonacci-lambda" width="100%"/>
</p>

[![CI](https://github.com/paiml/aws-gen-ai-examples/actions/workflows/ci.yml/badge.svg)](https://github.com/paiml/aws-gen-ai-examples/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](#license)
[![Coverage](https://img.shields.io/badge/lib_coverage-100%25-brightgreen.svg)](#install)

Companion repository for **Course 1: Generative AI and Foundation Models on AWS**
of the
[AI Tooling Coursera Specialization](https://www.coursera.org/specializations/ai-tooling).

Four small Rust crates that walk from "hello world" to a real Bedrock
InvokeModel call to a Lambda benchmark, each structured as a tiny library
plus a thin binary shim so the testable logic is not entangled with AWS
network calls.

## Layout

| Crate | What it shows | Course module |
|-------|---------------|---------------|
| [`hello`](hello) | Minimal Rust hello-world | C1 / Module 1 |
| [`hello-bedrock`](hello-bedrock) | Simplest Bedrock InvokeModel call against Claude | C1 / Bedrock intro |
| [`bedrock-analytics`](bedrock-analytics) | CSV → prompt → Claude analysis | C1 / RAG-lite analytics |
| [`fibonacci-lambda`](fibonacci-lambda) | Rust Lambda benchmark vs. Python | C1 / Performance addendum |

Each crate exposes its pure logic in `src/lib.rs` (covered by unit tests)
with a thin `src/main.rs` shim that calls AWS or runs as a Lambda. AWS
credentials are only required to run the binaries.

## Install

```bash
git clone https://github.com/paiml/aws-gen-ai-examples.git
cd aws-gen-ai-examples
cargo build --workspace --locked
```

## Usage

```bash
cargo test   --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt    --all -- --check
```

100% library coverage:

```bash
cargo llvm-cov --workspace --lib --fail-under-lines 100
```

## License

MIT — see workspace `Cargo.toml`.
