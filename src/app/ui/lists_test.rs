use super::{Agent, Ide, Page, Panel, Preferences, Session, database};
use gpui::{AppContext, ScrollDelta, ScrollWheelEvent, TestAppContext, point, px, size};
use std::time::Instant;
#[gpui::test]
fn populated_panes_resize(cx: &mut TestAppContext) {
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
            v.files.entries = (0..1000)
                .map(|i| (format!("example-{i}.rs").into(), 1, false))
                .collect();
            v.sessions.chats = (0..500)
                .map(|i| {
                    crate::app::sessions::Chat::new(
                        Session {
                            id: i.to_string(),
                            title: format!("Work {i}"),
                            agent: Agent::Codex,
                            time: 0,
                            created: 0,
                        },
                        false,
                    )
                })
                .collect();
            v.vcs.output = "test output\n".repeat(2000);
            v.vcs.log = (0..2000)
                .map(|i| crate::git::Commit {
                    hash: format!("{i:08}"),
                    subject: format!("Commit {i}"),
                    ..Default::default()
                })
                .collect();
            let db = root.path().join("sample.db");
            v.settings.databases.push(db.clone());
            v.console.db = Some(db);
            v.console.tables = (0..1000).map(|i| format!("table {i}")).collect();
            v.console.view = super::DataView::Console;
            v.console.grid = database::Grid {
                columns: (0..200).map(|i| format!("Column {i}")).collect(),
                rows: vec![vec!["sample".into(); 200]; 500],
                message: "500 rows".into(),
            };
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    for (name, panel, page) in [
        ("Project", Panel::Files, Page::Empty),
        ("Sessions", Panel::Agents, Page::Empty),
        ("SQL", Panel::Hidden, Page::DataSource),
        ("Git", Panel::Hidden, Page::Empty),
        ("Git console", Panel::Hidden, Page::Empty),
    ] {
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                v.panel = panel;
                v.page = page;
                v.console.visible = name == "SQL";
                v.vcs.visible = name.starts_with("Git");
                v.vcs.console = name == "Git console";
                cx.notify()
            })
        });
        cx.run_until_parked();
        let start = Instant::now();
        for n in 0..5 {
            cx.simulate_resize(size(px(1000. + n as f32), px(600.)));
            cx.run_until_parked();
        }
        eprintln!("{name} five resizes {:?}", start.elapsed());
        let (first, last) = match name {
            "Project" => ("file-0", "file-999"),
            "Sessions" => ("chat-0", "chat-499"),
            "Git" => ("commit-0", "commit-1999"),
            "Git console" => ("git-output-0", "git-output-1999"),
            _ => ("result-0", "result-499"),
        };
        let bounds = cx.debug_bounds(first).expect(name);
        assert!(bounds.size.width > px(190.), "{name} must span its list");
        assert!(cx.debug_bounds(last).is_none());
        let wheel = |cx: &mut gpui::VisualTestContext, dx, dy| {
            let mut position = bounds.center();
            if name == "SQL" {
                position.x = px(180.);
            }
            cx.simulate_event(ScrollWheelEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
                ..Default::default()
            });
            cx.run_until_parked();
        };
        if name == "SQL" {
            assert!(cx.debug_bounds("table-0").unwrap().size.width > px(140.));
            assert!(cx.debug_bounds("table-999").is_none());
            assert!(cx.debug_bounds("column-0").is_some());
            assert!(cx.debug_bounds("column-199").is_none());
            wheel(cx, 120., -3.);
            assert_eq!(cx.debug_bounds(first), Some(bounds));
            wheel(cx, -50000., 0.);
            assert!(cx.debug_bounds(last).is_none());
            let header = cx.debug_bounds("column-199").unwrap();
            assert!(header.left() > px(0.) && header.right() <= px(1004.));
            wheel(cx, -120., -3.);
            assert_eq!(cx.debug_bounds(first).unwrap().top(), bounds.top());
            wheel(cx, 3., 120.);
            assert_eq!(cx.debug_bounds("column-199"), Some(header));
            wheel(cx, 0., -50000.);
            assert!(cx.debug_bounds(last).is_some());
            wheel(cx, 3., -120.);
            assert_eq!(cx.debug_bounds("column-199"), Some(header));
        } else if matches!(name, "Sessions" | "Git console") {
            wheel(cx, 0., -50000.);
            assert!(cx.debug_bounds(last).is_some(), "{name}");
        }
        if matches!(name, "Project" | "Git") {
            cx.update(|_, cx| {
                ide.update(cx, |v, cx| {
                    let (scroll, index) = if name == "Git" {
                        (&v.vcs.log_scroll, 1999)
                    } else {
                        (&v.files.scroll, 999)
                    };
                    scroll.scroll_to_item(index, gpui::ScrollStrategy::Center);
                    cx.notify()
                })
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds(last).is_some());
        }
    }
}

#[gpui::test]
fn shortcuts_tab_into_unmounted_rows(cx: &mut TestAppContext) {
    use super::{actions::SHORTCUTS, preferences::Section};
    use gpui::Focusable;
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
            v.options_open(w, cx);
            v.options.section = Section::Keys;
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.run_until_parked();
    let last = SHORTCUTS.len() - 1;
    let selector = "binding-20";
    assert!(cx.debug_bounds("binding-0").is_some());
    assert!(cx.debug_bounds(selector).is_none());
    cx.update(|w, cx| w.focus(&ide.read(cx).options.discard_focus));
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    cx.update(|w, cx| {
        let o = &ide.read(cx).options;
        assert!(o.key_focus(last * 2, cx).is_focused(w));
        assert!(o.key_scroll.0.borrow().base_handle.offset().y < px(-300.));
        w.focus(&o.search.focus_handle(cx));
    });
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert!(cx.debug_bounds("binding-0").is_some());
    assert!(cx.debug_bounds(selector).is_none());
    cx.update(|w, cx| {
        let o = &ide.read(cx).options;
        assert!(o.key_focus(0, cx).is_focused(w));
        assert_eq!(o.key_scroll.0.borrow().base_handle.offset().y, px(0.));
        o.search.clone().update(cx, |f, cx| {
            f.set_value(format!(r#""{}""#, SHORTCUTS[20].name), w, cx)
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds(selector).is_some());
}

#[gpui::test]
fn file_picker_scrolls_and_resets_after_search(cx: &mut TestAppContext) {
    use super::Picker;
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
            v.picker.mode = Some(Picker::Files);
            v.files.paths = std::sync::Arc::new(
                (0..1000)
                    .map(|i| root.path().join(format!("file-{i}.rs")))
                    .collect(),
            );
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("choice-0").unwrap().size.width > px(500.));
    assert!(cx.debug_bounds("choice-59").is_none());
    cx.update(|_, cx| ide.update(cx, |v, _| v.picker.selected = 58));
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    assert!(cx.debug_bounds("choice-59").is_some());
    cx.update(|w, cx| {
        let filter = ide.read(cx).picker.filter.clone();
        filter.update(cx, |s, cx| s.set_value("file-999", w, cx));
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert_eq!(v.picker.selected, 0);
        assert_eq!(v.choices(cx)[0].0, "file-999.rs");
        assert_eq!(
            v.picker.results_scroll.0.borrow().base_handle.offset().y,
            px(0.)
        );
    });
}
