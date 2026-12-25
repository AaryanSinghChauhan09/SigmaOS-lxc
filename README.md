# SigmaOS-lxc

SigmaOS unprivileged system container manager & rootfs lifecycle controller (`sigmaos-lxc`).

## Capabilities

- **Unprivileged Container Configs:** Generates `lxc` config files with mandatory `u 0 100000 65536` / `g 0 100000 65536` `idmap` entries, `veth` networking, and `cgroup2` memory limits.
- **Lifecycle Management (`create`, `start`, `stop`, `list`):** Enforces pinned suites (rejecting `stable`/`testing`), blocks `..` path traversal, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
