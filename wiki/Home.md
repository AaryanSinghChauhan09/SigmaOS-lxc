# SigmaOS-lxc

SigmaOS unprivileged system container manager & rootfs lifecycle controller

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `lxc`, `lxc-create`, `lxc-start`, `lxc-stop`, `unprivileged-containers`
- **Depends on:** `SigmaOS-bubblewrap`, `SigmaOS-cgroups`
- **Test evidence:** `cargo test --offline (4 AAA integration tests: create/start/stop/list lifecycle, floating-suite & traversal rejection, unprivileged idmap enforcement, missing container guard)`
- **Next milestone:** Wire userns-exec and veth bridge setup into SigmaOS-pve-manager pct backend

## Overview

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

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-bubblewrap](https://github.com/AaryanSinghChauhan09/SigmaOS-bubblewrap) — declared dependency

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-lxc)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
