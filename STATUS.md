# SigmaOS-lxc — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS unprivileged system container manager & rootfs lifecycle controller
- **Category / Domain:** `system` (Virtualization, Containers & App Environments)
- **Primary Language:** `Rust` · **Source Files:** 2 (378 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `lxc`, `lxc-create`, `lxc-start`, `lxc-stop`, `unprivileged-containers`
- **Depends On:** `SigmaOS-bubblewrap`, `SigmaOS-cgroups`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-lxc-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Docker/Podman OCI, QEMU/KVM, Wine/Proton/Bottles, WASI/Wasmtime sandboxing, FreeBSD jails.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.
