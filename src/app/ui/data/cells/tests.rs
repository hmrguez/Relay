use super::{DataView, Ide, Page, Panel, Preferences, database};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point,
    px, size,
};
use std::time::Duration;

#[gpui::test]
fn copy_follows_a_paused_pointer(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let value = "long-value".repeat(200);
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.page = Page::DataSource;
            v.console.visible = true;
            v.console.db = Some(root.path().join("sample.db"));
            v.console.view = DataView::Console;
            v.console.grid = database::Grid {
                columns: vec![
                    database::Column {
                        name: "id".into(),
                        data_type: "INTEGER".into(),
                        primary_key: true,
                        foreign_key: true,
                    },
                    database::Column {
                        name: "description".into(),
                        data_type: "TEXT".into(),
                        ..Default::default()
                    },
                ],
                rows: vec![vec!["42".into(), value.clone()]; 50],
                ..Default::default()
            };
            v
        });
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.run_until_parked();
    let y = cx.debug_bounds("result-0").unwrap().center().y;
    let id = cx.debug_bounds("column-0").unwrap();
    let primary = cx.debug_bounds("primary-key-0").unwrap();
    let foreign = cx.debug_bounds("foreign-key-0").unwrap();
    assert!(primary.left() >= id.left() && primary.right() <= foreign.left());
    assert!(foreign.right() < id.right());
    assert!(cx.debug_bounds("primary-key-1").is_none());
    assert!(cx.debug_bounds("foreign-key-1").is_none());
    let first = point(id.center().x, y);
    let column = cx.debug_bounds("column-1").unwrap();
    let second = point(column.center().x, y);
    let pause = |cx: &mut VisualTestContext, ms| {
        cx.background_executor
            .advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(primary.center(), None, Modifiers::default());
    pause(cx, 300);
    let detail = cx.debug_bounds("column-type-0").unwrap();
    assert!(detail.size.width > id.size.width);
    assert!(detail.bottom() <= id.top() || detail.top() >= id.bottom());
    cx.simulate_mouse_move(first, None, Modifiers::default());
    pause(cx, 200);
    cx.simulate_mouse_move(column.center(), None, Modifiers::default());
    pause(cx, 299);
    assert!(cx.debug_bounds("column-type-1").is_none());
    pause(cx, 1);
    let tip = cx.debug_bounds("column-type-1").unwrap();
    assert!(tip.bottom() <= column.top() || tip.top() >= column.bottom());
    assert!(cx.debug_bounds("copy-cell").is_none());
    assert!(cx.debug_bounds("cell-preview").is_none());
    cx.simulate_mouse_move(first, None, Modifiers::default());
    pause(cx, 310);
    assert!(cx.debug_bounds("copy-cell").is_some());
    assert!(cx.debug_bounds("cell-preview").is_none());
    for pos in [point(column.left() + px(5.), y), second] {
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        pause(cx, 200);
        assert!(cx.debug_bounds("cell-preview").is_none());
    }
    pause(cx, 110);
    let preview = cx.debug_bounds("cell-preview").unwrap();
    let row = cx.debug_bounds("result-0").unwrap();
    assert!(preview.bottom() <= row.top() || preview.top() >= row.bottom());
    assert!(preview.size.height > row.size.height);
    assert!(preview.size.width <= px(520.) && preview.size.height <= px(240.));
    let content = cx.debug_bounds("preview-text").unwrap();
    assert!(content.size.height > preview.size.height);
    cx.simulate_mouse_move(preview.center(), None, Modifiers::default());
    cx.simulate_event(ScrollWheelEvent {
        position: preview.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
        ..Default::default()
    });
    pause(cx, 350);
    assert_eq!(cx.debug_bounds("cell-preview"), Some(preview));
    assert!(cx.debug_bounds("preview-text").unwrap().top() < content.top());
    assert_eq!(cx.debug_bounds("result-0"), Some(row));
    let button = cx.debug_bounds("copy-cell").unwrap();
    assert!(button.left() > second.x && button.right() <= column.right());
    assert!(button.contains(&point(button.center().x, y)));
    cx.simulate_mouse_move(button.center(), None, Modifiers::default());
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), value);

    // The previous button's location should now copy the row.
    let assert_row = |cx: &mut VisualTestContext, pos| {
        cx.simulate_click(pos, Modifiers::default());
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().unwrap(),
            format!("42\t{value}")
        );
    };
    cx.simulate_mouse_move(first, None, Modifiers::default());
    assert_row(cx, button.center());
    cx.simulate_mouse_move(first, None, Modifiers::default());
    pause(cx, 350);
    let button = cx.debug_bounds("copy-cell").unwrap();
    assert!(button.right() <= column.left());
    cx.simulate_click(button.center(), Modifiers::default());
    assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), "42");
    cx.simulate_event(ScrollWheelEvent {
        position: first,
        delta: ScrollDelta::Pixels(point(px(0.), px(-5.))),
        ..Default::default()
    });
    pause(cx, 350);
    assert_row(cx, button.center());
}
