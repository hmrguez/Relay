use crate::app::{Ide, IdeAction, Preferences, RunAction};
use gpui::{AppContext, TestAppContext, px, size};
mod presets;

#[gpui::test]
fn run_form_validates_saves_and_reopens(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        cx.set_global(Preferences::default());
    });
    let root = tempfile::tempdir().unwrap();
    let mut editor = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            // Ignore the async project probe so the test never saves user settings.
            v.load_id += 1;
            RunAction::New.perform(&mut v, w, cx);
            v
        });
        editor = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = editor.unwrap();
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert!(ide.read(cx).dialog.is_some()));
    cx.simulate_input("API");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("echo api");
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(v.dialog.is_none());
            assert_eq!(v.settings.runs[0].command, "echo api");
            RunAction::EditSelected.perform(v, w, cx);
        })
    });
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("API checks");
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.settings.runs.len(), 1);
            let config = &v.settings.runs[0];
            assert_eq!(config.name, "API checks");
            assert_eq!(v.settings.selected_run.as_ref(), Some(&config.id));
            RunAction::EditSelected.perform(v, w, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert!(ide.read(cx).dialog.is_none()));
}

#[gpui::test]
fn toolbar_and_new_configuration_stay_visible(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.settings.runs = (0..20)
                .map(|i| crate::project::RunConfig {
                    id: i.to_string(),
                    name: format!("Development server with a very long name {i}"),
                    command: "npm run preview".into(),
                    ..Default::default()
                })
                .collect();
            v.settings.selected_run = Some("1".into());
            v.pick(crate::app::Picker::Runs, w, cx);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    for width in [800., 1000., 1280.] {
        cx.simulate_resize(size(px(width), px(540.)));
        cx.run_until_parked();
        let db = cx.debug_bounds("database-tool").unwrap();
        let run = cx.debug_bounds("run-tool").unwrap();
        let add = cx.debug_bounds("new-run").unwrap();
        assert!(run.left() >= db.right(), "{width}: {run:?} vs {db:?}");
        assert!(
            add.bottom() <= px(540.) && add.size.height >= px(30.),
            "{add:?}"
        );
    }
    cx.simulate_input("new");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = entity.as_ref().unwrap().read(cx);
        let rows = v.choices(cx);
        assert!(rows.len() > 1);
        assert_eq!(rows[v.picker.selected].0, "New configuration…");
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(entity.unwrap().read(cx).dialog.is_some()));
}

#[gpui::test]
fn run_shortcuts_target_the_configuration_and_reuse_its_process(cx: &mut TestAppContext) {
    use crate::app::{IdeCommand, Picker, actions::SHORTCUTS};
    use gpui::{Keystroke, Modifiers};

    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("package.json"),
        r#"{"scripts":{"test":"echo test"}}"#,
    )
    .unwrap();
    let mut entity = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.settings.runs = ["Run", "Web"]
                .map(|name| crate::project::RunConfig {
                    id: name.into(),
                    name: name.into(),
                    command: "sleep 15".into(),
                    ..Default::default()
                })
                .to_vec();
            v.settings.selected_run = Some("Web".into());
            v.pick(Picker::Runs, w, cx);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    let button = cx.debug_bounds("run-key-0").unwrap().center();
    cx.simulate_mouse_move(button, None, Modifiers::default());
    cx.simulate_click(button, Modifiers::default());
    cx.run_until_parked();
    let recorder = cx.debug_bounds("recording-key").unwrap();
    assert!(recorder.bottom() <= px(450.), "{recorder:?}");
    cx.update(|_, cx| {
        ide.update(cx, |v, _| {
            assert!(v.options.open && v.picker.mode.is_none());
            assert_eq!(v.options.recording, Some(SHORTCUTS.len()));
            // Keep project settings in memory for the remainder of the test.
            v.ready = false;
        });
    });
    for key in ["a", "cmd-c", "cmd-r", "cmd-enter"] {
        cx.simulate_keystrokes(key);
        cx.update(|_, cx| {
            let o = &ide.read(cx).options;
            assert!(o.recording.is_some() && !o.message.is_empty());
            assert!(o.run_keys.is_empty());
        });
    }
    cx.simulate_keystrokes("cmd-j");
    cx.update(|_, cx| {
        ide.update(cx, |v, _| {
            assert_eq!(v.options.run_keys["Run"], "cmd-j");
            assert!(v.settings.run_keys.is_empty());
            v.set_key(0, "cmd-j".into());
            assert!(v.options.message.contains("Run"));
            v.set_key(SHORTCUTS.len() + 1, "cmd-j".into());
            assert!(v.options.message.contains("Run"));
            v.set_key(SHORTCUTS.len() + 1, "f8".into());
            v.set_key(SHORTCUTS.len() + 2, "f9".into());
        });
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(!v.options.open);
            assert_eq!(v.settings.selected_run.as_deref(), Some("Web"));
            let saved = serde_json::to_string(&v.settings).unwrap();
            v.settings = serde_json::from_str(&saved).unwrap();
            v.settings.runs[0].name = "Renamed".into();
            let resolve = |v: &Ide, key: &str, w: &gpui::Window, cx: &gpui::App| {
                let key = Keystroke::parse(key).unwrap();
                let Some(IdeCommand::Run(action)) = v.shortcut(&key, w, cx) else {
                    panic!("Missing run shortcut");
                };
                action
            };
            assert!(resolve(v, "f9", w, cx) == RunAction::Launch("script:test".into()));
            resolve(v, "cmd-j", w, cx).perform(v, w, cx);
            assert_eq!(
                v.settings.selected_run.as_deref(),
                Some("Run"),
                "{}",
                v.status
            );
            let first = v.shells.tabs[0].term.entity_id();
            resolve(v, "f8", w, cx).perform(v, w, cx);
            assert_eq!(v.shells.selected, 1);
            resolve(v, "cmd-j", w, cx).perform(v, w, cx);
            assert_eq!(v.shells.tabs.len(), 2);
            assert_eq!(v.shells.selected, 0);
            assert_eq!(v.shells.tabs[0].term.entity_id(), first);
            v.record_run_key("Run", w, cx);
        });
    });
    cx.simulate_keystrokes("backspace escape");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.settings.run_keys["Run"], "cmd-j");
            v.record_run_key("Run", w, cx);
        });
    });
    cx.simulate_keystrokes("delete cmd-enter");
    cx.update(|w, cx| {
        let v = ide.read(cx);
        assert!(
            v.shortcut(&Keystroke::parse("cmd-j").unwrap(), w, cx)
                .is_none()
        );
        assert_eq!(v.settings.run_keys.len(), 2);
        // A global remap made in another project takes precedence even
        // outside the SQL console, where this command is inactive.
        let query = SHORTCUTS.iter().find(|s| s.id == "query").unwrap();
        cx.global_mut::<Preferences>()
            .assign(query, "f8".into())
            .unwrap();
        let v = ide.read(cx);
        assert!(v.run_shortcut_hint("Web", cx).is_none());
        assert!(
            v.shortcut(&Keystroke::parse("f8").unwrap(), w, cx)
                .is_none()
        );
    });
}
