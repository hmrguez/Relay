use super::{Agent, Ide, Page, Panel, Preferences, Session, database};
use gpui::{AppContext, TestAppContext, px, size};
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
            v.console.view = super::DataView::Console;
            v.console.grid = database::Grid {
                columns: (0..12).map(|i| format!("Column {i}")).collect(),
                rows: vec![vec!["sample".into(); 12]; 500],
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
    ] {
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                v.panel = panel;
                v.page = page;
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
            _ => ("result-0", "result-499"),
        };
        assert!(
            cx.debug_bounds(first).expect(name).size.width > px(190.),
            "{name} must span its list"
        );
        assert!(cx.debug_bounds(last).is_none());
        if name == "Project" {
            cx.update(|_, cx| {
                ide.update(cx, |v, cx| {
                    v.files
                        .scroll
                        .scroll_to_item(999, gpui::ScrollStrategy::Center);
                    cx.notify()
                })
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds(last).is_some());
        }
    }
}
