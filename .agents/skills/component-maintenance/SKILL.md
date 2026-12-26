---
name: component-maintenance
description: Maintain this SigmaOS component's implementation, tests, security defaults, and fleet contract.
---

# SigmaOS-lxc Component Maintenance Skill

- **Status:** Implemented & verified (`5` AAA integration tests passing; `fmt` + `clippy -D warnings` clean; unprivileged `uid_map`/`gid_map`, `userns-exec` / `lxc-usernsexec` argv builder, pinned suite validation, `--dry-run`/`--apply` safety).
- Read `COMPONENT.toml`, `STATUS.md`, and `wiki/` before editing.
- Follow SigmaOS & Debian engineering principles: `#![forbid(unsafe_code)]`, `#![deny(clippy::all)]`, no stubs, SigmaOS identity only, `GPL-3.0-or-later`, single `main` branch, zero hardcoded secrets, path-traversal guards, pinned suites (no `stable`/`testing`), SOLID/GRASP, CQS/CQRS, Law of Demeter, Separation of Mechanism & Policy, Gall's Law, Power of Ten, Boy Scout Rule, and AAA + FIRST tests.
- Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test --offline` before committing.
