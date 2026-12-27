# Invalru

**A source code security analysis engine focused on static analysis, dataflow tracking, and vulnerability discovery.**

Invalru is an independent security research project designed to analyze application source code, identify potentially vulnerable execution paths, and provide structured evidence for security findings.

The project aims to combine compiler-grade source code comprehension, control-flow analysis, dataflow analysis, and taint tracking into a modular and extensible security analysis engine.

---

### Technologies

| Component                       | Technology         |
| ------------------------------- | ------------------ |
| Primary language                | Rust               |
| Build system                    | Cargo              |
| Project structure               | Cargo Workspace    |
| CLI                             | Clap               |
| Desktop GUI                     | egui / eframe      |
| JavaScript / TypeScript parsing | SWC                |
| Graph representation            | petgraph           |
| Asynchronous runtime            | Tokio              |
| CPU parallelism                 | Rayon              |
| Serialization                   | Serde              |
| Logging and diagnostics         | tracing            |
| Error handling                  | thiserror / anyhow |
| eBPF instrumentation            | Aya                |
| WebAssembly runtime             | Wasmtime           |
| Container isolation             | gVisor             |

Python may be introduced later for machine learning and AI-assisted orchestration.

---


## Development

### Prerequisites

- Rust 1.101.0
- Cargo
- Git

Linux development environment will additionally be required for future eBPF components.

### Build

```
cargo build --workspace
```

### Run tests

```
cargo test --workspace
```

### Check formatting

```
cargo fmt --all -- --check
```

### Run Clippy

```
cargo clippy --workspace --all-targets -- -D warnings
```

### Run CLI

```
cargo run -p invalru-cli -- --help
```

```
cargo run -p invalru-cli -- info
```

## Platform Support

| Component              | Platform                |
| ---------------------- | ----------------------- |
| Rust Core              | Cross-platform target   |
| CLI                    | Cross-platform target   |
| Static Analysis        | Cross-platform target   |
| egui Desktop GUI       | Windows / Linux / macOS |
| eBPF Sensors           | Linux                   |
| Sandbox Infrastructure | Primarily Linux         |

Platform-specific functionality will be introduced incrementally.

## Security & Responsible Use

Invalru is developed for security research, defensive analysis, and authorized vulnerability assessment.

Any future active testing and dynamic verification functionality must operate within explicitly authorized scopes and controlled environments.

The project prioritizes safe execution, resource limits, reproducibility, and transparent reporting.

## License

This project is licensed under the Apache License 2.0.