use crate::project::Agent;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Activity {
    #[default]
    Unknown,
    Idle,
    Working,
    Blocked,
    Done,
    Error,
}

// Only consume root reports from the CLI we launched. Child tasks can finish
// independently. Never display messages or echo data supplied by a report.
#[derive(Default)]
pub(super) struct Reports {
    pub agent: Option<Agent>,
    pub thread: Option<String>,
    pub status: Option<Activity>,
}

pub enum AgentEvent {
    Output,
    Thread(String),
    Status(Activity),
}

impl Reports {
    pub fn title(&mut self, title: &[u8]) {
        if self.agent != Some(Agent::Codex) {
            return;
        }
        // Codex shortens terminal title items to 32 characters.
        let Ok(title) = std::str::from_utf8(title) else {
            return;
        };
        let prefix = title
            .strip_suffix("...")
            .or_else(|| title.strip_suffix('…'))
            .unwrap_or(title);
        if (24..=36).contains(&prefix.len())
            && prefix.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => b.is_ascii_hexdigit(),
            })
        {
            self.thread = Some(prefix.to_ascii_lowercase());
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        let expected = match self.agent {
            Some(Agent::Codex) => "codex",
            Some(Agent::Claude) => "claude-code",
            None => return,
        };
        let Ok(data) = std::str::from_utf8(data) else {
            return;
        };
        let (mut app, mut state) = ("", "");
        for pair in data.split(':') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            match key.trim() {
                "id" => return,
                "app" => app = value.trim(),
                "state" => state = value.trim(),
                _ => {}
            }
        }
        if app != expected {
            return;
        }
        use Activity::*;
        self.status = Some(match state {
            "working" => Working,
            "blocked" => Blocked,
            "done" => Done,
            "error" => Error,
            // A prompt reset may arrive in the same PTY read as its result.
            "idle" | "clear" if matches!(self.status, Some(Done | Error)) => return,
            "idle" => Idle,
            "clear" => Unknown,
            _ => return,
        });
    }
}
