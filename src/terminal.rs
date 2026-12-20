use crate::palette::{self, Token};
use gpui::{prelude::*, *};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use vt100::{Color, Parser, Screen};

const DEFAULT_CELL: f32 = 7.8;
const LINE: f32 = 18.;
type Coord = (u16, u16);
struct Replies(mpsc::Sender<String>);
impl vt100::Callbacks for Replies {
    fn unhandled_csi(
        &mut self,
        s: &mut Screen,
        i: Option<u8>,
        _: Option<u8>,
        p: &[&[u16]],
        c: char,
    ) {
        let response = match (
            i,
            c,
            p.first().and_then(|v| v.first()).copied().unwrap_or(0),
        ) {
            (None, 'n', 6) => {
                let (r, col) = s.cursor_position();
                format!("\x1b[{};{}R", r + 1, col + 1)
            }
            (None, 'n', 5) => "\x1b[0n".into(),
            (None, 'c', 0) => "\x1b[?1;2c".into(),
            (Some(b'>'), 'c', _) => "\x1b[>0;0;0c".into(),
            (Some(b'?'), 'u', _) => "\x1b[?0u".into(),
            _ => return,
        };
        let _ = self.0.send(response);
    }
    fn unhandled_osc(&mut self, _: &mut Screen, p: &[&[u8]]) {
        if p.get(1) == Some(&b"?".as_slice()) {
            let (code, key) = match p[0] {
                b"11" => (11, Token::TERM_BG),
                b"10" => (10, Token::TERM_FG),
                _ => return,
            };
            let [_, r, g, b] = palette::value(key).to_be_bytes();
            let _ = self.0.send(format!(
                "\x1b]{code};rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}\x1b\\"
            ));
        }
    }
}

struct Process {
    pty: Box<dyn MasterPty + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    input: mpsc::Sender<String>,
    parser: Arc<Mutex<Parser<Replies>>>,
    changed: Arc<AtomicBool>,
    exited: Arc<AtomicBool>,
}
impl Drop for Process {
    fn drop(&mut self) {
        if !self.exited.load(Ordering::Acquire) {
            let _ = self.killer.kill();
        }
    }
}
// vt100 truncates rows from the bottom when the viewport shrinks. Scroll the
// prompt into the retained region first. Use a separate decoder so a partial
// escape sequence or UTF-8 character from the PTY can still finish normally.
fn fit_screen(screen: &mut Screen, rows: u16, cols: u16) {
    let (row, _) = screen.cursor_position();
    if row >= rows && !screen.alternate_screen() {
        let mut scroll = Parser::new(1, 1, 0);
        std::mem::swap(scroll.screen_mut(), screen);
        scroll.process(format!("\x1b[{}S", row - rows + 1).as_bytes());
        std::mem::swap(scroll.screen_mut(), screen);
    }
    screen.set_size(rows, cols);
}
impl Process {
    fn start(root: &Path, program: &str, args: &[String]) -> anyhow::Result<Self> {
        let pair = native_pty_system().openpty(PtySize {
            rows: 24,
            cols: 100,
            ..Default::default()
        })?;
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.cwd(root);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env_remove("CLAUDECODE");
        cmd.env_remove("CODEX_THREAD_ID");
        let mut reader = pair.master.try_clone_reader()?;
        let mut writer = pair.master.take_writer()?;
        let mut child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);
        let killer = child.clone_killer();
        let (input, rx) = mpsc::channel::<String>();
        let parser = Arc::new(Mutex::new(Parser::new_with_callbacks(
            24,
            100,
            8000,
            Replies(input.clone()),
        )));
        let changed = Arc::new(AtomicBool::new(true));
        let exited = Arc::new(AtomicBool::new(false));
        let (screen, dirty, done) = (parser.clone(), changed.clone(), exited.clone());
        thread::spawn(move || {
            for msg in rx {
                if writer
                    .write_all(msg.as_bytes())
                    .and_then(|_| writer.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        thread::spawn(move || {
            let mut buf = [0; 16384];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                screen.lock().unwrap().process(&buf[..n]);
                dirty.store(true, Ordering::Release);
            }
            let _ = child.wait();
            done.store(true, Ordering::Release);
            dirty.store(true, Ordering::Release);
        });
        Ok(Self {
            pty: pair.master,
            killer,
            input,
            parser,
            changed,
            exited,
        })
    }
    fn resize(&self, rows: u16, cols: u16) {
        let mut parser = self.parser.lock().unwrap();
        if parser.screen().size() != (rows, cols) {
            fit_screen(parser.screen_mut(), rows, cols);
            let _ = self.pty.resize(PtySize {
                rows,
                cols,
                ..Default::default()
            });
            self.changed.store(true, Ordering::Release);
        }
    }
}

pub struct Terminal {
    pub focus: FocusHandle,
    process: Process,
    origin: Point<Pixels>,
    cell: f32,
    selection: Option<(Coord, Coord)>,
}
impl Terminal {
    pub fn spawn(
        root: &Path,
        program: &str,
        args: &[String],
        cx: &mut App,
    ) -> anyhow::Result<Entity<Self>> {
        let process = Process::start(root, program, args)?;
        Ok(cx.new(|cx: &mut Context<Self>| {
            cx.spawn(async move |weak, cx| {
                loop {
                    Timer::after(Duration::from_millis(32)).await;
                    if weak
                        .update(cx, |v, cx| {
                            if v.process.changed.swap(false, Ordering::AcqRel) {
                                cx.notify()
                            }
                            v.ended()
                        })
                        .unwrap_or(true)
                    {
                        break;
                    }
                }
            })
            .detach();
            Self {
                focus: cx.focus_handle(),
                process,
                cell: DEFAULT_CELL,
                origin: Default::default(),
                selection: None,
            }
        }))
    }
    pub fn ended(&self) -> bool {
        self.process.exited.load(Ordering::Acquire)
    }
    pub fn send_tab(&self, reverse: bool) {
        let _ = self
            .process
            .input
            .send(if reverse { "\x1b[Z" } else { "\t" }.into());
    }
    pub fn paste(&self, mut text: String) {
        if self
            .process
            .parser
            .lock()
            .unwrap()
            .screen()
            .bracketed_paste()
        {
            text = format!("\x1b[200~{text}\x1b[201~")
        }
        let _ = self.process.input.send(text);
    }
    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let m = key.modifiers;
        let k = key.key.as_str();
        if m.platform && k == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                self.paste(text)
            }
        } else if m.platform && k == "c" {
            if let Some((a, b)) = self.selection {
                let ((r, c), (y, x)) = (a.min(b), a.max(b));
                let text = self
                    .process
                    .parser
                    .lock()
                    .unwrap()
                    .screen()
                    .contents_between(r, c, y, x + 1);
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
        } else {
            let mut parser = self.process.parser.lock().unwrap();
            let prefix = if parser.screen().application_cursor() {
                "\x1bO"
            } else {
                "\x1b["
            };
            let text = match k {
                "left" if m.platform => "\x01".into(),
                "right" if m.platform => "\x05".into(),
                "backspace" if m.platform => "\x15".into(),
                _ if m.platform => return,
                "enter" if m.shift || m.alt => "\x1b\r".into(),
                "enter" => "\r".into(),
                "backspace" if m.alt => "\x17".into(),
                "backspace" => "\x7f".into(),
                "tab" if m.shift => "\x1b[Z".into(),
                "tab" => "\t".into(),
                "escape" => "\x1b".into(),
                "left" if m.alt => "\x1bb".into(),
                "right" if m.alt => "\x1bf".into(),
                "left" => format!("{prefix}D"),
                "right" => format!("{prefix}C"),
                "up" => format!("{prefix}A"),
                "down" => format!("{prefix}B"),
                "home" => "\x1b[H".into(),
                "end" => "\x1b[F".into(),
                "delete" => "\x1b[3~".into(),
                "pageup" => "\x1b[5~".into(),
                "pagedown" => "\x1b[6~".into(),
                "space" => " ".into(),
                _ if m.control && k.len() == 1 => ((k.as_bytes()[0] & 31) as char).to_string(),
                _ => key.key_char.clone().unwrap_or_else(|| {
                    if k.chars().count() == 1 {
                        if m.shift { k.to_uppercase() } else { k.into() }
                    } else {
                        String::new()
                    }
                }),
            };
            self.selection = None;
            parser.screen_mut().set_scrollback(0);
            let _ = self.process.input.send(text);
        }
        cx.stop_propagation();
        cx.notify();
    }
    fn cell_at(&self, p: Point<Pixels>) -> Coord {
        let (r, c) = self.process.parser.lock().unwrap().screen().size();
        (
            ((f32::from(p.y - self.origin.y) / LINE) as u16).min(r - 1),
            ((f32::from(p.x - self.origin.x) / self.cell) as u16).min(c - 1),
        )
    }
}
fn color(c: Color, default: u32, base: &[u32; 16]) -> Hsla {
    rgb(match c {
        Color::Default => default,
        Color::Rgb(r, g, b) => u32::from_be_bytes([0, r, g, b]),
        Color::Idx(i) if i < 16 => base[i as usize],
        Color::Idx(i) if i >= 232 => u32::from(8 + (i - 232) * 10) * 0x10101,
        Color::Idx(i) => {
            let n = i - 16;
            let f = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            u32::from_be_bytes([0, f(n / 36), f(n / 6 % 6), f(n % 6)])
        }
    })
    .into()
}
impl Render for Terminal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let base = palette::ANSI.map(palette::value);
        let fg_default = palette::value(Token::TERM_FG);
        let bg_default = palette::value(Token::TERM_BG);
        let family = gpui_component::Theme::global(cx).mono_font_family.clone();
        let text = window.text_system();
        let id = text.resolve_font(&font(family.clone()));
        let cell = text
            .advance(id, px(13.), '0')
            .map(|s| f32::from(s.width))
            .ok()
            .filter(|w| *w > 0.)
            .unwrap_or(DEFAULT_CELL);
        self.cell = cell;
        let mut view = div()
            .bg(rgb(bg_default))
            .id("pty")
            .size_full()
            .relative()
            .overflow_hidden()
            .cursor_text()
            .track_focus(&self.focus)
            .font_family(family)
            .text_size(px(13.))
            .line_height(px(LINE))
            .whitespace_nowrap()
            .child(
                canvas(
                    move |b, _, cx| {
                        let _ = weak.update(cx, |v, _| {
                            v.origin = b.origin;
                            v.process.resize(
                                ((f32::from(b.size.height) / LINE) as u16).max(2),
                                ((f32::from(b.size.width) / cell) as u16).max(10),
                            );
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, w, cx| {
                    w.focus(&v.focus);
                    let p = v.cell_at(e.position);
                    v.selection = Some((p, p));
                    cx.notify()
                }),
            )
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if e.dragging()
                    && let Some((a, _)) = v.selection
                {
                    v.selection = Some((a, v.cell_at(e.position)));
                    cx.notify()
                }
            }))
            .on_scroll_wheel(cx.listener(|v, e: &ScrollWheelEvent, _, cx| {
                let mut parser = v.process.parser.lock().unwrap();
                let screen = parser.screen_mut();
                let dy = f32::from(e.delta.pixel_delta(px(LINE)).y);
                if screen.alternate_screen() {
                    let _ = v
                        .process
                        .input
                        .send(if dy > 0. { "\x1b[A" } else { "\x1b[B" }.into());
                } else {
                    screen.set_scrollback(
                        screen
                            .scrollback()
                            .saturating_add_signed((dy / LINE).round() as isize),
                    );
                }
                v.selection = None;
                cx.notify()
            }));
        let parser = self.process.parser.lock().unwrap();
        let s = parser.screen();
        let (rows, cols) = s.size();
        for row in 0..rows {
            let mut line = String::new();
            let mut spans: Vec<(std::ops::Range<usize>, HighlightStyle)> = vec![];
            for col in 0..cols {
                let Some(cell) = s.cell(row, col) else {
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let start = line.len();
                if cell.has_contents() {
                    line.push_str(cell.contents())
                } else {
                    line.push(' ')
                }
                let mut fg = color(cell.fgcolor(), fg_default, &base);
                let mut bg = color(cell.bgcolor(), bg_default, &base);
                if cell.inverse() {
                    std::mem::swap(&mut fg, &mut bg)
                }
                if self
                    .selection
                    .is_some_and(|(a, b)| a != b && (a.min(b)..=a.max(b)).contains(&(row, col)))
                {
                    bg = palette::tone(Token::SELECTION).into()
                }
                let style = HighlightStyle {
                    color: Some(fg),
                    background_color: Some(bg),
                    font_weight: cell.bold().then_some(FontWeight::BOLD),
                    font_style: cell.italic().then_some(FontStyle::Italic),
                    fade_out: cell.dim().then_some(0.35),
                    ..Default::default()
                };
                if let Some((range, last)) = spans.last_mut()
                    && *last == style
                {
                    range.end = line.len()
                } else {
                    spans.push((start..line.len(), style))
                }
            }
            if !line.trim().is_empty() || spans.len() > 1 {
                view = view.child(
                    div()
                        .absolute()
                        .top(px(row as f32 * LINE))
                        .child(StyledText::new(line).with_highlights(spans)),
                );
            }
        }
        if !s.hide_cursor() && s.scrollback() == 0 && !self.ended() {
            let (r, c) = s.cursor_position();
            view = view.child(
                div()
                    .absolute()
                    .left(px(c as f32 * cell))
                    .top(px(r as f32 * LINE))
                    .w(px(cell))
                    .h(px(LINE))
                    .border_1()
                    .border_color(palette::tone(Token::CARET))
                    .when(self.focus.is_focused(window), |d| {
                        d.bg(Hsla::from(palette::tone(Token::CARET)).opacity(0.27))
                    }),
            );
        }
        view
    }
}
#[cfg(test)]
mod tests {
    use super::{Duration, Ordering, Path, Process, thread};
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
        let proc = Process::start(Path::new("/private/tmp"), "/bin/sh", &[]).unwrap();
        proc.resize(15, 77);
        proc.input
            .send("printf 'relay-%s' 123; stty size; pwd; exit\r".into())
            .unwrap();
        for _ in 0..100 {
            if proc.exited.load(Ordering::Acquire) {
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
}
