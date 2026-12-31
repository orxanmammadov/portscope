# PortScope roadmap

The next priorities come from gaps in the current CLI. These are proposals without release dates.

| Priority | User need | Acceptance criteria |
| --- | --- | --- |
| 1 | Share a diagnostic without exposing the local directory layout | An opt-in flag suppresses paths in tables and emits a null path in JSON, including watch mode. |
| 2 | Choose an available port for a local service | A bounded range query prints the lowest port without a visible TCP listener and reports an exhausted range with a documented exit code. |
| 3 | Distinguish IPv4 and IPv6 conflicts | Family filters work with ranges, JSON and check mode. The default still includes both families. |

[Browse open tasks](https://github.com/orxanmammadov/portscope/issues). Each change should preserve the local, read-only nature of the tool. See [contribution guidelines](CONTRIBUTING.md) before starting.
