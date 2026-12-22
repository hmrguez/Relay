mod display;
use super::{Agent, prompt_text};
use serde_json::Value;
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    os::unix::fs::MetadataExt,
    path::Path,
    sync::Arc,
    time::SystemTime,
};

// Bound startup work even when a session contains large tool results or images.
const TAIL: u64 = 8 * 1024 * 1024;
pub const MAX_MESSAGES: usize = 200;

#[derive(Clone, Default)]
pub struct LogCursor {
    pub model: Option<Arc<str>>,
    inode: u64,
    offset: u64,
    size: u64,
    modified: Option<SystemTime>,
}

pub struct Message {
    pub offset: u64,
    pub user: bool,
    pub text: Arc<str>,
}

impl Message {
    // Sanitize each fragment exactly as it will be parsed by TextView. Removing
    // a list marker or extracting a table cell can change Markdown semantics.
    pub fn display_fragment(source: &str) -> String {
        display::markdown(source)
    }
}

impl LogCursor {
    pub fn read(self, path: &Path, agent: Agent) -> io::Result<(Self, bool, Vec<Message>)> {
        let mut file = File::open(path)?;
        let meta = file.metadata()?;
        let size = meta.len();
        let modified = meta.modified().ok();
        let reset = self.inode != meta.ino()
            || size < self.size
            || (size == self.size && modified != self.modified);
        if !reset && size == self.size {
            return Ok((self, false, vec![]));
        }
        let start = if reset { 0 } else { self.offset };
        let mut offset = start.max(size.saturating_sub(TAIL));
        file.seek(SeekFrom::Start(offset))?;
        let mut bytes = vec![];
        file.take(size - offset).read_to_end(&mut bytes)?;
        let mut messages = vec![];
        let mut model = if reset { None } else { self.model };
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            // Retry an unfinished record from its start on the next append.
            if !line.ends_with(b"\n") {
                break;
            }
            if let Ok(value) = serde_json::from_slice(line) {
                if agent == Agent::Claude
                    && let Some(name) = crate::project::claude_model::from_record(&value)
                {
                    model = Some(name.into());
                }
                if let Some((user, text)) = message(agent, &value)
                    && text.len() <= 1024 * 1024
                {
                    let text = Arc::from(text);
                    messages.push(Message { offset, user, text });
                }
            }
            offset += line.len() as u64;
        }
        let cursor = Self {
            model,
            inode: meta.ino(),
            size,
            modified,
            offset,
        };
        let skip = messages.len().saturating_sub(MAX_MESSAGES);
        Ok((cursor, reset, messages.split_off(skip)))
    }
}

fn message(agent: Agent, record: &Value) -> Option<(bool, String)> {
    let (user, content, kind) = match agent {
        Agent::Codex => {
            // event_msg can duplicate these. Read only the public text blocks
            // of chat messages, never tool output, instructions or reasoning.
            let p = &record["payload"];
            if record["type"] != "response_item"
                || p["type"] != "message"
                || p["channel"] == "analysis"
            {
                return None;
            }
            match p["role"].as_str()? {
                "user" => (true, &p["content"], "input_text"),
                "assistant" => (false, &p["content"], "output_text"),
                _ => return None,
            }
        }
        Agent::Claude => {
            if record["isMeta"] == true || record["isSidechain"] == true {
                return None;
            }
            let user = match record["type"].as_str()? {
                "user" => true,
                "assistant" => false,
                _ => return None,
            };
            (user, &record["message"]["content"], "text")
        }
    };
    let visible = |text: &&str| {
        if text.trim().is_empty() {
            return false;
        }
        if !user {
            return true;
        }
        match agent {
            Agent::Claude => prompt_text(text).is_some(),
            Agent::Codex => ![
                "# AGENTS.md instructions for ",
                "<environment_context>",
                "<turn_aborted>",
                "<permissions instructions>",
                "<collaboration_mode>",
                "<subagent_notification>",
                "<user_instructions>",
            ]
            .iter()
            .any(|tag| text.trim_start().starts_with(tag)),
        }
    };
    let text = if let Some(text) = content.as_str() {
        visible(&text).then(|| text.to_owned())?
    } else {
        content
            .as_array()?
            .iter()
            .filter(|b| b["type"] == kind)
            .filter_map(|b| b["text"].as_str())
            .filter(visible)
            .collect::<Vec<_>>()
            .join("\n\n")
    };
    (!text.is_empty()).then_some((user, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    #[test]
    fn codex_uses_only_visible_response_messages_once() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(br###"{"type":"response_item","payload":{"type":"message","role":"developer","content":[{"type":"input_text","text":"internal"}]}}
{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"# AGENTS.md instructions for /repo"},{"type":"input_text","text":"Review this"}]}}
{"type":"event_msg","payload":{"type":"agent_message","message":"**OK**"}}
{"type":"response_item","payload":{"type":"reasoning","summary":"hidden"}}
{"type":"response_item","payload":{"type":"function_call_output","output":"tool output"}}
{"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"**OK**"}]}}
"###).unwrap();
        let (cursor, reset, messages) = LogCursor::default()
            .read(file.path(), Agent::Codex)
            .unwrap();
        assert!(reset);
        assert_eq!(messages.len(), 2);
        assert!(messages[0].user && !messages[1].user);
        assert_eq!(&*messages[0].text, "Review this");
        assert_eq!(&*messages[1].text, "**OK**");
        assert!(cursor.read(file.path(), Agent::Codex).unwrap().2.is_empty());
    }

    #[test]
    fn claude_tracks_model_changes_without_adding_visible_messages() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(
            br#"{"type":"assistant","message":{"model":"claude-sonnet-4-5-20250929","content":[]}}
{"type":"assistant","isSidechain":true,"message":{"model":"claude-haiku-4-5"}}
{"type":"assistant","message":{"model":"<synthetic>"}}
"#,
        )
        .unwrap();
        let read = |cursor: LogCursor| cursor.read(file.path(), Agent::Claude).unwrap();
        let (cursor, _, messages) = read(LogCursor::default());
        assert_eq!(cursor.model.as_deref(), Some("Sonnet 4.5"));
        assert!(messages.is_empty());
        writeln!(file.as_file(), r#"{{"type":"user","message":{{"content":"<local-command-stdout>Set model to `Opus 5.5 (default)` and saved as your default for new sessions</local-command-stdout>"}}}}"#).unwrap();
        let (cursor, _, messages) = read(cursor);
        assert_eq!(cursor.model.as_deref(), Some("Opus 5.5"));
        assert!(messages.is_empty());
        fs::write(file.path(), "").unwrap();
        assert!(read(cursor).0.model.is_none());
    }

    #[test]
    fn claude_follows_partial_appends_and_log_replacement() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(br#"{"type":"user","isMeta":true,"message":{"content":"hidden"}}
{"type":"user","message":{"content":[{"type":"tool_result","content":"hidden"}]}}
{"type":"assistant","isSidechain":true,"message":{"content":"subagent"}}
{"type":"user","message":{"content":"hello"}}
invalid
{"type":"assistant","message":{"content":[{"type":"thinking","thinking":"private"},{"type":"text","text":"one"},{"type":"text","text":"tw"#).unwrap();
        let read = |cursor: LogCursor| cursor.read(file.path(), Agent::Claude).unwrap();
        let (cursor, _, messages) = read(LogCursor::default());
        assert_eq!(messages.len(), 1);
        assert_eq!(&*messages[0].text, "hello");
        fs::OpenOptions::new()
            .append(true)
            .open(file.path())
            .unwrap()
            .write_all(b"o\"}]}}\n")
            .unwrap();
        let (cursor, reset, messages) = read(cursor);
        assert!(!reset);
        assert_eq!(messages.len(), 1);
        assert_eq!(&*messages[0].text, "one\n\ntwo");
        fs::write(
            file.path(),
            "{\"type\":\"user\",\"message\":{\"content\":\"again\"}}\n",
        )
        .unwrap();
        let (_, reset, messages) = read(cursor);
        assert!(reset);
        assert_eq!(&*messages[0].text, "again");
    }
}
