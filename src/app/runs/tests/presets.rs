use super::*;
use gpui::Modifiers;

#[gpui::test]
fn test_presets_save_editable_commands(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("yarn.lock"), "").unwrap();
    std::fs::create_dir(root.path().join("web")).unwrap();
    let mut editor = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            RunAction::New.perform(&mut v, w, cx);
            v
        });
        editor = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = editor.unwrap();
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let point = cx.debug_bounds(label).unwrap().center();
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "preset-Yarn test");
    cx.simulate_input("web");
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let c = &v.settings.runs[0];
            assert_eq!(c.name, "Yarn test");
            assert_eq!(c.command, "yarn test");
            assert_eq!(c.directory, "web");
            RunAction::New.perform(v, w, cx);
        });
    });
    cx.run_until_parked();
    cx.simulate_input("Unit tests");
    click(cx, "preset-Jest");
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let c = &v.settings.runs[1];
            assert_eq!(c.name, "Unit tests");
            assert_eq!(c.command, "yarn jest");
            RunAction::New.perform(v, w, cx);
        });
    });
    cx.run_until_parked();
    std::fs::write(root.path().join("web/package-lock.json"), "{}").unwrap();
    click(cx, "preset-Cypress open");
    click(cx, "preset-Cypress run");
    cx.simulate_input("web");
    cx.simulate_keystrokes("tab");
    cx.simulate_input(".env.test");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert!(ide.read(cx).dialog.is_some()));
    let env = root.path().join("web/.env.test");
    std::fs::write(&env, "CYPRESS_host=staging").unwrap();
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let c = &v.settings.runs[2];
            assert_eq!(c.name, "Cypress run");
            assert_eq!(c.command, "npx --no-install cypress run");
            assert_eq!(c.directory, "web");
            assert_eq!(c.env_file, ".env.test");
            RunAction::EditSelected.perform(v, w, cx);
        });
    });
    cx.simulate_keystrokes("enter");
    std::fs::remove_file(env).unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.settings.runs[2].env_file, ".env.test");
            RunAction::Start.perform(v, w, cx);
            assert!(v.status.contains(".env.test"), "{}", v.status);
            assert!(v.shells.tabs.is_empty());
        });
    });
}
