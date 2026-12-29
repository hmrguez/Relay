use crate::app::{Ide, Page, Preferences, project};
use gpui::{AppContext, Modifiers, px, size};
use gpui::{TestAppContext, VisualTestContext};
use std::os::unix::fs::PermissionsExt;
use std::{fs, time::Duration};

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let point = cx.debug_bounds(id).expect(id).center();
    cx.simulate_mouse_move(point, None, Modifiers::default());
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn results_follow_the_process_and_support_filtering_and_navigation(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs.behavior.terminal_style());
        cx.set_global(prefs);
    });
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let script = root.join("node_modules/.bin/jest");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(root.join("cart.test.js"), "line one\nline two\n").unwrap();
    fs::write(&script,r#"#!/bin/sh
        report=${2#--reporters=}
        echo '{"file":"cart.test.js","cases":[{"name":"adds","status":"passed","duration":5},{"name":"removes","status":"failed","line":2,"error":"Expected 1, received 0"},{"name":"totals","status":"pending"}]}' >> "${report%/*}/results.jsonl"
        exit 1
    "#).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let mut editor = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.clone(), w, cx);
            v.load_id += 1;
            v.settings.runs.push(project::RunConfig {
                id: "unit".into(),
                name: "Unit tests".into(),
                command: "./node_modules/.bin/jest".into(),
                ..Default::default()
            });
            v.launch("unit", w, cx);
            v.settings.load_error = Some("In-memory test".into());
            v.ready = true;
            v
        });
        editor = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = editor.unwrap();
    cx.simulate_resize(size(px(800.), px(600.)));
    for _ in 0..100 {
        cx.run_until_parked();
        if cx.debug_bounds("rerun-failed").is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(cx.debug_bounds("assertion-error").is_some());
    let retry = cx.debug_bounds("rerun-failed").unwrap();
    assert!(
        retry.right() <= px(800.)
            && retry.left() > cx.debug_bounds("tests-Skipped").unwrap().right()
    );
    click(cx, "tests-Passed");
    cx.update(|_, cx| {
        assert_eq!(
            ide.read(cx).shells.tabs[0].results.as_ref().unwrap().filter,
            Some(project::results::Status::Passed)
        )
    });
    let first = cx.debug_bounds("test-case-0-0").unwrap();
    assert!(first.size.width > px(600.));
    click(cx, "tests-Skipped");
    assert_eq!(cx.debug_bounds("test-case-0-2").unwrap().top(), first.top());
    click(cx, "test-suite-0");
    cx.update(|_, cx| {
        assert!(
            ide.read(cx).shells.tabs[0]
                .results
                .as_ref()
                .unwrap()
                .collapsed
                .contains(&0)
        )
    });
    click(cx, "tests-Failed");
    click(cx, "test-case-0-1");
    assert!(cx.debug_bounds("assertion-error").is_some());
    click(cx, "show-Output");
    cx.update(|_, cx| assert!(ide.read(cx).shells.tabs[0].results.as_ref().unwrap().raw));
    click(cx, "show-Tests");
    click(cx, "test-source");
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.page == Page::File(root.join("cart.test.js")));
        assert_eq!(v.shells.tabs.len(), 1);
    });
}
