use super::{Activity, Terminal};
use crate::project::claude_model;
use anyhow::{Result, ensure};
use vt100::Screen;
mod usage;
pub use usage::ClaudeUsage;

#[derive(Default, Debug, PartialEq, Eq)]
pub struct ClaudeScreen {
    pub ready: bool,
    pub progress: Option<&'static str>,
    pub mode: Option<&'static str>,
    pub model: Option<String>,
}

impl ClaudeScreen {
    // Limit information imported from the live display to known labels. Never
    // copy tool arguments, reasoning, partial ANSI output or command results.
    fn read(screen: &Screen) -> Self {
        let (row, col) = screen.cursor_position();
        let (_, width) = screen.size();
        let mut state = Self::default();
        let mut tool = None;
        let mut banner = false;
        let mut model_command = false;
        let mut selection = None;
        for (i, line) in screen.rows(0, width).enumerate() {
            let line = line.trim();
            if screen.scrollback() == 0 {
                if banner && let Some((name, _)) = line.split_once(" · ") {
                    // The compact banner prefixes the model with Claude's logo.
                    state.model = claude_model::label(
                        name.trim_start_matches(|c: char| !c.is_ascii_alphanumeric()),
                    );
                }
                banner = i < 3 && line.contains("Claude Code v");
                if model_command
                    && let Some(result) = line.strip_prefix('⎿')
                    && let Some(name) = result.trim_start().strip_prefix("Set model to ")
                {
                    let name = name.split_once(" and ").map_or(name, |(model, _)| model);
                    selection = claude_model::label(
                        name.strip_suffix(" for this session only").unwrap_or(name),
                    );
                } else if line.starts_with('❯') && line != "❯" {
                    selection = None;
                }
                model_command = line
                    .strip_prefix('❯')
                    .is_some_and(|s| s.split_whitespace().next() == Some("/model"));
            }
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
        // A resumed session can replay old /model confirmations below its live banner.
        state.model = state.model.or(selection);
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
    fn model_comes_from_the_live_banner_or_a_confirmed_command() {
        let mut parser = vt100::Parser::new(24, 100, 0);
        let mut model = |text: &str| {
            parser.process(b"\x1b[2J\x1b[H");
            parser.process(text.as_bytes());
            ClaudeScreen::read(parser.screen()).model
        };
        assert_eq!(
            model("▐▛███▛█ Claude Code v2.1.353\r\n▝▜██████▀  Haiku 5.5 · API Usage Billing\r\n❯ /model\r\n  ⎿  Set model to Opus 5.5 (default)\r\n❯ ").as_deref(),
            Some("Haiku 5.5")
        );
        assert_eq!(
            model("❯ /model opus\r\n  ⎿  Set model to Opus 5.5 and saved as your default for new sessions\r\n❯ ").as_deref(),
            Some("Opus 5.5")
        );
        assert_eq!(
            model("❯ /model\r\n  ⎿  Set model to Fable 5.2 for this session only\r\n❯ ").as_deref(),
            Some("Fable 5.2")
        );
        assert!(model("Select model\r\n❯ 2. Sonnet 5.5").is_none());
        assert!(model("⏺ Bash(example)\r\n  ⎿  Set model to Haiku 5.5").is_none());
    }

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
