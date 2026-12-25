# SigmaOS-lxc Wiki

`SigmaOS-lxc` is the SigmaOS unprivileged system container manager (`sigmaos-lxc`).

## Implemented Features

- `create`: Creates unprivileged container configs with `lxc.idmap` UID/GID mappings, pinned suites, and `cgroup2` memory caps.
- `start` / `stop` / `list`: Manages container state (`RUNNING` / `STOPPED`) with `--dry-run` default, `--apply`, and `--json`.

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`4/4` AAA integration tests passing)
