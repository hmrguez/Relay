use super::super::transcript_test::{click, hover, open_session};
use super::{Agent, Chat, Preferences, Session, SessionRow, Sessions, Settings, project};
use gpui::{Modifiers, MouseButton, TestAppContext};

#[gpui::test]
fn manage_session_folders_in_the_sidebar(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            v.settings.sidebar = 230.;
            let mut other = v.sessions.chats[0].info.clone();
            other.id = "second".into();
            v.sessions.chats.push(Chat::new(other, false));
            cx.notify();
        })
    });
    cx.run_until_parked();
    click(cx, "new-session-folder");
    cx.simulate_input(" Release ");
    cx.simulate_keystrokes("enter");
    let from = cx.debug_bounds("chat-1").unwrap().center();
    let folder = cx.debug_bounds("session-folder-0").unwrap();
    let to = folder.center();
    let m = Modifiers::default();
    cx.simulate_mouse_move(from, None, m);
    cx.simulate_mouse_down(from, MouseButton::Left, m);
    cx.simulate_mouse_move(to, MouseButton::Left, m);
    cx.simulate_mouse_move(to, MouseButton::Left, m);
    cx.simulate_mouse_up(to, MouseButton::Left, m);
    cx.run_until_parked();
    assert_eq!(
        Settings::load(root.path()).session_folder("second"),
        Some("Release")
    );
    assert!(cx.debug_bounds("chat-1").unwrap().top() < cx.debug_bounds("chat-0").unwrap().top());

    hover(cx, "chat-0");
    click(cx, "options-0");
    cx.simulate_keystrokes("m o v e enter");
    cx.simulate_keystrokes("r e l enter");
    assert_eq!(
        Settings::load(root.path()).session_folder("session"),
        Some("Release")
    );
    click(cx, "session-folder-0");
    assert!(Settings::load(root.path()).session_folders[0].collapsed);
    cx.update(|_, cx| {
        let v = ide.read(cx);
        let rows = v
            .sessions
            .sidebar_rows(&v.settings, cx.global::<Preferences>());
        assert!(
            matches!(rows.as_slice(), [SessionRow::Folder { count: 2, .. }]),
            "{rows:?}"
        );
    });
    hover(cx, "session-folder-0");
    click(cx, "folder-options-0");
    cx.simulate_keystrokes("enter cmd-a");
    cx.simulate_input("Deploy");
    cx.simulate_keystrokes("enter");
    let settings = Settings::load(root.path());
    assert_eq!(settings.session_folder("second"), Some("Deploy"));
    assert!(settings.session_folders[0].collapsed);

    cx.update(|w, cx| ide.update(cx, |v, cx| v.pick(crate::app::Picker::Sessions, w, cx)));
    cx.simulate_input("Deploy");
    cx.update(|_, cx| assert_eq!(ide.read(cx).choices(cx).len(), 2));
    cx.simulate_keystrokes("enter");
    assert!(!Settings::load(root.path()).session_folders[0].collapsed);
    hover(cx, "chat-0");
    click(cx, "options-0");
    cx.simulate_keystrokes("r e m o v e enter");
    let settings = Settings::load(root.path());
    assert_eq!(settings.session_folder("session"), None);
    assert_eq!(settings.session_folder("second"), Some("Deploy"));
    hover(cx, "session-folder-0");
    click(cx, "folder-options-0");
    cx.simulate_keystrokes("r e m o v e enter");
    assert!(Settings::load(root.path()).session_folders.is_empty());
    assert_eq!(cx.debug_bounds("chat-0").unwrap().top(), folder.top());
    assert!(cx.debug_bounds("chat-1").unwrap().top() > cx.debug_bounds("chat-0").unwrap().top());
}

#[test]
fn groups_follow_filters_and_leave_loose_pins_first() {
    use SessionRow::{Chat as Row, Folder};
    let mut sessions = Sessions::default();
    let mut settings: Settings = serde_json::from_str("{}").unwrap();
    let mut prefs = Preferences::default();
    prefs.only_agent = Some(Agent::Codex);
    for id in ["top", "pin", "loose", "work", "old", "hidden", "pending"] {
        let agent = if id == "hidden" {
            Agent::Claude
        } else {
            Agent::Codex
        };
        sessions.chats.push(Chat::new(
            Session {
                agent,
                id: id.into(),
                title: id.into(),
                time: 0,
                created: 0,
                log: None,
            },
            id == "pending",
        ));
    }
    settings.pins.extend(["top".into(), "pin".into()]);
    settings.archived.insert("old".into());
    settings.name_session_folder(None, "Work").unwrap();
    settings.name_session_folder(None, "Empty").unwrap();
    assert!(
        settings
            .name_session_folder(Some("Empty"), " Work ")
            .is_err()
    );
    assert!(settings.name_session_folder(None, "work").is_err());
    assert!(settings.name_session_folder(None, " ").is_err());
    settings.move_session("work", Some("Empty"));
    for id in ["pin", "work", "old", "hidden", "pending"] {
        settings.move_session(id, Some("Work"));
    }
    assert_eq!(
        sessions.sidebar_rows(&settings, &prefs),
        [
            Row {
                index: 0,
                nested: false
            },
            Folder {
                index: 0,
                count: 0,
                unread: false
            },
            Folder {
                index: 1,
                count: 2,
                unread: false
            },
            Row {
                index: 1,
                nested: true
            },
            Row {
                index: 3,
                nested: true
            },
            Row {
                index: 2,
                nested: false
            },
        ]
    );
    settings.session_folders[1].collapsed = true;
    settings.results.insert(
        "work".into(),
        project::SessionResult {
            unread: true,
            failed: false,
        },
    );
    assert_eq!(
        sessions.sidebar_rows(&settings, &prefs)[2],
        Folder {
            index: 1,
            count: 2,
            unread: true
        }
    );
    sessions.show_archived = true;
    assert_eq!(
        sessions.sidebar_rows(&settings, &prefs),
        [Folder {
            index: 1,
            count: 1,
            unread: false
        }]
    );
}
