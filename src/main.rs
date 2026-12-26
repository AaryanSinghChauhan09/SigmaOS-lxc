#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS unprivileged system container CLI (`sigmaos-lxc`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_lxc_lib::{
    create_container, list_containers, set_container_state, userns_exec_argv, ContainerState,
    LxcConfig, LxcError,
};

fn print_usage() {
    println!(
        "sigmaos-lxc — SigmaOS unprivileged system container manager\n\
         \n\
         USAGE:\n\
         \tsigmaos-lxc [--json] [--dry-run|--apply] [--state-dir <dir>] <COMMAND> [ARGS]\n\
         \n\
         COMMANDS:\n\
         \tcreate <name> [--suite <trixie>] [--memory <512M>]\n\
         \tstart <name>\n\
         \tstop <name>\n\
         \tuserns-exec <name> -- <cmd...>\n\
         \tlist\n\
         \t--help | --version"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, LxcError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut state_dir = PathBuf::from("/var/lib/sigmaos-lxc");
    let mut pos: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "--state-dir" if i + 1 < args.len() => {
                state_dir = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            "-V" | "--version" => {
                return Ok(format!("sigmaos-lxc {}", env!("CARGO_PKG_VERSION")));
            }
            "--" => {
                pos.extend_from_slice(&args[i + 1..]);
                break;
            }
            _ => pos.push(args[i].clone()),
        }
        i += 1;
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "create" => {
            let name = rest
                .first()
                .ok_or_else(|| LxcError::Validation("create requires <name>".into()))?;
            let suite = flag_value(rest, "--suite").unwrap_or_else(|| "trixie".into());
            let mem = flag_value(rest, "--memory").unwrap_or_else(|| "512M".into());
            let cfg = create_container(&state_dir, name, &suite, &mem, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"dry_run\":{},\"name\":\"{}\",\"suite\":\"{}\",\"rootfs\":\"{}\"}}",
                    dry_run,
                    json_escape(&cfg.name),
                    json_escape(&cfg.suite),
                    json_escape(&cfg.rootfs_path)
                ))
            } else {
                Ok(format!(
                    "create {} (suite={}, mem={}, dry_run={})",
                    cfg.name, cfg.suite, cfg.memory_max, dry_run
                ))
            }
        }
        "start" | "stop" => {
            let name = rest
                .first()
                .ok_or_else(|| LxcError::Validation(format!("{cmd} requires <name>")))?;
            let target = if cmd == "start" {
                ContainerState::Running
            } else {
                ContainerState::Stopped
            };
            let st = set_container_state(&state_dir, name, target, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"dry_run\":{},\"name\":\"{}\",\"state\":\"{}\"}}",
                    dry_run,
                    json_escape(name),
                    st.as_str()
                ))
            } else {
                Ok(format!("{name}: {} (dry_run={dry_run})", st.as_str()))
            }
        }
        "userns-exec" => {
            let name = rest
                .first()
                .ok_or_else(|| LxcError::Validation("userns-exec requires <name>".into()))?;
            let cmd = &rest[1..];
            let cfg = LxcConfig {
                name: name.clone(),
                suite: "trixie".into(),
                rootfs_path: state_dir.join(name).join("rootfs").display().to_string(),
                uid_map: "u 0 100000 65536".into(),
                gid_map: "g 0 100000 65536".into(),
                net_link: "sigmaosbr0".into(),
                memory_max: "512M".into(),
            };
            let argv = userns_exec_argv(&cfg, cmd)?;
            if json_mode {
                let items: Vec<String> = argv
                    .iter()
                    .map(|a| format!("\"{}\"", json_escape(a)))
                    .collect();
                Ok(format!(
                    "{{\"status\":\"ok\",\"dry_run\":{},\"argv\":[{}]}}",
                    dry_run,
                    items.join(",")
                ))
            } else {
                Ok(argv.join(" "))
            }
        }
        "list" => {
            let rows = list_containers(&state_dir)?;
            if json_mode {
                let items: Vec<String> = rows
                    .iter()
                    .map(|(n, s)| {
                        format!(
                            "{{\"name\":\"{}\",\"state\":\"{}\"}}",
                            json_escape(n),
                            s.as_str()
                        )
                    })
                    .collect();
                Ok(format!("{{\"containers\":[{}]}}", items.join(",")))
            } else {
                Ok(rows
                    .iter()
                    .map(|(n, s)| format!("{n}\t{}", s.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        }
        other => Err(LxcError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
