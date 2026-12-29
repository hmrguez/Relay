use super::{Ide, Preferences, SETTINGS, Section, Target, page, search_index};
use gpui::{
    AppContext, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, px, size,
};

#[test]
fn catalog_round_trips_and_all_controls_are_reachable() {
    let mut prefs: Preferences = serde_json::from_str("{}").unwrap();
    let mut labels = std::collections::HashSet::new();
    for (i, s) in SETTINGS.iter().enumerate() {
        assert!(labels.insert(s.label), "duplicate label {}", s.label);
        assert!(!s.modified(&prefs), "incorrect default for {}", s.label);
        assert!(page::rows(s.section).contains(&Some(i)));
        assert!(
            search_index(&s.label.to_lowercase(), &prefs)
                .iter()
                .any(|(_, t)| matches!(t, Target::Setting(n) if *n == i))
        );
        let choices = if s.values.is_empty() {
            &[0, 1][..]
        } else {
            s.values
        };
        assert!(choices.is_sorted() && choices.contains(&s.default));
        if !s.choices.is_empty() {
            assert!(s.choices.len() <= 3, "three focus targets per setting");
            for (index, label) in s.choices.iter().enumerate() {
                assert_eq!(s.display(index as u16), *label);
            }
        }
        let other = *choices.iter().find(|&&v| v != s.default).unwrap();
        (s.set)(&mut prefs, other);
        assert_eq!((s.get)(&prefs), other);
    }
    let mut restored: Preferences =
        serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
    assert!(prefs == restored);
    for s in SETTINGS {
        (s.set)(&mut restored, s.default);
    }
    assert!(restored == Preferences::default());
}

#[test]
fn invalid_options_do_not_discard_other_preferences() {
    let prefs: Preferences = serde_json::from_str(r#"{
        "open_shell":true, "disable_double_shift":true, "font":"Menlo",
        "behavior":{"grid_size":0,"page_size":25,"refresh_seconds":0,"soft_wrap":true,"font_size":"big"}
    }"#).unwrap();
    assert!(!prefs.behavior.automatic_updates);
    assert!(prefs.disable_double_shift && prefs.open_shell);
    assert_eq!(prefs.font.family(), "Menlo");
    assert_eq!(prefs.behavior.grid_size, 16);
    assert_eq!(prefs.behavior.page_size, 25);
    assert_eq!(prefs.behavior.refresh_seconds, 5);
    assert_eq!(prefs.behavior.font_size, 13);
    assert!(prefs.behavior.soft_wrap);
}

fn click(cx: &mut VisualTestContext, label: &'static str) {
    let point = cx.debug_bounds(label).expect(label).center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

fn settings(
    cx: &mut TestAppContext,
) -> (tempfile::TempDir, gpui::Entity<Ide>, &mut VisualTestContext) {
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
            v.options.preferences_dir = root.path().to_owned();
            v.options_open(w, cx);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    (root, ide, cx)
}

#[gpui::test]
fn settings_search_reveals_rows_reset_and_cancel_are_local(cx: &mut TestAppContext) {
    let (root, ide, cx) = settings(cx);
    click(cx, "switch-Terminal on startup");
    cx.update(|w, cx| {
        let o = &ide.read(cx).options;
        assert!(o.draft.open_shell);
        assert!(
            o.focus.is_focused(w),
            "clicking a switch took keyboard focus"
        );
    });
    cx.simulate_keystrokes("shift-tab");
    cx.update(|w, cx| assert!(ide.read(cx).options.close_focus.is_focused(w)));
    click(cx, "nav-Editor");
    click(cx, "plus-Font size");
    cx.update(|_, cx| {
        let o = &ide.read(cx).options;
        assert!(o.draft.open_shell);
        assert_eq!(o.draft.behavior.font_size, 14);
        assert_eq!(cx.global::<Preferences>().behavior.font_size, 13);
    });
    click(cx, "reset-section");
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("diagnostic count");
    cx.run_until_parked();
    click(cx, "hit-Diagnostic count");
    let switch = cx.debug_bounds("switch-Diagnostic count").unwrap();
    let save = cx.debug_bounds("save-settings").unwrap();
    assert!(switch.bottom() <= save.top(), "{switch:?} vs {save:?}");
    click(cx, "switch-Diagnostic count");
    cx.update(|_, cx| {
        let o = &ide.read(cx).options;
        assert_eq!(o.section, Section::Editor);
        assert!(!o.draft.behavior.diagnostic_count);
        assert!(o.draft.open_shell);
        assert_eq!(o.draft.behavior.font_size, 13);
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| {
        assert!(!ide.read(cx).options.open);
        assert!(!cx.global::<Preferences>().open_shell);
        assert!(cx.global::<Preferences>().behavior.diagnostic_count);
    });
    let file = root.path().join("preferences.json");
    assert!(!file.exists());
    cx.simulate_keystrokes("cmd-,");
    cx.run_until_parked();
    for query in [
        "automatic updates",
        "rows per page",
        "terminal font size",
        "show unchanged lines",
        "soft wrap",
    ] {
        cx.simulate_keystrokes("cmd-f");
        cx.simulate_input(query);
        cx.run_until_parked();
        let press = |cx: &mut VisualTestContext, key: &str| {
            cx.simulate_keystrokes(key);
            cx.simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse(key).unwrap(),
            });
            cx.run_until_parked();
        };
        press(cx, "enter");
        press(
            cx,
            if query.starts_with("rows") || query.ends_with("size") {
                "right"
            } else {
                "space"
            },
        );
        cx.run_until_parked();
    }
    click(cx, "save-settings");
    let prefs: Preferences = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert!(prefs.behavior.automatic_updates);
    assert_eq!(prefs.behavior.page_size, 200);
    assert_eq!(prefs.behavior.terminal_size, 14);
    assert!(prefs.behavior.soft_wrap);
    assert!(prefs.behavior.expand_diff);
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(!v.options.open);
        assert_eq!(v.console.page_size, 200);
        assert!(v.vcs.expanded);
        assert_eq!(
            cx.global::<crate::terminal::TerminalStyle>().line_height,
            19.
        );
        assert!(&prefs == cx.global::<Preferences>());
    });
}

mod agents;

mod groups;

#[gpui::test]
fn test_results_preference_saves_and_preserves_terminal_only_commands(cx: &mut TestAppContext) {
    use std::{fs, os::unix::fs::PermissionsExt};
    let (dir, ide, cx) = settings(cx);
    let root = dir.path();
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("test results");
    cx.run_until_parked();
    click(cx, "hit-Test results panel");
    click(cx, "switch-Test results panel");
    cx.update(|_, cx| {
        assert!(cx.global::<Preferences>().behavior.test_results);
        assert!(!ide.read(cx).options.draft.behavior.test_results);
    });
    click(cx, "save-settings");
    let prefs: Preferences =
        serde_json::from_slice(&fs::read(root.join("preferences.json")).unwrap()).unwrap();
    assert!(!prefs.behavior.test_results);
    let path = root.join("node_modules/.bin/jest");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "#!/bin/sh\nprintf '%s' \"$#\" > argc\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.ready = false;
            v.settings.runs.push(crate::project::RunConfig {
                id: "unit".into(),
                name: "Unit".into(),
                command: "./node_modules/.bin/jest".into(),
                ..Default::default()
            });
            v.launch("unit", w, cx);
            assert!(v.shells.tabs[0].results.is_none());
        });
    });
    for _ in 0..100 {
        if fs::read_to_string(root.join("argc")).as_deref().ok() == Some("0") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("Expected an unmodified command in terminal mode");
}
