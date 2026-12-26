#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS unprivileged system container manager & rootfs lifecycle controller (`SigmaOS-lxc`).
//!
//! Provides deterministic `lxc` config parsing/rendering with mandatory
//! unprivileged UID/GID `idmap` validation, pinned-suite template checks,
//! path-traversal guards, and `--dry-run`/`--apply` container lifecycle state.

use std::fs;
use std::path::{Component, Path, PathBuf};

use thiserror::Error;

/// Errors returned by `SigmaOS-lxc`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LxcError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Floating suite name (e.g. `stable`, `testing`) is disallowed.
    #[error("floating suite '{0}' is disallowed; use a pinned suite")]
    FloatingSuite(String),

    /// Validation or configuration error.
    #[error("container validation error: {0}")]
    Validation(String),

    /// Container already exists.
    #[error("container '{0}' already exists")]
    AlreadyExists(String),

    /// Container was not found.
    #[error("container '{0}' not found")]
    NotFound(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Floating suite names rejected for reproducible container templates.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// Container runtime state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerState {
    /// Container is stopped.
    Stopped,
    /// Container is running.
    Running,
}

impl ContainerState {
    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stopped => "STOPPED",
            Self::Running => "RUNNING",
        }
    }

    /// Parse state string.
    pub fn parse(raw: &str) -> Result<Self, LxcError> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "STOPPED" => Ok(Self::Stopped),
            "RUNNING" => Ok(Self::Running),
            other => Err(LxcError::Validation(format!(
                "invalid container state '{other}'"
            ))),
        }
    }
}

/// Unprivileged container configuration model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LxcConfig {
    /// Container name (`lxc.uts.name`).
    pub name: String,
    /// Pinned base suite.
    pub suite: String,
    /// Rootfs directory path (`lxc.rootfs.path`).
    pub rootfs_path: String,
    /// Unprivileged UID mapping (`lxc.idmap = u ...`).
    pub uid_map: String,
    /// Unprivileged GID mapping (`lxc.idmap = g ...`).
    pub gid_map: String,
    /// Network link interface (`lxc.net.0.link`).
    pub net_link: String,
    /// Cgroup v2 memory limit (`lxc.cgroup2.memory.max`).
    pub memory_max: String,
}

/// Validate that a path contains no `..` parent traversal.
pub fn validate_safe_path(path: &Path) -> Result<(), LxcError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(LxcError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate a container name (lowercase ASCII alphanumeric, `-`, `_`, >= 2 chars).
pub fn validate_container_name(name: &str) -> Result<(), LxcError> {
    let trimmed = name.trim();
    if trimmed.len() < 2
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
    {
        return Err(LxcError::Validation(format!(
            "invalid container name '{trimmed}'"
        )));
    }
    Ok(())
}

/// Validate a pinned suite name, rejecting floating suites.
pub fn validate_suite(suite: &str) -> Result<(), LxcError> {
    let trimmed = suite.trim();
    if trimmed.is_empty() {
        return Err(LxcError::Validation("suite cannot be empty".into()));
    }
    if FLOATING_SUITES.contains(&trimmed) {
        return Err(LxcError::FloatingSuite(trimmed.to_string()));
    }
    Ok(())
}

/// Render an unprivileged `lxc` config file string.
pub fn render_config(cfg: &LxcConfig) -> Result<String, LxcError> {
    validate_container_name(&cfg.name)?;
    validate_suite(&cfg.suite)?;
    validate_safe_path(Path::new(&cfg.rootfs_path))?;
    if !cfg.uid_map.starts_with("u ") || !cfg.gid_map.starts_with("g ") {
        return Err(LxcError::Validation(
            "unprivileged containers require both 'u ...' and 'g ...' idmap entries".into(),
        ));
    }

    Ok(format!(
        "# SigmaOS unprivileged container configuration\n\
         lxc.uts.name = {name}\n\
         lxc.rootfs.path = dir:{rootfs}\n\
         lxc.idmap = {uid}\n\
         lxc.idmap = {gid}\n\
         lxc.net.0.type = veth\n\
         lxc.net.0.link = {link}\n\
         lxc.net.0.flags = up\n\
         lxc.cgroup2.memory.max = {mem}\n\
         lxc.apparmor.profile = generated\n",
        name = cfg.name,
        rootfs = cfg.rootfs_path,
        uid = cfg.uid_map,
        gid = cfg.gid_map,
        link = cfg.net_link,
        mem = cfg.memory_max
    ))
}

/// Create an unprivileged container definition under `state_dir`.
pub fn create_container(
    state_dir: &Path,
    name: &str,
    suite: &str,
    memory_max: &str,
    dry_run: bool,
) -> Result<LxcConfig, LxcError> {
    validate_safe_path(state_dir)?;
    validate_container_name(name)?;
    validate_suite(suite)?;

    let container_dir = state_dir.join(name);
    if container_dir.exists() {
        return Err(LxcError::AlreadyExists(name.to_string()));
    }
    let rootfs = container_dir.join("rootfs");
    let cfg = LxcConfig {
        name: name.to_string(),
        suite: suite.to_string(),
        rootfs_path: rootfs.display().to_string(),
        uid_map: "u 0 100000 65536".into(),
        gid_map: "g 0 100000 65536".into(),
        net_link: "sigmaosbr0".into(),
        memory_max: memory_max.to_string(),
    };
    let rendered = render_config(&cfg)?;

    if !dry_run {
        fs::create_dir_all(&rootfs).map_err(|e| LxcError::Io(e.to_string()))?;
        fs::write(container_dir.join("config"), rendered)
            .map_err(|e| LxcError::Io(e.to_string()))?;
        fs::write(
            container_dir.join("state"),
            ContainerState::Stopped.as_str(),
        )
        .map_err(|e| LxcError::Io(e.to_string()))?;
    }

    Ok(cfg)
}

/// Build `lxc-usernsexec` argv for running `cmd` inside an unprivileged
/// container's UID/GID namespace mapping.
pub fn userns_exec_argv(cfg: &LxcConfig, cmd: &[String]) -> Result<Vec<String>, LxcError> {
    validate_container_name(&cfg.name)?;
    if cmd.is_empty() {
        return Err(LxcError::Validation(
            "userns-exec requires a command".into(),
        ));
    }
    let parse_map = |raw: &str, kind: &str| -> Result<String, LxcError> {
        let parts: Vec<&str> = raw.split_whitespace().collect();
        if parts.len() != 4 || parts[0] != kind {
            return Err(LxcError::Validation(format!("invalid idmap '{raw}'")));
        }
        Ok(format!(
            "{}:{}:{}:{}",
            parts[0], parts[1], parts[2], parts[3]
        ))
    };
    let mut argv = vec![
        "lxc-usernsexec".to_string(),
        "-m".to_string(),
        parse_map(&cfg.uid_map, "u")?,
        "-m".to_string(),
        parse_map(&cfg.gid_map, "g")?,
        "--".to_string(),
    ];
    argv.extend(cmd.iter().cloned());
    Ok(argv)
}

/// Transition container state (`start` -> `RUNNING`, `stop` -> `STOPPED`).
pub fn set_container_state(
    state_dir: &Path,
    name: &str,
    target: ContainerState,
    dry_run: bool,
) -> Result<ContainerState, LxcError> {
    validate_safe_path(state_dir)?;
    validate_container_name(name)?;

    let container_dir = state_dir.join(name);
    if !container_dir.is_dir() {
        return Err(LxcError::NotFound(name.to_string()));
    }
    if !dry_run {
        fs::write(container_dir.join("state"), target.as_str())
            .map_err(|e| LxcError::Io(e.to_string()))?;
    }
    Ok(target)
}

/// List containers and their current states under `state_dir`.
pub fn list_containers(state_dir: &Path) -> Result<Vec<(String, ContainerState)>, LxcError> {
    validate_safe_path(state_dir)?;
    if !state_dir.exists() {
        return Ok(Vec::new());
    }
    let mut items: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(state_dir).map_err(|e| LxcError::Io(e.to_string()))? {
        let entry = entry.map_err(|e| LxcError::Io(e.to_string()))?;
        if entry.path().is_dir() {
            items.push((
                entry.file_name().to_string_lossy().to_string(),
                entry.path(),
            ));
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out = Vec::with_capacity(items.len());
    for (name, dir) in items {
        let state_raw = fs::read_to_string(dir.join("state")).unwrap_or_else(|_| "STOPPED".into());
        let state = ContainerState::parse(&state_raw).unwrap_or(ContainerState::Stopped);
        out.push((name, state));
    }
    Ok(out)
}
