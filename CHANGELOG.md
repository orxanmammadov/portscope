# Changelog

## [0.2.0](https://github.com/orxanmammadov/portscope/compare/v0.1.0...v0.2.0)

- Check multiple ports and inclusive ranges in a single snapshot. For example, `portscope 3000 5432 8000-8010 --check` exits with 1 if any requested port has a visible listener.
- Show the executable path under each owner for targeted lookups. JSON rows now include a nullable `path`. Allow this additional key in strict parsers.
- Use the Cargo package name `orxan-portscope` to avoid a registry name collision. The executable remains `portscope`.

## [0.1.0](https://github.com/orxanmammadov/portscope/releases/tag/v0.1.0)

Initial release with local TCP listener lookup, watch mode, JSON output and conflict checks.
