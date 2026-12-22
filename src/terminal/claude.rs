use super::{Activity, Terminal};
use anyhow::{Result, ensure};
use vt100::Screen;

#[derive(Default, Debug, PartialEq, Eq)]
pub struct ClaudeScreen {
    pub ready: bool,
    pub progress: Option<&'static str>,
    pub mode: Option<&'static str>,
}

impl ClaudeScreen {
    // Limit information imported from the live display to known labels. Never
    // copy tool arguments, reasoning, partial ANSI output or command results.
    fn read(screen: &Screen) -> Self {
        let (row, col) = screen.cursor_position();
        let (_, width) = screen.size();
        let mut state = Self::default();
        let mut tool = None;
        for (i, line) in screen.rows(0, width).enumerate() {
            let line = line.trim();
            if i == usize::from(row)
                && col == 2
                && !screen.hide_cursor()
                && screen.bracketed_paste()
                && screen.scrollback() == 0
                && let Some(prompt) = line.strip_prefix('❯')
            {
                let prompt = prompt.trim();
                state.ready = prompt.is_empty() || prompt.starts_with("Try \"");
            }
            // The PTY may retain blank lines below the prompt after a resize.
            if i.abs_diff(usize::from(row)) <= 5
                && (line.starts_with("esc to interrupt")
                    || line.contains("(esc to interrupt")
                    || line.contains("· esc to interrupt")
                    || line.contains("(esc to stop"))
            {
                state.progress = Some(if line.contains("thinking") {
                    "Thinking"
                } else {
                    "Working"
                });
            }
            if let Some(label) = line.strip_prefix('⏺').or_else(|| line.strip_prefix('●'))
                && let Some((name, _)) = label.split_once('(')
            {
                tool = match name.trim() {
                    "Bash" => Some("Running a command"),
                    "Read" => Some("Reading a file"),
                    "Edit" | "Update" | "Write" => Some("Editing a file"),
                    "Grep" | "Glob" | "Search" => Some("Searching"),
                    _ => None,
                };
            }
            if i > usize::from(row) && line.contains("shift+tab") {
                state.mode = [
                    "auto mode",
                    "accept edits",
                    "plan mode",
                    "bypass permissions",
                ]
                .into_iter()
                .find(|mode| line.contains(mode));
            }
        }
        if state.progress == Some("Working") {
            state.progress = tool.or(state.progress);
        }
        state
    }
}

fn submission(prompt: &str) -> Result<String> {
    ensure!(!prompt.trim().is_empty(), "Empty prompt");
    ensure!(
        !prompt
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n')),
        "Remove control characters before sending"
    );
    let prompt = prompt.replace("\r\n", "\n").replace('\r', "\n");
    // A single queue entry keeps keystrokes and terminal replies out of the paste.
    Ok(format!("\x1b[200~{prompt}\x1b[201~\r"))
}

impl Terminal {
    pub fn claude_screen(&self) -> ClaudeScreen {
        ClaudeScreen::read(self.process.parser.lock().unwrap().screen())
    }

    pub fn submit_claude(&self, prompt: &str) -> Result<()> {
        let input = submission(prompt)?;
        let parser = self.process.parser.lock().unwrap();
        let screen = ClaudeScreen::read(parser.screen());
        ensure!(
            !self.ended()
                && screen.ready
                && screen.progress.is_none()
                && !matches!(
                    parser.callbacks().reports.status,
                    Some(Activity::Blocked | Activity::Working | Activity::Error)
                ),
            "Check the Claude terminal before sending. Your draft is saved here."
        );
        self.process
            .input
            .send(input)
            .map_err(|_| anyhow::anyhow!("Claude closed the input stream"))
    }

    pub fn interrupt_claude(&self) {
        let _ = self.process.input.send("\x1b".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_live_empty_prompt_accepts_a_paste() {
        let mut parser = vt100::Parser::new(24, 80, 0);
        let mut feed = |s: &str| {
            parser.process(s.as_bytes());
            ClaudeScreen::read(parser.screen())
        };
        assert!(!feed("❯ ").ready);
        assert!(feed("\x1b[?2004hTry \"fix bugs\"\r\x1b[2C").ready);
        assert!(!feed("\x1b[?25l").ready);
        assert!(!feed("\x1b[?25h\x1b[Kdraft\r\x1b[2C").ready);
        assert!(!feed("\r\x1b[K   ❯ 1. Yes").ready);
        let live = feed("\x1b[10;1H⏺ Bash(secret)\r\n✻ Working… (esc to interrupt)\r\n❯ ");
        assert_eq!(live.progress, Some("Running a command"));
        assert!(live.ready);
    }
    #[test]
    fn one_bracketed_submission_preserves_multiline_text_and_rejects_escapes() {
        assert_eq!(
            submission("é\r\n\t🧡").unwrap(),
            "\x1b[200~é\n\t🧡\x1b[201~\r"
        );
        for bad in ["  ", "ok\x1b[201~\ry", "text\x03"] {
            assert!(submission(bad).is_err());
        }
    }
}
