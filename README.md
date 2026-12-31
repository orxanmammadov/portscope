# PortScope

[![CI](https://github.com/orxanmammadov/portscope/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/orxanmammadov/portscope/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/orxanmammadov/portscope)](https://github.com/orxanmammadov/portscope/releases/latest)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Find out which process is listening on a local TCP port. Run `portscope 3000` when your dev server reports “address already in use”, or watch the port while a service restarts.

```text
$ portscope 3000
PortScope  /  Port 3000 is in use
PORT    ADDRESS               PID  STATUS      PROCESS
3000    127.0.0.1            8241  LISTENING   node
        /home/ada/.nvm/versions/node/v24.1.0/bin/node
```

## Install

Choose one installation method. All of them provide the `portscope` command.

**Homebrew** (macOS on Apple silicon or Intel, Linux x86-64)

```sh
brew install orxanmammadov/portscope/portscope
```

**Scoop** (Windows x64)

```powershell
scoop bucket add orxan-portscope https://github.com/orxanmammadov/homebrew-portscope
scoop install orxan-portscope/portscope
```

**WinGet** (Windows x64) — [local manifest and installation instructions](https://github.com/orxanmammadov/homebrew-portscope#winget).

**Cargo** (stable Rust)

```sh
cargo install --locked --git https://github.com/orxanmammadov/portscope --tag v0.2.0 orxan-portscope
```

Or download a prebuilt binary, which needs no Rust.

Extract the archive for your system and run the executable from a terminal.

| Platform | Latest build | Run from the extracted folder |
| --- | --- | --- |
| Windows x64 | [ZIP](https://github.com/orxanmammadov/portscope/releases/latest/download/portscope-windows-x86_64.zip) | `.\portscope.exe 3000` |
| Linux x86-64 | [tar.gz](https://github.com/orxanmammadov/portscope/releases/latest/download/portscope-linux-x86_64.tar.gz) | `./portscope 3000` |
| macOS Apple silicon | [tar.gz](https://github.com/orxanmammadov/portscope/releases/latest/download/portscope-macos-arm64.tar.gz) | `./portscope 3000` |
| macOS Intel | [tar.gz](https://github.com/orxanmammadov/portscope/releases/latest/download/portscope-macos-x86_64.tar.gz) | `./portscope 3000` |

[SHA-256 checksums](https://github.com/orxanmammadov/portscope/releases/latest/download/SHA256SUMS) · [All releases](https://github.com/orxanmammadov/portscope/releases)

Linux builds target Ubuntu 24.04 with glibc. For other environments, build from source. macOS builds are not notarized.

## Use

The examples assume the executable is on your PATH.

| Command | Result |
| --- | --- |
| `portscope` | List visible IPv4 and IPv6 TCP listeners, sorted by port |
| `portscope 5173` | Show each address and owner listening on port 5173 |
| `portscope 5173 --watch` | Refresh every two seconds until Ctrl+C |
| `portscope 3000 5432 8000-8010` | Look up several ports and ranges at once |
| `portscope --json` | Print one JSON array, with an empty array for no matches |
| `portscope --watch --json` | Stream one JSON array per line |
| `portscope 8080 --check` | Return exit code 1 if a listener is present |
| `portscope 3000-3010 --check` | Return exit code 1 if any of these ports has a listener |

Interactive tables use color. Set `NO_COLOR=1` for plain text. Redirected watch output keeps successive snapshots.

### Check a port before starting a service

```sh
portscope 3000 5432 --check && docker compose up
```

A normal lookup exits with **0** whether or not it finds a listener. With `--check`, **0** means no visible TCP listener and **1** means occupied. **2** indicates invalid arguments or a system query error. `--check` needs at least one port.

### Read the result in a script

```json
[{"port":3000,"address":"127.0.0.1","pid":8241,"process":"node","path":"/usr/bin/node","status":"LISTENING"}]
```

Process names, paths and PIDs can be `null` when the operating system hides ownership or a process exits during lookup. A shared socket can have multiple owners.

## How to interpret a conflict

PortScope reads the local socket table. It sends no probes and never stops a process. A listener on `0.0.0.0` covers all IPv4 interfaces. Two services may share a port on different addresses, so `--check` conservatively reports any listener on that port. A later bind can still fail because of permissions, reserved ports or a race. UDP and established connections are outside the scope of this tool.

[User guide](GUIDE.md) · [Release notes](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Maintenance](MAINTAINERS.md)

## Build and test

Use stable Rust and Cargo from a checkout.

```sh
cargo build --release --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Integration tests open a temporary loopback listener, verify its owner and watch it close. CI runs on Windows, Linux and macOS. Pushing a version tag matching the Cargo version (for example, `v0.2.0`) publishes the archives and checksums after the tests pass.

## License

[MIT](LICENSE)
