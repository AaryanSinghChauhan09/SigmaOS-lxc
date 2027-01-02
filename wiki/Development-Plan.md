# SigmaOS-lxc — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Virtualization, Containers & App Environments · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** SigmaOS unprivileged system container manager & rootfs lifecycle controller
- **Language / Scope:** `Rust` (2 source files, 446 non-empty LOC, 1 test files)
- **Provides:** `lxc`, `lxc-create`, `lxc-start`, `lxc-stop`, `unprivileged-containers`
- **Depends On:** `SigmaOS-bubblewrap`, `SigmaOS-cgroups`
- **Test Evidence:** cargo test --offline (4 AAA integration tests: create/start/stop/list lifecycle, floating-suite & traversal rejection, unprivileged idmap enforcement, missing container guard)

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-lxc` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Docker/Podman OCI, QEMU/KVM, Wine/Proton/Bottles, WASI/Wasmtime sandboxing, FreeBSD jails.
- **Debian / Stable Baseline:** Debian unprivileged user namespaces, `qemu-system`/`libvirt`, and OCI container isolation
- **Cross-Distro Inspiration:** Qubes OS compartment/disposable-VM isolation (`sys-net`/`sys-firewall`/`qrexec`), Fedora Toolbox/Podman, and Mint sandboxed app-runner ergonomics
- **Domain Engineering Rule:** Drop capabilities by default, validate image digests/paths, and clean up overlay/namespace state on failure.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Wire userns-exec and veth bridge setup into SigmaOS-pve-manager pct backend

### Phase 2 — Open-Source OS Parity & Hardening
- Add unit/integration tests for manifest validation, sandbox flags, and error-path cleanup.
- Document OCI/VM/Wine bridge compatibility in `wiki/`.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
