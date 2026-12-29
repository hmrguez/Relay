use super::{Kind, Path, Process, thread};
use std::time::Duration;
#[test]
fn shrinking_keeps_prompt_and_scrollback() {
    let mut p = vt100::Parser::new(8, 50, 100);
    p.process(b"first\r\nsecond\r\nthird\r\nfourth\r\n> next");
    super::fit_screen(p.screen_mut(), 3, 50);
    assert!(p.screen().contents().ends_with("> next"));
    assert_eq!(p.screen().cursor_position(), (2, 6));
    p.screen_mut().set_scrollback(2);
    assert!(p.screen().contents().starts_with("first"));
}
#[test]
fn interactive_shell() {
    let proc = Process::start(Path::new("/private/tmp"), "/bin/sh", &[], Kind::Shell).unwrap();
    proc.resize(15, 77);
    proc.input
        .send("printf 'relay-%s' 123; stty size; pwd; exit\r".into())
        .unwrap();
    for _ in 0..100 {
        if proc.exit.get().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(30))
    }
    let text = proc.parser.lock().unwrap().screen().contents();
    assert!(
        text.contains("relay-123") && text.contains("15 77") && text.contains("/private/tmp"),
        "{text}"
    );
}

fn wait_for(condition: impl Fn() -> bool) {
    for _ in 0..200 {
        if condition() {
            return;
        }
        thread::sleep(Duration::from_millis(15));
    }
    panic!("Run did not reach expected state");
}

#[test]
fn cypress_preset_passes_env_and_working_directory_to_the_runner() {
    use crate::project::{RunConfig, TestPreset};
    use std::{fs, os::unix::fs::PermissionsExt};
    let root = tempfile::tempdir().unwrap();
    let web = root.path().join("web app");
    fs::create_dir(&web).unwrap();
    fs::write(root.path().join("yarn.lock"), "").unwrap();
    fs::write(web.join(".env.test"), "CYPRESS_sample='two words $(false)'").unwrap();
    let yarn = web.join("yarn");
    fs::write(
        &yarn,
        r#"#!/bin/sh
        test -f .env.test && test "$1" = cypress && test "$2" = run &&
        test "$#" = 2 && test "$CYPRESS_sample" = 'two words $(false)'
    "#,
    )
    .unwrap();
    fs::set_permissions(&yarn, fs::Permissions::from_mode(0o755)).unwrap();
    let run = RunConfig {
        command: TestPreset::CypressRun.command(root.path(), "web app"),
        directory: "web app".into(),
        env_file: ".env.test".into(),
        ..Default::default()
    };
    let cwd = run.cwd(root.path()).unwrap();
    let mut env = run.environment(&cwd).unwrap();
    env.push(("PATH".into(), web.display().to_string()));
    let proc = Process::start(
        &cwd,
        "/bin/sh",
        &["-c".into(), run.command],
        Kind::Run(&env),
    )
    .unwrap();
    wait_for(|| proc.exit.get().is_some());
    assert!(proc.exit.get().unwrap().as_ref().unwrap().success());
}

#[test]
fn command_preserves_output_and_exit_status() {
    let proc = Process::start(
        Path::new("/private/tmp"),
        "/bin/sh",
        &["-c".into(), "pwd; echo tested; exit 17".into()],
        Kind::Run(&[]),
    )
    .unwrap();
    wait_for(|| proc.exit.get().is_some());
    assert_eq!(proc.exit.get().unwrap().as_ref().unwrap().exit_code(), 17);
    let output = proc.parser.lock().unwrap().screen().contents();
    assert!(
        output.contains("/private/tmp") && output.contains("tested"),
        "{output}"
    );
}

#[test]
fn stopping_a_run_terminates_its_children_and_keeps_the_output() {
    let mut proc = Process::start(
        Path::new("/private/tmp"),
        "/bin/sh",
        &["-c".into(), "sleep 15 & echo started; wait".into()],
        Kind::Run(&[]),
    )
    .unwrap();
    wait_for(|| {
        proc.parser
            .lock()
            .unwrap()
            .screen()
            .contents()
            .contains("started")
    });
    proc.stop(false).unwrap();
    wait_for(|| proc.exit.get().is_some());
    assert!(
        proc.parser
            .lock()
            .unwrap()
            .screen()
            .contents()
            .contains("started")
    );
    assert!(proc.stopping);
    proc.stop(false).unwrap();
}

fn agent_parser(
    agent: super::Agent,
) -> (
    vt100::Parser<super::Replies>,
    std::sync::mpsc::Receiver<String>,
) {
    let (input, rx) = std::sync::mpsc::channel();
    let replies = super::Replies {
        input,
        reports: super::Reports {
            agent: Some(agent),
            ..Default::default()
        },
    };
    (vt100::Parser::new_with_callbacks(8, 60, 0, replies), rx)
}

#[test]
fn claude_negotiates_status_and_reports_one_turn() {
    use crate::terminal::Activity::*;
    let (mut parser, rx) = agent_parser(super::Agent::Claude);
    parser.process(b"\x1b]7501;?\x07");
    assert_eq!(
        rx.try_recv().unwrap(),
        "\x1b]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x07"
    );
    for (state, expected) in [
        ("idle", Idle),
        ("working", Working),
        ("blocked", Blocked),
        ("working", Working),
        ("done", Done),
        ("error", Error),
    ] {
        parser.process(format!("\x1b]7501;state={state}:app=claude-code\x07").as_bytes());
        assert_eq!(parser.callbacks_mut().reports.status.take(), Some(expected));
    }
    assert!(parser.screen().contents().is_empty());
    assert!(rx.try_recv().is_err());
}

#[test]
fn codex_status_survives_fragmented_output_and_ignores_nested_tasks() {
    use crate::terminal::Activity::*;
    let (mut parser, _) = agent_parser(super::Agent::Codex);
    parser.process(b"\x1b]0;01a297ec-d18a-7102-b2db-84f96...\x07\x1b]7501;state=wor");
    assert_eq!(
        parser.callbacks().reports.thread.as_deref(),
        Some("01a297ec-d18a-7102-b2db-84f96")
    );
    assert_eq!(parser.callbacks().reports.status, None);
    parser.process(b"king:app=codex\x1b\\");
    parser.process(b"\x1b]7501;state=done:app=codex:id=test\x07");
    parser.process(b"\x1b]7501;state=error:app=claude-code\x07");
    parser.process(b"\x1b]7501;state=unexpected:app=codex\x07");
    parser.process(b"Finished. Working. Thinking.\r\n");
    assert_eq!(parser.callbacks_mut().reports.status.take(), Some(Working));
    parser.process(b"\x1b]7501;state=done:app=codex\x1b\\\x1b]7501;state=idle:app=codex\x1b\\");
    assert_eq!(parser.callbacks_mut().reports.status.take(), Some(Done));
    parser.process(b"\x1b]7501;app=codex:state=clear\x07");
    assert_eq!(parser.callbacks().reports.status, Some(Unknown));
}
