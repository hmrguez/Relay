use super::*;
use crate::project::scripts;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};
use tempfile::tempdir;

fn executable(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(root: &Path, config: &RunConfig, shell: &str) -> (i32, String) {
    let cwd = config.cwd(root).unwrap();
    let (program, args) = config.launch(root, &cwd, shell.into());
    let result = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("HOME", root)
        .env("PATH", root.join("bin"))
        .env("NVM_DIR", root.join("mock nvm"))
        .output()
        .unwrap();
    assert!(
        result.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    (
        result.status.code().unwrap(),
        String::from_utf8(result.stdout).unwrap(),
    )
}

fn project() -> tempfile::TempDir {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("bin")).unwrap();
    fs::create_dir(root.join("mock nvm")).unwrap();
    fs::write(root.join(".nvmrc"), "22").unwrap();
    fs::write(
        root.join("mock nvm/nvm.sh"),
        r#"
        nvm() {
            [ "$1" = use ] || return 23
            export PATH="$NVM_DIR:$PATH"
            export NODE_SELECTED=yes
        }
    "#,
    )
    .unwrap();
    executable(
        &root.join("mock nvm/corepack"),
        r#"
        printf '%s\n' "$NODE_SELECTED" "$#" "$@"
        exit 17
    "#,
    );
    fs::write(
        root.join("package.json"),
        r#"{
        "packageManager": "pnpm@9.0.0",
        "scripts": {"dev '$(touch injected)": "ignored"}
    }"#,
    )
    .unwrap();
    dir
}

#[test]
fn script_selects_node_before_corepack_and_passes_a_literal_argument() {
    let dir = project();
    let root = dir.path();
    let script = &scripts(root)[0];
    assert_eq!(
        run(root, script, "/bin/zsh"),
        (17, "yes\n3\npnpm\nrun\ndev '$(touch injected)\n".into())
    );
}

#[test]
fn saved_commands_inherit_workspace_pins_and_preserve_shell_syntax() {
    let dir = project();
    let root = dir.path();
    let sub = root.join("web app");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("package.json"), "{}").unwrap();
    let config = RunConfig {
        command: r#"arg="two words" && PORT=3000 pnpm run "$arg""#.into(),
        directory: "web app".into(),
        ..Default::default()
    };
    for shell in ["/bin/zsh", "/bin/bash"] {
        assert_eq!(
            run(root, &config, shell),
            (17, "yes\n3\npnpm\nrun\ntwo words\n".into())
        );
    }
    fs::write(
        sub.join("package.json"),
        r#"{"packageManager":"npm@10.0.0"}"#,
    )
    .unwrap();
    let local = RunConfig {
        command: "npm test".into(),
        ..config
    };
    assert_eq!(
        run(root, &local, "/bin/zsh"),
        (17, "yes\n2\nnpm\ntest\n".into())
    );
}

#[test]
fn unavailable_tools_fall_back_but_failed_node_selection_stops_the_run() {
    let dir = project();
    let root = dir.path();
    let script = &scripts(root)[0];
    executable(&root.join("bin/pnpm"), r#"printf 'direct %s' "$1""#);
    let init = root.join("mock nvm/nvm.sh");
    fs::write(&init, "nvm() { return 42; }").unwrap();
    assert_eq!(run(root, script, "/bin/zsh"), (42, String::new()));
    // Keep the test isolated even on machines with Homebrew's nvm.sh.
    fs::write(init, "# nvm unavailable\n").unwrap();
    assert_eq!(run(root, script, "/bin/zsh"), (0, "direct run".into()));
}

#[test]
fn bun_uses_node_setup_without_corepack() {
    let dir = project();
    let root = dir.path();
    fs::write(
        root.join("package.json"),
        r#"{"packageManager":"bun@1.2.0","scripts":{"dev":"unused"}}"#,
    )
    .unwrap();
    executable(
        &root.join("bin/bun"),
        r#"printf 'bun %s %s' "$NODE_SELECTED" "$1""#,
    );
    assert_eq!(
        run(root, &scripts(root)[0], "/bin/zsh"),
        (0, "bun yes run".into())
    );
}
