use crate::app::{Ide, IdeAction, Preferences, RunAction};
use gpui::{AppContext, TestAppContext, px, size};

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
