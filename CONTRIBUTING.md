# Contributing to PortScope

Start with the [roadmap](ROADMAP.md) and [open issues](https://github.com/orxanmammadov/portscope/issues). Comment on an issue if you plan to work on it. For changes to the CLI, JSON keys or exit codes, include a sample command and discuss compatibility first.

## Reproduce locally

Install stable Rust, clone your fork and run these commands from the repository root.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- 3000 5173 8000-8010 --json
```

When reporting a bug, include your OS, architecture, PortScope version, exact command, expected result and actual exit code. Redact private names and paths.

## Test a change

Use an ephemeral loopback listener such as `TcpListener::bind("127.0.0.1:0")`. Keep it alive until the check finishes. Avoid fixed ports, external hosts and administrator privileges. The integration tests in `tests/cli.rs` demonstrate how to invoke the executable.

Open a focused pull request against main. Link the issue, explain the behavior change and list the systems tested. Add a regression test for a bug and update the examples for user-facing changes. CI checks Linux, macOS and Windows. Contributions use the project's MIT license.
