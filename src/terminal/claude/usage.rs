use crate::{
    project::Agent,
    terminal::{Kind, Process, Terminal},
};
use gpui::Timer;
use std::{path::PathBuf, sync::atomic::Ordering, time::Duration};
use vt100::Screen;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClaudeUsage {
    pub session: u8,
    pub week: Option<u8>,
}

impl ClaudeUsage {
    // /usage is interactive. An isolated PTY avoids typing over a live prompt
    // or dismissing a permission dialog. Safe mode skips project hooks and MCP.
    pub async fn fetch(root: PathBuf) -> Option<Self> {
        if cfg!(test) {
            // GPUI tests use simulated sessions. Never launch the user's CLI.
            return None;
        }
        let process = Process::start(
            &root,
            &Agent::claude_program(),
            &["--safe-mode".into(), "/usage".into()],
            Kind::Run(&[]),
        )
        .ok()?;
        process.resize(60, 110);
        Self::wait(process).await
    }

    async fn wait(process: Process) -> Option<Self> {
        // Dropping the process also stops it on timeout or task cancellation.
        for _ in 0..100 {
            Timer::after(Duration::from_millis(100)).await;
            if process.changed.swap(false, Ordering::AcqRel)
                && let Some(usage) = Self::read(process.parser.lock().unwrap().screen())
            {
                return Some(usage);
            }
            if process.exit.get().is_some() {
                break;
            }
        }
        None
    }

    fn read(screen: &Screen) -> Option<Self> {
        if screen.scrollback() != 0 {
            return None;
        }
        let mut session = None;
        let mut week = None;
        let mut rows = screen
            .rows(0, screen.size().1)
            .filter(|s| !s.trim().is_empty())
            .peekable();
        while let Some(row) = rows.next() {
            // Plan percentages can be beside their heading or on the next bar.
            // Ignore session cost, context usage and per-model quotas.
            let line = row.trim();
            let target = if line.starts_with("Current session") {
                &mut session
            } else if line.starts_with("Current week (all models)") {
                &mut week
            } else {
                continue;
            };
            *target = if line.contains('%') {
                percent(line)
            } else {
                rows.peek()
                    .filter(|bar| !bar.trim_start().starts_with("Current "))
                    .and_then(|bar| percent(bar))
            };
        }
        Some(Self {
            session: session?,
            week,
        })
    }
}

fn percent(line: &str) -> Option<u8> {
    let (before, after) = line.split_once('%')?;
    let value = before.split_whitespace().last()?.parse::<f32>().ok()?;
    if !(0.0..=100.0).contains(&value) {
        return None;
    }
    let used = match after.split_whitespace().next() {
        Some("left" | "remaining") => 100. - value,
        Some("used") | None => value,
        _ => return None,
    };
    Some(used.round() as u8)
}

impl Terminal {
    pub fn claude_usage(&self) -> Option<ClaudeUsage> {
        ClaudeUsage::read(self.process.parser.lock().unwrap().screen())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn usage(text: &str) -> Option<ClaudeUsage> {
        let mut parser = vt100::Parser::new(24, 100, 10);
        parser.process(text.as_bytes());
        ClaudeUsage::read(parser.screen())
    }

    #[test]
    fn picks_the_session_bar_and_keeps_weekly_usage_separate() {
        let menu = concat!(
            "Settings   Status  Config  Usage  Stats\r\n",
            "  Current session\r\n",
            "  \x1b[34m██████░░░░\x1b[0m   61% used\r\n",
            "  Resets 2pm\r\n",
            "  Current week (all models)\r\n",
            "  █████████░   91% used\r\n",
            "  Current week (Sonnet only)\r\n",
            "  █░░░░░░░░░   10% used\r\n",
        );
        assert_eq!(
            usage(menu),
            Some(ClaudeUsage {
                session: 61,
                week: Some(91)
            })
        );
        for (text, used) in [
            ("Current session\r\n 0% used", 0),
            ("Current session: 100% used", 100),
            ("Current session\r\n 32% remaining", 68),
            ("Current session 42.6% used", 43),
        ] {
            assert_eq!(usage(text).unwrap().session, used);
        }
    }

    #[test]
    fn incomplete_or_unrelated_usage_is_unknown() {
        for text in [
            "Current session\r\nLoading…\r\n25% used",
            "Current session\r\nCurrent week (all models)\r\n45% used",
            "Current session\r\n101% used",
            "Current session\r\n-1% used",
            "Session\r\nEstimated cost: $0.01\r\nUsage: 100 input, 200 output",
            "Context window: 84% used",
        ] {
            assert_eq!(usage(text), None, "{text}");
        }
    }

    #[test]
    fn reads_a_background_terminal_and_stops_it_after_the_result() {
        let proc = Process::start(
            Path::new("/private/tmp"),
            "/bin/sh",
            &[
                "-c".into(),
                "echo 'Current session'; echo '  73% used'; sleep 20".into(),
            ],
            Kind::Run(&[]),
        )
        .unwrap();
        let exit = proc.exit.clone();
        let reading = futures::executor::block_on(ClaudeUsage::wait(proc)).unwrap();
        assert_eq!(reading.session, 73);
        for _ in 0..100 {
            if exit.get().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("Usage process was left running");
    }
}
