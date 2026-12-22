use super::*;
use crate::app::{
    Agent, IdeCommand as A, Page, Panel, Picker, Session, SessionAction, Terminal,
    actions::SHORTCUTS, project::SessionResult, sessions::Chat, ui::layout::Area,
};

#[gpui::test]
fn enabled_agents_apply_on_save_and_restore_hidden_history(cx: &mut TestAppContext) {
    let codex = SHORTCUTS.iter().find(|s| s.id == "codex").unwrap();
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        prefs.assign(codex, "cmd-j".into()).unwrap();
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.options.preferences_dir = root.path().to_owned();
            v.panel = Panel::Agents;
            for agent in [Agent::Codex, Agent::Claude] {
                let info = Session {
                    agent,
                    id: agent.label().into(),
                    title: agent.label().into(),
                    time: 1,
                    log: None,
                    created: 1,
                };
                let mut chat = Chat::new(info, false);
                chat.terminal = Some(Terminal::spawn(root.path(), "/bin/cat", &[], cx).unwrap());
                v.sessions.chats.push(chat);
            }
            v.sessions.last_agent = Some("Codex".into());
            v.page = Page::Agent("Codex".into());
            v.history.push((v.page.clone(), None));
            v.forward.push((v.page.clone(), None));
            v.settings.pins.insert("Codex".into());
            v.settings.results.insert(
                "Codex".into(),
                SessionResult {
                    unread: true,
                    failed: false,
                },
            );
            v.options_open(w, cx);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    let original = cx.debug_bounds("toolbar-new-session").unwrap();
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("claude");
    cx.run_until_parked();
    click(cx, "hit-Enabled agents");
    let help = cx.debug_bounds("help-Enabled agents").unwrap();
    for id in [
        "setting-Enabled agents-Both",
        "setting-Enabled agents-Codex",
        "setting-Enabled agents-Claude Code",
    ] {
        let choice = cx.debug_bounds(id).expect(id);
        assert!(choice.top() > help.bottom(), "{id} overlaps the help text");
    }
    click(cx, "setting-Enabled agents-Claude Code");
    cx.update(|_, cx| {
        assert_eq!(ide.read(cx).options.draft.only_agent, Some(Agent::Claude));
        assert_eq!(cx.global::<Preferences>().only_agent, None);
    });
    click(cx, "save-settings");
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(!v.options.open, "{}", v.options.message);
        assert_eq!(cx.global::<Preferences>().only_agent, Some(Agent::Claude));
    });
    assert!(cx.debug_bounds("toolbar-new-session").unwrap().left() > original.left());
    let saved: Preferences =
        serde_json::from_slice(&std::fs::read(root.path().join("preferences.json")).unwrap())
            .unwrap();
    assert_eq!(saved.only_agent, Some(Agent::Claude));
    assert!(
        search_index("codex", &saved)
            .iter()
            .all(|(_, target)| !matches!(target, Target::Key(_)))
    );
    assert_eq!(saved.default_agent(Agent::Codex), Agent::Claude);
    assert!(A::new_session(&saved) == A::Sessions(SessionAction::NewDefault));
    let key = Keystroke::parse("cmd-j").unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(v.page == Page::Empty && v.sessions.last_agent.is_none());
            assert!(v.history.is_empty() && v.forward.is_empty());
            assert!(v.terminal("Codex").is_some());
            assert!(v.shortcut(&key, w, cx).is_none());
            assert!(!v.sessions.has_unread(&v.settings, &saved));
            v.session("Codex".into(), w, cx);
            assert!(v.page == Page::Empty);
            v.picker.mode = Some(Picker::Sessions);
            let choices = v.choices(cx);
            assert_eq!(choices.len(), 1);
            assert_eq!(choices[0].0, "Claude");
            v.picker.mode = Some(Picker::Actions);
            let choices = v.choices(cx);
            assert!(!choices.iter().any(|(_, _, a)| matches!(
                a,
                A::Pick(Picker::Agents) | A::Sessions(SessionAction::New(_))
            )));
            assert!(
                choices
                    .iter()
                    .any(|(_, _, a)| *a == A::Sessions(SessionAction::NewDefault))
            );
            v.picker.mode = None;
            v.sessions.last_agent = Some("Claude".into());
            v.sessions.split = true;
            v.page = Page::Review;
            v.zoom = Some(Area::Session);
            v.options_open(w, cx);
        });
    });
    cx.run_until_parked();
    click(cx, "setting-Enabled agents-Codex");
    click(cx, "save-settings");
    cx.update(|w, cx| {
        let prefs = cx.global::<Preferences>();
        let v = ide.read(cx);
        assert_eq!(prefs.default_agent(Agent::Claude), Agent::Codex);
        assert!(v.page == Page::Review && !v.split_visible() && v.zoom.is_none());
        assert!(v.shortcut(&key, w, cx) == Some(codex.action.clone()));
        assert!(v.sessions.has_unread(&v.settings, prefs));
        assert!(v.settings.pins.contains("Codex"));
    });
    cx.simulate_keystrokes("cmd-,");
    cx.run_until_parked();
    click(cx, "reset-section");
    click(cx, "save-settings");
    assert_eq!(cx.debug_bounds("toolbar-new-session").unwrap(), original);
    cx.update(|_, cx| {
        let prefs = cx.global::<Preferences>();
        assert!(A::new_session(prefs) == A::Pick(Picker::Agents));
        assert_eq!(ide.read(cx).sessions.history(prefs).count(), 2);
    });
}
