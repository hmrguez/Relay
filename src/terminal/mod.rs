mod claude;
pub use claude::{ClaudeScreen, ClaudeUsage};
mod activity;
pub use activity::{Activity, AgentEvent};
mod links;
mod process;
mod render;
mod reply;
use gpui::{prelude::*, *};
use process::{Kind, Process};
use std::{path::Path, sync::atomic::Ordering, time::Duration};
const DEFAULT_CELL: f32 = 7.8;
const LINE: f32 = 18.;
#[derive(Clone, Copy)]
pub struct TerminalStyle {
    pub font_size: f32,
    pub line_height: f32,
    pub inactive_cursor: bool,
}
impl Global for TerminalStyle {}

type Coord = (u16, u16);
pub struct Terminal {
    pub focus: FocusHandle,
    process: Process,
    origin: Point<Pixels>,
    cell: f32,
    line: f32,
    scroll_pixels: f32,
    selection: Option<(Coord, Coord)>,
    hovered_link: Option<links::Link>,
    pressed_link: Option<links::Link>,
}
pub struct Exited;
impl EventEmitter<Exited> for Terminal {}
impl EventEmitter<AgentEvent> for Terminal {}

impl Terminal {
    pub fn spawn_agent(
        root: &Path,
        session: &crate::project::Session,
        resume: bool,
        markdown: bool,
        cx: &mut App,
    ) -> anyhow::Result<Entity<Self>> {
        let (program, args) = session.agent.command(&session.id, resume);
        let kind = if markdown && session.agent == crate::project::Agent::Claude {
            Kind::ClaudeComposer
        } else {
            Kind::Agent(session.agent)
        };
        Ok(Self::with_process(
            Process::start(root, &program, &args, kind)?,
            cx,
        ))
    }
    pub fn spawn(
        root: &Path,
        program: &str,
        args: &[String],
        cx: &mut App,
    ) -> anyhow::Result<Entity<Self>> {
        Ok(Self::with_process(
            Process::start(root, program, args, Kind::Shell)?,
            cx,
        ))
    }
    pub fn spawn_run(
        root: &Path,
        program: &str,
        args: &[String],
        env: &[(String, String)],
        cx: &mut App,
    ) -> anyhow::Result<Entity<Self>> {
        Ok(Self::with_process(
            Process::start(root, program, args, Kind::Run(env))?,
            cx,
        ))
    }
    fn with_process(process: Process, cx: &mut App) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            cx.spawn(async move |weak, cx| {
                loop {
                    Timer::after(Duration::from_millis(32)).await;
                    if weak
                        .update(cx, |v, cx| {
                            let ended = v.ended();
                            if ended || v.process.changed.swap(false, Ordering::AcqRel) {
                                let mut parser = v.process.parser.lock().unwrap();
                                let reports = &mut parser.callbacks_mut().reports;
                                if let Some(prefix) = reports.thread.take() {
                                    cx.emit(AgentEvent::Thread(prefix));
                                }
                                if let Some(status) = reports.status.take() {
                                    cx.emit(AgentEvent::Status(status));
                                }
                                if reports.agent.is_some() {
                                    cx.emit(AgentEvent::Output);
                                }
                                cx.notify()
                            }
                            if ended {
                                cx.emit(Exited);
                            }
                            ended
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
                line: LINE,
                origin: Default::default(),
                scroll_pixels: 0.,
                selection: None,
                hovered_link: None,
                pressed_link: None,
            }
        })
    }
    pub fn at_bottom(&self) -> bool {
        self.process.parser.lock().unwrap().screen().scrollback() == 0
    }
    pub fn ended(&self) -> bool {
        self.process.exit.get().is_some()
    }
    pub fn stopping(&self) -> bool {
        self.process.stopping && !self.ended()
    }
    pub fn stop(&mut self) -> anyhow::Result<()> {
        self.process.stop(false)
    }
    pub fn result(&self) -> Option<(String, bool)> {
        self.process.exit.get().map(|status| match status {
            _ if self.process.stopping => ("Stopped".into(), false),
            Ok(code) => (code.to_string(), code.success()),
            Err(e) => (e.clone(), false),
        })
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
    fn screen_cell(&self, p: Point<Pixels>, screen: &vt100::Screen) -> Coord {
        let (r, c) = screen.size();
        (
            ((f32::from(p.y - self.origin.y) / self.line) as u16).min(r - 1),
            ((f32::from(p.x - self.origin.x) / self.cell) as u16).min(c - 1),
        )
    }
}

#[cfg(test)]
mod tests;
