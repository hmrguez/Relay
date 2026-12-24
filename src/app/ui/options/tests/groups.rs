use super::*;

#[gpui::test]
fn disabled_review_controls_show_off_and_remember_choices(cx: &mut TestAppContext) {
    let (root, ide, cx) = settings(cx);
    cx.simulate_resize(size(px(1150.), px(900.)));
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("enable review groups");
    cx.run_until_parked();
    click(cx, "hit-Enable review groups");
    let master = "switch-Enable review groups";
    assert!(cx.debug_bounds("toggle-Local changes-false").is_some());
    click(cx, "switch-Local changes");
    cx.update(|_, cx| {
        let p = &ide.read(cx).options.draft;
        assert!(p.behavior.group_local);
        for s in SETTINGS {
            assert_eq!(
                s.enabled(p),
                s.section != Section::Groups || s.label == "Enable review groups",
                "{}",
                s.label
            );
        }
    });
    click(cx, master);
    assert!(cx.debug_bounds("toggle-Local changes-true").is_some());
    let reset = cx.debug_bounds("reset-section").unwrap().center();
    click(cx, "switch-Pull requests");
    click(cx, master);
    assert!(cx.debug_bounds("toggle-Local changes-false").is_some());
    cx.simulate_click(reset, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let p = &ide.read(cx).options.draft.behavior;
        assert!(!p.review_groups && !p.group_pulls);
    });
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("files per review");
    cx.run_until_parked();
    click(cx, "hit-Files per review");
    cx.update(|w, cx| assert!(ide.read(cx).options.focus.is_focused(w)));
    cx.simulate_keystrokes("right");
    click(cx, "plus-Files per review");
    click(cx, "save-settings");
    let saved: Preferences =
        serde_json::from_slice(&std::fs::read(root.path().join("preferences.json")).unwrap())
            .unwrap();
    assert!(!saved.behavior.review_groups);
    assert!(saved.behavior.group_local);
    assert!(!saved.behavior.group_pulls);
    assert_eq!(
        saved.behavior.group_files,
        Preferences::default().behavior.group_files
    );
    cx.simulate_keystrokes("cmd-, cmd-f");
    cx.simulate_input("enable review groups");
    cx.run_until_parked();
    click(cx, "hit-Enable review groups");
    click(cx, master);
    assert!(cx.debug_bounds("toggle-Local changes-true").is_some());
    assert!(cx.debug_bounds("toggle-Pull requests-false").is_some());
}
