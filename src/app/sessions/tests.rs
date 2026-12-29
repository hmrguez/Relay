use super::{Agent, Chat, Ide, Page, Panel, Preferences, Session, Terminal, project, terminal, ui};
use gpui::{AppContext, TestAppContext};
use terminal::{Activity::*, AgentEvent::Status};

thread_local! {
    static CHIMES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn play_completion_sound() {
    CHIMES.set(CHIMES.get() + 1);
}

fn entry(id: &str) -> Session {
    Session {
        id: id.into(),
        agent: Agent::Codex,
        title: id.into(),
        log: None,
        created: 3,
        time: 3,
    }
}

#[gpui::test]
fn parallel_turns_track_their_own_terminal_and_seen_state(cx: &mut TestAppContext) {
    CHIMES.set(0);
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.panel = Panel::Agents;
            v.sessions.chats.push(Chat::new(entry("beta-1"), false));
            for id in ["alpha", "beta"] {
                let mut chat = Chat::new(entry(id), true);
                chat.thread_prefix = Some(format!("{id}-"));
                chat.terminal = Some(Terminal::spawn(root.path(), "/bin/cat", &[], cx).unwrap());
                v.sessions.chats.push(chat);
            }
            v.sessions.last_agent = Some("alpha".into());
            v.page = Page::Agent("alpha".into());
            v.settings.pins.insert("beta".into());
            v.settings.name_session_folder(None, "Review").unwrap();
            v.settings.move_session("beta", Some("Review"));
            v.settings.results.insert(
                "beta".into(),
                project::SessionResult {
                    unread: true,
                    failed: false,
                },
            );
            let a = v.terminal("alpha").unwrap().clone();
            let b = v.terminal("beta").unwrap().clone();
            v.picker.mode = Some(super::Picker::Sessions);
            let choices = v.choices(cx);
            assert_eq!(choices.len(), 1);
            assert_eq!(choices[0].0, "beta-1");
            v.picker.mode = None;
            v.bind_threads(&[entry("beta-1"), entry("external"), entry("alpha-1")]);
            assert_eq!(v.sessions.chats.len(), 2);
            assert!(v.terminal("alpha-1") == Some(&a));
            assert!(v.terminal("beta-1") == Some(&b));
            assert!(v.settings.pins.contains("beta-1"));
            assert_eq!(v.settings.session_folder("beta-1"), Some("Review"));
            assert_eq!(v.settings.session_folder("beta"), None);
            assert!(v.settings.results["beta-1"].unread);
            assert!(v.page == Page::Agent("alpha-1".into()));
            v.agent_event(&a, &Status(Working), w, cx);
            v.agent_event(&b, &Status(Working), w, cx);
            assert!(v.settings.results.is_empty());
            v.agent_event(&b, &Status(Blocked), w, cx);
            assert!(v.settings.results.is_empty());
            assert_eq!(CHIMES.get(), 0);
            v.agent_event(&b, &Status(Done), w, cx);
            v.agent_event(&b, &Status(Idle), w, cx);
            v.agent_event(&b, &Status(Done), w, cx);
            assert_eq!(CHIMES.get(), 1);
            v.mark_viewed(cx);
            assert!(v.settings.results["beta-1"].unread);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("activity-Working").is_some());
    assert!(cx.debug_bounds("activity-Finished · Unread").is_some());
    let ide = entity.unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.settings = serde_json::from_slice(&serde_json::to_vec(&v.settings).unwrap()).unwrap();
            v.page = Page::Review;
            v.sessions.last_agent = Some("beta-1".into());
            v.sessions.split = true;
            v.zoom = Some(ui::layout::Area::Workspace);
            v.mark_viewed(cx);
            assert!(v.settings.results["beta-1"].unread);
            v.zoom = None;
            v.mark_viewed(cx);
            assert!(!v.settings.results["beta-1"].unread);
            let a = v.terminal("alpha-1").unwrap().clone();
            v.agent_event(&a, &Status(Error), w, cx);
            let result = v.settings.results["alpha-1"];
            assert!(result.failed && result.unread);
            assert_eq!(CHIMES.get(), 2);
            v.agent_event(&a, &Status(Working), w, cx);
            v.agent_event(&a, &Status(Idle), w, cx);
            assert!(!v.settings.results.contains_key("alpha-1"));
            assert_eq!(CHIMES.get(), 2);
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("activity-Finished · Unread").is_none());
    assert!(cx.debug_bounds("activity-Finished").is_none());
    assert!(cx.debug_bounds("activity-Working").is_none());
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let a = v.terminal("alpha-1").unwrap().clone();
            v.page = Page::Agent("alpha-1".into());
            v.agent_event(&a, &Status(Working), w, cx);
            v.agent_event(&a, &Status(Done), w, cx);
            assert!(!v.settings.results["alpha-1"].unread);
            assert_eq!(CHIMES.get(), 2);
        })
    });
    cx.deactivate_window();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let a = v.terminal("alpha-1").unwrap().clone();
            v.agent_event(&a, &Status(Working), w, cx);
            v.agent_event(&a, &Status(Done), w, cx);
            assert!(v.settings.results["alpha-1"].unread);
            assert_eq!(CHIMES.get(), 3);
            cx.global_mut::<Preferences>().behavior.completion_sound = false;
            v.agent_event(&a, &Status(Working), w, cx);
            v.agent_event(&a, &Status(Done), w, cx);
            assert!(
                v.sessions
                    .has_unread(&v.settings, cx.global::<Preferences>())
            );
            assert_eq!(CHIMES.get(), 3);
        })
    });
}

#[test]
fn session_rows_follow_archiving_and_keep_original_indices() {
    let prefs = Preferences::default();
    let mut sessions = super::Sessions::default();
    let mut settings = super::Settings::default();
    sessions.chats = ["one", "two", "three"]
        .map(|id| Chat::new(entry(id), false))
        .into();
    assert_eq!(sessions.visible_rows(&settings, &prefs), [0, 1, 2]);
    settings.archived.insert("two".into());
    assert_eq!(sessions.visible_rows(&settings, &prefs), [0, 2]);
    sessions.show_archived = true;
    assert_eq!(sessions.visible_rows(&settings, &prefs), [1]);
}

#[test]
fn empty_sessions_stay_out_of_recent_archived_and_unread() {
    let prefs = Preferences::default();
    let mut sessions = super::Sessions::default();
    let mut settings = super::Settings::default();
    let mut claude = entry("claude");
    claude.agent = Agent::Claude;
    sessions.chats = vec![
        Chat::new(entry("codex"), true),
        Chat::new(entry("recorded"), false),
        Chat::new(claude, true),
    ];
    settings.archived.insert("claude".into());
    settings.results.insert(
        "codex".into(),
        project::SessionResult {
            unread: true,
            failed: true,
        },
    );
    assert_eq!(sessions.visible_rows(&settings, &prefs), [1]);
    assert!(!sessions.has_unread(&settings, &prefs));
    sessions.show_archived = true;
    assert!(sessions.visible_rows(&settings, &prefs).is_empty());

    sessions.chats[2].pending = false;
    assert_eq!(sessions.visible_rows(&settings, &prefs), [2]);
}
