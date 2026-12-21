use super::*;

type Cell = (usize, usize);

#[derive(Default)]
pub(super) struct Hover {
    cell: Option<Cell>,
    origin: Point<Pixels>,
    pending: Option<Task<()>>,
    copied: bool,
}

impl Hover {
    fn clear(&mut self, cx: &mut Context<Self>) {
        if self.cell.is_some() && self.pending.is_none() {
            cx.notify();
        }
        *self = Self::default();
    }

    fn moved(&mut self, cell: Cell, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if event.dragging() {
            return self.clear(cx);
        }
        // Ignore small movements while waiting, then let the pointer reach the button.
        if self.cell == Some(cell)
            && (self.pending.is_none() || (event.position - self.origin).magnitude() < 4.)
        {
            return;
        }
        self.clear(cx);
        self.cell = Some(cell);
        self.origin = event.position;
        let delay = cx.background_executor().timer(Duration::from_millis(300));
        self.pending = Some(cx.spawn(async move |weak, cx| {
            delay.await;
            let _ = weak.update(cx, |hover, cx| {
                hover.pending = None;
                cx.notify();
            });
        }));
    }
}

pub(super) fn result_row(i: usize, hover: Entity<Hover>, cx: &Cx) -> Stateful<Div> {
    row()
        .id(("result", i))
        .debug_selector(|| format!("result-{i}"))
        .on_scroll_wheel(move |_, _, cx| hover.update(cx, Hover::clear))
        .on_click(cx.listener(move |v, _, _, cx| {
            if let Some(row) = v.console.grid().rows.get(i) {
                cx.write_to_clipboard(ClipboardItem::new_string(row.join("\t")));
            }
        }))
}

pub(super) fn result_cell(
    cell: Div,
    at: Cell,
    value: String,
    hover: &Entity<Hover>,
    cx: &App,
) -> Stateful<Div> {
    let movement = hover.clone();
    let leave = hover.clone();
    let state = hover.read(cx);
    let value = SharedString::from(value);
    cell.id(("cell", at.1))
        .relative()
        .h_full()
        .flex()
        .items_center()
        .child(div().truncate().child(value.clone()))
        .on_mouse_move(move |event, _, cx| {
            movement.update(cx, |h, cx| h.moved(at, event, cx));
        })
        .on_hover(move |inside, _, cx| {
            if !inside && leave.read(cx).cell == Some(at) {
                leave.update(cx, Hover::clear);
            }
        })
        .when(state.cell == Some(at) && state.pending.is_none(), |d| {
            let hover = hover.clone();
            d.child(
                row()
                    .id("copy-cell")
                    .debug_selector(|| "copy-cell".into())
                    .absolute()
                    .right(px(3.))
                    .size(px(20.))
                    .justify_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(tone(EDGE))
                    .bg(tone(MENU))
                    .hover(|d| d.bg(tone(SELECTED)))
                    .cursor_pointer()
                    .child(if state.copied {
                        icon("check").size(px(13.)).text_color(tone(SUCCESS))
                    } else {
                        icon("copy").size(px(13.)).text_color(tone(INK))
                    })
                    .tooltip(|w, cx| Tooltip::new("Copy cell").build(w, cx))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                        hover.update(cx, |h, cx| {
                            h.copied = true;
                            cx.notify();
                        });
                    }),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::{DataView, Ide, Page, Panel, Preferences, database};
    use gpui::{
        AppContext, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext,
        point, px, size,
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
        let value = "long value ".repeat(20);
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
                    columns: vec!["id".into(), "description".into()],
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
        let first = point(cx.debug_bounds("column-0").unwrap().center().x, y);
        let column = cx.debug_bounds("column-1").unwrap();
        let second = point(column.center().x, y);
        let pause = |cx: &mut VisualTestContext, ms| {
            cx.background_executor
                .advance_clock(Duration::from_millis(ms));
            cx.run_until_parked();
        };
        cx.simulate_mouse_move(first, None, Modifiers::default());
        pause(cx, 200);
        cx.simulate_mouse_move(column.center(), None, Modifiers::default());
        pause(cx, 350);
        assert!(cx.debug_bounds("copy-cell").is_none());
        for pos in [first, point(column.left() + px(5.), y), second] {
            cx.simulate_mouse_move(pos, None, Modifiers::default());
            pause(cx, 200);
            assert!(cx.debug_bounds("copy-cell").is_none());
        }
        pause(cx, 110);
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
}
