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
use uuid::Uuid;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Agent {
    #[default]
    Codex,
    Claude,
}
impl Agent {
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
                std::env::var("RELAY_CLAUDE").unwrap_or_else(|_| "claude".into()),
                vec![
                    if resume { "--resume" } else { "--session-id" }.into(),
                    id.to_owned(),
                ],
            ),
        }
    }
}
#[derive(Clone)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub agent: Agent,
    pub time: u64,
    pub created: u64,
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
    // Older CLIs didn't store a separate user-facing name.
    let has_name = db.prepare("SELECT name FROM threads LIMIT 0").is_ok();
    let label = if has_name {
        "coalesce(nullif(name,''),title,'')"
    } else {
        "coalesce(title,'')"
    };
    let mut stmt = db.prepare(&format!(
        "SELECT id, substr({label},1,160), updated_at, created_at
        FROM threads WHERE cwd=?1 AND archived=0 AND source NOT LIKE '%subagent%'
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
        })
    })?;
    Ok(rows
        .flatten()
        .filter(|s| Uuid::parse_str(&s.id).is_ok())
        .collect())
}
fn claude_title(path: &Path) -> Option<String> {
    for line in BufReader::new(fs::File::open(path).ok()?)
        .lines()
        .take(80)
        .flatten()
    {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if value["type"] == "user"
            && let Some(s) = value["message"]["content"].as_str()
            && !s.starts_with('<')
        {
            return Some(s.lines().next()?.chars().take(160).collect());
        }
    }
    None
}
pub fn sessions(root: &Path) -> Vec<Session> {
    let mut list = codex(root).unwrap_or_default();
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".claude"))
        .join("projects")
        .join(
            root.to_string_lossy()
                .replace(|c: char| !c.is_ascii_alphanumeric(), "-"),
        );
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let id = p.file_stem().unwrap().to_string_lossy().to_string();
        if Uuid::parse_str(&id).is_err() {
            continue;
        }
        let time = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
            .unwrap_or_default()
            .as_secs();
        list.push(Session {
            id,
            title: claude_title(&p).unwrap_or_else(|| "Claude Code".into()),
            agent: Agent::Claude,
            time,
            created: time,
        });
    }
    list.sort_by_key(|s| std::cmp::Reverse(s.time));
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Settings;
    #[test]
    fn session_index_is_project_scoped() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE threads(id TEXT, cwd TEXT, source TEXT, archived INTEGER, title TEXT, name TEXT, created_at INTEGER, updated_at INTEGER)").unwrap();
        let id = Uuid::new_v4().to_string();
        for (root, source, archived) in [
            ("/app", "cli", 0),
            ("/app", "subagent", 0),
            ("/app", "cli", 1),
            ("/other", "cli", 0),
        ] {
            db.execute(
                "INSERT INTO threads VALUES (?1,?2,?3,?4,'<context>','Fix routing',10,11)",
                rusqlite::params![id, root, source, archived],
            )
            .unwrap();
        }
        let rows = codex_rows(Path::new("/app"), &db).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Fix routing");
        assert_eq!(rows[0].id, id);
    }
    #[test]
    fn cli_resume_uses_the_selected_thread() {
        let id = Uuid::new_v4().to_string();
        let (_, codex) = Agent::Codex.command(&id, true);
        assert_eq!(codex, ["--no-alt-screen", "resume", &id]);
        let (_, claude) = Agent::Claude.command(&id, true);
        assert_eq!(claude, ["--resume", &id]);
        let (_, new) = Agent::Claude.command(&id, false);
        assert_eq!(new, ["--session-id", &id]);
        let mut settings = Settings::default();
        settings.names.insert(id.clone(), "Investigate".into());
        settings.pins.insert(id.clone());
        let restored: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(restored.pins.contains(&id));
        assert_eq!(restored.names[&id], "Investigate");
    }
    #[test]
    fn claude_title_skips_control_messages() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::write(
            &p,
            r#"{"type":"user","message":{"content":"<command>"}}
{"type":"user","message":{"content":"Fix search"}}"#,
        )
        .unwrap();
        assert_eq!(claude_title(&p).as_deref(), Some("Fix search"));
        fs::remove_file(p).unwrap();
    }
}
