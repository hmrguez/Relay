use super::{DataView, Ide, Panel, Preferences, database};
use gpui::{AppContext, Focusable, Modifiers, MouseButton, TestAppContext, px, size};

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
}

#[gpui::test]
fn result_thumb_scrolls_headers_and_rows_together(cx: &mut TestAppContext) {
    use super::Page;
    use gpui::{ScrollDelta, ScrollWheelEvent, point};
    init(cx);
    let root = tempfile::tempdir().unwrap();
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.page = Page::DataSource;
            v.console.view = DataView::Console;
            v.console.grid.columns = vec![database::Column::default(); 4];
            v.console.grid.rows = vec![vec!["x".repeat(40); 4]; 50];
            v
        });
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    let track = cx.debug_bounds("results-horizontal-scrollbar").unwrap();
    let viewport = "results-viewport";
    assert_eq!(cx.debug_bounds(viewport).unwrap().bottom(), track.top());
    let start = point(track.left() + px(12.), track.center().y);
    let m = Modifiers::default();
    cx.simulate_mouse_move(start, None, m);
    cx.simulate_mouse_down(start, MouseButton::Left, m);
    // GPUI throttles thumb movement to 120 Hz.
    std::thread::sleep(std::time::Duration::from_millis(12));
    cx.simulate_mouse_move(track.center(), MouseButton::Left, m);
    cx.simulate_mouse_up(track.center(), MouseButton::Left, m);
    cx.run_until_parked();
    let row = cx.debug_bounds("result-0").unwrap();
    assert!(row.left() < track.left());
    assert_eq!(cx.debug_bounds("column-0").unwrap().left(), row.left());
    cx.simulate_event(ScrollWheelEvent {
        position: row.center(),
        delta: ScrollDelta::Pixels(point(px(50.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("result-0").unwrap().left(),
        row.left() + px(50.)
    );
    cx.simulate_resize(size(px(1500.), px(600.)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds(viewport).unwrap().bottom(), track.bottom());
    assert_eq!(cx.debug_bounds("column-0").unwrap().left(), track.left());
}

#[gpui::test]
fn source_chevron_preserves_nested_folds(cx: &mut TestAppContext) {
    use super::{Kind, sources::Source};
    init(cx);
    let root = tempfile::tempdir().unwrap();
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.console.visible = true;
            v.settings.sources = vec![Source::blank(Kind::Postgres)];
            v.settings.databases = vec![root.path().join("other.db")];
            v.data.active = Some(0);
            v.data.schema = vec![vec!["public".into(), "fruit".into(), "BASE TABLE".into()]];
            v
        });
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    let chevron = cx.debug_bounds("connection-chevron").unwrap().center();
    let schema = cx.debug_bounds("schema-0").unwrap();
    let expanded = cx.debug_bounds("database-0").unwrap().top();
    assert!(expanded > schema.bottom());
    for (point, next_top) in [
        (schema.center(), schema.bottom()),
        (chevron, schema.top()),
        (chevron, schema.bottom()),
        (schema.center(), expanded),
    ] {
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("database-0").unwrap().top(), next_top);
    }
}

#[gpui::test]
fn table_and_query_console_are_independent(cx: &mut TestAppContext) {
    init(cx);
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("example.db");
    let other = root.path().join("other.db");
    database::create(&other).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TABLE fruit(name TEXT); INSERT INTO fruit VALUES ('lime');
            WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i+1 FROM n WHERE i<101)
            INSERT INTO fruit SELECT 'fruit ' || i FROM n;",
        )
        .unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.settings.databases = vec![path.clone(), other.clone()];
            v.connect(path.clone(), w, cx);
            v.console
                .sql
                .update(cx, |s, cx| s.set_value("DELETE FROM fruit", w, cx));
            v.console.writes = true;
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.run_until_parked();
    let pos = cx.debug_bounds("table-0").unwrap().center();
    cx.simulate_click(pos, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("column-0").unwrap().left(),
        cx.debug_bounds("result-0").unwrap().left()
    );
    let before = cx.update(|_, cx| ide.read(cx).console.query_id);
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.console.selected(None, "fruit"));
        assert_eq!(v.console.grid().rows[0][0], "lime");
        assert_eq!(v.console.query_id, before);
    });
    let chevron = cx.debug_bounds("connection-chevron").unwrap().center();
    let collapsed_top = cx.debug_bounds("database-0").unwrap().bottom();
    let expanded_top = cx.debug_bounds("database-1").unwrap().top();
    assert!(expanded_top > collapsed_top);
    for top in [collapsed_top, expanded_top] {
        cx.simulate_click(chevron, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("database-1").unwrap().top(), top);
        cx.update(|_, cx| {
            let v = ide.read(cx);
            assert!(v.console.selected(None, "fruit"));
            assert_eq!(v.console.grid().rows[0][0], "lime");
        });
    }
    let next = cx.debug_bounds("Next Page").unwrap().center();
    cx.simulate_click(next, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert_eq!(v.console.grid().rows, [["fruit 101"]]);
    });
    cx.simulate_click(next, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).console.grid().rows, [["fruit 101"]]));
    let prev = cx.debug_bounds("Previous Page").unwrap().center();
    cx.simulate_click(prev, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).console.grid().rows[0][0], "lime"));
    let size_button = cx.debug_bounds("page-size").unwrap().center();
    cx.simulate_click(size_button, Modifiers::default());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).console.grid().rows.len(), 25));
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-f");
    cx.run_until_parked();
    cx.update(|w, cx| {
        let DataView::Table(t) = &ide.read(cx).console.view else {
            panic!()
        };
        assert!(t.filter.focus_handle(cx).is_focused(w));
    });
    cx.simulate_keystrokes("f r u i t space 1 0 1");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let DataView::Table(t) = &ide.read(cx).console.view else {
            panic!()
        };
        assert_eq!(t.filter.read(cx).value().as_str(), "fruit 101");
        assert_eq!(t.request.filter, "fruit 101");
    });
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(250));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).console.grid().rows, [["fruit 101"]]));
    cx.simulate_keystrokes("0 enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(ide.read(cx).console.grid().rows.is_empty()));
    let scope = cx.debug_bounds("filter-column").unwrap().center();
    cx.simulate_click(scope, Modifiers::default());
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    cx.update(|w, cx| {
        let DataView::Table(t) = &ide.read(cx).console.view else {
            panic!()
        };
        assert_eq!(t.request.column.as_deref(), Some("name"));
        assert!(t.filter.focus_handle(cx).is_focused(w));
    });
    cx.simulate_keystrokes("cmd-a backspace");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).console.grid().rows.len(), 25));
    for (i, db) in [path, other].into_iter().enumerate() {
        let pos = cx
            .debug_bounds(["database-0", "database-1"][i])
            .unwrap()
            .center();
        cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
        cx.update(|_, cx| assert_eq!(ide.read(cx).choices(cx)[0].0, "Open Query Console"));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|w, cx| {
            let v = ide.read(cx);
            assert_eq!(v.console.db.as_ref(), Some(&db));
            assert!(matches!(v.console.view, DataView::Console));
            assert!(v.console.sql.focus_handle(cx).is_focused(w));
            assert_eq!(v.console.writes, i == 0);
            if i == 0 {
                assert_eq!(v.console.sql.read(cx).value().as_str(), "DELETE FROM fruit");
            }
        });
    }
}
