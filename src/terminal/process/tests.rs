use super::{Path, Process, thread};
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
    let proc = Process::start(Path::new("/private/tmp"), "/bin/sh", &[], false).unwrap();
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
fn command_preserves_output_and_exit_status() {
    let proc = Process::start(
        Path::new("/private/tmp"),
        "/bin/sh",
        &["-c".into(), "pwd; echo tested; exit 17".into()],
        true,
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
        true,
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
