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
    db.execute(
        "INSERT INTO threads VALUES (?1,'/app','cli',0,'','Named but empty',10,11)",
        [Uuid::new_v4().to_string()],
    )
    .unwrap();
    let rows = codex_rows(Path::new("/app"), &db).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Fix routing");
    assert_eq!(rows[0].id, id);
    assert!(rows[0].log.is_none());
    db.execute_batch(
        "ALTER TABLE threads ADD COLUMN rollout_path TEXT;
        UPDATE threads SET rollout_path='/logs/thread.jsonl';",
    )
    .unwrap();
    let rows = codex_rows(Path::new("/app"), &db).unwrap();
    assert_eq!(
        rows[0].log.as_deref(),
        Some(Path::new("/logs/thread.jsonl"))
    );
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
fn codex_history_requires_a_prompt_even_for_named_threads() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE threads(id TEXT, cwd TEXT, source TEXT, archived INTEGER,
        title TEXT, name TEXT, created_at INTEGER, updated_at INTEGER,
        first_user_message TEXT, has_user_event INTEGER)",
    )
    .unwrap();
    for message in ["", " \n\t", "Fix routing"] {
        db.execute(
            "INSERT INTO threads VALUES (?1,'/app','cli',0,'New session','Named',10,11,?2,0)",
            rusqlite::params![Uuid::new_v4().to_string(), message],
        )
        .unwrap();
    }
    let rows = codex_rows(Path::new("/app"), &db).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Named");
}

#[test]
fn claude_history_waits_for_a_user_message() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{}.jsonl", Uuid::new_v4()));
    let history = || {
        fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .find_map(claude_session)
    };
    fs::write(&path, "").unwrap();
    assert!(history().is_none());
    let startup = r#"{"type":"system"}
{"type":"user","message":{"content":"  <command-name>/help</command-name>"}}
{"type":"user","isMeta":true,"message":{"content":"Context"}}
{"type":"user","message":{"content":" \n "}}
{"type":"user","message":{"content":[{"type":"tool_result","content":"ok"}]}}
"#;
    fs::write(&path, startup).unwrap();
    assert!(history().is_none());
    let message = r#"{"type":"user","message":{"content":[{"type":"text","text":"Fix search"}]}}"#;
    fs::write(&path, format!("{startup}{message}")).unwrap();
    assert_eq!(history().unwrap().title, "Fix search");
    assert_eq!(history().unwrap().log, Some(path));
}
