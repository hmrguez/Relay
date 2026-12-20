use crate::palette::{self, Token};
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
};
use vt100::{Parser, Screen};
pub(super) struct Replies(mpsc::Sender<String>);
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

pub(super) struct Process {
    pty: Box<dyn MasterPty + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    pub(super) input: mpsc::Sender<String>,
    pub(super) parser: Arc<Mutex<Parser<Replies>>>,
    pub(super) changed: Arc<AtomicBool>,
    pub(super) exited: Arc<AtomicBool>,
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
    pub(super) fn start(root: &Path, program: &str, args: &[String]) -> anyhow::Result<Self> {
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
    pub(super) fn resize(&self, rows: u16, cols: u16) {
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
#[cfg(test)]
mod tests {
    use super::{Ordering, Path, Process, thread};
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
