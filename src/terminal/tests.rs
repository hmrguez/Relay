use super::{Kind, LINE, Process, Terminal};
use crate::project::Agent;
use gpui::{
    Modifiers, MouseButton, ScrollDelta, ScrollWheelEvent, TestAppContext, point, px, size,
};
use std::path::Path;

#[gpui::test]
fn claude_wheel_scrolls_conversation(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut process = Process::start(
        Path::new("/private/tmp"),
        "/bin/cat",
        &[],
        Kind::Agent(Agent::Claude),
    )
    .unwrap();
    // Capture the exact bytes Relay would send to the CLI.
    let (input, rx) = std::sync::mpsc::channel();
    process.input = input;
    let parser = process.parser.clone();
    let (_, cx) = cx.add_window_view(|w, cx| {
        let terminal = Terminal::with_process(process, cx);
        gpui_component::Root::new(terminal, w, cx)
    });
    cx.simulate_resize(size(px(500.), px(300.)));
    cx.run_until_parked();
    let mut wheel = |delta| {
        cx.simulate_event(ScrollWheelEvent {
            position: point(px(1.), px(LINE + 1.)),
            delta,
            ..Default::default()
        });
        rx.try_iter().collect::<String>()
    };

    // Claude Code enables the alternate screen, mouse tracking and SGR encoding.
    parser
        .lock()
        .unwrap()
        .process(b"\x1b[?1049h\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1006h> draft");
    assert_eq!(wheel(ScrollDelta::Lines(point(0., 1.))), "\x1b[<64;1;2M");
    assert_eq!(
        wheel(ScrollDelta::Lines(point(0., -2.))),
        "\x1b[<65;1;2M".repeat(2)
    );
    assert!(wheel(ScrollDelta::Pixels(point(px(30.), px(0.)))).is_empty());
    let small = ScrollDelta::Pixels(point(px(0.), px(LINE / 3.)));
    assert!(wheel(small).is_empty());
    assert!(wheel(small).is_empty());
    assert_eq!(wheel(small), "\x1b[<64;1;2M");

    // Encoding alone does not request mouse events.
    parser
        .lock()
        .unwrap()
        .process(b"\x1b[?1003l\x1b[?1002l\x1b[?1000l");
    assert_eq!(wheel(ScrollDelta::Lines(point(0., 1.))), "\x1b[A");

    // Back in the shell, scroll the local buffer without sending any keys.
    parser.lock().unwrap().process(b"\x1b[?1006l\x1b[?1049l");
    parser.lock().unwrap().process(&b"line\r\n".repeat(50));
    assert!(wheel(ScrollDelta::Lines(point(0., 3.))).is_empty());
    assert_eq!(parser.lock().unwrap().screen().scrollback(), 3);
    assert!(wheel(ScrollDelta::Lines(point(0., -3.))).is_empty());
    assert_eq!(parser.lock().unwrap().screen().scrollback(), 0);
}

#[gpui::test]
fn click_terminal_link(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let process = Process::start(Path::new("/private/tmp"), "/bin/cat", &[], Kind::Shell).unwrap();
    let parser = process.parser.clone();
    parser.lock().unwrap().process(b"https://example.com/docs");
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let terminal = Terminal::with_process(process, cx);
        entity = Some(terminal.clone());
        gpui_component::Root::new(terminal, w, cx)
    });
    cx.simulate_resize(size(px(500.), px(300.)));
    cx.run_until_parked();
    let terminal = entity.unwrap();
    let (at, end) = cx.update(|_, cx| {
        let t = terminal.read(cx);
        let cell = |col: f32| t.origin + point(px((col + 0.5) * t.cell), px(t.line / 2.));
        (cell(5.), cell(12.))
    });
    let m = Modifiers::default();
    cx.simulate_mouse_move(at, None, m);
    cx.update(|_, cx| assert!(terminal.read(cx).hovered_link.is_some()));
    cx.simulate_mouse_down(at, MouseButton::Left, m);
    cx.simulate_mouse_move(end, MouseButton::Left, m);
    cx.simulate_mouse_up(end, MouseButton::Left, m);
    cx.update(|_, cx| assert_eq!(terminal.read(cx).selection, Some(((0, 5), (0, 12)))));
    assert_eq!(cx.opened_url(), None);

    cx.simulate_mouse_down(at, MouseButton::Left, m);
    parser
        .lock()
        .unwrap()
        .process(b"\rhttps://example.org/docs");
    cx.simulate_mouse_up(at, MouseButton::Left, m);
    assert_eq!(cx.opened_url(), None);

    parser
        .lock()
        .unwrap()
        .process(b"\rhttps://example.com/docs");
    cx.simulate_click(at, m);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/docs"));
}

impl Terminal {
    pub(crate) fn capture_input(&mut self) -> std::sync::mpsc::Receiver<String> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.process.input = tx;
        rx
    }
    pub(crate) fn simulate_output(&self, bytes: &[u8]) {
        self.process.parser.lock().unwrap().process(bytes);
    }
}
