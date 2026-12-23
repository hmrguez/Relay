mod transcript;
use crate::utils::home;
use anyhow::Result;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
pub use transcript::{LogCursor, MAX_MESSAGES, Message};
use uuid::Uuid;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Agent {
    #[default]
    Codex,
    Claude,
}
impl Agent {
    pub fn claude_program() -> String {
        std::env::var("RELAY_CLAUDE").unwrap_or_else(|_| "claude".into())
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Claude => "Claude",
        }
    }
    pub fn command(self, id: &str, resume: bool) -> (String, Vec<String>) {
        match self {
            Self::Codex => {
                let app = "/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex";
                let path = std::env::var("RELAY_CODEX").unwrap_or_else(|_| {
                    if Path::new(app).exists() {
                        app.into()
                    } else {
                        "codex".into()
                    }
                });
                let mut args = vec!["--no-alt-screen".into()];
                if resume {
                    args.extend(["resume".into(), id.to_owned()])
                } else {
                    // Bind the new terminal to its own index row, even when
                    // several threads start in the same second.
                    args.extend(["-c".into(), r#"tui.terminal_title=["thread-id"]"#.into()])
                }
                (path, args)
            }
            Self::Claude => (
                Self::claude_program(),
                vec![
                    if resume { "--resume" } else { "--session-id" }.into(),
                    id.to_owned(),
                ],
            ),
        }
    }
}
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub agent: Agent,
    pub time: u64,
    pub created: u64,
    pub log: Option<PathBuf>,
}
fn codex(root: &Path) -> Result<Vec<Session>> {
    let dir = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".codex"));
    let db =
        Connection::open_with_flags(dir.join("state_5.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    codex_rows(root, &db)
}
fn codex_rows(root: &Path, db: &Connection) -> Result<Vec<Session>> {
    let label = if db.column_exists(None, "threads", "name")? {
        "coalesce(nullif(name,''),title,'')"
    } else {
        "coalesce(title,'')"
    };
    // Current indexes can leave has_user_event at zero even after a prompt.
    let has_prompt = if db.column_exists(None, "threads", "first_user_message")? {
        "trim(first_user_message, char(9,10,11,12,13,32)) <> ''"
    } else if db.column_exists(None, "threads", "has_user_event")? {
        "has_user_event = 1"
    } else {
        "trim(title, char(9,10,11,12,13,32)) <> ''"
    };
    let log = if db.column_exists(None, "threads", "rollout_path")? {
        "rollout_path"
    } else {
        "NULL"
    };
    let mut stmt = db.prepare(&format!(
        "SELECT id, substr({label},1,160), updated_at, created_at, {log}
        FROM threads WHERE cwd=?1 AND archived=0 AND source NOT LIKE '%subagent%'
        AND {has_prompt}
        ORDER BY updated_at DESC LIMIT 500"
    ))?;
    let rows = stmt.query_map([root.to_string_lossy()], |r| {
        Ok(Session {
            id: r.get(0)?,
            title: r
                .get::<_, String>(1)?
                .lines()
                .next()
                .filter(|line| !line.starts_with('<'))
                .unwrap_or("Codex session")
                .into(),
            agent: Agent::Codex,
            time: r.get(2)?,
            created: r.get(3)?,
            log: r.get::<_, Option<String>>(4)?.map(PathBuf::from),
        })
    })?;
    Ok(rows
        .flatten()
        .filter(|s| Uuid::parse_str(&s.id).is_ok())
        .collect())
}
fn prompt_text(text: &str) -> Option<&str> {
    let text = text.trim();
    // Claude logs some CLI actions as user messages. Keep actual markup prompts.
    let control = [
        "<command",
        "<local-command-",
        "<system-reminder>",
        "<ide_",
        "<task-notification>",
        "<bash-",
    ]
    .iter()
    .any(|tag| text.starts_with(tag));
    (!text.is_empty() && !control).then_some(text)
}
fn claude_prompt(content: &serde_json::Value) -> Option<&str> {
    if let Some(text) = content.as_str() {
        return prompt_text(text);
    }
    let blocks = content.as_array()?;
    blocks
        .iter()
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str())
        .find_map(prompt_text)
        .or_else(|| {
            blocks
                .iter()
                .any(|b| b["type"] == "image" || b["type"] == "document")
                .then_some("Claude Code")
        })
}
fn claude_title(path: &Path) -> Option<String> {
    for line in BufReader::new(fs::File::open(path).ok()?)
        .lines()
        .map_while(Result::ok)
    {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if value["type"] == "user"
            && value["isMeta"] != true
            && let Some(s) = claude_prompt(&value["message"]["content"])
        {
            return Some(s.lines().next()?.chars().take(160).collect());
        }
    }
    None
}
pub fn sessions(root: &Path, only: Option<Agent>) -> Vec<Session> {
    let mut list = if only == Some(Agent::Claude) {
        Vec::new()
    } else {
        codex(root).unwrap_or_default()
    };
    if only != Some(Agent::Codex) {
        list.extend(claude(root));
    }
    list.sort_by_key(|s| std::cmp::Reverse(s.time));
    list
}
pub fn claude_dir(root: &Path) -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".claude"))
        .join("projects")
        .join(
            root.to_string_lossy()
                .replace(|c: char| !c.is_ascii_alphanumeric(), "-"),
        )
}
fn claude(root: &Path) -> impl Iterator<Item = Session> {
    fs::read_dir(claude_dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(claude_session)
}
fn claude_session(entry: fs::DirEntry) -> Option<Session> {
    let p = entry.path();
    if p.extension()? != "jsonl" {
        return None;
    }
    let id = p.file_stem()?.to_str()?;
    Uuid::parse_str(id).ok()?;
    let title = claude_title(&p)?;
    let time = entry
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .unwrap_or_default()
        .as_secs();
    Some(Session {
        id: id.into(),
        title,
        agent: Agent::Claude,
        time,
        created: time,
        log: Some(p),
    })
}

#[cfg(test)]
mod tests;
