use super::activity::Reports;
use crate::palette::{self, Token};
use crate::project::Agent;
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use portable_pty::{
    ChildKiller, CommandBuilder, ExitStatus, MasterPty, PtySize, native_pty_system,
};
use std::{
    io::{Read, Write},
    path::Path,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use vt100::{Parser, Screen};
pub(super) enum Kind<'a> {
    Shell,
    Run(&'a [(String, String)]),
    Agent(Agent),
    ClaudeComposer,
}
pub(super) struct Replies {
    input: mpsc::Sender<String>,
    pub(super) reports: Reports,
}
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
        let _ = self.input.send(response);
    }
    fn set_window_title(&mut self, _: &mut Screen, title: &[u8]) {
        self.reports.title(title);
    }
    fn unhandled_osc(&mut self, _: &mut Screen, p: &[&[u8]]) {
        if let [b"7501", body] = p {
            if *body == b"?" && self.reports.agent.is_some() {
                // Claude Code enables status reports after feature detection.
                let _ = self.input.send("\x1b]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x07".into());
            } else {
                self.reports.update(body);
            }
            return;
        }
        if p.get(1) == Some(&b"?".as_slice()) {
            let (code, key) = match p[0] {
                b"11" => (11, Token::TERM_BG),
                b"10" => (10, Token::TERM_FG),
                _ => return,
            };
            let [_, r, g, b] = palette::value(key).to_be_bytes();
            let _ = self.input.send(format!(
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
    pub(super) exit: Arc<OnceLock<Result<ExitStatus, String>>>,
    group: Option<Pid>,
    pub(super) stopping: bool,
}
impl Drop for Process {
    fn drop(&mut self) {
        if self.group.is_some() {
            let _ = self.stop(true);
        } else if self.exit.get().is_none() {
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
    pub(super) fn stop(&mut self, force: bool) -> anyhow::Result<()> {
        if let Some(pid) = self.group
            && self.exit.get().is_none()
        {
            let signal = if force || self.stopping {
                Signal::SIGKILL
            } else {
                Signal::SIGTERM
            };
            killpg(pid, signal)?;
            self.stopping = true;
        }
        Ok(())
    }

    pub(super) fn start(
        root: &Path,
        program: &str,
        args: &[String],
        kind: Kind<'_>,
    ) -> anyhow::Result<Self> {
        let pair = native_pty_system().openpty(PtySize {
            rows: 24,
            cols: 100,
            ..Default::default()
        })?;
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.cwd(root);
        if let Kind::Run(env) = kind {
            for (key, value) in env {
                cmd.env(key, value);
            }
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        if matches!(kind, Kind::ClaudeComposer) {
            // A predicted follow-up at the cursor looks like an unsent draft.
            cmd.env("CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION", "false");
        }
        cmd.env_remove("CLAUDECODE");
        cmd.env_remove("CODEX_THREAD_ID");
        let mut reader = pair.master.try_clone_reader()?;
        let mut writer = pair.master.take_writer()?;
        let mut child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);
        // portable-pty calls setsid before exec. A run owns this process
        // group, including the shell and foreground package manager children.
        let group = if matches!(kind, Kind::Run(_)) {
            let pid = child
                .process_id()
                .filter(|&p| p > 1)
                .ok_or_else(|| anyhow::anyhow!("Missing run process ID"))?;
            Some(Pid::from_raw(pid as i32))
        } else {
            None
        };
        let killer = child.clone_killer();
        let (input, rx) = mpsc::channel::<String>();
        let parser = Arc::new(Mutex::new(Parser::new_with_callbacks(
            24,
            100,
            8000,
            Replies {
                input: input.clone(),
                reports: Reports {
                    agent: match kind {
                        Kind::ClaudeComposer => Some(Agent::Claude),
                        Kind::Agent(agent) => Some(agent),
                        _ => None,
                    },
                    ..Default::default()
                },
            },
        )));
        let changed = Arc::new(AtomicBool::new(true));
        let exit = Arc::new(OnceLock::new());
        let (screen, dirty, done) = (parser.clone(), changed.clone(), exit.clone());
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
            let _ = done.set(child.wait().map_err(|e| e.to_string()));
            dirty.store(true, Ordering::Release);
        });
        Ok(Self {
            pty: pair.master,
            killer,
            input,
            parser,
            changed,
            exit,
            group,
            stopping: false,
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
mod tests;
