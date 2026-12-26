use std::fs;
use std::path::Path;

use sigmaos_lxc_lib::{
    create_container, list_containers, render_config, set_container_state, validate_safe_path,
    ContainerState, LxcConfig, LxcError,
};

#[test]
fn create_start_stop_and_list_lifecycle() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_lxc_lifecycle_test");
    let _ = fs::remove_dir_all(&root);

    // Act
    let dry =
        create_container(&root, "sigma-box", "trixie", "512M", true).expect("dry create succeeds");
    let exists_dry = root.join("sigma-box").exists();
    create_container(&root, "sigma-box", "trixie", "512M", false).expect("apply create succeeds");
    set_container_state(&root, "sigma-box", ContainerState::Running, false)
        .expect("start succeeds");
    let running = list_containers(&root).expect("list succeeds");
    set_container_state(&root, "sigma-box", ContainerState::Stopped, false).expect("stop succeeds");
    let stopped = list_containers(&root).expect("list succeeds");
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert_eq!(dry.name, "sigma-box");
    assert!(!exists_dry);
    assert_eq!(running, vec![("sigma-box".into(), ContainerState::Running)]);
    assert_eq!(stopped, vec![("sigma-box".into(), ContainerState::Stopped)]);
}

#[test]
fn rejects_floating_suites_and_path_traversal() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_lxc_reject_test");
    let bad_path = Path::new("../escape");

    // Act
    let suite_err = create_container(&root, "box1", "stable", "256M", true)
        .expect_err("floating suite must fail");
    let trav_err = validate_safe_path(bad_path).expect_err("traversal must fail");

    // Assert
    assert_eq!(suite_err, LxcError::FloatingSuite("stable".into()));
    assert!(matches!(trav_err, LxcError::UnsafePath(_)));
}

#[test]
fn render_config_requires_unprivileged_idmaps() {
    // Arrange
    let cfg = LxcConfig {
        name: "privbox".into(),
        suite: "trixie".into(),
        rootfs_path: "/var/lib/sigmaos-lxc/privbox/rootfs".into(),
        uid_map: String::new(),
        gid_map: String::new(),
        net_link: "sigmaosbr0".into(),
        memory_max: "512M".into(),
    };

    // Act
    let err = render_config(&cfg).expect_err("missing idmaps must fail");

    // Assert
    assert!(matches!(err, LxcError::Validation(_)));
}

#[test]
fn start_unknown_container_returns_not_found() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_lxc_missing_test");
    let _ = fs::remove_dir_all(&root);

    // Act
    let err = set_container_state(&root, "ghost", ContainerState::Running, true)
        .expect_err("unknown container must fail");

    // Assert
    assert_eq!(err, LxcError::NotFound("ghost".into()));
}

#[test]
fn userns_exec_builds_unprivileged_mapping_argv() {
    // Arrange
    let cfg = LxcConfig {
        name: "sigma-box".into(),
        suite: "trixie".into(),
        rootfs_path: "/var/lib/sigmaos-lxc/sigma-box/rootfs".into(),
        uid_map: "u 0 100000 65536".into(),
        gid_map: "g 0 100000 65536".into(),
        net_link: "sigmaosbr0".into(),
        memory_max: "512M".into(),
    };

    // Act
    let argv =
        sigmaos_lxc_lib::userns_exec_argv(&cfg, &["id".into()]).expect("userns_exec_argv succeeds");

    // Assert
    assert_eq!(
        argv,
        vec![
            "lxc-usernsexec",
            "-m",
            "u:0:100000:65536",
            "-m",
            "g:0:100000:65536",
            "--",
            "id"
        ]
    );
}
