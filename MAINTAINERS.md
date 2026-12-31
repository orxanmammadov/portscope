# Maintenance

[Orxan Mammadov](https://github.com/orxanmammadov) owns the project, reviews changes and publishes releases. Use [GitHub issues](https://github.com/orxanmammadov/portscope/issues) for reproducible bugs and design proposals. For a suspected vulnerability, use [private reporting](https://github.com/orxanmammadov/portscope/security/advisories/new) if enabled. Do not post sensitive process data.

## Release checklist

1. Update Cargo.toml, Cargo.lock and CHANGELOG.md. Run the checks in CONTRIBUTING.md and review `cargo package --list`.
2. Wait for main to pass on all three systems. Tag that commit with the exact Cargo version prefixed by v and push that tag.
3. Check all four archives against SHA256SUMS and run the Intel macOS verification workflow. Publish release notes with compatibility guidance.
4. Update the [distribution manifests](https://github.com/orxanmammadov/homebrew-portscope) using the published hashes. Verify the installed version. Publish the matching Cargo package with `cargo publish --locked` using an authorized crates.io account.
5. For corrections to shipped binaries, cut a patch release. Never move an existing version tag.
