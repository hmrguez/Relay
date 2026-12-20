use anyhow::{Result, bail};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}
pub fn config() -> PathBuf {
    home().join("Library/Application Support/Relay")
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into()
}
pub fn short(p: &Path) -> String {
    p.strip_prefix(home())
        .map(|r| format!("~/{}", r.display()))
        .unwrap_or_else(|_| p.display().to_string())
}
pub fn age(time: u64) -> String {
    let seconds = now().saturating_sub(time);
    for (n, u) in [(2592000, "mo"), (86400, "d"), (3600, "h"), (60, "m")] {
        if seconds >= n {
            return format!("{}{u}", seconds / n);
        }
    }
    "now".into()
}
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
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub names: HashMap<String, String>,
    pub pins: HashSet<String>,
    pub archived: HashSet<String>,
    pub agent: Agent,
    pub recent: Vec<PathBuf>,
    pub databases: Vec<PathBuf>,
    pub sources: Vec<crate::sources::Source>,
    pub sidebar: f32,
    pub bottom: f32,
    pub git_height: f32,
    pub data_width: f32,
    pub session_width: f32,
    pub session_height: f32,
    pub branches_width: f32,
    pub details_width: f32,
    pub query_height: f32,
    pub commit_height: f32,
}
impl Settings {
    fn path(root: &Path) -> PathBuf {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        root.hash(&mut h);
        config().join(format!("{:x}.json", h.finish()))
    }
    pub fn load(root: &Path) -> Self {
        fs::read(Self::path(root))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        fs::create_dir_all(config())?;
        fs::write(Self::path(root), serde_json::to_vec_pretty(self)?)?;
        fs::write(config().join("last"), root.as_os_str().as_encoded_bytes())?;
        Ok(())
    }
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
    let dir = home().join(".claude/projects").join(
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

pub fn git(root: &Path, args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_owned())
        .unwrap_or_default()
}
pub fn auto_reveal(root: &Path, file: &Path) -> bool {
    file.strip_prefix(root).is_ok_and(|relative| {
        !relative.ancestors().skip(1).any(|p| {
            excluded(p)
                || matches!(
                    p.file_name().and_then(|n| n.to_str()),
                    Some("vendor" | ".venv" | "site-packages" | ".pnpm" | ".yarn" | "Pods")
                )
        })
    })
}
pub fn excluded(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|s| s.to_str()),
        Some(
            "node_modules"
                | "target"
                | "dist"
                | ".git"
                | ".next"
                | ".wrangler"
                | ".vinext"
                | ".build"
                | "build"
                | "coverage"
                | ".cache"
        )
    )
}
pub fn tree(root: &Path, open: &HashSet<PathBuf>) -> Vec<(PathBuf, usize, bool)> {
    fn add(
        p: &Path,
        depth: usize,
        open: &HashSet<PathBuf>,
        list: &mut Vec<(PathBuf, usize, bool)>,
    ) {
        let dir = p.is_dir();
        list.push((p.to_owned(), depth, dir));
        if !dir || !open.contains(p) || depth > 40 {
            return;
        }
        let mut items: Vec<_> = fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| !matches!(name(p).as_str(), ".git" | ".DS_Store"))
            .collect();
        items.sort_by_cached_key(|p| (!p.is_dir(), name(p).to_lowercase().replace('.', "!")));
        for item in items {
            add(&item, depth + 1, open, list)
        }
    }
    let mut list = vec![];
    add(root, 0, open, &mut list);
    list
}
pub fn index(root: &Path) -> Vec<PathBuf> {
    ignore::WalkBuilder::new(root)
        .hidden(false)
        .filter_entry(|e| e.depth() == 0 || !excluded(e.path()))
        .build()
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .map(|e| e.into_path())
        .take(100000)
        .collect()
}
pub fn fuzzy(path: &str, query: &str) -> Option<usize> {
    let path = path.to_lowercase();
    let q = query.to_lowercase();
    let file = path.rsplit('/').next()?;
    if file == q {
        return Some(0);
    }
    if file.starts_with(&q) {
        return Some(1 + file.len());
    }
    if file.contains(&q) {
        return Some(100 + file.len());
    }
    let mut it = path.chars();
    for c in q.chars() {
        it.find(|&v| v == c)?;
    }
    Some(200 + path.len())
}
pub fn search(paths: &[PathBuf], q: &str) -> Vec<(PathBuf, usize, String)> {
    let mut hits = vec![];
    if q.is_empty() {
        return hits;
    }
    let q = q.to_lowercase();
    for path in paths {
        if path.metadata().map_or(true, |m| m.len() > 2_000_000) {
            continue;
        }
        if let Ok(text) = fs::read_to_string(path) {
            for (i, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&q) {
                    hits.push((path.clone(), i, line.trim().chars().take(150).collect()));
                    if hits.len() >= 100 {
                        return hits;
                    }
                }
            }
        }
    }
    hits
}
pub fn read(path: &Path) -> Result<String> {
    if path.metadata()?.len() > 5_000_000 {
        bail!("File is larger than 5 MB")
    }
    let text = fs::read_to_string(path)?;
    if text.contains('\0') {
        bail!("Binary file")
    }
    Ok(text)
}
pub fn save(path: &Path, expected: &str, value: &str) -> Result<()> {
    let path = path.canonicalize()?;
    if fs::read_to_string(&path)? != expected {
        bail!("File changed on disk. Save a copy or reload before editing.")
    }
    let tmp = path.with_file_name(format!(".relay-{}", Uuid::new_v4()));
    let mut f = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        f.set_permissions(path.metadata()?.permissions())?;
        f.write_all(value.as_bytes())?;
        f.sync_all()?;
        if fs::read_to_string(&path)? != expected {
            bail!("File changed while saving")
        }
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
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
    #[test]
    fn protects_agent_edits() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::write(&p, "one").unwrap();
        save(&p, "one", "two").unwrap();
        assert!(save(&p, "one", "three").is_err());
        assert_eq!(read(&p).unwrap(), "two");
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn ranks_basename() {
        assert!(fuzzy("src/App.tsx", "app") < fuzzy("src/application.ts", "app"));
        assert!(fuzzy("src/main.ts", "smt").is_some())
    }
}

#[test]
fn reveal_skips_dependency_trees_relative_to_the_open_project() {
    let root = Path::new("/app");
    for relative in [
        "node_modules/pkg/src/a.js",
        "web/node_modules/x/index.d.ts",
        "vendor/lib/main.go",
        "target/debug/main.rs",
    ] {
        assert!(!auto_reveal(root, &root.join(relative)));
    }
    assert!(auto_reveal(root, &root.join("src/nested/lib.ts")));
    assert!(auto_reveal(
        Path::new("/app/node_modules/pkg"),
        Path::new("/app/node_modules/pkg/index.ts")
    ));
}
